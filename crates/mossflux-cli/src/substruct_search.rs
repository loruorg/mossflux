//! `mossflux substruct` — exact SMARTS substructure search over a SMILES file.
//!
//! The file is parsed and indexed once, in memory; every query then runs
//! [`mossflux_substruct::SubstructIndex::search`], whose answer equals the
//! brute-force oracle's. Rows whose SMILES does not parse are skipped and
//! reported on stderr, or fail the run with `--strict`.
//!
//! # Input columns
//!
//! A line is split on TAB when it contains one, otherwise on runs of spaces.
//! Columns are 1-based. When `--smiles-col` / `--id-col` are not given:
//!
//! 1. A `.smi`, `.smiles`, `.ism` or `.can` file (optionally `.gz`) uses the
//!    Daylight layout: SMILES in column 1, name in column 2.
//! 2. Otherwise, if the first line has a column named `smiles` or
//!    `canonical_smiles` (any case), that line is a header: that column holds the
//!    SMILES and the first other column holds the id. The ChEMBL chemreps file
//!    is this case.
//! 3. Otherwise a one-column line is a bare SMILES, and a line with two or more
//!    columns is `ID<sep>SMILES` (PubChem `CID-SMILES`).
//!
//! A row with no id (an unnamed `.smi` row, or `--id-col 0`) uses its 1-based
//! line number as its id. A row with no SMILES is an error that names the line:
//! it means the column layout is wrong.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use flate2::read::MultiGzDecoder;
use mossflux_server::input::NO_MOLECULE;
use mossflux_substruct::{
    parse_smarts, parse_smiles, FormulaCounts, FormulaIndex, FormulaQuery, QueryOptions,
    SearchError, SearchLimits, SubstructIndex,
};
use rayon::prelude::*;

use crate::{fmt_int, write_json, CliError, FormatArgs, OutputFormat};

/// The corpus flags shared by `substruct`, `exact` and `formula`.
#[derive(clap::Args)]
pub struct CorpusArgs {
    /// SMILES file (`.gz` is read transparently). See --smiles-col for the
    /// column rules.
    #[arg(short, long)]
    pub smiles: PathBuf,
    /// 1-based column that holds the SMILES. Default: auto (Daylight `.smi`
    /// layout, a `smiles` header column, or column 2 of a multi-column line).
    #[arg(long)]
    pub smiles_col: Option<usize>,
    /// 1-based column that holds the molecule id; 0 uses the line number.
    /// Default: auto (the column that is not the SMILES).
    #[arg(long)]
    pub id_col: Option<usize>,
    /// Maximum hits printed per query (the hit count is always exact).
    #[arg(short, long, default_value_t = 20)]
    pub limit: usize,
    /// Read at most this many molecule rows from the file.
    #[arg(long)]
    pub max_mols: Option<usize>,
    /// Fail if any row's SMILES does not parse (default: skip it and report).
    #[arg(long, default_value_t = false)]
    pub strict: bool,
    /// Worker threads for the build and the search (0 = all cores).
    #[arg(long, default_value_t = 0)]
    pub threads: usize,
    #[command(flatten)]
    pub format: FormatArgs,
}

/// Arguments for `mossflux substruct`.
#[derive(clap::Args)]
pub struct SubstructArgs {
    #[command(flatten)]
    pub corpus: CorpusArgs,
    /// SMARTS query. Repeat the flag to run several queries over one build.
    #[arg(short = 'q', long = "smarts", required_unless_present = "smarts_file")]
    pub smarts: Vec<String>,
    /// File of SMARTS queries, one per line. Blank lines and lines that start
    /// with `#` are skipped. Combines with --smarts.
    #[arg(long)]
    pub smarts_file: Option<PathBuf>,
    /// Print only the hit count of each query.
    #[arg(long, default_value_t = false)]
    pub count: bool,
    /// Give up on a query after this many seconds, with an error (never a
    /// partial hit list). Subgraph matching is NP-complete, so a short query can
    /// take exponential time. Default: no limit.
    #[arg(long)]
    pub timeout: Option<f64>,
    /// A ring of the query may not be part of a larger ring system in the hit,
    /// so benzene does not match naphthalene.
    #[arg(long, default_value_t = false)]
    pub lock_rings: bool,
    /// A chain atom of the query may not be a ring atom in the hit, so hexane
    /// does not match cyclohexane.
    #[arg(long, default_value_t = false)]
    pub lock_chains: bool,
}

/// Arguments for `mossflux exact`.
#[derive(clap::Args)]
pub struct ExactArgs {
    #[command(flatten)]
    pub corpus: CorpusArgs,
    /// The molecule to look for, as SMILES. Repeat for several.
    #[arg(short = 'q', long = "query", required = true)]
    pub query: Vec<String>,
    /// Print only the hit count of each query.
    #[arg(long, default_value_t = false)]
    pub count: bool,
    /// Give up on a query after this many seconds. Default: no limit.
    #[arg(long)]
    pub timeout: Option<f64>,
}

/// Arguments for `mossflux formula`.
#[derive(clap::Args)]
pub struct FormulaArgs {
    #[command(flatten)]
    pub corpus: CorpusArgs,
    /// The formula pattern, for example `C9H8O4`, `C6H6O2-4` or `C6H4X2`.
    /// Repeat for several.
    #[arg(short = 'q', long = "query", required = true)]
    pub query: Vec<String>,
    /// Print only the hit count of each query.
    #[arg(long, default_value_t = false)]
    pub count: bool,
}

/// One molecule row as read from the file.
pub(crate) struct Row {
    /// 1-based line number in the file, for error messages.
    line: usize,
    id: String,
    pub(crate) smiles: String,
}

/// Which columns hold the id and the SMILES (0-based; `None` id = line number).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Columns {
    smiles: usize,
    id: Option<usize>,
}

/// Splits a line on TAB when it has one, else on runs of spaces.
fn fields(line: &str) -> Vec<&str> {
    if line.contains('\t') {
        line.split('\t').collect()
    } else {
        line.split(' ').filter(|f| !f.is_empty()).collect()
    }
}

/// True for the Daylight SMILES file extensions, with or without `.gz`.
fn is_daylight_smi(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let name = name.strip_suffix(".gz").unwrap_or(&name);
    [".smi", ".smiles", ".ism", ".can"]
        .iter()
        .any(|ext| name.ends_with(ext))
}

/// Finds a `smiles` / `canonical_smiles` header column in `first`, if any.
fn header_smiles_col(first: &[&str]) -> Option<usize> {
    first.iter().position(|f| {
        let f = f.trim();
        f.eq_ignore_ascii_case("smiles") || f.eq_ignore_ascii_case("canonical_smiles")
    })
}

/// Resolves the column layout from the flags, the path and the first line.
/// Returns the layout and whether the first line is a header to skip.
fn resolve_columns(a: &CorpusArgs, first: &[&str]) -> Result<(Columns, bool), CliError> {
    let header = header_smiles_col(first);
    let to_zero = |c: usize, flag: &str| -> Result<usize, CliError> {
        c.checked_sub(1)
            .ok_or_else(|| CliError::from(format!("{flag} is 1-based; 0 is not a column")))
    };
    let smiles = match a.smiles_col {
        Some(c) => to_zero(c, "--smiles-col")?,
        None if is_daylight_smi(&a.smiles) => 0,
        None => match header {
            Some(c) => c,
            None if first.len() >= 2 => 1,
            None => 0,
        },
    };
    let id = match a.id_col {
        Some(0) => None,
        Some(c) => Some(c - 1),
        None if is_daylight_smi(&a.smiles) => Some(1),
        None => {
            if smiles == 0 {
                (first.len() >= 2).then_some(1)
            } else {
                Some(0)
            }
        }
    };
    if Some(smiles) == id {
        return Err("--smiles-col and --id-col name the same column".into());
    }
    Ok((Columns { smiles, id }, header.is_some()))
}

fn open_text(path: &Path) -> Result<Box<dyn BufRead>, CliError> {
    let file = std::fs::File::open(path).map_err(|e| format!("opening {path:?}: {e}"))?;
    let reader: Box<dyn Read> = if path.extension().is_some_and(|e| e == "gz") {
        Box::new(MultiGzDecoder::new(file))
    } else {
        Box::new(file)
    };
    Ok(Box::new(BufReader::with_capacity(1 << 20, reader)))
}

/// Reads the molecule rows. A line with no SMILES column is an error naming the
/// line: the column layout is wrong.
fn read_rows(a: &CorpusArgs) -> Result<Vec<Row>, CliError> {
    let path = &a.smiles;
    let max = a.max_mols.unwrap_or(usize::MAX);
    let mut rows = Vec::new();
    let mut layout: Option<Columns> = None;
    for (i, line) in open_text(path)?.lines().enumerate() {
        if rows.len() >= max {
            break;
        }
        let lineno = i + 1;
        let line = line.map_err(|e| format!("reading {path:?} line {lineno}: {e}"))?;
        let line = line.trim_end_matches(['\r', '\n']);
        if line.trim().is_empty() {
            continue;
        }
        let f = fields(line);
        let cols = match layout {
            Some(c) => c,
            None => {
                let (c, is_header) = resolve_columns(a, &f)?;
                layout = Some(c);
                if is_header {
                    continue;
                }
                c
            }
        };
        let smiles = f.get(cols.smiles).map(|s| s.trim()).unwrap_or("");
        if smiles.is_empty() {
            return Err(format!(
                "{path:?} line {lineno}: no SMILES in column {} (set --smiles-col)",
                cols.smiles + 1
            )
            .into());
        }
        // A row without an id takes its line number.
        let id = match cols.id.and_then(|c| f.get(c)).map(|s| s.trim()) {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => lineno.to_string(),
        };
        rows.push(Row {
            line: lineno,
            id,
            smiles: smiles.to_string(),
        });
    }
    if rows.is_empty() {
        return Err(format!("{path:?} holds no molecule rows").into());
    }
    Ok(rows)
}

/// Collects the queries from `--smarts` and `--smarts-file`, in that order.
fn read_queries(a: &SubstructArgs) -> Result<Vec<String>, CliError> {
    let mut queries = a.smarts.clone();
    if let Some(path) = &a.smarts_file {
        for (i, line) in open_text(path)?.lines().enumerate() {
            let line = line.map_err(|e| format!("reading {path:?} line {}: {e}", i + 1))?;
            let q = line.trim();
            if q.is_empty() || q.starts_with('#') {
                continue;
            }
            queries.push(q.to_string());
        }
    }
    if queries.is_empty() {
        return Err("no SMARTS queries given (use --smarts or --smarts-file)".into());
    }
    Ok(queries)
}

/// Writes the answer to each query of one run, in the format of the run.
pub(crate) struct Answers<'a> {
    rows: &'a [Row],
    format: OutputFormat,
    /// Hits written per query. `None` writes the count alone.
    limit: Option<usize>,
    scored: bool,
}

/// One hit, and one row of the JSON output.
#[derive(serde::Serialize)]
struct Hit<'a> {
    id: &'a str,
    smiles: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    score: Option<f64>,
}

#[derive(serde::Serialize)]
struct Answer<'a> {
    query: &'a str,
    count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    hits: Option<Vec<Hit<'a>>>,
}

impl<'a> Answers<'a> {
    pub(crate) fn new(a: &CorpusArgs, count_only: bool, scored: bool, rows: &'a [Row]) -> Self {
        Answers {
            rows,
            format: a.format.get(),
            limit: (!count_only).then_some(a.limit),
            scored,
        }
    }

    pub(crate) fn header(&self, out: &mut impl Write) -> Result<(), CliError> {
        if self.format == OutputFormat::Tsv {
            writeln!(
                out,
                "{}",
                match (self.limit, self.scored) {
                    (None, _) => "query\thits",
                    (Some(_), false) => "query\tid\tsmiles",
                    (Some(_), true) => "query\tid\tsmiles\tscore",
                }
            )?;
        }
        Ok(())
    }

    /// `found` has the input row and the score of each of the `count` hits, in
    /// the order to print.
    pub(crate) fn write(
        &self,
        out: &mut impl Write,
        query: &str,
        count: usize,
        found: impl Iterator<Item = (usize, Option<f64>)>,
        ms: f64,
    ) -> Result<(), CliError> {
        let hits: Vec<Hit<'_>> = found
            .take(self.limit.unwrap_or(0))
            .map(|(row, score)| Hit {
                id: &self.rows[row].id,
                smiles: &self.rows[row].smiles,
                score,
            })
            .collect();
        let summary = format!("{} hits for {query} in {ms:.3} ms", fmt_int(count as u64));
        match self.format {
            OutputFormat::Text => {
                match self.limit {
                    None => writeln!(out, "{summary}")?,
                    Some(_) => writeln!(out, "{summary} (showing {})", hits.len())?,
                }
                for h in hits {
                    match h.score {
                        Some(s) => writeln!(out, "  {s:.4}  {}  {}", h.id, h.smiles)?,
                        None => writeln!(out, "  {}  {}", h.id, h.smiles)?,
                    }
                }
            }
            OutputFormat::Tsv => {
                eprintln!("{summary}");
                if self.limit.is_none() {
                    writeln!(out, "{query}\t{count}")?;
                }
                for h in hits {
                    match h.score {
                        Some(s) => writeln!(out, "{query}\t{}\t{}\t{s}", h.id, h.smiles)?,
                        None => writeln!(out, "{query}\t{}\t{}", h.id, h.smiles)?,
                    }
                }
            }
            OutputFormat::Json => {
                let hits = self.limit.is_some().then_some(hits);
                write_json(out, &Answer { query, count, hits })?;
            }
        }
        Ok(())
    }
}

/// Input rows of the index rows `hits`, for [`Answers::write`].
fn input_rows<'a>(
    hits: &'a [u32],
    kept: &'a [usize],
) -> impl Iterator<Item = (usize, Option<f64>)> + 'a {
    hits.iter().map(|&h| (kept[h as usize], None))
}

/// Splits what was read from each row into the rows that parsed and their
/// values. Reports the others, or fails with `--strict`.
pub(crate) fn keep_parsed<T>(
    a: &CorpusArgs,
    rows: &[Row],
    parsed: Vec<Option<T>>,
) -> Result<(Vec<usize>, Vec<T>), CliError> {
    let mut kept = Vec::with_capacity(rows.len());
    let mut values = Vec::with_capacity(rows.len());
    let mut bad: Option<&Row> = None;
    for (i, v) in parsed.into_iter().enumerate() {
        match v {
            Some(v) => {
                kept.push(i);
                values.push(v);
            }
            None => bad = bad.or(Some(&rows[i])),
        }
    }
    if let Some(r) = bad {
        let detail = format!(
            "{} rows did not parse; first is line {} (id {})",
            fmt_int((rows.len() - kept.len()) as u64),
            r.line,
            r.id
        );
        if a.strict {
            return Err(format!("--strict: {detail}").into());
        }
        eprintln!("warning: {detail}");
    }
    if kept.is_empty() {
        return Err(NO_MOLECULE.into());
    }
    Ok((kept, values))
}

/// The message for a query SMILES that does not parse.
pub(crate) fn bad_smiles(q: &str, e: &dyn std::fmt::Display) -> CliError {
    format!("SMILES {q:?}: {e} (give a SMILES such as CCO, not a compound name)").into()
}

/// Entry point for `mossflux substruct`.
pub fn run(a: SubstructArgs, out: &mut impl Write) -> Result<(), CliError> {
    // Parse every query before the build, so a typo fails fast.
    let queries = read_queries(&a)?;
    for q in &queries {
        parse_smarts(q).map_err(|e| {
            format!("SMARTS {q:?}: {e} (give a SMARTS such as c1ccccc1, not a compound name)")
        })?;
    }
    let timeout = seconds(a.timeout)?;
    let opts = QueryOptions {
        lock_rings: a.lock_rings,
        lock_chains: a.lock_chains,
    };

    let (pool, rows, idx, kept) = build_corpus(&a.corpus)?;
    let answers = Answers::new(&a.corpus, a.count, false, &rows);
    answers.header(out)?;
    for q in &queries {
        let t = Instant::now();
        let limits = timeout.map_or(SearchLimits::none(), SearchLimits::timeout);
        let hits = pool
            .install(|| idx.search_with_options(q, opts, limits))
            .map_err(|e| match e {
                SearchError::Timeout => format!(
                    "SMARTS {q:?}: no answer within --timeout {}s",
                    a.timeout.unwrap_or_default()
                ),
                e => format!("SMARTS {q:?}: {e}"),
            })?;
        let ms = t.elapsed().as_secs_f64() * 1e3;
        answers.write(out, q, hits.len(), input_rows(&hits, &kept), ms)?;
    }
    Ok(())
}

/// A positive `--timeout` in seconds, or `None`.
fn seconds(t: Option<f64>) -> Result<Option<std::time::Duration>, CliError> {
    match t {
        None => Ok(None),
        Some(t) if t.is_finite() && t > 0.0 => Ok(Some(std::time::Duration::from_secs_f64(t))),
        Some(t) => Err(format!("--timeout must be a positive number of seconds, got {t}").into()),
    }
}

/// A thread pool, the rows of the file, the index over them, and the map from
/// index row to input row. Shared by `substruct` and `exact`.
fn build_corpus(
    a: &CorpusArgs,
) -> Result<(rayon::ThreadPool, Vec<Row>, SubstructIndex, Vec<usize>), CliError> {
    let pool = pool(a)?;
    let rows = read_file(a)?;

    let t = Instant::now();
    let smiles: Vec<&str> = rows.iter().map(|r| r.smiles.as_str()).collect();
    let (idx, skipped) = pool.install(|| SubstructIndex::from_smiles_with_errors(&smiles));
    drop(smiles);
    if let Some(first) = skipped.first() {
        let r = &rows[first.row];
        let detail = format!(
            "{} rows not indexed; first is line {} (id {}): {}",
            fmt_int(skipped.len() as u64),
            r.line,
            r.id,
            first.kind
        );
        if a.strict {
            return Err(format!("--strict: {detail}").into());
        }
        eprintln!("warning: {detail}");
    }
    // Index row i is the i-th input row that was not skipped.
    let mut kept: Vec<usize> = Vec::with_capacity(idx.len());
    let mut bad = skipped.iter().map(|e| e.row).peekable();
    for i in 0..rows.len() {
        if bad.peek() == Some(&i) {
            bad.next();
        } else {
            kept.push(i);
        }
    }
    debug_assert_eq!(kept.len(), idx.len());
    if kept.is_empty() {
        return Err(NO_MOLECULE.into());
    }
    eprintln!(
        "indexed {} molecules in {:.2}s",
        fmt_int(idx.len() as u64),
        t.elapsed().as_secs_f64()
    );
    Ok((pool, rows, idx, kept))
}

/// The worker pool named by `--threads`.
pub(crate) fn pool(a: &CorpusArgs) -> Result<rayon::ThreadPool, CliError> {
    if a.threads == 0 {
        rayon::ThreadPoolBuilder::new().build()
    } else {
        rayon::ThreadPoolBuilder::new()
            .num_threads(a.threads)
            .build()
    }
    .map_err(|e| e.to_string().into())
}

/// Reads the molecule rows and reports the time.
pub(crate) fn read_file(a: &CorpusArgs) -> Result<Vec<Row>, CliError> {
    let t = Instant::now();
    let rows = read_rows(a)?;
    eprintln!(
        "read {} rows from {:?} in {:.2}s",
        fmt_int(rows.len() as u64),
        a.smiles,
        t.elapsed().as_secs_f64()
    );
    Ok(rows)
}

/// Entry point for `mossflux exact`: the rows holding the query molecule
/// itself.
pub fn run_exact(a: ExactArgs, out: &mut impl Write) -> Result<(), CliError> {
    // Parse every query before the build, so a typo fails fast.
    for q in &a.query {
        parse_smiles(q).map_err(|e| bad_smiles(q, &e))?;
    }
    let timeout = seconds(a.timeout)?;
    let (pool, rows, idx, kept) = build_corpus(&a.corpus)?;

    let answers = Answers::new(&a.corpus, a.count, false, &rows);
    answers.header(out)?;
    for q in &a.query {
        let t = Instant::now();
        let limits = timeout.map_or(SearchLimits::none(), SearchLimits::timeout);
        let hits = pool
            .install(|| idx.exact_search(q, limits))
            .map_err(|e| format!("SMILES {q:?}: {e}"))?;
        let ms = t.elapsed().as_secs_f64() * 1e3;
        answers.write(out, q, hits.len(), input_rows(&hits, &kept), ms)?;
    }
    Ok(())
}

/// Entry point for `mossflux formula`.
///
/// A formula search needs element counts only, so this builds no substructure
/// index: it parses each row once and keeps its counts.
pub fn run_formula(a: FormulaArgs, out: &mut impl Write) -> Result<(), CliError> {
    let queries: Vec<FormulaQuery> = a
        .query
        .iter()
        .map(|q| {
            FormulaQuery::parse(q).map_err(|e| {
                CliError::from(format!(
                    "formula {q:?}: {e} (give a formula such as C9H8O4, not a compound name)"
                ))
            })
        })
        .collect::<Result<_, _>>()?;
    let pool = pool(&a.corpus)?;
    let rows = read_file(&a.corpus)?;

    let t = Instant::now();
    let parsed: Vec<Option<FormulaCounts>> = pool.install(|| {
        rows.par_iter()
            .map(|r| parse_smiles(&r.smiles).ok().map(|g| FormulaCounts::of(&g)))
            .collect()
    });
    let (kept, counts) = keep_parsed(&a.corpus, &rows, parsed)?;
    let index = FormulaIndex::from_counts(counts);
    eprintln!(
        "counted {} molecules in {:.2}s",
        fmt_int(index.len() as u64),
        t.elapsed().as_secs_f64()
    );

    let answers = Answers::new(&a.corpus, a.count, false, &rows);
    answers.header(out)?;
    for (text, q) in a.query.iter().zip(&queries) {
        let t = Instant::now();
        let hits = pool.install(|| index.search(q));
        let ms = t.elapsed().as_secs_f64() * 1e3;
        answers.write(out, text, hits.len(), input_rows(&hits, &kept), ms)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(path: &str, smiles_col: Option<usize>, id_col: Option<usize>) -> CorpusArgs {
        CorpusArgs {
            smiles: PathBuf::from(path),
            smiles_col,
            id_col,
            limit: 20,
            max_mols: None,
            strict: false,
            threads: 1,
            format: FormatArgs {
                format: OutputFormat::Text,
                json: false,
            },
        }
    }

    fn cols(smiles: usize, id: Option<usize>) -> Columns {
        Columns { smiles, id }
    }

    #[test]
    fn splits_on_tab_first_then_spaces() {
        assert_eq!(fields("a\tb c\td"), vec!["a", "b c", "d"]);
        assert_eq!(fields("CCO  ethanol"), vec!["CCO", "ethanol"]);
        assert_eq!(fields("CCO"), vec!["CCO"]);
    }

    #[test]
    fn chembl_header_selects_named_column() {
        let first = fields("chembl_id\tcanonical_smiles\tstandard_inchi\tstandard_inchi_key");
        let (c, header) = resolve_columns(&args("chembl.txt.gz", None, None), &first).unwrap();
        assert_eq!(c, cols(1, Some(0)));
        assert!(header);
    }

    #[test]
    fn daylight_extension_puts_smiles_first() {
        let first = fields("c1ccccc1 benzene");
        for p in ["x.smi", "x.SMI.gz", "x.smiles", "x.ism", "x.can"] {
            let (c, header) = resolve_columns(&args(p, None, None), &first).unwrap();
            assert_eq!(c, cols(0, Some(1)), "{p}");
            assert!(!header, "{p}");
        }
    }

    #[test]
    fn headerless_layouts() {
        let a = args("x.tsv", None, None);
        assert_eq!(
            resolve_columns(&a, &fields("123\tCCO")).unwrap(),
            (cols(1, Some(0)), false)
        );
        assert_eq!(
            resolve_columns(&a, &fields("CCO")).unwrap(),
            (cols(0, None), false)
        );
    }

    #[test]
    fn explicit_columns_override_and_validate() {
        let first = fields("CCO\tx\t42");
        let (c, _) = resolve_columns(&args("x.tsv", Some(1), Some(3)), &first).unwrap();
        assert_eq!(c, cols(0, Some(2)));
        let (c, _) = resolve_columns(&args("x.tsv", Some(1), Some(0)), &first).unwrap();
        assert_eq!(c, cols(0, None), "--id-col 0 means line numbers");
        assert!(resolve_columns(&args("x.tsv", Some(0), None), &first).is_err());
        assert!(resolve_columns(&args("x.tsv", Some(2), Some(2)), &first).is_err());
    }
}
