// harness: run data
//! Answers to the exercises of Volume 4, Chapter 8.

use std::f64::consts::TAU;

use bevy::prelude::Result;
use orbiter_core::files::Installation;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::recording::{
    Axes, Event, Leg, Pen, Recording, Sight, Style, Track, over_ground,
};
use orbiter_core::system::Spin;

/// The gravitational parameter of the Earth, in m³/s².
const MU: f64 = 3.986_004e14;
/// The mean radius of the Earth, in meters, from its file.
const EARTH: f64 = 6.371_01e6;

fn pauses() {
    println!("1. orbits around the Earth");
    for (name, radius) in [
        ("space station", 6.778e6),
        ("geostationary", 4.2164e7),
        ("Moon", 3.844e8),
    ] {
        let rate = (MU / f64::powi(radius, 3)).sqrt();
        let error = radius * 1e-4 / 384.0;
        println!("{name:>16}: {:6.0} s {error:6.1} m", 0.1 / rate);
    }
}

// ANCHOR: burn
/// A ship that flies ahead and lets its engine work for 1.2 seconds with 10 m/s².
fn burn(time: f64) -> StateVector {
    let [begin, end, thrust] = [3.1, 4.3, 10.0];
    let on = (time - begin).clamp(0.0, end - begin);
    let after = (time - end).max(0.0);
    let way = 100.0 * time + thrust * on * (0.5 * on + after);
    StateVector {
        position: DVec3::X * way,
        velocity: DVec3::X * (100.0 + thrust * on),
    }
}

/// How many places a recorder writes, and how far the film is from the flight, at worst.
/// If it `minds` the engine, it also writes a place whenever this changes.
fn record_burn(minds: bool) -> (usize, f64) {
    let mut pen = Pen::new(Style {
        path: Axes::Stars,
        turns: Axes::Stars,
        real_time: false,
    });
    let mut before = false;
    for step in 0..=200 {
        let time = f64::from(step) / 20.0;
        // The engine worked during the step that ends now.
        let works = burn(time).velocity.x > burn(time - 0.05).velocity.x;
        let has_changed = before != works;
        // The corner is where this step has begun, not where it ends.
        let time = if minds && has_changed {
            time - 0.05
        } else {
            time
        };
        before = works;
        let sight = Sight {
            time,
            real_time: time,
            date: 0.0,
            body: "Earth",
            seen_from: &|_| Some((burn(time), Spin::default())),
            attitude: DQuat::IDENTITY,
            is_landed: false,
            engines: &[f64::from(u8::from(works))],
            tanks: &[],
        };
        pen.note(&sight, step == 0 || step == 200 || (minds && has_changed));
    }
    let leg = &pen.finish().path[0];
    let errors = (0..=1000).filter_map(|step| {
        let time = f64::from(step) / 100.0;
        let state = leg.state_at(time, 0.0, &Spin::default())?;
        Some(state.position.distance(burn(time).position))
    });
    (leg.samples.len(), errors.fold(0.0, f64::max))
}
// ANCHOR_END: burn

// ANCHOR: sway
/// The greatest error of a ship that sways by 5 degrees once in a minute, in degrees,
/// if its attitude is written every few seconds.
fn sway(pause: f64) -> f64 {
    let turn = |time: f64| {
        DQuat::from_rotation_y(5_f64.to_radians() * (TAU * time / 60.0).sin())
    };
    let count = (120.0 / pause).ceil() as u32;
    let times = (0..=count).map(|number| f64::from(number) * pause);
    let leg = Leg {
        body: "Earth".to_owned(),
        axes: Axes::Stars,
        samples: times.map(|time| (time, turn(time))).collect(),
    };
    let errors = (0..1200).filter_map(|tenth| {
        let time = f64::from(tenth) / 10.0;
        let shown = leg.attitude_at(time, 0.0, &Spin::default(), DVec3::X)?;
        let apart = shown.inverse() * turn(time);
        Some(2.0 * apart.xyz().length().asin().to_degrees())
    });
    errors.fold(0.0, f64::max)
}
// ANCHOR_END: sway

// ANCHOR: facts
/// The greatest altitude in meters and the greatest speed over the ground in m/s, each with
/// its time.
fn facts(track: &Track, start: f64, spin: &Spin) -> [(f64, f64); 2] {
    let end = track.end().unwrap_or_default();
    let seen = (0..end as u32).filter_map(|second| {
        let time = f64::from(second);
        let state = track.path.first()?.state_at(time, start, spin)?;
        let ground = over_ground(state, spin, start + time / 86_400.0);
        Some((
            time,
            state.position.length() - EARTH,
            ground.velocity.length(),
        ))
    });
    seen.fold([(0.0, 0.0); 2], |[high, fast], (time, altitude, speed)| {
        [
            if altitude > high.1 {
                (time, altitude)
            } else {
                high
            },
            if speed > fast.1 { (time, speed) } else { fast },
        ]
    })
}
// ANCHOR_END: facts

// ANCHOR: cut
/// The part of a track between two times. It begins at time 0.
fn cut(track: &Track, [from, to]: [f64; 2], start: f64, spin: &Spin) -> Track {
    let inside = |time: f64| from < time && time < to;
    let path = track.path.iter().map(|leg| {
        let ends = [from, to].map(|time| {
            let state = leg.state_at(time, start, spin)?;
            let date = start + time / 86_400.0;
            Some((
                time,
                match leg.axes {
                    Axes::Stars => state,
                    Axes::Ground => over_ground(state, spin, date),
                },
            ))
        });
        let [first, last] = ends;
        let middle = leg.samples.iter().copied().filter(|(t, _)| inside(*t));
        let samples = first.into_iter().chain(middle).chain(last);
        Leg {
            samples: samples.map(|(time, state)| (time - from, state)).collect(),
            body: leg.body.clone(),
            axes: leg.axes,
        }
    });
    let events = track.events.iter().filter(|(time, _)| inside(*time));
    Track {
        path: path.collect(),
        turns: Vec::new(),
        events: events.map(|(time, it)| (time - from, it.clone())).collect(),
    }
}
// ANCHOR_END: cut

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    pauses();

    println!("\n2. a burn of 1.2 seconds");
    for (name, minds) in [
        ("the rules of the original", false),
        ("with the engine", true),
    ] {
        let (places, error) = record_burn(minds);
        println!("{name:>28}: {places} places, {error:.3} m");
    }

    println!("\n3. a ship that sways");
    for pause in [1.0, 2.0, 3.82, 8.0] {
        let rule = 5.0 * (TAU / 60.0 * pause).powi(2) / 8.0;
        println!("{pause:8.2} s: {:.3}°, rule {rule:.3}°", sway(pause));
    }

    println!("\n4. from Mojave to Edwards");
    let film = Recording::read(&orbiter, "Mojave to Edwards").ok_or("no recording")?;
    let start = film.start.unwrap_or_default();
    // The Earth, whose offset does not matter for heights and speeds.
    let spin = Spin {
        period: 86_164.101_32,
        ..Spin::default()
    };
    for (name, track) in &film.tracks {
        let [(high_at, high), (fast_at, fast)] = facts(track, start, &spin);
        println!("  {name}: {:.0} s", track.end().unwrap_or_default());
        println!("    highest after {high_at:.0} s: {high:.0} m");
        println!("    fastest after {fast_at:.0} s: {fast:.0} m/s");
        let happened = track.events.iter();
        for (time, event) in happened.filter(|(_, it)| !matches!(it, Event::Engines(_)))
        {
            println!("    {time:7.1} s  {event}");
        }

        println!("\n5. a part of it");
        let part = cut(track, [20.0, 80.0], start, &spin);
        let apart = |time: f64| {
            let one = track.path[0].state_at(20.0 + time, start, &spin)?;
            let start = start + 20.0 / 86_400.0;
            let other = part.path[0].state_at(time, start, &spin)?;
            Some(one.position.distance(other.position))
        };
        let apart = (0..=60).filter_map(|time| apart(f64::from(time)));
        println!(
            "  {} of {} places",
            part.path[0].samples.len(),
            track.path[0].samples.len()
        );
        println!("  at most {:.4} m apart", apart.fold(0.0, f64::max));
    }
    Ok(())
}
