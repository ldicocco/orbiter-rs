//! Sums of Chebyshev polynomials, in which NASA writes down the paths of planets.
//!
//! New: the original leaves this to CSPICE, NASA's own library

use std::f64::consts::PI;
use std::iter::Sum;
use std::ops::{Add, Div, Mul, Sub};

use glam::DVec3;

// ANCHOR: quantity
/// What a series can add up: numbers, or the three coordinates of a place at once.
pub trait Quantity:
    Copy
    + Default
    + Sum
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<f64, Output = Self>
    + Div<f64, Output = Self>
{
}

impl Quantity for f64 {}
impl Quantity for DVec3 {}
// ANCHOR_END: quantity

// ANCHOR: sum
/// The sum `c₀ T₀(x) + c₁ T₁(x) + …` and its slope at `x`, by Clenshaw's method: from the
/// last coefficient to the first.
pub fn sum<T: Quantity>(coefficients: &[T], x: f64) -> [T; 2] {
    let Some((&first, others)) = coefficients.split_first() else {
        return Default::default();
    };
    let step = |[[b1, b2], [d1, d2]]: [[T; 2]; 2], &c: &T| {
        [
            [b1 * (2.0 * x) - b2 + c, b1],
            // The same line, differentiated.
            [(d1 * x + b1) * 2.0 - d2, d1],
        ]
    };
    let [[b1, b2], [d1, d2]] = others.iter().rev().fold(Default::default(), step);
    [b1 * x - b2 + first, d1 * x + b1 - d2]
}
// ANCHOR_END: sum

// ANCHOR: fit
/// The `count` coefficients of the series that follows a curve between -1 and 1. It meets
/// the curve at `count` points, which lie closer together near the ends.
pub fn fit<T: Quantity>(count: usize, curve: impl Fn(f64) -> T) -> Vec<T> {
    let angle = |k: usize| PI * (k as f64 + 0.5) / count as f64;
    let values: Vec<_> = (0..count).map(|k| curve(angle(k).cos())).collect();
    let coefficient = |n: usize| {
        let waves = (0..).map(|k| (n as f64 * angle(k)).cos());
        let sum: T = values.iter().zip(waves).map(|(value, t)| *value * t).sum();
        // The constant would be counted twice.
        let share = if n == 0 { 1.0 } else { 2.0 };
        sum * share / count as f64
    };
    (0..count).map(coefficient).collect()
}
// ANCHOR_END: fit

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn assert_equal(ours: f64, theirs: f64, tolerance: f64) {
        let error = (ours - theirs).abs();
        assert!(error < tolerance, "{ours} is not {theirs}: {error:e}");
    }

    // ANCHOR: test_sum
    /// `Tₙ(cos θ) = cos nθ` is the definition.
    #[test]
    fn each_polynomial_is_a_cosine() {
        for n in 0..=12 {
            let mut only = [0.0; 13];
            only[n] = 1.0;
            for step in 1..20 {
                let angle = PI * f64::from(step) / 20.0;
                let n = n as f64;
                let [value, slope] = sum(&only, angle.cos());
                assert_equal(value, (n * angle).cos(), 1e-13);
                // By the chain rule.
                assert_equal(slope, n * (n * angle).sin() / angle.sin(), 1e-11);
            }
        }
    }
    // ANCHOR_END: test_sum

    #[test]
    fn a_series_without_terms_is_zero() {
        assert_eq!(sum::<f64>(&[], 0.5), [0.0; 2]);
        assert_eq!(sum(&[7.0], 0.5), [7.0, 0.0]);
    }

    #[test]
    fn a_fit_follows_the_curve() {
        let series = fit(12, |x| (2.0 * x).sin());
        for step in -10..=10 {
            let x = f64::from(step) / 10.0;
            let [value, slope] = sum(&series, x);
            assert_equal(value, (2.0 * x).sin(), 1e-9);
            assert_equal(slope, 2.0 * (2.0 * x).cos(), 1e-7);
        }
    }

    #[test]
    fn a_fit_finds_the_polynomial_again() {
        let series = [3.0, -2.0, 0.5, 0.25];
        for (found, given) in fit(4, |x| sum(&series, x)[0]).iter().zip(series) {
            assert_equal(*found, given, 1e-14);
        }
    }
}
