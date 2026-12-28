// harness: run
//! The tables of Appendix B: the bodies of the catalogue and what follows from their
//! masses, radii and orbits.
//!
//! Run with: `cargo run -p volume-1 --example appb_bodies`

use std::f64::consts::TAU;

use orbiter_core::bodies::{BODIES, find};
use orbiter_core::constants::{ASTRONOMICAL_UNIT, DAY};

fn main() {
    println!("            Mass       Mu          Radius  Gravity Escape  Rotation");
    println!("            kg         m³/s²       km      m/s²    km/s    hours");
    for body in BODIES {
        // The Sun's file has no period of rotation.
        let rotation = match body.rotation {
            0.0 => "-".to_owned(),
            seconds => format!("{:.3}", seconds / 3600.0),
        };
        println!(
            "{:<10}  {:.4e}  {:.5e}  {:>7.1} {:>6.2} {:>7.2} {:>10}",
            body.name,
            body.mass,
            body.mu(),
            body.radius / 1e3,
            body.surface_gravity(),
            body.escape_speed() / 1e3,
            rotation,
        );
    }

    println!();
    println!(
        "            Around    Semi-major axis     Eccentricity  Period    Influence"
    );
    println!(
        "                      10⁶ km    AU                      days      10⁶ km"
    );
    for body in BODIES {
        let Some(orbit) = body.orbit else { continue };
        let center = find(orbit.around).expect("a center in the catalogue");
        let influence = body.sphere_of_influence(center).expect("its own center");
        let axis = orbit.semi_major_axis;
        // Kepler's third law, with both masses.
        let period = TAU * (axis.powi(3) / (center.mu() + body.mu())).sqrt();
        println!(
            "{:<10}  {:<8} {:>9.4} {:>9.5}  {:>8.4}  {:>11.3}  {:>8.4}",
            body.name,
            center.name,
            axis / 1e9,
            axis / ASTRONOMICAL_UNIT,
            orbit.eccentricity,
            period / DAY,
            influence / 1e9,
        );
    }
}
