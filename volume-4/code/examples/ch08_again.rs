// harness: run data timeout=300
//! Chapter 8: a short flight on the Moon that is recorded, shown at another frame rate, and
//! flown on from the end of the film.

use bevy::prelude::*;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::recording::Recording;
use orbiter_core::vessel::Device;
use orbiter_sim::animations::Turn;
use orbiter_sim::autopilots::Program;
use orbiter_sim::celestials::Orbits;
use orbiter_sim::engines::put_lever;
use orbiter_sim::loading::Loaded;
use orbiter_sim::orders::{Order, obey};
use orbiter_sim::pilot::{Focus, Lever};
use orbiter_sim::turning::Attitude;
use orbiter_sim::vessels::{PartOf, Tank};
use orbiter_sim::{Clock, SimulationPlugin, State, advance, recorder, session};

fn begin(loaded: Loaded) -> App {
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 0.0 });
    session::begin(app.world_mut(), loaded, 0.0);
    app
}

/// What one can see of the ship of the pilot: the place as seen from the body, the
/// attitude, and the propellant in kg.
struct Look {
    place: DVec3,
    attitude: DQuat,
    fuel: f64,
}

fn look(world: &mut World) -> Option<Look> {
    let ship = world.resource::<Focus>().0?;
    let mut tanks = world.query::<(&Tank, &PartOf)>();
    let tanks = tanks.iter(world).filter(|(_, part)| part.0 == ship);
    let fuel = tanks.map(|(tank, _)| tank.contents).sum();
    let body = world.get::<Orbits>(ship)?.0;
    let place = |thing| world.get::<State>(thing).map(|state| state.position);
    Some(Look {
        place: place(ship)? - place(body)?,
        attitude: world.get::<Attitude>(ship)?.0.attitude,
        fuel,
    })
}

/// How far two looks are apart: meters, degrees, kilograms.
fn differ(one: &Look, other: &Look) -> [f64; 3] {
    let turn = one.attitude.inverse() * other.attitude;
    let angle = 2.0 * turn.xyz().length().asin().to_degrees();
    [
        one.place.distance(other.place),
        angle,
        (one.fuel - other.fuel).abs(),
    ]
}

const SECONDS: u32 = 40;

// ANCHOR: pilot
/// What the pilot does, and when: up, wheels in, ahead for ten seconds.
fn steer(world: &mut World, second: u32) {
    let Some(ship) = world.resource::<Focus>().0 else {
        return;
    };
    match second {
        2 => put_lever(world, ship, Lever::Hover, None, 0.5),
        6 => obey(world, ship, Order::Operate(Device::Gear, Turn::Close)),
        12 => obey(world, ship, Order::Autopilot(Program::HoldLevel)),
        14 => obey(world, ship, Order::Autopilot(Program::HoldAltitude)),
        16 => put_lever(world, ship, Lever::Main, None, 0.7),
        26 => put_lever(world, ship, Lever::Main, None, 0.0),
        _ => {}
    }
}

/// The whole flight at a frame rate, and what one sees after every step.
fn fly(world: &mut World, rate: u32) -> Vec<Look> {
    let steps = (0..SECONDS * rate).filter_map(|step| {
        if step % rate == 0 {
            steer(world, step / rate);
        }
        advance(world, f64::from(rate).recip());
        look(world)
    });
    steps.collect()
}
// ANCHOR_END: pilot

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    // ANCHOR: record
    let path = "Scenarios/Delta-glider/Brighton Beach.scn";
    let mut flight = begin(Loaded::read(&orbiter, path)?);
    let world = flight.world_mut();
    recorder::start(world)?;
    let looks = fly(world, 32);
    let (scenario, recording) = recorder::stop(world).ok_or("no recording")?;
    // ANCHOR_END: record

    // ANCHOR: files
    for (ship, track) in &recording.tracks {
        let [places, turns, events] = track.texts(recording.start);
        let counts = [&places, &turns, &events].map(|text| text.lines().count());
        println!("{ship:8} lines of places, attitudes, events: {counts:?}");
    }
    let [places, turns, events] = recording.tracks["GL-NT"].texts(recording.start);
    println!("\nthe files about GL-NT begin so, with fewer digits:");
    for line in places.lines().take(6).chain(turns.lines().take(5)) {
        let words = line.split(' ').map(|word| &word[..word.len().min(10)]);
        println!("  {}", words.collect::<Vec<_>>().join(" "));
    }
    println!("\nwhat happened to it:");
    for line in events.lines().filter(|line| !line.contains(" ENG ")) {
        println!("  {line}");
    }
    // ANCHOR_END: files

    // ANCHOR: again
    let show = |recording: Recording| -> Result<App> {
        let file = TextFile {
            path: "again.scn".into(),
            text: scenario.clone(),
        };
        let mut loaded = Loaded::from_file(&orbiter, file)?;
        loaded.film = Some(recording);
        Ok(begin(loaded))
    };
    println!("\n  pictures/s  greatest difference");
    for (rate, every) in [(32, 1), (16, 2), (4, 8)] {
        let mut film = show(recording.clone())?;
        let world = film.world_mut();
        // The greatest differences, and when they happen.
        let mut worst = [(0.0, 0.0); 3];
        for before in looks.iter().skip(every - 1).step_by(every) {
            advance(world, every as f64 / 32.0);
            let time = world.resource::<Clock>().now();
            if let Some(now) = look(world) {
                for (worst, now) in worst.iter_mut().zip(differ(before, &now)) {
                    if now > worst.0 {
                        *worst = (now, time);
                    }
                }
            }
        }
        let [place, angle, fuel] = worst;
        println!(
            "  {rate:10}  {:.3} m at {:4.1} s  {:.3}° at {:4.1} s  {:3.1} kg at {:4.1} s",
            place.0, place.1, angle.0, angle.1, fuel.0, fuel.1
        );
    }
    // ANCHOR_END: again

    // ANCHOR: inputs
    println!("\nthe same hands once more, without a film:");
    for rate in [32, 16, 8] {
        let mut other = begin(Loaded::read(&orbiter, path)?);
        let other = fly(other.world_mut(), rate);
        if let Some((one, other)) = looks.last().zip(other.last()) {
            let [place, angle, fuel] = differ(one, other);
            println!("  {rate:10}  {place:.3} m {angle:.3}° {fuel:5.1} kg");
        }
    }
    // ANCHOR_END: inputs

    // ANCHOR: on
    let mut film = show(recording)?;
    println!("\nflown on after the film, apart from the flight:");
    for time in [41.0, 60.0, 120.0] {
        for app in [&mut flight, &mut film] {
            let world = app.world_mut();
            while world.resource::<Clock>().now() < time {
                advance(world, 1.0 / 32.0);
            }
        }
        let looks = look(flight.world_mut()).zip(look(film.world_mut()));
        if let Some((one, other)) = looks {
            let [place, angle, fuel] = differ(&one, &other);
            println!("  at {time:3.0} s  {place:.3} m {angle:.3}° {fuel:.2} kg");
        }
    }
    // ANCHOR_END: on
    Ok(())
}
