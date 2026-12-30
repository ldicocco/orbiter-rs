//! From the text of a scenario to a world, and back.
//!
//! Port of: Src/Orbiter/Orbiter.cpp, Src/Orbiter/Psys.cpp, Src/Orbiter/Vessel.cpp
//!
//! The blocks for the camera and for the cockpit around the pilot belong to `orbiter-view`.

use std::fmt;
use std::path::Path;
use std::sync::Arc;

use bevy::prelude::*;
use orbiter_core::almanac::Almanac;
use orbiter_core::atlas::Atlas;
use orbiter_core::base::{Base, bases};
use orbiter_core::blocks::{block, exchange};
use orbiter_core::camera::{Preset, Setting};
use orbiter_core::config::{Config, Line, Mistake};
use orbiter_core::constants::{GRAVITATIONAL_CONSTANT, MJD_J2000};
use orbiter_core::files::{FileError, Installation, TextFile};
use orbiter_core::harmonics::Harmonics;
use orbiter_core::recording::Recording;
use orbiter_core::scenario::{self, Notes, Relative, Scenario, Spot, Whereabouts};
use orbiter_core::settings::{Physics, Rules};
use orbiter_core::system::System;
use orbiter_core::time::SimClock;
use orbiter_core::vessel::FlightModel;

use crate::Clock;
use crate::air::look_around;
use crate::bases::{SurfaceBase, chart, settle};
use crate::celestials::{Celestial, Mass, Orbits, Paths, Sky, spawn_system};
use crate::displays::{Displays, Side};
use crate::ground::{Landed, land};
use crate::hud::HeadUp;
use crate::outfit::{Bonds, Outfit, ShipNotes, restore_bonds};
use crate::pilot::Focus;
use crate::playback::show;
use crate::session::{EndFlight, clear};
use crate::ships::{Course, Ship, Uneven, launch};
use crate::stack::complete;
use crate::vessels::{DockingPort, PartOf, Parts};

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
    /// The views that its author likes.
    pub presets: Vec<Preset>,
    /// Whether the pilot sits behind an instrument panel. C++: `BEGIN_PANEL`.
    pub has_panel: bool,
    /// Whether the pilot sits in a virtual cockpit. C++: `BEGIN_VC`.
    pub has_cockpit: bool,
    /// What it says about the head-up display.
    head_up: Option<Notes>,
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
    /// The rules for which it was read.
    pub(crate) rules: Rules,
    /// What the simulation shall take into account.
    pub(crate) physics: Physics,
    /// The name of the recorded flight that this scenario shows, if it does.
    /// C++: `State::playback`.
    pub film_name: Option<String>,
    /// This flight, if its files are in the same folder as the scenario.
    pub film: Option<Recording>,
    /// How the bodies pull that are no balls, in the order of the bodies.
    fields: Vec<Option<Arc<Harmonics>>>,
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
        Self::with_rules(orbiter, file, &Rules::default(), &Physics::default())
    }

    /// The same for the rules that somebody wants.
    pub fn with_rules(
        orbiter: &Installation,
        file: TextFile,
        rules: &Rules,
        physics: &Physics,
    ) -> Result<Self, LoadError> {
        let config = Config::parse(&file.text);
        let wrong = |mistake| file.wrong(mistake);
        let mut scenario = Scenario::from_config(&config).map_err(wrong)?;
        complete(&mut scenario.ships);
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
        let bodies = system.bodies.iter().filter(|_| physics.uneven_gravity);
        let fields =
            bodies.map(|body| Ok(Harmonics::read(orbiter, body)?.map(Arc::new)));
        let fields = fields.collect::<Result<_, FileError>>()?;
        let starts = scenario
            .ships
            .iter()
            .map(|ship| {
                let start = start(&system, &bases, &scenario.ships, ship)?;
                let outfit = Outfit::read(orbiter, &file, ship, rules.flight_model)?;
                Ok((start, outfit))
            })
            .collect::<Result<_, LoadError>>()?;
        let film_name = film_name(&config, &scenario, &file.path);
        Ok(Self {
            scenario,
            system,
            camera,
            presets: Preset::all(&config),
            has_panel: config.list("PANEL").is_some(),
            has_cockpit: config.list("VC").is_some(),
            head_up: config.list("HUD").map(notes),
            instruments: instruments(&config),
            bases,
            atlases,
            mistakes,
            almanac,
            starts,
            orbiter: orbiter.clone(),
            rules: rules.clone(),
            physics: physics.clone(),
            film: film_name
                .as_deref()
                .and_then(|name| Recording::read(orbiter, name)),
            film_name,
            fields,
            text: file.text,
        })
    }
}
// ANCHOR_END: loaded

// ANCHOR: film_name
/// In a scenario, this word marks the ships that follow a recording.
const IN_FILM: &str = "FLIGHTDATA";

/// The name of the recorded flight that a scenario shows. If it says nothing about it, this
/// is the name of the scenario. C++: `State::Read`.
fn film_name(config: &Config, scenario: &Scenario, path: &Path) -> Option<String> {
    let mut ships = scenario.ships.iter();
    ships.find(|ship| ship.notes.get(IN_FILM).is_some())?;
    let environment = config.list("ENVIRONMENT").unwrap_or_default();
    let mut lines = environment.iter().map(|line| line.entry());
    let named = lines.find(|line| line.is(FILM));
    let named = named.map(|line| line.value.trim().to_owned());
    named.or_else(|| Some(path.file_stem()?.to_str()?.to_owned()))
}

/// This word stands before the name of a recording that is not that of the scenario.
const FILM: &str = "Playback";
// ANCHOR_END: film_name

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

/// The blocks `BEGIN_MFD Left`, `BEGIN_MFD Right`, `BEGIN_MFD 3` and so on.
fn instruments(config: &Config) -> Vec<(Side, Notes)> {
    let blocks = config
        .lists("MFD")
        .filter_map(|(name, lines)| Some((Side::read(name)?, notes(lines))));
    blocks.collect()
}

fn notes(lines: &[Line]) -> Notes {
    lines.iter().map(|line| line.entry()).collect()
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

// ANCHOR: add
/// What is necessary for building ships while the world runs.
#[derive(Resource, Clone)]
pub(crate) struct Shipyard {
    pub(crate) orbiter: Installation,
    pub(crate) model: FlightModel,
}

/// How exactly the ships of this flight fly.
pub fn flight_model(world: &World) -> FlightModel {
    let yard = world.get_resource::<Shipyard>();
    yard.map_or_else(FlightModel::default, |yard| yard.model)
}

/// The files from which the ships of this flight come.
pub fn installation(world: &World) -> Option<&Installation> {
    let yard = world.get_resource::<Shipyard>();
    yard.map(|yard| &yard.orbiter)
}

/// Puts one more ship into a world that a scenario has made. C++: `oapiCreateVessel`.
pub fn add(world: &mut World, ship: scenario::Ship) -> Result<Entity, LoadError> {
    let nowhere = || LoadError::Nowhere(ship.name.clone());
    let yard = world.get_resource::<Shipyard>().cloned();
    let Shipyard { orbiter, model } = yard.ok_or_else(nowhere)?;
    let Whereabouts::Orbiting {
        body,
        relative: Some(relative),
    } = &ship.place
    else {
        return Err(nowhere());
    };
    let sky = world.resource::<Sky>().entities();
    let is_it = |&&entity: &&Entity| {
        let name = world.get::<Name>(entity);
        name.is_some_and(|name| name.eq_ignore_ascii_case(body))
    };
    let &center = sky
        .iter()
        .find(is_it)
        .ok_or_else(|| LoadError::NoSuchBody {
            ship: ship.name.clone(),
            body: body.clone(),
        })?;
    let mass = world.get::<Mass>(center).map_or(0.0, |mass| mass.0);
    let date = world.resource::<Clock>().date();
    let state = relative.state_at(date, GRAVITATIONAL_CONSTANT * mass);
    // Nobody has written this file. Its name appears if the notes have a mistake.
    let file = TextFile {
        path: ship.name.clone().into(),
        text: String::new(),
    };
    let outfit = Outfit::read(&orbiter, &file, &ship, model)?;
    let entity = launch(world, ship.name.clone(), center, state).ok_or_else(nowhere)?;
    world.entity_mut(entity).insert(VesselClass(ship.class));
    let bonds = outfit.deliver(world, entity, ship.notes);
    restore_bonds(world, vec![bonds], &|_| None);
    look_around(world);
    Ok(entity)
}
// ANCHOR_END: add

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
        clear(world);
        let date = self.scenario.date.unwrap_or(now);
        world.insert_resource(Clock(SimClock::new(date)));
        spawn_system(world, &self.system, self.almanac);
        let bodies = world.resource::<Sky>().entities().to_vec();
        for (body, atlas) in bodies.iter().zip(self.atlases) {
            chart(world, *body, atlas);
        }
        for (body, field) in bodies.iter().zip(self.fields) {
            if let Some(field) = field {
                world.entity_mut(*body).insert(Uneven(field));
            }
        }
        for (body, base) in self.bases {
            settle(world, &self.orbiter, bodies[body], base);
        }
        world.insert_resource(Shipyard {
            orbiter: self.orbiter,
            model: self.rules.flight_model,
        });
        let mut focus = None;
        let mut bonds = Vec::new();
        let mut in_film = Vec::new();
        for (mut ship, (start, outfit)) in
            self.scenario.ships.into_iter().zip(self.starts)
        {
            if ship.notes.get(IN_FILM).is_some() {
                in_film.push(ship.name.clone());
                // Whoever saves the world during the film gets a flight like any other.
                ship.notes.remove(IN_FILM);
            }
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
        connect(world, bonds, self.head_up, self.instruments);
        look_around(world);
        if let Some(film) = self.film {
            show(world, film, &|ship| in_film.iter().any(|name| name == ship));
        }
    }
}
// ANCHOR_END: spawn

/// Gives the ships and the displays what they can find only by a name.
fn connect(
    world: &mut World,
    bonds: Vec<Bonds>,
    head_up: Option<Notes>,
    instruments: Vec<(Side, Notes)>,
) {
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
    // `ISS 2` is the third port of the ISS.
    let ships = things.iter().filter_map(|(ship, name)| {
        let ports = world.get::<Parts>(*ship)?.iter();
        let ports = ports.filter(|part| world.get::<DockingPort>(*part).is_some());
        Some((name.to_ascii_lowercase(), ports.collect::<Vec<_>>()))
    });
    let ships: Vec<_> = ships.collect();
    let find = |name: &str| {
        find(name).or_else(|| {
            let (ship, number) = name.rsplit_once(char::is_whitespace)?;
            let ship = ship.trim_end().to_ascii_lowercase();
            let (_, ports) = ships.iter().find(|(other, _)| *other == ship)?;
            ports.get(number.parse::<usize>().ok()?).copied()
        })
    };
    let head_up = head_up.and_then(|notes| HeadUp::read(&notes, &find));
    world.insert_resource(head_up.unwrap_or_default());
    let mut displays = world.resource_mut::<Displays>();
    displays.restart();
    for (side, notes) in instruments {
        displays.at_mut(side).open(&notes, &find);
    }
}

// ANCHOR: save
/// The world as the text of a scenario: the text from which it was made, with the date,
/// the places of the ships and the displays as they are now. C++: `Orbiter::SaveScenario`.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn save(world: &mut World) -> Result<String, Mistake> {
    let scenario = current(world);
    let text = world
        .get_resource::<Source>()
        .map_or("", |source| &source.0);
    let text = scenario.write_into(text)?;
    Ok(with_displays(world, &text))
}
// ANCHOR_END: save

/// The same as a scenario that shows a recorded flight: every ship follows its track. The
/// name of the scenario is that of the flight.
pub(crate) fn save_as_film(world: &mut World) -> Result<String, Mistake> {
    let mut scenario = current(world);
    for ship in &mut scenario.ships {
        ship.notes.set(IN_FILM, "");
    }
    let text = world
        .get_resource::<Source>()
        .map_or("", |source| &source.0);
    let text = with_displays(world, &scenario.write_into(text)?);
    // This flight may have begun as a film itself.
    let is_old = |line: &&str| {
        let word = line.split_whitespace().next();
        word.is_some_and(|word| word.eq_ignore_ascii_case(FILM))
    };
    let lines = text.split_inclusive('\n');
    Ok(lines.filter(|line| !is_old(line)).collect())
}

/// Exchanges the blocks of the displays if they say something else than the pilot sees now.
/// C++: `Pane::Write`.
fn with_displays(world: &World, text: &str) -> String {
    let name = |thing| name_of(world, thing);
    let config = Config::parse(text);

    let old = config.list("HUD").map(notes);
    let now = world.get_resource::<HeadUp>();
    let now = now.and_then(|display| display.write(&name));
    let head_up = (old != now).then(|| {
        let blocks = now.map(|notes| block("HUD", "", notes));
        exchange(
            text,
            &["HUD"],
            &blocks.unwrap_or_default(),
            &["MFD", "PANEL", "VC", "SHIPS"],
        )
    });
    let text = head_up.as_deref().unwrap_or(text);

    let old = instruments(&config);
    let Some(displays) = world.get_resource::<Displays>() else {
        return text.to_owned();
    };
    let now: Vec<_> = Side::all()
        .filter_map(|side| {
            let mut old = old.iter().filter(|(other, _)| *other == side);
            let old = old.next().map(|(_, notes)| notes.clone());
            Some((side, displays.at(side).write(old, &name)?))
        })
        .collect();
    if now == old {
        return text.to_owned();
    }
    let blocks = now.iter();
    let blocks = blocks.map(|(side, notes)| block("MFD", &side.to_string(), notes));
    exchange(
        text,
        &["MFD"],
        &blocks.collect::<String>(),
        &["PANEL", "VC", "SHIPS"],
    )
}

/// The name of a body, a base or a ship, or of a ship and the number of its port.
fn name_of(world: &World, thing: Entity) -> String {
    let name = |thing| world.get::<Name>(thing).map_or("", Name::as_str);
    let Some(&PartOf(ship)) = world.get::<PartOf>(thing) else {
        return name(thing).to_owned();
    };
    let parts = world
        .get::<Parts>(ship)
        .into_iter()
        .flat_map(|all| all.iter());
    let mut ports = parts.filter(|part| world.get::<DockingPort>(*part).is_some());
    let number = ports.position(|port| port == thing).unwrap_or_default();
    format!("{} {number}", name(ship))
}

// ANCHOR: current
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
        // Nobody changes it during a flight, and so its line stays as it is.
        script: None,
    }
}
// ANCHOR_END: current

/// The script that the scenario of this flight wants to run.
pub fn script(world: &World) -> Option<String> {
    let Source(text) = world.get_resource()?;
    Scenario::from_config(&Config::parse(text)).ok()?.script
}

/// After a flight nobody needs its files any more, and the displays go dark.
fn forget(mut commands: Commands, mut displays: ResMut<Displays>) {
    commands.remove_resource::<Source>();
    commands.remove_resource::<Shipyard>();
    commands.remove_resource::<Sky>();
    commands.remove_resource::<Paths>();
    displays.restart();
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(EndFlight, forget);
}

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
