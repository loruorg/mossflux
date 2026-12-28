//! Similarity coefficients over fingerprint popcounts.
//!
//! Every coefficient here is a function of three integers: the query popcount
//! `a`, the target popcount `b`, and the intersection popcount `c`. All four
//! are monotone non-decreasing in `c` and lie in `[0, 1]`.
//!
//! # How a search stays exact
//!
//! [`Metric::score`] is the one place a score is computed, so the value a
//! search reports is the value its filter tested. A threshold search needs the
//! rows whose score reaches `t`; because the score only grows with `c`,
//! [`Metric::min_intersection`] can binary-search the smallest `c` that reaches
//! `t` for a given `(a, b)`, once per popcount bin. The scan then keeps row
//! `i` when `c_i >= c_min`, which is the same verdict as computing the score
//! and comparing it with `t`, and skips a whole bin when no `c` can reach `t`.
//! No inequality is derived by hand and no bound is rounded, so the filter
//! cannot drop a hit that the score would have kept.
//!
//! Ranking (kNN) never compares `f64` scores. [`Metric::order_key`] gives the
//! exact fraction that orders hits of one query, and the comparison is integer
//! cross-multiplication, so ties are decided by the row rule, not by rounding.
//! Cosine is the one coefficient whose value is irrational, so two hits of
//! equal exact similarity can print `f64` scores one unit in the last place
//! apart. The ranking is still the exact one.

/// Tversky weights are integer thousandths, so the coefficient stays rational
/// and ranking stays exact. `1000` is a weight of 1.0.
pub const WEIGHT_SCALE: u32 = 1000;

/// Largest Tversky weight, as thousandths (10.0).
pub const MAX_WEIGHT: u32 = 10 * WEIGHT_SCALE;

/// A similarity coefficient between two fingerprints.
///
/// With `a` and `b` the two popcounts and `c` the intersection popcount:
///
/// | Metric | Value |
/// | --- | --- |
/// | [`Tanimoto`](Metric::Tanimoto) | `c / (a + b - c)` |
/// | [`Dice`](Metric::Dice) | `2c / (a + b)` |
/// | [`Cosine`](Metric::Cosine) | `c / sqrt(a * b)` |
/// | [`Tversky`](Metric::Tversky) | `c / (alpha*(a - c) + beta*(b - c) + c)` |
///
/// Tversky with `alpha = beta = 1` is Tanimoto, and with
/// `alpha = beta = 0.5` it is Dice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    /// Tanimoto (Jaccard) coefficient. The default everywhere in mossflux.
    Tanimoto,
    /// Dice (Sorensen) coefficient.
    Dice,
    /// Cosine (Ochiai) coefficient.
    Cosine,
    /// Asymmetric Tversky index with weights in thousandths of 1.0:
    /// `alpha` weights the bits only the query has, `beta` the bits only the
    /// target has. Build it with [`Metric::tversky`].
    Tversky {
        /// Weight on the query's own bits, in thousandths.
        alpha: u32,
        /// Weight on the target's own bits, in thousandths.
        beta: u32,
    },
}

impl Metric {
    /// Tversky with weights given as thousandths of 1.0.
    ///
    /// Returns `None` if either weight is above [`MAX_WEIGHT`].
    #[must_use]
    pub fn tversky(alpha: u32, beta: u32) -> Option<Metric> {
        if alpha > MAX_WEIGHT || beta > MAX_WEIGHT {
            return None;
        }
        Some(Metric::Tversky { alpha, beta })
    }

    /// The name used in the CLI, the REST API and the docs.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Metric::Tanimoto => "tanimoto",
            Metric::Dice => "dice",
            Metric::Cosine => "cosine",
            Metric::Tversky { .. } => "tversky",
        }
    }

    /// Parses a metric name. Tversky keeps the default weights `(1.0, 1.0)`;
    /// set them with [`Metric::tversky`].
    #[must_use]
    pub fn from_name(s: &str) -> Option<Metric> {
        match s {
            "tanimoto" | "jaccard" => Some(Metric::Tanimoto),
            "dice" | "sorensen" => Some(Metric::Dice),
            "cosine" | "ochiai" => Some(Metric::Cosine),
            "tversky" => Metric::tversky(WEIGHT_SCALE, WEIGHT_SCALE),
            _ => None,
        }
    }

    /// The coefficient as the `f64` a search reports, for a query of popcount
    /// `a`, a target of popcount `b` and intersection popcount `c`.
    ///
    /// A pair with an empty denominator (two all-zero fingerprints) scores
    /// `0.0`. The result is in `[0.0, 1.0]`.
    ///
    /// # Panics
    /// Panics (with `overflow-checks`) if `c` is above `a` or `b`, which cannot
    /// happen for a real intersection popcount.
    #[inline]
    #[must_use]
    pub fn score(self, a: u32, b: u32, c: u32) -> f64 {
        debug_assert!(c <= a.min(b), "c is an intersection popcount");
        match self {
            Metric::Tanimoto => {
                let denom = a + b - c;
                if denom == 0 {
                    0.0
                } else {
                    f64::from(c) / f64::from(denom)
                }
            }
            Metric::Dice => {
                let denom = a + b;
                if denom == 0 {
                    0.0
                } else {
                    f64::from(2 * c) / f64::from(denom)
                }
            }
            Metric::Cosine => {
                let denom = u64::from(a) * u64::from(b);
                if denom == 0 {
                    0.0
                } else {
                    f64::from(c) / (denom as f64).sqrt()
                }
            }
            Metric::Tversky { alpha, beta } => {
                let denom = tversky_denominator(alpha, beta, a, b, c);
                if denom == 0 {
                    0.0
                } else {
                    (u64::from(WEIGHT_SCALE) * u64::from(c)) as f64 / denom as f64
                }
            }
        }
    }

    /// The exact fraction `(numerator, denominator)` that orders the hits of
    /// one query: hit `x` ranks above hit `y` when
    /// `x.num * y.den > y.num * x.den`.
    ///
    /// The denominator is never zero. For [`Cosine`](Metric::Cosine) the key is
    /// `c^2 / b`, which orders the same way as `c / sqrt(a * b)` because the
    /// query popcount `a` is the same for every hit; keys of different queries
    /// are therefore not comparable.
    #[inline]
    #[must_use]
    pub fn order_key(self, a: u32, b: u32, c: u32) -> (u128, u128) {
        debug_assert!(c <= a.min(b), "c is an intersection popcount");
        match self {
            Metric::Tanimoto => match a + b - c {
                0 => (0, 1),
                denom => (u128::from(c), u128::from(denom)),
            },
            Metric::Dice => match a + b {
                0 => (0, 1),
                denom => (u128::from(2 * c), u128::from(denom)),
            },
            Metric::Cosine => {
                if b == 0 {
                    (0, 1)
                } else {
                    (u128::from(c) * u128::from(c), u128::from(b))
                }
            }
            Metric::Tversky { alpha, beta } => match tversky_denominator(alpha, beta, a, b, c) {
                0 => (0, 1),
                denom => (u128::from(WEIGHT_SCALE) * u128::from(c), u128::from(denom)),
            },
        }
    }

    /// The largest [`order_key`](Metric::order_key) any target of popcount `b`
    /// can reach against a query of popcount `a`, that is the key at
    /// `c = min(a, b)`.
    ///
    /// A kNN scan stops once this bound falls below its worst kept hit.
    #[inline]
    #[must_use]
    pub fn best_order_key(self, a: u32, b: u32) -> (u128, u128) {
        self.order_key(a, b, a.min(b))
    }

    /// The smallest intersection popcount `c` for which
    /// `self.score(a, b, c) >= t`, or `None` when no `c` reaches `t`.
    ///
    /// `t <= 0` gives `Some(0)`: every target qualifies. `t` above 1 or NaN
    /// gives `None`. A threshold scan calls this once per popcount bin and then
    /// compares integers.
    #[must_use]
    pub fn min_intersection(self, a: u32, b: u32, t: f64) -> Option<u32> {
        if t.is_nan() || t > 1.0 {
            return None;
        }
        if t <= 0.0 {
            return Some(0);
        }
        let hi = a.min(b);
        // The score only grows with c, so the best any target of this popcount
        // can do is at c = min(a, b).
        if self.score(a, b, hi) < t {
            return None;
        }
        // Binary search for the first c whose score reaches t.
        let (mut lo, mut hi) = (0u32, hi);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.score(a, b, mid) >= t {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        Some(lo)
    }
}

/// `alpha*(a - c) + beta*(b - c) + c`, in thousandths.
///
/// Weights are at most [`MAX_WEIGHT`] and popcounts at most `u16::MAX`, so the
/// sum stays far inside `u64`.
#[inline]
fn tversky_denominator(alpha: u32, beta: u32, a: u32, b: u32, c: u32) -> u64 {
    debug_assert!(c <= a.min(b), "c is an intersection popcount");
    u64::from(alpha) * u64::from(a - c)
        + u64::from(beta) * u64::from(b - c)
        + u64::from(WEIGHT_SCALE) * u64::from(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    const METRICS: [Metric; 5] = [
        Metric::Tanimoto,
        Metric::Dice,
        Metric::Cosine,
        Metric::Tversky {
            alpha: 1000,
            beta: 1000,
        },
        Metric::Tversky {
            alpha: 900,
            beta: 100,
        },
    ];

    /// Every (a, b, c) triple a fingerprint of `nbits` bits can produce.
    fn triples(nbits: u32) -> impl Iterator<Item = (u32, u32, u32)> {
        (0..=nbits).flat_map(move |a| {
            (0..=nbits).flat_map(move |b| (0..=a.min(b)).map(move |c| (a, b, c)))
        })
    }

    #[test]
    fn known_values() {
        assert_eq!(Metric::Tanimoto.score(3, 3, 3), 1.0);
        assert_eq!(Metric::Tanimoto.score(4, 4, 2), 2.0 / 6.0);
        assert_eq!(Metric::Dice.score(4, 4, 2), 0.5);
        assert_eq!(Metric::Cosine.score(4, 9, 3), 3.0 / 6.0);
        // Tversky(1, 1) is Tanimoto and Tversky(0.5, 0.5) is Dice.
        for (a, b, c) in triples(8) {
            assert_eq!(
                Metric::tversky(1000, 1000).unwrap().score(a, b, c),
                Metric::Tanimoto.score(a, b, c),
                "tversky(1,1) at {a},{b},{c}"
            );
            assert_eq!(
                Metric::tversky(500, 500).unwrap().score(a, b, c),
                Metric::Dice.score(a, b, c),
                "tversky(0.5,0.5) at {a},{b},{c}"
            );
        }
    }

    #[test]
    fn scores_are_in_range_and_monotone_in_c() {
        for m in METRICS {
            for a in 0..=24u32 {
                for b in 0..=24u32 {
                    let mut prev = -1.0;
                    for c in 0..=a.min(b) {
                        let s = m.score(a, b, c);
                        assert!((0.0..=1.0).contains(&s), "{m:?} {a},{b},{c} = {s}");
                        assert!(s >= prev, "{m:?} not monotone at {a},{b},{c}");
                        prev = s;
                    }
                }
            }
        }
    }

    #[test]
    fn identical_fingerprints_score_one() {
        for m in METRICS {
            for a in 1..=32u32 {
                assert_eq!(m.score(a, a, a), 1.0, "{m:?} at a = {a}");
            }
            assert_eq!(m.score(0, 0, 0), 0.0, "{m:?} on two empty fingerprints");
        }
    }

    /// `min_intersection` must agree with testing every `c` one by one. This is
    /// the property every threshold search depends on.
    #[test]
    fn min_intersection_matches_a_linear_scan() {
        let thresholds = [
            -1.0,
            0.0,
            1e-9,
            0.1,
            1.0 / 3.0,
            0.5,
            0.55,
            2.0 / 3.0,
            0.7,
            0.85,
            0.999,
            1.0,
            1.0001,
        ];
        for m in METRICS {
            for (a, b, _) in triples(16).filter(|&(_, _, c)| c == 0) {
                for &t in &thresholds {
                    let want = (0..=a.min(b)).find(|&c| m.score(a, b, c) >= t);
                    let got = m.min_intersection(a, b, t);
                    assert_eq!(got, want, "{m:?} a={a} b={b} t={t}");
                }
            }
            assert_eq!(m.min_intersection(4, 4, f64::NAN), None);
        }
    }

    /// Two scores within one unit in the last place.
    fn ulp_close(x: f64, y: f64) -> bool {
        (x.to_bits() as i64 - y.to_bits() as i64).abs() <= 1
    }

    #[test]
    fn order_key_orders_the_same_way_as_the_score() {
        // Within one query popcount, the integer key decides the ranking. The
        // f64 score must agree with it, exactly for the three rational
        // coefficients, and to within one ulp for Cosine, whose value is
        // irrational: `1/sqrt(3a)` and `2/sqrt(12a)` are the same number and
        // round to neighbouring f64s.
        for m in METRICS {
            for a in 1..=20u32 {
                let hits: Vec<(u32, u32)> = (0..=20)
                    .flat_map(|b| (0..=a.min(b)).map(move |c| (b, c)))
                    .collect();
                for &(b1, c1) in &hits {
                    for &(b2, c2) in &hits {
                        let (n1, d1) = m.order_key(a, b1, c1);
                        let (n2, d2) = m.order_key(a, b2, c2);
                        let key = (n1 * d2).cmp(&(n2 * d1));
                        let s1 = m.score(a, b1, c1);
                        let s2 = m.score(a, b2, c2);
                        let where_ = format!("{m:?} a={a} ({b1},{c1}) vs ({b2},{c2})");
                        if m == Metric::Cosine {
                            if key == core::cmp::Ordering::Equal {
                                assert!(ulp_close(s1, s2), "{where_}: equal keys, {s1} vs {s2}");
                            } else if !ulp_close(s1, s2) {
                                assert_eq!(key, s1.partial_cmp(&s2).unwrap(), "{where_}");
                            }
                        } else if key == core::cmp::Ordering::Equal {
                            assert_eq!(s1, s2, "{where_}: equal keys, different scores");
                        } else {
                            assert_eq!(key, s1.partial_cmp(&s2).unwrap(), "{where_}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn best_order_key_bounds_every_target_of_that_popcount() {
        for m in METRICS {
            for a in 0..=16u32 {
                for b in 0..=16u32 {
                    let (bn, bd) = m.best_order_key(a, b);
                    for c in 0..=a.min(b) {
                        let (n, d) = m.order_key(a, b, c);
                        assert!(n * bd <= bn * d, "{m:?} bound broken at {a},{b},{c}");
                    }
                }
            }
        }
    }

    #[test]
    fn names_round_trip() {
        for m in METRICS {
            assert_eq!(
                Metric::from_name(m.name()).map(|p| p.name()),
                Some(m.name())
            );
        }
        assert_eq!(Metric::from_name("nonesuch"), None);
        assert_eq!(Metric::tversky(MAX_WEIGHT + 1, 0), None);
    }
}
