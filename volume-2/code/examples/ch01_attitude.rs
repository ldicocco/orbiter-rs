// harness: run data
//! Chapter 1: turns in two orders, three angles near the vertical, one full turn in many
//! small steps, and where a station from a scenario points.

use std::f64::consts::{FRAC_PI_2, TAU};

use orbiter_core::attitude::{Leveled, change};
use orbiter_core::config::Config;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::files::Installation;
use orbiter_core::frames::{attitude, turn};
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::scenario::{Scenario, Whereabouts};
use orbiter_core::system::System;

type Failure = Box<dyn std::error::Error>;

// ANCHOR: original
/// The original's step: a sum, divided by its length. C++: `Quaternion::Rotate`.
fn nudged(attitude: DQuat, rotation: DVec3) -> DQuat {
    (attitude + change(attitude, rotation)).normalize()
}
// ANCHOR_END: original

/// The angle of a turn. An arc cosine would lose half of the digits of a small one.
fn angle(turn: DQuat) -> f64 {
    2.0 * turn.xyz().length().atan2(turn.w.abs())
}

// ANCHOR: words
/// The direction in which something points, in words, for the axes of a horizon.
fn in_words(direction: DVec3) -> &'static str {
    let names = [
        (DVec3::X, "east"),
        (-DVec3::X, "west"),
        (DVec3::Y, "up"),
        (-DVec3::Y, "down"),
        (DVec3::Z, "north"),
        (-DVec3::Z, "south"),
    ];
    names
        .into_iter()
        .max_by(|(a, _), (b, _)| direction.dot(*a).total_cmp(&direction.dot(*b)))
        .map_or("nowhere", |(_, name)| name)
}
// ANCHOR_END: words

fn main() -> Result<(), Failure> {
    println!("Two quarter turns, from level flight to the north:");
    // ANCHOR: order
    let up = turn(DVec3::X * FRAC_PI_2);
    let left = turn(DVec3::Y * FRAC_PI_2);
    for (name, attitude) in [
        ("nose up, then nose left", up * left),
        ("nose left, then nose up", left * up),
    ] {
        let [nose, back] = [DVec3::Z, DVec3::Y].map(|axis| in_words(attitude * axis));
        println!("  {name}: the nose points {nose}, the back {back}");
    }
    // ANCHOR_END: order

    println!("\nA loop to the north, with the left wing 6 degrees low:");
    println!("  turned  heading  pitch   bank");
    // ANCHOR: loop
    let start = turn(-DVec3::Z * 6f64.to_radians());
    for degrees in [0, 45, 80, 85, 90, 95, 100, 135, 180] {
        let turned = start * turn(DVec3::X * f64::from(degrees).to_radians());
        let read = Leveled::from(turned);
        let [heading, pitch, bank] =
            [read.heading, read.pitch, read.bank].map(f64::to_degrees);
        println!("  {degrees:6}  {heading:7.1}  {pitch:5.1}  {bank:5.1}");
    }
    // ANCHOR_END: loop

    println!("\nA full turn in steps of the same size:");
    println!("  steps   angle of a step   missing, as in the original   with a turn");
    // ANCHOR: steps
    let axis = DVec3::new(1.0, 2.0, 2.0) / 3.0;
    for steps in [10, 100, 1000, 10_000] {
        let part = axis * TAU / f64::from(steps);
        let sum = (0..steps).fold(DQuat::IDENTITY, |now, _| nudged(now, part));
        let exact = (0..steps).fold(DQuat::IDENTITY, |now, _| now * turn(part));
        let [sum, exact] = [sum, exact].map(|end| angle(end).to_degrees());
        let angle = part.length().to_degrees();
        println!("  {steps:5}   {angle:12.3}°   {sum:26.7}°   {exact:10.7}°");
    }
    // ANCHOR_END: steps

    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let file = orbiter.read("Scenarios/Space Stations/ISS.scn")?;
    let scenario = Scenario::from_config(&Config::parse(&file.text))?;
    let earth = System::read(&orbiter, "Sol")?;
    let earth = earth.index("Earth").map(|index| earth.bodies[index].mass);
    let mu = GRAVITATIONAL_CONSTANT * earth.ok_or("no Earth")?;
    println!("\nWhere the ships of `ISS.scn` point:");
    let mut first: Option<(DVec3, DQuat)> = None;
    // ANCHOR: station
    for ship in &scenario.ships {
        let Whereabouts::Orbiting {
            relative: Some(relative),
            ..
        } = &ship.place
        else {
            continue;
        };
        let Some(arot) = ship.notes.read("AROT", |line| line.numbers::<3>())? else {
            continue;
        };
        let attitude = attitude(DVec3::from(arot).map(f64::to_radians));
        let state = relative.state_at(scenario.date.unwrap_or_default(), mu);
        println!("  {}, AROT {arot:?}", ship.name);
        for (axis, name) in [
            (DVec3::Z, "nose"),
            (DVec3::Y, "back"),
            (DVec3::X, "right side"),
        ] {
            let axis = attitude * axis;
            let to_earth = axis.angle_between(-state.position).to_degrees();
            let to_flight = axis.angle_between(state.velocity).to_degrees();
            println!(
                "    {name:<10} {to_earth:5.1}° from the Earth, \
                 {to_flight:5.1}° from the flight"
            );
        }
        let (station, axes) = *first.get_or_insert((state.position, attitude));
        if station != state.position {
            let [right, up, ahead] =
                (axes.inverse() * (state.position - station)).to_array();
            println!(
                "    in the axes of the station, it is at \
                 x = {right:.1} m, y = {up:.1} m, z = {ahead:.1} m"
            );
        }
    }
    // ANCHOR_END: station
    Ok(())
}
