//! Part IV: performance and the way to other systems.

use crate::canvas::{Anchor, Canvas, Color, rectangle, v};
use crate::plot::{Axis, Plot};

pub fn budget() -> Canvas {
    let mut c = Canvas::points(440.0, 168.0);
    let left = 14.0;
    let scale = 412.0 / 17.0;
    let at = |milliseconds: f64, y: f64| v(left + milliseconds * scale, y);
    // A goal for one frame of a display with 120 pictures in a second.
    let mut from = 0.0;
    for (name, time, color) in [
        ("physics", 2.0, Color::Motion),
        ("planets", 1.7, Color::Frame),
        ("MFDs", 1.4, Color::Amber),
        ("scene", 1.9, Color::Orbit),
        ("spare", 1.33, Color::Faint),
    ] {
        let to = from + time;
        c.fill(rectangle(at(from, 90.0), at(to, 126.0)), color, 0.55);
        c.note(
            at(from + time / 2.0, 108.0),
            name,
            Anchor::Center,
            Color::Neutral,
        );
        from = to;
    }
    for (time, text) in [
        (8.33, "120 frames per second"),
        (16.67, "60 frames per second"),
    ] {
        c.line(at(time, 40.0), at(time, 138.0), Color::Neutral);
        c.note(
            at(time, 148.0) + v(if time > 10.0 { 6.0 } else { 0.0 }, 0.0),
            &format!("{time:.1} ms"),
            if time > 10.0 {
                Anchor::Right
            } else {
                Anchor::Center
            },
            Color::Neutral,
        );
        c.note(at(time - 0.25, 58.0), text, Anchor::Right, Color::Neutral);
    }
    c.arrow(at(0.0, 40.0), at(17.3, 40.0), Color::Neutral);
    for time in 0..=17 {
        c.line(
            at(f64::from(time), 37.0),
            at(f64::from(time), 43.0),
            Color::Neutral,
        );
        if time % 5 == 0 {
            c.note(
                at(f64::from(time), 26.0),
                &time.to_string(),
                Anchor::Center,
                Color::Neutral,
            );
        }
    }
    c.note(
        at(8.33, 10.0),
        "milliseconds",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn force_evaluations() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("ships", [0.0, 100.0], 20.0),
        Axis::linear("evaluations of all forces in a frame", [0.0, 1400.0], 200.0),
    );
    // The number of stages of the methods in BodyIntegrator.cpp.
    for (name, stages, color) in [
        ("RK2", 2.0, Color::Neutral),
        ("RK4", 4.0, Color::Orbit),
        ("RK6", 8.0, Color::Frame),
        ("RK8", 13.0, Color::Motion),
    ] {
        plot.curve([(0.0, 0.0), (100.0, 100.0 * stages)], color);
        plot.label(
            [84.0, 84.0 * stages],
            v(-6.0, 9.0),
            name,
            (Anchor::Right, color),
        );
    }
    plot.finish()
}

pub fn lines_of_code() -> Canvas {
    let mut c = Canvas::points(440.0, 214.0);
    // Lines in .cpp, .c and .h files at the pinned commit.
    let rows = [
        ("The core: Src/Orbiter", 89_050.0, Color::Orbit),
        ("Ships: Src/Vessel", 43_948.0, Color::Motion),
        ("Lua: Src/Module", 23_081.0, Color::Amber),
        ("Headers: Orbitersdk/include", 21_715.0, Color::Neutral),
        ("Planets: Src/Celbody", 20_035.0, Color::Frame),
        ("Plugins: Src/Plugin", 19_457.0, Color::Cyan),
    ];
    let widest = 236.0 / rows[0].1;
    for (i, (name, lines, color)) in rows.into_iter().enumerate() {
        let y = 190.0 - 34.0 * i as f64;
        let corner = v(150.0, y - 10.0);
        c.fill(
            rectangle(corner, corner + v(lines * widest, 20.0)),
            color,
            0.6,
        );
        c.note(v(144.0, y), name, Anchor::Right, Color::Neutral);
        c.note(
            v(156.0 + lines * widest, y),
            &format!("{:.0},000", lines / 1e3),
            Anchor::Left,
            Color::Neutral,
        );
    }
    c.line(v(150.0, 2.0), v(150.0, 206.0), Color::Neutral);
    c
}
