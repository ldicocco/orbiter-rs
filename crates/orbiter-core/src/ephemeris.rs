//! What all orbital theories have in common, and how to ask them less often.
//!
//! Port of: Orbitersdk/include/CelBodyAPI.h, Src/Celbody/Vsop87/Vsop87.cpp
//! Not ported: the flags that describe the answer in every call; here the type of the
//!   answer is always the same

use crate::constants::DAY;
use crate::gravity::StateVector;

// ANCHOR: ephemeris
/// A theory that knows where a body is. C++: `CELBODY::clbkEphemeris`.
pub trait Ephemeris {
    /// The state relative to the parent, in the axes of the ecliptic of J2000, at a date
    /// in Terrestrial Time.
    fn state_at(&self, date: f64) -> StateVector;

    /// Which point of the body moves like this.
    fn point(&self) -> Point {
        Point::Center
    }
}

/// A point that a theory can describe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    /// The center of the body.
    Center,
    /// The center of mass of the body and its moons.
    Barycenter,
}
// ANCHOR_END: ephemeris

/// A borrowed theory is a theory, too.
impl<E: Ephemeris + ?Sized> Ephemeris for &E {
    fn state_at(&self, date: f64) -> StateVector {
        (**self).state_at(date)
    }

    fn point(&self) -> Point {
        (**self).point()
    }
}

// ANCHOR: sampled
/// A theory that is asked only every few minutes. A curve connects the answers.
#[derive(Clone, Debug)]
pub struct Sampled<E> {
    theory: E,
    epoch: f64,
    interval: f64,
    /// The number of the last interval, and the states at its two ends.
    last: Option<(f64, [StateVector; 2])>,
}

impl<E: Ephemeris> Sampled<E> {
    /// Asks `theory` at the date `epoch` and at every `interval` seconds before and after.
    pub fn new(theory: E, epoch: f64, interval: f64) -> Self {
        Self {
            theory,
            epoch,
            interval,
            last: None,
        }
    }

    /// The state at a time in seconds since the epoch.
    // DIVERGES: the original takes its samples where the simulation happens to be. Here
    // they are always at the same times, and the result does not depend on the way there.
    pub fn state_at(&mut self, seconds: f64) -> StateVector {
        let count = seconds / self.interval;
        let number = count.floor();
        let ends = match self.last {
            Some((last, ends)) if last == number => ends,
            Some((last, [_, end])) if last + 1.0 == number => {
                [end, self.sample(number + 1.0)]
            }
            Some((last, [start, _])) if last - 1.0 == number => {
                [self.sample(number), start]
            }
            _ => [self.sample(number), self.sample(number + 1.0)],
        };
        self.last = Some((number, ends));
        between(ends, self.interval, count - number)
    }

    fn sample(&self, number: f64) -> StateVector {
        self.theory
            .state_at(self.epoch + number * self.interval / DAY)
    }
}
// ANCHOR_END: sampled

// ANCHOR: between
/// The cubic curve that begins and ends with the right positions *and* velocities, after
/// the part `u` of its `duration`. C++: `Interpolate`.
pub fn between([start, end]: [StateVector; 2], duration: f64, u: f64) -> StateVector {
    let (p0, v0) = (start.position, start.velocity * duration);
    let (p1, v1) = (end.position, end.velocity * duration);
    let (u2, u3) = (u * u, u * u * u);
    StateVector {
        position: p0 * (2.0 * u3 - 3.0 * u2 + 1.0)
            + v0 * (u3 - 2.0 * u2 + u)
            + p1 * (3.0 * u2 - 2.0 * u3)
            + v1 * (u3 - u2),
        velocity: ((p1 - p0) * (6.0 * u - 6.0 * u2)
            + v0 * (3.0 * u2 - 4.0 * u + 1.0)
            + v1 * (3.0 * u2 - 2.0 * u))
            / duration,
    }
}
// ANCHOR_END: between

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::{Elements, Orbit};

    // ANCHOR: test_slope
    #[test]
    fn a_curve_moves_as_fast_as_it_says() {
        /// Seconds between two samples, and a small part of them.
        const INTERVAL: f64 = 100.0;
        const PART: f64 = 1e-3;
        // Like Europa around Jupiter.
        let elements = Elements {
            semi_major_axis: 6.711e8,
            eccentricity: 0.0094,
            ..Elements::default()
        };
        let moon = Orbit::new(elements, 1.2669e17);
        let ends = [0.0, INTERVAL].map(|time| moon.state_at(time));
        for number in 1..100 {
            let u = f64::from(number) / 100.0;
            let [before, now, after] =
                [u - PART, u, u + PART].map(|u| between(ends, INTERVAL, u));
            let moved = (after.position - before.position) / (2.0 * PART * INTERVAL);
            let error = (moved - now.velocity).length();
            assert!(error < 1e-5, "{error} m/s at {u}");
        }
    }
    // ANCHOR_END: test_slope
}
