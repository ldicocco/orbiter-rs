// harness: run data timeout=600
//! Chapter 8: the recorded flights that come with the original, each shown from its
//! beginning to its end.

use bevy::prelude::*;
use orbiter_core::files::Installation;
use orbiter_core::recording::Track;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::ground::Landed;
use orbiter_sim::loading::Loaded;
use orbiter_sim::pilot::Focus;
use orbiter_sim::playback::Film;
use orbiter_sim::{Clock, SimulationPlugin, advance, session};

// ANCHOR: films
const FILMS: [&str; 12] = [
    "2026 Edition/# Welcome to Orbiter 2026",
    "2026 Edition/3 Minute Tour of Kennedy Space Center",
    "Playback/Atlantis undocking",
    "Playback/Glider in orbit 1",
    "Playback/Glider in orbit 2",
    "Playback/Mojave to Edwards",
    "Tutorials/DG stunts",
    "Tutorials/DG to the moon",
    "Tutorials/DG-ISS Sync Dock",
    "Tutorials/Smack! Rescue",
    "Tutorials/Space Shuttle final approach",
    "Tutorials/Space Shuttle to ISS",
];
// ANCHOR_END: films

/// How many samples and events a ship has.
fn count(track: &Track) -> [usize; 3] {
    [
        track.path.iter().map(|leg| leg.samples.len()).sum(),
        track.turns.iter().map(|leg| leg.samples.len()).sum(),
        track.events.len(),
    ]
}

/// Where the pilot is at the end.
fn place(world: &World) -> Option<String> {
    let ship = world.resource::<Focus>().0?;
    let cockpit = Cockpit { world, ship };
    let body = cockpit.center(ship)?;
    let (name, body_name) = (cockpit.name(ship), cockpit.name(body));
    if world.get::<Landed>(ship).is_some() {
        return Some(format!("{name} stands on the {body_name}"));
    }
    let away = cockpit.motion(ship, body)?.position.length() - cockpit.radius(body)?;
    Some(format!(
        "{name} is {:.0} km above the {body_name}",
        away / 1e3
    ))
}

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    println!("  length  ships  places  attitudes  events");
    for name in FILMS {
        // ANCHOR: watch
        let loaded = Loaded::read(&orbiter, &format!("Scenarios/{name}.scn"))?;
        let film = loaded.film.as_ref().ok_or("no recording")?;
        let (ships, end) = (film.tracks.len(), film.end());
        let counts = film.tracks.values().map(count);
        let [places, turns, events] =
            counts.fold([0; 3], |sum, more| [0, 1, 2].map(|n| sum[n] + more[n]));
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 0.0 });
        session::begin(app.world_mut(), loaded, 0.0);
        let world = app.world_mut();
        // Ten thousand pictures are enough for the longest of them.
        let step = end / 1e4;
        while world.contains_resource::<Film>() {
            // The recording may want another speed.
            let warp = world.resource::<Clock>().warp();
            advance(world, step / warp);
        }
        // ANCHOR_END: watch
        let name = name.rsplit('/').next().unwrap_or(name);
        println!("{name}");
        println!("{end:6.0} s {ships:6} {places:7} {turns:10} {events:7}");
        println!("         {}", place(world).unwrap_or_default());
    }
    Ok(())
}
