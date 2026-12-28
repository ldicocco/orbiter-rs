//! Chapter 5: dates and time warp.

use std::f64::consts::TAU;

use orbiter_core::bodies::find;

use super::ships::FULL_GLIDER;
use super::{mono, title};
use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, unit, v};
use crate::orbit::Ellipse;
use crate::plot::{Axis, Plot};
use crate::shapes::{planet, ship};

/// The box in the upper right corner of the screen, enlarged.
pub fn clock() -> Canvas {
    let mut c = Canvas::points(440.0, 172.0);
    let [low, high] = [v(92.0, 48.0), v(338.0, 130.0)];
    c.panel(low, high, Color::Glass, Color::Neutral);
    let rows = [
        "Sat Apr 07 17:57:51 2001",
        "MJD 52006.7485",
        "Sim      125s",
    ];
    for (text, row) in rows.iter().zip((0..).map(f64::from)) {
        mono(
            &mut c,
            v(104.0, 114.0 - row * 24.0),
            text,
            14.0,
            Color::Paper,
        );
    }
    let sign = v(234.0, 66.0);
    c.panel(
        sign - v(14.0, 8.0),
        sign + v(14.0, 8.0),
        Color::Glass,
        Color::Faint,
    );
    for x in [-6.0, 3.0] {
        let tip = sign + v(x + 6.0, 0.0);
        c.fill(
            [sign + v(x, 5.0), sign + v(x, -5.0), tip],
            Color::Paper,
            1.0,
        );
    }
    mono(&mut c, v(254.0, 66.0), "10x", 14.0, Color::Paper);
    let notes = [
        (
            v(216.0, 160.0),
            v(216.0, 126.0),
            Anchor::Center,
            "date and universal time",
        ),
        (
            v(86.0, 90.0),
            v(102.0, 90.0),
            Anchor::Right,
            "days since 1858",
        ),
        (
            v(150.0, 22.0),
            v(150.0, 56.0),
            Anchor::Center,
            "seconds since the start",
        ),
        (
            v(300.0, 22.0),
            v(268.0, 56.0),
            Anchor::Left,
            "time runs ten",
        ),
    ];
    for (from, to, anchor, text) in notes {
        let gap = match anchor {
            Anchor::Center => v(0.0, 9.0 * (to.y - from.y).signum()),
            Anchor::Left => v(-2.0, 8.0),
            Anchor::Right => v(2.0, 0.0),
        };
        c.line(from + gap, to, Color::Motion);
        c.note(from, text, anchor, Color::Motion);
    }
    c.note(v(300.0, 8.0), "times faster", Anchor::Left, Color::Motion);
    c
}

/// How long the player waits for a revolution, the Moon and Mars.
pub fn waiting() -> Canvas {
    let period = find("Earth").expect("a body").circular_period(400e3);
    let trips = [
        (period, "an orbit: 92 min", Color::Orbit),
        (3.0 * 86_400.0, "to the Moon: 3 days", Color::Frame),
        (259.0 * 86_400.0, "to Mars: 259 days", Color::Motion),
    ];
    let mut plot = Plot::sized(
        Axis::log("time warp", [0, 5]),
        Axis::log("you wait, in seconds", [-2, 8]),
        v(440.0, 300.0),
    );
    for (seconds, name) in
        [(60.0, "a minute"), (3600.0, "an hour"), (86_400.0, "a day")]
    {
        plot.dashed([(1.0, seconds), (1e5, seconds)], Color::Faint);
        let end = (Anchor::Right, Color::Neutral);
        plot.label([1e5, seconds], v(-4.0, 8.0), name, end);
    }
    for (duration, name, color) in trips {
        let line = [1.0, 1e5].map(|warp| (warp, duration / warp));
        plot.curve(line, color);
        plot.label([1.0, duration], v(3.0, 8.0), name, (Anchor::Left, color));
        for exponent in 0..=5 {
            let warp = 10f64.powi(exponent);
            plot.dot(warp, duration / warp, color);
        }
    }
    plot.finish()
}

/// Where a ship in a low orbit is, picture by picture, at three time warps.
pub fn frame_steps() -> Canvas {
    let earth = find("Earth").expect("a body");
    let (period, altitude) = (earth.circular_period(400e3), 400e3);
    let mut c = Canvas::points(440.0, 190.0);
    let radius = 58.0;
    let inner = radius * earth.radius / (earth.radius + altitude);
    for (warp, column) in [1e3, 1e4, 1e5].into_iter().zip((0..).map(f64::from)) {
        let center = v(74.0 + column * 146.0, 104.0);
        planet(&mut c, center, inner, 0.6);
        c.circle(center, radius, Color::Faint);
        let step = warp / 60.0;
        let angle = TAU * step / period;
        let count = (period / step).round() as u32;
        let places =
            (0..count).map(|i| center + unit(1.2 + angle * f64::from(i)) * radius);
        for place in places {
            c.disc(place, if count > 100 { 1.2 } else { 3.2 }, Color::Orbit);
        }
        let name = ["1,000", "10,000", "100,000"][column as usize];
        let style = Text {
            font: Font::Sans,
            size: 12.0,
            bold: true,
            ..Text::default()
        };
        c.text(center + v(0.0, 76.0), &format!("{name}x"), style);
        let text = match step {
            s if s < 100.0 => format!("{s:.0} seconds per picture"),
            s => format!("{:.0} minutes per picture", s / 60.0),
        };
        c.note(center - v(0.0, 76.0), &text, Anchor::Center, Color::Neutral);
        let each = format!("{:.0} pictures per revolution", period / step);
        c.note(center - v(0.0, 92.0), &each, Anchor::Center, Color::Neutral);
    }
    c
}

/// The orbit after a burn of 100 m/s that ends a quarter of a second too late.
pub fn late() -> Canvas {
    const DELAY: f64 = 0.25;
    // The Delta-glider's main engines in the complex flight model, the default.
    const ACCELERATION: f64 = 3.2e5 / FULL_GLIDER;
    let earth = find("Earth").expect("a body");
    let (mu, low) = (earth.mu(), earth.radius + 300e3);
    let orbit = |extra: f64| {
        let speed = earth.circular_speed(300e3) + extra;
        let a = 1.0 / (2.0 / low - speed * speed / mu);
        Ellipse {
            a,
            e: 1.0 - low / a,
        }
    };
    let scale = 70.0 / earth.radius;
    let mut c = Canvas::points(440.0, 250.0);
    let center = v(150.0, 125.0);
    planet(&mut c, center, earth.radius * scale, 0.7);
    title(&mut c, v(282.0, 236.0), "Highest point");
    let cases = [
        (None, "as planned", Color::Neutral),
        (Some(1.0), "late at 1x", Color::Orbit),
        (Some(10.0), "late at 10x", Color::Frame),
        (Some(100.0), "late at 100x", Color::Motion),
    ];
    for ((warp, name, color), row) in cases.into_iter().zip((0..).map(f64::from)) {
        let extra = warp.map_or(0.0, |warp: f64| ACCELERATION * DELAY * warp);
        let path = orbit(100.0 + extra);
        let width = if warp.is_none() { 1.0 } else { 1.8 };
        c.stroke(path.points().map(|p| center + p * scale), color, width, "");
        let y = 212.0 - row * 42.0;
        c.fill(rectangle(v(282.0, y - 2.0), v(300.0, y + 2.0)), color, 1.0);
        c.note(v(308.0, y), name, Anchor::Left, color);
        let height = (path.a * (1.0 + path.e) - earth.radius) / 1e3;
        let text = format!("{height:.0} km, +{extra:.0} m/s");
        let text = if warp.is_none() {
            format!("{height:.0} km")
        } else {
            text
        };
        c.note(v(308.0, y - 15.0), &text, Anchor::Left, Color::Neutral);
    }
    let start = center + v(low * scale, 0.0);
    ship(&mut c, start, TAU / 4.0, 18.0, Color::Neutral);
    c.note(start + v(14.0, -4.0), "burn", Anchor::Left, Color::Neutral);
    c
}
