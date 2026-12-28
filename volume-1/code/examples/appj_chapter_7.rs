// harness: run
//! The numbers and the program for Volume 1, Appendix J, Chapter 7.
//!
//! Run with: `cargo run -p volume-1 --example appj_chapter_7`

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::fmt;

use orbiter_core::bodies::find;
use orbiter_core::constants::{ASTRONOMICAL_UNIT, MJD_J2000};
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::kepler::{eccentric_from_true, mean_from_eccentric};

/// Exercise 1: a satellite that stays over Siberia for most of the time.
fn molniya() {
    let earth = find("Earth").expect("in the catalogue");
    let period = earth.rotation / 2.0;
    let a = (earth.mu() * (period / TAU).powi(2)).cbrt();
    let lowest = earth.radius + 500e3;
    let e = 1.0 - lowest / a;
    let near = mean_from_eccentric(eccentric_from_true(FRAC_PI_2, e), e) / PI;
    println!("Exercise 1: a = {:.0} km, e = {e:.4}", a / 1e3);
    println!(
        "  highest altitude {:.0} km, {:.1} of {:.1} hours in the north",
        (a * (1.0 + e) - earth.radius) / 1e3,
        (1.0 - near) * period / 3600.0,
        period / 3600.0
    );
}

/// Exercise 2: the speeds of Halley's comet at the ends of its orbit.
fn halley() {
    let elements = Elements {
        semi_major_axis: 17.834 * ASTRONOMICAL_UNIT,
        eccentricity: 0.96714,
        ..Elements::default()
    };
    let orbit = Orbit::new(elements, find("Sun").expect("in it").mu());
    let [fast, slow] = [0.0, PI].map(|angle| {
        let state = orbit.state_at_true_anomaly(angle);
        (state.position.length(), state.velocity.length())
    });
    println!("Exercise 2: Halley's comet");
    println!(
        "  distances {:.1} : 1, speeds {:.1} : 1",
        slow.0 / fast.0,
        fast.1 / slow.1
    );
}

/// Exercise 3: a state that can be converted by hand.
fn by_hand() {
    let state = StateVector {
        position: DVec3::new(7000e3, 0.0, 0.0),
        velocity: DVec3::new(0.0, 0.0, 8000.0),
    };
    let orbit = Orbit::from_state(state, 3.986e14);
    println!("Exercise 3: {:#?}", orbit.elements);
}

// ANCHOR: line
/// The elements as a line of a scenario: lengths in meters, angles in degrees.
struct ScenarioLine {
    elements: Elements,
    epoch: f64,
}

impl fmt::Display for ScenarioLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Elements {
            semi_major_axis,
            eccentricity,
            inclination,
            node,
            periapsis,
            mean_longitude,
        } = self.elements;
        let [i, node, periapsis, longitude] =
            [inclination, node, periapsis, mean_longitude].map(f64::to_degrees);
        write!(
            f,
            "ELEMENTS {semi_major_axis:.1} {eccentricity:.5} {i:.5} {node:.5} \
             {periapsis:.5} {longitude:.5} {:.8}",
            self.epoch
        )
    }
}
// ANCHOR_END: line

fn main() {
    molniya();
    println!();
    halley();
    println!();
    by_hand();
    println!();
    println!("Exercise 5:");
    let elements = Elements {
        semi_major_axis: 6_795e3,
        eccentricity: 0.000_5,
        inclination: 51.64_f64.to_radians(),
        node: 120_f64.to_radians(),
        periapsis: 200_f64.to_radians(),
        mean_longitude: 230_f64.to_radians(),
    };
    println!(
        "  {}",
        ScenarioLine {
            elements,
            epoch: MJD_J2000
        }
    );
}
