//! Every coefficient must return exactly what a brute-force scan returns.
//!
//! The oracle here scores every row with [`Metric::score`] and sorts the
//! result, with no pruning and no bin index. The pruned search must agree with
//! it on the row set, on every reported score bit for bit, and on the kNN
//! order.

use mossflux_core::metric::{Metric, WEIGHT_SCALE};
use mossflux_core::{intersection_popcount, popcount};
use mossflux_index::{Arena, Hit};

/// The coefficients under test, including the two Tversky weightings that must
/// reproduce Tanimoto and Dice exactly.
fn metrics() -> Vec<Metric> {
    vec![
        Metric::Tanimoto,
        Metric::Dice,
        Metric::Cosine,
        Metric::tversky(WEIGHT_SCALE, WEIGHT_SCALE).unwrap(),
        Metric::tversky(WEIGHT_SCALE / 2, WEIGHT_SCALE / 2).unwrap(),
        Metric::tversky(900, 100).unwrap(),
        Metric::tversky(0, WEIGHT_SCALE).unwrap(),
        Metric::tversky(3 * WEIGHT_SCALE, 0).unwrap(),
    ]
}

/// A deterministic pseudo-random fingerprint corpus.
fn corpus(n: usize, nbits: usize, density: f64, seed: u64) -> (Arena, Vec<Vec<u64>>) {
    let nwords = nbits.div_ceil(64);
    let thresh = (density * u64::MAX as f64) as u64;
    let mut rows = Vec::with_capacity(n);
    let mut flat = Vec::with_capacity(n * nwords);
    for i in 0..n {
        let mut rng = (seed ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1;
        let mut row = vec![0u64; nwords];
        for b in 0..nbits {
            rng = rng
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            if rng < thresh {
                row[b / 64] |= 1u64 << (b % 64);
            }
        }
        flat.extend_from_slice(&row);
        rows.push(row);
    }
    let ids = (0..n).map(|i| i.to_string()).collect();
    let (arena, order) = Arena::build_with_order(nbits, flat, ids);
    // Put the rows in arena order so a row index means the same on both sides.
    let sorted = order.iter().map(|&i| rows[i as usize].clone()).collect();
    (arena, sorted)
}

/// Brute-force threshold scan: score every row, keep the ones that reach `t`.
fn brute_threshold(rows: &[Vec<u64>], query: &[u64], t: f64, m: Metric) -> Vec<(u32, f64)> {
    if t.is_nan() || t > 1.0 {
        return Vec::new();
    }
    let a = popcount(query);
    let mut hits = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let b = popcount(row);
        let c = intersection_popcount(query, row);
        let s = m.score(a, b, c);
        if s >= t {
            hits.push((i as u32, s));
        }
    }
    hits
}

/// Brute-force ranking: every row ordered by the exact key, ties to the lower
/// row, then the first `k`.
fn brute_knn(rows: &[Vec<u64>], query: &[u64], k: usize, m: Metric) -> Vec<(u32, f64)> {
    let a = popcount(query);
    if a == 0 || k == 0 {
        return Vec::new();
    }
    let mut all: Vec<(u128, u128, u32, f64)> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let b = popcount(row);
            let c = intersection_popcount(query, row);
            let (num, den) = m.order_key(a, b, c);
            (num, den, i as u32, m.score(a, b, c))
        })
        .collect();
    all.sort_by(|x, y| (y.0 * x.1).cmp(&(x.0 * y.1)).then(x.2.cmp(&y.2)));
    all.into_iter().take(k).map(|(_, _, i, s)| (i, s)).collect()
}

fn sorted(mut hits: Vec<Hit>) -> Vec<(u32, f64)> {
    hits.sort_by_key(|h| h.index);
    hits.into_iter().map(|h| (h.index, h.score)).collect()
}

#[test]
fn search_metric_equals_brute() {
    let thresholds = [
        -0.5,
        0.0,
        0.05,
        0.2,
        1.0 / 3.0,
        0.5,
        0.618,
        0.7,
        0.85,
        0.95,
        1.0,
        1.5,
    ];
    for &(n, nbits, density, seed) in &[
        (600usize, 256usize, 0.05f64, 0xA11CE),
        (600, 256, 0.3, 0xB0B),
        (400, 128, 0.5, 0xC0FFEE),
        (300, 1024, 0.02, 0xD15EA5E),
    ] {
        let (arena, rows) = corpus(n, nbits, density, seed);
        for m in metrics() {
            for qi in [0usize, 7, 42, 199] {
                let query = &rows[qi % rows.len()];
                for &t in &thresholds {
                    let want = brute_threshold(&rows, query, t, m);
                    let got = sorted(arena.search_threshold_with(query, t, m));
                    assert_eq!(
                        got, want,
                        "{m:?} t={t} n={n} nbits={nbits} density={density} query={qi}"
                    );
                }
                for k in [1usize, 3, 25, 600] {
                    let want = brute_knn(&rows, query, k, m);
                    let got: Vec<(u32, f64)> = arena
                        .search_knn_with(query, k, m)
                        .into_iter()
                        .map(|h| (h.index, h.score))
                        .collect();
                    assert_eq!(got, want, "{m:?} knn k={k} n={n} nbits={nbits} query={qi}");
                }
            }
            // A query that is in no row's bin, and an all-zero query.
            let mut odd = vec![0u64; nbits.div_ceil(64)];
            odd[0] = 0xFFFF_FFFF_FFFF_FFFF;
            for query in [&odd, &vec![0u64; nbits.div_ceil(64)]] {
                for &t in &thresholds {
                    assert_eq!(
                        sorted(arena.search_threshold_with(query, t, m)),
                        brute_threshold(&rows, query, t, m),
                        "{m:?} edge query t={t}"
                    );
                }
                assert_eq!(
                    arena
                        .search_knn_with(query, 10, m)
                        .into_iter()
                        .map(|h| (h.index, h.score))
                        .collect::<Vec<_>>(),
                    brute_knn(&rows, query, 10, m),
                    "{m:?} edge query knn"
                );
            }
        }
    }
}

/// Tversky(1, 1) is Tanimoto and Tversky(0.5, 0.5) is Dice, row for row.
#[test]
fn tversky_reproduces_tanimoto_and_dice() {
    let (arena, rows) = corpus(500, 256, 0.1, 0x7A11);
    let pairs = [
        (
            Metric::Tanimoto,
            Metric::tversky(WEIGHT_SCALE, WEIGHT_SCALE).unwrap(),
        ),
        (
            Metric::Dice,
            Metric::tversky(WEIGHT_SCALE / 2, WEIGHT_SCALE / 2).unwrap(),
        ),
    ];
    for (plain, tv) in pairs {
        for qi in [0usize, 11, 123] {
            let q = &rows[qi];
            for t in [0.2, 0.5, 0.8] {
                assert_eq!(
                    sorted(arena.search_threshold_with(q, t, plain)),
                    sorted(arena.search_threshold_with(q, t, tv)),
                    "{plain:?} vs {tv:?} at t={t}"
                );
            }
            assert_eq!(
                sorted(arena.search_knn_with(q, 20, plain)),
                sorted(arena.search_knn_with(q, 20, tv)),
                "{plain:?} vs {tv:?} knn"
            );
        }
    }
}

/// The metric entry points must not disturb the Tanimoto paths they delegate to.
#[test]
fn tanimoto_delegates_unchanged() {
    let (arena, rows) = corpus(500, 256, 0.2, 0x5EED);
    for qi in [0usize, 5, 300] {
        let q = &rows[qi];
        for t in [0.0, 0.3, 0.6, 0.9, 1.0] {
            assert_eq!(
                sorted(arena.search_threshold_with(q, t, Metric::Tanimoto)),
                sorted(arena.search_threshold(q, t)),
                "threshold t={t}"
            );
        }
        for k in [1usize, 10, 100] {
            let with: Vec<_> = arena
                .search_knn_with(q, k, Metric::Tanimoto)
                .into_iter()
                .map(|h| (h.index, h.score))
                .collect();
            let plain: Vec<_> = arena
                .search_knn(q, k)
                .into_iter()
                .map(|h| (h.index, h.score))
                .collect();
            assert_eq!(with, plain, "knn k={k}");
        }
    }
}

/// Asymmetry is the point of Tversky: a substructure-like query scores high
/// against a bigger target when beta is small, and low when beta is large.
#[test]
fn tversky_weights_are_asymmetric() {
    let small = {
        let mut w = vec![0u64; 4];
        for b in 0..10 {
            w[b / 64] |= 1u64 << (b % 64);
        }
        w
    };
    let big = {
        let mut w = vec![0u64; 4];
        for b in 0..60 {
            w[b / 64] |= 1u64 << (b % 64);
        }
        w
    };
    let arena = Arena::build(256, big.clone(), vec!["big".into()]);
    let hits_low_beta = arena.search_threshold_with(&small, 0.9, Metric::tversky(1000, 0).unwrap());
    let hits_high_beta =
        arena.search_threshold_with(&small, 0.9, Metric::tversky(0, 1000).unwrap());
    assert_eq!(hits_low_beta.len(), 1, "all query bits are in the target");
    assert_eq!(hits_low_beta[0].score, 1.0);
    assert!(
        hits_high_beta.is_empty(),
        "the target's own 50 extra bits must sink the score"
    );
}
