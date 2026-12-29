// harness: run data
//! Appendix D: the numbers in the answers to the exercises of Chapter 4.

use std::f64::consts::{PI, SQRT_2, TAU};

use orbiter_core::atmosphere::US_STANDARD_1976;
use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::ships::delta_glider;
use orbiter_core::vessel::{Device, Group};
use orbiter_sim::animations::{Turn, operate};
use volume_3::flight::{Failure, Start};

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("Exercise 1");
    for (name, speed) in [("sailplane", 25.0), ("airliner", 250.0)] {
        let period = SQRT_2 * PI * speed / STANDARD_GRAVITY;
        println!("  {name:<10}{period:>5.0} s");
    }

    println!("Exercise 2");
    let glider = delta_glider(false);
    let frame = &glider.airframe;
    let tail = |span: f64, area: f64| {
        let pressure = 0.5 * 0.7364 * 200.0 * 200.0;
        pressure * area * 1.7 * span / 1e3
    };
    let [elevator, _, aileron, ..] = &frame.surfaces[..] else {
        return Err("five surfaces".into());
    };
    println!(
        "  elevator {:.0} kN m, both ailerons {:.0} kN m",
        tail(elevator.place.z.abs(), elevator.area),
        2.0 * tail(aileron.place.x.abs(), aileron.area)
    );

    println!("Exercise 3");
    // ANCHOR: brakes
    for (name, device) in [("clean", None), ("air brakes", Some(Device::AirBrake))] {
        let start = Start {
            notes: "TRIM 1",
            attack: 1.9,
            speed: 217.0,
            ..Start::default()
        };
        let mut flight = start.begin(&orbiter)?;
        if let Some(device) = device {
            for _ in 0..2 {
                let world = flight.app.world_mut();
                operate(world, flight.ship, device, Turn::Open);
            }
        }
        flight.wait(60.0, 0.1);
        let around = flight.around();
        // ANCHOR_END: brakes
        println!(
            "  {name:<11}{:>5.0} m, {:.0} m/s, {:+.0} m/s upward",
            around.altitude,
            around.speed(),
            around.velocity.y
        );
    }

    println!("Exercise 4");
    let rate = TAU / 3.23;
    println!("  {:.1} s", f64::acosh(60.0) / rate);

    println!("Exercise 5");
    // ANCHOR: equal
    let groups = &glider.groups;
    let pitch = groups.iter().find(|(group, _)| *group == Group::PitchUp);
    let (_, members) = pitch.ok_or("thrusters for the pitch")?;
    let engines = members
        .iter()
        .map(|&member| glider.thrusters[member].engine);
    let torque: DVec3 = engines
        .map(|engine| engine.torque(engine.force(1.0, 0.0)))
        .sum();
    let pressure =
        torque.x.abs() / (elevator.area * elevator.lift * elevator.place.z.abs());
    // ANCHOR_END: equal
    println!(
        "  {:.1} kN m, the same at {pressure:.0} Pa",
        torque.x.abs() / 1e3
    );
    for speed in [200.0, 1000.0, 3000.0, 7500.0] {
        let density = 2.0 * pressure / (speed * speed);
        let above = (0..860).map(|step| f64::from(step) * 100.0);
        let mut thin =
            above.filter(|&altitude| US_STANDARD_1976.at(altitude).density < density);
        let altitude = thin.next().ok_or("an altitude")?;
        println!("  {speed:>5} m/s: {:>5.1} km", altitude / 1e3);
    }
    Ok(())
}
