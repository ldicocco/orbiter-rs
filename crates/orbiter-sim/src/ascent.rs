//! The autopilot that flies the Space Shuttle from the pad into a round orbit.
//!
//! Port of: Src/Vessel/Atlantis/Atlantis/AscentAP.cpp
//!
//! Its tables and its formulas are in [`orbiter_core::ascent`].

use std::f64::consts::FRAC_PI_2;

use bevy::prelude::*;
use orbiter_core::ascent::{
    self, Aim, LIMITED_FROM, LaunchPlane, Limiter, START, rates,
};
use orbiter_core::config::Mistake;
use orbiter_core::elements::Orbit;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::scenario::Notes;
use orbiter_core::vessel::Group;

use crate::air::Nearby;
use crate::displays::Cockpit;
use crate::engines::{Thrust, lever, put_lever};
use crate::pilot::{Lever, SmallThrusters, obey};
use crate::playback::Playing;
use crate::ships::Course;
use crate::stack::{self, Shuttle, Stage, ignite, leave_tank, numbers, propellant};
use crate::turning::Attitude;
use crate::{Clock, SimStep};

// ANCHOR: pilot
/// The autopilot of a shuttle. C++: `AscentAP`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct AscentPilot {
    /// Whether it flies.
    pub is_on: bool,
    /// The altitude of the orbit above the mean radius, in meters.
    pub altitude: f64,
    /// The direction in which the flight begins, from north over east, in radians.
    pub azimuth: f64,
    /// Whether it makes the orbit round at its highest point.
    pub makes_round: bool,
    /// The launchpad.
    launch: Option<Place>,
    /// The first burn in space, which is necessary only if the main engines were not
    /// enough.
    pub(crate) raise: Option<Raise>,
    /// The smallest eccentricity during the second one.
    least: f64,
    /// Works from [`LIMITED_FROM`] on. The number is the moment of its last step.
    limiter: Option<(f64, Limiter)>,
    /// To where the nose shall point.
    pub aim: Aim,
    /// How fast the shuttle shall turn, in rad/s.
    pub(crate) wanted: DVec3,
}

/// The burn that raises the highest point of an orbit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Raise {
    /// It begins at this moment.
    At(f64),
    /// It goes on until the orbit is high enough.
    Burning,
}

impl Default for AscentPilot {
    /// C++: `AscentAP::SetDefaultProfiles`.
    fn default() -> Self {
        Self {
            is_on: false,
            altitude: 350e3,
            azimuth: FRAC_PI_2,
            makes_round: false,
            launch: None,
            raise: None,
            least: f64::INFINITY,
            limiter: None,
            aim: Aim::up(FRAC_PI_2),
            wanted: DVec3::ZERO,
        }
    }
}
// ANCHOR_END: pilot

// ANCHOR: switch
/// Begins the countdown of a shuttle on the pad. In flight, the autopilot goes on from
/// there. C++: `AscentAP::Launch`, `Engage`.
pub fn engage(world: &mut World, orbiter: Entity) {
    let now = world.resource::<Clock>().now();
    let nearby = world.get::<Nearby>(orbiter).and_then(|nearby| nearby.0);
    let mut ship = world.entity_mut(orbiter);
    let Ok((mut pilot, mut shuttle, mut mode)) = ship.get_components_mut::<(
        &mut AscentPilot,
        &mut Shuttle,
        &mut SmallThrusters,
    )>() else {
        return;
    };
    if pilot.is_on {
        return;
    }
    if shuttle.stage != Stage::Pad {
        pilot.is_on = shuttle.log.liftoff.is_some();
        pilot.limiter = None;
        return;
    }
    *pilot = AscentPilot {
        is_on: true,
        altitude: pilot.altitude,
        azimuth: pilot.azimuth,
        makes_round: pilot.makes_round,
        launch: nearby.map(|around| around.place),
        ..default()
    };
    shuttle.log = stack::Log {
        liftoff: Some(now + START),
        ..default()
    };
    *mode = SmallThrusters::Off;
}

/// Gives the shuttle back to its crew. The levers stay where they are.
/// C++: `AscentAP::Disengage`.
pub fn disengage(world: &mut World, orbiter: Entity) {
    if let Some(mut pilot) = world.get_mut::<AscentPilot>(orbiter) {
        pilot.is_on = false;
        pilot.wanted = DVec3::ZERO;
    }
}
// ANCHOR_END: switch

/// The burn that makes the orbit round begins so many seconds before the highest point.
pub(crate) const EARLY: f64 = 70.0;

// ANCHOR: guide
/// Lets every ascent autopilot fly. C++: `AscentAP::Update`.
fn guide(
    world: &mut World,
    pilots: &mut QueryState<(Entity, &AscentPilot), Without<Playing>>,
) {
    let pilots = pilots.iter(world).filter(|(_, pilot)| pilot.is_on);
    let orbiters: Vec<_> = pilots.map(|(orbiter, _)| orbiter).collect();
    for orbiter in orbiters {
        // Whoever has no orbit has no autopilot.
        climb(world, orbiter);
        aim(world, orbiter);
    }
}

/// The levers, the boosters and the tank.
fn climb(world: &mut World, orbiter: Entity) -> Option<()> {
    /// So long do the tank and the orbiter stay together without thrust, in seconds.
    const APART: f64 = 10.0;
    /// So long after that comes the first burn in space.
    const RAISE: f64 = 20.0;
    let now = world.resource::<Clock>().now();
    let shuttle = *world.get::<Shuttle>(orbiter)?;
    let mut pilot = *world.get::<AscentPilot>(orbiter)?;
    let time = shuttle.time(now)?;
    let cockpit = Cockpit {
        world,
        ship: orbiter,
    };
    let body = cockpit.center(orbiter)?;
    let orbit = Orbit::from_state(world.get::<Course>(orbiter)?.0, cockpit.mu(body)?);
    // The highest point. On an orbit that is not closed, there is none.
    let radius = cockpit.radius(body)?;
    let highest = orbit.apoapsis_distance().map(|far| far - radius);
    let highest = highest.unwrap_or(f64::INFINITY);
    let mut log = shuttle.log;
    let set = |world: &mut World, level| {
        put_lever(world, orbiter, Lever::Main, None, level);
    };
    match (shuttle.stage, log.cutoff) {
        (Stage::Pad, _) if time < 0.0 => set(world, ascent::main_engines(time)),
        (Stage::Pad, _) => ignite(world, orbiter, now),
        (Stage::Boosters | Stage::Tank, None) => {
            if highest >= pilot.altitude || propellant(world, orbiter) < 10.0 {
                set(world, 0.0);
                log.cutoff = Some(now);
                world.get_mut::<Shuttle>(orbiter)?.log = log;
            } else if time < LIMITED_FROM {
                set(world, ascent::main_engines(time));
            } else {
                let speed = world.get::<Nearby>(orbiter)?.0?.speed();
                let limiter = match pilot.limiter {
                    Some((before, mut limiter)) if now > before => {
                        let lever = lever(world, orbiter, Group::Main);
                        set(world, limiter.lever(lever, speed, now - before));
                        limiter
                    }
                    _ => Limiter::new(speed),
                };
                pilot.limiter = Some((now, limiter));
            }
        }
        (Stage::Boosters | Stage::Tank, Some(cutoff)) => {
            if now - cutoff >= APART {
                leave_tank(world, orbiter);
                if highest + 1e3 < pilot.altitude {
                    pilot.raise = Some(Raise::At(now + RAISE));
                }
            }
        }
        (Stage::Orbit | Stage::Entry, _) => match (pilot.raise, log.round) {
            (Some(Raise::At(moment)), _) => {
                if now >= moment {
                    set(world, 1.0);
                    pilot.raise = Some(Raise::Burning);
                }
            }
            (Some(Raise::Burning), _) => {
                if highest >= pilot.altitude {
                    set(world, 0.0);
                    pilot.raise = None;
                }
            }
            (None, [None, _]) if pilot.makes_round => {
                let wait = orbit.time_to_apoapsis(0.0);
                if wait.is_some_and(|wait| wait < EARLY) {
                    set(world, 1.0);
                    log.round = [Some(now), None];
                    pilot.least = f64::INFINITY;
                    world.get_mut::<Shuttle>(orbiter)?.log = log;
                }
            }
            (None, [Some(_), None]) if pilot.makes_round => {
                let eccentricity = orbit.elements.eccentricity;
                pilot.least = pilot.least.min(eccentricity);
                // From here on, it would only become longer again.
                if eccentricity > pilot.least + 1e-5 {
                    log.round[1] = Some(now);
                    world.get_mut::<Shuttle>(orbiter)?.log = log;
                    pilot.is_on = false;
                }
            }
            _ => pilot.is_on = false,
        },
    }
    if !pilot.is_on {
        set(world, 0.0);
    }
    *world.get_mut::<AscentPilot>(orbiter)? = pilot;
    Some(())
}
// ANCHOR_END: guide

// ANCHOR: aim
/// Where the nose shall point, and how fast it goes there.
/// C++: `AscentAP::GetTargetRate`.
fn aim(world: &mut World, orbiter: Entity) -> Option<()> {
    let now = world.resource::<Clock>().now();
    let around = world.get::<Nearby>(orbiter)?.0?;
    let spin = world.get::<Attitude>(orbiter)?.0.spin;
    let shuttle = *world.get::<Shuttle>(orbiter)?;
    let mut pilot = world.get_mut::<AscentPilot>(orbiter)?;
    pilot.wanted = DVec3::ZERO;
    let time = shuttle.time(now)?;
    if shuttle.stage == Stage::Pad {
        pilot.aim = Aim::up(pilot.azimuth);
    } else {
        // DIVERGES: the original computes the plane when somebody opens the display. If
        // that happens in flight, the plane goes through the place where the shuttle
        // is.
        let launch = pilot.launch.unwrap_or(around.place);
        let azimuth = LaunchPlane::new(launch, pilot.azimuth).azimuth(around.place);
        let has_tank = shuttle.stage.has_tank();
        pilot.aim = Aim::new(time, azimuth, around.angles.bank, has_tank);
        if pilot.is_on && shuttle.stage < Stage::Entry {
            let attitude = DQuat::from(around.angles);
            pilot.wanted = rates(pilot.aim, time, attitude, spin);
        }
    }
    Some(())
}
// ANCHOR_END: aim

// ANCHOR: notes
impl AscentPilot {
    /// Reads `ASCENTAP 1 1 0 350000 1.5708 -1.40618 0.49915`: whether it flies, whether
    /// the clock of the flight runs, whether the orbit becomes round, the altitude, the
    /// azimuth, and the longitude and the latitude of the pad.
    /// C++: `AscentAP::ParseScenarioLine`.
    pub(crate) fn read(notes: &Notes) -> Result<Self, Mistake> {
        let numbers = numbers(notes, "ASCENTAP")?;
        let number = |place: usize| numbers.get(place).copied();
        let is_set = |place| number(place).is_some_and(|number| number != 0.0);
        let usual = Self::default();
        let azimuth = number(4).unwrap_or(usual.azimuth);
        Ok(Self {
            is_on: is_set(0),
            makes_round: is_set(2),
            altitude: number(3).unwrap_or(usual.altitude),
            azimuth,
            launch: number(5)
                .zip(number(6))
                .filter(|pad| *pad != (0.0, 0.0))
                .map(|(longitude, latitude)| Place {
                    longitude,
                    latitude,
                    // Only the direction counts.
                    radius: 1.0,
                }),
            aim: Aim::up(azimuth),
            ..usual
        })
    }

    /// Writes the same. C++: `AscentAP::SaveState`.
    pub(crate) fn write(&self, clock_runs: bool, notes: &mut Notes) {
        let [is_on, clock_runs, makes_round] =
            [self.is_on, clock_runs, self.makes_round].map(u8::from);
        let [longitude, latitude] = self
            .launch
            .map_or([0.0; 2], |pad| [pad.longitude, pad.latitude]);
        let Self {
            altitude, azimuth, ..
        } = self;
        notes.set(
            "ASCENTAP",
            format_args!(
                "{is_on} {clock_runs} {makes_round} {altitude:.0} {azimuth:.4} \
                 {longitude:.5} {latitude:.5}"
            ),
        );
    }
}
// ANCHOR_END: notes

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        SimStep,
        guide
            .in_set(Thrust::Command)
            .after(obey)
            .before(stack::steer),
    );
}
