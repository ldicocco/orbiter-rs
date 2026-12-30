// harness: run data timeout=300
//! Chapter 9: a Space Shuttle comes home, and somebody waits at the runway for its boom.

use bevy::prelude::*;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::sound::{Puff, Trail, boom, decibels};
use orbiter_core::surroundings::Surroundings;
use orbiter_sim::air::{Envelope, Nearby};
use orbiter_sim::celestials::Orbits;
use orbiter_sim::loading::Loaded;
use orbiter_sim::pilot::Focus;
use orbiter_sim::playback::Film;
use orbiter_sim::{Clock, SimulationPlugin, advance, session};

const STEP: f64 = 0.05;

/// One step of the film: the time, where the ship is, and how fast its sound.
#[derive(Clone, Copy)]
struct Moment {
    time: f64,
    around: Surroundings,
    sound: f64,
}

/// The whole film of a scenario.
fn watch(orbiter: &Installation, scenario: &str) -> Result<Vec<Moment>> {
    let loaded = Loaded::read(orbiter, scenario)?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 0.0 });
    session::begin(app.world_mut(), loaded, 0.0);
    let world = app.world_mut();
    let mut film = Vec::new();
    while world.contains_resource::<Film>() {
        advance(world, STEP);
        let ship = world.resource::<Focus>().0.ok_or("a ship")?;
        let around = world.get::<Nearby>(ship).and_then(|nearby| nearby.0);
        let around = around.ok_or("a planet")?;
        let earth = world.get::<Orbits>(ship).ok_or("a planet")?.0;
        let Envelope(atmosphere) = world.get(earth).ok_or("some air")?;
        let air = around.air.ok_or("some air")?;
        film.push(Moment {
            time: world.resource::<Clock>().now(),
            around,
            sound: atmosphere.speed_of_sound(&air),
        });
    }
    Ok(film)
}

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let film = watch(
        &orbiter,
        "Scenarios/Tutorials/Space Shuttle final approach.scn",
    )?;
    let end = film.last().ok_or("a film")?;
    // ANCHOR: listen
    // Where it will stand in a few minutes, somebody waits.
    let ear = DVec3::from(end.around.place);
    let mut trail = Trail::default();
    let mut before = DVec3::from(film[0].around.place);
    for moment in &film {
        let Moment {
            time,
            around,
            sound,
        } = moment;
        let position = DVec3::from(around.place);
        let velocity = (position - std::mem::replace(&mut before, position)) / STEP;
        trail.send(Puff {
            time: *time,
            position,
            velocity,
            speed: *sound,
            content: around,
        });
        let Some(heard) = trail.hear(*time, ear, DVec3::ZERO) else {
            continue;
        };
        if heard.is_boom {
            report("the boom arrives", moment, ear);
            let Puff { time, content, .. } = *heard.puff;
            let then = Moment {
                time,
                around: *content,
                sound: heard.puff.speed,
            };
            report("it has left the shuttle", &then, ear);
            let volume = boom(heard.distance);
            println!("  and is as loud as {:.1} dB", decibels(volume));
        }
    }
    // ANCHOR_END: listen
    // At this moment, there is a bang in the original.
    let slow = film.windows(2);
    let mut slow = slow.filter(|two| two[0].around.stream.mach >= 1.0);
    if let Some([_, moment]) = slow.find(|two| two[1].around.stream.mach < 1.0) {
        report("it is slower than sound", moment, ear);
    }
    report("it stands", end, ear);
    Ok(())
}

fn report(event: &str, moment: &Moment, ear: DVec3) {
    let Surroundings { place, .. } = moment.around;
    let mach = moment.around.stream.mach;
    let distance = DVec3::from(place).distance(ear);
    println!(
        "{event:<24} {:6.1} s  {:5.1} km high  {:5.1} km away  Mach {mach:.2}",
        moment.time,
        moment.around.altitude / 1e3,
        distance / 1e3,
    );
}
