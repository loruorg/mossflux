//! `mossflux similarity`: exact similarity search over a SMILES file, for query
//! molecules given as SMILES. It uses the fingerprints of the server, so both
//! give the same scores.

use std::io::Write;
use std::time::Instant;

use mossflux_index::Arena;
use mossflux_substruct::fingerprint::{ecfp4, DEFAULT_BITS};
use mossflux_substruct::parse_smiles;
use rayon::prelude::*;

use crate::substruct_search::{bad_smiles, keep_parsed, pool, read_file, Answers, CorpusArgs};
use crate::{fmt_int, metric_from, CliError};

/// Arguments for `mossflux similarity`.
#[derive(clap::Args)]
pub struct SimilarityArgs {
    #[command(flatten)]
    pub corpus: CorpusArgs,
    /// The query molecule, as SMILES. Repeat for several.
    #[arg(short = 'q', long = "query", required = true)]
    pub query: Vec<String>,
    /// Return every row with score >= t. Default: 0.7, or none with --knn.
    #[arg(short, long)]
    pub threshold: Option<f64>,
    /// Return the k nearest rows. With --threshold, only those of them at or
    /// above it. Ties go to the lower popcount, then the earlier row.
    #[arg(short, long)]
    pub knn: Option<usize>,
    /// Coefficient: tanimoto (default), dice, cosine or tversky.
    #[arg(long, default_value = "tanimoto")]
    pub metric: String,
    /// Tversky weight on the query's own bits.
    #[arg(long, default_value_t = 1.0)]
    pub alpha: f64,
    /// Tversky weight on the target's own bits. Below alpha, the search favours
    /// targets that contain the query.
    #[arg(long, default_value_t = 1.0)]
    pub beta: f64,
    /// Print only the hit count of each query.
    #[arg(long, default_value_t = false)]
    pub count: bool,
}

/// Entry point for `mossflux similarity`.
pub fn run(a: SimilarityArgs, out: &mut impl Write) -> Result<(), CliError> {
    // Check every query before the build, so a typo fails fast.
    let queries: Vec<Vec<u64>> = a
        .query
        .iter()
        .map(|q| Ok(ecfp4(&parse_smiles(q).map_err(|e| bad_smiles(q, &e))?)))
        .collect::<Result<_, CliError>>()?;
    if a.threshold.is_some_and(|t| !(t > 0.0 && t <= 1.0)) {
        return Err("--threshold must be above 0 and at most 1".into());
    }
    let metric = metric_from(&a.metric, a.alpha, a.beta)?;
    let pool = pool(&a.corpus)?;
    let rows = read_file(&a.corpus)?;

    let t = Instant::now();
    let parsed: Vec<Option<Vec<u64>>> = pool.install(|| {
        rows.par_iter()
            .map(|r| parse_smiles(&r.smiles).ok().map(|g| ecfp4(&g)))
            .collect()
    });
    let (kept, prints) = keep_parsed(&a.corpus, &rows, parsed)?;
    let n = kept.len();
    let (arena, order) =
        Arena::build_with_order(DEFAULT_BITS, prints.concat(), vec![String::new(); n]);
    eprintln!(
        "indexed {} molecules in {:.2}s",
        fmt_int(n as u64),
        t.elapsed().as_secs_f64()
    );

    let answers = Answers::new(&a.corpus, a.count, true, &rows);
    answers.header(out)?;
    for (text, q) in a.query.iter().zip(&queries) {
        let t = Instant::now();
        let mut hits = pool.install(|| match a.knn {
            Some(k) => arena.search_knn_with(q, k, metric),
            None => arena.search_threshold_with(q, a.threshold.unwrap_or(0.7), metric),
        });
        if let (Some(_), Some(t)) = (a.knn, a.threshold) {
            hits.retain(|h| h.score >= t);
        }
        // Best first, then the order of the file.
        let mut hits: Vec<(usize, f64)> = hits
            .iter()
            .map(|h| (kept[order[h.index as usize] as usize], h.score))
            .collect();
        hits.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.cmp(&y.0)));
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let found = hits.iter().map(|&(row, score)| (row, Some(score)));
        answers.write(out, text, hits.len(), found, ms)?;
    }
    Ok(())
}
