//! The figures of Volume 1.

mod frames;
mod picture;
mod solar_system;
mod time;
mod two_bodies;
mod world;

use crate::Figure;

pub const FIGURES: &[Figure] = &[
    ("ch01-cannonball", two_bodies::cannonball),
    ("ch01-drop", two_bodies::drop_below_the_tangent),
    ("ch02-hands", frames::hands),
    ("ch02-frames", frames::frames),
    ("ch02-columns", frames::columns),
    ("ch02-place", frames::place),
    ("ch02-rotation", frames::rotation_sign),
    ("ch02-course", frames::course),
    ("ch03-months", time::months),
    ("ch03-leap-seconds", time::leap_seconds),
    ("ch03-step", time::step),
    ("ch03-warp", time::warp),
    ("ch03-rounding", time::rounding),
    ("ch05-wells", two_bodies::wells),
    ("ch05-barycenter", two_bodies::barycenter),
    ("ch06-areas", two_bodies::areas),
    ("ch06-anomalies", two_bodies::anomalies),
    ("ch06-equation", two_bodies::kepler_equation),
    ("ch06-newton", two_bodies::newton_iterations),
    ("ch07-ellipse", two_bodies::ellipse),
    ("ch07-elements", two_bodies::elements),
    ("ch07-conics", two_bodies::conics),
    ("ch08-spiral", two_bodies::spiral),
    ("ch08-order", two_bodies::order),
    ("ch09-drift", two_bodies::drift),
    ("ch11-series", solar_system::series),
    ("ch11-planets", solar_system::inner_planets),
    ("ch12-moons", solar_system::moons_of_jupiter),
    ("ch13-days", solar_system::two_kinds_of_day),
    ("ch13-precession", solar_system::precession),
    ("ch13-ground-track", solar_system::ground_track),
    ("ch14-lagrange", solar_system::lagrange),
    ("ch14-influence", solar_system::influence),
    ("ch15-bulge", solar_system::bulge),
    ("ch15-nodes", solar_system::node_drift),
    ("ch18-encke", world::encke),
    ("ch20-precision", picture::precision),
    ("ch20-eye", picture::eye),
    ("ch20-mirror", picture::mirror),
    ("ch21-light", picture::light),
    ("ch21-suns", picture::suns),
    ("ch22-camera", picture::camera),
    ("ch23-outer-planets", solar_system::outer_planets),
    ("appb-sizes", solar_system::sizes),
    ("appd-products", world::products),
    ("appe-flight-path", two_bodies::flight_path),
    ("appe-speeds", two_bodies::speeds),
];
