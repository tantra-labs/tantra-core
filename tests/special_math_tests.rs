//! Contract tests for `analytics::special` (root gap 0015 step 1).

use proptest::prelude::*;
use rust_decimal::prelude::*;
use rust_decimal::{Decimal, MathematicalOps};
use tantra_core::analytics::special::{erf, norm_cdf, norm_inv};

// rust_decimal's norm_cdf is only accurate to ~1e-7 in the tails (f64 side is
// pinned to 1e-12 by the golden table), so the cross-check tolerance is 2e-6.
proptest! {
    #[test]
    fn norm_cdf_matches_decimal(z in -8.0f64..8.0) {
        let d = Decimal::from_f64_retain(z).unwrap();
        let exact = d.norm_cdf().to_f64().unwrap();
        prop_assert!((norm_cdf(z) - exact).abs() < 2e-6, "z={z} f64={} dec={exact}", norm_cdf(z));
    }
}

#[test]
fn golden_table() {
    let table: [(f64, f64); 13] = [
        (-6.0, 9.865876450376946e-10),
        (-5.0, 2.866515718791933e-7),
        (-4.0, 3.167124183311992e-5),
        (-3.0, 0.0013498980316300946),
        (-2.0, 0.022750131948179195),
        (-1.0, 0.15865525393145707),
        (0.0, 0.5),
        (1.0, 0.8413447460685429),
        (2.0, 0.9772498680518208),
        (3.0, 0.9986501019683699),
        (4.0, 0.9999683287581669),
        (5.0, 0.9999997133484281),
        (6.0, 0.9999999990134123),
    ];
    for (z, phi) in table {
        assert!((norm_cdf(z) - phi).abs() < 1e-12, "z={z}");
    }
    assert!((erf(1.0) - 0.8427007929497149).abs() < 1e-12);
}

#[test]
fn symmetry_and_nan() {
    let mut z = -8.0;
    while z <= 8.0 {
        assert!((norm_cdf(z) + norm_cdf(-z) - 1.0).abs() < 1e-12, "z={z}");
        z += 0.25;
    }
    assert!(norm_cdf(f64::NAN).is_nan());
    assert!(norm_inv(f64::NAN).is_nan());
}

#[test]
fn inverse_roundtrip() {
    let mut z = -5.0;
    while z <= 5.0 {
        assert!((norm_inv(norm_cdf(z)) - z).abs() < 1e-6, "z={z}");
        z += 0.25;
    }
    assert_eq!(norm_inv(0.0), f64::NEG_INFINITY);
    assert_eq!(norm_inv(1.0), f64::INFINITY);
}
