// harness: run
//! Appendix D: the numbers in the answers to the exercises of Chapter 3.

use orbiter_core::aerodynamics::{Profile, Section};
use orbiter_core::atmosphere::US_STANDARD_1976;
use orbiter_core::constants::STANDARD_GRAVITY;
use volume_3::wing::{WING, slowest};

/// The angle in degrees with the best glide ratio, and the ratio.
fn best_glide(profile: &Section) -> [f64; 2] {
    let angles = (0..200).map(|tenth| f64::from(tenth) / 10.0);
    let ratios = angles.map(|degrees| {
        let wing = profile.at(degrees.to_radians(), 0.3);
        [degrees, wing.lift / wing.drag]
    });
    ratios
        .max_by(|a, b| a[1].total_cmp(&b[1]))
        .expect("many angles")
}

fn main() {
    println!("Exercise 1");
    let pressure = 0.5 * 1.225 * f64::powi(100.0 / 3.6, 2);
    println!("  {pressure:.0} Pa, {:.1} N", pressure * 0.012);

    println!("Exercise 2");
    let [degrees, ratio] = best_glide(&WING.profile);
    for (name, ratio) in [
        ("Delta-glider", ratio),
        ("Shuttle", 4.5),
        ("airliner", 18.0),
    ] {
        println!("  {name:<13}{:>5.0} km", 10.0 * ratio);
    }

    println!("Exercise 3");
    let lift = WING.profile.at(degrees.to_radians(), 0.3).lift;
    let weight = 12e3 * STANDARD_GRAVITY;
    for km in [0.0, 5.0, 10.0] {
        let density = US_STANDARD_1976.at(km * 1e3).density;
        let speed = (2.0 * weight / (density * WING.area * lift)).sqrt();
        println!(
            "  {km:>4} km {speed:>6.0} m/s at {degrees:.1}°, sinks {:.0} m/s",
            speed / ratio
        );
    }

    println!("Exercise 5");
    // ANCHOR: sailplane
    let sailplane = Profile {
        table: vec![
            [-180.0, 0.0, 0.0],
            [-20.0, -0.5, 0.0],
            [-4.0, 0.0, 0.0],
            [10.0, 1.4, 0.0],
            [25.0, 0.5, 0.0],
            [180.0, 0.0, 0.0],
        ],
        least_drag: 0.01,
        broadside_drag: 0.4,
        aspect_ratio: 22.0,
        efficiency: 0.95,
        has_waves: true,
    };
    // ANCHOR_END: sailplane
    let [degrees, ratio] = best_glide(&sailplane.into());
    println!("  {ratio:.0} at {degrees:.1}°");

    println!("Exercise 6");
    for bank in [30.0, 60.0, 75.0] {
        let load = f64::to_radians(bank).cos().recip();
        let speed = slowest(15e3 * STANDARD_GRAVITY * load, 1.225);
        println!("  {bank}°: {load:.1} times the weight, {speed:.0} m/s");
    }
}
