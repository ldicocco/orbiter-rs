// harness: run last-digits=10,17
//! Chapter 8: which moments of a flight the recorder writes down, and how far the film is
//! from the flight.

use std::f64::consts::TAU;

use orbiter_core::constants::DAY;
use orbiter_core::frames::{Place, turn};
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::recording::{Axes, Leg, Pen, Sight, Style, Track, between};
use orbiter_core::system::Spin;

/// The gravitational parameter of the Earth, in m³/s².
const MU: f64 = 3.986_004e14;
/// The radius of the orbit, in meters.
const RADIUS: f64 = 6.778e6;
const START: f64 = 61_402.0;

// ANCHOR: flight
/// A circle that is tilted against the equator by 51.6 degrees.
fn orbit(time: f64) -> StateVector {
    let rate = (MU / RADIUS.powi(3)).sqrt();
    let (sin, cos) = (rate * time).sin_cos();
    let tilt = turn(DVec3::X * 51.6_f64.to_radians());
    StateVector {
        position: tilt * (RADIUS * DVec3::new(cos, 0.0, sin)),
        velocity: tilt * (RADIUS * rate * DVec3::new(-sin, 0.0, cos)),
    }
}

fn earth() -> Spin {
    Spin {
        period: 86_164.1,
        epoch: START,
        node_date: START,
        ..Spin::default()
    }
}

/// The nose points along the horizon and sways by 5 degrees once in a minute.
fn attitude(time: f64) -> DQuat {
    let planet = earth().attitude_at(START + time / DAY);
    let place = Place::from(planet.inverse() * orbit(time).position);
    let sway = 5.0_f64.to_radians() * (TAU * time / 60.0).sin();
    planet * place.horizon().rotation * turn(DVec3::Y * sway)
}
// ANCHOR_END: flight

// ANCHOR: record
/// One hour of it, at 20 pictures per second and with a time warp.
fn record(warp: f64, axes: Axes) -> Track {
    let mut pen = Pen::new(Style {
        path: axes,
        turns: axes,
        real_time: true,
    });
    let step = warp / 20.0;
    let steps = (3600.0 / step) as u32;
    for number in 0..=steps {
        let time = f64::from(number) * step;
        let sight = Sight {
            time,
            real_time: time / warp,
            date: START + time / DAY,
            body: "Earth",
            seen_from: &|_| Some((orbit(time), earth())),
            attitude: attitude(time),
            is_landed: false,
            engines: &[],
            tanks: &[],
        };
        pen.note(&sight, number == 0 || number == steps);
    }
    pen.finish()
}
// ANCHOR_END: record

// ANCHOR: compare
/// How far the film is from the flight, at worst, in meters and in degrees.
fn compare(track: &Track) -> [f64; 2] {
    let (path, turns) = (&track.path[0], &track.turns[0]);
    let errors = (0..36_000).map(|tenth| {
        let time = f64::from(tenth) / 10.0;
        let state = path.state_at(time, START, &earth()).unwrap_or_default();
        let place = state.position.distance(orbit(time).position);
        let turn = turns.attitude_at(time, START, &earth(), state.position);
        let turn = turn.unwrap_or_default().inverse() * attitude(time);
        // The sine of half the angle.
        let angle = 2.0 * turn.xyz().length().asin().to_degrees();
        [place, angle]
    });
    errors.fold([0.0; 2], |worst, now| {
        [worst[0].max(now[0]), worst[1].max(now[1])]
    })
}
// ANCHOR_END: compare

fn pause<T>(leg: &Leg<T>) -> f64 {
    let gaps = leg.samples.windows(2).map(|pair| pair[1].0 - pair[0].0);
    gaps.fold(0.0, f64::max)
}

fn main() {
    // ANCHOR: curves
    println!("a curve through two samples, and a straight line");
    println!("  seconds       curve    r(nh)^4/384         line");
    let rate = (MU / RADIUS.powi(3)).sqrt();
    for pause in [4.0, 15.0, 60.0, 120.0] {
        let ends = [orbit(0.0), orbit(pause)];
        let middle = orbit(pause / 2.0).position;
        let curve = between(ends, pause, pause / 2.0).position;
        let line = ends[0].position.lerp(ends[1].position, 0.5);
        let rule = RADIUS * (rate * pause).powi(4) / 384.0;
        let [curve, line] = [curve, line].map(|place| place.distance(middle));
        println!("{pause:9.0} {curve:9.5} m {rule:12.5} m {line:10.1} m");
    }
    // ANCHOR_END: curves

    for axes in [Axes::Ground, Axes::Stars] {
        println!("\none hour in orbit, written in the axes of the {axes:?}");
        println!("  warp  places  longest pause    error  attitudes    error  size");
        for warp in [1.0, 10.0, 100.0, 1000.0] {
            let track = record(warp, axes);
            let [place, turn] = compare(&track);
            let size: usize = track.texts(Some(START)).iter().map(String::len).sum();
            println!(
                "{warp:6.0} {:7} {:12.2} s {place:6.3} m {:10} {turn:7.2}° {:4.0} kB",
                track.path[0].samples.len(),
                pause(&track.path[0]),
                track.turns[0].samples.len(),
                size as f64 / 1e3,
            );
        }
    }
}
