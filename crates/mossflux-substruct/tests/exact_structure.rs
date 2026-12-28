//! `SubstructIndex::exact_search` must return exactly the rows a slow,
//! obvious comparison returns, over every query in a battery.
//!
//! The oracle here uses no index, no screen and no census: it walks the corpus
//! row by row and asks the reference matcher in `vf2::matches` whether the
//! exact query embeds, with the heavy-count equality that turns containment
//! into equality.

use mossflux_substruct::exact::{exact_query, heavy_counts_graph};
use mossflux_substruct::{parse_smiles, vf2_matches, ExactError, SearchLimits, SubstructIndex};

/// Molecules written in several ways, so the corpus holds repeats of the same
/// compound under different spellings.
fn corpus() -> Vec<&'static str> {
    let mut v = vec![
        // Aspirin, four spellings of one molecule.
        "CC(=O)Oc1ccccc1C(=O)O",
        "O=C(C)Oc1ccccc1C(=O)O",
        "OC(=O)c1ccccc1OC(C)=O",
        "CC(=O)OC1=CC=CC=C1C(=O)O",
        // Benzene twice, Kekulé and aromatic.
        "c1ccccc1",
        "C1=CC=CC=C1",
        // Things that contain benzene but are not benzene.
        "c1ccc2ccccc2c1",
        "Cc1ccccc1",
        "c1ccccc1O",
        "c1ccccc1N",
        // Small molecules and their bracket spellings.
        "C",
        "[CH4]",
        "[H][C]([H])([H])[H]",
        "CC",
        "CCO",
        "OCC",
        "[OH]CC",
        "CCOC",
        "CC(C)O",
        "N",
        "[NH3]",
        "[NH4+]",
        "[NH3+]C",
        "NC",
        "O",
        "[OH2]",
        // Charges, salts and multi-component records.
        "CC(=O)[O-].[Na+]",
        "[Na+].CC(=O)[O-]",
        "CC(=O)[O-]",
        "CC(=O)O",
        "Cl.CN",
        "CN",
        "[Cl-].[NH4+]",
        // Bond orders.
        "CC=CC",
        "CC#CC",
        "C=CC=C",
        "CCCC",
        // Rings and heteroaromatics.
        "c1ccncc1",
        "C1=CC=NC=C1",
        "c1ccc2[nH]ccc2c1",
        "c1ccoc1",
        "c1ccsc1",
        "C1CCCCC1",
        "C1CCCC1",
        // Halogens and heavier elements.
        "Clc1ccccc1",
        "Fc1ccccc1",
        "Brc1ccccc1",
        "Ic1ccccc1",
        "[Fe+2]",
        "[Zn]",
        "CS(=O)(=O)N",
        "CP(=O)(O)O",
        // Drug-like rows.
        "CN1C=NC2=C1C(=O)N(C)C(=O)N2C",
        "CC(C)Cc1ccc(cc1)C(C)C(=O)O",
        "CC(=O)Nc1ccc(O)cc1",
        "COc1ccc2cc(ccc2c1)C(C)C(=O)O",
        "CN1CCC[C@H]1c1cccnc1",
        "OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]1O",
    ];
    // Pad the corpus so the verify stage takes its parallel path too.
    let tail: Vec<&'static str> = vec![
        "CCCCCCCC",
        "CCCCCCCCC",
        "CCCCCCCCCC",
        "CCCCCCCCCCC",
        "CCN",
        "CCCN",
        "CCCCN",
        "CCCCCN",
        "CCO",
        "CCCO",
        "CCCCO",
        "CCCCCO",
        "c1ccccc1C",
        "c1ccccc1CC",
        "c1ccccc1CCC",
        "CC(=O)N",
        "CC(=O)NC",
        "CC(=O)NCC",
        "CC(N)=O",
        "NC(=O)C",
        "c1ccc(cc1)S(=O)(=O)N",
        "c1ccc(cc1)C#N",
        "c1ccc(cc1)[N+](=O)[O-]",
        "c1ccc(cc1)C(F)(F)F",
        "C1CCNCC1",
        "C1CCOCC1",
        "C1CCSCC1",
        "c1cnc2[nH]ccc2c1",
        "c1cc2ccccc2cc1",
        "CC(C)(C)c1ccccc1",
    ];
    v.extend(tail);
    for _ in 0..4 {
        let more: Vec<&'static str> = v.clone();
        v.extend(more);
        if v.len() > 600 {
            break;
        }
    }
    v
}

/// The slow answer: every row that is the same molecule as `query`.
fn brute_exact(rows: &[&str], query: &str) -> Vec<u32> {
    let q = parse_smiles(query).expect("query parses");
    let (qg, counts) = exact_query(&q).expect("query is expressible");
    rows.iter()
        .enumerate()
        .filter(|(_, smiles)| {
            let t = parse_smiles(smiles).expect("row parses");
            heavy_counts_graph(&t) == counts && vf2_matches(&qg, &t)
        })
        .map(|(i, _)| i as u32)
        .collect()
}

#[test]
fn exact_search_equals_brute() {
    let rows = corpus();
    let index = SubstructIndex::from_smiles(&rows).expect("corpus indexes");
    assert_eq!(index.len(), rows.len());

    // Every row is also a query: a molecule must always find itself.
    let mut queries: Vec<&str> = rows.clone();
    // Plus queries that are near misses of corpus rows.
    queries.extend([
        "c1ccc2ccccc2c1",
        "CCOCC",
        "CC(=O)OC",
        "[NH2-]",
        "CC(=O)[OH]",
        "C=CC",
        "c1ccc(cc1)Cl",
        "CCCCCCCCCCCC",
        "CN1C=NC2=C1C(=O)N(C)C(=O)N2",
    ]);

    for q in queries {
        let want = brute_exact(&rows, q);
        let got = index
            .exact_search(q, SearchLimits::none())
            .unwrap_or_else(|e| panic!("exact_search({q}) failed: {e}"));
        assert_eq!(got, want, "exact_search disagrees with brute force on {q}");
    }
}

#[test]
fn every_molecule_finds_itself_and_its_other_spellings() {
    let rows = corpus();
    let index = SubstructIndex::from_smiles(&rows).expect("corpus indexes");
    for (i, q) in rows.iter().enumerate() {
        let hits = index.exact_search(q, SearchLimits::none()).expect("search");
        assert!(
            hits.contains(&(i as u32)),
            "{q} (row {i}) did not find itself"
        );
    }
    // The four aspirin spellings are one molecule, so each query finds all four
    // (times the number of times the corpus repeats).
    let aspirin = index
        .exact_search("CC(=O)Oc1ccccc1C(=O)O", SearchLimits::none())
        .expect("search");
    let other = index
        .exact_search("OC(=O)c1ccccc1OC(C)=O", SearchLimits::none())
        .expect("search");
    assert_eq!(aspirin, other);
    assert!(
        aspirin.len() >= 4,
        "expected every spelling, got {aspirin:?}"
    );
}

#[test]
fn containment_is_not_equality() {
    let rows = ["c1ccc2ccccc2c1", "Cc1ccccc1", "c1ccccc1O"];
    let index = SubstructIndex::from_smiles(&rows).expect("indexes");
    // Benzene is inside all three rows and equal to none of them.
    assert_eq!(
        index
            .exact_search("c1ccccc1", SearchLimits::none())
            .unwrap(),
        Vec::<u32>::new()
    );
    assert_eq!(index.search("c1ccccc1").unwrap(), vec![0, 1, 2]);
    // Phenol is a row, and a census early accept must not make toluene one.
    assert_eq!(
        index
            .exact_search("c1ccccc1O", SearchLimits::none())
            .unwrap(),
        vec![2]
    );
    assert_eq!(
        index
            .exact_search("Oc1ccc(C)cc1", SearchLimits::none())
            .unwrap(),
        Vec::<u32>::new()
    );
}

#[test]
fn bad_input_is_refused_cleanly() {
    let index = SubstructIndex::from_smiles(&["CCO"]).expect("indexes");
    assert!(matches!(
        index.exact_search("C(C", SearchLimits::none()),
        Err(ExactError::Parse(_))
    ));
    assert!(matches!(
        index.exact_search("[H][H]", SearchLimits::none()),
        Err(ExactError::Query(_))
    ));
    // A SMARTS-only construct is not a SMILES.
    assert!(matches!(
        index.exact_search("[#6]", SearchLimits::none()),
        Err(ExactError::Parse(_))
    ));
}

#[test]
fn an_empty_index_answers_nothing() {
    let index = SubstructIndex::new();
    assert_eq!(
        index.exact_search("CCO", SearchLimits::none()).unwrap(),
        Vec::<u32>::new()
    );
}
