// harness: run
//! The table of circular orbits of Appendix E.
//!
//! Run with: `cargo run -p volume-1 --example appe_circular`

use orbiter_core::bodies::find;

fn main() {
    let tables = [
        (
            "Earth",
            vec![
                200.0, 300.0, 400.0, 600.0, 1_000.0, 2_000.0, 20_200.0, 35_793.0,
            ],
        ),
        ("Moon", vec![15.0, 50.0, 100.0, 500.0, 2_000.0]),
        ("Mars", vec![200.0, 300.0, 500.0, 6_000.0, 17_038.0]),
    ];
    for (name, altitudes) in tables {
        let body = find(name).expect("a body of the catalogue");
        println!(
            "{name:<8} altitude     speed    escape    period  degrees per minute"
        );
        for altitude in altitudes {
            let meters = altitude * 1e3;
            let speed = body.circular_speed(meters);
            let minutes = body.circular_period(meters) / 60.0;
            println!(
                "{altitude:>14.0} km {speed:>5.0} m/s {:>5.0} m/s {:>7.1} min {:>9.3}",
                speed * std::f64::consts::SQRT_2,
                minutes,
                360.0 / minutes,
            );
        }
        println!();
    }
}
