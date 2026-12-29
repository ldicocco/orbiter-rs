// harness: run
//! Appendix D: the numbers in the answers to the exercises of Chapter 1.

use orbiter_core::atmosphere::Exponential;
use orbiter_core::constants::STANDARD_GRAVITY;
use volume_3::simple::SimpleAir;

/// The drag area with which a mass falls with this speed, in m².
fn drag_area(mass: f64, gravity: f64, density: f64, speed: f64) -> f64 {
    2.0 * mass * gravity / (density * speed * speed)
}

// ANCHOR: titan
/// The time of a fall in which the drag equals the weight all the way, in seconds.
fn slow_fall(air: &Exponential, start: f64, heaviness: f64) -> f64 {
    const SLICE: f64 = 10.0;
    let slices = (0..(start / SLICE) as u32).map(|slice| f64::from(slice) * SLICE);
    slices
        .map(|altitude| {
            let density = air.at(altitude).density;
            SLICE / (2.0 * air.gravity * heaviness / density).sqrt()
        })
        .sum()
}
// ANCHOR_END: titan

fn main() {
    let air = |name| SimpleAir::of(name).expect("a world with air");
    let [earth, mars, titan, triton] = ["Earth", "Mars", "Titan", "Triton"].map(air);

    println!("Exercise 1");
    let left = earth.at(10e3).pressure / earth.pressure;
    let push = (earth.at(2e3).pressure - earth.at(10e3).pressure) * 0.25 * 0.35;
    println!("  {:.0} %, {push:.0} N", left * 100.0);

    println!("Exercise 2");
    let height = f64::powi(500.0, 2) / (2.0 * STANDARD_GRAVITY);
    println!("  {:.1} km", height / 1e3);

    println!("Exercise 3");
    for (name, air, mass) in [("Earth", earth, 100.0), ("Mars", mars, 900.0)] {
        let area = drag_area(mass, air.gravity, air.density, 5.0) / 1.5;
        let width = 2.0 * (area / std::f64::consts::PI).sqrt();
        println!("  {name:<6}{area:>6.0} m², a circle of {width:.0} m");
    }

    println!("Exercise 4");
    let density = 1e-4 / (130.0 * 110.0);
    println!(
        "  {density:.1e} kg/m³, {:.1} km",
        1e-4 / (density * 1.8) / 1e3
    );

    println!("Exercise 5");
    let density = triton.at(20e3).density;
    let pressure = 0.5 * density * f64::powi(1e3, 2);
    println!(
        "  {density:.2e} kg/m³, {pressure:.0} Pa, {:.0} N, {:.3} m/s²",
        pressure * 30.0,
        pressure * 30.0 / 1e4
    );

    println!("Exercise 6");
    let heaviness = 130.0 / 0.75;
    let speed = (2.0 * titan.gravity * heaviness / titan.density).sqrt();
    println!(
        "  {:.0} minutes, {speed:.1} m/s at the end",
        slow_fall(&titan, 39e3, heaviness) / 60.0
    );
}
