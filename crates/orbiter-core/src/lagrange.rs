//! The five points where a ship keeps its place between two bodies.
//!
//! New: the original's core does not know these points.

use std::f64::consts::FRAC_PI_3;

use glam::DVec3;

use crate::frames::turn;
use crate::gravity::StateVector;
use crate::sources::Source;

// ANCHOR: line
/// Where the three points on the line through both bodies are: at which multiple of the
/// way from the large body to the small one, for L1, L2 and L3.
///
/// `share` is the part of the small body in the mass of both.
pub fn on_the_line(share: f64) -> [f64; 3] {
    // What pushes outward: the turn around the center of mass, less the two pulls.
    let push = |x: f64| {
        let pull = |offset: f64, share: f64| share * offset / offset.abs().powi(3);
        x - share - pull(x, 1.0 - share) - pull(x - 1.0, share)
    };
    [(0.0, 1.0), (1.0, 2.0), (-2.0, 0.0)].map(|(low, high)| {
        // It grows all the way from one end to the other, so half of the way is enough to
        // know on which side of the point we are.
        let (low, high) = (0..60).fold((low, high), |(low, high), _| {
            let middle = f64::midpoint(low, high);
            if push(middle) < 0.0 {
                (middle, high)
            } else {
                (low, middle)
            }
        });
        f64::midpoint(low, high)
    })
}
// ANCHOR_END: line

// ANCHOR: points
/// The states of ships in the points L1 to L5, relative to the large body.
///
/// `small` is the state of the small body. The orbit may be an ellipse; then the whole
/// figure breathes with it.
pub fn points(small: StateVector, share: f64) -> [StateVector; 5] {
    let axis = small.angular_momentum().normalize_or_zero();
    let [l1, l2, l3] = on_the_line(share).map(|x| small * x);
    let [l4, l5] = [FRAC_PI_3, -FRAC_PI_3].map(|angle| turn(axis * angle) * small);
    [l1, l2, l3, l4, l5]
}
// ANCHOR_END: points

// ANCHOR: jacobi
/// What never changes for a ship near two bodies on circles, in J/kg: the energy, less what
/// the turn of the two has given or taken. Everything refers to the center of mass.
///
/// `rate` is the angular velocity of the two bodies, in radians per second.
pub fn jacobi(ship: StateVector, bodies: [Source; 2], rate: DVec3) -> f64 {
    let energy = ship.velocity.length_squared() / 2.0
        - bodies
            .iter()
            .map(|body| body.mu / body.position.distance(ship.position))
            .sum::<f64>();
    energy - rate.dot(ship.angular_momentum())
}
// ANCHOR_END: jacobi

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, assert_near};

    use super::*;
    use crate::elements::{Elements, Orbit};
    use crate::integrators::{Method, falling};
    use crate::sources::acceleration;

    const EARTH: f64 = 3.986_004_4e14;
    const MOON: f64 = 4.902_800e12;
    const SHARE: f64 = MOON / (EARTH + MOON);

    fn moon(eccentricity: f64) -> Orbit {
        let elements = Elements {
            semi_major_axis: 3.844e8,
            eccentricity,
            inclination: 0.09,
            ..Elements::default()
        };
        Orbit::new(elements, EARTH + MOON)
    }

    #[test]
    fn the_points_on_the_line_are_where_books_have_them() {
        // From the center of mass, for a share of 0.0121506, as in many papers.
        let points = on_the_line(0.012_150_6).map(|x| x - 0.012_150_6);
        assert_near(points, [0.836_915, 1.155_682, -1.005_063], 1e-6);
    }

    // ANCHOR: test_fall
    #[test]
    fn a_ship_in_a_point_falls_like_the_moon() {
        for time in [0.0, 5.0e5, 1.5e6] {
            let moon = moon(0.0549).state_at(time);
            let fall = |position: DVec3| {
                let source = Source {
                    position: moon.position,
                    mu: MOON,
                };
                acceleration(position, EARTH, [source])
            };
            // As if the acceleration were a velocity: `points` turns and stretches both.
            let of_moon = StateVector {
                position: moon.position,
                velocity: moon.position * -(EARTH + MOON)
                    / moon.position.length().powi(3),
            };
            let axis = moon.angular_momentum().normalize();
            for (place, x) in points(moon, SHARE).iter().zip(on_the_line(SHARE)) {
                let expected = of_moon.velocity * x;
                assert_near(fall(place.position), expected.into(), 1e-14);
            }
            for (place, side) in points(moon, SHARE)[3..].iter().zip([1.0, -1.0]) {
                let expected = turn(axis * side * FRAC_PI_3) * of_moon.velocity;
                assert_near(fall(place.position), expected.into(), 1e-14);
            }
        }
    }
    // ANCHOR_END: test_fall

    // ANCHOR: test_jacobi
    #[test]
    fn jacobis_constant_does_not_change() {
        const STEP: f64 = 600.0;
        let orbit = moon(0.0);
        let start = orbit.state_at(0.0);
        let rate = start.angular_momentum() / start.position.length_squared();
        let constant = |ship: StateVector, moon: StateVector| {
            let center = moon * SHARE;
            let bodies =
                [(StateVector::default(), EARTH), (moon, MOON)].map(|(body, mu)| {
                    Source {
                        position: (body - center).position,
                        mu,
                    }
                });
            jacobi(ship - center, bodies, rate)
        };
        // Close to L1, from where it falls toward the Moon or the Earth.
        let mut ship = points(start, SHARE)[0];
        ship.position *= 1.001;
        let before = constant(ship, start);
        for step in 0..60 * 144 {
            let time = f64::from(step) * STEP;
            let rate = falling(|part, position| {
                let source = Source {
                    position: orbit.state_at(time + part).position,
                    mu: MOON,
                };
                acceleration(position, EARTH, [source])
            });
            ship = Method::Rk8.step(ship, STEP, rate);
        }
        let end = 60.0 * 144.0 * STEP;
        let [l1, ..] = points(orbit.state_at(end), SHARE);
        assert!(ship.position.distance(l1.position) > 1e7);
        assert_close(constant(ship, orbit.state_at(end)), before, 1e-9);
    }
    // ANCHOR_END: test_jacobi
}
