// harness: run
//! Appendix J: answers to the exercises of Chapter 20.

use orbiter_core::bodies::find;
use orbiter_core::constants::ASTRONOMICAL_UNIT;

/// The distance to the next `f32`.
fn grid(value: f64) -> f64 {
    let value = value as f32;
    f64::from(value.next_up()) - f64::from(value)
}

/// The width of a pixel at a distance of one meter: 50 degrees on 1080 lines.
fn pixel() -> f64 {
    2.0 * 25.0_f64.to_radians().tan() / 1080.0
}

fn main() -> Result<(), &'static str> {
    println!("1. How far the grid is finer than");
    // ANCHOR: map
    for (name, step) in [
        ("a millimeter", 1e-3),
        ("a centimeter", 1e-2),
        ("a meter", 1.0),
    ] {
        // The grid gets wider at the powers of two.
        let powers = (0..64).map(|power| 2_f64.powi(power));
        let far = powers.take_while(|value| grid(value / 2.0) < step).last();
        println!("{name:<14}{:>10.1} km", far.unwrap_or(0.0) / 1e3);
    }
    // ANCHOR_END: map

    println!("\n2. A ship drifts by 5 cm per frame. How far has the picture moved it?");
    // ANCHOR: drift
    let radius = find("Earth").ok_or("not in the catalogue")?.radius;
    for (name, origin) in [
        ("the Sun", ASTRONOMICAL_UNIT),
        ("the center of the Earth", radius + 400e3),
    ] {
        let eye = origin as f32;
        let ways = (0..12).map(|frame| (origin + 0.05 * f64::from(frame)) as f32 - eye);
        let ways: Vec<_> = ways.map(|way| format!("{way:.1}")).collect();
        println!("origin in {name}: {}", ways.join(" "));
    }
    // ANCHOR_END: drift

    println!("\n4. The next depth behind 10 km");
    // ANCHOR: near
    for near in [0.01, 0.1, 1.0] {
        let distance = 1e4;
        let usual = (1.0 - near / distance) as f32;
        let usual = near / (1.0 - f64::from(usual.next_up())) - distance;
        let reversed = (near / distance) as f32;
        let reversed = near / f64::from(reversed.next_down()) - distance;
        println!(
            "near plane {near:>4} m: usual {usual:>9.3} m, reversed {reversed:.5} m"
        );
    }
    // ANCHOR_END: near

    println!("\n5. The height from which the ground of a globe looks quiet");
    // ANCHOR: globe
    for name in ["Moon", "Earth", "Jupiter", "Sun"] {
        let body = find(name).ok_or("not in the catalogue")?;
        let grid = grid(body.radius);
        println!(
            "{name:<9}grid {grid:>5.2} m, {:>7.1} km",
            grid / 2.0 / pixel() / 1e3
        );
    }
    // ANCHOR_END: globe
    Ok(())
}
