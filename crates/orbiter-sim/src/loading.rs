//! From the text of a scenario to a world, and back.
//!
//! Port of: Src/Orbiter/Orbiter.cpp, Src/Orbiter/Psys.cpp, Src/Orbiter/Vessel.cpp
//! Not ported: the blocks for instruments and cockpits (Volumes 2 and 4), which are
//!   kept as text

use std::fmt;

use bevy::prelude::*;
use orbiter_core::almanac::Almanac;
use orbiter_core::camera::Setting;
use orbiter_core::config::{Config, Mistake};
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::files::{FileError, Installation, TextFile};
use orbiter_core::ground::base_location;
use orbiter_core::scenario::{self, Relative, Scenario, Spot, Whereabouts};
use orbiter_core::system::System;
use orbiter_core::time::SimClock;

use crate::Clock;
use crate::celestials::{Celestial, Orbits, Sky, spawn_system};
use crate::ground::{Landed, land};
use crate::ships::{Course, Ship, launch};

/// The class of a ship. The port does not know yet what the classes mean (Volume 2).
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct VesselClass(pub String);

// ANCHOR: loaded
/// A scenario that has been read and checked, with everything that the world will need.
pub struct Loaded {
    /// What the file says.
    pub scenario: Scenario,
    /// The planetary system.
    pub system: System,
    /// What the file says about the camera.
    pub camera: Option<Setting>,
    almanac: Almanac,
    /// The places of the ships, in the order of the scenario.
    starts: Vec<Start>,
    text: String,
}

/// Where a ship begins. The body is an index into [`System::bodies`].
enum Start {
    Flying {
        body: usize,
        relative: Relative,
    },
    Standing {
        body: usize,
        spot: Spot,
        position: [f64; 2],
    },
}

impl Loaded {
    /// Reads a scenario, such as `Scenarios/Delta-glider/Brighton Beach.scn`, and all other
    /// files that belong to it.
    pub fn read(orbiter: &Installation, path: &str) -> Result<Self, LoadError> {
        Self::from_file(orbiter, orbiter.read(path)?)
    }

    /// The same for a file that has been read already.
    pub fn from_file(
        orbiter: &Installation,
        file: TextFile,
    ) -> Result<Self, LoadError> {
        let config = Config::parse(&file.text);
        let wrong = |mistake| file.wrong(mistake);
        let scenario = Scenario::from_config(&config).map_err(wrong)?;
        let camera = Setting::read(&config).map_err(wrong)?;
        let name = scenario.system.as_deref().unwrap_or("Sol");
        let system = System::read(orbiter, name)?;
        let almanac = Almanac::read(orbiter, &system)?;
        let starts = scenario
            .ships
            .iter()
            .map(|ship| start(orbiter, &system, &scenario.ships, ship))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            scenario,
            system,
            camera,
            almanac,
            starts,
            text: file.text,
        })
    }
}
// ANCHOR_END: loaded

// ANCHOR: start
/// Finds out where a ship begins.
fn start(
    orbiter: &Installation,
    system: &System,
    ships: &[scenario::Ship],
    ship: &scenario::Ship,
) -> Result<Start, LoadError> {
    let nowhere = || LoadError::Nowhere(ship.name.clone());
    let host = host(ships, ship).ok_or_else(nowhere)?;
    let index = |body: &str| {
        let unknown = || LoadError::NoSuchBody {
            ship: ship.name.clone(),
            body: body.to_owned(),
        };
        system.index(body).ok_or_else(unknown)
    };
    match &host.place {
        Whereabouts::Orbiting {
            body,
            relative: Some(relative),
        } => Ok(Start::Flying {
            body: index(body)?,
            relative: *relative,
        }),
        Whereabouts::Landed { body, spot } => {
            let position = match (spot.position, &spot.base) {
                (Some(position), _) => Some(position),
                (None, Some(base)) => {
                    // `Brighton Beach:1` is a pad. The port does not know the pads yet.
                    let name = base.split_once(':').map_or(&**base, |(name, _)| name);
                    base_location(orbiter, body, name)?
                }
                (None, None) => None,
            };
            let own = match &ship.place {
                Whereabouts::Landed { spot, .. } => spot.clone(),
                _ => Spot::default(),
            };
            Ok(Start::Standing {
                body: index(body)?,
                spot: own,
                position: position.ok_or_else(nowhere)?,
            })
        }
        _ => Err(nowhere()),
    }
}

/// The ship itself, if the file says where it is, or else the nearest of its partners, of
/// their partners, and so on, for which it does.
fn host<'a>(
    ships: &'a [scenario::Ship],
    ship: &'a scenario::Ship,
) -> Option<&'a scenario::Ship> {
    let mut found = vec![ship];
    let mut next = 0;
    while let Some(&ship) = found.get(next) {
        if ship.place.is_complete() {
            return Some(ship);
        }
        next += 1;
        for name in &ship.partners {
            let partner = ships
                .iter()
                .find(|other| other.name.eq_ignore_ascii_case(name));
            found.extend(partner.filter(|new| found.iter().all(|old| old != new)));
        }
    }
    None
}
// ANCHOR_END: start

// ANCHOR: spawn
/// The text from which the world was made.
#[derive(Resource)]
struct Source(String);

impl Loaded {
    /// Fills the world. What was in it before disappears. If the scenario has no date, the
    /// flight begins `now`. C++: `PlanetarySystem::InitState`.
    ///
    /// # Panics
    ///
    /// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
    pub fn spawn(self, world: &mut World, now: f64) {
        let mut old =
            world.query_filtered::<Entity, Or<(With<Ship>, With<Celestial>)>>();
        let old: Vec<_> = old.iter(world).collect();
        for entity in old {
            world.despawn(entity);
        }

        let date = self.scenario.date.unwrap_or(now);
        world.insert_resource(Clock(SimClock::new(date)));
        spawn_system(world, &self.system, self.almanac);
        let bodies = world.resource::<Sky>().entities().to_vec();
        for (ship, start) in self.scenario.ships.into_iter().zip(self.starts) {
            let entity = match start {
                Start::Flying { body, relative } => {
                    let mu = GRAVITATIONAL_CONSTANT * self.system.bodies[body].mass;
                    let state = relative.state_at(date, mu);
                    launch(world, ship.name, bodies[body], state)
                }
                Start::Standing {
                    body,
                    spot,
                    position,
                } => {
                    let radius = self.system.bodies[body].radius;
                    let landed = Landed::new(spot, position, radius);
                    land(world, ship.name, bodies[body], landed)
                }
            };
            if let Some(entity) = entity {
                world.entity_mut(entity).insert(VesselClass(ship.class));
            }
        }
        world.insert_resource(Source(self.text));
    }
}
// ANCHOR_END: spawn

// ANCHOR: save
/// The world as the text of a scenario: the text from which it was made, with the date and
/// the places of the ships as they are now. C++: `Orbiter::SaveScenario`.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn save(world: &mut World) -> Result<String, Mistake> {
    let scenario = current(world);
    let text = world
        .get_resource::<Source>()
        .map_or("", |source| &source.0);
    scenario.write_into(text)
}

/// The part of the world that belongs into a scenario.
fn current(world: &mut World) -> Scenario {
    let mut ships = world.query_filtered::<(
        &Name,
        Option<&VesselClass>,
        &Course,
        &Orbits,
        Option<&Landed>,
    ), With<Ship>>();
    let mut ships: Vec<_> = ships
        .iter(world)
        .filter_map(|(name, class, course, orbits, landed)| {
            let body = world.get::<Name>(orbits.0)?.to_string();
            let place = match landed {
                Some(landed) => Whereabouts::Landed {
                    body,
                    spot: landed.spot.clone(),
                },
                None => Whereabouts::Orbiting {
                    body,
                    relative: Some(Relative::State(course.0)),
                },
            };
            Some(scenario::Ship {
                name: name.to_string(),
                class: class.map_or(name.as_str(), |class| &class.0).to_owned(),
                place,
                partners: Vec::new(),
            })
        })
        .collect();
    // A query promises no order, and new ships come into the file in the order of this list.
    ships.sort_by(|a, b| a.name.cmp(&b.name));
    Scenario {
        system: None,
        date: Some(world.resource::<Clock>().date()),
        ships,
    }
}
// ANCHOR_END: save

// ANCHOR: error
/// Why a flight cannot begin.
#[derive(Debug)]
#[non_exhaustive]
pub enum LoadError {
    /// A file is missing or wrong.
    File(FileError),
    /// A ship is near a body that is not in the system.
    NoSuchBody {
        /// The ship.
        ship: String,
        /// The body.
        body: String,
    },
    /// Neither the lines of this ship nor those of its partners say where it is.
    Nowhere(String),
}

impl From<FileError> for LoadError {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => error.fmt(f),
            Self::NoSuchBody { ship, body } => {
                write!(f, "the ship `{ship}` is at `{body}`, which does not exist")
            }
            Self::Nowhere(ship) => write!(f, "nobody says where the ship `{ship}` is"),
        }
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::File(error) => Some(error),
            _ => None,
        }
    }
}
// ANCHOR_END: error
