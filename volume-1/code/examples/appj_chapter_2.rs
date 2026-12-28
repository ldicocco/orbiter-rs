// harness: run
//! The numbers and the program for Volume 1, Appendix J, Chapter 2.
//!
//! Run with: `cargo run -p volume-1 --example appj_chapter_2`

use std::f64::consts::FRAC_PI_2;
use std::marker::PhantomData;
use std::ops::Mul;

use orbiter_core::bodies::find;
use orbiter_core::frames::{Frame, Place, turn};
use orbiter_core::glam::DVec3;

/// Exercise 2: from 0° to 90° E at 60° north, along the parallel and the short way.
fn parallel(radius: f64) {
    let place = |longitude: f64| Place {
        longitude: longitude.to_radians(),
        latitude: 60_f64.to_radians(),
        radius,
    };
    let [from, to] = [place(0.0), place(90.0)];
    let course = from.course_to(to);
    let along = FRAC_PI_2 * from.latitude.cos() * radius;
    println!("Exercise 2: from 0° to 90° E at 60° N");
    println!("  along the parallel: {:.0} km", along / 1e3);
    println!(
        "  the shortest way:   {:.0} km, beginning toward {:.0}°",
        course.angle * radius / 1e3,
        course.bearing.to_degrees(),
    );
    let original = (to.longitude - from.longitude) * radius;
    println!("  in the original:    {:.0} km toward 90°", original / 1e3);
}

/// Exercise 3: the same two turns in both orders.
fn order() {
    let heading = turn(DVec3::Y * -90_f64.to_radians());
    let pitch = turn(DVec3::X * 30_f64.to_radians());
    println!("Exercise 3: heading 90°, pitch 30°, as east, up, north");
    for (name, attitude) in [
        ("heading * pitch", heading * pitch),
        ("pitch * heading", pitch * heading),
    ] {
        let [nose, wing] = [DVec3::Z, DVec3::X].map(|axis| attitude * axis);
        // Adding zero turns -0 into 0.
        let [nose, wing] =
            [nose, wing].map(|axis| axis.map(|x| (x * 1e3).round() / 1e3 + 0.0));
        println!("  {name}: nose {nose:.2}, right wing {wing:.2}");
    }
}

/// Exercise 4: the latitude of a point close to the pole.
fn near_the_pole(radius: f64) {
    println!(
        "Exercise 4: the distance from the north pole, computed from the latitude"
    );
    println!("{:>10} {:>14} {:>14}", "truth", "asin", "atan2");
    for distance in [100.0, 10.0, 1.0, 0.1, 0.01] {
        let angle: f64 = distance / radius;
        let point = DVec3::new(angle.sin(), angle.cos(), 0.0) * radius;
        let by_sine = Place::from(point).latitude;
        let by_tangent = point.y.atan2(point.x.hypot(point.z));
        let [a, b] =
            [by_sine, by_tangent].map(|latitude| (FRAC_PI_2 - latitude) * radius);
        println!("{distance:>8} m {a:>12.5} m {b:>12.5} m");
    }
}

// ANCHOR: typed
/// A point that remembers in which frame its coordinates are.
struct Point<F> {
    coordinates: DVec3,
    frame: PhantomData<F>,
}

impl<F> Point<F> {
    fn new(coordinates: DVec3) -> Self {
        Self {
            coordinates,
            frame: PhantomData,
        }
    }
}

/// The way between two frames: `Parent` is outside, `Child` inside.
struct Way<Parent, Child> {
    frame: Frame,
    ends: PhantomData<(Parent, Child)>,
}

impl<Parent, Child> Way<Parent, Child> {
    fn new(frame: Frame) -> Self {
        Self {
            frame,
            ends: PhantomData,
        }
    }

    fn inward(&self, point: &Point<Parent>) -> Point<Child> {
        Point::new(self.frame.point_from_parent(point.coordinates))
    }
}

impl<A, B, C> Mul<Way<B, C>> for Way<A, B> {
    type Output = Way<A, C>;

    fn mul(self, inner: Way<B, C>) -> Way<A, C> {
        Way::new(self.frame * inner.frame)
    }
}
// ANCHOR_END: typed

/// Exercise 6: the compiler checks the frames.
fn typed(radius: f64) {
    // ANCHOR: use
    struct Planet;
    struct Horizon;
    struct Ship;

    let below = Place {
        longitude: 0.0,
        latitude: 0.0,
        radius: radius + 400e3,
    };
    let horizon = Way::<Planet, Horizon>::new(below.horizon());
    let ship = Way::<Horizon, Ship>::new(Frame {
        origin: DVec3::ZERO,
        rotation: turn(DVec3::Y * -FRAC_PI_2),
    });
    let pole = Point::<Planet>::new(DVec3::Y * radius);
    // `ship.inward(&pole)` does not compile: expected `Horizon`, found `Planet`.
    let seen: Point<Ship> = (horizon * ship).inward(&pole);
    // ANCHOR_END: use
    println!("Exercise 6: a ship flying east over the equator sees the north pole");
    println!("  right, up, forward: {:.0} km", seen.coordinates / 1e3);
}

fn main() {
    let radius = find("Earth").expect("a body of the catalogue").radius;
    parallel(radius);
    println!();
    order();
    println!();
    near_the_pole(radius);
    println!();
    typed(radius);
}
