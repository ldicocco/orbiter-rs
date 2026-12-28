//! The figures of Chapter 27: bases, their runways and pads, and the orbits of the
//! stations. The coordinates are those of the original's configuration.

use std::f64::consts::TAU;

use orbiter_core::glam::{DVec2, DVec3};

use super::flight::{earth, moon};
use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, ring, steps, v};
use crate::orbit::Projection;
use crate::plot::{Axis, Plot};

/// The bases of the Earth in the order of the table in the chapter: longitude, latitude,
/// and whether there is a runway.
const BASES: [(f64, f64, bool); 34] = [
    (-80.65, 28.58, true),
    (-82.40, 23.00, true),
    (-106.42, 32.94, true),
    (-117.89, 34.92, true),
    (63.33, 45.92, true),
    (136.80, -31.10, true),
    (-52.73, 5.20, false),
    (-44.38, -2.28, false),
    (-75.48, 37.83, false),
    (-96.50, 28.50, false),
    (-120.62, 34.58, false),
    (-15.20, 27.60, false),
    (-3.08, 34.00, false),
    (9.65, 39.50, false),
    (13.90, 54.10, false),
    (40.35, 62.00, false),
    (35.30, 69.30, false),
    (45.80, 48.51, false),
    (34.70, 31.90, false),
    (43.00, 33.50, false),
    (40.21, -2.93, false),
    (20.32, -34.58, false),
    (80.30, 13.80, false),
    (100.30, 41.10, false),
    (111.50, 37.80, false),
    (108.20, 38.60, false),
    (102.30, 28.10, false),
    (126.50, 42.20, false),
    (129.50, 40.50, false),
    (138.50, 51.50, false),
    (131.10, 31.25, false),
    (131.00, 30.40, false),
    (132.50, -1.00, false),
    (-117.83, 35.66, false),
];

/// A number beside a dot.
fn number(c: &mut Canvas, at: DVec2, value: usize, color: Color) {
    let style = Text {
        font: Font::Sans,
        size: 8.5,
        bold: true,
        color,
        ..Text::default()
    };
    c.text(at, &value.to_string(), style);
}

/// All bases on a grid.
pub fn world() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("longitude (degrees)", [-150.0, 150.0], 30.0),
        Axis::linear("latitude (degrees)", [-45.0, 75.0], 15.0),
        v(560.0, 300.0),
    );
    p.dashed([(-150.0, 0.0), (150.0, 0.0)], Color::Neutral);
    for (i, &(x, y, runway)) in BASES.iter().enumerate().take(33) {
        let color = if runway { Color::Motion } else { Color::Orbit };
        let at = p.at(x, y);
        let index = i + 1;
        // Where the dots are close together, the numbers go to different sides.
        let offset = match index {
            2 => v(-9.0, -2.0),
            27 => v(0.0, -10.0),
            4 => v(10.0, 5.0),
            11 => v(-9.0, -2.0),
            25 => v(9.0, 2.0),
            26 => v(-2.0, -10.0),
            28 => v(-9.0, 5.0),
            29 => v(9.0, 0.0),
            31 => v(9.0, 5.0),
            32 => v(7.0, -9.0),
            24 => v(-9.0, 3.0),
            _ => v(0.0, 9.5),
        };
        let c = p.canvas();
        c.dot(at, color);
        number(c, at + offset, index, color);
    }
    p.label(
        [-146.0, -36.0],
        v(0.0, 0.0),
        "red: with a runway",
        (Anchor::Left, Color::Motion),
    );
    p.label(
        [-146.0, -41.5],
        v(0.0, 0.0),
        "blue: launch pads only",
        (Anchor::Left, Color::Orbit),
    );
    p.finish()
}

/// The bases in the desert of California, true to scale.
pub fn california() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("longitude (degrees)", [-121.0, -117.0], 0.5),
        Axis::linear("latitude (degrees)", [34.0, 36.0], 0.5),
        v(560.0, 350.0),
    );
    for (x, y, name, runway, offset, anchor) in [
        (-117.89, 34.92, "Edwards", true, v(8.0, 0.0), Anchor::Left),
        (-118.15, 35.06, "Mojave", false, v(-8.0, 4.0), Anchor::Right),
        (
            -118.08,
            34.63,
            "Palmdale",
            false,
            v(-8.0, 0.0),
            Anchor::Right,
        ),
        (
            -117.69,
            35.69,
            "China Lake",
            false,
            v(8.0, 6.0),
            Anchor::Left,
        ),
        (
            -117.83,
            35.66,
            "Inyokern",
            false,
            v(-8.0, 0.0),
            Anchor::Right,
        ),
        (
            -120.62,
            34.58,
            "Vandenberg",
            false,
            v(8.0, 0.0),
            Anchor::Left,
        ),
    ] {
        let color = if runway { Color::Motion } else { Color::Orbit };
        p.dot(x, y, color);
        p.label([x, y], offset, name, (anchor, Color::Neutral));
    }
    // A degree of longitude at 35 degrees of latitude.
    let degree = earth().radius / 1e3 * TAU / 360.0;
    let width = 100.0 / (degree * 35f64.to_radians().cos());
    let (from, to) = (p.at(-120.8, 35.75), p.at(-120.8 + width, 35.75));
    p.canvas().dimension(from, to, "100 km", Color::Neutral);
    p.finish()
}

/// The Cape: both runways, the pads and the VOR, with north up, in kilometers.
pub fn cape() -> Canvas {
    let mut c = Canvas::new(v(-16.0, -19.0), v(41.0, 27.0), 13.6);
    for x in steps(-15.0, 20.0, 7) {
        c.stroke([v(x, -19.0), v(x, 8.0)], Color::Faint, 0.6, "");
    }
    for y in steps(-15.0, 5.0, 4) {
        c.stroke([v(-16.0, y), v(25.0, y)], Color::Faint, 0.6, "");
    }
    // East and north; the original's file counts south and east, in meters.
    let runways = [
        ([-2.880, 1.150], [-5.435, 5.600], ["33", "15"]),
        ([9.525, -13.930], [7.118, -12.048], ["31", "13"]),
    ];
    for (one, two, names) in runways {
        let ends = [one, two].map(|[x, y]| v(x, y));
        let along = (ends[1] - ends[0]).normalize();
        c.stroke(ends, Color::Neutral, 6.0, "");
        c.stroke(ends, Color::Paper, 0.9, "4 4");
        for (end, name, side) in [(ends[0], names[0], -1.0), (ends[1], names[1], 1.0)] {
            let at = end + along * side * 0.75;
            c.label(at, name, Anchor::Center, Color::Motion);
        }
    }
    c.note(v(-4.9, 2.4), "5,131 m", Anchor::Right, Color::Neutral);
    c.note(
        v(-4.9, 1.4),
        "ILS 134.20 at both ends",
        Anchor::Right,
        Color::Neutral,
    );
    c.note(
        v(9.6, -12.2),
        "3,055 m, ILS 132.60",
        Anchor::Left,
        Color::Neutral,
    );
    let pads = v(-2.3, -7.0);
    c.fill(
        rectangle(pads - v(0.35, 0.35), pads + v(0.35, 0.35)),
        Color::Frame,
        1.0,
    );
    c.note(
        pads + v(0.8, 0.45),
        "ten landing pads,",
        Anchor::Left,
        Color::Frame,
    );
    c.note(
        pads + v(0.8, -0.45),
        "VTOL 128.10 to 132.75",
        Anchor::Left,
        Color::Frame,
    );
    let beacon = v(11.05, -16.77);
    c.dot(beacon, Color::Other);
    c.circle(beacon, 0.45, Color::Other);
    c.note(
        beacon + v(0.8, 0.0),
        "VOR KSCX, 112.70",
        Anchor::Left,
        Color::Other,
    );
    c.dot(v(0.0, 0.0), Color::Orbit);
    c.note(
        v(0.6, 0.0),
        "the position of the base",
        Anchor::Left,
        Color::Orbit,
    );
    c.dimension(v(-10.5, -17.4), v(-5.5, -17.4), "5 km", Color::Neutral);
    c.arrow(v(22.5, 3.0), v(22.5, 6.0), Color::Neutral);
    c.note(v(22.5, 6.8), "north", Anchor::Center, Color::Neutral);
    c
}

/// Brighton Beach on the Moon, with its six pads, in meters.
pub fn brighton() -> Canvas {
    let mut c = Canvas::new(v(-430.0, -265.0), v(860.0, 530.0), 0.65);
    c.fill(
        rectangle(v(-430.0, -265.0), v(430.0, 265.0)),
        Color::Ground,
        0.22,
    );
    // South and east in the original's file.
    for (south, east, frequency) in [
        (200.0, 0.0, "132.20"),
        (100.0, -173.21, "132.30"),
        (-100.0, -173.21, "132.40"),
        (-200.0, 0.0, "132.50"),
        (-100.0, 173.21, "132.60"),
        (100.0, 173.21, "132.70"),
    ] {
        let at = v(east, -south);
        c.disc(at, 40.0, Color::Neutral);
        c.stroke(ring(at, 32.0), Color::Sun, 1.6, "");
        let index = ["132.20", "132.30", "132.40", "132.50", "132.60", "132.70"]
            .iter()
            .position(|f| *f == frequency)
            .map_or(0, |i| i + 1);
        c.label(at, &index.to_string(), Anchor::Center, Color::Paper);
        let (offset, anchor) = if east < 0.0 {
            (v(-52.0, 0.0), Anchor::Right)
        } else {
            (v(52.0, 0.0), Anchor::Left)
        };
        c.label(
            at + offset,
            &format!("{frequency} MHz"),
            anchor,
            Color::Neutral,
        );
    }
    for (south, east) in [
        (142.0, 0.0),
        (-142.0, 0.0),
        (71.0, 122.98),
        (-71.0, -122.98),
        (-71.0, 122.98),
        (71.0, -122.98),
    ] {
        let at = v(east, -south);
        let out = at.normalize();
        c.stroke([v(0.0, 0.0), at], Color::Neutral, 4.0, "");
        let (near, far) = (at - out * 20.0, at + out * 20.0);
        let side = out.perp() * 20.0;
        c.fill(
            [near - side, far - side, far + side, near + side],
            Color::Orbit,
            0.6,
        );
    }
    c.disc(v(0.0, 0.0), 14.0, Color::Neutral);
    c.dimension(
        v(-400.0, -235.0),
        v(-300.0, -235.0),
        "100 m",
        Color::Neutral,
    );
    c.arrow(v(390.0, 150.0), v(390.0, 215.0), Color::Neutral);
    c.note(v(390.0, 236.0), "north", Anchor::Center, Color::Neutral);
    c
}

/// A circle in space whose axis leans by `tilt` toward the angle `turn`.
fn loop_in_space(tilt: f64, node: f64, radius: f64) -> impl Iterator<Item = DVec3> {
    steps(0.0, TAU, 160).map(move |t| {
        let (sin, cos) = t.sin_cos();
        let flat = DVec3::new(cos, sin * tilt.cos(), sin * tilt.sin()) * radius;
        let (s, c) = node.sin_cos();
        DVec3::new(flat.x * c - flat.y * s, flat.x * s + flat.y * c, flat.z)
    })
}

/// Draws the parts of a loop that a ball of radius `ball` does not hide.
fn visible(
    c: &mut Canvas,
    view: Projection,
    points: impl Iterator<Item = DVec3>,
    ball: f64,
    color: Color,
) {
    let shown: Vec<_> = points
        .filter(|p| view.depth(*p) > 0.0 || view.place(*p).length() > ball)
        .map(|p| view.place(p))
        .collect();
    for piece in shown.chunk_by(|a, b| a.distance(*b) < 0.15 * ball.max(1.0)) {
        c.curve(piece.iter().copied(), color);
    }
}

/// The orbits of the two stations of the Earth, true to scale.
pub fn planes() -> Canvas {
    let mut c = Canvas::new(v(-2.3, -1.3), v(4.6, 2.6), 121.0);
    let view = Projection {
        azimuth: 0.9,
        elevation: 0.32,
    };
    c.disc(v(0.0, 0.0), 1.0, Color::Planet);
    visible(
        &mut c,
        view,
        loop_in_space(0.0, 0.0, 1.002),
        1.0,
        Color::Paper,
    );
    let radius = earth().radius;
    let iss = loop_in_space(51.59f64.to_radians(), 0.3, 6.7347e6 / radius);
    let mir = loop_in_space(26.94f64.to_radians(), -0.4, 6.671e6 / radius);
    visible(&mut c, view, iss, 1.0, Color::Frame);
    visible(&mut c, view, mir, 1.0, Color::Motion);
    c.arrow(v(0.0, 0.95), v(0.0, 1.24), Color::Neutral);
    c.note(v(0.06, 1.2), "north", Anchor::Left, Color::Neutral);
    c.label(v(-1.18, 0.86), "ISS: 364 km,", Anchor::Right, Color::Frame);
    c.label(
        v(-1.18, 0.74),
        "51.6° to the equator",
        Anchor::Right,
        Color::Frame,
    );
    c.label(v(1.18, -0.62), "Mir: 306 km,", Anchor::Left, Color::Motion);
    c.label(
        v(1.18, -0.74),
        "26.9° to the equator",
        Anchor::Left,
        Color::Motion,
    );
    c.note(v(0.0, -0.62), "equator", Anchor::Center, Color::Paper);
    c
}

/// The station of the Moon on its way over the poles, true to scale.
pub fn lunar_orbit() -> Canvas {
    let mut c = Canvas::new(v(-2.15, -1.42), v(4.3, 2.84), 128.0);
    let view = Projection {
        azimuth: -0.6,
        elevation: 0.3,
    };
    c.disc(v(0.0, 0.0), 1.0, Color::Ground);
    visible(
        &mut c,
        view,
        loop_in_space(0.0, 0.0, 1.002),
        1.0,
        Color::Paper,
    );
    let station = 2.238e6 / moon().radius;
    let circle: Vec<_> = loop_in_space(90f64.to_radians(), 0.35, station).collect();
    visible(&mut c, view, circle.iter().copied(), 1.0, Color::Orbit);
    let at = view.place(circle[18]);
    c.circle(at, 0.05, Color::Orbit);
    c.dot(at, Color::Orbit);
    c.label(at + v(0.12, 0.06), "Luna-OB1", Anchor::Left, Color::Orbit);
    let minutes = moon().circular_period(2.238e6 - moon().radius) / 60.0;
    let height = format!("500 km high, {minutes:.0} minutes");
    c.note(at + v(0.12, -0.05), &height, Anchor::Left, Color::Neutral);
    // Brighton Beach.
    let (longitude, latitude) = (-33.4375f64.to_radians(), 41.125f64.to_radians());
    let base = DVec3::new(
        latitude.cos() * longitude.cos(),
        latitude.cos() * longitude.sin(),
        latitude.sin(),
    );
    let at = view.place(base);
    c.dot(at, Color::Motion);
    c.label(
        at + v(0.07, 0.0),
        "Brighton Beach",
        Anchor::Left,
        Color::Motion,
    );
    c.arrow(v(0.0, 0.96), v(0.0, 1.32), Color::Neutral);
    c.note(v(0.05, 1.3), "north", Anchor::Left, Color::Neutral);
    c.note(v(0.0, -0.42), "equator", Anchor::Center, Color::Paper);
    c
}
