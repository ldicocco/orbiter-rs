//! Kepler's equation: from the time to the place on an orbit, and back.
//!
//! Port of: Src/Orbiter/Element.cpp, Src/Orbiter/Element.h
//! Not ported: the memory of the last solution (`priv_ea0`), which is an argument here
//!
//! All functions take the eccentricity `e` and work for closed orbits (`e < 1`) and open
//! ones (`e > 1`). For an open orbit the "eccentric anomaly" is the hyperbolic one.

// ANCHOR: solve
/// The eccentric anomaly at a mean anomaly, by Newton's method.
///
/// The solution for a moment before is a good `guess`, and saves steps.
/// C++: `Elements::EccAnomaly`.
// DIVERGES: for open orbits the original begins at the mean anomaly or, if that is worse,
// at 0. If the mean anomaly is larger than about 100,000, 16 steps are not enough.
pub fn eccentric_from_mean(mean: f64, e: f64, guess: Option<f64>) -> f64 {
    const TOLERANCE: f64 = 1e-14;
    const MOST_STEPS: usize = 16;

    // What is missing to the solution, and how fast that changes with the angle.
    let missing = |angle: f64| mean - mean_from_eccentric(angle, e);
    let slope = |angle: f64| {
        if e < 1.0 {
            1.0 - e * angle.cos()
        } else {
            e * angle.cosh() - 1.0
        }
    };

    let first = || if e < 1.0 { mean } else { (mean / e).asinh() };
    let mut angle = guess.unwrap_or_else(first);
    if missing(angle).abs() > mean.abs() {
        // Worse than knowing nothing.
        angle = 0.0;
    }
    for _ in 0..MOST_STEPS {
        let missing = missing(angle);
        if missing.abs() <= TOLERANCE * mean.abs().max(1.0) {
            break;
        }
        // Far from the solution the tangent may point anywhere: no step is long.
        angle += (missing / slope(angle)).clamp(-1.0, 1.0);
    }
    angle
}

/// Kepler's equation: the mean anomaly, which grows evenly with time.
pub fn mean_from_eccentric(eccentric: f64, e: f64) -> f64 {
    if e < 1.0 {
        eccentric - e * eccentric.sin()
    } else {
        e * eccentric.sinh() - eccentric
    }
}
// ANCHOR_END: solve

// ANCHOR: true
/// The angle between the lowest point and the ship, seen from the center of attraction.
pub fn true_from_eccentric(eccentric: f64, e: f64) -> f64 {
    let half = 0.5 * eccentric;
    let half = if e < 1.0 { half.tan() } else { half.tanh() };
    2.0 * (stretch(e) * half).atan()
}

/// The inverse of [`true_from_eccentric`].
pub fn eccentric_from_true(true_anomaly: f64, e: f64) -> f64 {
    let half = (0.5 * true_anomaly).tan() / stretch(e);
    2.0 * if e < 1.0 { half.atan() } else { half.atanh() }
}

fn stretch(e: f64) -> f64 {
    ((1.0 + e) / (1.0 - e).abs()).sqrt()
}
// ANCHOR_END: true

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, cases, number, section};

    use super::*;

    #[test]
    fn the_answers_are_the_originals() {
        for case in cases(&section("math", "kepler")) {
            let [e, mean, eccentric, true_anomaly] =
                ["e", "ma", "ea", "ta"].map(|key| number(&case[key]));
            // The solution is exact to 1e-14 in the mean anomaly. Near the lowest point
            // of a long orbit the eccentric anomaly is that much more sensitive.
            let sensitivity = if e < 1.0 {
                1.0 / (1.0 - e * eccentric.cos())
            } else {
                1.0 / (e * eccentric.cosh() - 1.0)
            };
            let close = |ours: f64, golden: f64, scale: f64| {
                let error = (ours - golden).abs();
                assert!(error <= 3e-14 * scale, "e {e}, M {mean}: {error:e}");
            };
            let ours = eccentric_from_mean(mean, e, None);
            close(ours, eccentric, sensitivity.max(1.0));
            // For open orbits the original takes an arc cosine, which loses half the digits
            // of a small angle: compare the cosines. It is the quotient of two differences
            // that are as small as the slope of the equation.
            let ours = true_from_eccentric(eccentric, e);
            close(ours.cos(), true_anomaly.cos(), sensitivity.max(1.0));
            assert_eq!(ours.signum(), true_anomaly.signum());
        }
    }

    #[test]
    fn there_and_back() {
        for e in [0.0, 0.3, 0.95, 1.05, 3.0] {
            for eccentric in [-2.5, -0.3, 1e-9, 0.7, 3.0] {
                let mean = mean_from_eccentric(eccentric, e);
                assert_close(eccentric_from_mean(mean, e, None), eccentric, 1e-11);
                let angle = true_from_eccentric(eccentric, e);
                assert_close(eccentric_from_true(angle, e), eccentric, 1e-13);
            }
        }
    }

    #[test]
    fn a_ship_that_left_long_ago_is_found() {
        for e in [1.000_001, 1.01, 1.5, 10.0] {
            for mean in [1e2, 1e5, 1e9] {
                let angle = eccentric_from_mean(mean, e, None);
                assert_close(mean_from_eccentric(angle, e), mean, 1e-13);
            }
        }
    }

    #[test]
    fn a_guess_changes_the_way_and_not_the_answer() {
        for guess in [-3.0, 0.0, 1.4, 6.0] {
            let angle = eccentric_from_mean(1.0, 0.7, Some(guess));
            assert_close(mean_from_eccentric(angle, 0.7), 1.0, 1e-14);
        }
    }
}
