//! A flight from one body to another, for Chapters 17 and 18: the plan with two pieces for
//! the way to the Moon, the search with the forecast, and the burns.

use bevy::prelude::*;
use orbiter_core::constants::DAY;
use orbiter_core::elements::Orbit;
use orbiter_core::files::Installation;
use orbiter_core::forecast::{Visit, aim};
use orbiter_core::gravity::StateVector;
use orbiter_core::maneuvers::Leap;
use orbiter_core::vessel::Group;
use orbiter_sim::advance;
use orbiter_sim::celestials::Sky;
use orbiter_sim::pilot::{Control, Pilot};
use orbiter_sim::predictions::Prediction;

use crate::flight::{Failure, Flight};

/// The exhaust of the Delta-glider, in m/s.
const EXHAUST: f64 = 40e3;

/// A ship between its two worlds, and what its pilot wants.
pub struct Voyage {
    /// The ship and the simulation.
    pub flight: Flight,
    /// Where it comes from.
    pub home: Entity,
    /// Where it goes.
    pub goal: Entity,
    /// The altitude at which it shall pass its goal, in meters.
    pub altitude: f64,
    /// Whether it shall pass ahead of the goal, and not behind it.
    pub is_ahead: bool,
}

/// The burn at the start.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// The seconds until the burn.
    pub wait: f64,
    /// The change of speed, in m/s.
    pub change: f64,
}

/// The scenario of Chapter 17.
pub const TO_THE_MOON: &str = include_str!("scenarios/to-the-moon.scn");
/// The scenario of Chapter 18.
pub const TO_MARS: &str = include_str!("scenarios/to-mars.scn");

impl Voyage {
    /// Begins with a scenario that has one ship, and with the names of both worlds.
    pub fn begin(
        orbiter: &Installation,
        scenario: &str,
        names: [&str; 2],
    ) -> Result<Self, Failure> {
        let flight = Flight::begin(orbiter, scenario)?;
        let [home, goal] = names.map(|name| flight.body(name).ok_or(name));
        Ok(Self {
            home: home?,
            goal: goal?,
            flight,
            altitude: 100e3,
            is_ahead: true,
        })
    }

    /// The date in the simulation.
    pub fn date(&self) -> f64 {
        self.flight.cockpit().clock().date()
    }

    /// The motion of the ship around a body, and the orbit that follows from it.
    pub fn around(&self, body: Entity) -> (StateVector, Orbit) {
        let cockpit = self.flight.cockpit();
        let motion = cockpit.motion(self.flight.ship, body).expect("a ship");
        let mu = cockpit.mu(body).expect("a mass");
        (motion, Orbit::from_state(motion, mu))
    }

    /// The mean radius of a body.
    pub fn radius(&self, body: Entity) -> f64 {
        self.flight.cockpit().radius(body).expect("a radius")
    }

    // ANCHOR: pieces
    /// The motion of the goal at a date, as seen from home.
    pub fn goal_at(&self, date: f64) -> StateVector {
        let sky = self.flight.app.world().resource::<Sky>();
        let state = |body| sky.at(date).find(|(other, _)| *other == body);
        let [goal, home] =
            [self.goal, self.home].map(|body| state(body).expect("it").1);
        StateVector::from(goal) - StateVector::from(home)
    }

    /// The first guess: until the arrival only the Earth pulls.
    pub fn two_pieces(&self, days: f64) -> Plan {
        let (_, orbit) = self.around(self.home);
        let mut plan = Plan {
            wait: 0.0,
            change: 0.0,
        };
        let mut time = days * DAY;
        // When the burn takes place depends on where the Moon will be, and the other way
        // around. A few rounds settle it.
        for _ in 0..10 {
            let arrival = self.date() + (plan.wait + time) / DAY;
            let goal = self.goal_at(arrival).position;
            let radius = orbit.elements.semi_major_axis;
            let leap = Leap::new(orbit.mu, radius, goal.length(), days * DAY);
            // The ship burns so much before the direction of the goal.
            let place = orbit.anomaly_toward(goal) - leap.angle;
            time = leap.time;
            plan = Plan {
                wait: orbit.time_to(place, 0.0).expect("a closed orbit"),
                change: leap.speed - orbit.speed(orbit.radius(place)),
            };
        }
        plan
    }
    // ANCHOR_END: pieces

    // ANCHOR: search
    /// Where the ship passes the Moon after a sudden burn, with the pull of all bodies, and
    /// where it comes back to the Earth.
    pub fn fly(&self, plan: Plan) -> [Visit; 2] {
        let (_, orbit) = self.around(self.home);
        let mut motion = orbit.state_at(plan.wait);
        motion.velocity += plan.change * motion.velocity.normalize();
        self.predict(motion, self.date() + plan.wait / DAY)
    }

    /// The same for a ship that is on its way already.
    pub fn predict(&self, motion: StateVector, date: f64) -> [Visit; 2] {
        let world = self.flight.app.world();
        let ship = Prediction::new(world, (self.home, motion), date, None);
        let mut ship = ship.expect("a sky");
        [self.goal, self.home].map(|body| {
            let end = ship.date() + 8.0;
            ship.visit(world, body, end).expect("a body")
        })
    }

    /// How far a visit is from the goal. A ship that passes ahead of the Moon goes
    /// around it against the Moon's own sense of motion.
    pub fn miss(&self, visit: &Visit) -> f64 {
        let normal = self.goal_at(self.date()).angular_momentum();
        let normal = if self.is_ahead { -normal } else { normal };
        visit.miss(self.radius(self.goal) + self.altitude, normal)
    }

    /// Changes the moment of the burn until the ship passes the Moon as it should.
    pub fn search(&self, first: Plan) -> Option<Plan> {
        let plan = |wait| Plan { wait, ..first };
        let wait = aim(first.wait, 1.0, 10.0, |wait| {
            self.miss(&self.fly(plan(wait))[0])
        })?;
        Some(plan(wait))
    }
    // ANCHOR_END: search

    // ANCHOR: free
    /// Changes also the speed, until the ship comes back to the Earth at a low altitude
    /// without another burn.
    pub fn free_return(&self, first: Plan) -> Option<Plan> {
        const LOW: f64 = 50e3;
        let normal = self.goal_at(self.date()).angular_momentum();
        let plan = |change| self.search(Plan { change, ..first });
        let change = aim(first.change, 1.0, 1e3, |change| {
            let home = plan(change).map(|plan| self.fly(plan)[1]);
            home.map_or(f64::NAN, |home| {
                home.miss(self.radius(self.home) + LOW, normal)
            })
        })?;
        plan(change)
    }
    // ANCHOR_END: free

    // ANCHOR: burn
    /// Burns the main engine until the orbit around a body has this semi-major axis.
    /// This is also what the Transfer MFD counts down.
    pub fn burn_to(&mut self, body: Entity, axis: f64) {
        let rest = |voyage: &Self| {
            let (motion, orbit) = voyage.around(body);
            let speed = orbit.mu * (2.0 / motion.position.length() - 1.0 / axis);
            speed.max(0.0).sqrt() - motion.velocity.length()
        };
        let forward = rest(self).signum();
        loop {
            let missing = forward * rest(self);
            if missing <= 0.0 {
                break;
            }
            let push = self.flight.cockpit().thrust(Group::Main) / self.flight.mass();
            let world = self.flight.app.world_mut();
            let mut pilot = world.get_mut::<Pilot>(self.flight.ship).expect("a pilot");
            pilot.hold(Control::Fire(Group::Main), 1.0);
            // The last steps are short, so that the burn does not end too late.
            advance(world, (0.5 * missing / push).clamp(1e-3, 0.5));
        }
    }

    /// The seconds that the main engine needs for a change of velocity.
    pub fn duration(&self, change: f64) -> f64 {
        let flow = self.flight.cockpit().thrust(Group::Main) / EXHAUST;
        self.flight.mass() / flow * -(-change / EXHAUST).exp_m1()
    }
    // ANCHOR_END: burn

    // ANCHOR: correct
    /// Finds out how much a push forward or backward changes the visit, and pushes.
    pub fn correct(&mut self) -> Option<f64> {
        let (motion, _) = self.around(self.home);
        let forward = motion.velocity.normalize();
        let push = aim(0.0, 0.1, 10.0, |push| {
            let velocity = motion.velocity + push * forward;
            let start = StateVector { velocity, ..motion };
            self.miss(&self.predict(start, self.date())[0])
        })?;
        self.flight.push(push * forward);
        Some(push)
    }
    // ANCHOR_END: correct

    /// Lets the ship fly without its engines until a date, in steps of up to a minute.
    pub fn coast(&mut self, date: f64) {
        self.cruise(date, 60.0);
    }

    /// The same with steps of any length, in seconds.
    pub fn cruise(&mut self, date: f64, step: f64) {
        let seconds = (date - self.date()) * DAY;
        let steps = (seconds / step).ceil().max(1.0);
        for _ in 0..steps as u32 {
            advance(self.flight.app.world_mut(), seconds / steps);
        }
    }

    /// The burn at the lowest point that makes a circle of an orbit around the Moon.
    pub fn capture(&self, orbit: &Orbit) -> f64 {
        let lowest = orbit.periapsis_distance();
        orbit.speed(lowest) - (orbit.mu / lowest).sqrt()
    }
}
