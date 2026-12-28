//! A locked query must still be answered exactly.
//!
//! The oracle parses the query, applies the same locks, and then asks the
//! brute-force matcher about every molecule in turn. `search_with_options` must
//! return that row set, which is invariant 6 of `docs/correctness.md` carried
//! over to the rewritten query.

use mossflux_substruct::{
    apply_query_options, brute_matches, parse_smarts, parse_smiles, QueryOptions, SearchLimits,
    SubstructIndex,
};

const CORPUS: &[&str] = &[
    "c1ccccc1",
    "Cc1ccccc1",
    "c1ccc2ccccc2c1",
    "c1ccc2cc3ccccc3cc2c1",
    "c1ccccc1-c1ccccc1",
    "Oc1ccccc1",
    "Oc1ccc2ccccc2c1",
    "c1ccncc1",
    "c1ccc2[nH]ccc2c1",
    "C1CCCCC1",
    "CCCCCC",
    "CCCCCCC",
    "C1CCCC1",
    "C1CC1",
    "CC(C)CC",
    "c1ccccc1CCCCCC",
    "C1CCCCC1CCCCCC",
    "O=C(O)c1ccccc1",
    "O=C(O)c1ccc2ccccc2c1",
    "CC(=O)Oc1ccccc1C(=O)O",
    "C1CCC2CCCCC2C1",
    "c1ccc(cc1)S(=O)(=O)N",
    "C1CCNCC1",
    "C1CCOCC1",
    "CN1CCCC1",
    "CCO",
    "CCOCC",
    "C1COC1",
    "c1cc2ccc3cccc4ccc(c1)c2c34",
    "CC1=CC=CC=C1",
];

const QUERIES: &[&str] = &[
    "c1ccccc1",
    "C1CCCCC1",
    "CCCCCC",
    "CCC",
    "Oc1ccccc1",
    "c1ccncc1",
    "[#6]1[#6][#6][#6][#6][#6]1",
    "C1CCC1",
    "c1ccc2ccccc2c1",
    "O=C(O)c1ccccc1",
    "CC",
    "[R]",
    "[!R]",
    "c1ccccc1C",
    "C1CC1",
];

fn options() -> Vec<QueryOptions> {
    vec![
        QueryOptions::default(),
        QueryOptions {
            lock_rings: true,
            lock_chains: false,
        },
        QueryOptions {
            lock_rings: false,
            lock_chains: true,
        },
        QueryOptions {
            lock_rings: true,
            lock_chains: true,
        },
    ]
}

#[test]
fn locked_search_equals_brute() {
    let index = SubstructIndex::from_smiles(CORPUS).expect("corpus indexes");
    let mols: Vec<_> = CORPUS
        .iter()
        .map(|s| parse_smiles(s).expect("row parses"))
        .collect();

    for &q in QUERIES {
        for opts in options() {
            let locked =
                apply_query_options(parse_smarts(q).expect("query parses"), opts).expect("locks");
            let want: Vec<u32> = mols
                .iter()
                .enumerate()
                .filter(|(_, m)| brute_matches(&locked, m))
                .map(|(i, _)| i as u32)
                .collect();
            let got = index
                .search_with_options(q, opts, SearchLimits::none())
                .unwrap_or_else(|e| panic!("search_with_options({q}, {opts:?}) failed: {e}"));
            assert_eq!(got, want, "query {q} with {opts:?}");
        }
    }
}

/// With no lock set, the option path and the plain path must agree exactly.
#[test]
fn no_lock_is_the_plain_search() {
    let index = SubstructIndex::from_smiles(CORPUS).expect("corpus indexes");
    for &q in QUERIES {
        assert_eq!(
            index
                .search_with_options(q, QueryOptions::default(), SearchLimits::none())
                .unwrap(),
            index.search(q).unwrap(),
            "query {q}"
        );
    }
}

/// A lock can only remove rows, never add one.
#[test]
fn a_lock_only_narrows_the_answer() {
    let index = SubstructIndex::from_smiles(CORPUS).expect("corpus indexes");
    for &q in QUERIES {
        let plain = index.search(q).unwrap();
        for opts in options() {
            let locked = index
                .search_with_options(q, opts, SearchLimits::none())
                .unwrap();
            assert!(
                locked.iter().all(|r| plain.contains(r)),
                "{q} with {opts:?} returned a row the plain search did not"
            );
        }
    }
}
