//! The simulated world, and products of vectors.

use std::f64::consts::TAU;
use std::sync::Arc;

use orbiter_core::bodies::find;
use orbiter_core::encke::LongSteps;
use orbiter_core::flight::{Attractor, Field, Flight, Lumps};
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::harmonics::Harmonics;
use orbiter_core::system::Spin;

use crate::canvas::{Anchor, Canvas, Color, unit, v};
use crate::orbit::fall;
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, planet, ship_side};

/// Two ships, 100 meters apart, that move by 128 meters in a frame. The unit is 100 m.
pub fn race() -> Canvas {
    const STEP: f64 = 1.28;
    let mut c = Canvas::new(v(-0.5, -2.05), v(3.4, 2.75), 158.0);
    let ship = |c: &mut Canvas, x: f64, y: f64, name: &str, color: Color| {
        ship_side(c, v(x, y), 0.0, 40.0, color);
        c.note(v(x, y - 0.17), name, Anchor::Center, color);
    };

    heading(&mut c, v(0.03, 0.55), "One after the other");
    ship(&mut c, 0.0, 0.0, "A, before", Color::Faint);
    ship(&mut c, 1.0, 0.0, "B", Color::Other);
    ship(&mut c, STEP, 0.27, "A, now", Color::Orbit);
    ship(&mut c, 1.0 + STEP, 0.0, "B, next", Color::Faint);
    c.dashed(v(0.17, 0.03), v(0.83, 0.03), Color::Faint);
    c.dimension(v(1.0, -0.38), v(STEP, -0.38), "", Color::Motion);
    let note = "B sees A 28 m ahead";
    c.note(v(1.14, -0.55), note, Anchor::Center, Color::Motion);

    heading(&mut c, v(-0.16, -1.05), "All at once");
    ship(&mut c, 0.0, -1.4, "A", Color::Orbit);
    ship(&mut c, 1.0, -1.4, "B", Color::Other);
    ship(&mut c, STEP, -1.13, "A, next", Color::Faint);
    ship(&mut c, 1.0 + STEP, -1.4, "B, next", Color::Faint);
    c.dimension(v(0.0, -1.72), v(1.0, -1.72), "", Color::Motion);
    let note = "each sees the other at 100 m";
    c.note(v(0.5, -1.89), note, Anchor::Center, Color::Motion);
    c
}

pub fn encke() -> Canvas {
    let mut c = Canvas::new(v(-1.6, -1.7), v(5.2, 3.6), 104.0);
    let start = [v(1.25, 0.0), v(0.0, 0.98)];
    let conic: Vec<_> = fall(start[0], start[1], 0.02)
        .map(|[r, _]| r)
        .take(300)
        .collect();
    // The disturbed path: the same start, and a small constant push to the right.
    let push = v(0.045, 0.0);
    let real: Vec<_> = std::iter::successors(Some(start), |&[r, w]| {
        let w = w + (push - r / r.length().powi(3)) * 0.02;
        Some([r + w * 0.02, w])
    })
    .map(|[r, _]| r)
    .take(300)
    .collect();
    c.stroke(conic.iter().copied(), Color::Frame, 1.6, "6 4");
    c.curve(real.iter().copied(), Color::Orbit);
    planet(&mut c, DVec2::ZERO, 0.55, 2.4);
    for i in [100, 170, 240] {
        c.arrow(conic[i], real[i], Color::Motion);
        c.dot(conic[i], Color::Frame);
        c.dot(real[i], Color::Orbit);
    }
    c.dot(start[0], Color::Neutral);
    let x = 1.75;
    c.note(
        v(x, 1.2),
        "the ellipse: solved exactly",
        Anchor::Left,
        Color::Frame,
    );
    c.note(
        v(x, 0.95),
        "the deviation: integrated,",
        Anchor::Left,
        Color::Motion,
    );
    c.note(v(x, 0.78), "small and slow", Anchor::Left, Color::Motion);
    c.note(
        v(x, 0.53),
        "the path: their sum",
        Anchor::Left,
        Color::Orbit,
    );
    c
}

/// How wrong three ways to compute long steps are after a day, for steps of every length.
pub fn long_steps() -> Canvas {
    const DAY: f64 = 86_400.0;
    /// Smaller errors, in meters, are those of rounding. They are different on every
    /// system, and a figure must not be.
    const ROUNDING: f64 = 2e-3;
    let [earth, moon] = ["Earth", "Moon"].map(|name| find(name).expect("a body"));
    let bulge = Harmonics::zonal(earth.radius, earth.mu(), &[1.0826e-3]);
    let lumps = Lumps {
        field: Arc::new(bulge),
        spin: Spin::default(),
    };
    // The Moon goes around the Earth in a circle.
    let distance: f64 = 3.844e8;
    let rate = (earth.mu() / distance.powi(3)).sqrt();
    let moon_at = |time: f64| {
        let (sin, cos) = (rate * time).sin_cos();
        StateVector {
            position: DVec3::new(cos, 0.0, sin) * distance,
            velocity: DVec3::new(-sin, 0.0, cos) * (distance * rate),
        }
    };
    let field = |begin: f64, step: f64| Field {
        date: 0.0,
        step,
        bodies: vec![
            Attractor {
                mu: earth.mu(),
                ends: [StateVector::default(); 2],
                lumps: Some(lumps.clone()),
            },
            Attractor {
                mu: moon.mu(),
                ends: [begin, begin + step].map(moon_at),
                lumps: None,
            },
        ],
    };
    let radius: f64 = 6.771e6;
    let speed = (earth.mu() / radius).sqrt();
    let revolution = TAU * radius / speed;
    let start = Flight {
        center: 0,
        state: StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::new(0.0, 0.784, 0.621) * speed,
        },
    };
    let fly = |step: f64, count: u32, mode: LongSteps| {
        (0..count).fold(start, |flight, number| {
            flight.after_any(&field(f64::from(number) * step, step), mode)
        })
    };

    let mut plot = Plot::new(
        Axis::linear("revolutions per step", [0.0, 2.0], 0.25),
        Axis::log("error after a day, in meters", [-6, 8]),
    );
    let steps = (1..=160).map(|number| f64::from(number) / 80.0);
    let errors: Vec<(f64, [f64; 3])> = steps
        .map(|part| {
            let step = part * revolution;
            let count = (DAY / step).ceil() as u32;
            // The truth has steps of about ten seconds.
            let finer = (step / 10.0).ceil();
            let truth = fly(step / finer, count * finer as u32, LongSteps::Integrate);
            let modes = [LongSteps::Integrate, LongSteps::Ellipse, LongSteps::Encke];
            let errors = modes.map(|mode| {
                let end = fly(step, count, mode);
                let error = (end.state.position - truth.state.position).length();
                error.max(ROUNDING)
            });
            (part, errors)
        })
        .collect();
    for (index, (color, name, place)) in [
        (Color::Motion, "integrated", [1.02, 6e3]),
        (Color::Frame, "only the ellipse", [0.06, 5e6]),
        (Color::Orbit, "Encke's method", [1.02, 8e-3]),
    ]
    .into_iter()
    .enumerate()
    {
        plot.curve(errors.iter().map(|(part, all)| (*part, all[index])), color);
        plot.label(place, DVec2::ZERO, name, (Anchor::Left, color));
    }
    plot.finish()
}

/// A ship whose next frame would be on the other side of the planet.
pub fn touchdown() -> Canvas {
    const STEP: f64 = 0.002;
    let mut c = Canvas::new(v(-2.45, -0.85), v(4.75, 2.2), 118.0);
    let start = [v(-1.7, 0.95), v(0.565, -0.825)];
    let path: Vec<_> = fall(start[0], start[1], STEP)
        .map(|[place, _]| place)
        .take(1440)
        .collect();
    const RADIUS: f64 = 0.7;
    let under = |place: &DVec2| place.length() < RADIUS;
    let first = path.iter().position(under).unwrap_or(0);
    let count = path[first..]
        .iter()
        .take_while(|place| under(place))
        .count();
    let last = first + count;
    planet(&mut c, DVec2::ZERO, RADIUS, 1.9);
    c.curve(path[..first].iter().copied(), Color::Orbit);
    c.stroke(path[first..].iter().copied(), Color::Faint, 1.4, "5 4");
    let lowest = path[first..last]
        .iter()
        .copied()
        .min_by(|a, b| a.length().total_cmp(&b.length()))
        .unwrap_or_default();
    c.dot(lowest, Color::Neutral);
    let note = v(0.95, -0.62);
    c.dashed(lowest, note - v(0.06, 0.0), Color::Neutral);
    c.note(note, "the periapsis", Anchor::Left, Color::Neutral);
    c.dot(path[0], Color::Orbit);
    c.note(
        path[0] + v(0.1, 0.05),
        "this frame",
        Anchor::Left,
        Color::Orbit,
    );
    if let Some(end) = path.last() {
        c.dot(*end, Color::Faint);
        c.note(
            *end + v(-0.08, 0.1),
            "the next frame",
            Anchor::Right,
            Color::Neutral,
        );
    }
    c.dot(path[first], Color::Motion);
    let note = path[first] + v(-0.12, -0.06);
    c.note(note, "here the flight ends", Anchor::Right, Color::Motion);
    c
}

pub fn products() -> Canvas {
    let mut c = Canvas::new(v(-0.4, -0.85), v(8.0, 2.95), 76.0);
    let [a, b] = [v(2.2, 0.0), v(1.3, 1.5)];
    c.arrow(DVec2::ZERO, a, Color::Orbit);
    c.arrow(DVec2::ZERO, b, Color::Motion);
    c.dashed(b, v(b.x, 0.0), Color::Neutral);
    c.stroke([DVec2::ZERO, v(b.x, 0.0)], Color::Frame, 4.0, "");
    c.turn(DVec2::ZERO, 0.5, [0.0, b.to_angle()], Color::Neutral);
    c.label(unit(0.42) * 0.72, "φ", Anchor::Center, Color::Neutral);
    c.label(a + v(0.14, 0.0), "𝐚", Anchor::Left, Color::Orbit);
    c.label(b + v(0.1, 0.12), "𝐛", Anchor::Left, Color::Motion);
    c.note(v(0.65, -0.2), "|𝐛| cos φ", Anchor::Center, Color::Frame);
    c.label(
        v(0.95, -0.62),
        "𝐚 · 𝐛 = |𝐚| |𝐛| cos φ",
        Anchor::Center,
        Color::Neutral,
    );
    let at = v(3.7, 0.0);
    c.area([at, at + a, at + a + b, at + b], Color::Frame);
    c.arrow(at, at + a, Color::Orbit);
    c.arrow(at, at + b, Color::Motion);
    c.label(at + (a + b) / 2.0, "|𝐚 × 𝐛|", Anchor::Center, Color::Frame);
    c.label(
        at + v(1.6, -0.62),
        "the area |𝐚| |𝐛| sin φ",
        Anchor::Center,
        Color::Neutral,
    );
    c
}
