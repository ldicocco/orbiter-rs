// harness: run
//! Chapter 6: what a stick and a lever mean for the pilot.

use orbiter_core::stick::{ThrottleLever, without_middle};

fn main() {
    // ANCHOR: way
    println!("  way   nothing   cut off   zone of 0.25");
    for percent in [0, 10, 25, 26, 30, 50, 75, 100] {
        let way = f64::from(percent) / 100.0;
        // What happens if one only ignores small numbers.
        let cut = if way < 0.25 { 0.0 } else { way };
        println!(
            "{way:>5.2} {:>9.2} {cut:>9.2} {:>14.2}",
            without_middle(way, 0.0),
            without_middle(way, 0.25)
        );
    }
    // ANCHOR_END: way

    // ANCHOR: lever
    println!("\nthe lever stands at 80 % when the flight begins");
    for waits in [false, true] {
        let mut lever = ThrottleLever::new(waits);
        let places = [0.8, 0.8, 0.85, 0.5, 0.5, 0.0];
        let engines = places.map(|place| match lever.follow(place) {
            Some(level) => format!("{level:.2}"),
            None => "-".to_owned(),
        });
        println!("  waits: {waits:<5}  engines: {}", engines.join("  "));
    }
    // ANCHOR_END: lever
}
