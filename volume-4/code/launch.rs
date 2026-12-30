//! A Space Shuttle that flies from the pad into its orbit by itself, and somebody who
//! writes down how it goes.

use std::mem;

use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_sim::ascent::{AscentPilot, engage};
use orbiter_sim::celestials::Rotation;
use orbiter_sim::composites::{company_of, lead_of};
use orbiter_sim::engines::parts_with;
use orbiter_sim::stack::{Shuttle, Stage};
use orbiter_sim::vessels::Throttle;
use orbiter_sim::{Clock, advance};
use volume_3::flight::{Failure, Flight};

// ANCHOR: launch
/// The flight of a shuttle. It is an iterator: every item is a moment of the flight,
/// one step after the last one, until the autopilot has done its work.
pub struct Launch {
    /// The world with the shuttle.
    pub flight: Flight,
    step: f64,
    /// The motion one step ago, and the tilt of the engines.
    before: (StateVector, f64),
}

/// What somebody reads from the instruments.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// Seconds since liftoff.
    pub time: f64,
    /// Who is still there.
    pub stage: Stage,
    /// The altitude in meters, and the speed over the ground in m/s.
    pub altitude: f64,
    /// See `altitude`.
    pub speed: f64,
    /// The mass of all that flies together, in kilograms.
    pub mass: f64,
    /// The level of the engines, from 0 to 1.
    pub level: f64,
    /// What an accelerometer shows, in m/s²: all forces but gravity.
    pub felt: f64,
    /// How far the nose is above the horizon, in degrees.
    pub pitch: f64,
    /// How far the main engines push to the side of the tank, in degrees: the mean of
    /// two steps, because the engines tremble.
    pub tilt: f64,
    /// The lowest and the highest point of the orbit above the mean radius, in meters.
    pub heights: [f64; 2],
}

impl Launch {
    /// The shuttle of the original's own demonstration, on its pad in Florida.
    pub fn new(
        orbiter: &Installation,
        step: f64,
        plan: impl FnOnce(&mut AscentPilot),
    ) -> Result<Self, Failure> {
        const DEMO: &str = "Scenarios/Demo/Atlantis Ascent AP.scn";
        Self::begin(orbiter, DEMO, step, plan)
    }

    /// The shuttle of any scenario that has one on its pad. The countdown begins now.
    /// The step is for the time until it is alone.
    pub fn begin(
        orbiter: &Installation,
        scenario: &str,
        step: f64,
        plan: impl FnOnce(&mut AscentPilot),
    ) -> Result<Self, Failure> {
        let scenario = orbiter.read(scenario)?;
        let mut flight = Flight::begin(orbiter, &scenario.text)?;
        let ship = flight.ship;
        let world = flight.app.world_mut();
        advance(world, step);
        let mut pilot = world.get_mut::<AscentPilot>(ship).ok_or("a shuttle")?;
        plan(&mut pilot);
        engage(world, ship);
        let (motion, _) = flight.motion();
        Ok(Self {
            flight,
            step,
            before: (motion, 0.0),
        })
    }

    /// What its log says.
    pub fn shuttle(&self) -> &Shuttle {
        let world = self.flight.app.world();
        world.get(self.flight.ship).expect("a shuttle")
    }

    /// The angle between the orbit and the equator, in degrees.
    pub fn inclination(&self) -> Option<f64> {
        let cockpit = self.flight.cockpit();
        let earth = cockpit.center(cockpit.ship)?;
        let Rotation(spin) = cockpit.world.get(earth)?;
        let equator = spin.equator_at(cockpit.clock().date()).rotation();
        let (state, _) = self.flight.motion();
        let normal = equator.inverse() * state.angular_momentum();
        Some(normal.angle_between(DVec3::Y).to_degrees())
    }
}

impl Iterator for Launch {
    type Item = Moment;

    fn next(&mut self) -> Option<Moment> {
        let ship = self.flight.ship;
        if !self.flight.app.world().get::<AscentPilot>(ship)?.is_on {
            return None;
        }
        // Alone in space, a shuttle does everything slowly.
        let step = if self.shuttle().stage.has_tank() {
            self.step
        } else {
            self.step.max(0.1)
        };
        advance(self.flight.app.world_mut(), step);
        let world = self.flight.app.world();
        let cockpit = self.flight.cockpit();
        let around = self.flight.around();
        let (motion, mu) = self.flight.motion();
        let radius = cockpit.radius(cockpit.center(ship)?)?;
        let orbit = self.flight.orbit();
        let highest = orbit.apoapsis_distance().unwrap_or(f64::INFINITY);
        let masses = company_of(world, lead_of(world, ship)).into_iter();
        let levels = parts_with::<Throttle>(world, ship).into_iter();
        let levels = levels.filter_map(|one| Some(world.get::<Throttle>(one)?.level));
        // The engines for the orbit follow the three main engines.
        let level = levels.take(5).fold(0.0, f64::max);

        // Halfway between the two moments.
        let shuttle = *self.shuttle();
        let time = shuttle.time(world.resource::<Clock>().now())?;
        let tilt = -shuttle.gimbal.0.x.to_degrees();
        let (motion_before, tilt_before) =
            mem::replace(&mut self.before, (motion, tilt));
        let place = (motion.position + motion_before.position) / 2.0;
        let pull = place * (-mu / place.length().powi(3));
        let change = (motion.velocity - motion_before.velocity) / step;
        Some(Moment {
            time,
            stage: shuttle.stage,
            altitude: around.altitude,
            speed: around.speed(),
            mass: masses.filter_map(|one| cockpit.mass(one)).sum(),
            level,
            felt: (change - pull).length(),
            pitch: around.angles.pitch.to_degrees(),
            tilt: (tilt + tilt_before) / 2.0,
            heights: [orbit.periapsis_distance(), highest]
                .map(|distance| distance - radius),
        })
    }
}
// ANCHOR_END: launch
