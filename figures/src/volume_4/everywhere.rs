//! Part IV: the way to other systems, and the end.

use std::f64::consts::TAU;

use orbiter_core::constants::DAY;
use orbiter_core::elements::{Elements, Orbit};

use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, v};
use crate::plot::{Axis, Plot};

const MONTHS: &str = include_str!("../../../volume-4/code/measured/ch15_months.txt");
const LINES: &str = include_str!("../../../volume-4/code/measured/ch16_lines.txt");
const RECORDINGS: &str = include_str!("../../../volume-4/code/output/ch16_moon.txt");

/// The numbers at the end of a line of a table, from the first one to the last one.
fn numbers(line: &str) -> Vec<f64> {
    let words = line.split_whitespace().rev();
    let mut numbers: Vec<_> = words
        .map_while(|word| word.replace(',', "").parse().ok())
        .collect();
    numbers.reverse();
    numbers
}

/// How large the original is, how much of it is in files that we have ported, and how
/// large our own code is.
pub fn lines_of_code() -> Canvas {
    const LEFT: f64 = 162.0;
    const HEIGHT: f64 = 19.0;
    /// The lines that are one point wide.
    const SCALE: f64 = 400.0;
    let rows = LINES.lines().filter_map(|line| {
        let name = line.get(..28)?.trim_end();
        let numbers = numbers(line.get(28..)?);
        match numbers[..] {
            [_, all, _, part, _] if name != "all" => Some((name, all, part, false)),
            [_, all, _, tests] if name != "all" => Some((name, all, tests, true)),
            _ => None,
        }
    });
    let rows: Vec<_> = rows.collect();
    let mut c = Canvas::points(442.0, 22.0 * rows.len() as f64 + 44.0);
    let mut y = 22.0 * rows.len() as f64 + 32.0;
    let mut was_ours = false;
    for (name, all, part, is_ours) in rows {
        if is_ours && !was_ours {
            y -= 12.0;
        }
        was_ours = is_ours;
        let [color, part_color] = if is_ours {
            [Color::Orbit, Color::Motion]
        } else {
            [Color::Neutral, Color::Orbit]
        };
        let corner = v(LEFT, y - HEIGHT / 2.0);
        let opacity = if is_ours { 0.8 } else { 0.3 };
        c.fill(
            rectangle(corner, corner + v(all / SCALE, HEIGHT)),
            color,
            opacity,
        );
        c.fill(
            rectangle(corner, corner + v(part / SCALE, HEIGHT)),
            part_color,
            0.8,
        );
        c.note(v(LEFT - 6.0, y), name, Anchor::Right, Color::Neutral);
        let thousands = if all < 1e3 {
            format!("{all}")
        } else {
            format!("{:.0},000", all / 1e3)
        };
        let end = v(LEFT + 6.0 + all / SCALE, y);
        c.note(end, &thousands, Anchor::Left, Color::Neutral);
        y -= 22.0;
    }
    let keys = [
        ("lines of the original", Color::Neutral, 0.3),
        ("in ported files; our own", Color::Orbit, 0.8),
        ("our tests", Color::Motion, 0.8),
    ];
    for (row, (name, color, opacity)) in (0_u32..).zip(keys) {
        let y = 58.0 - 16.0 * f64::from(row);
        let corners = rectangle(v(250.0, y - 4.0), v(258.0, y + 4.0));
        c.fill(corners, color, opacity);
        c.note(v(264.0, y), name, Anchor::Left, Color::Neutral);
    }
    c
}

/// How far our ships are from recorded ones at the end of a coast, for three models of
/// the gravity.
pub fn recordings() -> Canvas {
    const LEFT: f64 = 178.0;
    const GROUND: f64 = 34.0;
    /// The width of a factor of ten.
    const DECADE: f64 = 30.0;
    const ROW: f64 = 24.0;
    let table = RECORDINGS
        .lines()
        .skip(2)
        .take_while(|line| !line.is_empty());
    let rows: Vec<_> = table
        .filter_map(|line| {
            let [flight, ship] = [line.get(..20)?.trim_end(), line.get(21..28)?.trim()];
            let [hours, ball, _, bulge, _, model] = numbers(line.get(28..)?)[..] else {
                return None;
            };
            let time = if hours < 1.0 {
                format!("{:.0} min", hours * 60.0)
            } else {
                format!("{hours:.0} h")
            };
            let name = format!("{ship}, {flight}, {time}");
            Some((name, [ball, bulge, model]))
        })
        .collect();
    let height = GROUND + ROW * rows.len() as f64;
    let mut c = Canvas::points(LEFT + 8.0 * DECADE + 28.0, height + 28.0);
    let x = |meters: f64| LEFT + (meters.log10() + 1.0) * DECADE;
    for (meters, name) in [
        (0.1, "10 cm"),
        (1e1, "10 m"),
        (1e3, "1 km"),
        (1e5, "100 km"),
        (1e7, "10,000 km"),
    ] {
        c.dashed(v(x(meters), GROUND), v(x(meters), height), Color::Faint);
        let place = v(x(meters), GROUND - 10.0);
        c.note(place, name, Anchor::Center, Color::Neutral);
    }
    c.line(v(LEFT, GROUND), v(x(1e7), GROUND), Color::Neutral);
    let colors = [Color::Orbit, Color::Motion, Color::Amber];
    for (number, (name, meters)) in (0_u32..).zip(&rows) {
        let y = height - ROW * (f64::from(number) + 0.5);
        c.note(v(LEFT - 8.0, y), name, Anchor::Right, Color::Neutral);
        // Side by side, or one dot would hide another one.
        for ((meters, color), up) in meters.iter().zip(colors).zip([5.0, 0.0, -5.0]) {
            c.dot(v(x(*meters), y + up), color);
        }
    }
    let names = ["ball", "J₂ to J₄", "whole model"];
    for ((name, color), place) in names.into_iter().zip(colors).zip([0.0, 60.0, 132.0])
    {
        c.dot(v(LEFT + 60.0 + place, height + 16.0), color);
        let place = v(LEFT + 68.0 + place, height + 16.0);
        c.note(place, name, Anchor::Left, Color::Neutral);
    }
    c
}

/// How much the original has changed in each month, and how much of it we have ported.
pub fn months() -> Canvas {
    const WIDTH: f64 = 16.0;
    const HEIGHT: f64 = 5.0;
    const LEFT: f64 = 40.0;
    const GROUND: f64 = 30.0;
    let mut c = Canvas::points(LEFT + 24.0 * WIDTH + 12.0, 178.0);
    for count in [10.0, 20.0] {
        let y = GROUND + count * HEIGHT;
        c.dashed(v(LEFT, y), v(LEFT + 24.0 * WIDTH, y), Color::Faint);
        c.note(
            v(LEFT - 8.0, y),
            &format!("{count}"),
            Anchor::Right,
            Color::Neutral,
        );
    }
    let rows = MONTHS.lines().filter_map(|line| {
        let mut words = line.split_whitespace();
        let month = words.next().filter(|word| word.starts_with("20"))?;
        let mut count = || words.next()?.parse::<f64>().ok();
        Some((month, count()?, count()?))
    });
    for (number, (month, all, ported)) in (0_u32..).zip(rows) {
        let x = LEFT + f64::from(number) * WIDTH;
        for (count, color, opacity) in
            [(all, Color::Neutral, 0.3), (ported, Color::Orbit, 0.8)]
        {
            let corners = rectangle(
                v(x + 2.0, GROUND),
                v(x + WIDTH - 2.0, GROUND + count * HEIGHT),
            );
            c.fill(corners, color, opacity);
        }
        if let Some(year) = month.strip_suffix("-01") {
            c.line(v(x, GROUND), v(x, GROUND - 16.0), Color::Neutral);
            c.note(
                v(x + 6.0, GROUND - 11.0),
                year,
                Anchor::Left,
                Color::Neutral,
            );
        }
    }
    c.line(
        v(LEFT, GROUND),
        v(LEFT + 24.0 * WIDTH, GROUND),
        Color::Neutral,
    );
    let keys = [
        ("all commits", Color::Neutral, 0.3, 166.0),
        ("in files that we have ported", Color::Orbit, 0.8, 150.0),
    ];
    for (name, color, opacity, y) in keys {
        let corners = rectangle(v(LEFT + 10.0, y - 4.0), v(LEFT + 18.0, y + 4.0));
        c.fill(corners, color, opacity);
        c.note(v(LEFT + 24.0, y), name, Anchor::Left, Color::Neutral);
    }
    c
}

/// How fast a moon like Europa goes away from its planet around its lowest point: what
/// the original's old curve said, and what it did.
pub fn radial_speed() -> Canvas {
    const INTERVAL: f64 = 100.0;
    const PERIOD: f64 = 3.551 * DAY;
    let elements = Elements {
        semi_major_axis: 6.711e8,
        eccentricity: 0.0094,
        ..Elements::default()
    };
    let mu = (TAU / PERIOD).powi(2) * elements.semi_major_axis.powi(3);
    let orbit = Orbit::new(elements, mu);
    let mut plot = Plot::sized(
        Axis::linear("time, in seconds", [-200.0, 200.0], INTERVAL),
        Axis::linear("away from the planet, in m/s", [-0.6, 0.6], 0.2),
        v(420.0, 230.0),
    );
    let speed = |time| {
        let state = orbit.state_at(time);
        state.position.normalize().dot(state.velocity)
    };
    let distance = |time| orbit.state_at(time).position.length();
    let samples = steps(-2.0, 2.0, 4).map(|number| number * INTERVAL);
    let ends: Vec<_> = samples.collect();
    for pair in ends.windows(2) {
        let [start, end] = [pair[0], pair[1]];
        let moved = (distance(end) - distance(start)) / INTERVAL;
        plot.curve([(start, moved), (end, moved)], Color::Motion);
    }
    for time in ends {
        plot.dot(time, speed(time), Color::Orbit);
    }
    plot.function(speed, Color::Orbit);
    plot.label(
        [60.0, speed(60.0)],
        v(-10.0, 10.0),
        "what it said",
        (Anchor::Right, Color::Orbit),
    );
    plot.label(
        [-150.0, speed(-150.0)],
        v(26.0, -11.0),
        "what it did",
        (Anchor::Center, Color::Motion),
    );
    plot.finish()
}
