//! Model Context Protocol server: JSON-RPC 2.0 over stdio (`mossflux mcp`) or
//! over HTTP (`POST /mcp`). Exposes the searches as tools.
//!
//! Two generations of the protocol use the same endpoint. From 2026-07-28 on,
//! each request carries its version in `_meta` and there is no handshake.
//! Before that, a client opens with `initialize`. A request is served by the
//! rules of the generation it speaks, and nothing is kept between requests.
//!
//! `Origin` is not checked: the server has no cookie and no login, so a web
//! page reads here only what every caller can read. `--cors-origin` limits
//! which pages may read the answers.

use std::sync::{Arc, LazyLock};

use axum::http::{HeaderMap, StatusCode};
use base64::Engine as _;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use crate::db::{
    ExactRequest, FormulaRequest, LookupRequest, MoleculeRequest, SimilarityRequest,
    SubstructureRequest,
};
use crate::Engine;

const STATELESS_VERSION: &str = "2026-07-28";
const HANDSHAKE_VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const SERVER_KEY: &str = "io.modelcontextprotocol/serverInfo";

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const HEADER_MISMATCH: i64 = -32020;
const UNSUPPORTED_VERSION: i64 = -32022;

/// Most messages in one batch. Each reply can hold `max_hits` hits, and all the
/// replies of a batch are in memory until the last one is done.
const MAX_BATCH: usize = 16;

/// How long a client may keep the tool list. It changes only with a release.
const LIST_TTL_MS: u64 = 3_600_000;

const INSTRUCTIONS: &str = "Exact molecular search over chemical databases. \
similarity_search ranks molecules by fingerprint similarity to a SMILES. substructure_search \
finds every molecule that contains a SMARTS pattern. exact_search finds the molecule itself, \
whatever way it is written. formula_search finds molecules by molecular formula. Queries are \
structures: turn a compound name into a SMILES first. get_molecule takes an id of the database, \
such as CHEMBL25. Every count is exact and every answer equals a brute-force scan; hit lists are \
capped by limit. Docs: https://mossflux.com/docs/agents.md";

/// One tool. Every tool only reads, and the same call gives the same answer.
fn tool(name: &str, title: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": description,
        "inputSchema": {"type": "object", "properties": properties, "required": required},
        "annotations": {
            "title": title,
            "readOnlyHint": true,
            "destructiveHint": false,
            "idempotentHint": true,
            "openWorldHint": false
        }
    })
}

static TOOLS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    let db =
        json!({"type": "string", "description": "Database name. Default: the first database."});
    let limit = json!({"type": "integer", "minimum": 0, "description": "Maximum hits returned. Default 100."});
    let offset =
        json!({"type": "integer", "minimum": 0, "description": "Hits to skip, for paging."});
    let timeout_ms = json!({"type": "integer", "minimum": 1, "description": "Deadline in milliseconds. Default 10000."});
    vec![
        tool(
            "list_databases",
            "List databases",
            "List the loaded databases with molecule counts.",
            json!({}),
            &[],
        ),
        tool(
            "similarity_search",
            "Similarity search",
            "Fingerprint similarity search (ECFP4, 2048 bits), exact and ranked. Give threshold for every molecule at or above it, or k for the k nearest.",
            json!({
                "smiles": {"type": "string", "description": "Query molecule as SMILES."},
                "threshold": {"type": "number", "exclusiveMinimum": 0, "maximum": 1, "description": "Score threshold. Default 0.7."},
                "k": {"type": "integer", "minimum": 1, "description": "Return the k nearest molecules. With threshold, only those of them at or above it."},
                "metric": {"type": "string", "enum": ["tanimoto", "dice", "cosine", "tversky"], "description": "Coefficient. Default tanimoto."},
                "alpha": {"type": "number", "minimum": 0, "maximum": 10, "description": "Tversky weight on the query's own bits. Default 1. Only with metric tversky."},
                "beta": {"type": "number", "minimum": 0, "maximum": 10, "description": "Tversky weight on the target's own bits. Default 1. Only with metric tversky. Below alpha, the search favours molecules that contain the query."},
                "limit": limit,
                "offset": offset,
                "db": db
            }),
            &["smiles"],
        ),
        tool(
            "substructure_search",
            "Substructure search",
            "Exact substructure search: every molecule that contains the SMARTS pattern.",
            json!({
                "smarts": {"type": "string", "description": "SMARTS pattern (a SMILES also works)."},
                "limit": limit,
                "offset": offset,
                "timeout_ms": timeout_ms,
                "lock_rings": {"type": "boolean", "description": "A ring of the query may not be part of a larger ring system, so benzene does not match naphthalene."},
                "lock_chains": {"type": "boolean", "description": "A chain atom of the query may not be a ring atom, so hexane does not match cyclohexane."},
                "db": db
            }),
            &["smarts"],
        ),
        tool(
            "exact_search",
            "Exact structure search",
            "Find the molecule itself, not the molecules that contain it. Spelling does not matter: an aromatic or Kekule ring, bracket or implicit hydrogens, and any atom order all find the same compound. Isotopes and stereochemistry are ignored.",
            json!({
                "smiles": {"type": "string", "description": "The molecule as SMILES."},
                "limit": limit,
                "offset": offset,
                "timeout_ms": timeout_ms,
                "db": db
            }),
            &["smiles"],
        ),
        tool(
            "formula_search",
            "Molecular formula search",
            "Find molecules by molecular formula. C9H8O4 is exact. A count can be a range (O2-6), a bound (O<6, O>2) or any (O*). X is any halogen, Q any heteroatom, M any metal, R any other element: C6H4X2 is a dihalobenzene. Add R* to allow elements the pattern does not name.",
            json!({
                "formula": {"type": "string", "description": "Formula pattern, for example C9H8O4 or C6H4X2."},
                "limit": limit,
                "offset": offset,
                "db": db
            }),
            &["formula"],
        ),
        tool(
            "molecule_properties",
            "Molecule properties",
            "Formula, molecular weight, atom, bond and ring counts of a SMILES.",
            json!({
                "smiles": {"type": "string", "description": "The molecule as SMILES."},
                "fingerprint": {"type": "boolean", "description": "Also return the 2048-bit similarity fingerprint in hex, as in an FPS file. Default false."}
            }),
            &["smiles"],
        ),
        tool(
            "get_molecule",
            "Get a molecule",
            "Fetch a stored molecule by its id in the database, for example CHEMBL25.",
            json!({
                "id": {"type": "string", "description": "The id. Upper and lower case differ."},
                "db": db
            }),
            &["id"],
        ),
    ]
});

fn reply(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn tool_result(r: Result<Value, String>) -> Value {
    match r {
        Ok(v) => json!({
            "content": [{"type": "text", "text": v.to_string()}],
            "structuredContent": v,
            "isError": false
        }),
        Err(e) => json!({
            "content": [{"type": "text", "text": e}],
            "isError": true
        }),
    }
}

fn to_value<T: serde::Serialize>(v: Result<T, crate::ApiError>) -> Result<Value, String> {
    v.map(|x| serde_json::to_value(x).unwrap_or(Value::Null))
        .map_err(|e| e.error)
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct NoArguments {}

/// A misspelt argument is an error: ignored, it would give the answer to
/// another question.
fn args<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| format!("invalid arguments: {e}"))
}

/// Runs a tool. `None` means there is no tool with this name.
async fn call_tool(engine: &Engine, name: &str, a: Value) -> Option<Value> {
    let r = match name {
        "list_databases" => {
            args::<NoArguments>(a).map(|_| json!({"databases": engine.databases()}))
        }
        "similarity_search" => match args::<SimilarityRequest>(a) {
            Ok(req) => to_value(engine.similarity(req).await),
            Err(e) => Err(e),
        },
        "substructure_search" => match args::<SubstructureRequest>(a) {
            Ok(req) => to_value(engine.substructure(req).await),
            Err(e) => Err(e),
        },
        "exact_search" => match args::<ExactRequest>(a) {
            Ok(req) => to_value(engine.exact(req).await),
            Err(e) => Err(e),
        },
        "formula_search" => match args::<FormulaRequest>(a) {
            Ok(req) => to_value(engine.formula(req).await),
            Err(e) => Err(e),
        },
        "molecule_properties" => match args::<MoleculeRequest>(a) {
            Ok(req) => to_value(engine.molecule(&req)),
            Err(e) => Err(e),
        },
        "get_molecule" => match args::<LookupRequest>(a) {
            Ok(req) => to_value(engine.lookup(req.db, req.id).await),
            Err(e) => Err(e),
        },
        _ => return None,
    };
    Some(tool_result(r))
}

fn supported_versions() -> Vec<&'static str> {
    std::iter::once(STATELESS_VERSION)
        .chain(HANDSHAKE_VERSIONS)
        .collect()
}

fn server_info() -> Value {
    json!({
        "name": "mossflux",
        "title": "mossflux",
        "version": env!("CARGO_PKG_VERSION"),
        "websiteUrl": "https://mossflux.com"
    })
}

/// The value of a header, decoded when it has the form `=?base64?...?=`.
fn header_value(headers: &HeaderMap, name: &str) -> Option<String> {
    let value = headers.get(name)?.to_str().ok()?;
    let Some(encoded) = value
        .strip_prefix("=?base64?")
        .and_then(|v| v.strip_suffix("?="))
    else {
        return Some(value.to_string());
    };
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    String::from_utf8(bytes).ok()
}

/// Checks a request of the stateless protocol: `_meta` is complete, the version
/// is known, and over HTTP the headers repeat the body.
fn check_stateless(
    id: &Value,
    method: &str,
    params: &Value,
    headers: Option<&HeaderMap>,
) -> Result<(), Value> {
    let meta = &params["_meta"];
    let Some(version) = meta[VERSION_KEY].as_str() else {
        return Err(error(
            id,
            INVALID_PARAMS,
            &format!("params._meta needs {VERSION_KEY:?}"),
        ));
    };
    if !supported_versions().contains(&version) {
        let mut e = error(id, UNSUPPORTED_VERSION, "Unsupported protocol version");
        e["error"]["data"] = json!({"supported": supported_versions(), "requested": version});
        return Err(e);
    }
    if version != STATELESS_VERSION {
        return Ok(());
    }
    if !meta[CAPABILITIES_KEY].is_object() {
        return Err(error(
            id,
            INVALID_PARAMS,
            &format!("params._meta needs {CAPABILITIES_KEY:?}, an object that can be empty"),
        ));
    }
    let Some(headers) = headers else {
        return Ok(());
    };
    let tool = (method == "tools/call").then(|| params["name"].as_str().unwrap_or(""));
    let wanted = [
        ("MCP-Protocol-Version", Some(version)),
        ("Mcp-Method", Some(method)),
        ("Mcp-Name", tool),
    ];
    for (name, want) in wanted {
        if want.is_some() && header_value(headers, name).as_deref() != want {
            return Err(error(
                id,
                HEADER_MISMATCH,
                &format!("the {name} header is missing or does not match the body"),
            ));
        }
    }
    Ok(())
}

/// Answers one message. The status is for HTTP; stdio ignores it. `None` means
/// no reply is due.
async fn handle(
    engine: &Engine,
    msg: Value,
    headers: Option<&HeaderMap>,
) -> Option<(StatusCode, Value)> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let Some(id) = id else {
        // A notification (or a response from the client): no reply.
        return None;
    };
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let stateless = params["_meta"].get(VERSION_KEY).is_some()
        || headers
            .and_then(|h| header_value(h, "MCP-Protocol-Version"))
            .is_some_and(|v| v == STATELESS_VERSION);
    if stateless {
        if let Err(e) = check_stateless(&id, method, &params, headers) {
            return Some((StatusCode::BAD_REQUEST, e));
        }
    }
    // The stateless protocol marks each result as final and names the server.
    let done = |mut result: Value| {
        if stateless {
            result["resultType"] = json!("complete");
            result["_meta"] = json!({SERVER_KEY: server_info()});
        }
        (StatusCode::OK, reply(&id, result))
    };
    Some(match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str);
            let version = asked
                .filter(|v| HANDSHAKE_VERSIONS.contains(v))
                .unwrap_or(HANDSHAKE_VERSIONS[0]);
            done(json!({
                "protocolVersion": version,
                "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": server_info(),
                "instructions": INSTRUCTIONS
            }))
        }
        "server/discover" => done(json!({
            "supportedVersions": supported_versions(),
            "capabilities": {"tools": {}},
            "instructions": INSTRUCTIONS,
            "ttlMs": LIST_TTL_MS,
            "cacheScope": "public"
        })),
        "ping" => done(json!({})),
        "tools/list" if stateless => done(json!({
            "tools": *TOOLS,
            "ttlMs": LIST_TTL_MS,
            "cacheScope": "public"
        })),
        "tools/list" => done(json!({"tools": *TOOLS})),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let a = params.get("arguments").cloned().unwrap_or(json!({}));
            match call_tool(engine, name, a).await {
                Some(r) => done(r),
                None => {
                    let names: Vec<&str> =
                        TOOLS.iter().filter_map(|t| t["name"].as_str()).collect();
                    let message = format!(
                        "unknown tool {name:?}. The tools are: {}",
                        names.join(", ")
                    );
                    (StatusCode::OK, error(&id, INVALID_PARAMS, &message))
                }
            }
        }
        "" => (
            StatusCode::BAD_REQUEST,
            error(
                &id,
                INVALID_REQUEST,
                "invalid request: send a JSON-RPC 2.0 object with a method, for example tools/list",
            ),
        ),
        _ => (
            // The stateless protocol asks for 404 here. An older client takes a
            // 404 for a server that is gone.
            if stateless {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::OK
            },
            error(
                &id,
                METHOD_NOT_FOUND,
                &format!("method not found: {method}. This server has tools only: call tools/list, then tools/call"),
            ),
        ),
    })
}

async fn respond(
    engine: &Engine,
    text: &str,
    headers: Option<&HeaderMap>,
) -> Option<(StatusCode, String)> {
    let msg: Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => {
            let e = error(&Value::Null, PARSE_ERROR, &format!("parse error: {e}"));
            return Some((StatusCode::BAD_REQUEST, e.to_string()));
        }
    };
    match msg {
        Value::Array(batch) if batch.len() > MAX_BATCH => {
            let message = format!(
                "the batch has {} messages: send at most {MAX_BATCH}",
                batch.len()
            );
            let e = error(&Value::Null, INVALID_REQUEST, &message);
            Some((StatusCode::BAD_REQUEST, e.to_string()))
        }
        Value::Array(batch) => {
            let mut out = Vec::new();
            for m in batch {
                if let Some((_, r)) = handle(engine, m, headers).await {
                    out.push(r.to_string());
                }
            }
            (!out.is_empty()).then(|| (StatusCode::OK, format!("[{}]", out.join(","))))
        }
        m => handle(engine, m, headers)
            .await
            .map(|(status, v)| (status, v.to_string())),
    }
}

/// Handles one JSON-RPC message or batch. `None` means no reply is due.
pub async fn handle_message(engine: &Engine, text: &str) -> Option<String> {
    respond(engine, text, None).await.map(|(_, body)| body)
}

/// Handles the body of one `POST /mcp`. `None` means no reply is due.
pub(crate) async fn handle_http(
    engine: &Engine,
    headers: &HeaderMap,
    text: &str,
) -> Option<(StatusCode, String)> {
    respond(engine, text, Some(headers)).await
}

/// Serves MCP over stdin/stdout, one JSON message per line, until stdin
/// closes. Databases load before the first message is read.
///
/// # Errors
/// I/O errors, or a database that fails to load.
pub async fn serve_stdio(engine: Arc<Engine>) -> std::io::Result<()> {
    {
        let engine = engine.clone();
        tokio::task::spawn_blocking(move || engine.load_all())
            .await
            .map_err(std::io::Error::other)??;
    }
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut out = tokio::io::stdout();
    while let Some(line) = lines.next_line().await? {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(r) = handle_message(&engine, &line).await {
            out.write_all(r.as_bytes()).await?;
            out.write_all(b"\n").await?;
            out.flush().await?;
        }
    }
    Ok(())
}
