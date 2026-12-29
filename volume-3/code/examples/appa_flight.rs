// harness: run
//! The tables of Appendix A: slow flight, gliding, entry and the direction of a launch.
//!
//! Run with: `cargo run -p volume-3 --example appa_flight`

use std::f64::consts::E;

use orbiter_core::atmosphere::{MARS_2006, US_STANDARD_1976, VENUS_2006};
use orbiter_core::bodies::{Body, find};
use volume_3::simple::SimpleAir;
use volume_3::wing::{delta_glider, slowest};

fn main() {
    slow_flight();
    gliding();
    entry();
    launch();
}

fn body(name: &str) -> &'static Body {
    find(name).expect("a body of the catalogue")
}

fn slow_flight() {
    const MASS: f64 = 15_000.0;
    println!("Delta-glider of 15 tonnes at the mean radius: lift equals weight at");
    println!("             density    15 degrees    20 degrees");
    let titan = SimpleAir::of("Titan").expect("a world with air");
    let places = [
        ("Earth", US_STANDARD_1976.at(0.0)),
        ("Mars", MARS_2006.at(0.0)),
        ("Venus", VENUS_2006.at(0.0)),
        ("Titan", titan.at(0.0)),
    ];
    for (name, air) in places {
        let weight = MASS * body(name).surface_gravity();
        let slowest = slowest(weight, air.density);
        // The lift is proportional to the square of the speed.
        let part = delta_glider(20f64.to_radians(), 0.0).lift
            / delta_glider(15f64.to_radians(), 0.0).lift;
        let normal = slowest * part.sqrt();
        println!(
            "{name:<8} {:>7.3} kg/m³ {normal:>8.1} m/s {slowest:>9.1} m/s",
            air.density
        );
    }
    println!();
}

fn gliding() {
    println!("Delta-glider: the angle of attack for the longest glide");
    println!("  Mach     angle    lift / drag    glide angle");
    for mach in [0.3, 0.8, 1.05, 1.5, 3.0, 6.0, 20.0] {
        let ratio = |tenths: u32| {
            let wing = delta_glider((f64::from(tenths) / 10.0).to_radians(), mach);
            (tenths, wing.lift / wing.drag)
        };
        let best = (0..250).map(ratio).max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((tenths, ratio)) = best {
            println!(
                "{mach:>6.2} {:>8.1}° {ratio:>13.2} {:>13.1}°",
                f64::from(tenths) / 10.0,
                ratio.recip().atan().to_degrees(),
            );
        }
    }
    println!();
}

/// The largest deceleration of a capsule without lift, after Allen and Eggers.
fn entry() {
    println!("Entry without lift: largest deceleration, in units of 9.81 m/s²");
    println!("                              2°      5°     10°     30°     90°");
    let cases = [
        ("Earth, from low orbit", 7_800.0, 7_100.0),
        ("Earth, from the Moon", 11_000.0, 7_100.0),
        ("Mars, from low orbit", 3_500.0, 8_400.0),
        ("Mars, from the Earth", 6_000.0, 8_400.0),
    ];
    for (name, speed, scale_height) in cases {
        print!("{name:<24}");
        for degrees in [2f64, 5.0, 10.0, 30.0, 90.0] {
            let sine = degrees.to_radians().sin();
            let peak = f64::powi(speed, 2) * sine / (2.0 * E * scale_height);
            print!("{:>8.1}", peak / 9.806_65);
        }
        println!();
    }
    println!();
}

fn launch() {
    const ORBIT_SPEED: f64 = 7_790.0;
    let earth = body("Earth");
    println!(
        "Launch to 200 km, northward branch: heading over the ground, gain in speed"
    );
    println!(
        "                    latitude    orbit at 28.6°          51.6°          90.0°"
    );
    let sites = [
        ("Kourou", 5.24),
        ("Cape Canaveral", 28.58),
        ("Baikonur", 45.96),
    ];
    for (name, latitude) in sites {
        let latitude = f64::to_radians(latitude);
        let turn =
            std::f64::consts::TAU / earth.rotation * earth.radius * latitude.cos();
        print!("{name:<16} {:>10.2}°", latitude.to_degrees());
        for inclination in [28.6f64, 51.6, 90.0] {
            let sine = inclination.to_radians().cos() / latitude.cos();
            if sine > 1.0 {
                print!("{:>15}", "–");
                continue;
            }
            let azimuth = sine.asin();
            let east = ORBIT_SPEED * azimuth.sin() - turn;
            let north = ORBIT_SPEED * azimuth.cos();
            print!(
                "{:>9.1}°{:>5.0}",
                east.atan2(north).to_degrees(),
                ORBIT_SPEED - east.hypot(north)
            );
        }
        println!();
    }
}
