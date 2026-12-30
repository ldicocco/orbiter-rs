//! Appendices B and C: scenario files and settings.

use std::f64::consts::{FRAC_PI_2, TAU};

use orbiter_core::glam::DVec3;

use super::{lines, mono, sans, title};
use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, v};
use crate::orbit::Projection;

/// A scenario with its blocks marked.
pub fn anatomy() -> Canvas {
    let blocks: [(&[&str], &[&str], Color); 7] = [
        (
            &["BEGIN_DESC", "Launch from the Moon.", "END_DESC"],
            &["the text", "in the launchpad"],
            Color::Neutral,
        ),
        (
            &[
                "BEGIN_ENVIRONMENT",
                "  System Sol",
                "  Date MJD 52006.7485",
                "END_ENVIRONMENT",
            ],
            &["the planetary system", "and the date"],
            Color::Orbit,
        ),
        (
            &["BEGIN_FOCUS", "  Ship GL-NT", "END_FOCUS"],
            &["the ship that you fly"],
            Color::Motion,
        ),
        (
            &[
                "BEGIN_CAMERA",
                "  TARGET GL-NT",
                "  MODE Cockpit",
                "END_CAMERA",
            ],
            &["where you look from"],
            Color::Frame,
        ),
        (
            &["BEGIN_HUD", "  TYPE Surface", "END_HUD"],
            &["the head-up display"],
            Color::Other,
        ),
        (
            &["BEGIN_MFD Left", "  TYPE Map", "  REF Moon", "END_MFD"],
            &["a screen of the cockpit,", "one block for each"],
            Color::Other,
        ),
        (
            &[
                "BEGIN_SHIPS",
                "GL-NT:DeltaGlider",
                "  STATUS Landed Moon",
                "  BASE Brighton Beach:4",
                "  HEADING 70.00",
                "END",
                "END_SHIPS",
            ],
            &[
                "all ships and stations,",
                "each from its name",
                "to the word END",
            ],
            Color::Neutral,
        ),
    ];
    let step = 12.0;
    let rows: usize = blocks.iter().map(|(text, _, _)| text.len()).sum();
    let height = rows as f64 * step + blocks.len() as f64 * 8.0 + 10.0;
    let mut c = Canvas::points(440.0, height);
    let mut top = height - 6.0;
    for (text, notes, color) in blocks {
        let bottom = top - text.len() as f64 * step - 2.0;
        c.fill(rectangle(v(60.0, bottom), v(252.0, top)), color, 0.12);
        for (line, row) in text.iter().zip((0..).map(f64::from)) {
            let y = top - 1.0 - (row + 0.5) * step;
            mono(&mut c, v(68.0, y), line, 9.6, Color::Neutral);
        }
        let middle = top.midpoint(bottom) + 7.0 * (notes.len() as f64 - 1.0);
        c.line(
            v(254.0, top.midpoint(bottom)),
            v(270.0, top.midpoint(bottom)),
            color,
        );
        lines(&mut c, v(276.0, middle), notes, Anchor::Left, color);
        top = bottom - 6.0;
    }
    c
}

/// The axes in which a scenario gives the position and the speed of a ship.
pub fn frame() -> Canvas {
    let mut c = Canvas::points(440.0, 270.0);
    let view = Projection {
        azimuth: 0.95,
        elevation: 0.42,
    };
    let center = v(210.0, 118.0);
    // Orbiter's second axis points north, so its third one lies in the plane.
    let place =
        |x: f64, y: f64, z: f64| center + view.place(DVec3::new(x, z, y)) * 92.0;
    let circle = |radius: f64| {
        steps(0.0, TAU, 96).map(move |a| (radius * a.cos(), 0.0, radius * a.sin()))
    };
    c.fill(
        circle(1.55).map(|(x, y, z)| place(x, y, z)),
        Color::Frame,
        0.10,
    );
    c.disc(center, 30.0, Color::Planet);
    let axes = [
        ((1.9, 0.0, 0.0), "x: to the spring", v(-8.0, -12.0)),
        ((0.0, 1.5, 0.0), "y: north of the ecliptic", v(0.0, 10.0)),
        ((0.0, 0.0, 1.9), "z", v(12.0, 0.0)),
    ];
    for ((x, y, z), name, shift) in axes {
        let tip = place(x, y, z);
        c.arrow(center, tip, Color::Frame);
        c.note(tip + shift, name, Anchor::Center, Color::Frame);
    }
    let under = place(1.9, 0.0, 0.0) + v(-8.0, -25.0);
    c.note(under, "equinox", Anchor::Center, Color::Frame);
    // A tilted orbit with a ship on it.
    let tilt = 0.75f64;
    let orbit = |a: f64| {
        let (sin, cos) = a.sin_cos();
        (1.25 * cos, 1.25 * sin * tilt.sin(), 1.25 * sin * tilt.cos())
    };
    let points = steps(0.0, TAU, 120).map(orbit);
    c.stroke(
        points.map(|(x, y, z)| place(x, y, z)),
        Color::Orbit,
        1.4,
        "",
    );
    let (x, y, z) = orbit(2.2);
    let (dx, dy, dz) = orbit(2.2 + FRAC_PI_2);
    let at = place(x, y, z);
    c.arrow(center, at, Color::Orbit);
    c.arrow(
        at,
        place(x + 0.6 * dx, y + 0.6 * dy, z + 0.6 * dz),
        Color::Motion,
    );
    c.dot(at, Color::Neutral);
    c.note(
        center.midpoint(at) + v(12.0, 6.0),
        "RPOS",
        Anchor::Left,
        Color::Orbit,
    );
    let tip = place(x + 0.6 * dx, y + 0.6 * dy, z + 0.6 * dz);
    c.note(tip + v(-2.0, 13.0), "RVEL", Anchor::Left, Color::Motion);
    lines(
        &mut c,
        v(8.0, 34.0),
        &["the plane of the", "Earth's orbit,", "the ecliptic"],
        Anchor::Left,
        Color::Frame,
    );
    c
}

/// The files that belong to a pilot, and those that belong to the program.
pub fn files() -> Canvas {
    let mut c = Canvas::points(440.0, 232.0);
    let columns = [
        (
            6.0,
            "Yours: change them",
            Color::Orbit,
            [
                ("settings.toml", "all settings of the launchpad"),
                ("keymap.cfg", "which key does what"),
                ("Scenarios/", "where flights begin"),
                ("Flights/", "recorded flights"),
            ],
        ),
        (
            226.0,
            "The program's: copy first",
            Color::Neutral,
            [
                ("Config/", "planets, moons, bases"),
                ("Config/Vessels/", "simple ships and stations"),
                ("Meshes/", "shapes"),
                ("Textures/", "pictures of the surfaces"),
            ],
        ),
    ];
    for (left, name, color, rows) in columns {
        title(&mut c, v(left, 218.0), name);
        for ((file, meaning), row) in rows.into_iter().zip((0..).map(f64::from)) {
            let y = 182.0 - row * 48.0;
            let (low, high) = (v(left, y - 19.0), v(left + 208.0, y + 19.0));
            c.fill(rectangle(low, high), color, 0.12);
            mono(&mut c, v(left + 10.0, y + 7.0), file, 10.5, color);
            sans(
                &mut c,
                v(left + 10.0, y - 8.0),
                meaning,
                9.5,
                Anchor::Left,
                Color::Neutral,
            );
        }
    }
    c
}
