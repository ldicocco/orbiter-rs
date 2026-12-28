//! Chapter 15: the bulge, the lumps, and what they do to orbits.

use std::f64::consts::TAU;

use orbiter_core::bodies::find;
use orbiter_core::constants::DAY;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::frames::{Place, turn};
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::harmonics::Harmonics;
use orbiter_core::integrators::{Method, falling};
use orbiter_golden::gravity_file;

use crate::canvas::{Anchor, Canvas, Color, ring, steps, unit, v};
use crate::contour::Grid;
use crate::plot::{Axis, Plot};

/// The field of the Earth (0) or the Moon (1), up to degree 10.
fn field(body: usize) -> Harmonics {
    Harmonics::parse(&gravity_file(body), 10).expect("a file")
}

/// How far a wave lifts a place, for the sine of its angle.
type Shape = fn(f64) -> f64;

/// Four waves: what they would make of a ball, many times too large.
pub fn waves() -> Canvas {
    let mut c = Canvas::new(v(-1.6, -2.15), v(13.25, 3.65), 50.0);
    // Legendre's functions of the angle from the pole; the last wave goes around the pole.
    let shapes: [(&str, &str, Shape); 4] = [
        ("degree 2, order 0", "from the side", |x| {
            -(3.0 * x * x - 1.0) / 2.0
        }),
        ("degree 3, order 0", "from the side", |x| {
            (5.0 * x.powi(3) - 3.0 * x) / 2.0
        }),
        ("degree 4, order 0", "from the side", |x| {
            (35.0 * x.powi(4) - 30.0 * x * x + 3.0) / 8.0
        }),
        ("degree 2, order 2", "from above the pole", |x| {
            2.0 * x * x - 1.0
        }),
    ];
    for ((name, view, shape), column) in shapes.into_iter().zip(0..) {
        let center = v(f64::from(column) * 3.35, 0.0);
        let outline: Vec<_> = steps(0.0, TAU, 180)
            .map(|angle| center + unit(angle) * (1.0 + 0.2 * shape(angle.sin())))
            .collect();
        c.fill(outline, Color::Planet, 0.5);
        c.stroke(
            ring(center, 1.0).collect::<Vec<_>>(),
            Color::Neutral,
            0.8,
            "4 3",
        );
        if column < 3 {
            c.dashed(center - v(0.0, 1.35), center + v(0.0, 1.35), Color::Neutral);
        } else {
            c.dot(center, Color::Neutral);
        }
        c.note(center - v(0.0, 1.6), name, Anchor::Center, Color::Orbit);
        c.note(center - v(0.0, 1.92), view, Anchor::Center, Color::Neutral);
    }
    c
}

/// How high the sea would stand over the ellipsoid, from the waves up to degree 10.
pub fn geoid() -> Canvas {
    // The ellipsoid has waves of its own, and they do not count: those of WGS 84.
    const ELLIPSOID: [f64; 3] = [1.082_629_821e-3, 0.0, -2.370_912e-6];
    let field = field(0);
    let ellipsoid = Harmonics::zonal(6.378_137e6, field.mu, &ELLIPSOID);
    let height = |place: DVec2| {
        let position = DVec3::from(Place {
            longitude: place.x.to_radians(),
            latitude: place.y.to_radians(),
            radius: 6.371e6,
        });
        // The potential is lower where the sea is higher.
        (ellipsoid.sum(position).0 - field.sum(position).0) / 9.81
    };
    let mut plot = Plot::sized(
        Axis::linear("longitude, in degrees", [-180.0, 180.0], 30.0),
        Axis::linear("latitude, in degrees", [-90.0, 90.0], 30.0),
        v(640.0, 350.0),
    );
    let grid = Grid::new(height, [v(-180.0, -89.0), v(180.0, 89.0)], 120);
    for step in -5..=4 {
        let color = match step {
            ..0 => Color::Orbit,
            0 => Color::Neutral,
            1.. => Color::Motion,
        };
        for curve in grid.contour(f64::from(step) * 20.0) {
            let curve = curve.into_iter().map(|p| plot.at(p.x, p.y));
            let curve: Vec<_> = curve.collect();
            plot.canvas().stroke(curve, color, 0.8, "");
        }
    }
    for (x, y, name) in [
        (79.0, 3.0, "Indian Ocean"),
        (148.0, -5.0, "New Guinea"),
        (-22.0, 62.0, "Iceland"),
        (-85.0, 58.0, "Hudson Bay"),
    ] {
        let text = format!("{name} {:+.0} m", height(v(x, y))).replace('-', "−");
        let center = plot.at(x, y) + v(0.0, 13.0);
        let half = v(2.6 * text.chars().count() as f64, 6.5);
        plot.canvas()
            .panel(center - half, center + half, Color::Paper, Color::Paper);
        plot.dot(x, y, Color::Neutral);
        let style = (Anchor::Center, Color::Neutral);
        plot.label([x, y], v(0.0, 13.0), &text, style);
    }
    plot.finish()
}

/// Where geostationary satellites go if nobody holds them.
pub fn stationary() -> Canvas {
    const STEP: f64 = 3600.0;
    const DAYS: u32 = 1200;
    let earth = find("Earth").expect("a body");
    let (field, mu, rate) = (field(0), earth.mu(), TAU / earth.rotation);
    let bulge = |radius: f64| 1.5 * 1.0826e-3 * (field.radius / radius).powi(2);
    let radius = (0..10).fold(4.2e7, |radius, _| {
        (mu * (1.0 + bulge(radius)) / (rate * rate)).cbrt()
    });
    let mut plot = Plot::new(
        Axis::linear("days", [0.0, f64::from(DAYS)], 200.0),
        Axis::linear("longitude, in degrees", [-180.0, 180.0], 45.0),
    );
    for (start, color) in [
        (0.0_f64, Color::Orbit),
        (40.0, Color::Frame),
        (75.1, Color::Motion),
        (-105.3, Color::Motion),
        (-150.0, Color::Other),
        (-85.0, Color::Frame),
    ] {
        let (sin, cos) = start.to_radians().sin_cos();
        let mut ship = StateVector {
            position: DVec3::new(cos, 0.0, sin) * radius,
            velocity: DVec3::new(-sin, 0.0, cos) * (radius * rate),
        };
        let path: Vec<_> = (0..DAYS * 24)
            .map(|step| {
                let time = f64::from(step) * STEP;
                let pull = falling(|part, position| {
                    let axes = turn(DVec3::Y * (rate * (time + part)));
                    let lumps = field.sum(axes.inverse() * position).1;
                    pull(-position, mu) + axes * lumps
                });
                ship = Method::Rk8.step(ship, STEP, pull);
                let time = time + STEP;
                let place = turn(-DVec3::Y * (rate * time)) * ship.position;
                (time / DAY, place.z.atan2(place.x).to_degrees())
            })
            .step_by(24)
            .collect();
        plot.curve(path, color);
    }
    for (longitude, shift, text) in
        [(75.0, 11.0, "75° east"), (-105.0, -11.0, "105° west")]
    {
        let style = (Anchor::Left, Color::Motion);
        plot.label([12.0, longitude], v(0.0, shift), text, style);
    }
    plot.finish()
}

/// The lowest height of satellites that begin 100 km above the Moon.
pub fn around_the_moon() -> Canvas {
    const STEP: f64 = 120.0;
    const DAYS: u32 = 90;
    let moon = find("Moon").expect("a body");
    let (field, mu) = (field(1), moon.mu());
    let rate = TAU / moon.rotation;
    let mut plot = Plot::new(
        Axis::linear("days", [0.0, f64::from(DAYS)], 10.0),
        Axis::linear("lowest height of the orbit, in km", [0.0, 100.0], 20.0),
    );
    for (inclination, place, color) in [
        (11.0_f64, [10.5, 40.0], Color::Motion),
        (45.0, [46.0, 55.0], Color::Other),
        (86.0, [66.0, 93.0], Color::Orbit),
    ] {
        let orbit = Elements {
            semi_major_axis: moon.radius + 100e3,
            eccentricity: 0.001,
            inclination: inclination.to_radians(),
            node: 1.0,
            ..Elements::default()
        };
        let mut ship = Orbit::new(orbit, mu).state_at(0.0);
        let path: Vec<_> = (0..DAYS * 720)
            .map(|step| {
                let time = f64::from(step) * STEP;
                let pull = falling(|part, position| {
                    let axes = turn(DVec3::Y * (rate * (time + part)));
                    let lumps = field.sum(axes.inverse() * position).1;
                    pull(-position, mu) + axes * lumps
                });
                ship = Method::Rk8.step(ship, STEP, pull);
                let elements = Orbit::from_state(ship, mu).elements;
                let lowest = elements.semi_major_axis * (1.0 - elements.eccentricity);
                ((time + STEP) / DAY, (lowest - moon.radius) / 1e3)
            })
            .take_while(|(_, height)| *height > 0.0)
            .step_by(60)
            .collect();
        plot.curve(path, color);
        plot.label(
            place,
            DVec2::ZERO,
            &format!("{inclination:.0}°"),
            (Anchor::Center, color),
        );
    }
    plot.finish()
}

pub fn bulge() -> Canvas {
    let mut c = Canvas::new(v(-3.1, -1.9), v(6.2, 3.9), 92.0);
    let globe = ring(DVec2::ZERO, 1.0).map(|p| p * v(1.15, 0.9));
    c.fill(globe, Color::Planet, 0.5);
    c.curve(ring(DVec2::ZERO, 0.9), Color::Faint);
    c.dashed(v(0.0, -1.5), v(0.0, 1.6), Color::Neutral);
    c.dashed(v(-2.6, 0.0), v(2.6, 0.0), Color::Neutral);
    let tilt = 0.62;
    let along = unit(tilt);
    c.line(along * -2.5, along * 2.5, Color::Orbit);
    for side in [1.0, -1.0] {
        let ship = along * 2.1 * side;
        c.dot(ship, Color::Orbit);
        // The bulge pulls toward the equator, off the line to the center.
        c.arrow(ship, ship - along * side * 0.75, Color::Neutral);
        c.arrow(ship, ship - v(0.0, side * 0.5), Color::Motion);
    }
    let normal = along.perp();
    c.arrow(DVec2::ZERO, normal * 1.6, Color::Orbit);
    c.label(
        normal * 1.6 + v(-0.12, 0.1),
        "𝐡",
        Anchor::Center,
        Color::Orbit,
    );
    c.turn(DVec2::ZERO, 1.35, [0.0, tilt], Color::Frame);
    c.label(unit(tilt / 2.0) * 1.52, "𝑖", Anchor::Center, Color::Frame);
    c.note(v(0.08, 1.7), "axis", Anchor::Left, Color::Neutral);
    c.note(v(-2.65, 0.14), "equator", Anchor::Left, Color::Neutral);
    c.note(v(1.85, 0.62), "pull of the", Anchor::Left, Color::Motion);
    c.note(v(1.85, 0.45), "bulge", Anchor::Left, Color::Motion);
    c.note(
        v(-2.95, -1.7),
        "the orbit, seen from its edge",
        Anchor::Left,
        Color::Orbit,
    );
    c
}

pub fn node_drift() -> Canvas {
    const J2: f64 = 1.0826e-3;
    const EQUATOR: f64 = 6.378_137e6;
    let earth = find("Earth").expect("a body");
    let mut plot = Plot::new(
        Axis::linear("inclination, in degrees", [0.0, 180.0], 30.0),
        Axis::linear("drift of the node, in degrees per day", [-9.0, 9.0], 3.0),
    );
    let drift = |altitude: f64, inclination: f64| {
        let radius = EQUATOR + altitude;
        let rate = (earth.mu() / radius.powi(3)).sqrt();
        let precession = -1.5
            * J2
            * rate
            * (EQUATOR / radius).powi(2)
            * inclination.to_radians().cos();
        precession.to_degrees() * DAY
    };
    for (altitude, color) in [
        (400e3, Color::Orbit),
        (800e3, Color::Frame),
        (2_000e3, Color::Other),
    ] {
        plot.function(|inclination| drift(altitude, inclination), color);
    }
    let year = 360.0 / 365.2422;
    plot.dashed([(0.0, year), (180.0, year)], Color::Sun);
    let station = 51.64;
    plot.dot(station, drift(400e3, station), Color::Motion);
    let left = |color| (Anchor::Left, color);
    plot.label(
        [station, drift(400e3, station)],
        v(8.0, -8.0),
        "ISS",
        left(Color::Motion),
    );
    plot.label(
        [4.0, year],
        v(0.0, 9.0),
        "once a year: the orbit follows the Sun",
        left(Color::Sun),
    );
    plot.label(
        [128.0, 6.2],
        v(-10.0, 0.0),
        "400 km",
        (Anchor::Right, Color::Orbit),
    );
    plot.label([150.0, 4.6], DVec2::ZERO, "800 km", left(Color::Frame));
    plot.label([155.0, 2.6], DVec2::ZERO, "2000 km", left(Color::Other));
    plot.finish()
}
