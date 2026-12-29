//! A Delta-glider on its way from an orbit to a place on the ground, without engines.

use std::f64::consts::{PI, TAU};

use orbiter_core::aerodynamics::{AirControl, AirControls, Airframe, Posture, Stream};
use orbiter_core::atmosphere::US_STANDARD_1976;
use orbiter_core::attitude::Leveled;
use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::vessel::Group;

use crate::flight::Flight;
use crate::path::{RADIUS, density, gravity, runge_kutta};
use crate::steering::Wish;

/// Where the entry ends and the approach begins: the speed over the ground, in m/s.
pub const ARRIVAL: f64 = 750.0;

// ANCHOR: attack
/// The angle of attack for a speed, in degrees: high as long as it is hot.
pub fn attack(speed: f64) -> f64 {
    if speed > 5.8e3 { 40.0 } else { 11.0 }
}
// ANCHOR_END: attack

/// A ship as the forecast sees it: a point that goes straight ahead.
#[derive(Clone, Copy, Debug)]
pub struct Forecast<'a> {
    /// Its wings.
    pub frame: &'a Airframe,
    /// Its mass, in kilograms.
    pub mass: f64,
    /// Its rudders. The elevator that holds the nose up costs some speed.
    pub controls: AirControls,
    /// The speed of the ground in the direction of flight, in m/s.
    pub ground: f64,
}

/// The altitude, the distance over the ground, and the speed over the ground: forward and
/// upward. In meters and m/s.
pub type Point = [f64; 4];

impl Forecast<'_> {
    // ANCHOR: push
    /// The accelerations by drag and by lift at an altitude and a speed.
    pub fn push(&self, altitude: f64, speed: f64) -> [f64; 2] {
        let angle = attack(speed).to_radians();
        let load = self.frame.load(&Posture {
            stream: Stream {
                velocity: DVec3::new(0.0, -angle.sin(), angle.cos()) * speed,
                density: density(altitude),
                mach: speed / US_STANDARD_1976.speed_of_sound(altitude.min(86e3)),
            },
            spin: DVec3::ZERO,
            controls: self.controls,
            states: &[],
            stopping: DVec3::INFINITY,
            bulk: 0.0,
        });
        let along = DVec3::new(0.0, -angle.sin(), angle.cos());
        let across = DVec3::new(0.0, angle.cos(), angle.sin());
        [-load.force.dot(along), load.force.dot(across)].map(|force| force / self.mass)
    }
    // ANCHOR_END: push

    // ANCHOR: lean
    /// The cosine of the bank with which a ship sinks calmly, if it leans by `bank` on
    /// average.
    pub fn lean(
        &self,
        bank: f64,
        climb: f64,
        speed: f64,
        [drag, lift]: [f64; 2],
    ) -> f64 {
        /// How fast a wrong vertical speed disappears, per second.
        const FIRM: f64 = 0.05;
        /// The air becomes denser by the factor e over so many meters.
        const LAYER: f64 = 7e3;
        if lift < 0.1 {
            return 1.0;
        }
        let sink = 2.0 * STANDARD_GRAVITY * LAYER * drag / (speed * lift * bank.cos());
        (bank.cos() - (climb + sink) * FIRM / lift).clamp(0.2, 1.0)
    }
    // ANCHOR_END: lean

    // ANCHOR: range
    /// How far the ship comes until it has its speed of arrival, if it leans by `bank`.
    pub fn range(&self, start: Point, bank: f64) -> f64 {
        let rate = |[altitude, _, ahead, climb]: Point| {
            let speed = ahead.hypot(climb);
            let push = self.push(altitude, speed);
            let up = push[1] * self.lean(bank, climb, speed, push);
            let radius = RADIUS + altitude;
            let over_stars = ahead + self.ground;
            let [cosine, sine] = [ahead / speed, climb / speed];
            [
                climb,
                ahead * RADIUS / radius,
                -push[0] * cosine - up * sine - over_stars * climb / radius,
                -push[0] * sine + up * cosine - gravity(altitude)
                    + over_stars * over_stars / radius,
            ]
        };
        let mut point = start;
        for _ in 0..5000 {
            if point[2] < ARRIVAL || point[0] < 0.0 {
                break;
            }
            point = runge_kutta(point, if point[0] > 130e3 { 20.0 } else { 4.0 }, rate);
        }
        point[1]
    }

    /// The bank with which the ship comes as far as it shall, in radians.
    pub fn bank_for(&self, start: Point, distance: f64) -> f64 {
        let [mut small, mut large] = [0.0, 75f64.to_radians()];
        for _ in 0..10 {
            let middle = (small + large) / 2.0;
            // Who leans more comes less far.
            if self.range(start, middle) > distance {
                small = middle;
            } else {
                large = middle;
            }
        }
        (small + large) / 2.0
    }
    // ANCHOR_END: range
}

/// The way to a place on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Homecoming {
    /// Its longitude and its latitude, in radians.
    pub goal: [f64; 2],
    /// So far before it the entry shall end, in meters.
    pub before: f64,
    /// The bank on average, in radians.
    pub bank: f64,
    /// Whether the ship leans to the right.
    pub is_right: bool,
    /// How often it has changed the side.
    pub turns: u32,
    /// The steps since the start.
    ticks: u32,
}

impl Homecoming {
    /// To a place in degrees.
    pub fn new(goal: [f64; 2], before: f64) -> Self {
        Self {
            goal: goal.map(f64::to_radians),
            before,
            bank: 50f64.to_radians(),
            is_right: false,
            turns: 0,
            ticks: 0,
        }
    }

    // ANCHOR: bearing
    /// The distance to the goal over the ground, in meters, and its direction from the
    /// north to the east.
    pub fn bearing(&self, place: Place) -> [f64; 2] {
        let [longitude, latitude] = self.goal;
        let goal = Place {
            longitude,
            latitude,
            radius: 1.0,
        };
        let there = place.horizon().direction_from_parent(goal.into());
        let ahead = there.x.hypot(there.z);
        [RADIUS * ahead.atan2(there.y), there.x.atan2(there.z)]
    }
    // ANCHOR_END: bearing

    /// The ship as a point, `slower` m/s slower than it is, and what a forecast needs.
    pub fn forecast(flight: &Flight, slower: f64) -> (Point, Forecast<'_>) {
        let around = flight.around();
        let ahead = DVec2::new(around.velocity.x, around.velocity.z);
        let ground = flight.velocity() - around.velocity;
        let ground = DVec2::new(ground.x, ground.z).dot(ahead.normalize_or_zero());
        let point = [
            around.altitude,
            0.0,
            ahead.length() - slower,
            around.velocity.y,
        ];
        let mut controls = AirControls::default();
        controls.set(AirControl::Elevator, 1.0);
        controls.set(AirControl::ElevatorTrim, 1.0);
        let forecast = Forecast {
            frame: flight.airframe(),
            mass: flight.mass(),
            controls,
            ground,
        };
        (point, forecast)
    }

    // ANCHOR: burn
    /// How far the ship would come if it slowed down now by so many m/s.
    pub fn range_after(&self, flight: &Flight, slower: f64) -> f64 {
        let (point, forecast) = Self::forecast(flight, slower);
        forecast.range(point, self.bank)
    }

    /// Waits for the right moment, and slows down.
    pub fn leave_orbit(&self, flight: &mut Flight, slower: f64) {
        const EARTH: f64 = TAU * RADIUS;
        let behind = |flight: &Flight| {
            let [distance, direction] = self.bearing(flight.around().place);
            let velocity = flight.around().velocity;
            let course = velocity.x.atan2(velocity.z);
            // If the goal is behind the ship, the way leads around the Earth.
            let ahead = if (direction - course).cos() > 0.0 {
                distance
            } else {
                EARTH - distance
            };
            let range = self.range_after(flight, slower) + self.before;
            (ahead - range).rem_euclid(EARTH)
        };
        loop {
            let left = behind(flight) / flight.around().speed();
            if left < 1.0 {
                break;
            }
            flight.wait((left / 2.0).clamp(1.0, 600.0).round(), 1.0);
        }
        let backward = |flight: &mut Flight| {
            let velocity = flight.velocity();
            Some(DQuat::from(Leveled {
                heading: (-velocity.x).atan2(-velocity.z),
                pitch: 0.0,
                bank: 0.0,
            }))
        };
        flight.fly_as(60.0, backward);
        flight.throttle(Group::Main, 1.0);
        let seconds = slower * flight.mass() / flight.thrust(0.0).length();
        flight.fly_as(seconds, backward);
        flight.throttle(Group::Main, 0.0);
        // Nobody has to steer until the air begins.
        while flight.around().altitude > 130e3 {
            flight.wait(10.0, 1.0);
        }
    }
    // ANCHOR_END: burn

    // ANCHOR: wish
    /// What the pilot shall do now, or `None` at the end of the entry.
    pub fn wish(&mut self, flight: &Flight) -> Option<Wish> {
        /// How far the goal may be to the side of the path before the ship turns to it.
        const WIDE: f64 = 0.3;
        let around = flight.around();
        let speed = around.speed();
        if speed < ARRIVAL {
            return None;
        }
        let (point, forecast) = Self::forecast(flight, 0.0);
        let [distance, direction] = self.bearing(around.place);
        if around.altitude < 120e3 && self.ticks.is_multiple_of(200) {
            self.bank = forecast.bank_for(point, distance - self.before);
        }
        self.ticks += 1;
        let course = around.velocity.x.atan2(around.velocity.z);
        let aside = (direction - course + PI).rem_euclid(TAU) - PI;
        if aside.abs() > WIDE && (aside > 0.0) != self.is_right {
            self.is_right = aside > 0.0;
            self.turns += 1;
        }
        let push = forecast.push(around.altitude, speed);
        let lean = forecast.lean(self.bank, around.velocity.y, speed, push);
        let side = if self.is_right { -1.0 } else { 1.0 };
        Some(Wish {
            attack: attack(speed),
            bank: side * lean.acos().to_degrees(),
        })
    }
    // ANCHOR_END: wish
}
