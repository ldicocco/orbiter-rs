//! Part V: from numbers to a picture.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use orbiter_core::bodies::find;
use orbiter_core::glam::{DVec2, DVec3};

use crate::canvas::{Anchor, Canvas, Color, ring, steps, unit, v};
use crate::orbit::Projection;
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, planet, ship, sun};

/// The distance from a number to the next one that an `f32` can hold.
fn spacing(value: f64) -> f64 {
    let value = value as f32;
    f64::from(value.next_up()) - f64::from(value)
}

pub fn precision() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("distance from the origin, in meters", [0, 13]),
        Axis::log("distance to the next f32, in meters", [-8, 6]),
    );
    plot.function(spacing, Color::Orbit);
    plot.dashed([(1.0, 1e-3), (1e13, 1e-3)], Color::Frame);
    let left = |color| (Anchor::Left, color);
    plot.label(
        [1.5, 1e-3],
        v(0.0, 9.0),
        "a millimeter: nobody sees it",
        left(Color::Frame),
    );
    for (name, distance) in [
        ("Earth's surface", 6.371e6),
        ("Moon", 3.844e8),
        ("Sun", 1.496e11),
    ] {
        let step = spacing(distance);
        plot.dot(distance, step, Color::Motion);
        let text = match step {
            step if step > 1e3 => format!("{name}: {:.0} km", step / 1e3),
            step => format!("{name}: {step} m"),
        };
        plot.label(
            [distance, step],
            v(-8.0, 9.0),
            &text,
            (Anchor::Right, Color::Motion),
        );
    }
    plot.finish()
}

pub fn eye() -> Canvas {
    let mut c = Canvas::new(v(-0.6, -1.0), v(7.4, 3.7), 78.0);
    let [origin, camera, body] = [DVec2::ZERO, v(4.2, 1.1), v(5.6, 1.75)];
    sun(&mut c, origin, 0.2);
    c.arrow(origin, camera, Color::Faint);
    c.arrow(origin, body, Color::Faint);
    c.arrow(camera, body, Color::Motion);
    c.circle(camera, 0.12, Color::Orbit);
    c.dot(camera, Color::Orbit);
    ship(&mut c, body, 0.3, 44.0, Color::Neutral);
    c.note(v(1.75, 0.2), "eye, in f64", Anchor::Left, Color::Neutral);
    c.note(v(2.2, 1.05), "ship, in f64", Anchor::Right, Color::Neutral);
    c.note(
        v(6.75, 0.35),
        "ship − eye: short, so f32 is enough",
        Anchor::Right,
        Color::Motion,
    );
    c.note(
        camera + v(0.05, 0.35),
        "camera",
        Anchor::Right,
        Color::Orbit,
    );
    c.note(
        origin + v(0.0, -0.45),
        "origin of the simulation",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(
        v(4.2, 0.72),
        "origin of the picture",
        Anchor::Left,
        Color::Orbit,
    );
    c
}

pub fn mirror() -> Canvas {
    let mut c = Canvas::new(v(-2.9, -1.75), v(7.8, 3.4), 78.0);
    let turn = 0.65;
    for (side, title, color) in [
        (v(-1.1, 0.0), "simulation: z upward", Color::Motion),
        (v(3.0, 0.0), "Bevy: z downward", Color::Frame),
    ] {
        let sign = if side.x < 0.0 { 1.0 } else { -1.0 };
        c.arrow(side, side + v(1.3, 0.0), color);
        c.arrow(side, side + v(0.0, 1.2 * sign), color);
        c.label(side + v(1.43, 0.0), "𝑥", Anchor::Center, color);
        c.label(side + v(0.0, 1.35 * sign), "𝑧", Anchor::Center, color);
        // The world is the same: ship and turn stay where they are.
        ship(&mut c, side + unit(turn) * 0.85, turn, 40.0, Color::Neutral);
        heading(&mut c, side + v(0.3, -1.6), title);
    }
    c.dashed(v(1.25, -1.2), v(1.25, 1.5), Color::Faint);
    c
}

pub fn light() -> Canvas {
    let mut c = Canvas::new(v(-4.0, -1.55), v(8.0, 3.2), 74.0);
    sun(&mut c, v(-3.4, 0.0), 0.3);
    for y in [-0.7, -0.35, 0.0, 0.35, 0.7] {
        c.arrow(v(-2.7, y), v(-1.5, y), Color::Sun);
    }
    planet(&mut c, DVec2::ZERO, 1.0, PI);
    let normal = unit(PI - 0.85);
    c.arrow(normal, normal * 1.65, Color::Orbit);
    c.label(normal * 1.8, "𝐧", Anchor::Center, Color::Orbit);
    c.arrow(normal, normal + v(-0.75, 0.0), Color::Sun);
    c.label(normal + v(-0.9, 0.0), "𝐬", Anchor::Center, Color::Sun);
    c.turn(normal, 0.4, [PI, PI - 0.85], Color::Neutral);
    c.note(
        v(1.15, 1.25),
        "brightness ~ max(0, 𝐧 · 𝐬)",
        Anchor::Left,
        Color::Neutral,
    );
    c.fill(
        [v(0.0, 1.0), v(3.9, 0.94), v(3.9, -0.94), v(0.0, -1.0)],
        Color::Neutral,
        0.08,
    );
    c.note(v(2.4, -0.05), "umbra", Anchor::Center, Color::Neutral);
    c
}

pub fn suns() -> Canvas {
    let star = find("Sun").expect("a body");
    let mut c = Canvas::new(v(-0.95, -1.35), v(9.6, 2.55), 60.0);
    let names = [
        "Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Neptune",
    ];
    let mut x = 0.0;
    for name in names {
        let orbit = find(name).and_then(|body| body.orbit).expect("an orbit");
        let degrees = (2.0 * star.radius / orbit.semi_major_axis).to_degrees();
        let radius = degrees * 0.62;
        x += radius;
        c.disc(v(x, 0.0), radius, Color::Sun);
        let place = v(x, -1.05);
        c.note(place, name, Anchor::Center, Color::Neutral);
        c.note(
            place - v(0.0, 0.2),
            &format!("{degrees:.2}°"),
            Anchor::Center,
            Color::Neutral,
        );
        x += radius + 0.95 - radius.min(0.35);
    }
    c
}

pub fn camera() -> Canvas {
    let mut c = Canvas::new(v(-2.5, -1.45), v(6.0, 3.9), 94.0);
    let view = Projection {
        azimuth: -0.9,
        elevation: 0.38,
    };
    let sphere = |longitude: f64, latitude: f64| {
        let (sin, cos) = longitude.sin_cos();
        DVec3::new(latitude.cos() * cos, latitude.cos() * sin, latitude.sin()) * 1.9
    };
    let equator = steps(0.0, TAU, 96).map(|t| view.place(sphere(t, 0.0)));
    c.area(equator, Color::Frame);
    planet(&mut c, DVec2::ZERO, 0.45, 2.3);
    let (longitude, latitude) = (0.55, 0.75);
    let at = view.place(sphere(longitude, latitude));
    let below = view.place(sphere(longitude, 0.0));
    c.line(DVec2::ZERO, below, Color::Neutral);
    c.stroke(
        steps(0.0, longitude, 30).map(|t| view.place(sphere(t, 0.0))),
        Color::Motion,
        2.4,
        "",
    );
    c.line(DVec2::ZERO, view.place(sphere(0.0, 0.0)), Color::Neutral);
    c.stroke(
        steps(0.0, latitude, 30).map(|t| view.place(sphere(longitude, t))),
        Color::Orbit,
        2.4,
        "",
    );
    c.stroke(
        steps(0.0, FRAC_PI_2, 40).map(|t| view.place(sphere(longitude, t))),
        Color::Faint,
        1.0,
        "",
    );
    c.arrow(at, at * 0.32, Color::Neutral);
    c.dot(at, Color::Neutral);
    c.stroke(ring(at, 0.1), Color::Neutral, 1.4, "");
    c.note(at + v(0.15, 0.12), "camera", Anchor::Left, Color::Neutral);
    let middle = view.place(sphere(longitude / 2.0, 0.0));
    c.note(
        middle + v(0.08, -0.16),
        "longitude",
        Anchor::Left,
        Color::Motion,
    );
    let middle = view.place(sphere(longitude, latitude / 2.0));
    c.note(middle + v(0.1, 0.0), "latitude", Anchor::Left, Color::Orbit);
    c.note(
        at * 0.62 + v(-0.08, 0.08),
        "distance",
        Anchor::Right,
        Color::Neutral,
    );
    c
}
