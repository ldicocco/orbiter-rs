// harness: run
//! Chapter 10: a ship that is a text, and what the reader of such texts says about
//! mistakes.

use std::error::Error;

use orbiter_core::blueprint::Blueprint;
use orbiter_core::glam::DVec3;

/// The ship file of the template.
const CRICKET: &str =
    include_str!("../../../templates/cricket/add-on/Config/Vessels/Cricket.toml");

fn main() -> Result<(), Box<dyn Error>> {
    // ANCHOR: read
    let ship: Blueprint = CRICKET.parse()?;
    let design = ship.design;
    let fuel: f64 = design.tanks.iter().map(|tank| tank.capacity).sum();
    let mass = design.empty_mass + fuel;
    println!(
        "{mass} kg with full tanks, and the module {:?}",
        design.module
    );
    println!("\ngroup        push in N     torque in N·m");
    for (group, members) in &design.groups {
        let mut sum = [DVec3::ZERO; 2];
        for &number in members {
            let engine = &design.thrusters[number].engine;
            let force = engine.force(1.0, 0.0);
            sum[0] += force;
            sum[1] += engine.torque(force);
        }
        let [force, torque] = sum.map(|v| v.to_string());
        println!("{group:<12} {force:<13} {torque}");
    }
    // ANCHOR_END: read

    // ANCHOR: mistakes
    println!();
    for (right, wrong) in [
        ("mass = 900", "mass = 0"),
        ("size = 2", "siez = 2"),
        ("push = [0, 0, 1]", "push = [0, 0, 0]"),
        ("groups = [\"main\"]", "groups = [\"mian\"]"),
        ("number = 1\n", "number = 12\n"),
        ("capacity = 150", ""),
    ] {
        let text = CRICKET.replacen(right, wrong, 1);
        match text.parse::<Blueprint>() {
            Ok(_) => println!("`{wrong}` is a ship, too"),
            Err(flaw) => println!("{flaw}"),
        }
    }
    // ANCHOR_END: mistakes
    Ok(())
}
