//! The solar system of the original's files, with a clock and a camera that can go
//! everywhere.
//!
//! New: the original has no such view. It always has a ship to look at.

use std::path::Path;

use bevy::prelude::*;
use orbiter_core::camera::{Heading, Tied, TrackMode, Tracker};
use orbiter_core::dates::{unix_to_utc, utc_to_tt};
use orbiter_core::docking::Capture;
use orbiter_core::files::{Installation, TextFile};
use orbiter_sim::celestials::Celestial;
use orbiter_sim::docking::DockingRules;
use orbiter_sim::hud::HeadUp;
use orbiter_sim::loading::{LoadError, Loaded};
use orbiter_sim::pilot::Focus;
use orbiter_sim::ships::Ship;
use orbiter_sim::{Clock, State};
use orbiter_view::camera::{Observer, Shutter, Tie};
use orbiter_view::lines::Shown;

use crate::control::Paused;
use crate::options::Options;

// ANCHOR: load
/// Reads the scenario of the command line, or the solar system without ships.
pub(crate) fn load(
    orbiter: &Installation,
    options: &Options,
) -> Result<Loaded, LoadError> {
    let mut loaded = match &options.scenario {
        Some(name) if Path::new(name).is_file() => {
            // A file of somebody's own, which need not be in the folder.
            let folder =
                Installation::new(Path::new(name).parent().unwrap_or(Path::new("")));
            let name = Path::new(name).file_name().unwrap_or_default();
            Loaded::from_file(orbiter, folder.read(&name.to_string_lossy())?)?
        }
        Some(name) => {
            let name = name.strip_suffix(".scn").unwrap_or(name);
            Loaded::read(orbiter, &format!("Scenarios/{name}.scn"))?
        }
        None => Loaded::from_file(
            orbiter,
            TextFile {
                path: "nothing".into(),
                text: String::new(),
            },
        )?,
    };
    if options.date.is_some() {
        loaded.scenario.date = options.date;
    }
    Ok(loaded)
}

/// This moment, in terrestrial time.
pub(crate) fn now() -> f64 {
    let since_1970 = std::time::SystemTime::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default();
    utc_to_tt(unix_to_utc(since_1970.as_secs_f64()))
}
// ANCHOR_END: load

// ANCHOR: find
/// The planet, moon or ship with this name.
fn find(world: &mut World, name: &str) -> Option<Entity> {
    let mut things =
        world.query_filtered::<(Entity, &Name), Or<(With<Celestial>, With<Ship>)>>();
    let (entity, _) = things
        .iter(world)
        .find(|(_, other)| other.eq_ignore_ascii_case(name))?;
    Some(entity)
}
// ANCHOR_END: find

// ANCHOR: open
/// Fills the world, and points the camera as the scenario and the command line say.
pub(crate) fn open(world: &mut World, loaded: Loaded, options: &Options) {
    let setting = loaded.camera.clone();
    let display = loaded.display;
    let first_ship = loaded.scenario.ships.first().map(|ship| ship.name.clone());
    for mistake in &loaded.mistakes {
        warn!("{mistake}");
    }
    for (_, base) in &loaded.bases {
        for (line, text) in &base.strange {
            warn!("{}, line {line}: `{text}` means nothing", base.name);
        }
    }
    loaded.spawn(world, now());
    if let Some(warp) = options.warp {
        world.resource_mut::<Clock>().set_warp(warp, 0.0);
    }
    world.resource_mut::<Paused>().0 = options.paused;
    world.insert_resource(Shutter(options.exposure));
    let mut shown = world.resource_mut::<Shown>();
    shown.sky = options.planetarium;
    if options.bare {
        (shown.orbits, shown.names) = (false, false);
    }
    if let Some(mode) = options.hud.or(display) {
        world.insert_resource(HeadUp::showing(mode));
    }
    if options.strict_docking {
        world.insert_resource(DockingRules(Capture::Strict));
    }
    // DIVERGES: a scenario without a camera begins outside, and not in the cockpit.
    let is_inside = setting.as_ref().is_some_and(|setting| !setting.external);
    let looks_elsewhere = options.look_at.is_some() || options.from.is_some();
    let given = setting.as_ref().filter(|_| !looks_elsewhere);
    if let Some(aperture) = options.aperture.or(given.map(|given| given.aperture)) {
        world.resource_mut::<Observer>().aperture = aperture;
    }
    let ship = world.resource::<Focus>().0;
    if let Some(ship) =
        ship.filter(|_| options.cockpit || is_inside && !looks_elsewhere)
    {
        world.resource_mut::<Observer>().sit_down(ship);
        return;
    }

    let mut find = |name: &str| {
        let entity = find(world, name);
        if entity.is_none() {
            warn!("there is no `{name}` in this world");
        }
        entity
    };
    let named = options
        .look_at
        .clone()
        .or_else(|| setting.as_ref()?.target.clone());
    // Some scenarios name a ship that they do not have.
    let candidates = [named, first_ship, Some("Earth".to_owned())];
    let target = candidates
        .into_iter()
        .flatten()
        .find_map(|name| find(&name));
    let tie = match (&options.from, setting) {
        (Some(name), _) => track(TrackMode::TargetFrom, find(name)),
        (None, Some(setting)) if options.look_at.is_none() && setting.external => {
            match setting.mode {
                Tied::Ground(name, observer) => {
                    find(&name).map(|on| Tie::Ground(on, observer))
                }
                Tied::Track(mode, name) => {
                    let other = name.and_then(|name| find(&name));
                    Some(Tie::Track(setting.tracker.tied(mode), other))
                }
            }
        }
        _ => None,
    };
    let Some(target) = target else { return };
    let mut tie = tie.unwrap_or_else(|| {
        let heading = daylight(world, target);
        Tie::Track(
            Tracker::new(4.0, heading).tied(TrackMode::GlobalFrame),
            None,
        )
    });
    if let Tie::Track(tracker, _) = &mut tie {
        if let Some([azimuth, elevation]) = options.direction {
            *tracker = Tracker::new(
                tracker.distance,
                Heading {
                    azimuth: azimuth.to_radians(),
                    elevation: elevation.to_radians(),
                },
            )
            .tied(tracker.mode());
        }
        if let Some(distance) = options.distance {
            tracker.distance = distance;
        }
    }
    let mut observer = world.resource_mut::<Observer>();
    observer.jump_to(target);
    observer.tie = tie;
}

fn track(mode: TrackMode, other: Option<Entity>) -> Option<Tie> {
    other.map(|other| Tie::Track(Tracker::default().tied(mode), Some(other)))
}

/// A direction from which most of a body is in the sunlight: with the Sun behind the
/// right shoulder, and a little above.
fn daylight(world: &World, body: Entity) -> Heading {
    let from_sun = world.get::<State>(body).map(|state| state.position);
    let heading = from_sun.and_then(|from_sun| from_sun.try_normalize());
    let heading = heading.map(Heading::toward).unwrap_or_default();
    Heading {
        azimuth: heading.azimuth + 0.7,
        elevation: -0.3,
    }
}
// ANCHOR_END: open
