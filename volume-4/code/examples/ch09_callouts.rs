// harness: run tiles
//! Chapter 9: a recorded flight without pictures. What does one hear, and when?

use std::collections::BTreeMap;

use bevy::prelude::*;
use orbiter_core::files::Installation;
use orbiter_core::sound::Sound;
use orbiter_sim::loading::Loaded;
use orbiter_sim::noises::{Noise, NoisePlugin, Noises};
use orbiter_sim::pilot::Focus;
use orbiter_sim::playback::Film;
use orbiter_sim::{Clock, SimulationPlugin, advance, session};

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let name = std::env::args().nth(2);
    let name =
        name.unwrap_or_else(|| "Tutorials/Space Shuttle final approach".to_owned());
    let orbiter = Installation::new(folder);
    // ANCHOR: listen
    let loaded = Loaded::read(&orbiter, &format!("Scenarios/{name}.scn"))?;
    let mut app = App::new();
    app.add_plugins((SimulationPlugin { start: 0.0 }, NoisePlugin));
    session::begin(app.world_mut(), loaded, 0.0);
    let world = app.world_mut();
    let mut before = BTreeMap::new();
    while world.contains_resource::<Film>() {
        advance(world, 1.0 / 30.0);
        let now = world.resource::<Clock>().now();
        let ship = world.resource::<Focus>().0.ok_or("a ship")?;
        let noises = world.get::<Noises>(ship).ok_or("a listener")?;
        let lasting: BTreeMap<Sound, f64> = noises.lasting.iter().copied().collect();
        for sound in lasting.keys().filter(|sound| !before.contains_key(*sound)) {
            println!("{now:7.1} s  {sound:?} begins");
        }
        for sound in before.keys().filter(|sound| !lasting.contains_key(*sound)) {
            println!("{now:7.1} s  {sound:?} ends");
        }
        before = lasting;
        for noise in world.resource_mut::<Messages<Noise>>().drain() {
            if noise.ship == ship {
                println!("{now:7.1} s  {:?}", noise.sound);
            }
        }
    }
    // ANCHOR_END: listen
    Ok(())
}
