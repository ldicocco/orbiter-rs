// harness: run last-digits=2-9
//! Chapter 7: two languages for the same orbit, close to the parabola and on it.

use orbiter_core::editing::Conic;
use orbiter_core::elements::Orbit;

/// The gravitational parameter of the Earth, in m³/s².
const MU: f64 = 3.986e14;
/// The distance of the lowest point, in meters.
const LOWEST: f64 = 6.771e6;

fn conic(eccentricity: f64) -> Conic {
    Conic {
        lowest: LOWEST,
        eccentricity,
        inclination: 0.5,
        node: 1.0,
        argument: 2.0,
        anomaly: 1.5,
    }
}

fn main() {
    println!(
        "            e  semi-major axis        error of a(1-e)     of the distance"
    );
    for e in [
        0.0,
        0.7,
        0.999,
        1.0 - 1e-6,
        1.0 - 1e-10,
        1.0,
        1.0 + 1e-6,
        2.0,
    ] {
        // ANCHOR: compare
        let Some(state) = conic(e).state(MU) else {
            continue;
        };
        let elements = Orbit::from_state(state, MU).elements;
        let with_axis = elements.semi_major_axis * (1.0 - elements.eccentricity);
        let with_distance = Conic::from_state(state, MU).lowest;
        // ANCHOR_END: compare
        let [one, other] = [with_axis, with_distance].map(|lowest| lowest - LOWEST);
        println!(
            "{e:13} {:16.6e} m {one:16.1e} m {other:16.1e} m",
            elements.semi_major_axis
        );
    }

    println!("\nThe speed at the lowest point:");
    for (name, e) in [("circle", 0.0), ("ellipse", 0.7), ("parabola", 1.0)] {
        let lowest = Conic {
            anomaly: 0.0,
            ..conic(e)
        };
        if let Some(state) = lowest.state(MU) {
            println!("  {name:9} {:9.1} m/s", state.velocity.length());
        }
    }

    println!("\nTwo heights, typed the wrong way round:");
    let ground = 6.371e6;
    let orbit = conic(0.0).between(ground + 35_786e3, ground + 250e3);
    println!("  lowest point  {:9.1} km", (orbit.lowest - ground) / 1e3);
    if let Some(highest) = orbit.highest() {
        println!("  highest point {:9.1} km", (highest - ground) / 1e3);
    }
    println!("  eccentricity  {:.6}", orbit.eccentricity);

    println!("\nOrbits that do not exist:");
    let beyond = Conic {
        anomaly: 2.2,
        ..conic(2.0)
    };
    let inside = Conic {
        lowest: -1.0,
        ..conic(0.5)
    };
    for (name, orbit) in [
        ("a hyperbola, behind its last direction", beyond),
        ("a lowest point below the center", inside),
    ] {
        println!("  {name}: {:?}", orbit.state(MU));
    }
}
