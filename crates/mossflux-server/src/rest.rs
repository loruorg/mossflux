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
//!
//! Every search endpoint also takes `format` in the query string: `json`
//! (default), `tsv`, `csv` or `smi`.
//! | GET | `/v1/databases/{db}/molecules/{id}` | |
//! | POST | `/mcp` | MCP JSON-RPC (streamable HTTP, JSON responses) |

use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use serde_json::json;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;

use serde::Deserialize;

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
        [(axum::http::header::CONTENT_TYPE, content_type)],
        to_text(f.format, &value),
    )
        .into_response()
}

fn body<T>(r: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    r.map(|Json(v)| v)
        .map_err(|e| ApiError::bad_request(e.body_text()))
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
        .route("/v1/similarity", get(similarity_get).post(similarity))
        .route("/v1/substructure", get(substructure_get).post(substructure))
        .route("/v1/exact", get(exact_get).post(exact))
        .route("/v1/formula", get(formula_get).post(formula))
        .route("/v1/molecule", get(molecule_get).post(molecule))
        .route("/mcp", post(mcp_http).get(mcp_get))
        .layer(RequestBodyLimitLayer::new(64 * 1024))
        .layer(cors)
        .with_state(engine)
}

async fn index() -> Json<serde_json::Value> {
    Json(json!({
        "name": "mossflux",
        "version": env!("CARGO_PKG_VERSION"),
        "endpoints": ["/v1/databases", "/v1/similarity", "/v1/substructure", "/v1/exact",
                      "/v1/formula", "/v1/molecule", "/mcp"],
        "docs": "https://mossflux.com/docs/api"
    }))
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

async fn similarity(
    State(e): State<Arc<Engine>>,
    Query(f): Query<FormatParam>,
    req: Result<Json<SimilarityRequest>, JsonRejection>,
) -> Response {
    match body(req) {
        Ok(req) => reply(f, e.similarity(req).await),
        Err(e) => e.into_response(),
    }
}

async fn similarity_get(
    State(e): State<Arc<Engine>>,
    Query(f): Query<FormatParam>,
    Query(req): Query<SimilarityRequest>,
) -> Response {
    reply(f, e.similarity(req).await)
}

async fn substructure(
    State(e): State<Arc<Engine>>,
    Query(f): Query<FormatParam>,
    req: Result<Json<SubstructureRequest>, JsonRejection>,
) -> Response {
    match body(req) {
        Ok(req) => reply(f, e.substructure(req).await),
        Err(e) => e.into_response(),
    }
}

async fn substructure_get(
    State(e): State<Arc<Engine>>,
    Query(f): Query<FormatParam>,
    Query(req): Query<SubstructureRequest>,
) -> Response {
    reply(f, e.substructure(req).await)
}

async fn exact(
    State(e): State<Arc<Engine>>,
    Query(f): Query<FormatParam>,
    req: Result<Json<ExactRequest>, JsonRejection>,
) -> Response {
    match body(req) {
        Ok(req) => reply(f, e.exact(req).await),
        Err(e) => e.into_response(),
    }
}

async fn exact_get(
    State(e): State<Arc<Engine>>,
    Query(f): Query<FormatParam>,
    Query(req): Query<ExactRequest>,
) -> Response {
    reply(f, e.exact(req).await)
}

async fn formula(
    State(e): State<Arc<Engine>>,
    Query(f): Query<FormatParam>,
    req: Result<Json<FormulaRequest>, JsonRejection>,
) -> Response {
    match body(req) {
        Ok(req) => reply(f, e.formula(req).await),
        Err(e) => e.into_response(),
    }
}

async fn formula_get(
    State(e): State<Arc<Engine>>,
    Query(f): Query<FormatParam>,
    Query(req): Query<FormulaRequest>,
) -> Response {
    reply(f, e.formula(req).await)
}

async fn molecule(
    State(e): State<Arc<Engine>>,
    req: Result<Json<MoleculeRequest>, JsonRejection>,
) -> Reply<crate::db::MoleculeResponse> {
    e.molecule(&body(req)?).map(Json)
}

async fn molecule_get(
    State(e): State<Arc<Engine>>,
    Query(req): Query<MoleculeRequest>,
) -> Reply<crate::db::MoleculeResponse> {
    e.molecule(&req).map(Json)
}

async fn mcp_http(State(e): State<Arc<Engine>>, body: String) -> Response {
    match mcp::handle_message(&e, &body).await {
        Some(reply) => (
            [(axum::http::header::CONTENT_TYPE, "application/json")],
            reply,
        )
            .into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

/// This server sends no server-initiated messages, so there is no SSE stream.
async fn mcp_get() -> StatusCode {
    StatusCode::METHOD_NOT_ALLOWED
}
