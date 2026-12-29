//! When a falling ship without wheels arrives at the ground.
//!
//! New: the original has no such moment. Ships with wheels are the business of
//!   [`contact`](crate::contact)

use glam::DVec3;

use crate::elements::Orbit;
use crate::flight::{Field, Flight};
use crate::gravity::StateVector;

// ANCHOR: touchdown
/// The seconds until a falling ship reaches the surface of a ball, and its state in this
/// moment, if this happens within `time`. The way there is a Kepler orbit.
// DIVERGES: the original has no such moment. Its ships are pushed up by springs.
pub fn touchdown(
    ship: StateVector,
    mu: f64,
    radius: f64,
    time: f64,
) -> Option<(f64, StateVector)> {
    let distance = ship.position.length();
    if distance <= radius {
        return Some((0.0, ship));
    }
    // The elements of an orbit cannot describe a ship that falls straight down. It gets a
    // little speed to the side, which is taken away again at the end.
    let smallest = (1e-6 * mu * distance).sqrt();
    let is_straight = ship.angular_momentum().length() < smallest;
    let aside = ship.position.any_orthogonal_vector().normalize() * smallest / distance;
    let orbit = Orbit::from_state(
        StateVector {
            velocity: ship.velocity + if is_straight { aside } else { DVec3::ZERO },
            ..ship
        },
        mu,
    );
    if orbit.periapsis_distance() >= radius {
        return None;
    }
    // The ship is above the ground now, and below it at the periapsis. If it is still
    // climbing, it begins to fall at the apoapsis.
    let lowest = orbit.time_to_periapsis(0.0);
    let highest = orbit.period().map_or(0.0, |period| lowest - period / 2.0);
    let (mut above, mut below) = (highest.max(0.0), lowest);
    if below < 0.0 || above > time {
        return None;
    }
    // Every round halves the interval. Fifty make less than a nanosecond of a day.
    for _ in 0..50 {
        let middle = (above + below) / 2.0;
        if orbit.state_at(middle).position.length() > radius {
            above = middle;
        } else {
            below = middle;
        }
    }
    let mut end = orbit.state_at(above);
    if is_straight {
        let up = ship.position / distance;
        end = StateVector {
            position: up * radius,
            velocity: up * end.velocity.dot(end.position.normalize()),
        };
    }
    (above <= time).then_some((above, end))
}

impl Flight {
    /// When and how the ship reaches the ground of the body to which it refers, if this
    /// happens during the step.
    pub fn touchdown(&self, field: &Field, radius: f64) -> Option<(f64, StateVector)> {
        touchdown(self.state, field.bodies[self.center].mu, radius, field.step)
    }
}
// ANCHOR_END: touchdown

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, assert_near};

    use super::*;

    const MU: f64 = 3.986e14;
    const RADIUS: f64 = 6.371e6;

    fn at(height: f64, up: f64, aside: f64) -> StateVector {
        StateVector {
            position: DVec3::X * (RADIUS + height),
            velocity: DVec3::new(up, 0.0, aside),
        }
    }

    #[test]
    fn a_stone_falls_as_galileo_says() {
        // 20 meters are 2 seconds, if the ground pulls with 9.82 m/s².
        let pull = MU / RADIUS.powi(2);
        for up in [0.0, 5.0, -5.0] {
            let fall = touchdown(at(20.0, up, 0.0), MU, RADIUS, 60.0);
            let (time, end) = fall.expect("it falls");
            let speed = (up * up + 2.0 * pull * 20.0).sqrt();
            assert_close(time, (up + speed) / pull, 1e-4);
            assert_near(end.velocity, [-speed, 0.0, 0.0], 1e-4);
            assert_near(end.position, [RADIUS, 0.0, 0.0], 1e-12);
        }
        let ship = at(20.0, 0.0, 0.0);
        assert_eq!(touchdown(ship, MU, RADIUS, 1.0), None);
        let ship = at(0.0, 5.0, 0.0);
        assert_eq!(touchdown(ship, MU, RADIUS, 1.0), Some((0.0, ship)));
    }

    #[test]
    fn it_ends_at_the_surface() {
        for (height, up, aside) in [
            (400e3, 0.0, 7500.0),
            (400e3, 3000.0, 6000.0),
            (4e8, -1000.0, 1.0),
            (1e7, -20e3, 100.0),
        ] {
            let ship = at(height, up, aside);
            let (_, end) = touchdown(ship, MU, RADIUS, 1e9).expect("it falls");
            assert_close(end.position.length(), RADIUS, 1e-9);
            assert!(end.position.dot(end.velocity) < 0.0);
            assert_close(end.energy(MU), ship.energy(MU), 1e-6);
        }
    }

    #[test]
    fn who_flies_past_does_not_land() {
        let circle = (MU / (RADIUS + 400e3)).sqrt();
        for (height, up, aside) in [
            (400e3, 0.0, circle),
            // Up and away.
            (400e3, 2e4, 0.0),
            // Down at 11 km/s, but beside the planet.
            (4e8, -11e3, 300.0),
        ] {
            assert_eq!(touchdown(at(height, up, aside), MU, RADIUS, 1e9), None);
        }
    }
}
