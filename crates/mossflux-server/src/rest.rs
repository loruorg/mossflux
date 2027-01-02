//! REST API (JSON over HTTP) and the MCP endpoint at `/mcp`.
//!
//! | Method | Path | Body or query |
//! | --- | --- | --- |
//! | GET | `/health` | liveness |
//! | GET | `/ready` | 200 once every database is loaded, else 503 |
//! | GET | `/v1/databases` | |
//! | GET, POST | `/v1/similarity` | `smiles`, `threshold` or `k`, `limit`, `db` |
//! | GET, POST | `/v1/substructure` | `smarts`, `limit`, `offset`, `timeout_ms`, `lock_rings`, `lock_chains`, `db` |
//! | GET, POST | `/v1/exact` | `smiles`, `limit`, `offset`, `timeout_ms`, `db` |
//! | GET, POST | `/v1/formula` | `formula`, `limit`, `offset`, `db` |
//! | GET, POST | `/v1/molecule` | `smiles` |
//! | GET | `/v1/databases/{db}/molecules/{id}` | |
//! | POST | `/mcp` | MCP JSON-RPC (streamable HTTP, JSON responses) |
//!
//! Every search endpoint also takes `format` in the query string: `json`
//! (default), `tsv`, `csv` or `smi`. Every error is JSON that says what to
//! change, also for a wrong path or method.

use std::sync::Arc;

use axum::extract::{FromRequest, Path, Query, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;

use crate::db::{
    ExactRequest, FormulaRequest, MoleculeRequest, SimilarityRequest, SubstructureRequest,
};
use crate::{mcp, ApiError, Engine, ErrorKind};

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self.kind {
            ErrorKind::BadRequest => StatusCode::BAD_REQUEST,
            ErrorKind::NotFound => StatusCode::NOT_FOUND,
            ErrorKind::Timeout => StatusCode::REQUEST_TIMEOUT,
            ErrorKind::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        };
        (status, Json(self)).into_response()
    }
}

type Reply<T> = Result<Json<T>, ApiError>;

/// The `format` query parameter: how a hit list is written.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub struct FormatParam {
    #[serde(default)]
    format: Format,
}

/// Hit-list formats. JSON carries the counts and timings; the three text
/// formats carry the hits alone, for a pipe or a spreadsheet.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// The full JSON reply.
    #[default]
    Json,
    /// Tab-separated, with a header row.
    Tsv,
    /// Comma-separated (RFC 4180), with a header row.
    Csv,
    /// Daylight SMILES file: `SMILES<TAB>id`, no header.
    Smi,
}

/// A reply that can be written as a table of hits.
trait TextRows {
    /// One row per hit: id, SMILES, and the score when the search has one.
    fn text_rows(&self) -> Vec<(&str, &str, Option<f64>)>;
}

impl TextRows for crate::db::SimilarityResponse {
    fn text_rows(&self) -> Vec<(&str, &str, Option<f64>)> {
        self.hits
            .iter()
            .map(|h| (h.id.as_str(), h.smiles.as_str(), Some(h.score)))
            .collect()
    }
}

impl TextRows for crate::db::SubstructureResponse {
    fn text_rows(&self) -> Vec<(&str, &str, Option<f64>)> {
        self.hits
            .iter()
            .map(|h| (h.id.as_str(), h.smiles.as_str(), None))
            .collect()
    }
}

impl TextRows for crate::db::MatchResponse {
    fn text_rows(&self) -> Vec<(&str, &str, Option<f64>)> {
        self.hits
            .iter()
            .map(|h| (h.id.as_str(), h.smiles.as_str(), None))
            .collect()
    }
}

/// Quotes a field for CSV when it holds a comma, a quote or a line break.
fn csv_field(v: &str) -> String {
    if v.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

/// The hit list as text. `count` and the timings stay in the JSON reply.
fn to_text(fmt: Format, r: &impl TextRows) -> String {
    let rows = r.text_rows();
    let scored = rows.first().is_some_and(|(_, _, s)| s.is_some());
    let mut out = String::new();
    match fmt {
        Format::Json => unreachable!("JSON is serialised, not written here"),
        Format::Smi => {
            for (id, smiles, _) in rows {
                out.push_str(smiles);
                out.push('\t');
                out.push_str(id);
                out.push('\n');
            }
        }
        Format::Tsv => {
            out.push_str(if scored {
                "id\tsmiles\tscore\n"
            } else {
                "id\tsmiles\n"
            });
            for (id, smiles, score) in rows {
                out.push_str(id);
                out.push('\t');
                out.push_str(smiles);
                if let Some(s) = score {
                    out.push('\t');
                    out.push_str(&s.to_string());
                }
                out.push('\n');
            }
        }
        Format::Csv => {
            out.push_str(if scored {
                "id,smiles,score\n"
            } else {
                "id,smiles\n"
            });
            for (id, smiles, score) in rows {
                out.push_str(&csv_field(id));
                out.push(',');
                out.push_str(&csv_field(smiles));
                if let Some(s) = score {
                    out.push(',');
                    out.push_str(&s.to_string());
                }
                out.push('\n');
            }
        }
    }
    out
}

/// Sends a search result in the format the request asked for. An error is
/// always JSON, whatever `format` says, so a client can read it.
fn reply<T: Serialize + TextRows>(f: FormatParam, r: Result<T, ApiError>) -> Response {
    let value = match r {
        Ok(v) => v,
        Err(e) => return e.into_response(),
    };
    let content_type = match f.format {
        Format::Json => return Json(value).into_response(),
        Format::Tsv => "text/tab-separated-values; charset=utf-8",
        Format::Csv => "text/csv; charset=utf-8",
        Format::Smi => "text/plain; charset=utf-8",
    };
    (
        [(header::CONTENT_TYPE, content_type)],
        to_text(f.format, &value),
    )
        .into_response()
}

/// A request: its fields from the query string (`GET`) or a JSON body (`POST`),
/// and the `format` from the query string of either.
struct Input<T> {
    fields: T,
    format: FormatParam,
}

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for Input<T> {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, ApiError> {
        let Query(format) =
            Query::try_from_uri(req.uri()).map_err(|e| ApiError::bad_request(e.body_text()))?;
        let fields = if req.method() == Method::POST {
            let Json(fields) = Json::from_request(req, state)
                .await
                .map_err(|e| ApiError::bad_request(e.body_text()))?;
            fields
        } else {
            // `format` is about the reply, so the request types do not know it.
            let query = req.uri().query().unwrap_or("");
            let own: Vec<&str> = query
                .split('&')
                .filter(|pair| pair.split('=').next() != Some("format"))
                .collect();
            let uri = Uri::builder()
                .path_and_query(format!("/?{}", own.join("&")))
                .build()
                .map_err(|e| ApiError::bad_request(format!("invalid query string: {e}")))?;
            let Query(fields) =
                Query::try_from_uri(&uri).map_err(|e| ApiError::bad_request(e.body_text()))?;
            fields
        };
        Ok(Input { fields, format })
    }
}

/// The HTTP router. `cors_origins` empty allows any origin.
pub fn router(engine: Arc<Engine>, cors_origins: &[String]) -> Router {
    let origin = if cors_origins.is_empty() {
        AllowOrigin::any()
    } else {
        AllowOrigin::list(
            cors_origins
                .iter()
                .filter_map(|o| HeaderValue::from_str(o).ok()),
        )
    };
    let cors = CorsLayer::new()
        .allow_origin(origin)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any)
        .max_age(std::time::Duration::from_secs(86_400));

    Router::new()
        .route("/", get(index))
        .route("/health", get(|| async { "ok" }))
        .route("/ready", get(ready))
        .route("/v1/databases", get(databases))
        .route("/v1/databases/{db}/molecules/{id}", get(lookup))
        .route("/v1/similarity", get(similarity).post(similarity))
        .route("/v1/substructure", get(substructure).post(substructure))
        .route("/v1/exact", get(exact).post(exact))
        .route("/v1/formula", get(formula).post(formula))
        .route("/v1/molecule", get(molecule).post(molecule))
        .route("/mcp", post(mcp_http))
        .route("/mcp/", post(mcp_http))
        .route("/robots.txt", get(|| async { "User-agent: *\nAllow: /\n" }))
        .route(
            "/llms.txt",
            get(|| async { Redirect::permanent("https://mossflux.com/llms.txt") }),
        )
        .fallback(no_route)
        .method_not_allowed_fallback(wrong_method)
        .layer(RequestBodyLimitLayer::new(64 * 1024))
        .layer(cors)
        .with_state(engine)
}

const ENDPOINTS: [&str; 8] = [
    "/v1/databases",
    "/v1/databases/{db}/molecules/{id}",
    "/v1/similarity",
    "/v1/substructure",
    "/v1/exact",
    "/v1/formula",
    "/v1/molecule",
    "/mcp",
];
const DOCS: &str = "https://mossflux.com/docs/api";

async fn index(State(e): State<Arc<Engine>>) -> Json<serde_json::Value> {
    let limits = e.limits();
    Json(json!({
        "name": "mossflux",
        "version": env!("CARGO_PKG_VERSION"),
        "endpoints": ENDPOINTS,
        "limits": {
            "max_hits": limits.max_hits,
            "timeout_ms": limits.default_timeout.as_millis() as u64,
            "max_timeout_ms": limits.max_timeout.as_millis() as u64,
            "max_concurrent": limits.max_concurrent,
            "max_query_bytes": limits.max_query_len
        },
        "docs": DOCS,
        "agents": "https://mossflux.com/docs/agents.md"
    }))
}

async fn no_route(uri: Uri) -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "error": format!("there is no {}: see endpoints", uri.path()),
            "endpoints": ENDPOINTS,
            "docs": DOCS
        })),
    )
}

async fn wrong_method(method: Method, uri: Uri) -> impl IntoResponse {
    let allow = match uri.path() {
        "/mcp" | "/mcp/" => "POST",
        "/v1/similarity" | "/v1/substructure" | "/v1/exact" | "/v1/formula" | "/v1/molecule" => {
            "GET, POST"
        }
        _ => "GET",
    };
    let what = match uri.path() {
        "/mcp" | "/mcp/" => {
            "this is the MCP endpoint: an MCP client sends it JSON-RPC with POST".to_string()
        }
        path => format!("{path} does not take {method}: use {allow}"),
    };
    (
        StatusCode::METHOD_NOT_ALLOWED,
        [(header::ALLOW, allow)],
        Json(json!({"error": what, "docs": DOCS})),
    )
}

async fn ready(State(e): State<Arc<Engine>>) -> Response {
    if e.ready() {
        (StatusCode::OK, "ready").into_response()
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "loading").into_response()
    }
}

#[derive(Serialize)]
struct Databases {
    databases: Vec<crate::DbInfo>,
}

async fn databases(State(e): State<Arc<Engine>>) -> Json<Databases> {
    Json(Databases {
        databases: e.databases(),
    })
}

async fn lookup(
    State(e): State<Arc<Engine>>,
    Path((db, id)): Path<(String, String)>,
) -> Reply<crate::db::Hit> {
    e.lookup(Some(db), id).await.map(Json)
}

async fn similarity(State(e): State<Arc<Engine>>, i: Input<SimilarityRequest>) -> Response {
    reply(i.format, e.similarity(i.fields).await)
}

async fn substructure(State(e): State<Arc<Engine>>, i: Input<SubstructureRequest>) -> Response {
    reply(i.format, e.substructure(i.fields).await)
}

async fn exact(State(e): State<Arc<Engine>>, i: Input<ExactRequest>) -> Response {
    reply(i.format, e.exact(i.fields).await)
}

async fn formula(State(e): State<Arc<Engine>>, i: Input<FormulaRequest>) -> Response {
    reply(i.format, e.formula(i.fields).await)
}

async fn molecule(
    State(e): State<Arc<Engine>>,
    i: Input<MoleculeRequest>,
) -> Reply<crate::db::MoleculeResponse> {
    e.molecule(&i.fields).map(Json)
}

async fn mcp_http(State(e): State<Arc<Engine>>, headers: HeaderMap, body: String) -> Response {
    match mcp::handle_http(&e, &headers, &body).await {
        Some((status, reply)) => {
            (status, [(header::CONTENT_TYPE, "application/json")], reply).into_response()
        }
        None => StatusCode::ACCEPTED.into_response(),
    }
}
