//! Figures for the chapter about performance. Their numbers come from the tables that
//! `tools/measure.py` writes.

use orbiter_core::glam::DVec2;

use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, unit, v};
use crate::plot::{Axis, Plot};

const FRAMES: &str = include_str!("../../../volume-4/code/measured/ch13_frames.txt");
const SHIPS: &str = include_str!("../../../volume-4/code/measured/ch13_many_ships.txt");
const SHIPS_BEFORE: &str =
    include_str!("../../../volume-4/code/measured/ch13_many_ships_before.txt");

/// The typical time of a part of a frame, in milliseconds.
fn typical(part: &str) -> f64 {
    let mut rests = FRAMES.lines().filter_map(|line| line.strip_prefix(part));
    let word = rests.next().and_then(|rest| rest.split_whitespace().next());
    word.and_then(|word| word.parse().ok()).expect("a time")
}

/// Who works on which frame at the same time.
pub fn lanes() -> Canvas {
    let mut c = Canvas::points(468.0, 158.0);
    let parts = [
        ("main world", typical("the main world"), 2),
        ("renderer", typical("the renderer"), 1),
        ("graphics\nprocessor", typical("the graphics processor"), 0),
    ];
    let period = parts[2].1;
    let left = 106.0;
    let scale = 356.0 / (4.0 * period);
    for (row, (name, time, ahead)) in (0_u32..).zip(parts) {
        let y = 122.0 - 38.0 * f64::from(row);
        c.note(v(left - 8.0, y), name, Anchor::Right, Color::Neutral);
        for turn in 0..4 {
            let start = left + f64::from(turn) * period * scale;
            let number = turn + ahead + 1;
            let color =
                [Color::Orbit, Color::Motion, Color::Amber][number as usize % 3];
            let corners = rectangle(
                v(start + 0.8, y - 13.0),
                v(start + time * scale - 0.8, y + 13.0),
            );
            c.fill(corners, color, 0.55);
            c.note(
                v(start + 0.5 * time * scale, y),
                &number.to_string(),
                Anchor::Center,
                Color::Neutral,
            );
        }
    }
    let axis = 22.0;
    c.arrow(v(left, axis), v(466.0, axis), Color::Neutral);
    for turn in 0..=4 {
        let x = left + f64::from(turn) * period * scale;
        c.dashed(v(x, axis), v(x, 142.0), Color::Faint);
        c.note(
            v(x, axis - 11.0),
            &format!("{:.0}", f64::from(turn) * period),
            Anchor::Center,
            Color::Neutral,
        );
    }
    c.note(v(66.0, axis), "ms", Anchor::Center, Color::Neutral);
    c
}

/// How the time of a step grows with the number of ships.
pub fn ships() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("ships", [0, 3]),
        Axis::log("time of a step, in milliseconds", [-2, 3]),
    );
    for (name, table, color, place, anchor) in [
        (
            "before",
            SHIPS_BEFORE,
            Color::Motion,
            v(-9.0, 6.0),
            Anchor::Right,
        ),
        ("now", SHIPS, Color::Orbit, v(9.0, -8.0), Anchor::Left),
    ] {
        let rows = table.lines().filter_map(|line| {
            let mut words = line.split_whitespace();
            let count: f64 = words.next()?.parse().ok()?;
            let time: f64 = words.nth(1)?.parse().ok()?;
            Some((count, time * 1e-3))
        });
        let rows: Vec<_> = rows.collect();
        for &(count, time) in &rows {
            plot.dot(count, time, color);
        }
        let (count, time) = rows[7];
        plot.label([count, time], place, name, (anchor, color));
        plot.curve(rows, color);
    }
    plot.finish()
}

/// Boxes in a line, and how far the first one has to look.
pub fn sweep() -> Canvas {
    let mut c = Canvas::points(400.0, 176.0);
    let boxes = [
        (20.0, 74.0, 150.0, 128.0),
        (64.0, 108.0, 122.0, 160.0),
        (118.0, 40.0, 196.0, 88.0),
        (206.0, 96.0, 280.0, 140.0),
        (300.0, 60.0, 380.0, 118.0),
    ];
    let end = boxes[0].2;
    c.fill(rectangle(v(20.0, 24.0), v(end, 170.0)), Color::Faint, 0.25);
    for (number, (x, y, right, up)) in (1..).zip(boxes) {
        let color = match number {
            1 => Color::Orbit,
            2 | 3 => Color::Motion,
            _ => Color::Neutral,
        };
        c.panel(v(x, y), v(right, up), Color::Paper, color);
        c.note(
            0.5 * v(x + right, y + up),
            &number.to_string(),
            Anchor::Center,
            color,
        );
        c.dashed(v(x, 24.0), v(x, y), color);
        c.dot(v(x, 24.0), color);
    }
    c.line(v(end, 24.0), v(end, 170.0), Color::Orbit);
    c.arrow(v(6.0, 24.0), v(396.0, 24.0), Color::Neutral);
    c.note(v(388.0, 12.0), "x", Anchor::Center, Color::Neutral);
    c
}

/// Where the light of the air is looked up along a line that grazes the Earth.
pub fn air_steps() -> Canvas {
    const RADIUS: f64 = 300.0;
    const AIR: f64 = 62.0;
    const LOWEST: f64 = 9.0;
    const COUNT: u32 = 12;
    let mut c = Canvas::points(440.0, 126.0);
    let half = ((RADIUS + AIR).powi(2) - (RADIUS + LOWEST).powi(2)).sqrt();
    // The picture is squeezed from left to right, so that both halves fit.
    let squeeze = 98.0 / half;
    for (title, center, is_new) in [("before", 108.0, false), ("now", 332.0, true)] {
        let place = |x: f64, y: f64| v(center + squeeze * x, y - RADIUS + 22.0);
        let arc = |radius: f64, reach: f64| {
            let most = (reach / radius).asin();
            steps(-most, most, 40).map(move |angle| {
                let DVec2 { x, y } = radius * unit(angle);
                place(y, x)
            })
        };
        c.curve(arc(RADIUS, half), Color::Frame);
        let top: Vec<_> = arc(RADIUS + AIR, half).collect();
        c.curve(top, Color::Cyan);
        let along = |part: f64| {
            let way = if is_new {
                let root = 2.0 * part - 1.0;
                root * root.abs()
            } else {
                1.0 - 2.0 * (1.0 - part).powi(2)
            };
            place(half * way, RADIUS + LOWEST)
        };
        c.line(along(0.0), along(1.0), Color::Neutral);
        for part in steps(0.0, 1.0, COUNT) {
            let at = along(part);
            c.line(at - v(0.0, 5.0), at + v(0.0, 5.0), Color::Motion);
        }
        c.note(v(center, 118.0), title, Anchor::Center, Color::Neutral);
        c.note(
            place(0.0, RADIUS - 11.0),
            "Earth",
            Anchor::Center,
            Color::Frame,
        );
        c.note(
            place(0.0, RADIUS + 0.7 * AIR),
            "air",
            Anchor::Center,
            Color::Cyan,
        );
    }
    c
}
