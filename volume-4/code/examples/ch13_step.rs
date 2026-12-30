// harness: run data
//! Chapter 13: the same flight with one thread and with many, and the planets with and
//! without curves. The times go to the error output, because they are different on every
//! computer.

use std::hint::black_box;

use bevy::ecs::schedule::{MultiThreadedExecutor, SingleThreadedExecutor};
use bevy::prelude::*;
use orbiter_core::almanac::Almanac;
use orbiter_core::files::Installation;
use orbiter_core::system::System;
use orbiter_sim::{SimStep, State, advance};
use volume_3::flight::{Failure, Flight};
use volume_4::stopwatch::fastest;

// ANCHOR: executors
/// A hundred seconds of a flight. The answer is where everything is at the end.
fn fly(
    orbiter: &Installation,
    scenario: &str,
    has_threads: bool,
) -> Result<Vec<State>, Failure> {
    let mut flight = Flight::begin(orbiter, scenario)?;
    let app = &mut flight.app;
    app.edit_schedule(SimStep, |step| {
        if has_threads {
            step.set_executor(MultiThreadedExecutor::new());
        } else {
            step.set_executor(SingleThreadedExecutor::new());
        }
    });
    let world = app.world_mut();
    let time = fastest(300, || advance(world, 1.0 / 60.0));
    let threads = if has_threads {
        "many threads"
    } else {
        "one thread"
    };
    eprintln!("a step with {threads:12} {:6.1} us", time / 1e3);
    Ok(world.query::<&State>().iter(world).copied().collect())
}
// ANCHOR_END: executors

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let scenario = orbiter
        .read("Scenarios/Delta-glider/Docked at ISS.scn")?
        .text;
    let [many, one] = [true, false].map(|threads| fly(&orbiter, &scenario, threads));
    let is_same = many? == one?;
    println!("Both flights end in the same state: {is_same}");

    // ANCHOR: curves
    let almanac = Almanac::read(&orbiter, &System::read(&orbiter, "Sol")?)?;
    let mut curves = almanac.curves();
    let epoch = 61_404.0;
    let mut worst = 0.0_f64;
    for hour in 0..24 * 365 {
        let date = epoch + f64::from(hour) / 24.0;
        let exact = almanac.states_at(date);
        let ours = almanac.states_on(&mut curves, date);
        let errors = exact.iter().zip(&ours);
        let errors = errors.map(|(a, b)| (a.position - b.position).length());
        worst = errors.fold(worst, f64::max);
    }
    // ANCHOR_END: curves
    let is_close = worst < 1.0;
    println!("In a year, no curve is a meter away from its theory: {is_close}");
    let epoch = black_box(epoch);
    let slow = fastest(300, || almanac.states_at(epoch));
    let fast = fastest(300, || almanac.states_on(&mut curves, epoch));
    eprintln!("the sky with theories    {:6.1} us", slow / 1e3);
    eprintln!("the sky with curves      {:6.1} us", fast / 1e3);
    Ok(())
}
