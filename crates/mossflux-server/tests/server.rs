//! End-to-end tests: answers equal brute force, and every transport works.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use mossflux_core::{intersection_popcount, popcount};
use mossflux_index::Metric;
use mossflux_server::grpc::pb;
use mossflux_server::{Database, Engine, Limits};
use mossflux_substruct::fingerprint::ecfp4;
use mossflux_substruct::{brute_matches, parse_smarts, parse_smiles, QueryOptions};
use serde_json::{json, Value};
use tower::ServiceExt;

const CORPUS: &[&str] = &[
    "CC(=O)Oc1ccccc1C(=O)O",
    "Oc1ccccc1C(=O)O",
    "COc1ccccc1C(=O)O",
    "CN1C=NC2=C1C(=O)N(C(=O)N2C)C",
    "CC(C)Cc1ccc(cc1)C(C)C(=O)O",
    "c1ccc2[nH]ccc2c1",
    "NS(=O)(=O)c1ccc(N)cc1",
    "CCO",
    "CCN(CC)CC",
    "c1ccncc1",
    "C1CCCCC1",
    "O=C(O)CCC(=O)O",
    "Clc1ccc(Cl)cc1",
    "[Na+].[Cl-]",
    "not a smiles",
    "CC(=O)Nc1ccc(O)cc1",
    "c1ccc(cc1)-c1ccccc1",
    "OC[C@H]1OC(O)[C@H](O)[C@@H](O)[C@@H]1O",
];

fn database() -> Database {
    let rows = CORPUS
        .iter()
        .enumerate()
        .map(|(i, s)| (format!("M{i}"), (*s).to_string()));
    let (db, skipped) = Database::build("test", rows);
    assert_eq!(skipped, vec![14]);
    db
}

fn engine() -> Arc<Engine> {
    Engine::with_databases(vec![database()], Limits::default())
}

fn tanimoto(a: &[u64], b: &[u64]) -> f64 {
    let i: u32 = a.iter().zip(b).map(|(x, y)| (x & y).count_ones()).sum();
    let u: u32 = a.iter().zip(b).map(|(x, y)| (x | y).count_ones()).sum();
    if u == 0 {
        0.0
    } else {
        f64::from(i) / f64::from(u)
    }
}

fn kept() -> Vec<(String, &'static str)> {
    CORPUS
        .iter()
        .enumerate()
        .filter(|(_, s)| parse_smiles(s).is_ok())
        .map(|(i, s)| (format!("M{i}"), *s))
        .collect()
}

#[test]
fn substructure_equals_brute_force() {
    let db = database();
    for q in [
        "c1ccccc1",
        "C(=O)[OH]",
        "S(=O)(=O)N",
        "[#7]",
        "[R]",
        "C",
        "[Cl]",
        "c1ccc2[nH]ccc2c1",
        "[$(CO)]",
        "*~*",
    ] {
        let query = parse_smarts(q).unwrap();
        let mut want: Vec<String> = kept()
            .into_iter()
            .filter(|(_, s)| brute_matches(&query, &parse_smiles(s).unwrap()))
            .map(|(id, _)| id)
            .collect();
        want.sort();
        let r = db
            .substructure(q, QueryOptions::default(), 0, 1000, Duration::from_secs(10))
            .unwrap();
        let mut got: Vec<String> = r.hits.into_iter().map(|h| h.id).collect();
        got.sort();
        assert_eq!(got, want, "query {q}");
        assert_eq!(r.count as usize, want.len());
        assert!(r.screened >= r.count);
    }
}

#[test]
fn similarity_equals_brute_force() {
    let db = database();
    for q in [
        "CC(=O)Oc1ccccc1C(=O)O",
        "c1ccccc1",
        "CCO",
        "CC(=O)Nc1ccc(O)cc1",
    ] {
        let qfp = ecfp4(&parse_smiles(q).unwrap());
        for t in [0.1, 0.3, 0.5, 0.7, 1.0] {
            let mut want: Vec<(String, f64)> = kept()
                .into_iter()
                .map(|(id, s)| (id, tanimoto(&qfp, &ecfp4(&parse_smiles(s).unwrap()))))
                .filter(|(_, sc)| *sc >= t)
                .collect();
            want.sort_by(|a, b| a.0.cmp(&b.0));
            let r = db
                .similarity(q, Some(t), None, Metric::Tanimoto, 0, 1000)
                .unwrap();
            let mut got: Vec<(String, f64)> = r.hits.into_iter().map(|h| (h.id, h.score)).collect();
            got.sort_by(|a, b| a.0.cmp(&b.0));
            assert_eq!(got, want, "query {q} t {t}");
        }
        let knn = db
            .similarity(q, None, Some(3), Metric::Tanimoto, 0, 3)
            .unwrap();
        assert_eq!(knn.hits.len(), 3);
        assert!(knn.hits.windows(2).all(|w| w[0].score >= w[1].score));
    }
}

#[test]
fn similarity_limit_preserves_count_scan_and_input_order() {
    let rows = CORPUS
        .iter()
        .cycle()
        .take(CORPUS.len() * 5)
        .enumerate()
        .map(|(i, s)| (format!("M{i}"), (*s).to_string()));
    let (db, _) = Database::build("ties", rows);
    let fp = ecfp4(&parse_smiles("CCO").unwrap());
    let a = popcount(&fp);
    for metric in [
        Metric::Tanimoto,
        Metric::Dice,
        Metric::Cosine,
        Metric::tversky(900, 100).unwrap(),
    ] {
        let mut ranked = Vec::new();
        for row in 0..db.len() as u32 {
            let (id, smiles) = db.molecule(row);
            let bits = ecfp4(&parse_smiles(smiles).unwrap());
            let b = popcount(&bits);
            let c = intersection_popcount(&fp, &bits);
            let score = if metric == Metric::Tanimoto {
                tanimoto(&fp, &bits)
            } else {
                metric.score(a, b, c)
            };
            ranked.push((id, score, b, row, metric.order_key(a, b, c)));
        }
        // kNN selects by exact rank. The page then uses score and input order.
        ranked.sort_by(|x, y| {
            let ((xn, xd), (yn, yd)) = (x.4, y.4);
            (yn * xd)
                .cmp(&(xn * yd))
                .then(x.2.cmp(&y.2))
                .then(x.3.cmp(&y.3))
        });
        for (k, threshold) in [
            (None, Some(0.01)),
            (Some(0), None),
            (Some(17), None),
            (Some(100), None),
            (Some(17), Some(0.5)),
            (Some(100), Some(0.01)),
        ] {
            let mut want = ranked.clone();
            want.truncate(k.unwrap_or(usize::MAX));
            if let Some(t) = threshold {
                want.retain(|r| r.1 >= t);
            }
            want.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.3.cmp(&y.3)));
            let scanned = db
                .similarity("CCO", threshold, k, metric, 0, usize::MAX)
                .unwrap()
                .scanned;
            for offset in [0, 2, 8, db.len(), usize::MAX] {
                for limit in [0, 1, 3, 7, 17, usize::MAX] {
                    let result = db
                        .similarity("CCO", threshold, k, metric, offset, limit)
                        .unwrap();
                    assert_eq!(result.count, want.len() as u64);
                    assert_eq!(result.scanned, scanned);
                    let got: Vec<_> = result
                        .hits
                        .iter()
                        .map(|h| (h.id.as_str(), h.score))
                        .collect();
                    assert_eq!(
                        got,
                        want.iter()
                            .skip(offset)
                            .take(limit)
                            .map(|r| (r.0, r.1))
                            .collect::<Vec<_>>(),
                        "{metric:?} k={k:?} threshold={threshold:?} offset={offset} limit={limit}"
                    );
                }
            }
        }
    }
}

async fn call(
    engine: &Arc<Engine>,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let app = mossflux_server::rest::router(engine.clone(), &[]);
    let mut req = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(b) => {
            req = req.header("content-type", "application/json");
            Body::from(b.to_string())
        }
        None => Body::empty(),
    };
    let res = app.oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let v = serde_json::from_slice(&bytes)
        .unwrap_or(Value::String(String::from_utf8_lossy(&bytes).into()));
    (status, v)
}

#[tokio::test]
async fn rest_endpoints() {
    let e = engine();
    let (s, v) = call(&e, "GET", "/v1/databases", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["databases"][0]["molecules"], 17);

    let (s, v) = call(
        &e,
        "POST",
        "/v1/similarity",
        Some(json!({"smiles": "CC(=O)Oc1ccccc1C(=O)O", "k": 2})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["hits"][0]["id"], "M0");
    assert_eq!(v["hits"][0]["score"], 1.0);
    assert_eq!(v["hits"].as_array().unwrap().len(), 2);

    let (s, v) = call(&e, "GET", "/v1/substructure?smarts=c1ccccc1&limit=1", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["hits"].as_array().unwrap().len(), 1);
    assert!(v["count"].as_u64().unwrap() > 1);

    let (s, v) = call(
        &e,
        "POST",
        "/v1/substructure",
        Some(json!({"smarts": "C(("})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert!(v["error"].as_str().unwrap().contains("SMARTS"));

    let (s, _) = call(
        &e,
        "POST",
        "/v1/similarity",
        Some(json!({"smiles": "CCO", "threshold": 1.5})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    let (s, _) = call(
        &e,
        "POST",
        "/v1/similarity",
        Some(json!({"smiles": "CCO", "db": "nope"})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let (s, v) = call(
        &e,
        "GET",
        "/v1/molecule?smiles=CC(%3DO)Oc1ccccc1C(%3DO)O",
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["formula"], "C9H8O4");

    let (s, v) = call(&e, "GET", "/v1/databases/test/molecules/M7", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["smiles"], "CCO");

    let (s, _) = call(&e, "GET", "/ready", None).await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn not_ready_until_loaded() {
    let e = Engine::new(
        vec![mossflux_server::DbSpec::parse("x=/nonexistent")],
        Limits::default(),
    );
    let (s, _) = call(&e, "GET", "/ready", None).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    let (s, _) = call(&e, "GET", "/v1/substructure?smarts=C", None).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn mcp_tools() {
    let e = engine();
    let init = mossflux_server::mcp::handle_message(
        &e,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
    )
    .await
    .unwrap();
    let v: Value = serde_json::from_str(&init).unwrap();
    assert_eq!(v["result"]["protocolVersion"], "2025-06-18");

    let note = mossflux_server::mcp::handle_message(
        &e,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    )
    .await;
    assert!(note.is_none());

    let list = mossflux_server::mcp::handle_message(
        &e,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
    )
    .await
    .unwrap();
    let v: Value = serde_json::from_str(&list).unwrap();
    assert_eq!(v["result"]["tools"].as_array().unwrap().len(), 7);

    let (s, v) = call(
        &e,
        "POST",
        "/mcp",
        Some(json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"substructure_search","arguments":{"smarts":"c1ccncc1"}}})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["result"]["isError"], false);
    assert_eq!(v["result"]["structuredContent"]["count"], 1);

    let (_, v) = call(
        &e,
        "POST",
        "/mcp",
        Some(json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"similarity_search","arguments":{"smiles":"(("}}})),
    )
    .await;
    assert_eq!(v["result"]["isError"], true);
}

#[tokio::test]
async fn grpc_roundtrip() {
    let e = engine();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(
        tonic::transport::Server::builder()
            .add_service(mossflux_server::grpc::service(e))
            .serve_with_incoming(tokio_stream::wrappers::TcpListenerStream::new(listener)),
    );
    let mut client = pb::search_client::SearchClient::connect(format!("http://{addr}"))
        .await
        .unwrap();
    let dbs = client
        .list_databases(pb::ListDatabasesRequest {})
        .await
        .unwrap()
        .into_inner();
    assert_eq!(dbs.databases[0].molecules, 17);
    let r = client
        .substructure(pb::SubstructureRequest {
            smarts: "S(=O)(=O)N".into(),
            ..Default::default()
        })
        .await
        .unwrap()
        .into_inner();
    assert_eq!(r.count, 1);
    assert_eq!(r.hits[0].id, "M6");
    let r = client
        .similarity(pb::SimilarityRequest {
            smiles: "CCO".into(),
            k: 1,
            ..Default::default()
        })
        .await
        .unwrap()
        .into_inner();
    assert_eq!(r.hits[0].id, "M7");
    let err = client
        .substructure(pb::SubstructureRequest {
            smarts: "[".into(),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert_eq!(err.code(), tonic::Code::InvalidArgument);
    let m = client
        .molecule(pb::MoleculeRequest {
            smiles: "O".into(),
            fingerprint: true,
        })
        .await
        .unwrap()
        .into_inner();
    assert_eq!(m.formula, "H2O");
    assert_eq!(m.fingerprint.len(), 512);
}

/// Every coefficient must reach the server and come back named, and the scores
/// must be the ones the engine computes.
#[test]
fn similarity_metrics_reach_the_database() {
    let db = database();
    let q = "CC(=O)Oc1ccccc1C(=O)O";
    let qfp = ecfp4(&parse_smiles(q).unwrap());
    for metric in [
        Metric::Tanimoto,
        Metric::Dice,
        Metric::Cosine,
        Metric::tversky(900, 100).unwrap(),
    ] {
        let r = db.similarity(q, Some(0.1), None, metric, 0, 1000).unwrap();
        assert_eq!(r.metric, metric.name());
        let want: Vec<(String, f64)> = kept()
            .into_iter()
            .map(|(id, s)| {
                let t = ecfp4(&parse_smiles(s).unwrap());
                let (a, b) = (popcount(&qfp), popcount(&t));
                (id, metric.score(a, b, intersection_popcount(&qfp, &t)))
            })
            .filter(|(_, sc)| *sc >= 0.1)
            .collect();
        let mut got: Vec<(String, f64)> = r.hits.into_iter().map(|h| (h.id, h.score)).collect();
        got.sort_by(|a, b| a.0.cmp(&b.0));
        let mut want = want;
        want.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(got, want, "{metric:?}");
    }
}

/// Exact search finds the molecule itself and not the ones that contain it.
#[test]
fn exact_search_is_not_substructure_search() {
    let db = database();
    let aspirin = db
        .exact("CC(=O)Oc1ccccc1C(=O)O", 0, 10, Duration::from_secs(5))
        .unwrap();
    assert_eq!(aspirin.count, 1);
    assert_eq!(aspirin.hits[0].id, "M0");
    // The same molecule written another way.
    let other = db
        .exact("OC(=O)c1ccccc1OC(C)=O", 0, 10, Duration::from_secs(5))
        .unwrap();
    assert_eq!(other.hits[0].id, "M0");
    // Benzene is in the corpus only as part of bigger molecules.
    let benzene = db.exact("c1ccccc1", 0, 10, Duration::from_secs(5)).unwrap();
    assert_eq!(benzene.count, 0);
    assert!(db.exact("[H][H]", 0, 10, Duration::from_secs(5)).is_err());
}

/// Formula search must agree with counting the formula of every row.
#[test]
fn formula_search_equals_counting_by_hand() {
    let db = database();
    for (pattern, ids) in [
        ("C9H8O4", vec!["M0"]),
        ("C2H6O", vec!["M7"]),
        ("C8H10N4O2", vec!["M3"]),
        ("C6H4Cl2", vec!["M12"]),
        ("C0R*", vec!["M13"]),
    ] {
        let r = db.formula(pattern, 0, 100).unwrap();
        let got: Vec<&str> = r.hits.iter().map(|h| h.id.as_str()).collect();
        assert_eq!(got, ids, "formula {pattern}");
        assert_eq!(r.count, ids.len() as u64);
    }
    assert!(db.formula("not a formula", 0, 10).is_err());
}

/// The ring and chain locks must reach the database through the server type.
#[test]
fn query_locks_reach_the_database() {
    let db = database();
    let plain = db
        .substructure(
            "c1ccccc1",
            QueryOptions::default(),
            0,
            100,
            Duration::from_secs(5),
        )
        .unwrap();
    let locked = db
        .substructure(
            "c1ccccc1",
            QueryOptions {
                lock_rings: true,
                lock_chains: false,
            },
            0,
            100,
            Duration::from_secs(5),
        )
        .unwrap();
    assert!(locked.count < plain.count, "the indole row must drop out");
    assert!(locked.count > 0);
}

#[tokio::test]
async fn new_rest_endpoints_and_formats() {
    let e = engine();
    let (s, v) = call(&e, "GET", "/v1/exact?smiles=CCO", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["count"], 1);
    assert_eq!(v["hits"][0]["id"], "M7");

    let (s, v) = call(&e, "GET", "/v1/formula?formula=C9H8O4", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["hits"][0]["id"], "M0");

    let (s, v) = call(
        &e,
        "POST",
        "/v1/similarity",
        Some(json!({"smiles": "CCO", "threshold": 0.1, "metric": "dice"})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["metric"], "dice");

    // An unknown metric, and weights without tversky, are refused.
    let (s, _) = call(
        &e,
        "POST",
        "/v1/similarity",
        Some(json!({"smiles": "CCO", "metric": "nonesuch"})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = call(
        &e,
        "POST",
        "/v1/similarity",
        Some(json!({"smiles": "CCO", "alpha": 0.5})),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    // Text formats carry the same hits as the JSON reply.
    let app = mossflux_server::rest::router(e.clone(), &[]);
    let res = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/substructure?smarts=c1ccccc1&format=tsv&limit=100")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let ct = res
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(ct.starts_with("text/tab-separated-values"), "{ct}");
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8(body.to_vec()).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "id\tsmiles");
    let (_, json) = call(
        &e,
        "GET",
        "/v1/substructure?smarts=c1ccccc1&limit=100",
        None,
    )
    .await;
    assert_eq!(lines.len() - 1, json["hits"].as_array().unwrap().len());

    // SMILES output is `SMILES<TAB>id`, with no header.
    let app = mossflux_server::rest::router(e.clone(), &[]);
    let res = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/v1/exact?smiles=CCO&format=smi")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(String::from_utf8(body.to_vec()).unwrap(), "CCO\tM7\n");
}

#[tokio::test]
async fn new_mcp_tools_answer() {
    let e = engine();
    for (tool, args, field, want) in [
        ("exact_search", json!({"smiles": "CCO"}), "count", json!(1)),
        (
            "formula_search",
            json!({"formula": "C9H8O4"}),
            "count",
            json!(1),
        ),
        (
            "similarity_search",
            json!({"smiles": "CCO", "metric": "cosine", "threshold": 0.2}),
            "metric",
            json!("cosine"),
        ),
    ] {
        let (s, v) = call(
            &e,
            "POST",
            "/mcp",
            Some(json!({"jsonrpc":"2.0","id":9,"method":"tools/call",
                        "params":{"name": tool, "arguments": args}})),
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v["result"]["isError"], false, "{tool}");
        assert_eq!(v["result"]["structuredContent"][field], want, "{tool}");
    }
}

/// The fingerprint a client gets must give the score that the search gives.
#[tokio::test]
async fn molecule_fingerprint_reproduces_the_search_score() {
    let e = engine();
    let fingerprint = |smiles: String| {
        let e = e.clone();
        async move {
            let body = json!({"smiles": smiles, "fingerprint": true});
            let (s, v) = call(&e, "POST", "/v1/molecule", Some(body)).await;
            assert_eq!(s, StatusCode::OK);
            let hex = v["fingerprint"].as_str().unwrap().to_string();
            let bytes: Vec<u8> = (0..hex.len() / 2)
                .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
                .collect();
            let set: u32 = bytes.iter().map(|b| b.count_ones()).sum();
            assert_eq!(v["fingerprint_bits_set"], set);
            bytes
        }
    };
    let (_, hits) = call(
        &e,
        "POST",
        "/v1/similarity",
        Some(json!({"smiles": "CC(=O)Oc1ccccc1C(=O)O", "k": 5})),
    )
    .await;
    let query = fingerprint("CC(=O)Oc1ccccc1C(=O)O".into()).await;
    for hit in hits["hits"].as_array().unwrap() {
        let other = fingerprint(hit["smiles"].as_str().unwrap().into()).await;
        let both: u32 = query
            .iter()
            .zip(&other)
            .map(|(a, b)| (a & b).count_ones())
            .sum();
        let any: u32 = query
            .iter()
            .zip(&other)
            .map(|(a, b)| (a | b).count_ones())
            .sum();
        assert_eq!(hit["score"], f64::from(both) / f64::from(any));
    }

    let (_, plain) = call(&e, "GET", "/v1/molecule?smiles=CCO", None).await;
    assert!(plain.get("fingerprint").is_none());
}

/// Sends one MCP message over HTTP with the given headers.
async fn mcp_post(headers: &[(&str, &str)], body: Value) -> (StatusCode, Value) {
    let app = mossflux_server::rest::router(engine(), &[]);
    let mut req = Request::builder().method("POST").uri("/mcp");
    for (name, value) in headers {
        req = req.header(*name, *value);
    }
    let res = app
        .oneshot(req.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

const STATELESS: &str = "2026-07-28";

fn stateless(method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": STATELESS,
        "io.modelcontextprotocol/clientCapabilities": {}
    });
    json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
}

#[tokio::test]
async fn mcp_without_a_handshake() {
    let version = ("mcp-protocol-version", STATELESS);
    let (s, v) = mcp_post(
        &[version, ("mcp-method", "server/discover")],
        stateless("server/discover", json!({})),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["result"]["resultType"], "complete");
    assert_eq!(v["result"]["supportedVersions"][0], STATELESS);
    assert_eq!(
        v["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
        "mossflux"
    );

    let (_, v) = mcp_post(
        &[version, ("mcp-method", "tools/list")],
        stateless("tools/list", json!({})),
    )
    .await;
    assert_eq!(v["result"]["cacheScope"], "public");
    for tool in v["result"]["tools"].as_array().unwrap() {
        assert_eq!(tool["annotations"]["readOnlyHint"], true, "{tool}");
        assert!(tool["title"].is_string(), "{tool}");
    }

    let call = stateless(
        "tools/call",
        json!({"name": "exact_search", "arguments": {"smiles": "OCC"}}),
    );
    let method = ("mcp-method", "tools/call");
    // "exact_search" as it is, and in the encoded form.
    for name in ["exact_search", "=?base64?ZXhhY3Rfc2VhcmNo?="] {
        let (s, v) = mcp_post(&[version, method, ("mcp-name", name)], call.clone()).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v["result"]["structuredContent"]["hits"][0]["id"], "M7");
    }
    for headers in [
        vec![version, method],
        vec![version, method, ("mcp-name", "get_molecule")],
        vec![method, ("mcp-name", "exact_search")],
    ] {
        let (s, v) = mcp_post(&headers, call.clone()).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
        assert_eq!(v["error"]["code"], -32020);
    }
}

#[tokio::test]
async fn mcp_refuses_what_it_cannot_serve() {
    let (s, v) = mcp_post(
        &[],
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {"_meta": {
            "io.modelcontextprotocol/protocolVersion": "1900-01-01"}}}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"]["code"], -32022);
    assert_eq!(v["error"]["data"]["requested"], "1900-01-01");

    // The header alone, or a request without the capabilities, is incomplete.
    let version = ("mcp-protocol-version", STATELESS);
    let mut bare = stateless("tools/list", json!({}));
    bare["params"]["_meta"]
        .as_object_mut()
        .unwrap()
        .remove("io.modelcontextprotocol/clientCapabilities");
    for body in [
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
        bare,
    ] {
        let (s, v) = mcp_post(&[version, ("mcp-method", "tools/list")], body).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
        assert_eq!(v["error"]["code"], -32602);
    }

    let (s, v) = mcp_post(
        &[version, ("mcp-method", "resources/list")],
        stateless("resources/list", json!({})),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(v["error"]["code"], -32601);
    // An older client takes a 404 for a server that is gone.
    let (s, _) = mcp_post(
        &[("mcp-protocol-version", "2025-06-18")],
        json!({"jsonrpc": "2.0", "id": 1, "method": "resources/list"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    let (_, v) = mcp_post(
        &[],
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
            "name": "similarity_search", "arguments": {"smiles": "CCO", "top_k": 3}}}),
    )
    .await;
    assert_eq!(v["result"]["isError"], true);
    let text = v["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("`top_k`") && text.contains("`k`"), "{text}");
}

#[tokio::test]
async fn mcp_batch_has_a_limit() {
    let batch = |n: usize| {
        let call = |id| {
            json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {
                "name": "exact_search", "arguments": {"smiles": "OCC"}}})
        };
        Value::Array((0..n).map(call).collect())
    };
    let (s, v) = mcp_post(&[], batch(16)).await;
    assert_eq!(s, StatusCode::OK);
    let replies = v.as_array().unwrap();
    assert_eq!(replies.len(), 16);
    for (id, r) in replies.iter().enumerate() {
        assert_eq!(r["id"], id);
        assert_eq!(r["result"]["structuredContent"]["hits"][0]["id"], "M7");
    }

    let (s, v) = mcp_post(&[], batch(17)).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"]["code"], -32600);
    let text = v["error"]["message"].as_str().unwrap();
    assert!(text.contains("17") && text.contains("16"), "{text}");
}

/// A client that reads only the body must learn what to change.
#[tokio::test]
async fn every_rest_error_is_json_that_says_what_to_change() {
    let e = engine();
    for (method, uri, body, status, says) in [
        ("GET", "/v1/search?q=CCO", None, 404, "/v1/search"),
        ("DELETE", "/v1/exact", None, 405, "use GET, POST"),
        ("GET", "/mcp", None, 405, "POST"),
        ("GET", "/v1/exact?smile=CCO", None, 400, "smiles"),
        ("GET", "/v1/similarity?smiles=CCO&top_k=3", None, 400, "`k`"),
        ("GET", "/v1/exact?smiles=[NH4+]", None, 400, "%2B"),
        (
            "GET",
            "/v1/substructure?smarts=indole",
            None,
            400,
            "not a compound name",
        ),
        (
            "GET",
            "/v1/formula?formula=water",
            None,
            400,
            "not a compound name",
        ),
        (
            "GET",
            "/v1/similarity?smiles=CCO&k=0",
            None,
            400,
            "from 1 to 10000",
        ),
        ("GET", "/v1/exact?smiles=CCO&format=xml", None, 400, "tsv"),
        (
            "GET",
            "/v1/exact?smiles=aspirin",
            None,
            400,
            "not a compound name",
        ),
        ("GET", "/v1/exact?smiles=CCO&db=nope", None, 404, "use test"),
        (
            "GET",
            "/v1/databases/test/molecules/m7",
            None,
            404,
            "case-sensitive",
        ),
        (
            "GET",
            "/v1/exact?smiles=CCO&limit=10001",
            None,
            400,
            "offset",
        ),
        (
            "POST",
            "/v1/exact",
            Some(json!({"q": "CCO"})),
            400,
            "smiles",
        ),
    ] {
        let (s, v) = call(&e, method, uri, body).await;
        assert_eq!(s.as_u16(), status, "{method} {uri}: {v}");
        let error = v["error"].as_str().unwrap_or_default();
        assert!(error.contains(says), "{method} {uri}: {v}");
    }
    let (s, v) = call(&e, "GET", "/robots.txt", None).await;
    assert_eq!(s, StatusCode::OK);
    assert!(v.as_str().unwrap().starts_with("User-agent: *"));
    let (s, _) = call(&e, "GET", "/llms.txt", None).await;
    assert_eq!(s, StatusCode::PERMANENT_REDIRECT);
}

#[tokio::test]
async fn a_reply_names_the_query_and_the_server_its_limits() {
    let e = engine();
    // An unencoded `#` ends the query string: the reply shows what arrived.
    for (uri, query) in [
        ("/v1/exact?smiles=CCO", "CCO"),
        ("/v1/similarity?smiles=CC%23N", "CC#N"),
        ("/v1/substructure?smarts=C&format=json", "C"),
        ("/v1/formula?format=json&formula=C2H6O", "C2H6O"),
    ] {
        let (s, v) = call(&e, "GET", uri, None).await;
        assert_eq!(s, StatusCode::OK, "{uri}: {v}");
        assert_eq!(v["query"], query);
    }
    let (_, v) = call(&e, "GET", "/", None).await;
    assert_eq!(v["limits"]["max_hits"], 10_000);
    assert_eq!(v["limits"]["max_timeout_ms"], 60_000);
}

#[test]
fn k_with_a_threshold_applies_both() {
    let db = database();
    let q = "CC(=O)Oc1ccccc1C(=O)O";
    let near = db
        .similarity(q, None, Some(5), Metric::Tanimoto, 0, 5)
        .unwrap();
    let cut = near.hits[2].score;
    let both = db
        .similarity(q, Some(cut), Some(5), Metric::Tanimoto, 0, 5)
        .unwrap();
    let want: Vec<&str> = near
        .hits
        .iter()
        .filter(|h| h.score >= cut)
        .map(|h| h.id.as_str())
        .collect();
    let got: Vec<&str> = both.hits.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(got, want);
    assert_eq!(both.count as usize, want.len());
    assert!(want.len() < 5);
}

/// site/openapi.json describes this server: each example works, each reply has
/// only the fields it names, and the server knows each field of a request.
#[tokio::test]
async fn the_openapi_file_describes_the_server() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../site/openapi.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        return; // the published crate has no website
    };
    let api: Value = serde_json::from_str(&text).unwrap();
    let e = engine();
    let mut checked = 0;
    for (path, methods) in api["paths"].as_object().unwrap() {
        let Some(post) = methods.get("post") else {
            continue;
        };
        let body = &post["requestBody"]["content"]["application/json"];
        let (s, reply) = call(&e, "POST", path, Some(body["example"].clone())).await;
        assert_eq!(s, StatusCode::OK, "{path}: {reply}");
        let name = post["responses"]["200"]["content"]["application/json"]["schema"]["$ref"]
            .as_str()
            .unwrap()
            .rsplit('/')
            .next()
            .unwrap();
        let named = api["components"]["schemas"][name]["properties"]
            .as_object()
            .unwrap();
        for field in reply.as_object().unwrap().keys() {
            assert!(
                named.contains_key(field),
                "{path}: the file does not name {field}"
            );
        }

        let (_, refusal) = call(&e, "POST", path, Some(json!({"no_such_field": 1}))).await;
        let refusal = refusal["error"].as_str().unwrap();
        let fields = body["schema"]["properties"].as_object().unwrap();
        for field in fields.keys() {
            assert!(
                refusal.contains(&format!("`{field}`")),
                "{path}: {field}: {refusal}"
            );
        }
        // The refusal names the unknown field and each known one, in backticks.
        assert_eq!(
            refusal.matches('`').count() / 2,
            fields.len() + 1,
            "{path}: {refusal}"
        );
        checked += 1;
    }
    assert_eq!(checked, 5);
}
