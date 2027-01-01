//! Latency histogram math: fixed-bucket binning and percentile recovery.
#![allow(clippy::cast_precision_loss)]

/// Exclusive upper bounds (µs) for every bucket but the last, which is open and
/// holds everything `>= 10s`.
///
/// Stored histograms are indexed by position in this list (`ttfb0`, `ttfb1`,
/// ...), so changing it needs a migration.
pub const LAT_BOUNDS_US: [u64; 17] = [
    50, 100, 250, 500, 1_000, 2_500, 5_000, 10_000, 25_000, 50_000, 100_000, 250_000, 500_000,
    1_000_000, 2_500_000, 5_000_000, 10_000_000,
];
/// Histogram bucket count.
pub const N_BUCKETS: usize = LAT_BOUNDS_US.len() + 1;

#[must_use]
pub const fn bucket_index(us: u64) -> usize {
    let mut i = 0;
    while i < LAT_BOUNDS_US.len() && us >= LAT_BOUNDS_US[i] {
        i += 1;
    }
    i
}

fn us_to_ms(us: f64) -> f64 {
    us / 1000.0
}

/// Recover the `p`-th percentile (0..=100) in ms from a count histogram of
/// length [`N_BUCKETS`] by linear interpolation across cumulative counts. The
/// open top bucket reports its lower bound as the floor.
#[must_use]
pub fn percentile_ms(hist: &[u64], p: f64) -> f64 {
    let total: u64 = hist.iter().sum();
    if total == 0 {
        return 0.0;
    }
    let rank = p / 100.0 * total as f64;
    let mut cum: u64 = 0;
    for (i, &c) in hist.iter().enumerate() {
        if c == 0 {
            continue;
        }
        let next = cum + c;
        if next as f64 >= rank {
            if i >= LAT_BOUNDS_US.len() {
                // Open top bucket: floor at the last finite bound. Guard runs
                // before the `i - 1` index below so an over-long `hist` can't
                // read past `LAT_BOUNDS_US`.
                return us_to_ms(LAT_BOUNDS_US[LAT_BOUNDS_US.len() - 1] as f64);
            }
            let lower = if i == 0 {
                0.0
            } else {
                LAT_BOUNDS_US[i - 1] as f64
            };
            let upper = LAT_BOUNDS_US[i] as f64;
            let within = (rank - cum as f64) / c as f64;
            return us_to_ms(within.mul_add(upper - lower, lower));
        }
        cum = next;
    }
    us_to_ms(LAT_BOUNDS_US[LAT_BOUNDS_US.len() - 1] as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bucket_index_maps_boundaries() {
        assert_eq!(bucket_index(0), 0);
        assert_eq!(bucket_index(49), 0);
        assert_eq!(bucket_index(50), 1);
        assert_eq!(bucket_index(999), 4);
        assert_eq!(bucket_index(1_000), 5);
        assert_eq!(bucket_index(9_999_999), N_BUCKETS - 2);
        assert_eq!(bucket_index(10_000_000), N_BUCKETS - 1);
        assert_eq!(bucket_index(u64::MAX), N_BUCKETS - 1);
    }

    #[test]
    fn percentile_interpolates_within_bucket() {
        let mut h = [0u64; N_BUCKETS];
        h[bucket_index(5_000)] = 10;
        assert!((percentile_ms(&h, 50.0) - 7.5).abs() < 1e-6);
    }

    #[test]
    fn percentile_open_top_floors_at_last_bound() {
        let mut h = [0u64; N_BUCKETS];
        h[N_BUCKETS - 1] = 4;
        assert!((percentile_ms(&h, 99.0) - 10_000.0).abs() < 1e-6);
    }

    #[allow(clippy::float_cmp)]
    #[test]
    fn percentile_empty_is_zero() {
        assert_eq!(percentile_ms(&[0u64; N_BUCKETS], 95.0), 0.0);
    }

    #[test]
    fn percentile_over_long_hist_does_not_panic() {
        // A slice longer than N_BUCKETS with weight past the open bucket must
        // floor at the last bound instead of indexing past LAT_BOUNDS_US.
        let mut h = [0u64; N_BUCKETS + 2];
        h[N_BUCKETS + 1] = 3;
        assert!((percentile_ms(&h, 99.0) - 10_000.0).abs() < 1e-6);
    }
}
