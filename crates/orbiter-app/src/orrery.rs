//! The solar system of the original's files, with a clock and a camera that can go
//! everywhere.
//!
//! New: the original has no such view. It always has a ship to look at.

use bevy::prelude::*;
use orbiter_core::camera::{Heading, TrackMode, Tracker};
use orbiter_core::dates::{unix_to_utc, utc_to_tt};
use orbiter_core::settings::Settings;
use orbiter_script::scripts;
use orbiter_sim::celestials::Celestial;
use orbiter_sim::hud::HeadUp;
use orbiter_sim::loading::Loaded;
use orbiter_sim::modules::Complaints;
use orbiter_sim::pilot::Focus;
use orbiter_sim::ships::Ship;
use orbiter_sim::{Clock, State, session};
use orbiter_view::camera::{Observer, Shutter, Tie};
use orbiter_view::lines::Shown;
use orbiter_view::panels::{Deck, Interior};
use orbiter_view::quality::Quality;
use orbiter_view::saving::{self, Presets};

use crate::options::Start;

// ANCHOR: now
/// This moment, in terrestrial time.
pub(crate) fn now() -> f64 {
    let since_1970 = std::time::SystemTime::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default();
    utc_to_tt(unix_to_utc(since_1970.as_secs_f64()))
}
// ANCHOR_END: now

// ANCHOR: find
/// The planet, moon or ship with this name.
pub(crate) fn find(world: &World, name: &str) -> Option<Entity> {
    let mut things = world
        .try_query_filtered::<(Entity, &Name), Or<(With<Celestial>, With<Ship>)>>()?;
    let (entity, _) = things
        .iter(world)
        .find(|(_, other)| other.eq_ignore_ascii_case(name))?;
    Some(entity)
}
// ANCHOR_END: find

// ANCHOR: open
/// Fills the world, and points the camera as the scenario and the command line say.
pub(crate) fn open(
    world: &mut World,
    loaded: Loaded,
    start: &Start,
    settings: &Settings,
) {
    let setting = loaded.camera.clone();
    let interior = if loaded.has_cockpit {
        Interior::Room(0)
    } else if loaded.has_panel {
        Interior::Panel(0)
    } else {
        Interior::Glass
    };
    let first_ship = loaded.scenario.ships.first().map(|ship| ship.name.clone());
    for mistake in &loaded.mistakes {
        warn!("{mistake}");
    }
    for (_, base) in &loaded.bases {
        for (line, text) in &base.strange {
            warn!("{}, line {line}: `{text}` means nothing", base.name);
        }
    }
    let presets = loaded.presets.clone();
    session::begin(world, loaded, now());
    if let Some(script) = &start.script {
        scripts::run(world, script);
    }
    for complaint in &world.resource::<Complaints>().0 {
        warn!("{complaint}");
    }
    world.insert_resource(Presets(presets));
    if let Some(warp) = start.warp {
        world.resource_mut::<Clock>().set_warp(warp, 0.0);
    }
    world.insert_resource(Shutter(start.exposure));
    world.insert_resource(Quality(settings.picture.clone()));
    let view = &settings.view;
    world.insert_resource(Shown {
        orbits: view.orbits && !start.bare,
        names: view.names && !start.bare,
        sky: view.planetarium || start.planetarium,
        ..Shown::from(view)
    });
    if let Some(mode) = start.hud {
        world.insert_resource(HeadUp::showing(mode));
    }
    world.resource_mut::<HeadUp>().color = view.head_up_color;
    let mut deck = world.resource_mut::<Deck>();
    deck.interior = start.interior.unwrap_or(interior);
    deck.lift = start.lift;
    // DIVERGES: a scenario without a camera begins outside, and not in the cockpit.
    let is_inside = setting.as_ref().is_some_and(|setting| !setting.external);
    let looks_elsewhere = start.look_at.is_some() || start.from.is_some();
    let given = setting.as_ref().filter(|_| !looks_elsewhere);
    if let Some(aperture) = start.aperture.or(given.map(|given| given.aperture)) {
        world.resource_mut::<Observer>().aperture = aperture;
    }
    let ship = world.resource::<Focus>().0;
    if let Some(ship) = ship.filter(|_| start.cockpit || is_inside && !looks_elsewhere)
    {
        let mut observer = world.resource_mut::<Observer>();
        observer.sit_down(ship);
        if let (Tie::Cockpit(sitter), Some([left, up])) =
            (&mut observer.tie, start.direction)
        {
            sitter.turn(left.to_radians(), up.to_radians());
        }
        return;
    }

    let find = |name: &str| {
        let entity = find(world, name);
        if entity.is_none() {
            warn!("there is no `{name}` in this world");
        }
        entity
    };
    let named = start
        .look_at
        .clone()
        .or_else(|| setting.as_ref()?.target.clone());
    // Some scenarios name a ship that they do not have.
    let candidates = [named, first_ship, Some("Earth".to_owned())];
    let target = candidates
        .into_iter()
        .flatten()
        .find_map(|name| find(&name));
    let tie = match (&start.from, setting) {
        (Some(name), _) => track(TrackMode::TargetFrom, find(name)),
        (None, Some(setting)) if start.look_at.is_none() && setting.external => {
            saving::tie(&setting, find)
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
        if let Some([azimuth, elevation]) = start.direction {
            *tracker = Tracker::new(
                tracker.distance,
                Heading {
                    azimuth: azimuth.to_radians(),
                    elevation: elevation.to_radians(),
                },
            )
            .tied(tracker.mode());
        }
        if let Some(distance) = start.distance {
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
