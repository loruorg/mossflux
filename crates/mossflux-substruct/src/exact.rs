//! Exact structure search: the rows that hold *the same molecule* as the query,
//! not merely a molecule that contains it.
//!
//! # What "the same molecule" means here
//!
//! Two molecules are the same when their hydrogen-suppressed graphs are
//! isomorphic with every label equal: element, aromaticity, formal charge,
//! total hydrogen count per atom, and bond order. Isotopes and stereochemistry
//! are not part of the comparison, because [`MolGraph`] does not carry them
//! (see [`crate::smiles`]).
//!
//! Hydrogens are compared as counts, never as nodes, so the spelling of a
//! molecule does not matter: `C`, `[CH4]` and `[H][C]([H])([H])[H]` are the same
//! molecule, as are a Kekulé and an aromatic benzene, because perception runs
//! first. `spelling_independence.rs` pins that for substructure search and
//! `exact.rs`'s own tests pin it here.
//!
//! # Why the answer is exact
//!
//! [`exact_query`] turns the query molecule into a [`QueryGraph`] over its heavy
//! atoms alone, with one predicate per atom (element and aromaticity, charge,
//! total H) and the exact order on each bond. A search then keeps row `r` when
//! all three hold:
//!
//! 1. `heavy_counts(r) == heavy_counts(query)`, both atoms and bonds,
//! 2. the query embeds in row `r` as a subgraph monomorphism.
//!
//! A monomorphism is injective, so with equal heavy-atom counts it is a
//! bijection on atoms, and with equal heavy-bond counts it is a bijection on
//! bonds as well: the row can hold no atom and no bond the query does not have.
//! The predicates pin the labels. So "match" and "same molecule" are the same
//! thing, which is what makes the result exactly the brute-force answer.
//!
//! The census early-accept shortcut must stay off for this query: it proves a
//! *containment*, which is weaker than what is being asked here.

use crate::compact::MatchMol;
use crate::graph::{AtomView, MolGraph};
use crate::query::{BondPred, Pred, QueryGraph, QueryGraphBuilder};

/// Largest per-atom hydrogen count an exact query can express. `av_explicit_h`
/// saturates at 255, so a count of 255 could stand for any larger number; an
/// exact query refuses it rather than risk a wrong answer.
pub const MAX_TOTAL_H: u32 = 254;

/// Why a molecule cannot be turned into an exact-structure query.
///
/// Both arms are limits, not answers: they refuse the query and never change a
/// result (see `docs/correctness.md`, invariant 13).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExactQueryError {
    /// An atom carries more than [`MAX_TOTAL_H`] hydrogens.
    TooManyHydrogens {
        /// The atom's index in the query molecule.
        atom: u32,
        /// Its total hydrogen count.
        count: u32,
    },
    /// Two bonds join the same pair of heavy atoms. A parsed SMILES never does
    /// this; the matchers assume at most one bond per pair.
    DuplicateBond {
        /// First endpoint, as a query-atom index.
        a: u32,
        /// Second endpoint.
        b: u32,
    },
    /// The molecule has no heavy atom, so there is nothing to match on: the
    /// comparison here suppresses hydrogens, and an empty graph embeds
    /// everywhere.
    NoHeavyAtoms,
}

impl core::fmt::Display for ExactQueryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ExactQueryError::TooManyHydrogens { atom, count } => write!(
                f,
                "atom {atom} carries {count} hydrogens, above the limit of {MAX_TOTAL_H} for an \
                 exact-structure query"
            ),
            ExactQueryError::DuplicateBond { a, b } => {
                write!(f, "atoms {a} and {b} are joined by more than one bond")
            }
            ExactQueryError::NoHeavyAtoms => {
                write!(f, "an exact-structure query needs at least one heavy atom")
            }
        }
    }
}

impl std::error::Error for ExactQueryError {}

/// Total hydrogens on atom `i`: implicit and bracket hydrogens plus bonded
/// `[H]` nodes, so the value does not depend on how the molecule was written.
#[inline]
fn total_h(mol: &MolGraph, i: u32) -> u32 {
    u32::from(mol.av_h_count(i)) + u32::from(mol.av_explicit_h(i))
}

/// Heavy (non-hydrogen) atom and heavy-heavy bond counts of a query molecule.
#[must_use]
pub fn heavy_counts_graph(mol: &MolGraph) -> (u32, u32) {
    let heavy = |i: usize| mol.element[i] != 1;
    let atoms = (0..mol.atom_count()).filter(|&i| heavy(i)).count();
    let bonds = mol
        .bonds
        .iter()
        .filter(|b| heavy(b.a as usize) && heavy(b.b as usize))
        .count();
    (atoms as u32, bonds as u32)
}

/// Heavy atom and heavy-heavy bond counts of an indexed molecule.
///
/// Each bond is seen from both endpoints, so the neighbour count is halved.
#[must_use]
pub fn heavy_counts(mol: &MatchMol) -> (u32, u32) {
    let mut atoms = 0u32;
    let mut ends = 0u32;
    for t in 0..mol.atom_count() as u32 {
        if mol.element(t) == 1 {
            continue;
        }
        atoms += 1;
        ends += mol
            .neighbors(t)
            .filter(|n| mol.element(n.atom) != 1)
            .count() as u32;
    }
    (atoms, ends / 2)
}

/// The query graph whose matches are exactly the molecules equal to `mol`,
/// together with `mol`'s `(heavy atoms, heavy bonds)` counts.
///
/// A caller must test both: the graph alone matches any molecule that *contains*
/// `mol`. See the [module docs](self).
///
/// # Errors
/// [`ExactQueryError`] if the molecule is outside what the query language can
/// express.
pub fn exact_query(mol: &MolGraph) -> Result<(QueryGraph, (u32, u32)), ExactQueryError> {
    let n = mol.atom_count();
    let heavy = |i: usize| mol.element[i] != 1;
    // Heavy atom index -> query atom index.
    let mut qid = vec![u32::MAX; n];
    let mut b = QueryGraphBuilder::new();
    for i in 0..n {
        if !heavy(i) {
            continue;
        }
        let iu = i as u32;
        let h = total_h(mol, iu);
        if h > MAX_TOTAL_H {
            return Err(ExactQueryError::TooManyHydrogens { atom: iu, count: h });
        }
        let element = if mol.is_aromatic(iu) {
            Pred::AromaticElement(mol.element[i])
        } else {
            Pred::Element(mol.element[i])
        };
        let pred = Pred::and(
            element,
            Pred::and(Pred::Charge(mol.charge[i]), Pred::TotalH(h as u8)),
        );
        qid[i] = b.add_atom(pred);
    }
    let mut bonds = 0u32;
    for bond in &mol.bonds {
        if !heavy(bond.a as usize) || !heavy(bond.b as usize) {
            continue;
        }
        let (qa, qb) = (qid[bond.a as usize], qid[bond.b as usize]);
        if b.has_bond(qa, qb) {
            return Err(ExactQueryError::DuplicateBond { a: qa, b: qb });
        }
        b.add_bond(qa, qb, BondPred::Order(bond.order));
        bonds += 1;
    }
    let atoms = b.atom_count() as u32;
    if atoms == 0 {
        return Err(ExactQueryError::NoHeavyAtoms);
    }
    Ok((b.finish(), (atoms, bonds)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::smiles::parse as parse_smiles;
    use crate::vf2::{matches as vf2_matches, Matcher, PlannedQuery};

    /// True when `target` is the same molecule as `query`, by the definition in
    /// the module docs. The slow, obvious form: no index, no screen.
    fn same_molecule(query: &str, target: &str) -> bool {
        let q = parse_smiles(query).expect("query parses");
        let t = parse_smiles(target).expect("target parses");
        let (qg, counts) = exact_query(&q).expect("query is expressible");
        heavy_counts_graph(&t) == counts && vf2_matches(&qg, &t)
    }

    #[test]
    fn spelling_does_not_matter() {
        for (a, b) in [
            ("C", "[CH4]"),
            ("C", "[H][C]([H])([H])[H]"),
            ("c1ccccc1", "C1=CC=CC=C1"),
            ("CC(=O)Oc1ccccc1C(=O)O", "OC(=O)c1ccccc1OC(C)=O"),
            ("[NH4+]", "[H][N+]([H])([H])[H]"),
            ("CCO", "OCC"),
            ("c1ccc2ccccc2c1", "C1=CC2=CC=CC=C2C=C1"),
        ] {
            assert!(same_molecule(a, b), "{a} should equal {b}");
            assert!(same_molecule(b, a), "{b} should equal {a}");
        }
    }

    #[test]
    fn different_molecules_do_not_match() {
        for (a, b) in [
            // A substructure is not a match.
            ("c1ccccc1", "c1ccc2ccccc2c1"),
            ("CCO", "CCOC"),
            ("C", "CC"),
            // Same skeleton, different hydrogen count or charge.
            ("CCO", "C=CO"),
            ("N", "[NH4+]"),
            ("[NH3+]C", "NC"),
            // Same formula, different connectivity.
            ("CCOCC", "CCCCO"),
            ("c1ccccc1O", "Oc1ccccc1C"),
            // Same atoms, different bond order.
            ("CC=CC", "CC#CC"),
        ] {
            assert!(!same_molecule(a, b), "{a} must not equal {b}");
            assert!(!same_molecule(b, a), "{b} must not equal {a}");
        }
    }

    #[test]
    fn salts_and_components_are_part_of_the_molecule() {
        assert!(same_molecule("CC(=O)[O-].[Na+]", "[Na+].CC(=O)[O-]"));
        // Dropping a component changes the molecule.
        assert!(!same_molecule("CC(=O)[O-].[Na+]", "CC(=O)[O-]"));
        assert!(!same_molecule("CC(=O)O", "CC(=O)O.CC(=O)O"));
        // Two copies of a component are not one.
        assert!(same_molecule("CC(=O)O.CC(=O)O", "CC(=O)O.CC(=O)O"));
    }

    #[test]
    fn heavy_counts_agree_between_the_two_forms() {
        for smiles in [
            "C",
            "CCO",
            "[H][C]([H])([H])[H]",
            "CC(=O)Oc1ccccc1C(=O)O",
            "CC(=O)[O-].[Na+]",
            "c1ccc2[nH]ccc2c1",
            "[Fe+2]",
        ] {
            let g = parse_smiles(smiles).expect("parses");
            let m = MatchMol::try_from_molgraph(&g).expect("fits");
            assert_eq!(
                heavy_counts(&m),
                heavy_counts_graph(&g),
                "heavy counts differ for {smiles}"
            );
        }
    }

    #[test]
    fn the_planned_query_agrees_with_the_oracle() {
        // The production matcher (MatchMol) and the reference walk (MolGraph)
        // must give the same verdict for an exact query.
        let corpus = [
            "C",
            "CC",
            "CCO",
            "OCC",
            "c1ccccc1",
            "C1=CC=CC=C1",
            "CC(=O)O",
            "[NH4+]",
            "N",
            "CC(=O)Oc1ccccc1C(=O)O",
            "c1ccc2ccccc2c1",
            "CC#CC",
            "CC=CC",
        ];
        let mut matcher = Matcher::new();
        for q in corpus {
            let qg = exact_query(&parse_smiles(q).unwrap()).unwrap().0;
            let planned = PlannedQuery::new(&qg);
            for t in corpus {
                let tg = parse_smiles(t).unwrap();
                let tm = MatchMol::try_from_molgraph(&tg).unwrap();
                assert_eq!(
                    matcher.matches(&planned, &tm),
                    vf2_matches(&qg, &tg),
                    "matcher and oracle disagree on {q} against {t}"
                );
            }
        }
    }

    #[test]
    fn a_hydrogen_count_above_the_limit_is_refused_not_guessed() {
        // Build a molecule with an impossible hydrogen count directly: the
        // parser's own limits make this unreachable from SMILES.
        use crate::graph::MolGraphBuilder;
        let mut b = MolGraphBuilder::new();
        b.add_atom(6, 0, 255, 0);
        let g = b.finish();
        assert_eq!(
            exact_query(&g),
            Err(ExactQueryError::TooManyHydrogens {
                atom: 0,
                count: 255
            })
        );
    }
}
