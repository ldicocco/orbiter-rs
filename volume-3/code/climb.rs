//! A Delta-glider on its way into an orbit: first on its wings, then on its engines.

use orbiter_core::attitude::Leveled;
use orbiter_core::engine::gain;
use orbiter_core::glam::{DQuat, DVec2, DVec3, Vec3Swizzles};
use orbiter_core::vessel::Group;

use crate::flight::Flight;
use crate::rocket::arrive;

/// The exhaust speed of the Delta-glider, in m/s.
const EXHAUST: f64 = 40e3;

// ANCHOR: bill
/// Where the work of the engines goes, in m/s.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bill {
    /// What the propellant of the main engines was worth.
    pub engines: f64,
    /// Lost to the pressure of the air at the nozzles.
    pub nozzles: f64,
    /// Lost to drag.
    pub drag: f64,
    /// Lost to gravity.
    pub gravity: f64,
    /// Lost because the engines did not push along the path.
    pub steering: f64,
    /// Used by the small thrusters that turn the ship.
    pub thrusters: f64,
}

impl Bill {
    /// Adds what happens in a moment.
    fn add(&mut self, flight: &Flight, step: f64) {
        let around = flight.around();
        let along = around.stream.velocity.normalize_or_zero();
        let mass = flight.mass();
        let [space, here] = [0.0, around.pressure()].map(|p| flight.thrust(p) / mass);
        let drag = -flight.load_of_air(flight.rudders()).force.dot(along) / mass;
        let climb = around.velocity.y / around.speed().max(1.0);
        self.engines += space.length() * step;
        self.nozzles += (space - here).length() * step;
        self.steering += (here.length() - here.dot(along)) * step;
        self.drag += drag * step;
        self.gravity += flight.circle()[1] * climb * step;
    }

    /// What is left for the speed.
    pub fn rest(&self) -> f64 {
        self.engines - self.nozzles - self.drag - self.gravity - self.steering
    }
}
// ANCHOR_END: bill

// ANCHOR: plan
/// The plan of a climb, with angles in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climb {
    /// The altitude of the orbit, in meters.
    pub altitude: f64,
    /// The inclination of the orbit.
    pub inclination: f64,
    /// The steepest path.
    pub steepest: f64,
}
// ANCHOR_END: plan

impl Climb {
    // ANCHOR: missing
    /// The velocity that a ship still needs for its orbit: to the east and to the north.
    pub fn missing(&self, latitude: f64, circle: f64, velocity: DVec3) -> DVec2 {
        let sine = self.inclination.to_radians().cos() / latitude.cos();
        let east = sine.min(1.0);
        // The orbit crosses this latitude twice, once toward the north.
        let north = (1.0 - east * east).sqrt().copysign(velocity.z);
        DVec2::new(east, north) * circle - velocity.xz()
    }
    // ANCHOR_END: missing

    // ANCHOR: attitude
    /// Where the nose shall point now, in the frame of the horizon.
    fn attitude(&self, flight: &Flight) -> DQuat {
        /// Above this altitude the wings carry nothing any more, in meters.
        const THIN: f64 = 40e3;
        /// The nose stands so much above the path, in degrees.
        const ATTACK: f64 = 3.0;
        let around = flight.around();
        let velocity = flight.velocity();
        let [circle, weight] = flight.circle();
        let missing = self.missing(around.place.latitude, circle, velocity);
        let push = flight.thrust(around.pressure()).length() / flight.mass();
        let pitch = if around.altitude < THIN {
            // The path becomes flatter with the altitude.
            let path = self.steepest * (1.0 - 0.6 * around.altitude / THIN);
            (path + ATTACK).to_radians()
        } else {
            let left = (missing.length() / push).max(20.0);
            let above = self.altitude - around.altitude;
            // What gravity takes, and the curve around the planet gives back.
            let fall = weight * (1.0 - velocity.xz().length_squared() / circle.powi(2));
            let needed = fall + arrive(above, velocity.y, left);
            (needed / push).clamp(-0.5, 0.8).asin()
        };
        // In the last seconds the direction would jump.
        let ahead = if missing.length() > 100.0 {
            missing
        } else {
            velocity.xz()
        };
        DQuat::from(Leveled {
            heading: ahead.x.atan2(ahead.y),
            pitch,
            bank: 0.0,
        })
    }
    // ANCHOR_END: attitude

    /// Climbs until the ship has the speed of a circular orbit, and calls `report` every
    /// ten seconds.
    pub fn fly(&self, flight: &mut Flight, report: impl FnMut(f64, &Flight)) -> Bill {
        let bill = self.fly_for(3000.0, flight, report);
        flight.throttle(Group::Main, 0.0);
        bill
    }

    /// The same, but for a limited time. The engines stay on.
    pub fn fly_for(
        &self,
        seconds: f64,
        flight: &mut Flight,
        mut report: impl FnMut(f64, &Flight),
    ) -> Bill {
        const STEP: f64 = 0.1;
        let mut bill = Bill::default();
        let start = flight.mass();
        flight.throttle(Group::Main, 1.0);
        let mut ticks = 0;
        flight.fly_as(seconds, |flight| {
            if flight.velocity().length() >= flight.circle()[0] {
                return None;
            }
            if ticks % 100 == 0 {
                report(f64::from(ticks) * STEP, flight);
            }
            ticks += 1;
            bill.add(flight, STEP);
            Some(self.attitude(flight))
        });
        bill.thrusters = gain(EXHAUST, start, flight.mass()) - bill.engines;
        bill
    }
}

impl Flight {
    /// The speed of a circular orbit at this place, in m/s, and the weight of a kilogram.
    pub fn circle(&self) -> [f64; 2] {
        let (state, mu) = self.motion();
        let radius = state.position.length();
        [(mu / radius).sqrt(), mu / (radius * radius)]
    }

    /// The push of the main engines at a pressure of the air, along the axes of the ship,
    /// in newtons.
    pub fn thrust(&self, pressure: f64) -> DVec3 {
        self.engines(Group::Main)
            .map(|(engine, level)| engine.force(level, pressure))
            .sum()
    }
}
