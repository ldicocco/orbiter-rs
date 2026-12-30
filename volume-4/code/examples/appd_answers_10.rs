// harness: run
//! Answers to the exercises of Volume 4, Chapter 10.

use std::error::Error;
use std::f64::consts::{PI, TAU};

use orbiter_core::blueprint::Blueprint;
use orbiter_core::constants::{ASTRONOMICAL_UNIT, DAY, STANDARD_GRAVITY};
use orbiter_core::glam::DVec3;
use orbiter_core::radiation::{momentum_flux, on_mirror};
use orbiter_core::vessel::Group;

const CRICKET: &str =
    include_str!("../../../templates/cricket/add-on/Config/Vessels/Cricket.toml");

fn wheels() {
    println!("1. a wheel that turns twice in a minute");
    let rate: f64 = 2.0 * TAU / 60.0;
    for (name, gravity) in [("Earth", STANDARD_GRAVITY), ("Mars", 3.72), ("Moon", 1.62)]
    {
        let radius = gravity / rate.powi(2);
        // The head of somebody who stands on the rim is nearer to the center.
        let less = 1.8 / radius;
        println!(
            "{name:>8}: {radius:5.1} m, {:4.1} % less at the head",
            less * 100.0
        );
    }
}

// ANCHOR: best
/// The place of the largest value between two numbers, for a function with one hill there.
fn summit([mut low, mut high]: [f64; 2], height: impl Fn(f64) -> f64) -> f64 {
    while high - low > 1e-9 {
        let third = (high - low) / 3.0;
        let [left, right] = [low + third, high - third];
        if height(left) < height(right) {
            low = left;
        } else {
            high = right;
        }
    }
    (low + high) / 2.0
}
// ANCHOR_END: best

fn tilts() {
    println!("2. the best tilt of a sail");
    let push = |tilt: f64| {
        let normal = DVec3::new(tilt.sin(), 0.0, tilt.cos());
        on_mirror(DVec3::Z, normal, 0.5)
    };
    for (name, best) in [
        ("ours", summit([0.0, PI / 2.0], |tilt| push(tilt).x)),
        (
            "original",
            summit([0.0, PI / 2.0], |tilt| tilt.cos() * tilt.sin()),
        ),
    ] {
        println!(
            "{name:>8}: {:.2}°, where ours has {:.3} to the side",
            best.to_degrees(),
            push(best).x
        );
    }
}

// ANCHOR: jet
/// How strongly air pushes a ship when it streams out through a hole, for a pressure
/// outside. Both pressures are parts of that inside, and so is the push for each square
/// meter.
fn jet(outside: f64) -> f64 {
    /// The ratio of the heat capacities of air.
    const GAMMA: f64 = 1.4;
    if outside >= 1.0 {
        return 0.0;
    }
    // In the hole air cannot be faster than sound, and then its pressure is this part.
    let limit = (2.0 / (GAMMA + 1.0)).powf(GAMMA / (GAMMA - 1.0));
    let hole = outside.max(limit);
    let cooling = hole.powf((GAMMA - 1.0) / GAMMA);
    // Density times the square of the speed, and what is left of the pressure.
    let stream = 2.0 * GAMMA / (GAMMA - 1.0) * hole.powf(1.0 / GAMMA) * (1.0 - cooling);
    stream + hole - outside
}
// ANCHOR_END: jet

fn hatches() {
    println!("3. the hatch in air");
    for outside in [0.0, 0.3, 0.5, 0.6, 0.8, 0.95, 1.0] {
        println!("{outside:8.2} outside: {:.3}", jet(outside));
    }
}

fn ikaros() {
    println!("4. IKAROS");
    const MASS: f64 = 310.0;
    const MEASURED: f64 = 1.12e-3;
    let light = momentum_flux(DVec3::Z * ASTRONOMICAL_UNIT);
    let mirror = on_mirror(light, DVec3::Z, 14.0 * 14.0).z;
    println!("  a mirror near the Earth: {:.2} mN", mirror * 1e3);
    println!("  measured: {:.0} % of it", MEASURED / mirror * 100.0);
    let days = 400.0 / (MEASURED / MASS) / DAY;
    println!("  400 m/s need {days:.0} days");
}

fn lander() -> Result<(), Box<dyn Error>> {
    println!("5. a Cricket for the Moon");
    // ANCHOR: lander
    let engine = r#"
[[engine]]
groups = ["hover"]
at = [0, -1, 0]
push = [0, 1, 0]
thrust = 3400
flames = [{ length = 3, width = 0.3 }]
"#;
    let design = format!("{CRICKET}{engine}").parse::<Blueprint>()?.design;
    // ANCHOR_END: lander
    let hovers = design
        .groups
        .iter()
        .filter(|(group, _)| *group == Group::Hover);
    let thrust: f64 = hovers
        .flat_map(|(_, members)| members)
        .map(|&number| design.thrusters[number].engine.force(1.0, 0.0).y)
        .sum();
    let fuel: f64 = design.tanks.iter().map(|tank| tank.capacity).sum();
    let weight = (design.empty_mass + fuel) * 1.62;
    println!("  thrust {thrust:.0} N, weight {weight:.0} N");
    println!("  it hovers at {:.0} %", weight / thrust * 100.0);
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    wheels();
    tilts();
    hatches();
    ikaros();
    lander()
}
