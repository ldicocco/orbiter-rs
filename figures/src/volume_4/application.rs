//! Part II: the application around the simulation.

use std::f64::consts::{FRAC_PI_6, TAU};

use orbiter_core::bodies::find;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::recording::between;
use orbiter_core::sound::{Fading, Reach, decibels};
use orbiter_core::stick::without_middle;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, steps, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, planet, ship};

pub fn dead_zone() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("way of the stick", [0.0, 1.0], 0.25),
        Axis::linear("effect", [0.0, 1.0], 0.25),
    );
    // Whoever only forgets small values gets a step.
    let zone = 0.25;
    let cut = [(0.0, 0.0), (zone, 0.0), (zone, zone), (1.0, 1.0)];
    plot.dashed(cut, Color::Neutral);
    plot.curve(
        steps(0.0, 1.0, 200).map(|way| (way, without_middle(way, zone))),
        Color::Orbit,
    );
    plot.label(
        [0.4, 0.4],
        v(-6.0, 8.0),
        "small values cut off",
        (Anchor::Right, Color::Neutral),
    );
    plot.label(
        [0.7, without_middle(0.7, zone)],
        v(8.0, -8.0),
        "with a dead zone",
        (Anchor::Left, Color::Orbit),
    );
    plot.finish()
}

pub fn change_the_date() -> Canvas {
    let mut c = Canvas::points(440.0, 190.0);
    let radius = 26.0;
    let orbit = 48.0;
    // The date moves on by five hours: the planet turns by 75 degrees, and the ship flies
    // three times around and a little more.
    let turn = 75_f64.to_radians();
    let start = 20_f64.to_radians();
    for (center, name, explanation, way, color) in [
        (75.0, "Orbit", "it flies on", 3.0 * TAU + 2.3, Color::Orbit),
        (
            220.0,
            "Space",
            "it waits among the stars",
            0.0,
            Color::Orbit,
        ),
        (
            365.0,
            "Ground",
            "it turns with the planet",
            turn,
            Color::Frame,
        ),
    ] {
        let center = v(center, 92.0);
        heading(&mut c, center + v(0.0, 82.0), name);
        planet(&mut c, center, radius, 0.0);
        c.circle(center, orbit, Color::Faint);
        for (angle, color) in [(start, Color::Neutral), (start + turn, Color::Frame)] {
            c.line(
                center + unit(angle) * (radius - 9.0),
                center + unit(angle) * radius,
                color,
            );
        }
        c.circle(center + unit(start) * orbit, 5.0, Color::Neutral);
        c.dot(center + unit(start + way) * orbit, Color::Motion);
        let part = way % TAU;
        if part > 0.0 {
            c.turn(center, orbit + 10.0, [start, start + part], color);
        }
        c.note(
            center - v(0.0, 72.0),
            explanation,
            Anchor::Center,
            Color::Neutral,
        );
    }
    c
}

pub fn interpolation() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("seconds between two samples", [0, 3]),
        Axis::log("greatest error, in meters", [-8, 6]),
    );
    let earth = find("Earth").expect("a body of the catalogue");
    let radius = earth.radius + 420e3;
    let rate = (earth.mu() / radius.powi(3)).sqrt();
    // The remainders of the two polynomials for a motion on a circle.
    let linear = move |time: f64| radius * (rate * time).powi(2) / 8.0;
    let cubic = move |time: f64| radius * (rate * time).powi(4) / 384.0;
    for (error, color, text) in [
        (
            &linear as &dyn Fn(f64) -> f64,
            Color::Motion,
            "a straight line",
        ),
        (&cubic, Color::Orbit, "a cubic with the velocities"),
    ] {
        plot.curve(
            steps(0.0, 3.0, 60).map(|x| {
                let time = 10_f64.powf(x);
                (time, error(time))
            }),
            color,
        );
        plot.dot(4.0, error(4.0), color);
        plot.label(
            [70.0, error(70.0)],
            v(8.0, -10.0),
            text,
            (Anchor::Left, color),
        );
    }
    plot.dashed([(4.0, 1e-8), (4.0, 1e6)], Color::Faint);
    plot.label(
        [4.0, 1e5],
        v(6.0, 0.0),
        "samples of the ISS in the original",
        (Anchor::Left, Color::Neutral),
    );
    plot.finish()
}

pub fn samples() -> Canvas {
    let mut c = Canvas::points(440.0, 180.0);
    // A ship flies straight ahead, turns around and flies back: 24 points in every second.
    let speed = 24.0;
    let turn_rate = 20_f64.to_radians();
    let [step, straight] = [0.01, 11.0];
    let turning = 180.0 / 20.0;
    let mut position = v(24.0, 24.0);
    let mut path = Vec::new();
    let mut taken = Vec::new();
    let mut last: Option<(f64, f64)> = None;
    let total = 2.0 * straight + turning;
    for time in steps(0.0, total, (total / step) as u32) {
        let angle = turn_rate * (time - straight).clamp(0.0, turning);
        // The two conditions of FlightRecorder.cpp for a sample of the position.
        let due = last.is_none_or(|(then, direction)| {
            time - then > 2.0 || (angle - direction).cos() < 0.995
        });
        if due {
            taken.push(position);
            last = Some((time, angle));
        }
        path.push(position);
        position += unit(angle) * speed * step;
    }
    c.curve(path, Color::Faint);
    for at in taken {
        c.dot(at, Color::Motion);
    }
    c.note(
        v(150.0, 44.0),
        "straight ahead: every two seconds",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        v(268.0, 92.0),
        "in a turn: every six degrees",
        Anchor::Right,
        Color::Neutral,
    );
    c
}

/// An engine works for a while, and nobody writes down a place when it starts and stops.
pub fn corner() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, in seconds", [0.0, 10.0], 2.0),
        Axis::linear("the film is ahead by, in meters", [-0.5, 0.5], 0.25),
    );
    let [begin, end, thrust] = [3.1, 4.3, 10.0];
    let flight = |time: f64| {
        let on = (time - begin).clamp(0.0, end - begin);
        let after = (time - end).max(0.0);
        StateVector {
            position: DVec3::X * (100.0 * time + thrust * on * (0.5 * on + after)),
            velocity: DVec3::X * (100.0 + thrust * on),
        }
    };
    for edge in [begin, end] {
        plot.dashed([(edge, -0.5), (edge, 0.5)], Color::Neutral);
    }
    let samples = [0.0, 2.05, 4.1, 6.15, 8.2, 10.0];
    for pair in samples.windows(2) {
        let [first, last] = [pair[0], pair[1]];
        let ends = [first, last].map(flight);
        let ahead = |time: f64| {
            let film = between(ends, last - first, time - first);
            (time, film.position.x - flight(time).position.x)
        };
        plot.curve(steps(first, last, 80).map(ahead), Color::Orbit);
    }
    for time in samples {
        plot.dot(time, 0.0, Color::Motion);
    }
    plot.label(
        [end, 0.4],
        v(6.0, 0.0),
        "the engine works",
        (Anchor::Left, Color::Neutral),
    );
    plot.finish()
}

pub fn fading() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("distance, in meters", [1, 5]),
        Axis::linear("loudness, in dB", [-45.0, 0.0], 5.0),
    );
    // Up to the point where the program does not play them any more.
    let curve = |fading: Fading, full: f64| {
        steps(1.0, 5.0, 800)
            .map(|x| 10_f64.powf(x))
            .map(move |distance| (distance, decibels(fading.at(distance, full))))
            .take_while(|&(_, loudness)| loudness.is_finite())
    };
    for (reach, name, place, color) in [
        (Reach::Close, "20 m", 1200.0, Color::Orbit),
        (Reach::Medium, "50 m", 890.0, Color::Frame),
        (Reach::Far, "125 m", 2220.0, Color::Motion),
    ] {
        let full = reach.full().unwrap_or_default();
        plot.dashed(curve(Fading::Square, full), color);
        plot.curve(curve(Fading::Nature, full), color);
        plot.label(
            [place, decibels(Fading::Nature.at(place, full))],
            v(7.0, 4.0),
            name,
            (Anchor::Left, color),
        );
    }
    plot.finish()
}

pub fn arrivals() -> Canvas {
    const SOUND: f64 = 340.0;
    const HEIGHT: f64 = 1000.0;
    let mut plot = Plot::new(
        Axis::linear("sent, in seconds", [-6.0, 6.0], 2.0),
        Axis::linear("heard, in seconds", [-4.0, 14.0], 2.0),
    );
    let heard = |mach: f64| {
        let way = move |time: f64| (mach * SOUND * time).hypot(HEIGHT);
        move |time: f64| time + way(time) / SOUND
    };
    // Above the zenith at zero.
    let slow = heard(0.5);
    plot.curve(
        steps(-6.0, 6.0, 200).map(|time| (time, slow(time))),
        Color::Orbit,
    );
    let fast = heard(2.0);
    // The first sound that arrives left the ship when it came nearer with exactly the
    // speed of sound.
    let first = -HEIGHT / (2.0 * SOUND * 3.0_f64.sqrt());
    plot.dashed(
        steps(-6.0, first, 200).map(|time| (time, fast(time))),
        Color::Motion,
    );
    plot.curve(
        steps(first, 6.0, 200).map(|time| (time, fast(time))),
        Color::Motion,
    );
    plot.dot(first, fast(first), Color::Motion);
    for (place, offset, name, look) in [
        (
            [first, fast(first)],
            v(6.0, -10.0),
            "boom",
            (Anchor::Left, Color::Motion),
        ),
        (
            [3.0, fast(3.0)],
            v(-6.0, 6.0),
            "Mach 2",
            (Anchor::Right, Color::Motion),
        ),
        (
            [4.0, slow(4.0)],
            v(6.0, -8.0),
            "Mach 0.5",
            (Anchor::Left, Color::Orbit),
        ),
    ] {
        plot.label(place, offset, name, look);
    }
    plot.finish()
}

pub fn mach_cone() -> Canvas {
    let mut c = Canvas::points(440.0, 206.0);
    // Two sources that have flown for the same time, below and above the speed of sound.
    for (left, speed, name) in [(100.0, 0.6, "Mach 0.6"), (292.0, 2.0, "Mach 2")] {
        let nose = v(left + if speed < 1.0 { 40.0 } else { 118.0 }, 104.0);
        heading(&mut c, v(left + 16.0, 194.0), name);
        for age in [1.0, 2.0, 3.0, 4.0] {
            let reach = 17.0 * age;
            let center = nose - v(speed * reach, 0.0);
            c.circle(center, reach, Color::Orbit);
            c.disc(center, 1.6, Color::Neutral);
        }
        if speed > 1.0 {
            let half: f64 = (1.0_f64 / speed).asin();
            for sign in [1.0, -1.0] {
                c.line(nose, nose - unit(half * sign) * 160.0, Color::Motion);
            }
            c.arc(
                nose,
                46.0,
                [TAU / 2.0 - FRAC_PI_6, TAU / 2.0],
                Color::Motion,
            );
            c.label(nose + v(-31.0, 7.0), "30°", Anchor::Center, Color::Motion);
        }
        ship(&mut c, nose - v(4.0, 0.0), 0.0, 22.0, Color::Neutral);
    }
    c.note(
        v(420.0, 14.0),
        "outside the cone it is silent",
        Anchor::Right,
        Color::Motion,
    );
    c.note(
        v(116.0, 14.0),
        "the sound arrives first",
        Anchor::Center,
        Color::Orbit,
    );
    c
}

/// A line of small text in the style of code.
pub(super) fn code(c: &mut Canvas, at: DVec2, text: &str, color: Color) {
    c.text(
        at,
        text,
        Text {
            anchor: Anchor::Left,
            color,
            font: Font::Mono,
            size: 9.0,
            ..Text::default()
        },
    );
}
