//! A flight that nobody sees: for tests, and for computers without a screen.
//!
//! Port of: Src/Orbiter/Orbiter.cpp, Src/Orbiter/console_ng.cpp
//! Not ported: the commands that one can type during the flight

use std::error::Error;
use std::mem;
use std::time::Instant;

use bevy::prelude::*;
use orbiter_core::dates::{Date, tt_to_utc};
use orbiter_script::requests::{Request, Requests};
use orbiter_script::{Script, scripts};
use orbiter_sim::loading::Loaded;
use orbiter_sim::modules::Complaints;
use orbiter_sim::{Clock, advance_frame, session};

use crate::gauge::{Gauge, Part};
use crate::logbook;
use crate::options::{Limits, Start};
use crate::orrery::now;
use crate::stage::Flights;

// ANCHOR: fly
/// Flies until a limit is reached.
// DIVERGES: the original waits for the clock on the wall if the steps have no fixed length.
// Here they have one, and nobody waits.
pub(crate) fn fly(
    world: &mut World,
    loaded: Loaded,
    start: &Start,
    limits: &Limits,
) -> Result<(), Box<dyn Error>> {
    /// As on a screen with 60 pictures per second.
    const STEP: f64 = 1.0 / 60.0;
    let has_end = [limits.time, limits.real_time].iter().any(Option::is_some);
    if !has_end && limits.frames.is_none() {
        return Err(
            "a flight without a window needs an end, such as `--max-time`".into(),
        );
    }
    session::begin(world, loaded, now());
    if let Some(script) = &start.script {
        scripts::run(world, script);
    }
    for complaint in &world.resource::<Complaints>().0 {
        eprintln!("{complaint}");
    }
    if let Some(warp) = start.warp {
        world.resource_mut::<Clock>().set_warp(warp, 0.0);
    }
    let step = limits.step.unwrap_or(STEP);
    let mut gauge = Gauge::new(usize::MAX);
    let began = Instant::now();
    let mut frames = 0;
    let time = loop {
        let time = world.resource::<Clock>().now();
        if limits.are_reached(time, began.elapsed().as_secs_f64(), frames) {
            break time;
        }
        let begin = Instant::now();
        advance_frame(world, step);
        gauge.note(Part::Simulation, begin.elapsed().as_secs_f64());
        listen(world);
        gauge.note(Part::Frame, begin.elapsed().as_secs_f64());
        frames += 1;
    };
    let date = Date::from_mjd(tt_to_utc(world.resource::<Clock>().date()));
    println!("{date} UT: {time:.1} seconds in {frames} steps");
    if limits.times {
        println!("{gauge}");
    }
    if let Some(path) = &limits.save {
        logbook::save(world, path, "Saved at the end of a flight.")?;
    }
    Ok(())
}
// ANCHOR_END: fly

// ANCHOR: listen
/// Prints what scripts have to say, and saves the flight if one of them wants it. Nobody
/// looks through the camera of this flight, and nobody answers questions.
fn listen(world: &mut World) {
    for entity in scripts::all(world) {
        let script = world.get_mut::<Script>(entity);
        let lines = script.map(|mut script| mem::take(&mut script.lines));
        // The mistakes come as messages, too.
        let lines = lines.into_iter().flatten().filter(|line| !line.is_error);
        lines.for_each(|line| println!("{}", line.text));
    }
    let requests = world.get_resource_mut::<Requests>();
    for request in requests.map(|mut it| it.take()).unwrap_or_default() {
        match request {
            Request::Notice(text) => println!("{text}"),
            Request::Save(name) => {
                let places = world.get_resource::<Flights>().cloned();
                let Some(places) = places.and_then(|Flights(places)| places) else {
                    continue;
                };
                if let Err(error) = logbook::save_as(world, places.flights(), &name) {
                    eprintln!("not saved: {error}");
                }
            }
            _ => {}
        }
    }
}
// ANCHOR_END: listen
