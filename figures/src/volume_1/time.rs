//! Dates, clocks and steps.

use std::f64::consts::TAU;

use orbiter_core::bodies::find;
use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::dates::{Date, tt_minus_utc};
use orbiter_core::glam::DVec2;
use orbiter_core::time::SimClock;

use crate::canvas::{Anchor, Canvas, Color, rectangle, ring, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes::planet;

pub fn warp() -> Canvas {
    let period = find("Earth").expect("a body").circular_period(400e3);
    let mut c = Canvas::new(v(-1.35, -1.75), v(9.0, 3.25), 72.0);
    for (power, x) in (3..=5).zip([0.0, 3.1, 6.2]) {
        let center = v(x, 0.0);
        let warp = 10f64.powi(power);
        let step = warp / 60.0;
        planet(&mut c, center, 0.8, 2.6);
        c.curve(ring(center, 1.05), Color::Faint);
        let angle = |i: u32| f64::from(i) * step / period * TAU;
        let shown = ((period / step) as u32).clamp(4, 400);
        let places = (0..=shown).map(|i| center + unit(angle(i)) * 1.05);
        if shown < 40 {
            c.curve(places.clone(), Color::Motion);
        }
        for place in places {
            c.disc(place, c.pt(1.8), Color::Orbit);
        }
        let texts = [
            format!("time warp {warp:.0}"),
            format!("one frame = {step:.0} s"),
        ];
        for (text, y) in texts.iter().zip([-1.33, -1.55]) {
            c.note(center + v(0.0, y), text, Anchor::Center, Color::Neutral);
        }
    }
    c
}

pub fn leap_seconds() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("year", [1970.0, 2030.0], 10.0),
        Axis::linear("seconds ahead of UTC", [0.0, 80.0], 10.0),
    );
    // Leap seconds come at the beginning of a month: one step per month shows them all.
    let months = (1972..2030).flat_map(|year| (1..=12).map(move |month| (year, month)));
    let ahead: Vec<_> = months
        .map(|(year, month)| {
            let time = f64::from(year) + f64::from(month - 1) / 12.0;
            (time, tt_minus_utc(Date::new(year, month, 1).mjd()))
        })
        .collect();
    let stairs = |shift: f64| -> Vec<_> {
        ahead
            .windows(2)
            .filter(|pair| pair[0].1 != pair[1].1)
            .flat_map(|pair| [(pair[1].0, pair[0].1), pair[1]])
            .chain(ahead.last().copied())
            .map(|(time, seconds)| (time, seconds + shift))
            .collect()
    };
    let start = |shift: f64| (1972.0, ahead[0].1 + shift);
    for (shift, color) in [(0.0, Color::Orbit), (-32.184, Color::Frame)] {
        plot.curve([vec![start(shift)], stairs(shift)].concat(), color);
    }
    let end = 2027.38;
    plot.dashed([(end, 0.0), (end, 80.0)], Color::Motion);
    let left = |color| (Anchor::Left, color);
    plot.label(
        [1984.0, 57.0],
        v(-46.0, 23.0),
        "TT: planets move by it",
        left(Color::Orbit),
    );
    plot.label(
        [1984.0, 24.0],
        v(-46.0, 23.0),
        "TAI: atomic clocks",
        left(Color::Frame),
    );
    plot.label(
        [end, 5.0],
        v(-6.0, 0.0),
        "no leap seconds from here on",
        (Anchor::Right, Color::Motion),
    );
    plot.finish()
}

/// The months in the order of the calculation, March first, in groups of 153 days.
pub fn months() -> Canvas {
    const NAMES: [&str; 12] = [
        "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec", "Jan",
        "Feb",
    ];
    let mut c = Canvas::new(v(-0.5, -1.05), v(12.9, 3.4), 44.0);
    // The first of a month is this many days after 1 March.
    let before = |month: i32| (153 * month + 2) / 5;
    for (name, month) in NAMES.into_iter().zip(0..) {
        let at = f64::from(month);
        let (days, color) = match month {
            11 => (28, Color::Motion),
            _ if before(month + 1) - before(month) == 31 => (31, Color::Orbit),
            _ => (30, Color::Frame),
        };
        let height = f64::from(days - 26) / 5.0 * 1.4;
        c.area(rectangle(v(at + 0.06, 0.0), v(at + 0.94, height)), color);
        let middle = at + 0.5;
        c.note(
            v(middle, height / 2.0),
            &days.to_string(),
            Anchor::Center,
            Color::Neutral,
        );
        c.note(v(middle, -0.25), name, Anchor::Center, Color::Neutral);
    }
    for group in 0..2 {
        let from = f64::from(group) * 5.0;
        c.dimension(
            v(from + 0.06, 1.75),
            v(from + 4.94, 1.75),
            "153 days",
            Color::Neutral,
        );
    }
    c.note(v(11.5, 0.85), "or 29", Anchor::Center, Color::Motion);
    c.note(
        v(6.0, -0.75),
        "the pattern 31, 30, 31, 30, 31 repeats, and the irregular month comes last",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// Frames of real time become steps of the simulation.
pub fn step() -> Canvas {
    let mut c = Canvas::new(v(-1.9, -1.35), v(9.2, 3.55), 62.0);
    // Milliseconds at which the picture was ready; one frame took twice as long.
    const FRAMES: [f64; 6] = [0.0, 16.0, 33.0, 67.0, 83.0, 100.0];
    const WARP: f64 = 10.0;
    let x = |milliseconds: f64| milliseconds * 0.065;
    let [real, simulated] = [1.55, 0.0];
    for (y, name) in [(real, "real time"), (simulated, "simulation")] {
        c.arrow(v(-0.3, y), v(7.1, y), Color::Neutral);
        c.note(v(-0.45, y), name, Anchor::Right, Color::Neutral);
    }
    let last = FRAMES.len() - 1;
    let step = [FRAMES[last - 1], FRAMES[last]].map(x);
    c.fill(
        rectangle(v(step[0], simulated - 0.13), v(step[1], simulated + 0.13)),
        Color::Orbit,
        0.35,
    );
    for frame in FRAMES {
        let at = x(frame);
        c.dashed(v(at, real), v(at, simulated), Color::Faint);
        c.dot(v(at, real), Color::Frame);
        c.dot(v(at, simulated), Color::Orbit);
        c.note(
            v(at, real + 0.28),
            &format!("{frame:.0} ms"),
            Anchor::Center,
            Color::Frame,
        );
    }
    for (frame, name) in FRAMES[last - 1..].iter().zip(["now()", "next()"]) {
        let at = x(*frame);
        c.note(v(at, -0.32), name, Anchor::Center, Color::Orbit);
        let time = format!("{:.2} s", frame * WARP / 1e3);
        c.note(v(at, -0.56), &time, Anchor::Center, Color::Neutral);
    }
    c.note(
        v((step[0] + step[1]) / 2.0, -0.95),
        "the world moves",
        Anchor::Center,
        Color::Orbit,
    );
    c.note(
        v(1.6, -0.45),
        "time warp 10",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// What is lost when a small step is added to a large number, 60 times a second.
pub fn rounding() -> Canvas {
    const FRAME: f64 = 1.0 / 60.0;
    const HOUR: u32 = 60 * 60 * 60;
    let start = 365.0 * DAY;
    let mut clock = SimClock::new(MJD_J2000);
    clock.jump_to(MJD_J2000 + 365.0);
    let (mut date, mut seconds) = (clock.date(), start);
    let mut errors = [const { Vec::new() }; 3];
    for frame in 1..=24 * HOUR {
        clock.begin_step(FRAME);
        clock.end_step();
        date += FRAME / DAY;
        seconds += FRAME;
        if frame % (HOUR / 4) == 0 {
            let passed = f64::from(frame) * FRAME;
            let hours = passed / 3600.0;
            let sums = [
                (date - (MJD_J2000 + 365.0)) * DAY,
                seconds - start,
                clock.now() - start,
            ];
            for (errors, sum) in errors.iter_mut().zip(sums) {
                let error = (sum - passed).abs();
                if error > 1e-10 {
                    errors.push((hours, error));
                }
            }
        }
    }
    let mut plot = Plot::new(
        Axis::linear("hours of simulation", [0.0, 24.0], 4.0),
        Axis::log("error of the time, in seconds", [-10, 0]),
    );
    for ((curve, color), (y, text)) in errors
        .into_iter()
        .zip([Color::Motion, Color::Frame, Color::Orbit])
        .zip([
            (0.03, "date in days"),
            (3e-4, "seconds"),
            (3e-9, "the clock, in two parts"),
        ])
    {
        plot.curve(curve, color);
        plot.label([14.0, y], DVec2::ZERO, text, (Anchor::Left, color));
    }
    plot.finish()
}
