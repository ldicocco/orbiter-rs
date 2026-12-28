// harness: run
//! The tables of Appendix B: the air of the Earth, Mars and Venus, and the simple
//! atmospheres of Orbiter's planet files.
//!
//! Run with: `cargo run -p volume-3 --example appb_atmospheres`

use orbiter_core::bodies::find;
use volume_3::atmosphere::{
    Exponential, HIGH_ATMOSPHERE, HighAir, Layered, MARS_2006, US_STANDARD_1976,
    VENUS_2006,
};

fn main() {
    let earth = [
        0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 11.0, 12.0, 15.0, 20.0, 25.0,
        30.0, 35.0, 40.0, 45.0, 50.0, 60.0, 70.0, 80.0, 86.0,
    ];
    layered(
        "Earth, US Standard Atmosphere 1976",
        &US_STANDARD_1976,
        &earth,
    );
    high();
    let mars = [
        -8.0, 0.0, 2.0, 5.0, 10.0, 15.0, 20.0, 30.0, 40.0, 50.0, 70.0, 100.0,
    ];
    layered("Mars, as in Orbiter", &MARS_2006, &mars);
    let venus = [
        0.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 120.0, 150.0,
    ];
    layered("Venus, module VenusAtm2006", &VENUS_2006, &venus);
    simple();
}

fn layered(title: &str, atmosphere: &Layered, altitudes: &[f64]) {
    println!("{title}");
    println!("altitude  temperature  pressure    density     sound");
    println!("      km            K        Pa      kg/m³       m/s");
    for km in altitudes {
        let air = atmosphere.at(km * 1e3);
        println!(
            "{km:>8} {:>12.2} {:>9.3e} {:>10.3e} {:>9.1}",
            air.temperature,
            air.pressure,
            air.density,
            atmosphere.speed_of_sound(km * 1e3),
        );
    }
    println!();
}

/// The high air, and how fast it brings down a station like the ISS.
fn high() {
    /// Drag coefficient times area over mass, in m²/kg.
    const AREA_PER_MASS: f64 = 2.2 * 1_000.0 / 420_000.0;
    let earth = find("Earth").expect("a body of the catalogue");
    println!("Earth, above 100 km, in kg/m³ (J71G); the ISS would sink, in m per day");
    println!("altitude     night       day     quiet    active      night      day");
    for row in &HIGH_ATMOSPHERE {
        let HighAir {
            altitude_km,
            night,
            day,
            quiet,
            active,
        } = *row;
        let momentum = (earth.mu() * (earth.radius + altitude_km * 1e3)).sqrt();
        let sinks = |density: f64| match density * momentum * AREA_PER_MASS * 86_400.0 {
            meters if meters > 1e4 => format!("{:>9}", "falls"),
            meters => format!("{meters:>9.2}"),
        };
        println!(
            "{altitude_km:>8} {night:>9.2e} {day:>9.2e} {quiet:>9.2e} {active:>9.2e}  {} {}",
            sinks(night),
            sinks(day),
        );
    }
    println!();
}

/// `AtmPressure0`, `AtmDensity0`, `AtmGasConstant`, `AtmGamma`, `AtmAltLimit` of the
/// classic configuration files.
const SIMPLE: [(&str, [f64; 5]); 10] = [
    ("Venus", [9.2e6, 65.0, 188.92, 1.2857, 600e3]),
    ("Mars", [610.0, 0.02, 188.92, 1.2941, 280e3]),
    ("Jupiter", [2.014e6, 1.3293, 194.92, 1.3333, 3_200e3]),
    ("Saturn", [7.54e5, 0.7293, 174.92, 1.3333, 2_900e3]),
    ("Uranus", [4.54e5, 0.5293, 194.92, 1.3333, 2_600e3]),
    ("Neptune", [4.14e5, 0.5093, 144.92, 1.3333, 1_800e3]),
    ("Io", [1e-4, 1e-4, 1.92, 0.3333, 20e3]),
    ("Titan", [1.46e5, 6.131, 285.92, 1.3941, 600e3]),
    ("Triton", [1.45, 1e-4, 297.0, 1.4, 20e3]),
    ("Earth", [101_325.0, 1.293, 286.91, 1.4, 200e3]),
];

fn simple() {
    println!("Simple atmospheres of the planet files, at the mean radius");
    println!("          pressure   density  gravity  scale height    limit   sound");
    println!("                Pa     kg/m³     m/s²            km       km     m/s");
    for (name, [pressure, density, gas_constant, gamma, limit]) in SIMPLE {
        let gravity = find(name)
            .expect("a body of the catalogue")
            .surface_gravity();
        let air = Exponential {
            pressure,
            density,
            gravity,
        };
        println!(
            "{name:<8} {pressure:>9.3e} {density:>9.3e} {gravity:>8.2} {:>13.3} {:>8.0} {:>7.0}",
            air.scale_height() / 1e3,
            limit / 1e3,
            (gamma * gas_constant * Exponential::TEMPERATURE).sqrt(),
        );
    }
}
