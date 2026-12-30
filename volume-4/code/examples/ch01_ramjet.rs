// harness: run
//! Chapter 1: what a ramjet can do at a speed and an altitude, what limits it, and how
//! much longer its fuel lasts than that of a rocket.

use orbiter_core::atmosphere::US_STANDARD_1976;
use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::ramjet::{Cycle, Inflow, Limit};
use orbiter_core::ships::glider;
use orbiter_core::vessel::FlightModel;

// ANCHOR: at
/// The engine of the DG-S at a speed and an altitude in kilometers.
fn at(mach: f64, altitude: f64, throttle: f64) -> Cycle {
    let inflow = Inflow {
        air: US_STANDARD_1976.at(altitude * 1e3),
        mach,
        gamma: 1.4,
        gas_constant: 286.91,
    };
    glider::ramjet(FlightModel::Complex).run(&inflow, throttle)
}
// ANCHOR_END: at

/// What keeps it from doing more, in a word.
fn word(limit: Limit) -> &'static str {
    match limit {
        Limit::Vacuum => "no air",
        Limit::Slow => "too slow",
        Limit::Burner => "burner",
        Limit::Pump => "pump",
        Limit::Shocks => "shocks",
        Limit::Heat => "hot air",
    }
}

fn main() {
    println!("one ramjet 20 km high, at full throttle");
    println!("         air in");
    println!(
        "  Mach    front   swallowed   fuel     intake   burner    exit   thrust   limit"
    );
    for mach in [0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 7.5, 7.9, 9.0] {
        let cycle = at(mach, 20.0, 1.0);
        let [intake, burner, exit] = cycle.temperatures;
        // What a hole with the area of the intake, one square meter, meets on its way.
        let air = US_STANDARD_1976.at(20e3);
        let front = air.density * mach * US_STANDARD_1976.speed_of_sound(20e3);
        println!(
            "  {mach:>4.1}{front:>5.0} kg/s{:>7.0} kg/s{:>5.2} kg/s{intake:>6.0} K\
             {burner:>7.0} K{exit:>6.0} K{:>5.0} kN   {}",
            cycle.air,
            cycle.fuel,
            cycle.thrust / 1e3,
            word(cycle.limit)
        );
    }

    println!("\nthe thrust in kN, and what limits it");
    print!("   Mach");
    let altitudes = [10.0, 15.0, 20.0, 25.0, 30.0, 40.0];
    altitudes
        .iter()
        .for_each(|altitude| print!("{altitude:>8.0} km "));
    println!();
    for mach in 1..=8 {
        print!("  {mach:>5}");
        for altitude in altitudes {
            let cycle = at(f64::from(mach), altitude, 1.0);
            print!("{:>5.0} {:<5}", cycle.thrust / 1e3, word(cycle.limit));
        }
        println!();
    }

    println!("\nhow long a kilogram of fuel pushes with its own weight, 25 km high");
    println!("  Mach    full throttle   a tenth");
    for mach in 2..=7 {
        let [full, tenth] = [1.0, 0.1].map(|throttle| {
            let cycle = at(f64::from(mach), 25.0, throttle);
            cycle.thrust / (cycle.fuel * STANDARD_GRAVITY)
        });
        println!("  {mach:>4}{full:>14.0} s{tenth:>10.0} s");
    }
    println!("  the main engines{:>8.0} s", 40e3 / STANDARD_GRAVITY);
}
