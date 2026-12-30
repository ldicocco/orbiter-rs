//! A coast in a flight that the original has recorded, flown again by our own physics.

use std::sync::Arc;

use bevy::prelude::*;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::files::Installation;
use orbiter_core::gravity::StateVector;
use orbiter_core::harmonics::Harmonics;
use orbiter_core::recording::{Leg, Recording, leg_at};
use orbiter_core::system::System;
use orbiter_sim::ships::Uneven;
use orbiter_sim::{State, advance};
use volume_3::flight::{Failure, Flight};

// ANCHOR: coast
/// A part of a recorded flight in which no engine burns.
pub struct Coast {
    /// The folder of the recording.
    pub flight: &'static str,
    /// The ship in it.
    pub ship: &'static str,
    /// When it begins and when it ends, in seconds of the recording.
    pub during: [f64; 2],
}

/// How the bodies pull.
#[derive(Clone, Copy, Debug, Default)]
pub enum Gravity {
    /// As if all their mass were in the center.
    #[default]
    Ball,
    /// The Earth has a bulge, and this many of its numbers count.
    Bulge(usize),
    /// All bodies pull as their models say (Volume 1, Chapter 15).
    Model,
}

/// The bulge of the Earth in the original before it read whole models: J₂ to J₅. They
/// still stand as a comment in its `Earth.cfg`.
pub const BULGE: [f64; 4] = [1082.6269e-6, -2.51e-6, -1.60e-6, -0.15e-6];
// ANCHOR_END: coast

/// How our own ship flies.
#[derive(Clone, Copy, Debug)]
pub struct Trial {
    /// How the bodies pull it.
    pub gravity: Gravity,
    /// The longest step, in seconds.
    pub step: f64,
    /// How much faster than the recorded one it starts, in m/s.
    pub push: f64,
}

impl Default for Trial {
    fn default() -> Self {
        Self {
            gravity: Gravity::Ball,
            step: 10.0,
            push: 0.0,
        }
    }
}

/// How far we are from the recording: the seconds since the beginning, and meters.
pub type Difference = (f64, f64);

/// From the end of the burn near the Earth to the first burn near the Moon.
pub const TO_THE_MOON: Coast =
    Coast::new("DG to the moon", "GL-01", 19_497.5, 283_454.9);

impl Coast {
    /// A coast from a moment to another one.
    pub const fn new(
        flight: &'static str,
        ship: &'static str,
        begin: f64,
        end: f64,
    ) -> Self {
        Self {
            flight,
            ship,
            during: [begin, end],
        }
    }

    // ANCHOR: fly
    /// Lets a ship of ours start with the first sample, and compares it with all others.
    pub fn fly(
        &self,
        orbiter: &Installation,
        trial: Trial,
    ) -> Result<Vec<Difference>, Failure> {
        let film = Recording::read(orbiter, self.flight).ok_or("a recording")?;
        let start = film.start.ok_or("a date")?;
        let path = &film.tracks[self.ship].path;
        let system = System::read(orbiter, "Sol")?;
        let recorded = |time| -> Option<(&Leg<_>, StateVector)> {
            let leg = &path[leg_at(path, time)?];
            let body = system.bodies.iter().find(|body| body.name == leg.body)?;
            Some((leg, leg.state_at(time, start, &body.spin)?))
        };
        let [begin, end] = self.during;
        let samples = path.iter().flat_map(|leg| &leg.samples);
        let mut times = samples
            .map(|(time, _)| *time)
            .filter(|time| (begin..end).contains(time));

        let first = times.next().ok_or("a sample")?;
        let (leg, mut state) = recorded(first).ok_or("a state")?;
        state.velocity += trial.push * state.velocity.normalize();
        let scenario = scenario(&leg.body, start + first / DAY, state);
        let mut flight = Flight::begin(orbiter, &scenario)?;
        trial
            .gravity
            .install(orbiter, &system, flight.app.world_mut())?;
        let mut now = first;
        times
            .map(|time| {
                let count = ((time - now) / trial.step).ceil().max(1.0);
                for _ in 0..count as u32 {
                    advance(flight.app.world_mut(), (time - now) / count);
                }
                now = time;
                let (leg, state) = recorded(time).ok_or("a state")?;
                let own = seen_from(&flight, &leg.body).ok_or("a body")?;
                Ok((time - first, own.position.distance(state.position)))
            })
            .collect()
    }
    // ANCHOR_END: fly

    /// The last difference of a coast.
    pub fn end(
        &self,
        orbiter: &Installation,
        trial: Trial,
    ) -> Result<Difference, Failure> {
        let differences = self.fly(orbiter, trial)?;
        Ok(*differences.last().ok_or("a sample")?)
    }
}

impl Gravity {
    /// Gives the bodies of the world their fields.
    fn install(
        self,
        orbiter: &Installation,
        system: &System,
        world: &mut World,
    ) -> Result<(), Failure> {
        for body in &system.bodies {
            let mu = GRAVITATIONAL_CONSTANT * body.mass;
            let field = match self {
                Self::Bulge(count) if body.name == "Earth" => {
                    Some(Harmonics::zonal(body.radius, mu, &BULGE[..count]))
                }
                Self::Ball | Self::Bulge(_) => None,
                Self::Model => Harmonics::read(orbiter, body)?,
            };
            if let Some(field) = field {
                let entity = named(world, &body.name).ok_or("a body")?;
                world.entity_mut(entity).insert(Uneven(Arc::new(field)));
            }
        }
        Ok(())
    }
}

/// A scenario with one ship that flies.
fn scenario(body: &str, date: f64, state: StateVector) -> String {
    let [p, v] = [state.position, state.velocity];
    format!(
        "BEGIN_ENVIRONMENT\nSystem Sol\nDate MJD {date}\nEND_ENVIRONMENT\n\
         BEGIN_FOCUS\nShip GL\nEND_FOCUS\n\
         BEGIN_SHIPS\nGL:Deltaglider\nSTATUS Orbiting {body}\n\
         RPOS {} {} {}\nRVEL {} {} {}\nEND\nEND_SHIPS\n",
        p.x, p.y, p.z, v.x, v.y, v.z,
    )
}

fn named(world: &World, name: &str) -> Option<Entity> {
    let mut names = world.try_query_filtered::<(Entity, &Name), With<State>>()?;
    let mut names = names.iter(world);
    names.find_map(|(entity, own)| (own.as_str() == name).then_some(entity))
}

/// Where our ship is, as seen from a body.
fn seen_from(flight: &Flight, body: &str) -> Option<StateVector> {
    let world = flight.app.world();
    flight.cockpit().motion(flight.ship, named(world, body)?)
}
