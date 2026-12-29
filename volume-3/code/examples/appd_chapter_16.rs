// harness: run
//! Answers to the exercises of Volume 3, Chapter 16.

use std::f64::consts::E;

use orbiter_core::atmosphere::{Atmosphere, Daylight};
use orbiter_core::exhaust::{Plasma, Puffs, Trail, friction};
use orbiter_core::ships::{delta_glider, shuttle_pb};
use volume_3::path::density;

fn main() {
    let ship = delta_glider(false);
    let trail = ship.jets.iter().map(|jet| jet.puffs);
    let trail = trail.clone().find(|puffs| !puffs.glows).expect("a trail");

    println!("1. where the trail ends");
    // ANCHOR: ends
    let air = density(0.0);
    let formula = 7.2 * f64::ln(air / 1e-4);
    let kilometers = (0..100).find(|&high| density(f64::from(high) * 1e3) < 1e-4);
    // ANCHOR_END: ends
    println!(
        "   with 7.2 km for a factor of {E:.3}: {formula:.0} km, and in the table {} km",
        kilometers.unwrap_or_default()
    );

    println!("\n2. how far a puff flies");
    // ANCHOR: stops
    let [ship_speed, slowdown] = [200.0, trail.slowdown];
    let speed = ship_speed - trail.speed;
    let half = f64::ln(2.0) / slowdown;
    println!(
        "   {speed:.0} m/s / {slowdown:.0} per second = {:.0} m, half of it after {half:.2} s",
        speed / slowdown
    );
    // ANCHOR_END: stops

    println!("\n3. four thin puffs");
    // ANCHOR: layers
    for layers in [1, 4, 40] {
        let one = 1.0 - (1.0 - 0.7f64).powf(1.0 / f64::from(layers));
        let all = 1.0 - (1.0 - one).powi(layers);
        println!("   {layers:>2} of them, {one:.3} each: together {all:.2}");
    }
    // ANCHOR_END: layers
    let now = Trail::new(&trail, 200.0);
    println!(
        "   the trail at 200 m/s: {:.0} puffs over every place",
        trail.size / now.spacing
    );

    println!("\n4. how fast a ship must be to glow");
    let plasma = Plasma::default();
    for kilometers in [60, 70, 80, 90, 100] {
        // ANCHOR: speed
        let density = density(f64::from(kilometers) * 1e3);
        let speed = (2.0 * plasma.limit / 60.0 / density).cbrt();
        // ANCHOR_END: speed
        println!(
            "   {kilometers:>3} km: {speed:>6.0} m/s{}",
            if speed > 7.8e3 {
                ", faster than a satellite"
            } else {
                ""
            }
        );
    }

    println!("\n5. at Mars with 5.5 km/s");
    // ANCHOR: mars
    let mars = Atmosphere::by_name("MarsAtm2006").expect("the air of Mars");
    let daylight = Daylight::default();
    for kilometers in [90, 80, 70, 60, 50, 40, 30] {
        let high = f64::from(kilometers) * 1e3;
        let Some(air) = mars.at(high, [0.0; 2], &daylight) else {
            continue;
        };
        println!(
            "   {kilometers:>3} km: {:>8.1e} kg/m³{:>8.2} MW/m², glow {:.2}",
            air.density,
            friction(air.density, 5.5e3) / 1e6,
            plasma.strength(air.density, 5.5e3)
        );
    }
    // ANCHOR_END: mars

    println!("\n6. the ShuttlePB at 200 m/s");
    // ANCHOR: longer
    let smoke = shuttle_pb().jets[0].puffs;
    for life in [smoke.life, 3.0, 10.0, 30.0] {
        let trail = Trail::new(&Puffs { life, ..smoke }, 200.0);
        println!(
            "   {life:>4.0} s: {:>5.0} puffs, one every {:.1} m",
            trail.rate * life,
            trail.spacing
        );
    }
    // ANCHOR_END: longer
}
