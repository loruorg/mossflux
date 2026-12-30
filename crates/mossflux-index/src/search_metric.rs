//! Threshold and kNN search under any [`Metric`].
//!
//! The Tanimoto paths in [`search`](crate::search) stay as they are: they carry
//! the hand-proved BitBound inequality and the benchmarked inner loop, and
//! [`Arena::search_threshold_with`] and [`Arena::search_knn_with`] hand
//! Tanimoto straight to them.
//!
//! Every other coefficient uses the bin filter described in
//! [`mossflux_core::metric`]: one binary search per popcount bin gives the
//! smallest intersection popcount that can reach the threshold, the scan keeps
//! the rows that reach it, and a bin no `c` can satisfy is skipped whole. The
//! verdict is the same as scoring every row and comparing with `t`, so the
//! answer equals a brute-force scan. `search_metric_equals_brute` in
//! `tests/metrics.rs` pins that for all four coefficients.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use mossflux_core::{intersection_popcount, Metric};

use crate::arena::Arena;
use crate::search::{query_popcount, Hit};

/// A kNN candidate ranked by its exact [`Metric::order_key`] fraction.
///
/// `Greater` means "ranks above": a higher fraction wins, and equal fractions
/// go to the lower row (lower popcount, then earlier input row), the same tie
/// rule as the Tanimoto kNN path.
#[derive(Clone, Copy)]
struct Ranked {
    num: u128,
    den: u128,
    index: u32,
    /// Target popcount, kept so the reported score costs no second pass.
    b: u32,
    /// Intersection popcount, kept for the same reason.
    c: u32,
}

/// Equality is rank equality, so it agrees with [`Ord`]. Row indices are
/// unique, so two different rows are never equal.
impl PartialEq for Ranked {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Ranked {}

impl PartialOrd for Ranked {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Ranked {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.num * other.den)
            .cmp(&(other.num * self.den))
            .then(other.index.cmp(&self.index))
    }
}

/// `lo / hi < num / den`, exactly.
#[inline]
fn frac_lt(lo: u128, hi: u128, num: u128, den: u128) -> bool {
    lo * den < num * hi
}

impl Arena {
    /// Every row whose `metric` score against `query` is at least `t`,
    /// unordered.
    ///
    /// Tanimoto is handled by [`search_threshold`](Arena::search_threshold) and
    /// keeps its exact semantics, edge cases included. For the other
    /// coefficients: `t <= 0` returns every row, `t > 1` and `t = NaN` return
    /// none, and an all-zero query scores 0 against every row.
    ///
    /// # Panics
    /// Panics if `query.len() != self.nwords()`.
    #[must_use]
    pub fn search_threshold_with(&self, query: &[u64], t: f64, metric: Metric) -> Vec<Hit> {
        let mut hits = Vec::new();
        self.visit_threshold_with(query, t, metric, |hit| hits.push(hit));
        hits
    }

    /// Count all hits at or above `t` and return up to `limit` by descending score.
    /// Equal scores use the smaller `tie_key(row)`, then the smaller arena row.
    /// The key must be consistent for the duration of the search.
    ///
    /// # Panics
    /// Panics if `query.len() != self.nwords()`.
    #[must_use]
    pub fn search_threshold_top_by(
        &self,
        query: &[u64],
        t: f64,
        metric: Metric,
        limit: usize,
        tie_key: impl Fn(u32) -> u32,
    ) -> (usize, Vec<Hit>) {
        let rank = |x: &Hit, y: &Hit| {
            y.score
                .total_cmp(&x.score)
                .then_with(|| tie_key(x.index).cmp(&tie_key(y.index)))
                .then(x.index.cmp(&y.index))
        };
        let mut count = 0;
        let mut hits = Vec::new();
        let mut cutoff = None;
        // After each partition, at least limit retained rows outrank every
        // discarded row. Later hits can only improve the cutoff.
        let batch = limit.saturating_mul(2);
        self.visit_threshold_with(query, t, metric, |hit| {
            count += 1;
            if limit == 0 || cutoff.is_some_and(|worst| !rank(&hit, &worst).is_lt()) {
                return;
            }
            hits.push(hit);
            if hits.len() == batch {
                let (_, worst, _) = hits.select_nth_unstable_by(limit - 1, rank);
                cutoff = Some(*worst);
                hits.truncate(limit);
            }
        });
        if hits.len() > limit {
            hits.select_nth_unstable_by(limit, rank);
            hits.truncate(limit);
        }
        hits.sort_unstable_by(rank);
        (count, hits)
    }

    fn visit_threshold_with(
        &self,
        query: &[u64],
        t: f64,
        metric: Metric,
        mut visit: impl FnMut(Hit),
    ) {
        if metric == Metric::Tanimoto {
            return self.visit_threshold(query, t, visit);
        }
        assert_eq!(query.len(), self.nwords(), "query width != arena width");
        if t.is_nan() || t > 1.0 {
            return;
        }
        let a = query_popcount(query, self.nbits());
        for b in 0..=self.nbits() as u32 {
            let (start, end) = self.bin_range(b as usize);
            if start == end {
                continue;
            }
            // No intersection popcount in this bin can reach t: skip the bin.
            let Some(c_min) = metric.min_intersection(a, b, t) else {
                continue;
            };
            for idx in start..end {
                let c = intersection_popcount(query, self.row(idx));
                if c >= c_min {
                    visit(Hit {
                        score: metric.score(a, b, c),
                        index: idx as u32,
                    });
                }
            }
        }
    }

    /// How many rows a threshold search under `metric` scores, that is the rows
    /// in the popcount bins the metric cannot rule out. The rest are skipped.
    ///
    /// `qpop` is the query popcount.
    #[must_use]
    pub fn band_candidate_count_with(&self, qpop: u32, t: f64, metric: Metric) -> u64 {
        if metric == Metric::Tanimoto {
            return self.band_candidate_count(qpop, t);
        }
        if t.is_nan() || t > 1.0 {
            return 0;
        }
        let mut rows = 0u64;
        for b in 0..=self.nbits() as u32 {
            if metric.min_intersection(qpop, b, t).is_some() {
                let (start, end) = self.bin_range(b as usize);
                rows += (end - start) as u64;
            }
        }
        rows
    }

    /// The `k` nearest rows under `metric`, best first.
    ///
    /// Ranking uses exact integer fractions, so a tie is broken by the row
    /// (lower popcount, then earlier input row) and never by rounding. An
    /// all-zero query returns no rows, as the Tanimoto path does.
    ///
    /// # Panics
    /// Panics if `query.len() != self.nwords()`.
    #[must_use]
    pub fn search_knn_with(&self, query: &[u64], k: usize, metric: Metric) -> Vec<Hit> {
        if metric == Metric::Tanimoto {
            return self.search_knn(query, k);
        }
        assert_eq!(query.len(), self.nwords(), "query width != arena width");
        let a = query_popcount(query, self.nbits());
        if a == 0 || k == 0 || self.is_empty() {
            return Vec::new();
        }
        let nb = self.nbits() as i64;
        let ai = i64::from(a);
        let mut heap: BinaryHeap<Reverse<Ranked>> =
            BinaryHeap::with_capacity(k.min(self.len()) + 1);

        let mut d: i64 = 0;
        loop {
            let mut any_valid = false;
            // Best bound over the bins at this distance from the query popcount.
            let mut max_ub: (u128, u128) = (0, 1);
            let candidates = if d == 0 {
                [ai, i64::MIN]
            } else {
                [ai - d, ai + d]
            };
            for &b in &candidates {
                if b < 0 || b > nb {
                    continue;
                }
                any_valid = true;
                let bb = b as u32;
                let ub = metric.best_order_key(a, bb);
                if frac_lt(max_ub.0, max_ub.1, ub.0, ub.1) {
                    max_ub = ub;
                }
                // Skip only when the worst kept hit beats the bin's bound
                // strictly: a bin at the bound can still hold an equal score on
                // a lower row.
                if heap.len() == k {
                    let w = heap.peek().expect("heap is full").0;
                    if frac_lt(ub.0, ub.1, w.num, w.den) {
                        continue;
                    }
                }
                let (start, end) = self.bin_range(bb as usize);
                for idx in start..end {
                    let c = intersection_popcount(query, self.row(idx));
                    let (num, den) = metric.order_key(a, bb, c);
                    let item = Ranked {
                        num,
                        den,
                        index: idx as u32,
                        b: bb,
                        c,
                    };
                    if heap.len() < k {
                        heap.push(Reverse(item));
                    } else if item > heap.peek().expect("heap is full").0 {
                        heap.pop();
                        heap.push(Reverse(item));
                    }
                }
            }

            if d > 0 && !any_valid {
                break;
            }
            if d > 0 && heap.len() == k {
                let w = heap.peek().expect("heap is full").0;
                if frac_lt(max_ub.0, max_ub.1, w.num, w.den) {
                    break;
                }
            }
            d += 1;
            if d > nb {
                break;
            }
        }

        let mut items: Vec<Ranked> = heap.into_iter().map(|Reverse(h)| h).collect();
        items.sort_unstable_by(|x, y| y.cmp(x));
        items
            .into_iter()
            .map(|it| Hit {
                score: metric.score(a, it.b, it.c),
                index: it.index,
            })
            .collect()
    }
}
