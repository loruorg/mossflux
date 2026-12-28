//! Query options: ring and chain locks.
//!
//! A chemist drawing benzene often means benzene, not "any molecule with a
//! benzene in it, naphthalene included". These two switches say so, and they do
//! it by rewriting the query graph before the search, not by changing the
//! matcher:
//!
//! * **Lock rings.** Every query atom that lies on a ring of the query must map
//!   onto a target atom with the same number of ring bonds. A benzene query
//!   then misses naphthalene, whose two fusion atoms carry three ring bonds,
//!   and still finds the benzene ring of biphenyl, whose atoms carry two.
//! * **Lock chains.** Every query atom that lies on no ring of the query must
//!   map onto a target atom that is in no ring. Hexane then misses cyclohexane.
//!
//! Both are ordinary SMARTS predicates: `x<n>` ([`Pred::RingBondCount`]) and
//! `!R` ([`Pred::InRing`] under [`Pred::Not`]). The rewritten query runs through
//! the same screen, census and matcher as any other, so it keeps the exactness
//! guarantee of [`crate::index`]: the answer is what the brute-force oracle
//! returns *for the rewritten query*. `tests/query_options.rs` pins that.
//!
//! Which query bonds are ring bonds is decided here, on the query alone, by
//! finding its bridges: a bond is a ring bond when it lies on a cycle, that is
//! when it is not a bridge.

use crate::query::{Pred, QueryGraph};

/// Ring and chain locks for one query. All off by default, which is plain
/// SMARTS behaviour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QueryOptions {
    /// A ring atom of the query must have the same number of ring bonds in the
    /// target, so a ring cannot be part of a larger ring system.
    pub lock_rings: bool,
    /// A chain atom of the query must not be in a ring in the target.
    pub lock_chains: bool,
}

impl QueryOptions {
    /// True when no lock is set, so the query is used as written.
    #[must_use]
    pub fn is_empty(self) -> bool {
        !self.lock_rings && !self.lock_chains
    }
}

/// Why a query cannot carry the locks it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OptionsError {
    /// An atom lies on more than 255 ring bonds, which `x<n>` cannot express.
    /// A limit, so the query is refused rather than answered loosely.
    TooManyRingBonds {
        /// The query atom's index.
        atom: u32,
        /// Its ring-bond count.
        count: usize,
    },
}

impl core::fmt::Display for OptionsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            OptionsError::TooManyRingBonds { atom, count } => write!(
                f,
                "query atom {atom} lies on {count} ring bonds, above the limit of 255 for a \
                 ring lock"
            ),
        }
    }
}

impl std::error::Error for OptionsError {}

/// Per bond: true when the bond lies on a cycle of the query graph.
///
/// Bridges are found with Tarjan's low-link test, iteratively: a query may hold
/// 2,048 atoms, and recursion over hostile input is how stacks overflow.
fn ring_bonds(q: &QueryGraph) -> Vec<bool> {
    let n = q.atom_count();
    let mut on_cycle = vec![false; q.bond_count()];
    let mut disc = vec![u32::MAX; n];
    let mut low = vec![u32::MAX; n];
    let mut timer = 0u32;
    // DFS frame: the atom, the bond we entered it by, and how many of its
    // incident bonds we have walked.
    let mut stack: Vec<(u32, u32, usize)> = Vec::new();

    for root in 0..n as u32 {
        if disc[root as usize] != u32::MAX {
            continue;
        }
        disc[root as usize] = timer;
        low[root as usize] = timer;
        timer += 1;
        stack.push((root, u32::MAX, 0));
        while let Some(&(atom, in_bond, next)) = stack.last() {
            let top = stack.len() - 1;
            let incident = &q.incident[atom as usize];
            if next < incident.len() {
                stack[top].2 += 1;
                let bi = incident[next];
                if bi == in_bond {
                    continue; // the bond we came in by, not a back edge
                }
                let bond = &q.bonds[bi as usize];
                let other = if bond.a == atom { bond.b } else { bond.a };
                if disc[other as usize] == u32::MAX {
                    disc[other as usize] = timer;
                    low[other as usize] = timer;
                    timer += 1;
                    stack.push((other, bi, 0));
                } else {
                    // Back edge: it closes a cycle, so it is a ring bond.
                    on_cycle[bi as usize] = true;
                    let d = disc[other as usize];
                    let l = &mut low[atom as usize];
                    *l = (*l).min(d);
                }
            } else {
                stack.pop();
                if let Some(&(parent, _, _)) = stack.last() {
                    let child_low = low[atom as usize];
                    let p = &mut low[parent as usize];
                    *p = (*p).min(child_low);
                    // The tree bond is a bridge when the subtree cannot reach
                    // the parent or higher; otherwise it lies on a cycle.
                    if child_low <= disc[parent as usize] {
                        on_cycle[in_bond as usize] = true;
                    }
                }
            }
        }
    }
    on_cycle
}

/// `query` with the locks in `opts` added to its atom predicates.
///
/// Without any lock the query comes back unchanged.
///
/// # Errors
/// [`OptionsError`] when a lock cannot be expressed for this query.
pub fn apply(mut query: QueryGraph, opts: QueryOptions) -> Result<QueryGraph, OptionsError> {
    if opts.is_empty() {
        return Ok(query);
    }
    let on_cycle = ring_bonds(&query);
    for atom in 0..query.atom_count() {
        let count = query.incident[atom]
            .iter()
            .filter(|&&bi| on_cycle[bi as usize])
            .count();
        let lock = if count > 0 {
            if !opts.lock_rings {
                continue;
            }
            let n = u8::try_from(count).map_err(|_| OptionsError::TooManyRingBonds {
                atom: atom as u32,
                count,
            })?;
            Pred::RingBondCount(n)
        } else {
            if !opts.lock_chains {
                continue;
            }
            Pred::not(Pred::InRing)
        };
        let old = core::mem::replace(&mut query.atoms[atom], Pred::Any);
        query.atoms[atom] = Pred::and(old, lock);
    }
    Ok(query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::smarts::parse as parse_smarts;
    use crate::smiles::parse as parse_smiles;
    use crate::vf2::matches as vf2_matches;

    fn locked(smarts: &str, opts: QueryOptions) -> QueryGraph {
        apply(parse_smarts(smarts).expect("query parses"), opts).expect("locks apply")
    }

    fn hits(smarts: &str, opts: QueryOptions, targets: &[&str]) -> Vec<bool> {
        let q = locked(smarts, opts);
        targets
            .iter()
            .map(|t| vf2_matches(&q, &parse_smiles(t).expect("target parses")))
            .collect()
    }

    const RINGS: QueryOptions = QueryOptions {
        lock_rings: true,
        lock_chains: false,
    };
    const CHAINS: QueryOptions = QueryOptions {
        lock_rings: false,
        lock_chains: true,
    };

    #[test]
    fn ring_bonds_are_the_bonds_on_a_cycle() {
        // Chain: no ring bond. Ring: every bond. Ring with a tail: all but one.
        assert_eq!(
            ring_bonds(&parse_smarts("CCC").unwrap()),
            vec![false, false]
        );
        assert_eq!(ring_bonds(&parse_smarts("C1CC1").unwrap()), vec![true; 3]);
        let tail = ring_bonds(&parse_smarts("C1CC1C").unwrap());
        assert_eq!(tail.iter().filter(|&&r| r).count(), 3);
        assert_eq!(tail.len(), 4);
        // Two rings sharing a bond: every bond is on a cycle.
        assert!(ring_bonds(&parse_smarts("c1ccc2ccccc2c1").unwrap())
            .iter()
            .all(|&r| r));
        // Two rings joined by a single bond: that bond is a bridge.
        let biphenyl = ring_bonds(&parse_smarts("c1ccccc1-c1ccccc1").unwrap());
        assert_eq!(biphenyl.iter().filter(|&&r| !r).count(), 1);
    }

    #[test]
    fn locked_rings_refuse_a_fused_system() {
        let targets = [
            "c1ccccc1",          // benzene itself
            "c1ccc2ccccc2c1",    // naphthalene: fusion atoms have three ring bonds
            "c1ccccc1-c1ccccc1", // biphenyl: two separate rings
            "Cc1ccccc1",         // toluene: substituted, still one ring
        ];
        assert_eq!(
            hits("c1ccccc1", QueryOptions::default(), &targets),
            vec![true, true, true, true],
            "without locks a benzene query matches every one"
        );
        assert_eq!(
            hits("c1ccccc1", RINGS, &targets),
            vec![true, false, true, true],
            "with rings locked, naphthalene is out"
        );
    }

    #[test]
    fn locked_chains_refuse_a_ring_atom() {
        let targets = ["CCCCCC", "C1CCCCC1", "CCCCCCC", "c1ccccc1CCCCCC"];
        assert_eq!(
            hits("CCCCCC", QueryOptions::default(), &targets),
            vec![true, true, true, true]
        );
        assert_eq!(
            hits("CCCCCC", CHAINS, &targets),
            vec![true, false, true, true],
            "with chains locked, cyclohexane is out"
        );
    }

    #[test]
    fn a_query_with_a_ring_and_a_tail_locks_each_part() {
        let both = QueryOptions {
            lock_rings: true,
            lock_chains: true,
        };
        // Phenol: ring atoms keep two ring bonds, the O must stay out of a ring.
        let targets = [
            "Oc1ccccc1",       // phenol
            "Oc1ccc2ccccc2c1", // naphthol: the ring is fused
            "C1CC1Oc1ccccc1",  // the O is still a chain atom here
            "Oc1ccccc1C",      // cresol
        ];
        assert_eq!(
            hits("Oc1ccccc1", both, &targets),
            vec![true, false, true, true]
        );
    }

    #[test]
    fn no_lock_leaves_the_query_alone() {
        let q = parse_smarts("c1ccccc1O").unwrap();
        assert_eq!(apply(q.clone(), QueryOptions::default()).unwrap(), q);
    }

    #[test]
    fn locks_compose_with_an_existing_predicate() {
        // The original predicate must still be enforced.
        let targets = ["c1ccncc1", "c1ccccc1"];
        assert_eq!(hits("c1ccncc1", RINGS, &targets), vec![true, false]);
    }
}
