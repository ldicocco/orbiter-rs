//! A small planetary system whose bodies come from a kernel.
//!
//! New: the original has no tests. The kernel is `golden/winter.bsp`.

use std::fs;

use orbiter_core::almanac::Almanac;
use orbiter_core::files::Installation;
use orbiter_core::gravity::StateVector;
use orbiter_core::system::System;
use orbiter_golden::{assert_near, horizons, winter};

/// The first of January 2027.
const DATE: f64 = 61406.0;

fn read(name: &str) -> (System, Almanac) {
    let orbiter = Installation::new(winter(name));
    let system =
        System::read(&orbiter, "Sol").unwrap_or_else(|error| panic!("{error}"));
    let almanac = Almanac::read(&orbiter, &system);
    (system, almanac.unwrap_or_else(|error| panic!("{error}")))
}

// ANCHOR: jpl
/// Horizons, the service of JPL on the web, computes with an ephemeris that is a few years
/// older. It has the Moon at the same place, up to a few meters.
#[test]
fn the_moon_is_where_horizons_has_it() {
    let (_, almanac) = read("horizons");
    // Only one of the four dates is in this winter.
    let is_inside = |date: &f64| (61375.0..61437.0).contains(date);
    let of = |name| {
        let mut states = horizons("centuries", name).into_iter();
        states.find(|(date, _)| is_inside(date)).expect("a state")
    };
    let (date, moon) = of("Moon");
    let states = almanac.states_at(date);
    let error = states[2] - states[1] - StateVector::from(moon);
    assert!(error.position.length() < 5.0, "{}", error.position.length());
    let (date, earth) = of("Earth");
    let states = almanac.states_at(date);
    let error = states[1] - states[0] - StateVector::from(earth);
    assert!(
        error.position.length() < 1000.0,
        "{}",
        error.position.length()
    );
}
// ANCHOR_END: jpl

// ANCHOR: edge
/// Where the kernel ends, the Moon goes on along its ellipse, without a leap.
#[test]
fn nothing_leaps_at_the_end_of_the_kernel() {
    let (_, almanac) = read("edge");
    let [begin, end] = almanac.reach().expect("a kernel");
    assert_eq!([begin.round(), end.round()], [61375.0, 61437.0]);
    for edge in [begin, end] {
        // A thousandth of a second on both sides.
        let [before, after] = [-1e-8, 1e-8].map(|days| almanac.states_at(edge + days));
        for (before, after) in before.iter().zip(&after) {
            let moved = (after.position - before.position).length();
            assert!(moved < 70.0, "{moved}");
            assert_near(after.velocity, before.velocity.into(), 1e-6);
        }
    }
}
// ANCHOR_END: edge

#[test]
fn a_missing_kernel_is_named() {
    let folder = winter("missing");
    fs::remove_file(folder.join("Kernels/winter.bsp")).expect("it was there");
    let orbiter = Installation::new(&folder);
    let system = System::read(&orbiter, "Sol").expect("a system");
    let Err(error) = Almanac::read(&orbiter, &system) else {
        panic!("there is no kernel");
    };
    assert!(error.is_missing());
    assert!(
        error.path.ends_with("Kernels\\winter.bsp")
            || error.path.ends_with("Kernels/winter.bsp")
    );
}

#[test]
fn a_body_without_a_path_is_named() {
    let folder = winter("unknown");
    let file = folder.join("Config/Moon.cfg");
    let text = fs::read_to_string(&file).expect("it was there");
    fs::write(&file, text.replace("Body = MOON", "Body = PHOBOS")).expect("a file");
    let orbiter = Installation::new(&folder);
    let system = System::read(&orbiter, "Sol").expect("a system");
    let error = Almanac::read(&orbiter, &system)
        .err()
        .expect("nobody knows Phobos");
    assert_eq!(
        error.to_string(),
        "Config/Moon.cfg: no kernel knows this body"
    );
}

/// Reading a path twice gives the same, whatever was asked in between.
#[test]
fn the_order_of_the_questions_does_not_matter() {
    let (_, almanac) = read("order");
    let first = almanac.states_at(DATE);
    for day in [3.0, -20.0, 30.0, 400.0] {
        almanac.states_at(DATE + day);
    }
    assert_eq!(almanac.states_at(DATE), first);
}
