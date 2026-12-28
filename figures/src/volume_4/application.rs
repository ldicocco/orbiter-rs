//! Part II: the application around the simulation.

use std::f64::consts::{FRAC_PI_6, TAU};

use orbiter_core::bodies::find;
use orbiter_core::glam::DVec2;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, steps, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, planet, ship};

pub fn launchpad() -> Canvas {
    let mut c = Canvas::points(440.0, 262.0);
    c.panel(v(8.0, 8.0), v(432.0, 254.0), Color::Paper, Color::Neutral);
    // The row of tabs.
    for (i, name) in ["Scenarios", "Options", "Plugins", "Display", "About"]
        .into_iter()
        .enumerate()
    {
        let left = 20.0 + 80.0 * i as f64;
        let (fill, bold) = match i {
            0 => (Color::Faint, true),
            _ => (Color::Paper, false),
        };
        c.panel(v(left, 222.0), v(left + 74.0, 244.0), fill, Color::Neutral);
        c.text(
            v(left + 37.0, 233.0),
            name,
            Text {
                size: 9.5,
                bold,
                ..Text::default()
            },
        );
    }
    // The tree of scenarios.
    c.panel(v(20.0, 44.0), v(180.0, 212.0), Color::Paper, Color::Faint);
    for (i, (indent, name, mark)) in [
        (0.0, "Continue the last flight", Some(Color::Frame)),
        (0.0, "▾ First flights", None),
        (12.0, "Into orbit", None),
        (12.0, "Docking at the ISS", Some(Color::Orbit)),
        (12.0, "To the Moon", None),
        (0.0, "▸ Delta-glider", None),
        (0.0, "▸ Space Shuttle Atlantis", None),
        (0.0, "▸ Quicksaves", None),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 200.0 - 19.0 * i as f64;
        if mark == Some(Color::Orbit) {
            c.fill(
                rectangle(v(22.0, y - 8.5), v(178.0, y + 8.5)),
                Color::Orbit,
                0.2,
            );
        }
        c.text(
            v(28.0 + indent, y),
            name,
            Text {
                anchor: Anchor::Left,
                color: match mark {
                    Some(Color::Frame) => Color::Frame,
                    _ => Color::Neutral,
                },
                size: 9.5,
                ..Text::default()
            },
        );
    }
    // The picture and the description of the chosen scenario.
    c.fill(
        rectangle(v(192.0, 118.0), v(420.0, 212.0)),
        Color::Glass,
        1.0,
    );
    let middle = v(306.0, 165.0);
    c.disc(middle, 6.0, Color::Paper);
    c.circle(middle, 26.0, Color::Phosphor);
    c.dashed(v(210.0, 135.0), middle, Color::Phosphor);
    ship(&mut c, v(226.0, 140.0), 0.35, 24.0, Color::Paper);
    for (i, line) in [
        "The Delta-glider is 40 km behind the station.",
        "Dock at port 1.",
        "User Manual, Chapter 10",
    ]
    .into_iter()
    .enumerate()
    {
        c.text(
            v(192.0, 104.0 - 16.0 * i as f64),
            line,
            Text {
                anchor: Anchor::Left,
                color: match i {
                    2 => Color::Orbit,
                    _ => Color::Neutral,
                },
                size: 9.5,
                ..Text::default()
            },
        );
    }
    for (left, right, text, fill) in [
        (260.0, 336.0, "Start paused", Color::Paper),
        (344.0, 420.0, "Start", Color::Faint),
    ] {
        c.panel(v(left, 18.0), v(right, 38.0), fill, Color::Neutral);
        c.text(
            v(f64::midpoint(left, right), 28.0),
            text,
            Text {
                size: 9.5,
                bold: fill == Color::Faint,
                ..Text::default()
            },
        );
    }
    c
}

pub fn change_the_date() -> Canvas {
    let mut c = Canvas::points(440.0, 190.0);
    let radius = 26.0;
    let orbit = 48.0;
    // The date moves on by five hours: the planet turns by 75 degrees, and the ship flies
    // three times around and a little more.
    let turn = 75_f64.to_radians();
    let start = 20_f64.to_radians();
    for (i, (name, surface, end)) in [
        ("elements", false, start + 3.0 * TAU + 2.3),
        ("fixed state", false, start),
        ("fixed to the surface", true, start + turn),
    ]
    .into_iter()
    .enumerate()
    {
        let center = v(75.0 + 145.0 * i as f64, 92.0);
        heading(&mut c, center + v(0.0, 82.0), name);
        planet(&mut c, center, radius, 0.0);
        let distance = if surface { radius + 7.0 } else { orbit };
        if !surface {
            c.circle(center, orbit, Color::Faint);
        }
        for (angle, color) in [(start, Color::Neutral), (start + turn, Color::Frame)] {
            c.line(
                center + unit(angle) * (radius - 9.0),
                center + unit(angle) * radius,
                color,
            );
        }
        let from = center + unit(start) * distance;
        let to = center + unit(end) * distance;
        c.circle(from, 5.0, Color::Neutral);
        c.dot(to, Color::Motion);
        match i {
            0 => c.turn(center, orbit + 10.0, [start, start + 2.3], Color::Orbit),
            2 => c.turn(center, radius + 19.0, [start, start + turn], Color::Frame),
            _ => {}
        }
        let explanation = [
            "it flies on",
            "it waits in space",
            "it turns with the planet",
        ][i];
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

pub fn fading() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("distance, in meters", [0, 4]),
        Axis::linear("loudness, in dB", [-80.0, 0.0], 20.0),
    );
    // The distances up to which XRSound plays a sound with its full volume.
    for (full, name, place, color) in [
        (20.0, "20 m", 70.0, Color::Orbit),
        (50.0, "50 m", 330.0, Color::Frame),
        (125.0, "125 m", 1500.0, Color::Motion),
    ] {
        let loudness = move |distance: f64| -40.0 * (distance / full).max(1.0).log10();
        plot.curve(
            steps(0.0, 4.0, 200)
                .map(|x| 10_f64.powf(x))
                .map(|distance| (distance, loudness(distance)))
                .take_while(|&(_, loudness)| loudness >= -80.0),
            color,
        );
        plot.label(
            [place, loudness(place)],
            v(-8.0, -4.0),
            name,
            (Anchor::Right, color),
        );
    }
    let natural = |distance: f64| -20.0 * (distance / 125.0).max(1.0).log10();
    plot.dashed(
        steps(2.0, 4.0, 60).map(|x| (10_f64.powf(x), natural(10_f64.powf(x)))),
        Color::Neutral,
    );
    plot.label(
        [2200.0, natural(2200.0)],
        v(6.0, 8.0),
        "in nature",
        (Anchor::Left, Color::Neutral),
    );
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
