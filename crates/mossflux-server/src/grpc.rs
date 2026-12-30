//! gRPC service `mossflux.v1.Search` (see `proto/mossflux.proto`).

use std::sync::Arc;

use tonic::{Request, Response, Status};

use crate::{db, ApiError, Engine, ErrorKind};

/// Generated protobuf types and service stubs.
#[allow(missing_docs, clippy::all, clippy::pedantic)]
pub mod pb {
    tonic::include_proto!("mossflux.v1");
}

use pb::search_server::{Search, SearchServer};

impl From<ApiError> for Status {
    fn from(e: ApiError) -> Status {
        match e.kind {
            ErrorKind::BadRequest => Status::invalid_argument(e.error),
            ErrorKind::NotFound => Status::not_found(e.error),
            ErrorKind::Timeout => Status::deadline_exceeded(e.error),
            ErrorKind::Unavailable => Status::unavailable(e.error),
        }
    }
}

struct Service(Arc<Engine>);

/// The reply shared by exact and formula search.
fn rows(res: db::MatchResponse) -> pb::MatchResponse {
    pb::MatchResponse {
        hits: res
            .hits
            .into_iter()
            .map(|h| pb::Hit {
                id: h.id,
                smiles: h.smiles,
            })
            .collect(),
        count: res.count,
        took_us: res.took_us,
        total: res.total,
    }
}

fn opt<T: Default + PartialEq>(v: T) -> Option<T> {
    (v != T::default()).then_some(v)
}

#[tonic::async_trait]
impl Search for Service {
    async fn list_databases(
        &self,
        _: Request<pb::ListDatabasesRequest>,
    ) -> Result<Response<pb::ListDatabasesResponse>, Status> {
        let databases = self
            .0
            .databases()
            .into_iter()
            .map(|d| pb::Database {
                name: d.name,
                molecules: d.molecules,
                fingerprint_kind: d.fingerprint.kind.to_string(),
                fingerprint_bits: d.fingerprint.bits,
                skipped: d.skipped,
                build_ms: d.build_ms,
            })
            .collect();
        Ok(Response::new(pb::ListDatabasesResponse { databases }))
    }

    async fn similarity(
        &self,
        req: Request<pb::SimilarityRequest>,
    ) -> Result<Response<pb::SimilarityResponse>, Status> {
        let r = req.into_inner();
        let res = self
            .0
            .similarity(db::SimilarityRequest {
                db: opt(r.db),
                smiles: r.smiles,
                threshold: opt(r.threshold),
                k: opt(r.k as usize),
                limit: opt(r.limit as usize),
                offset: opt(r.offset as usize),
                metric: opt(r.metric),
                alpha: opt(r.alpha),
                beta: opt(r.beta),
            })
            .await?;
        Ok(Response::new(pb::SimilarityResponse {
            hits: res
                .hits
                .into_iter()
                .map(|h| pb::SimilarityHit {
                    id: h.id,
                    smiles: h.smiles,
                    score: h.score,
                })
                .collect(),
            count: res.count,
            took_us: res.took_us,
            scanned: res.scanned,
            total: res.total,
            metric: res.metric.to_string(),
        }))
    }

    async fn substructure(
        &self,
        req: Request<pb::SubstructureRequest>,
    ) -> Result<Response<pb::SubstructureResponse>, Status> {
        let r = req.into_inner();
        let res = self
            .0
            .substructure(db::SubstructureRequest {
                db: opt(r.db),
                smarts: r.smarts,
                limit: opt(r.limit as usize),
                offset: opt(r.offset as usize),
                timeout_ms: opt(u64::from(r.timeout_ms)),
                lock_rings: opt(r.lock_rings),
                lock_chains: opt(r.lock_chains),
            })
            .await?;
        Ok(Response::new(pb::SubstructureResponse {
            hits: res
                .hits
                .into_iter()
                .map(|h| pb::Hit {
                    id: h.id,
                    smiles: h.smiles,
                })
                .collect(),
            count: res.count,
            took_us: res.took_us,
            screened: res.screened,
            total: res.total,
        }))
    }

    async fn exact(
        &self,
        req: Request<pb::ExactRequest>,
    ) -> Result<Response<pb::MatchResponse>, Status> {
        let r = req.into_inner();
        let res = self
            .0
            .exact(db::ExactRequest {
                db: opt(r.db),
                smiles: r.smiles,
                limit: opt(r.limit as usize),
                offset: opt(r.offset as usize),
                timeout_ms: opt(u64::from(r.timeout_ms)),
            })
            .await?;
        Ok(Response::new(rows(res)))
    }

    async fn formula(
        &self,
        req: Request<pb::FormulaRequest>,
    ) -> Result<Response<pb::MatchResponse>, Status> {
        let r = req.into_inner();
        let res = self
            .0
            .formula(db::FormulaRequest {
                db: opt(r.db),
                formula: r.formula,
                limit: opt(r.limit as usize),
                offset: opt(r.offset as usize),
            })
            .await?;
        Ok(Response::new(rows(res)))
    }

    async fn molecule(
        &self,
        req: Request<pb::MoleculeRequest>,
    ) -> Result<Response<pb::MoleculeResponse>, Status> {
        let r = req.into_inner();
        let m = self.0.molecule(&db::MoleculeRequest {
            smiles: r.smiles,
            fingerprint: Some(r.fingerprint),
        })?;
        Ok(Response::new(pb::MoleculeResponse {
            formula: m.formula,
            weight: m.weight,
            atoms: m.atoms,
            heavy_atoms: m.heavy_atoms,
            bonds: m.bonds,
            rings: m.rings,
            aromatic_atoms: m.aromatic_atoms,
            fingerprint_bits_set: m.fingerprint_bits_set,
            fingerprint: m.fingerprint.unwrap_or_default(),
        }))
    }
}

/// The gRPC service over `engine`.
#[must_use]
pub fn service(engine: Arc<Engine>) -> SearchServer<impl Search> {
    SearchServer::new(Service(engine))
}
