//! A rocket with two stages on its way to an orbit at 200 kilometers.

use std::f64::consts::FRAC_PI_2;
use std::iter;

use orbiter_core::glam::DVec2;

use super::path::{GRAVITY, RADIUS, density, gravity};

// ANCHOR: rocket
/// A stage with everything above it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    /// The mass at the beginning, in kilograms.
    pub mass: f64,
    /// How much of it is propellant.
    pub propellant: f64,
    /// In newtons.
    pub thrust: f64,
    /// The exhaust speed, in m/s.
    pub exhaust: f64,
}

/// A rocket and its flight plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rocket {
    /// The first and the second stage.
    pub stages: [Stage; 2],
    /// Drag coefficient times area, in m².
    pub drag_area: f64,
    /// How far it leans over after the start, in degrees.
    pub push: f64,
    /// The altitude of the orbit, in meters.
    pub target: f64,
    /// Above this ½ϱv² the first stage pushes with 70 % only, in pascals.
    pub hardest: f64,
}

impl Default for Rocket {
    fn default() -> Self {
        Self {
            stages: [
                Stage {
                    mass: 300e3,
                    propellant: 200e3,
                    thrust: 4e6,
                    exhaust: 300.0 * GRAVITY,
                },
                Stage {
                    mass: 85e3,
                    propellant: 72e3,
                    thrust: 700e3,
                    exhaust: 345.0 * GRAVITY,
                },
            ],
            // A coefficient of 0.4 and a diameter of 4 meters.
            drag_area: 0.4 * 12.6,
            push: 2.0,
            target: 200e3,
            hardest: f64::INFINITY,
        }
    }
}
// ANCHOR_END: rocket

/// A moment of the climb, over an Earth that does not turn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Climb {
    /// In seconds.
    pub time: f64,
    /// In meters.
    pub altitude: f64,
    /// Along the ground, in meters.
    pub distance: f64,
    /// Along the ground and upward, in m/s.
    pub velocity: DVec2,
    /// In kilograms.
    pub mass: f64,
    /// Whether the first stage is gone.
    pub second_stage: bool,
    /// What gravity, the air and steering have cost, in m/s.
    pub gravity_loss: f64,
    /// See above.
    pub drag_loss: f64,
    /// See above.
    pub steering_loss: f64,
}

impl Climb {
    /// The speed of a circular orbit at this altitude.
    pub fn circular_speed(&self) -> f64 {
        (gravity(self.altitude) * (RADIUS + self.altitude)).sqrt()
    }

    /// ½ϱv², in pascals.
    pub fn dynamic_pressure(&self) -> f64 {
        0.5 * density(self.altitude) * self.velocity.length_squared()
    }
}

// ANCHOR: arrive
/// The acceleration upward with which something arrives at an altitude after some
/// seconds, and does not climb any more when it is there.
pub fn arrive(missing: f64, climb: f64, seconds: f64) -> f64 {
    6.0 * missing / seconds.powi(2) - 4.0 * climb / seconds
}
// ANCHOR_END: arrive

impl Rocket {
    // ANCHOR: direction
    /// The direction in which the engine pushes.
    fn direction(&self, now: &Climb) -> DVec2 {
        if !now.second_stage {
            return match now.time {
                t if t < 12.0 => DVec2::Y,
                // Lean over a little, then let gravity bend the path.
                t if t < 24.0 => DVec2::from_angle(FRAC_PI_2 - self.push.to_radians()),
                _ => now.velocity.normalize(),
            };
        }
        let push = self.stages[1].thrust / now.mass;
        // The acceleration grows during the burn, so it takes less time than it seems.
        let left = ((now.circular_speed() - now.velocity.x) / push / 1.2).max(25.0);
        let climb = arrive(self.target - now.altitude, now.velocity.y, left);
        let radius = RADIUS + now.altitude;
        let up = climb + gravity(now.altitude) - now.velocity.x.powi(2) / radius;
        let sine = (up / push).clamp(-0.4, 0.7);
        DVec2::new((1.0 - sine * sine).sqrt(), sine)
    }
    // ANCHOR_END: direction

    // ANCHOR: step
    fn after(&self, now: Climb, step: f64) -> Climb {
        let stage = &self.stages[usize::from(now.second_stage)];
        let radius = RADIUS + now.altitude;
        let along = now.velocity.normalize_or(DVec2::Y);
        let is_hard = now.dynamic_pressure() > self.hardest;
        let thrust = stage.thrust * if is_hard { 0.7 } else { 1.0 };
        let push = self.direction(&now) * thrust / now.mass;
        let drag = now.dynamic_pressure() * self.drag_area / now.mass;
        let weight = gravity(now.altitude);
        let DVec2 { x, y } = now.velocity;
        // Up and forward change their directions while the rocket flies around the Earth.
        let curve = DVec2::new(-x * y / radius, x * x / radius);
        let rate = push - along * drag - DVec2::Y * weight + curve;
        Climb {
            time: now.time + step,
            altitude: now.altitude + y * step,
            distance: now.distance + x * RADIUS / radius * step,
            velocity: now.velocity + rate * step,
            mass: now.mass - thrust / stage.exhaust * step,
            gravity_loss: now.gravity_loss + weight * along.y * step,
            drag_loss: now.drag_loss + drag * step,
            steering_loss: now.steering_loss + (push.length() - push.dot(along)) * step,
            ..now
        }
    }
    // ANCHOR_END: step

    /// The whole climb, until the rocket has the speed of an orbit, no propellant, or
    /// falls into the sea.
    pub fn launch(self, step: f64) -> impl Iterator<Item = Climb> {
        let [first, second] = self.stages;
        let start = Climb {
            mass: first.mass,
            ..Climb::default()
        };
        iter::successors(Some(start), move |now| {
            let next = self.after(*now, step);
            let is_empty =
                !now.second_stage && next.mass <= first.mass - first.propellant;
            let next = Climb {
                mass: if is_empty { second.mass } else { next.mass },
                second_stage: now.second_stage || is_empty,
                ..next
            };
            let is_going = next.velocity.x < next.circular_speed()
                && next.mass > second.mass - second.propellant
                && next.altitude >= 0.0;
            is_going.then_some(next)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: test_arrive
    #[test]
    fn the_law_arrives_at_the_right_height_and_stops_climbing() {
        const STEP: f64 = 0.01;
        let [mut height, mut climb] = [60e3, 900.0];
        for tick in 0..29_990 {
            let left = 300.0 - f64::from(tick) * STEP;
            climb += arrive(200e3 - height, climb, left) * STEP;
            height += climb * STEP;
        }
        assert!((height - 200e3).abs() < 1.0, "{height}");
        assert!(climb.abs() < 1.0, "{climb}");
    }
    // ANCHOR_END: test_arrive

    // ANCHOR: test_bill
    #[test]
    fn nothing_is_missing_in_the_bill() {
        let rocket = Rocket::default();
        let end = rocket.launch(0.01).last().unwrap();
        let [first, second] = rocket.stages;
        let gain = |stage: Stage, end: f64| stage.exhaust * (stage.mass / end).ln();
        let engines =
            gain(first, first.mass - first.propellant) + gain(second, end.mass);
        let losses = end.gravity_loss + end.drag_loss + end.steering_loss;
        let left = engines - losses - end.velocity.length();
        assert!(left.abs() < 1.0, "{left}");
    }
    // ANCHOR_END: test_bill
}
