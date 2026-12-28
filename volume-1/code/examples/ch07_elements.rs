// harness: run last-digits=4-9
//! From a state to six numbers and back.
//!
//! Run with: `cargo run -p volume-1 --example ch07_elements`

use orbiter_core::bodies::find;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;

// ANCHOR: station
/// An orbit like that of the ISS, in the frame of the equator.
fn station() -> Elements {
    Elements {
        semi_major_axis: 6_795e3,
        eccentricity: 0.000_5,
        inclination: 51.64_f64.to_radians(),
        node: 120_f64.to_radians(),
        periapsis: 200_f64.to_radians(),
        mean_longitude: 230_f64.to_radians(),
    }
}
// ANCHOR_END: station

fn there_and_back(mu: f64) {
    let orbit = Orbit::new(station(), mu);
    let state = orbit.state_at(0.0);
    let back = Orbit::from_state(state, mu);
    println!("position   {:.3} m", state.position);
    println!("velocity   {:.6} m/s", state.velocity);
    println!(
        "                      elements             from the state      difference"
    );
    let degrees = f64::to_degrees;
    let (ours, theirs) = (orbit.elements, back.elements);
    for (name, given, found) in [
        (
            "a, km",
            ours.semi_major_axis / 1e3,
            theirs.semi_major_axis / 1e3,
        ),
        ("e", ours.eccentricity, theirs.eccentricity),
        ("i", degrees(ours.inclination), degrees(theirs.inclination)),
        ("Ω", degrees(ours.node), degrees(theirs.node)),
        ("ϖ", degrees(ours.periapsis), degrees(theirs.periapsis)),
        (
            "L",
            degrees(ours.mean_longitude),
            degrees(theirs.mean_longitude),
        ),
    ] {
        println!(
            "  {name:<6} {given:>21.12} {found:>26.12} {:>15.0e}",
            (found - given).abs()
        );
    }
}

/// What a push of 1 m/s does, forward, away from the planet, and out of the plane.
fn pushes(mu: f64) {
    let orbit = Orbit::new(station(), mu);
    let state = orbit.state_at(0.0);
    let forward = state.velocity.normalize();
    let up = state.position.normalize();
    let north = state.angular_momentum().normalize();
    println!("After a push of 1 m/s     Δa, km    lowest, km   highest, km         Δi");
    for (name, direction) in [("forward", forward), ("up", up), ("sideways", north)] {
        let pushed = StateVector {
            velocity: state.velocity + direction,
            ..state
        };
        let after = Orbit::from_state(pushed, mu);
        let highest = |orbit: Orbit| orbit.apoapsis_distance().expect("closed");
        println!(
            "  {name:<20} {:>9.3} {:>13.3} {:>13.3} {:>9.5}°",
            (after.elements.semi_major_axis - orbit.elements.semi_major_axis) / 1e3,
            (after.periapsis_distance() - orbit.periapsis_distance()) / 1e3,
            (highest(after) - highest(orbit)) / 1e3,
            (after.elements.inclination - orbit.elements.inclination).to_degrees(),
        );
    }
}

/// Which angles mean something when an orbit is almost a circle.
fn almost_a_circle(mu: f64) {
    println!("The same small push of 1 cm/s, on rounder and rounder orbits");
    println!("         e          Δϖ         ΔM         ΔL");
    for eccentricity in [1e-2, 1e-4, 1e-6] {
        let elements = Elements {
            eccentricity,
            ..station()
        };
        let state = Orbit::new(elements, mu).state_at(0.0);
        let pushed = StateVector {
            velocity: state.velocity + 0.01 * state.position.normalize(),
            ..state
        };
        let after = Orbit::from_state(pushed, mu).elements;
        let change = |new: f64, old: f64| {
            ((new - old).to_degrees() + 180.0).rem_euclid(360.0) - 180.0
        };
        println!(
            "  {eccentricity:>8.0e} {:>10.4}° {:>9.4}° {:>9.4}°",
            change(after.periapsis, elements.periapsis),
            change(
                after.mean_longitude - after.periapsis,
                elements.mean_longitude - elements.periapsis
            ),
            change(after.mean_longitude, elements.mean_longitude),
        );
    }
}

/// A small inclination, from the arc cosine of the original and from our arc tangent.
fn small_angles(mu: f64) {
    println!("A small inclination, in degrees");
    println!("       given         arc cosine        arc tangent");
    for inclination in [1.0, 1e-2, 1e-4, 1e-6] {
        let elements = Elements {
            inclination: f64::to_radians(inclination),
            ..station()
        };
        let state = Orbit::new(elements, mu).state_at(0.0);
        let momentum: DVec3 = state.angular_momentum();
        let cosine = (momentum.y / momentum.length()).acos();
        let ours = Orbit::from_state(state, mu).elements.inclination;
        println!(
            "  {inclination:>10} {:>18.14} {:>18.14}",
            cosine.to_degrees(),
            ours.to_degrees()
        );
    }
}

fn main() {
    let mu = find("Earth").expect("in the catalogue").mu();
    there_and_back(mu);
    println!();
    pushes(mu);
    println!();
    almost_a_circle(mu);
    println!();
    small_angles(mu);
}
