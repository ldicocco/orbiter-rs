// harness: run
//! Answers to the exercises of Volume 4, Chapter 3.

use orbiter_core::glam::DVec3;
use orbiter_core::panel::{Area, Ray};
use orbiter_sim::panels::Act;
use orbiter_sim::panels::cockpit::room;

/// The pixels for one radian, near the middle of a window with 900 lines.
fn pixels_for_a_radian(field: f64) -> f64 {
    450.0 / (field.to_radians() / 2.0).tan()
}

fn middle(area: &Area) -> DVec3 {
    area.corner + 0.5 * (area.right + area.down)
}

// ANCHOR: ball
/// Whether a ray passes a center within a radius. The center has to be ahead.
fn meets_ball(ray: Ray, center: DVec3, radius: f64) -> bool {
    let way = ray.way.normalize();
    let to_center = center - ray.from;
    to_center.dot(way) > 0.0 && to_center.cross(way).length() <= radius
}
// ANCHOR_END: ball

fn main() {
    println!("1. a knob of 2 cm");
    for field in [60.0, 20.0] {
        let pixels = 0.02 / 0.53 * pixels_for_a_radian(field);
        println!("   {pixels:.0} pixels with a field of view of {field:.0}°");
    }

    println!("\n2. where a mark leaves the glass");
    for degrees in [0.0_f64, 10.0] {
        let shift = 0.308 * degrees.to_radians().tan();
        println!(
            "   {degrees:>2}° to the right: {:.1} cm",
            100.0 * (0.075 + shift)
        );
    }

    println!("\n3. a step of a tenth of a millimeter");
    // ANCHOR: step
    let mut power = 1.0_f64;
    while power.next_up() - power < 1e-4 {
        power *= 2.0;
    }
    // ANCHOR_END: step
    println!("   from {power:.3e} m on, {:.1} au", power / 1.496e11);

    println!("\n4. a handle of 20 cm and 50°");
    let angle = 50_f64.to_radians();
    println!("   along the arc {:.1} cm", 20.0 * angle);
    println!("   along the chord {:.1} cm", 40.0 * (angle / 2.0).sin());

    let room = room(true);
    println!("\n5. places within 60° from straight ahead");
    // ANCHOR: seats
    let touched = room.console.elements.iter().flat_map(|e| &e.touch);
    let middles: Vec<_> = touched.map(|(area, _)| middle(area)).collect();
    for (seat, chair) in room.chairs.iter().enumerate() {
        let ahead = middles.iter().map(|middle| *middle - chair.eyes);
        let ahead =
            ahead.filter(|way| way.angle_between(DVec3::Z) < 60_f64.to_radians());
        let away = middles.iter().map(|middle| middle.distance(chair.eyes));
        let nearest = away.fold(f64::INFINITY, f64::min);
        println!(
            "   seat {seat}: {:>2}, and the nearest one is {nearest:.2} m away",
            ahead.count()
        );
    }
    // ANCHOR_END: seats

    println!("\n6. balls and squares for the buttons of the left display");
    // ANCHOR: compare
    let eyes = room.chairs[0].eyes;
    let touched = room.console.elements.iter().flat_map(|e| &e.touch);
    let buttons: Vec<_> = touched
        .filter(|(_, act)| matches!(act, Act::Press(..)))
        .map(|(area, _)| area)
        .take(12)
        .collect();
    let [mut both, mut only_square, mut only_ball] = [0; 3];
    for area in buttons {
        let center = middle(area);
        let radius = 0.5 * area.right.length();
        let normal = area.right.cross(area.down).normalize();
        let square = Area::around(center, normal, radius);
        // A grid of 100 by 100 rays through a place that is twice as large.
        for number in 0..10_000 {
            let [x, y] =
                [number % 100, number / 100].map(|i| f64::from(i) / 50.0 - 0.99);
            let place = center + x * square.right + y * square.down;
            let ray = Ray {
                from: eyes,
                way: place - eyes,
            };
            match (square.hit(ray).is_some(), meets_ball(ray, center, radius)) {
                (true, true) => both += 1,
                (true, false) => only_square += 1,
                (false, true) => only_ball += 1,
                (false, false) => {}
            }
        }
    }
    // ANCHOR_END: compare
    println!(
        "   both {both}, only the square {only_square}, only the ball {only_ball}"
    );
    let differ = f64::from(only_square) / f64::from(both + only_square);
    println!("   the ball misses {:.0}% of the square", 100.0 * differ);
}
