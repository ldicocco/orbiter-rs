//! From a runway on the Earth to a landing pad on the Moon, for Chapter 17.
//!
//! The way between the two worlds is the program of Volume 2, Chapter 17. New are its two
//! ends, and a plan that begins with the landing.

use std::f64::consts::PI;
use std::sync::Arc;

use bevy::prelude::*;
use orbiter_core::autopilot::Direction;
use orbiter_core::constants::DAY;
use orbiter_core::elements::Orbit;
use orbiter_core::engine::gain;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::harmonics::Harmonics;
use orbiter_core::rigid::Turning;
use orbiter_core::system::{CelestialBody, System};
use orbiter_core::vessel::{Device, Group};
use orbiter_sim::advance;
use orbiter_sim::animations::Turn;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::pilot::{Control, Pilot};
use orbiter_sim::ships::Uneven;
use orbiter_sim::turning::Attitude;
use volume_2::flight as pilot;
use volume_2::voyage::Voyage;

use crate::climb::Climb;
use crate::flight::{Failure, Flight};
use crate::goal::{Goal, LUNAR, Landing, body, offset};
use crate::landing::Gate;
use crate::runway::Parked;
use crate::steering::Wish;

/// The exhaust speed of the Delta-glider, in m/s.
const EXHAUST: f64 = 40e3;

/// The altitude of the parking orbit around the Earth, in meters.
const LOW: f64 = 200e3;

// ANCHOR: log
/// A line in the log book.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// What happened.
    pub what: &'static str,
    /// The date.
    pub date: f64,
    /// The nearest body.
    pub body: String,
    /// The altitude above its mean radius, in meters.
    pub altitude: f64,
    /// The speed as seen from its center, in m/s.
    pub speed: f64,
    /// The mass of the ship with its fuel, in kilograms.
    pub mass: f64,
}

/// The log book of a flight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Log(pub Vec<Entry>);

impl Log {
    /// Writes down where a ship is now.
    fn note(&mut self, what: &'static str, cockpit: Cockpit) {
        // Not the body that pulls most: on half of the way this is the Sun.
        let nearest = cockpit.bodies()[0];
        let motion = cockpit.motion(cockpit.ship, nearest).expect("a ship");
        let radius = cockpit.radius(nearest).expect("a body");
        self.0.push(Entry {
            what,
            date: cockpit.clock().date(),
            body: cockpit.name(nearest).to_owned(),
            altitude: motion.position.length() - radius,
            speed: motion.velocity.length(),
            mass: cockpit.mass(cockpit.ship).expect("a ship"),
        });
    }

    /// The change of velocity for which the fuel between two lines was good, in m/s.
    pub fn change(&self, from: usize, to: usize) -> f64 {
        gain(EXHAUST, self.0[from].mass, self.0[to].mass)
    }
}
// ANCHOR_END: log

// ANCHOR: orders
/// What the pilot did on the way to the Moon, by the clock.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Orders {
    /// The date at which the burn begins that leaves the Earth.
    pub ignition: f64,
    /// Its length, in seconds.
    pub burn: f64,
    /// The date of the correction.
    pub correction: f64,
    /// The change of velocity then, in the axes of the solar system, in m/s.
    pub push: DVec3,
    /// How the ship then passes the Moon, as [`offset`] measures it.
    pub offset: DVec3,
}

/// What comes out if somebody follows them blindly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outcome {
    /// The angle between the nose and the path when the burn begins, in radians.
    pub lag: f64,
    /// The altitude at which the ship passes the Moon, in meters.
    pub pass: f64,
    /// How far beside the point it passes for which it was sent off, in meters.
    pub miss: f64,
}
// ANCHOR_END: orders

// ANCHOR: nature
/// How exactly the world of a flight is computed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nature {
    /// The model of the Earth's air, by the name of its module in the original.
    pub air: &'static str,
    /// Whether the Earth and the Moon pull with all their lumps, and not like balls.
    pub has_lumps: bool,
    /// The longest step between the two worlds, in seconds.
    pub step: f64,
    /// So many seconds before a burn the steps become short, so that the nose has time to
    /// follow the path.
    pub calm: f64,
}

/// As the simulator does it if nobody changes an option.
impl Default for Nature {
    fn default() -> Self {
        Self {
            air: "EarthAtmJ71G",
            has_lumps: false,
            step: 60.0,
            calm: 120.0,
        }
    }
}

impl Nature {
    /// The world of a ship on the ground.
    fn begin(&self, orbiter: &Installation, ship: &Parked) -> Result<Flight, Failure> {
        let system = System::read(orbiter, "Sol")?;
        let mut fields = Vec::new();
        if self.has_lumps {
            let is_near =
                |body: &&CelestialBody| ["Earth", "Moon"].contains(&&*body.name);
            for body in system.bodies.iter().filter(is_near) {
                fields.push((&body.name, Harmonics::read(orbiter, body)?));
            }
        }
        let mut flight = ship.begin_in(orbiter, |mut system| {
            let mut bodies = system.bodies.iter_mut();
            if let Some(earth) = bodies.find(|body| body.name == "Earth") {
                earth.air.module = Some(self.air.to_owned());
            }
            system
        })?;
        for (name, field) in fields {
            let body = body(flight.cockpit(), name).ok_or("a body")?;
            let mut body = flight.app.world_mut().entity_mut(body);
            if let Some(field) = field {
                body.insert(Uneven(Arc::new(field)));
            }
        }
        Ok(flight)
    }
}
// ANCHOR_END: nature

impl Nature {
    /// Coasts until the date of a burn.
    fn coast(&self, voyage: &mut Voyage, date: f64) {
        voyage.cruise(date - self.calm / DAY, self.step);
        if self.calm > 0.0 {
            voyage.cruise(date, 1.0);
        }
    }
}

/// A flight from the runway in Florida to a pad on the Moon.
#[derive(Clone, Copy, Debug)]
pub struct Journey<'a> {
    /// The files of the simulator.
    pub orbiter: &'a Installation,
    /// The date at which the brakes are released.
    pub start: f64,
    /// The name of the base, and the number of the pad.
    pub pad: (&'a str, usize),
    /// Its world.
    pub nature: Nature,
    /// How low the ship comes above the Moon before it brakes, in meters.
    pub lowest: f64,
    /// The part of the thrust with which it brakes.
    pub share: f64,
}

impl Journey<'_> {
    // ANCHOR: fly
    /// The whole way.
    pub fn fly(&self, log: &mut Log) -> Result<(Flight, Orders), Failure> {
        let (mut flight, orders) = self.fly_to_the_gate(log)?;
        let goal = Goal::find(flight.cockpit(), self.pad.0, self.pad.1)?;
        flight.operate(Device::RetroDoors, Turn::Open);
        flight.operate(Device::Gear, Turn::Open);
        flight.touch_down(goal.pad, Gate::default());
        log.note("on the pad", flight.cockpit());
        Ok((flight, orders))
    }

    /// The way to a point just before the pad.
    pub fn fly_to_the_gate(&self, log: &mut Log) -> Result<(Flight, Orders), Failure> {
        let flight = self.launch(log)?;
        let (voyage, landing, orders) = self.cross(flight, log)?;
        Ok((self.descend(voyage, landing, log)?, orders))
    }
    // ANCHOR_END: fly

    // ANCHOR: launch
    /// From the runway to the parking orbit.
    pub fn launch(&self, log: &mut Log) -> Result<Flight, Failure> {
        let parked = Parked {
            date: self.start,
            ..Parked::default()
        };
        let mut flight = self.nature.begin(self.orbiter, &parked)?;
        log.note("brakes off", flight.cockpit());
        flight.take_off(150.0, 10.0);
        log.note("in the air", flight.cockpit());
        flight.operate(Device::Gear, Turn::Close);
        flight.throttle(Group::Main, 0.5);
        flight.turn_to_the_east();
        log.note("course east", flight.cockpit());
        let climb = Climb {
            altitude: LOW,
            inclination: 28.7,
            steepest: 40.0,
        };
        climb.fly(&mut flight, |_, _| ());
        log.note("parking orbit", flight.cockpit());
        Ok(flight)
    }
    // ANCHOR_END: launch

    // ANCHOR: cross
    /// From the parking orbit around the Earth to that around the Moon.
    fn cross(
        &self,
        flight: Flight,
        log: &mut Log,
    ) -> Result<(Voyage, Landing, Orders), Failure> {
        let goal = Goal::find(flight.cockpit(), self.pad.0, self.pad.1)?;
        let mut voyage = goal.voyage(flight);
        let (_, orbit) = voyage.around(goal.earth);
        let plan = voyage.search(voyage.two_pieces(3.0)).ok_or("no way")?;
        let mut after = orbit.state_at(plan.wait);
        after.velocity += plan.change * after.velocity.normalize();
        let axis = Orbit::from_state(after, orbit.mu).elements.semi_major_axis;

        voyage.flight.point(Direction::Prograde);
        let half = voyage.duration(plan.change) / 2.0;
        let ignition = voyage.date() + (plan.wait - half) / DAY;
        self.nature.coast(&mut voyage, ignition);
        log.note("leaving the Earth", voyage.flight.cockpit());
        voyage.burn_to(goal.earth, axis);
        let burn = (voyage.date() - ignition) * DAY;
        log.note("engine off", voyage.flight.cockpit());

        voyage.cruise(voyage.date() + 0.1, self.nature.step);
        let correction = voyage.date();
        let (push, _) = goal.aim(&voyage).ok_or("no correction")?;
        voyage.flight.push(push);
        let (motion, _) = voyage.around(goal.earth);
        let [visit, _] = voyage.predict(motion, voyage.date());
        log.note("corrected", voyage.flight.cockpit());
        voyage.cruise(ignition + 2.0, self.nature.step);
        let (rest, landing) = goal.aim(&voyage).ok_or("no correction")?;
        voyage.flight.push(rest);
        log.note("corrected again", voyage.flight.cockpit());

        voyage.cruise(ignition + 2.8, self.nature.step);
        let (_, orbit) = voyage.around(goal.moon);
        let lowest = voyage.date() + orbit.time_to_periapsis(0.0) / DAY;
        let half = voyage.duration(voyage.capture(&orbit)) / 2.0;
        voyage.flight.point(Direction::Retrograde);
        self.nature.coast(&mut voyage, lowest - half / DAY);
        log.note("braking at the Moon", voyage.flight.cockpit());
        voyage.burn_to(goal.moon, orbit.periapsis_distance());
        log.note("orbit of the Moon", voyage.flight.cockpit());
        let orders = Orders {
            ignition,
            burn,
            correction,
            push,
            offset: offset(&visit),
        };
        Ok((voyage, landing, orders))
    }
    // ANCHOR_END: cross

    // ANCHOR: descend
    /// From the orbit around the Moon to the gate.
    fn descend(
        &self,
        mut voyage: Voyage,
        landing: Landing,
        log: &mut Log,
    ) -> Result<Flight, Failure> {
        let goal = Goal::find(voyage.flight.cockpit(), self.pad.0, self.pad.1)?;
        let radius = voyage.radius(goal.moon);
        let (_, orbit) = voyage.around(goal.moon);
        // Half a turn before the place where it brakes, the ship goes down.
        let lower = (2.0 * radius + LUNAR + self.lowest) / 2.0;
        let speed = (orbit.mu * (2.0 / (radius + self.lowest) - 1.0 / lower)).sqrt();
        let thrust = voyage.flight.cockpit().thrust(Group::Main) / voyage.flight.mass();
        let gate = Gate::default();
        let before = gate.begin(speed, self.share * thrust) / goal.pad.radius;
        let pad = goal.direction(voyage.flight.app.world(), landing.date);
        let place = orbit.anomaly_toward(pad) - before - PI;
        let wait = orbit.time_to(place, 0.0).ok_or("no orbit")?;
        let date = voyage.date() + wait / DAY;
        self.nature.coast(&mut voyage, date);
        voyage.burn_to(goal.moon, lower);
        log.note("on the way down", voyage.flight.cockpit());

        let (_, orbit) = voyage.around(goal.moon);
        let wait = orbit.time_to_periapsis(0.0) - 120.0;
        voyage.cruise(voyage.date() + wait / DAY, self.nature.step);
        voyage.flight.take_over();
        let pilot::Flight { app, ship, .. } = voyage.flight;
        let mut flight = Flight { app, ship };
        flight.wait_for(goal.pad, gate, self.share);
        log.note("braking", flight.cockpit());
        flight.brake_to(goal.pad, gate);
        log.note("at the gate", flight.cockpit());
        Ok(flight)
    }
    // ANCHOR_END: descend

    // ANCHOR: blind
    /// Flies to the Moon with orders from another flight, without looking.
    pub fn blind(&self, orders: Orders) -> Result<Outcome, Failure> {
        let flight = self.launch(&mut Log::default())?;
        let goal = Goal::find(flight.cockpit(), self.pad.0, self.pad.1)?;
        let mut voyage = goal.voyage(flight);
        voyage.flight.point(Direction::Prograde);
        self.nature.coast(&mut voyage, orders.ignition);
        let world = voyage.flight.app.world();
        let Attitude(Turning { attitude, .. }) =
            world.get(voyage.flight.ship).ok_or("nobody")?;
        let (motion, _) = voyage.around(goal.earth);
        let lag = (attitude * DVec3::Z).angle_between(motion.velocity);
        let end = orders.ignition + orders.burn / DAY;
        while voyage.date() < end {
            let rest = (end - voyage.date()) * DAY;
            let world = voyage.flight.app.world_mut();
            let mut pilot =
                world.get_mut::<Pilot>(voyage.flight.ship).ok_or("nobody")?;
            pilot.hold(Control::Fire(Group::Main), 1.0);
            advance(world, rest.min(0.5));
        }
        voyage.cruise(orders.correction, self.nature.step);
        voyage.flight.push(orders.push);
        voyage.cruise(orders.ignition + 2.0, self.nature.step);
        let (motion, _) = voyage.around(goal.earth);
        let [visit, _] = voyage.predict(motion, voyage.date());
        Ok(Outcome {
            lag,
            pass: visit.orbit.periapsis_distance() - voyage.radius(goal.moon),
            miss: (offset(&visit) - orders.offset).length(),
        })
    }
    // ANCHOR_END: blind
}

impl Flight {
    // ANCHOR: east
    /// Climbs in a curve to the right, until the way leads to the east.
    fn turn_to_the_east(&mut self) {
        self.fly(120.0, |flight| {
            let DVec3 { x, y, z } = flight.around().velocity;
            let left = 90.0 - x.atan2(z).to_degrees();
            let climb = y.atan2(x.hypot(z)).to_degrees();
            (left > 3.0).then_some(Wish {
                attack: (20.0 - climb).clamp(2.0, 14.0),
                bank: -(3.0 * left).min(60.0),
            })
        });
    }
    // ANCHOR_END: east
}
