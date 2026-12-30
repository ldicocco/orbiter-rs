//! Part III: plugins, scripts and ephemerides.

use std::f64::consts::{PI, TAU};
use std::fs::File;
use std::io::BufReader;

use orbiter_core::chebyshev::{fit, sum};
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::radiation::on_mirror;
use orbiter_core::spk::Spk;
use orbiter_extras::sail::BEST_TILT;

use super::application::code;
use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes::heading;

pub fn wheel() -> Canvas {
    let mut c = Canvas::points(440.0, 226.0);
    // Wheel.cfg turns 0.0315 times in a second and has a radius of 250 meters. A ball
    // is let go 100 meters above the rim.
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

pub fn tilt() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("tilt of the sail, in degrees", [0.0, 90.0], 15.0),
        Axis::linear("push, as a part of the greatest", [0.0, 1.0], 0.25),
    );
    // A mirror that takes a push of 1 if it faces the light.
    let push = |tilt: f64| {
        let (sin, cos) = tilt.to_radians().sin_cos();
        on_mirror(DVec3::Z, DVec3::new(sin, 0.0, cos), 0.5)
    };
    let away = |tilt: f64| push(tilt).z;
    let aside = |tilt: f64| push(tilt).x;
    plot.curve(
        steps(0.0, 90.0, 180).map(|tilt| (tilt, away(tilt))),
        Color::Neutral,
    );
    plot.curve(
        steps(0.0, 90.0, 180).map(|tilt| (tilt, aside(tilt))),
        Color::Motion,
    );
    let best = BEST_TILT.to_degrees();
    plot.dashed([(best, 0.0), (best, aside(best))], Color::Faint);
    plot.dot(best, aside(best), Color::Motion);
    plot.label(
        [20.0, away(20.0)],
        v(8.0, 6.0),
        "away from the Sun",
        (Anchor::Left, Color::Neutral),
    );
    plot.label(
        [61.0, aside(61.0)],
        v(8.0, 6.0),
        "to the side: most at 35.3°",
        (Anchor::Left, Color::Motion),
    );
    plot.finish()
}

/// A height and a climb after each step of a ship above the Moon. What the script wants is an
/// acceleration in addition to that against the weight.
fn heights(
    step: f64,
    start: DVec2,
    wanted: impl Fn(DVec2) -> f64,
) -> impl Iterator<Item = (f64, DVec2, f64)> {
    /// The hover engines of a Delta-glider only push upward: the Moon has to do the rest.
    const FALL: f64 = -1.62;
    let mut now = start;
    (0..).map(move |number| {
        let push = wanted(now).max(FALL);
        let before = now;
        now += DVec2::new(now.y + 0.5 * push * step, push) * step;
        (f64::from(number) * step, before, push)
    })
}

pub fn hover() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("seconds", [0.0, 60.0], 10.0),
        Axis::linear("height above the beginning, in m", [-10.0, 60.0], 10.0),
    );
    plot.dashed([(0.0, 20.0), (60.0, 20.0)], Color::Faint);
    for (damper, name, place, color) in [
        (0.0, "spring alone", [33.5, 50.0], Color::Motion),
        (1.0, "with a damper", [24.0, 20.0], Color::Orbit),
    ] {
        let wanted = |it: DVec2| 0.25 * (20.0 - it.x) - damper * it.y;
        let way = heights(0.05, DVec2::ZERO, wanted).take(1201);
        plot.curve(way.map(|(time, it, _)| (time, it.x)), color);
        plot.label(place, v(4.0, 9.0), name, (Anchor::Left, color));
    }
    plot.finish()
}

pub fn looks() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("seconds", [0.0, 30.0], 5.0),
        Axis::linear("missing height, in m", [-1.5, 1.5], 0.5),
    );
    plot.dashed([(0.0, 0.0), (30.0, 0.0)], Color::Faint);
    for (step, place, color) in [
        (0.5, [2.0, 0.72], Color::Orbit),
        (2.1, [21.4, 0.95], Color::Motion),
    ] {
        let wanted = |it: DVec2| -0.25 * it.x - it.y;
        let count = (30.0 / step) as usize;
        for (time, it, push) in heights(step, DVec2::X, wanted).take(count) {
            // Between two looks the engines push with the same force.
            let within = steps(0.0, step, 20);
            let within = within.map(|t| (time + t, it.x + (it.y + 0.5 * push * t) * t));
            plot.curve(within, color);
            plot.dot(time, it.x, color);
        }
        let name = format!("a look every {step} s");
        plot.label(place, v(8.0, 6.0), &name, (Anchor::Left, color));
    }
    plot.finish()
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

/// The Chebyshev polynomial of degree `n` at `x`.
fn polynomial(n: usize, x: f64) -> f64 {
    let mut only = vec![0.0; n + 1];
    only[n] = 1.0;
    sum(&only, x)[0]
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

pub fn taylor() -> Canvas {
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
            let series = fit(degree + 1, position);
            (degree as f64, worst(&|x| sum(&series, x)[0]))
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

/// The coefficients that JPL's kernel has for the Moon and for Io, and how large they would
/// be on a circle.
pub fn terms() -> Canvas {
    let file =
        File::open(orbiter_golden::file("winter.bsp")).expect("the golden kernel");
    let kernel = Spk::new(BufReader::new(file)).expect("a kernel");
    let mut plot = Plot::new(
        Axis::linear("degree of the polynomial", [0.0, 15.0], 3.0),
        Axis::log("coefficient, in meters", [-6, 9]),
    );
    for (name, body, radius, period, color, shift, anchor) in [
        (
            "Moon",
            301,
            379.7e6,
            27.32,
            Color::Orbit,
            v(-9.0, -8.0),
            Anchor::Right,
        ),
        (
            "Io",
            501,
            421.8e6,
            1.769,
            Color::Motion,
            v(9.0, 8.0),
            Anchor::Left,
        ),
    ] {
        let mut paths = kernel.segments().iter();
        let path = paths.find(|path| path.body == body).expect("a path");
        let half = path.length / 2.0;
        let middle = path.begin + 3.0 * half;
        let series = [0, 1, 2].map(|axis| {
            fit(path.terms(), |x| {
                let state = kernel.state_at(body, middle + half * x);
                state.expect("inside the kernel").1.position[axis] * 1e3
            })
        });
        for n in 0..path.terms() {
            let size =
                DVec3::from_array(series.each_ref().map(|axis| axis[n])).length();
            plot.dot(n as f64, size, color);
        }
        // Half the angle through which the body turns in one piece, halved once more.
        let quarter = PI * half / (period * 86_400.0);
        let estimates = steps(0.0, 15.0, 15).scan(2.0 * radius, |size, n| {
            *size *= if n > 0.0 { quarter / n } else { 1.0 };
            Some((n, *size))
        });
        let estimates: Vec<_> = estimates.filter(|(_, size)| *size > 1e-6).collect();
        plot.label([7.0, estimates[7].1], shift, name, (anchor, color));
        plot.curve(estimates, color);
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
