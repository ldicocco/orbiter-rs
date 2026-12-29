// harness: run tiles timeout=60
//! The springs of a landing gear, hard and soft landings, brakes, a take-off, and slopes.

use std::env::args;

use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::contact::Gear;
use orbiter_core::files::Installation;
use orbiter_core::ships::{delta_glider, shuttle_pb};
use orbiter_core::vessel::Design;
use volume_3::flight::{Failure, Start};
use volume_3::runway::Parked;

fn main() -> Result<(), Failure> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);

    // ANCHOR: springs
    println!("how a ship stands on the Earth");
    println!("               mass  height  nose  main   swing  damping");
    for (name, design) in [("PB", shuttle_pb()), ("DG", delta_glider(false))] {
        let Design {
            empty_mass, gear, ..
        } = &design;
        let full =
            empty_mass + design.tanks.iter().map(|tank| tank.capacity).sum::<f64>();
        for (tanks, mass) in [("empty", *empty_mass), ("full", full)] {
            show(&format!("{name}, {tanks}"), gear, mass);
        }
    }
    // ANCHOR_END: springs

    // ANCHOR: sink
    println!("\na full glider comes down on the runway without lift");
    println!("sink rate   deepest   largest load   quiet after");
    for sink in [0.5, 1.0, 2.0, 4.0, 8.0] {
        let mut flight = Start {
            place: Parked::default().place,
            altitude: 4.0 + 2.47 + 0.05,
            speed: sink,
            climb: -90.0,
            attack: 90.0,
            notes: "GEAR 1 0",
            ..Start::default()
        }
        .begin(&orbiter)?;
        const STEP: f64 = 0.002;
        let rest = 2.4697;
        let (mut lowest, mut hardest, mut quiet) = (f64::INFINITY, 0.0_f64, 0.0);
        let mut before = flight.around().velocity.y;
        for step in 1..=5000 {
            flight.wait(STEP, STEP);
            let around = flight.around();
            lowest = lowest.min(around.height());
            let load = (around.velocity.y - before) / STEP / STANDARD_GRAVITY + 1.0;
            hardest = hardest.max(load);
            before = around.velocity.y;
            if (around.height() - rest).abs() > 0.005 {
                quiet = f64::from(step) * STEP;
            }
        }
        println!(
            "{sink:5.1} m/s{:7.1} cm{hardest:11.1} g{quiet:12.2} s",
            100.0 * (rest - lowest)
        );
    }
    // ANCHOR_END: sink

    // ANCHOR: brakes
    println!("\nrolling out on the runway, from 100 m/s");
    println!("brakes      way    until 1 m/s   at rest for good");
    for brakes in [0.0, 0.1, 0.5, 1.0] {
        let mut flight = Start {
            place: Parked::default().place,
            heading: Parked::default().heading,
            altitude: 4.0 + 2.47,
            speed: 100.0,
            notes: "GEAR 1 0",
            ..Start::default()
        }
        .begin(&orbiter)?;
        const STEP: f64 = 0.05;
        let (mut way, mut slow, mut time) = (0.0, None, 0.0);
        while !flight.is_landed() && time < 300.0 {
            way += flight.roll(STEP, STEP, brakes);
            time += STEP;
            if flight.around().speed() < 1.0 {
                slow = slow.or(Some(time));
            }
        }
        let slow = slow.unwrap_or(f64::NAN);
        println!("{brakes:6.1}{way:7.0} m{slow:12.1} s{time:14.1} s");
    }
    // ANCHOR_END: brakes

    // ANCHOR: take_off
    println!("\ntaking off: the pilot pulls at 150 m/s");
    for notes in [
        "GEAR 1 0\nPRPLEVEL 0:1 1:1",
        "GEAR 1 0\nPRPLEVEL 0:0.5 1:1",
        "GEAR 1 0\nPRPLEVEL 0:0.1 1:1",
    ] {
        let parked = Parked {
            notes,
            ..Parked::default()
        };
        let mut flight = parked.begin(&orbiter)?;
        let mass = flight.mass();
        let way = flight.take_off(150.0, 10.0);
        println!(
            "{mass:6.0} kg: in the air after {way:4.0} m, with {:.0} m/s",
            flight.around().speed()
        );
    }
    // ANCHOR_END: take_off

    // ANCHOR: slope
    println!("\ntwo minutes on a slope of the Moon");
    for (class, brakes) in [
        ("ShuttlePB", 0.0),
        ("DeltaGlider", 0.0),
        ("DeltaGlider", 1.0),
    ] {
        let parked = Parked {
            class,
            body: "Moon",
            place: [-11.2, -43.2],
            heading: 0.0,
            ..Parked::default()
        };
        let mut flight = parked.begin(&orbiter)?;
        let slope = flight.around().ground.normal.y.acos().to_degrees();
        flight.wake();
        let way = flight.roll(120.0, 0.05, brakes);
        println!(
            "{class:<11} brakes {brakes}: a slope of {slope:.1}°, {way:.1} m, at the end {:.3} m/s, landed: {}",
            flight.around().speed(),
            flight.is_landed()
        );
    }
    // ANCHOR_END: slope
    Ok(())
}

/// One line about a ship on its springs.
fn show(name: &str, gear: &Gear, mass: f64) {
    let weight = mass * STANDARD_GRAVITY;
    let sink = gear.compression(weight) * 100.0;
    let legs = gear.legs();
    let stiffness: f64 = legs.iter().map(|foot| foot.stiffness).sum();
    let damping: f64 = legs.iter().map(|foot| foot.damping).sum();
    let swing = (stiffness / mass).sqrt();
    println!(
        "{name:<11}{mass:6.0} kg{:7.3} m{:5.1}{:6.1} cm{swing:5.1}/s{:9.2}",
        gear.stance(weight).height,
        sink.x,
        sink.y,
        damping / (2.0 * (stiffness * mass).sqrt()),
    );
}
