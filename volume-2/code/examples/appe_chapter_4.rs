// harness: run
//! Appendix E: the numbers in the answers to the exercises of Chapter 4.

use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::engine::{burn_time, gain, propellant};

fn main() {
    println!("Exercise 1");
    let halves = [gain(5e4, 1250.0, 875.0), gain(5e4, 875.0, 500.0)];
    println!("  {:.0} m/s, then {:.0} m/s", halves[0], halves[1]);

    println!("Exercise 2");
    // ANCHOR: stages
    // A stage with this mass has nine tenths of propellant.
    let stage = |total: f64, stage: f64| gain(4400.0, total, total - 0.9 * stage);
    let one = stage(100.0, 99.0);
    let two = [stage(100.0, 89.0), stage(11.0, 10.0)];
    // ANCHOR_END: stages
    println!("  one stage {one:.0} m/s");
    println!(
        "  two stages {:.0} + {:.0} = {:.0} m/s",
        two[0],
        two[1],
        two[0] + two[1]
    );

    println!("Exercise 3");
    let exhaust = 316.0 * STANDARD_GRAVITY;
    let needed = propellant(exhaust, 91_000.0, 90.0);
    let time = burn_time(2.0 * 26_700.0, exhaust, 91_000.0, 90.0);
    println!("  {needed:.0} kg in {time:.0} s");

    println!("Exercise 4");
    for (place, gravity) in [("Moon", 1.62), ("Earth", 9.81)] {
        // The thrust shrinks with the weight, so the mass falls exponentially.
        let used = propellant(4e4, 24_500.0, gravity * 60.0);
        println!("  {place:<6}{used:>4.0} kg, {:.0} m/s", gravity * 60.0);
    }

    println!("Exercise 5");
    let accelerations = [1250.0, 500.0].map(|mass| 3e4 / mass);
    println!("  {:.0} m/s", (accelerations[1] - accelerations[0]) / 2.0);
}
