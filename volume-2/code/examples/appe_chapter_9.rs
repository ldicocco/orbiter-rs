// harness: run
//! Appendix E: answers to the exercises of Chapter 9.

use orbiter_core::bodies::find;
use orbiter_core::camera::{Aperture, View, Viewfinder};
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::hud::{Glass, INKS, orbit};
use orbiter_core::sketch::{Mark, Sketch};

// ANCHOR: sun
/// Marks a direction with a square, if it is in front of the pilot.
fn mark_sun(sketch: &mut Sketch, finder: &Viewfinder, sun: DVec3) {
    /// Half the side of the square, in pixels.
    const HALF: f64 = 8.0;
    if let Some(place) = finder.direction(sun).map(DVec2::from) {
        let corners = [(-HALF, -HALF), (HALF, -HALF), (HALF, HALF), (-HALF, HALF)];
        sketch.outline(corners.map(|(x, y)| place + DVec2::new(x, y)));
    }
}
// ANCHOR_END: sun

fn main() {
    println!("Exercise 1");
    for field in [50.0_f64, 20.0, 90.0] {
        let depth = 360.0 / (field / 2.0).to_radians().tan();
        let places =
            [10.0_f64, 20.0, 60.0].map(|angle| depth * angle.to_radians().tan());
        let [ten, twenty, sixty] = places;
        println!(
            "{field:3.0}°: {depth:6.0} px   {ten:5.0} {twenty:5.0} {sixty:5.0} px"
        );
    }

    let earth = find("Earth").expect("a body");
    println!("\nExercise 2");
    for height in [10e3, 100e3, 400e3, 2000e3] {
        let dip = (earth.radius / (earth.radius + height)).acos().to_degrees();
        println!("{:5.0} km: {dip:4.1}°", height / 1e3);
    }

    println!("\nExercise 3");
    let height = 400e3;
    let speed = earth.circular_speed(height);
    let ground = std::f64::consts::TAU / 86_164.1 * (earth.radius + height);
    for degrees in [0.0, 51.6, 90.0] {
        let inclination = f64::to_radians(degrees);
        // To the east, and to the north.
        let over_ground = DVec2::new(
            speed * inclination.cos() - ground,
            speed * inclination.sin(),
        );
        let prograde = DVec2::from_angle(inclination);
        let angle = prograde.angle_to(over_ground).to_degrees();
        println!(
            "{degrees:4.1}°: GS {:4.0} m/s, {angle:3.1}° to the left",
            over_ground.length()
        );
    }

    println!("\nExercise 5");
    let motion = StateVector {
        position: DVec3::X * 6.771e6,
        velocity: DVec3::Z * 7_672.6,
    };
    let finder = Viewfinder {
        view: View {
            position: DVec3::ZERO,
            attitude: DQuat::IDENTITY,
        },
        aperture: Aperture::new(25_f64.to_radians()),
        size: [1280.0, 720.0],
    };
    let glass = Glass {
        finder,
        nose: DVec3::Z,
        ink: INKS[0],
    };
    let mut sketch = orbit(&glass, motion, "Earth");
    let before = sketch.marks().count();
    // ANCHOR: use_sun
    mark_sun(&mut sketch, &finder, DVec3::new(0.2, 0.1, 1.0));
    mark_sun(&mut sketch, &finder, DVec3::NEG_Z);
    // ANCHOR_END: use_sun
    for (_, mark) in sketch.marks().skip(before) {
        if let Mark::Line(corners) = mark {
            println!("a square at {:.0}", (corners[0] + corners[2]) / 2.0);
        }
    }
}
