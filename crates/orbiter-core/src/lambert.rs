//! The orbit that leads from one place to another in a given time.
//!
//! New: the original has nothing that searches for a flight. Johann Heinrich Lambert
//!   wrote about this problem in 1761. The solution is the one of the textbooks, with a
//!   universal variable, and with the simplest search that cannot fail.

use std::f64::consts::TAU;

use glam::DVec3;

// ANCHOR: passage
/// A flight from one place to another around a body, on a part of an orbit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    /// The velocity at the start, in m/s.
    pub departure: DVec3,
    /// The velocity at the end, in m/s.
    pub arrival: DVec3,
}

impl Passage {
    /// The flight that takes `time` seconds and less than one revolution. There are two
    /// ways around the body, and the ship takes the one with its angular momentum on
    /// the side of `normal`.
    ///
    /// The answer is `None` if both places are exactly opposite, or in the same direction.
    /// Then nobody knows in which plane the ship shall fly.
    pub fn new(
        mu: f64,
        [from, to]: [DVec3; 2],
        time: f64,
        normal: DVec3,
    ) -> Option<Self> {
        let [r1, r2] = [from, to].map(DVec3::length);
        let side = to.cross(from).dot(normal);
        let plane = (r1 * r2 + from.dot(to)).max(0.0).sqrt().copysign(side);
        if time <= 0.0 || side == 0.0 {
            return None;
        }

        // Everything follows from one number `z`. For an ellipse it is the square of
        // the angle that the eccentric anomaly goes through.
        let size = |z: f64| {
            let [c, s] = stumpff(z);
            r1 + r2 + plane * (z * s - 1.0) / c.sqrt()
        };
        let duration = |z: f64| {
            let ([c, s], y) = (stumpff(z), size(z));
            // Where this is negative, not even an infinite speed would be enough.
            let flight =
                |y: f64| ((y / c).powf(1.5) * s + plane * y.sqrt()) / mu.sqrt();
            if y > 0.0 { flight(y) } else { 0.0 }
        };
        let [mut low, mut high] = [-1.0, TAU * TAU];
        while duration(low) > time {
            low *= 2.0;
        }
        for _ in 0..80 {
            let middle = f64::midpoint(low, high);
            if duration(middle) < time {
                low = middle;
            } else {
                high = middle;
            }
        }

        // The last place is f times the first one and g times the first velocity.
        let y = size(high);
        let g = plane * (y / mu).sqrt();
        let [f, g_rate] = [r1, r2].map(|radius| 1.0 - y / radius);
        let passage = Self {
            departure: (to - f * from) / g,
            arrival: (g_rate * to - from) / g,
        };
        passage.departure.is_finite().then_some(passage)
    }
}
// ANCHOR_END: passage

// ANCHOR: stumpff
/// The functions C and S of Karl Stumpff: for a positive `z` they are made of a cosine
/// and a sine, for a negative one of their hyperbolic sisters, and at zero both agree.
fn stumpff(z: f64) -> [f64; 2] {
    let root = z.abs().sqrt();
    if z.abs() < 1.0 {
        // Near zero the formulas lose their digits, and the series does not.
        [2.0, 3.0].map(|first| {
            let terms = (0..10).scan(1.0 / (first * (first - 1.0)), |term, count| {
                let now = *term;
                let next = first + 2.0 * f64::from(count);
                *term *= -z / ((next + 1.0) * (next + 2.0));
                Some(now)
            });
            terms.sum()
        })
    } else if z > 0.0 {
        [(1.0 - root.cos()) / z, (root - root.sin()) / root.powi(3)]
    } else {
        [(1.0 - root.cosh()) / z, (root.sinh() - root) / root.powi(3)]
    }
}
// ANCHOR_END: stumpff

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::Orbit;
    use crate::gravity::StateVector;

    // ANCHOR: test_books
    /// An example from a book: the places, the time and the velocities.
    struct Example {
        mu: f64,
        places: [DVec3; 2],
        time: f64,
        departure: DVec3,
        /// The last digit that is printed for the velocities.
        digit: f64,
    }

    /// In kilometers and seconds.
    const EXAMPLES: [Example; 4] = [
        // Curtis, Orbital Mechanics for Engineering Students, example 5.2.
        Example {
            mu: 398_600.0,
            places: [
                DVec3::new(5_000.0, 10_000.0, 2_100.0),
                DVec3::new(-14_600.0, 2_500.0, 7_000.0),
            ],
            time: 3_600.0,
            departure: DVec3::new(-5.9925, 1.9254, 3.2456),
            digit: 1e-4,
        },
        // Vallado, Fundamentals of Astrodynamics and Applications, example 5.7.
        Example {
            mu: 398_600.441_8,
            places: [
                DVec3::new(15_945.34, 0.0, 0.0),
                DVec3::new(12_214.838_99, 10_249.467_31, 0.0),
            ],
            time: 4_560.0,
            departure: DVec3::new(2.058_913, 2.915_965, 0.0),
            digit: 1e-6,
        },
        // Der, The Superior Lambert Algorithm: the same places, both ways around.
        Example {
            mu: 398_600.441_8,
            places: [
                DVec3::new(2_249.171_260, 1_898.007_100, 5_639.599_193),
                DVec3::new(1_744.495_443, -4_601.556_054, 4_043.864_391),
            ],
            time: 1_618.5,
            departure: DVec3::new(-2.095_728_09, 3.926_021_96, -4.945_168_10),
            digit: 1e-8,
        },
        Example {
            mu: 398_600.441_8,
            places: [
                DVec3::new(2_249.171_260, 1_898.007_100, 5_639.599_193),
                DVec3::new(1_744.495_443, -4_601.556_054, 4_043.864_391),
            ],
            time: 1_618.5,
            departure: DVec3::new(1.943_121_82, -4.353_000_15, 4.546_304_39),
            digit: 1e-8,
        },
    ];

    #[test]
    fn the_examples_of_the_books_come_out() {
        for example in EXAMPLES {
            let normal = example.departure.cross(example.places[0]);
            let Example {
                mu, places, time, ..
            } = example;
            let found = Passage::new(mu, places, time, normal).unwrap().departure;
            let error = (found - example.departure).abs().max_element();
            assert!(error < example.digit, "{found} {error}");
        }
    }
    // ANCHOR_END: test_books

    // ANCHOR: test_there
    #[test]
    fn a_ship_with_this_velocity_is_there_in_time() {
        let from = DVec3::new(1.5e11, 1e9, 0.0);
        for degrees in [5.0_f64, 60.0, 179.0, 181.0, 300.0, 355.0] {
            let (sin, cos) = degrees.to_radians().sin_cos();
            let to = 2.2e11 * DVec3::new(cos, 0.03, sin);
            // From a hurry that no engine can pay to a long ellipse.
            for days in [20.0, 100.0, 300.0, 900.0] {
                let time = days * 86_400.0;
                let sun = 1.327_124_4e20;
                let passage = Passage::new(sun, [from, to], time, DVec3::Y).unwrap();
                let start = StateVector {
                    position: from,
                    velocity: passage.departure,
                };
                assert!(start.angular_momentum().y > 0.0);
                let end = Orbit::from_state(start, sun).state_at(time);
                let error = end.position.distance(to);
                assert!(error < 100.0, "{degrees} {days} {error}");
                assert!(end.velocity.distance(passage.arrival) < 1e-3);
            }
        }
    }
    // ANCHOR_END: test_there

    #[test]
    fn opposite_places_have_no_plane() {
        let ends = [DVec3::X * 1.5e11, DVec3::X * -2.2e11];
        assert_eq!(Passage::new(1.3e20, ends, 2e7, DVec3::Y), None);
    }

    #[test]
    fn the_series_fits_to_the_functions() {
        for edge in [1.0_f64, -1.0] {
            let [inside, outside] = [1.0 - 1e-12, 1.0].map(|part| stumpff(edge * part));
            for (a, b) in inside.into_iter().zip(outside) {
                assert!((a - b).abs() < 1e-12, "{a} {b}");
            }
        }
        assert_eq!(stumpff(0.0), [0.5, 1.0 / 6.0]);
    }
}
