//! From the text of a scenario to a world, and back.
//!
//! Port of: Src/Orbiter/Orbiter.cpp, Src/Orbiter/Psys.cpp, Src/Orbiter/Vessel.cpp
//! Not ported: the blocks for cockpits (Volume 4), and writing those for instruments. They
//!   are kept as text

use std::fmt;
use std::sync::Arc;

use bevy::prelude::*;
use orbiter_core::almanac::Almanac;
use orbiter_core::atlas::Atlas;
use orbiter_core::base::{Base, bases};
use orbiter_core::camera::Setting;
use orbiter_core::config::{Config, Mistake};
use orbiter_core::constants::{GRAVITATIONAL_CONSTANT, MJD_J2000};
use orbiter_core::files::{FileError, Installation, TextFile};
use orbiter_core::hud;
use orbiter_core::scenario::{self, Notes, Relative, Scenario, Spot, Whereabouts};
use orbiter_core::system::System;
use orbiter_core::time::SimClock;

use crate::Clock;
use crate::air::look_around;
use crate::bases::{SurfaceBase, chart, settle};
use crate::celestials::{Celestial, Orbits, Sky, spawn_system};
use crate::displays::{Displays, Side};
use crate::ground::{Landed, land};
use crate::outfit::{Bonds, Outfit, ShipNotes, restore_bonds};
use crate::pilot::Focus;
use crate::ships::{Course, Ship, launch};

/// The class of a ship, such as `DeltaGlider`. Its
/// [`Design`](orbiter_core::vessel::Design) says what that means.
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
    /// What it says about the head-up display.
    pub display: Option<hud::Mode>,
    /// What it says about the multifunction displays.
    instruments: Vec<(Side, Notes)>,
    /// The bases on the ground of the bodies.
    pub bases: Vec<Settlement>,
    /// The maps of the bodies, in their order.
    atlases: Vec<Arc<Atlas>>,
    /// Files of bases and maps that could not be read. The rest of the world does without
    /// them.
    pub mistakes: Vec<FileError>,
    almanac: Almanac,
    /// What the ships begin with, in the order of the scenario.
    starts: Vec<(Start, Outfit)>,
    orbiter: Installation,
    text: String,
}

/// A base and its body, as an index into [`System::bodies`].
pub type Settlement = (usize, Arc<Base>);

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
    /// Reads a scenario, such as `Scenarios/Delta-glider/Brighton Beach.scn`, and all
    /// other files that belong to it.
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
        let (bases, mut mistakes) = settlements(orbiter, &system, scenario.date);
        let atlases = system.bodies.iter().map(|body| {
            let atlas = Atlas::read(orbiter, &body.name);
            Arc::new(atlas.unwrap_or_else(|mistake| {
                mistakes.push(mistake);
                Atlas::default()
            }))
        });
        let atlases = atlases.collect();
        let starts = scenario
            .ships
            .iter()
            .map(|ship| {
                let start = start(&system, &bases, &scenario.ships, ship)?;
                let outfit = Outfit::read(orbiter, &file, ship)?;
                Ok((start, outfit))
            })
            .collect::<Result<_, LoadError>>()?;
        Ok(Self {
            scenario,
            system,
            camera,
            display: hud::Mode::read(&config),
            instruments: instruments(&config),
            bases,
            atlases,
            mistakes,
            almanac,
            starts,
            orbiter: orbiter.clone(),
            text: file.text,
        })
    }
}
// ANCHOR_END: loaded

// ANCHOR: settlements
/// Reads the bases of all bodies, as they are at the date of the scenario.
fn settlements(
    orbiter: &Installation,
    system: &System,
    date: Option<f64>,
) -> (Vec<Settlement>, Vec<FileError>) {
    let date = date.unwrap_or(MJD_J2000);
    let mut mistakes = Vec::new();
    let mut settlements = Vec::new();
    for (index, body) in system.bodies.iter().enumerate() {
        // A body without a file of its own has no bases either.
        for base in bases(orbiter, &body.name, date).into_iter().flatten() {
            match base {
                Ok(base) => settlements.push((index, Arc::new(base))),
                Err(mistake) => mistakes.push(mistake),
            }
        }
    }
    (settlements, mistakes)
}
// ANCHOR_END: settlements

/// The blocks `BEGIN_MFD Left` and `BEGIN_MFD Right`.
fn instruments(config: &Config) -> Vec<(Side, Notes)> {
    let blocks = config.lists("MFD").filter_map(|(name, lines)| {
        let side = match name {
            _ if name.eq_ignore_ascii_case("Left") => Side::Left,
            _ if name.eq_ignore_ascii_case("Right") => Side::Right,
            // Displays on an instrument panel have numbers.
            _ => return None,
        };
        Some((side, lines.iter().map(|line| line.entry()).collect()))
    });
    blocks.collect()
}

// ANCHOR: start
/// Finds out where a ship begins.
fn start(
    system: &System,
    bases: &[Settlement],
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
            let body = index(body)?;
            let berth = || {
                // `Brighton Beach:1` is the first pad.
                let base = spot.base.as_deref()?;
                let (name, pad) = base.split_once(':').unwrap_or((base, ""));
                let base = bases.iter().find(|(place, base)| {
                    *place == body && base.name.eq_ignore_ascii_case(name.trim())
                });
                let pad = pad.trim().parse().unwrap_or_default();
                Some(base?.1.berth(pad, system.bodies[body].radius))
            };
            let position = spot.position.or_else(berth);
            let own = match &ship.place {
                Whereabouts::Landed { spot, .. } => spot.clone(),
                _ => Spot::default(),
            };
            Ok(Start::Standing {
                body,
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
    /// Fills the world. What was in it before disappears. If the scenario has no date,
    /// the flight begins `now`. C++: `PlanetarySystem::InitState`.
    ///
    /// # Panics
    ///
    /// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
    pub fn spawn(self, world: &mut World, now: f64) {
        let mut old =
            world.query_filtered::<Entity, Or<(With<Ship>, With<Celestial>, With<SurfaceBase>)>>();
        let old: Vec<_> = old.iter(world).collect();
        for entity in old {
            world.despawn(entity);
        }

        let date = self.scenario.date.unwrap_or(now);
        world.insert_resource(Clock(SimClock::new(date)));
        spawn_system(world, &self.system, self.almanac);
        let bodies = world.resource::<Sky>().entities().to_vec();
        for (body, atlas) in bodies.iter().zip(self.atlases) {
            chart(world, *body, atlas);
        }
        for (body, base) in self.bases {
            settle(world, &self.orbiter, bodies[body], base);
        }
        let mut focus = None;
        let mut bonds = Vec::new();
        for (ship, (start, outfit)) in self.scenario.ships.into_iter().zip(self.starts)
        {
            // Without a word about it, the pilot sits in the first ship.
            let has_focus = self.scenario.focus.as_ref();
            let has_focus = has_focus.is_none_or(|name| *name == ship.name);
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
                    let radius = self.system.bodies[body].ground_at(position);
                    let landed = Landed::new(spot, position, radius);
                    land(world, ship.name, bodies[body], landed)
                }
            };
            let Some(entity) = entity else { continue };
            world.entity_mut(entity).insert(VesselClass(ship.class));
            bonds.push(outfit.deliver(world, entity, ship.notes));
            focus = focus.or(has_focus.then_some(entity));
        }
        world.insert_resource(Focus(focus));
        world.insert_resource(Source(self.text));
        connect(world, bonds, self.instruments);
        look_around(world);
    }
}
// ANCHOR_END: spawn

/// Gives the ships and the displays what they can find only by a name.
fn connect(world: &mut World, bonds: Vec<Bonds>, instruments: Vec<(Side, Notes)>) {
    let mut things =
        world.query_filtered::<(Entity, &Name), Or<(With<Celestial>, With<Ship>)>>();
    let mut things: Vec<_> = things.iter(world).map(|(e, n)| (e, n.clone())).collect();
    // A ship may have the name of a base, and then it is the ship that is meant.
    let mut bases = world.query_filtered::<(Entity, &Name), With<SurfaceBase>>();
    things.extend(bases.iter(world).map(|(e, n)| (e, n.clone())));
    let find = |name: &str| {
        let is_it = |(_, other): &&(Entity, Name)| other.eq_ignore_ascii_case(name);
        things.iter().find(is_it).map(|(thing, _)| *thing)
    };
    restore_bonds(world, bonds, &find);
    let mut displays = world.resource_mut::<Displays>();
    displays.restart();
    for (side, notes) in instruments {
        displays.at_mut(side).open(&notes, &find);
    }
}

// ANCHOR: save
/// The world as the text of a scenario: the text from which it was made, with the date
/// and the places of the ships as they are now. C++: `Orbiter::SaveScenario`.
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
        Entity,
        &Name,
        Option<&VesselClass>,
        Option<&ShipNotes>,
        &Course,
        &Orbits,
        Option<&Landed>,
    ), With<Ship>>();
    let mut ships: Vec<_> = ships
        .iter(world)
        .filter_map(|(entity, name, class, notes, course, orbits, landed)| {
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
                notes: notes.cloned().unwrap_or_default().now(world, entity),
            })
        })
        .collect();
    // A query promises no order, and new ships come into the file in the order of this
    // list.
    ships.sort_by(|a, b| a.name.cmp(&b.name));
    let focus = world.resource::<Focus>().0;
    let focus = focus.and_then(|ship| world.get::<Name>(ship));
    let focus = focus.map(ToString::to_string);
    Scenario {
        system: None,
        date: Some(world.resource::<Clock>().date()),
        ships,
        focus,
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
