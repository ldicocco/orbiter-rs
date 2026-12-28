//! Part III: plugins, scripts and ephemerides.

use std::f64::consts::{PI, TAU};

use orbiter_core::glam::DVec2;

use super::application::code;
use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes::heading;

pub fn wheel() -> Canvas {
    let mut c = Canvas::points(440.0, 226.0);
    // Wheel.cfg turns 0.0315 times in a second and has a radius of 250 meters. A ball is let
    // go 100 meters above the rim.
    let radius: f64 = 84.0;
    let start = radius * 150.0 / 250.0;
    let flight = (radius * radius - start * start).sqrt();
    let turned = flight / start;
    let from_outside = |x: f64| v(x * flight, -start);
    for (left, name, inside) in [
        (112.0, "seen from outside", false),
        (328.0, "seen by the crew", true),
    ] {
        let center = v(left, 106.0);
        heading(&mut c, center + v(0.0, 108.0), name);
        c.circle(center, radius, Color::Neutral);
        c.circle(center, radius + 6.0, Color::Neutral);
        c.disc(center, 3.0, Color::Neutral);
        let place = |x: f64| {
            let at = from_outside(x);
            // The crew turns with the station.
            let at = match inside {
                true => DVec2::from_angle(-turned * x).rotate(at),
                false => at,
            };
            center + at
        };
        let below = match inside {
            true => -PI / 2.0,
            false => -PI / 2.0 + turned,
        };
        c.dashed(
            center + unit(below) * start,
            center + unit(below) * radius,
            Color::Frame,
        );
        if !inside {
            c.dashed(
                center - v(0.0, start),
                center - v(0.0, radius),
                Color::Faint,
            );
            c.turn(center, 26.0, [-PI / 2.0, below], Color::Neutral);
        }
        c.curve(steps(0.0, 1.0, 60).map(place), Color::Motion);
        c.circle(place(0.0), 3.5, Color::Motion);
        c.dot(place(1.0), Color::Motion);
        c.disc(center + unit(below) * radius, 3.0, Color::Frame);
    }
    c.note(
        v(220.0, 6.0),
        "green: the place under the hand",
        Anchor::Center,
        Color::Frame,
    );
    c
}

pub fn threads() -> Canvas {
    let mut c = Canvas::points(440.0, 210.0);
    let frame = 116.0;
    let left = 84.0;
    let bar = |c: &mut Canvas, from: f64, to: f64, y: f64, color: Color| {
        c.fill(rectangle(v(from, y - 9.0), v(to, y + 9.0)), color, 0.6);
    };
    heading(
        &mut c,
        v(220.0, 200.0),
        "The original: one thread for each script",
    );
    for (y, name) in [(170.0, "simulation"), (134.0, "script")] {
        c.note(v(74.0, y), name, Anchor::Right, Color::Neutral);
        c.line(v(left, y), v(432.0, y), Color::Faint);
    }
    heading(&mut c, v(220.0, 96.0), "The port: coroutines on one thread");
    c.note(v(74.0, 62.0), "simulation", Anchor::Right, Color::Neutral);
    c.line(v(left, 62.0), v(432.0, 62.0), Color::Faint);
    for i in 0..3 {
        let from = left + frame * f64::from(i);
        bar(&mut c, from, from + 66.0, 170.0, Color::Orbit);
        bar(&mut c, from + 72.0, from + 98.0, 134.0, Color::Motion);
        c.arrow(v(from + 67.0, 170.0), v(from + 72.0, 145.0), Color::Neutral);
        c.arrow(
            v(from + 98.0, 134.0),
            v(from + 112.0, 160.0),
            Color::Neutral,
        );
        bar(&mut c, from, from + 66.0, 62.0, Color::Orbit);
        bar(&mut c, from + 67.0, from + 93.0, 62.0, Color::Motion);
        for (low, high) in [(42.0, 82.0), (116.0, 188.0)] {
            c.dashed(v(from, low), v(from, high), Color::Faint);
        }
        c.note(
            v(from + frame / 2.0, 32.0),
            &format!("frame {}", i + 1),
            Anchor::Center,
            Color::Neutral,
        );
    }
    code(&mut c, v(84.0, 10.0), "proc.skip()", Color::Motion);
    c.note(
        v(152.0, 10.0),
        "gives the control back until the next frame",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

/// The Chebyshev polynomial of degree `n` at `x`, from its recurrence.
fn polynomial(n: usize, x: f64) -> f64 {
    let mut pair = [1.0, x];
    for _ in 0..n {
        pair = [pair[1], 2.0 * x * pair[1] - pair[0]];
    }
    pair[0]
}

pub fn chebyshev() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time within the piece", [-1.0, 1.0], 0.5),
        Axis::linear("value", [-1.0, 1.0], 0.5),
    );
    for (n, place, shift, color) in [
        (1, 0.3, v(8.0, -6.0), Color::Neutral),
        (2, 0.0, v(0.0, 10.0), Color::Orbit),
        (3, -0.5, v(0.0, -10.0), Color::Motion),
        (4, 0.0, v(0.0, -10.0), Color::Frame),
    ] {
        plot.curve(steps(-1.0, 1.0, 200).map(|x| (x, polynomial(n, x))), color);
        plot.label(
            [place, polynomial(n, place)],
            shift,
            &format!("degree {n}"),
            (if n == 1 { Anchor::Left } else { Anchor::Center }, color),
        );
    }
    plot.finish()
}

/// The coefficients of the Chebyshev series of degree `degree` that passes through
/// `function` at the zeros of the next polynomial.
fn coefficients(degree: usize, function: impl Fn(f64) -> f64) -> Vec<f64> {
    let count = degree + 1;
    let node = |k: usize| PI * (k as f64 + 0.5) / count as f64;
    (0..count)
        .map(|n| {
            let sum: f64 = (0..count)
                .map(|k| function(node(k).cos()) * (n as f64 * node(k)).cos())
                .sum();
            sum * if n == 0 { 1.0 } else { 2.0 } / count as f64
        })
        .collect()
}

pub fn fit() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("degree of the polynomial", [0.0, 12.0], 2.0),
        Axis::log("greatest error, in meters", [-4, 9]),
    );
    // The Moon on a circle: four days of its month in one piece, from -1 to 1.
    let [radius, month] = [384.4e6, 27.32];
    let phase = move |x: f64| TAU * 2.0 * x / month + 0.7;
    let position = move |x: f64| radius * phase(x).cos();
    let worst = |approximation: &dyn Fn(f64) -> f64| {
        steps(-1.0, 1.0, 400)
            .map(|x| (approximation(x) - position(x)).abs())
            .fold(0.0, f64::max)
    };
    let chebyshev: Vec<_> = (0..=12)
        .map(|degree| {
            let series = coefficients(degree, position);
            let value = |x: f64| {
                series
                    .iter()
                    .enumerate()
                    .map(|(n, coefficient)| coefficient * polynomial(n, x))
                    .sum()
            };
            (degree as f64, worst(&value))
        })
        .collect();
    let taylor: Vec<_> = (0..=12_i32)
        .map(|degree| {
            let rate = TAU * 2.0 / month;
            let value = |x: f64| {
                let mut factor = radius;
                (0..=degree)
                    .map(|n| {
                        if n > 0 {
                            factor *= rate * x / f64::from(n);
                        }
                        factor * (0.7 + f64::from(n) * PI / 2.0).cos()
                    })
                    .sum()
            };
            (f64::from(degree), worst(&value))
        })
        .collect();
    for (points, color, text, at, shift, anchor) in [
        (
            taylor,
            Color::Neutral,
            "Taylor",
            6,
            v(8.0, 6.0),
            Anchor::Left,
        ),
        (
            chebyshev,
            Color::Orbit,
            "Chebyshev",
            5,
            v(-8.0, -6.0),
            Anchor::Right,
        ),
    ] {
        let visible: Vec<_> = points
            .into_iter()
            .filter(|&(_, error)| error > 1e-4)
            .collect();
        for &(degree, error) in &visible {
            plot.dot(degree, error, color);
        }
        let (degree, error) = visible[at];
        plot.label([degree, error], shift, text, (anchor, color));
        plot.curve(visible, color);
    }
    plot.finish()
}

pub fn intervals() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("seconds between two samples", [1, 5]),
        Axis::log("greatest error, in meters", [-4, 4]),
    );
    // Radius of the orbit in meters, its period in days, and the interval of the
    // configuration file in seconds.
    for (name, radius, period, interval, color) in [
        ("Phobos", 9.376e6, 0.3189, 300.0, Color::Motion),
        ("Io", 421.8e6, 1.769, 600.0, Color::Neutral),
        ("Moon", 384.4e6, 27.32, 10_000.0, Color::Orbit),
        ("Mars", 227.9e9, 686.98, 30_000.0, Color::Frame),
    ] {
        let rate = TAU / (period * 86_400.0);
        let error = move |time: f64| radius * (rate * time).powi(4) / 384.0;
        plot.curve(
            steps(1.0, 5.0, 120)
                .map(|x| 10_f64.powf(x))
                .map(|time| (time, error(time)))
                .filter(|&(_, error)| (1e-4..=1e4).contains(&error)),
            color,
        );
        plot.dot(interval, error(interval), color);
        let label = 0.004_f64;
        let place = interval * (label / error(interval)).powf(0.25);
        plot.label([place, label], v(-7.0, 0.0), name, (Anchor::Right, color));
    }
    plot.dashed([(1e1, 0.5), (1e5, 0.5)], Color::Neutral);
    plot.label(
        [12.0, 0.5],
        v(0.0, 9.0),
        "half a meter",
        (Anchor::Left, Color::Neutral),
    );
    plot.finish()
}
