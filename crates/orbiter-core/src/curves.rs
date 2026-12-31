//! Curves that stand in for slow theories during a flight.
//!
//! New: the original lays a cubic curve between samples of a theory (see `ephemeris.rs`).
//!   These curves are those of NASA's kernels, made of our own theories

use glam::DVec3;

use crate::chebyshev;
use crate::constants::{DAY, MJD_J2000};
use crate::ephemeris::Ephemeris;
use crate::gravity::StateVector;

// ANCHOR: curve
/// The way of a body, in pieces. The theory is asked only when a new piece begins.
#[derive(Clone, Debug)]
pub struct Curve {
    /// The length of a piece, in seconds.
    length: f64,
    /// The number of the last piece, counted from J2000, and its coefficients.
    last: Option<(f64, Vec<DVec3>)>,
}
// ANCHOR_END: curve

impl Curve {
    /// So many times the theory is asked for a piece.
    pub const TERMS: usize = 14;

    // ANCHOR: new
    /// Looks for the longest pieces that follow a theory as closely as the theory follows
    /// itself: a date as one number is wrong by up to half a microsecond.
    pub fn new(theory: &dyn Ephemeris) -> Self {
        const LONGEST: f64 = 64.0 * DAY;
        /// In seconds. Below it, the search gives up.
        const SHORTEST: f64 = 10.0;
        const LATE: f64 = 1e-6;
        const ROUNDED: f64 = 1e-13;
        /// A place where the curve does not meet the theory, near the end of a piece.
        const BETWEEN: f64 = 0.97;
        let follows = |length: &f64| {
            let mut curve = Self::with_pieces(*length);
            (0..8).all(|number| {
                let seconds = (f64::from(number) + BETWEEN) * length;
                let exact = theory.state_at(MJD_J2000 + seconds / DAY);
                let ours = curve.state_at(theory, MJD_J2000 + seconds / DAY);
                let allowed =
                    LATE * exact.velocity.length() + ROUNDED * exact.position.length();
                (ours - exact).position.length() <= allowed
            })
        };
        let mut lengths = (0..20).map(|halvings| LONGEST * 0.5_f64.powi(halvings));
        // Other days may be harder, so it takes half of what was good on these.
        let length = lengths.find(follows).unwrap_or(SHORTEST) / 2.0;
        Self::with_pieces(length)
    }
    // ANCHOR_END: new

    /// A curve with pieces of this length, in seconds.
    pub fn with_pieces(length: f64) -> Self {
        Self { length, last: None }
    }

    /// The length of a piece, in seconds.
    pub fn length(&self) -> f64 {
        self.length
    }

    // ANCHOR: state
    /// The state at a date. The pieces lie always at the same dates, so the result does
    /// not depend on the way there.
    pub fn state_at(&mut self, theory: &dyn Ephemeris, date: f64) -> StateVector {
        let time = (date - MJD_J2000) * DAY;
        let number = (time / self.length).floor();
        let begin = number * self.length;
        let half = self.length / 2.0;
        if self.last.as_ref().is_none_or(|(last, _)| *last != number) {
            let place = |x: f64| {
                let date = MJD_J2000 + (begin + (x + 1.0) * half) / DAY;
                theory.state_at(date).position
            };
            self.last = Some((number, chebyshev::fit(Self::TERMS, place)));
        }
        let terms = self.last.as_ref().map_or(&[][..], |(_, terms)| terms);
        let x = (time - begin) / half - 1.0;
        let [position, slope] = chebyshev::sum(terms, x);
        StateVector {
            position,
            velocity: slope / half,
        }
    }
    // ANCHOR_END: state
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    /// The Moon on a circle. It counts how often somebody asks.
    #[derive(Default)]
    struct Circle(AtomicU32);

    impl Circle {
        const RADIUS: f64 = 3.844e8;

        /// The angle that it covers in a day.
        const RATE: f64 = TAU / 27.32;

        fn questions(&self) -> u32 {
            self.0.swap(0, Ordering::Relaxed)
        }
    }

    impl Ephemeris for Circle {
        fn state_at(&self, mjd: f64) -> StateVector {
            self.0.fetch_add(1, Ordering::Relaxed);
            let (sine, cosine) = ((mjd - MJD_J2000) * Self::RATE).sin_cos();
            StateVector {
                position: DVec3::new(cosine, 0.0, sine) * Self::RADIUS,
                velocity: DVec3::new(-sine, 0.0, cosine)
                    * (Self::RADIUS * Self::RATE / DAY),
            }
        }
    }

    // ANCHOR: test_curve
    #[test]
    fn a_curve_asks_rarely_and_answers_well() {
        let moon = Circle::default();
        let mut curve = Curve::new(&moon);
        moon.questions();
        let epoch = MJD_J2000 + 9000.0;
        // A day in steps of a minute.
        let steps = (0..1440).map(|minute| f64::from(minute) * 60.0);
        let states: Vec<_> = steps
            .map(|seconds| (seconds, curve.state_at(&moon, epoch + seconds / DAY)))
            .collect();
        let pieces = (DAY / curve.length()).ceil() as usize + 1;
        assert!(moon.questions() as usize <= pieces * Curve::TERMS);
        for (seconds, state) in states {
            let error = state - moon.state_at(epoch + seconds / DAY);
            assert!(
                error.position.length() < 2e-3,
                "{error:?} after {seconds} s"
            );
            assert!(
                error.velocity.length() < 1e-7,
                "{error:?} after {seconds} s"
            );
        }
    }
    // ANCHOR_END: test_curve

    #[test]
    fn the_way_there_does_not_matter() {
        let moon = Circle::default();
        let mut curve = Curve::new(&moon);
        let epoch = MJD_J2000 - 1234.5;
        let direct = curve.clone().state_at(&moon, epoch + 58.0);
        for days in [0.0, 104.0, -104.0, 57.0, 59.0] {
            curve.state_at(&moon, epoch + days);
        }
        assert_eq!(curve.state_at(&moon, epoch + 58.0), direct);
    }

    /// Something that goes around a large circle ten times in a second.
    struct Shaking;

    impl Ephemeris for Shaking {
        fn state_at(&self, mjd: f64) -> StateVector {
            let angle = (mjd - MJD_J2000) * DAY * 10.0 * TAU;
            StateVector {
                position: DVec3::new(angle.cos(), 0.0, angle.sin()) * 1e8,
                velocity: DVec3::ZERO,
            }
        }
    }

    #[test]
    fn a_way_that_no_curve_follows_gets_short_pieces() {
        assert!(Curve::new(&Shaking).length() < 10.0);
    }
}
