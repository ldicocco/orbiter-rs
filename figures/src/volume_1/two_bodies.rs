//! Parts I and II, and Appendix E: one body around another.

use std::f64::consts::{FRAC_PI_2, PI, SQRT_2, TAU};

use orbiter_core::bodies::find;
use orbiter_core::glam::{DMat3, DVec2, DVec3};
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::integrators::{Method, Motion, Rate, falling};

use crate::canvas::{Anchor, Canvas, Color, ring, steps, unit, v};
use crate::orbit::{Ellipse, Projection, eccentric_anomaly, fall, path};
use crate::plot::{Axis, Plot};
use crate::shapes::planet;

pub fn cannonball() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -3.05), v(5.4, 4.6), 100.0);
    planet(&mut c, DVec2::ZERO, 1.0, 0.8);
    let top = v(0.0, 1.18);
    c.fill([v(-0.16, 0.96), top, v(0.16, 0.96)], Color::Ground, 1.0);
    let circular = top.y.recip().sqrt();
    // Too slow: the ball comes down. The speeds are fractions of the circular one.
    for speed in [0.45, 0.65, 0.8, 0.9] {
        let path = fall(top, v(speed * circular, 0.0), 0.01).map(|[r, _]| r);
        c.curve(path.take_while(|r| r.length() > 0.985), Color::Motion);
    }
    let around = |speed: f64, count: usize| {
        fall(top, v(speed * circular, 0.0), 0.02)
            .map(|[r, _]| r)
            .take(count)
    };
    c.curve(ring(DVec2::ZERO, top.y), Color::Orbit);
    c.curve(around(1.18, 900), Color::Orbit);
    c.curve(around(SQRT_2, 170).take_while(|r| r.x < 2.75), Color::Frame);
    c.arrow(top, top + v(0.62, 0.0), Color::Neutral);
    c.note(v(-0.98, -1.12), "around", Anchor::Center, Color::Orbit);
    c.note(v(-1.8, -1.95), "faster:", Anchor::Right, Color::Orbit);
    c.note(v(-1.8, -2.1), "an ellipse", Anchor::Right, Color::Orbit);
    c.note(v(2.05, 0.9), "faster still:", Anchor::Left, Color::Frame);
    c.note(v(2.05, 0.75), "never back", Anchor::Left, Color::Frame);
    c.note(v(1.24, 0.42), "too slow", Anchor::Left, Color::Motion);
    c
}

pub fn drop_below_the_tangent() -> Canvas {
    let mut c = Canvas::new(v(-0.75, 5.95), v(7.4, 3.6), 78.0);
    let radius = 9.0;
    let ground = |angle: f64| unit(FRAC_PI_2 - angle) * radius;
    c.fill(
        steps(-0.12, 0.85, 40)
            .map(ground)
            .chain([v(0.0, 5.0), v(-0.75, 5.95)]),
        Color::Planet,
        0.35,
    );
    let start = v(0.0, radius);
    let reach = 5.0;
    let straight = v(reach, radius);
    c.dashed(start, straight + v(0.9, 0.0), Color::Neutral);
    let below = straight.normalize() * radius;
    c.line(start, start * 0.6, Color::Neutral);
    c.line(below, straight * 0.6, Color::Neutral);
    c.label(
        start * 0.71 + v(-0.1, 0.0),
        "𝑅",
        Anchor::Right,
        Color::Neutral,
    );
    c.label(
        straight * 0.72 + v(0.15, 0.0),
        "𝑅",
        Anchor::Left,
        Color::Neutral,
    );
    c.dimension(straight, below, "4.9 m", Color::Motion);
    c.dimension(
        v(0.0, radius + 0.28),
        v(reach, radius + 0.28),
        "7.9 km",
        Color::Orbit,
    );
    c.curve(
        steps(0.0, (reach / radius).atan(), 40).map(ground),
        Color::Orbit,
    );
    c.arrow(start, start + v(1.5, 0.0), Color::Orbit);
    c.dot(start, Color::Neutral);
    c.dot(below, Color::Orbit);
    c.note(
        v(0.2, 8.55),
        "one second later the ground is",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(
        v(0.2, 8.34),
        "as far below the straight line",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(v(0.2, 8.13), "as the ball", Anchor::Left, Color::Neutral);
    c
}

pub fn wells() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("distance 𝑟, in units of ℎ²/μ", [0.0, 6.0], 1.0),
        Axis::linear("energy, in units of μ²/ℎ²", [-0.6, 0.4], 0.2),
    );
    let effective = |r: f64| 0.5 / (r * r) - 1.0 / r;
    plot.function(effective, Color::Neutral);
    plot.dashed([(0.0, 0.0), (6.0, 0.0)], Color::Frame);
    // Turning points: the roots of E r² + r - 1/2 = 0.
    let roots = |energy: f64| {
        let root = (1.0 + 2.0 * energy).sqrt();
        [
            (-1.0 + root) / (2.0 * energy),
            (-1.0 - root) / (2.0 * energy),
        ]
    };
    let [low, high] = roots(-0.25);
    plot.curve([(low, -0.25), (high, -0.25)], Color::Orbit);
    plot.dot(low, -0.25, Color::Orbit);
    plot.dot(high, -0.25, Color::Orbit);
    let [closest, _] = roots(0.2);
    plot.curve([(closest, 0.2), (6.0, 0.2)], Color::Motion);
    plot.dot(closest, 0.2, Color::Motion);
    plot.dot(1.0, -0.5, Color::Other);
    let left = |color| (Anchor::Left, color);
    plot.label([1.0, -0.5], v(12.0, -8.0), "circle", left(Color::Other));
    plot.label(
        [1.9, -0.25],
        v(0.0, 9.0),
        "ellipse: between two distances",
        left(Color::Orbit),
    );
    plot.label(
        [3.0, 0.0],
        v(0.0, 9.0),
        "parabola: just enough",
        left(Color::Frame),
    );
    plot.label(
        [2.0, 0.2],
        v(0.0, 9.0),
        "hyperbola: comes once and leaves",
        left(Color::Motion),
    );
    plot.finish()
}

pub fn barycenter() -> Canvas {
    let [earth, moon] = ["Earth", "Moon"].map(|name| find(name).expect("a body"));
    let distance = moon.orbit.expect("an orbit").semi_major_axis;
    let offset = distance * moon.mass / (earth.mass + moon.mass) / earth.radius;
    let mut c = Canvas::new(v(-1.35, -1.3), v(7.6, 2.6), 76.0);
    planet(&mut c, DVec2::ZERO, 1.0, PI * 0.75);
    let center = v(offset, 0.0);
    c.curve(ring(center, offset), Color::Orbit);
    c.dashed(DVec2::ZERO, v(4.2, 0.0), Color::Neutral);
    c.dashed(v(4.6, 0.0), v(5.6, 0.0), Color::Neutral);
    c.line(v(4.2, -0.12), v(4.36, 0.12), Color::Neutral);
    c.line(v(4.42, -0.12), v(4.58, 0.12), Color::Neutral);
    planet(&mut c, v(5.6, 0.0), moon.radius / earth.radius, PI * 0.75);
    c.dot(DVec2::ZERO, Color::Neutral);
    c.dot(center, Color::Motion);
    c.arrow(v(1.55, 0.75), center + v(0.05, 0.06), Color::Motion);
    let text = format!(
        "barycenter, {:.0} km from the center",
        offset * earth.radius / 1e3
    );
    c.note(v(1.6, 0.8), &text, Anchor::Left, Color::Motion);
    c.note(
        v(1.6, -0.75),
        "the Earth's center goes around it",
        Anchor::Left,
        Color::Orbit,
    );
    c.note(v(1.6, -0.95), "once a month", Anchor::Left, Color::Orbit);
    c.note(v(5.6, -0.48), "Moon", Anchor::Center, Color::Neutral);
    c.note(v(4.4, 0.28), "60 radii", Anchor::Center, Color::Neutral);
    c
}

pub fn areas() -> Canvas {
    let orbit = Ellipse { a: 2.4, e: 0.6 };
    let mut c = Canvas::new(v(-4.4, -2.15), v(5.8, 4.3), 96.0);
    // Twelve equal parts of the period; every other one is filled.
    for part in 0..12 {
        let mean = |fraction: f64| (f64::from(part) + fraction) / 12.0 * TAU;
        let arc = steps(0.0, 1.0, 24).map(|t| orbit.at_mean(mean(t)));
        if part % 2 == 0 {
            c.area([DVec2::ZERO].into_iter().chain(arc), Color::Orbit);
        }
        c.dot(orbit.at_mean(mean(0.0)), Color::Orbit);
    }
    c.curve(orbit.points(), Color::Orbit);
    for angle in [0.0, PI] {
        let from = orbit.at_true(angle);
        // Speeds at the apsides are in the ratio of the distances, turned around.
        let speed = 1.5 / orbit.radius(angle) * (1.0 - orbit.e);
        c.arrow(from, from + orbit.heading(angle) * speed, Color::Motion);
    }
    c.disc(DVec2::ZERO, 0.14, Color::Planet);
    c.note(v(1.05, -0.2), "fast", Anchor::Left, Color::Motion);
    c.note(v(-3.92, 0.22), "slow", Anchor::Right, Color::Motion);
    c
}

pub fn anomalies() -> Canvas {
    let orbit = Ellipse { a: 2.0, e: 0.55 };
    let center = v(-orbit.a * orbit.e, 0.0);
    let mut c = Canvas::new(v(-3.45, -2.2), v(5.0, 4.5), 100.0);
    c.stroke(ring(center, orbit.a), Color::Faint, 1.4, "");
    c.curve(orbit.points(), Color::Orbit);
    c.line(
        center - v(orbit.a, 0.0),
        center + v(orbit.a + 0.2, 0.0),
        Color::Faint,
    );
    let eccentric = 1.15;
    let mean = eccentric - orbit.e * f64::sin(eccentric);
    let ship = orbit.at_eccentric(eccentric);
    let above = center + unit(eccentric) * orbit.a;
    let clock = center + unit(mean) * orbit.a;
    c.dashed(above, v(above.x, 0.0), Color::Neutral);
    c.line(center, above, Color::Frame);
    c.line(DVec2::ZERO, ship, Color::Orbit);
    c.line(center, clock, Color::Motion);
    c.turn(center, 0.62, [0.0, eccentric], Color::Frame);
    c.turn(center, 1.3, [0.0, mean], Color::Motion);
    c.turn(DVec2::ZERO, 0.24, [0.0, ship.y.atan2(ship.x)], Color::Orbit);
    c.label(
        center + unit(0.95) * 0.76,
        "𝐸",
        Anchor::Center,
        Color::Frame,
    );
    c.label(
        center + unit(0.27) * 1.42,
        "𝑀",
        Anchor::Center,
        Color::Motion,
    );
    c.label(unit(0.42) * 0.4, "ν", Anchor::Center, Color::Orbit);
    c.disc(DVec2::ZERO, 0.09, Color::Planet);
    c.dot(center, Color::Neutral);
    c.dot(ship, Color::Orbit);
    c.dot(above, Color::Frame);
    c.dot(clock, Color::Motion);
    c.note(ship + v(-0.1, -0.02), "ship", Anchor::Right, Color::Orbit);
    c.note(
        clock + v(0.09, 0.06),
        "clock hand",
        Anchor::Left,
        Color::Motion,
    );
    c.note(
        center + v(0.0, -0.17),
        "center",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(v(0.0, -0.22), "focus", Anchor::Center, Color::Neutral);
    c
}

pub fn kepler_equation() -> Canvas {
    let degrees = "mean anomaly 𝑀 (time since periapsis), in degrees";
    let mut plot = Plot::new(
        Axis::linear(degrees, [0.0, 360.0], 45.0),
        Axis::linear("eccentric anomaly 𝐸, in degrees", [0.0, 360.0], 90.0),
    );
    let curves = [
        (0.0, Color::Neutral),
        (0.3, Color::Frame),
        (0.6, Color::Orbit),
        (0.95, Color::Motion),
    ];
    for (e, color) in curves {
        let points = steps(0.0, TAU, 300).map(|angle: f64| {
            let mean = angle - e * angle.sin();
            (mean.to_degrees(), angle.to_degrees())
        });
        plot.curve(points.collect::<Vec<_>>(), color);
    }
    for (line, (text, color)) in [
        ("𝑒 = 0.95", Color::Motion),
        ("𝑒 = 0.6", Color::Orbit),
        ("𝑒 = 0.3", Color::Frame),
        ("𝑒 = 0", Color::Neutral),
    ]
    .into_iter()
    .enumerate()
    {
        let down = v(0.0, -17.0 * line as f64);
        plot.label([14.0, 335.0], down, text, (Anchor::Left, color));
    }
    plot.finish()
}

pub fn newton_iterations() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("iterations", [0.0, 8.0], 1.0),
        Axis::log("error of 𝐸, in radians", [-16, 1]),
    );
    let mean = 0.25;
    for (e, color) in [
        (0.1, Color::Frame),
        (0.7, Color::Orbit),
        (0.97, Color::Motion),
    ] {
        let exact = eccentric_anomaly(mean, e);
        let next = |angle: &f64| {
            Some(angle - (angle - e * angle.sin() - mean) / (1.0 - e * angle.cos()))
        };
        // Below 1e-15 there is only rounding, which differs from one computer to the next.
        let errors: Vec<_> = std::iter::successors(Some(mean), next)
            .map(|angle| (angle - exact).abs().max(1e-15))
            .take(9)
            .zip((0..).map(f64::from))
            .map(|(error, i)| (i, error))
            .collect();
        plot.curve(errors.clone(), color);
        for (i, error) in errors {
            plot.dot(i, error, color);
        }
    }
    let left = |color| (Anchor::Left, color);
    plot.label(
        [1.0, 1e-7],
        v(-4.0, 0.0),
        "𝑒 = 0.1",
        (Anchor::Right, Color::Frame),
    );
    plot.label([4.0, 1e-10], v(8.0, 6.0), "𝑒 = 0.7", left(Color::Orbit));
    plot.label([6.0, 1e-4], v(-30.0, 18.0), "𝑒 = 0.97", left(Color::Motion));
    plot.finish()
}

/// Halley's comet, with a dot for every year.
pub fn halley() -> Canvas {
    let comet = Ellipse {
        a: 17.834,
        e: 0.96714,
    };
    let mut c = Canvas::new(v(-38.0, -11.6), v(48.2, 23.2), 11.6);
    for (name, radius) in [("Jupiter", 5.2), ("Saturn", 9.54)] {
        c.stroke(ring(DVec2::ZERO, radius), Color::Faint, 1.2, "");
        c.note(v(0.0, -radius - 0.75), name, Anchor::Center, Color::Neutral);
    }
    // Neptune's orbit is so large that only a part of it is in the picture.
    let neptune = steps(0.89 * PI, 1.11 * PI, 60).map(|angle| unit(angle) * 30.1);
    c.stroke(neptune, Color::Faint, 1.2, "");
    c.note(v(-29.0, -10.6), "Neptune", Anchor::Left, Color::Neutral);
    c.curve(comet.points(), Color::Orbit);
    let period = comet.a.powf(1.5);
    let years = period.floor() as i32 / 2;
    for year in -years..=years {
        let mean = TAU * f64::from(year) / period;
        c.dot(comet.at_mean(mean.rem_euclid(TAU)), Color::Orbit);
    }
    c.disc(DVec2::ZERO, 0.35, Color::Amber);
    c.note(v(1.2, 0.6), "Sun", Anchor::Left, Color::Neutral);
    c
}

pub fn ellipse() -> Canvas {
    let orbit = Ellipse { a: 2.4, e: 0.6 };
    let center = v(-orbit.a * orbit.e, 0.0);
    let mut c = Canvas::new(v(-4.2, -2.75), v(5.7, 5.1), 96.0);
    c.curve(orbit.points(), Color::Orbit);
    c.line(
        center - v(orbit.a, 0.0),
        center + v(orbit.a, 0.0),
        Color::Faint,
    );
    c.line(
        center - v(0.0, orbit.b()),
        center + v(0.0, orbit.b()),
        Color::Faint,
    );
    c.dimension(center, center + v(0.0, orbit.b()), "𝑏", Color::Neutral);
    c.dimension(center, DVec2::ZERO, "𝑎𝑒", Color::Frame);
    let rim = -orbit.b() - 0.2;
    c.dimension(
        v(center.x - orbit.a, rim),
        v(center.x, rim),
        "𝑎",
        Color::Neutral,
    );
    c.dimension(
        v(center.x, rim),
        v(center.x + orbit.a, rim),
        "𝑎",
        Color::Neutral,
    );
    let semi_latus = orbit.radius(FRAC_PI_2);
    c.dimension(DVec2::ZERO, v(0.0, semi_latus), "𝑝", Color::Motion);
    let ship = orbit.at_true(2.2);
    c.arrow(DVec2::ZERO, ship, Color::Orbit);
    c.turn(DVec2::ZERO, 0.42, [0.0, 2.2], Color::Orbit);
    c.label(unit(0.75) * 0.6, "ν", Anchor::Center, Color::Orbit);
    c.label(
        ship / 2.0 + v(-0.1, -0.12),
        "𝑟",
        Anchor::Center,
        Color::Orbit,
    );
    c.disc(DVec2::ZERO, 0.1, Color::Planet);
    c.dot(center - v(orbit.a * orbit.e, 0.0), Color::Faint);
    for (at, text, anchor) in [
        (orbit.at_true(0.0), "periapsis", Anchor::Left),
        (orbit.at_true(PI), "apoapsis", Anchor::Left),
    ] {
        c.dot(at, Color::Neutral);
        let shift = if at.x > 0.0 {
            v(-0.02, 0.24)
        } else {
            v(0.08, 0.16)
        };
        c.note(at + shift, text, anchor, Color::Neutral);
    }
    c
}

/// What a push does to a circular orbit: forward on the left, upward on the right.
pub fn pushes() -> Canvas {
    let mut c = Canvas::new(v(-1.75, -2.55), v(7.0, 4.2), 78.0);
    let start = v(0.0, 1.0);
    for (x, push, name) in [
        (0.0, v(0.16, 0.0), "a push forward"),
        (3.7, v(0.0, 0.3), "a push upward"),
    ] {
        let center = v(x, 0.0);
        planet(&mut c, center, 0.55, PI * 0.75);
        c.stroke(ring(center, 1.0), Color::Neutral, 1.0, "4 3");
        let state = StateVector {
            position: start.extend(0.0),
            velocity: (v(1.0, 0.0) + push).extend(0.0),
        };
        let after = path(state, 10.0);
        let lowest = after
            .iter()
            .copied()
            .min_by(|a, b| a.length().total_cmp(&b.length()));
        let highest = after
            .iter()
            .copied()
            .max_by(|a, b| a.length().total_cmp(&b.length()));
        for end in [lowest, highest].into_iter().flatten() {
            c.dot(center + end, Color::Orbit);
        }
        c.curve(after.into_iter().map(|p| p + center), Color::Orbit);
        let direction = push.normalize();
        c.arrow(
            center + start,
            center + start + direction * 0.55,
            Color::Motion,
        );
        c.dot(center + start, Color::Motion);
        c.note(v(x, -2.38), name, Anchor::Center, Color::Motion);
    }
    c
}

pub fn elements() -> Canvas {
    let mut c = Canvas::new(v(-3.0, -2.2), v(6.4, 4.5), 92.0);
    let view = Projection {
        azimuth: -0.75,
        elevation: 0.42,
    };
    let place = |p: DVec3| view.place(p);
    let flat =
        |angle: f64, r: f64| place(DVec3::new(angle.cos(), angle.sin(), 0.0) * r);
    c.area(
        steps(0.0, TAU, 96).map(|angle| flat(angle, 2.25)),
        Color::Frame,
    );
    let (node, inclination, argument) = (0.75, 0.75, 1.05);
    let plane = DMat3::from_rotation_z(node) * DMat3::from_rotation_x(inclination);
    let orbit = Ellipse { a: 1.75, e: 0.3 };
    let on_orbit = |angle: f64| {
        let flat = orbit.at_true(angle - argument);
        let turned = DVec2::from_angle(argument).rotate(flat);
        plane * turned.extend(0.0)
    };
    // The half below the reference plane is dashed.
    c.stroke(
        steps(PI, TAU, 80).map(|u| place(on_orbit(u))),
        Color::Orbit,
        1.6,
        "5 4",
    );
    c.area(steps(0.0, PI, 80).map(|u| place(on_orbit(u))), Color::Orbit);
    c.stroke(
        steps(0.0, PI, 80).map(|u| place(on_orbit(u))),
        Color::Orbit,
        2.2,
        "",
    );
    c.arrow(DVec2::ZERO, flat(0.0, 2.75), Color::Neutral);
    c.label(flat(0.0, 2.9), "ϒ", Anchor::Center, Color::Neutral);
    c.arrow(DVec2::ZERO, place(DVec3::Z * 1.7), Color::Frame);
    c.note(
        place(DVec3::Z * 1.7) + v(0.0, 0.12),
        "pole",
        Anchor::Center,
        Color::Frame,
    );
    let normal = plane * DVec3::Z;
    c.arrow(DVec2::ZERO, place(normal * 1.5), Color::Orbit);
    c.label(
        place(normal * 1.5) + v(-0.08, 0.13),
        "𝐡",
        Anchor::Center,
        Color::Orbit,
    );
    c.dashed(place(on_orbit(PI)), place(on_orbit(0.0)), Color::Neutral);
    let arc = |from: f64, to: f64, at: &dyn Fn(f64) -> DVec3| {
        steps(from, to, 40)
            .map(|t| place(at(t)))
            .collect::<Vec<_>>()
    };
    let in_reference = |t: f64| DVec3::new(t.cos(), t.sin(), 0.0) * 0.75;
    let in_orbit = |t: f64| plane * DVec3::new(t.cos(), t.sin(), 0.0) * 0.62;
    c.stroke(arc(0.0, node, &in_reference), Color::Motion, 2.0, "");
    c.stroke(arc(0.0, argument, &in_orbit), Color::Motion, 2.0, "");
    let true_anomaly = 0.95;
    let further = |t: f64| in_orbit(t) * 1.5;
    c.stroke(
        arc(argument, argument + true_anomaly, &further),
        Color::Other,
        2.0,
        "",
    );
    let periapsis = on_orbit(argument);
    let ship = on_orbit(argument + true_anomaly);
    c.line(DVec2::ZERO, place(periapsis), Color::Motion);
    c.line(DVec2::ZERO, place(ship), Color::Other);
    // The inclination is the angle between the planes, seen at the ascending node.
    let node_line = DMat3::from_rotation_z(node) * DVec3::X;
    let flat_across = DVec3::Z.cross(node_line).normalize();
    let tilt = |t: f64| {
        let turn = DMat3::from_axis_angle(node_line, t);
        on_orbit(0.0) + turn * flat_across * 0.55
    };
    c.stroke(arc(0.0, inclination, &tilt), Color::Frame, 2.0, "");
    c.line(place(on_orbit(0.0)), place(tilt(0.0)), Color::Frame);
    c.label(
        place(tilt(inclination / 2.0)) + v(0.12, 0.02),
        "𝑖",
        Anchor::Center,
        Color::Frame,
    );
    c.label(
        place(in_reference(node / 2.0) * 1.28),
        "Ω",
        Anchor::Center,
        Color::Motion,
    );
    c.label(
        place(in_orbit(argument / 2.0) * 1.27),
        "ω",
        Anchor::Center,
        Color::Motion,
    );
    let middle = argument + true_anomaly / 2.0;
    c.label(
        place(further(middle) * 1.17),
        "ν",
        Anchor::Center,
        Color::Other,
    );
    c.disc(DVec2::ZERO, 0.13, Color::Planet);
    for (at, text, color, shift, anchor) in [
        (
            on_orbit(0.0),
            "ascending node",
            Color::Neutral,
            v(0.1, -0.14),
            Anchor::Left,
        ),
        (
            periapsis,
            "periapsis",
            Color::Motion,
            v(0.12, 0.05),
            Anchor::Left,
        ),
        (ship, "ship", Color::Other, v(0.05, 0.16), Anchor::Left),
    ] {
        c.dot(place(at), color);
        c.note(place(at) + shift, text, anchor, color);
    }
    c
}

pub fn conics() -> Canvas {
    let mut c = Canvas::new(v(-4.2, -2.6), v(6.8, 5.2), 84.0);
    let periapsis = 1.0;
    let curves = [
        (0.0, PI, Color::Neutral),
        (0.55, PI, Color::Orbit),
        (1.0, 2.35, Color::Frame),
        (1.7, 1.95, Color::Motion),
    ];
    for (e, limit, color) in curves {
        let radius = move |angle: f64| periapsis * (1.0 + e) / (1.0 + e * angle.cos());
        let points = steps(-limit, limit, 200).map(|angle| unit(angle) * radius(angle));
        c.curve(points.filter(|p| p.y.abs() < 2.6 && p.x > -4.2), color);
    }
    c.disc(DVec2::ZERO, 0.13, Color::Planet);
    c.dot(v(periapsis, 0.0), Color::Neutral);
    c.note(
        v(1.1, 0.0),
        "the same periapsis",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(v(-0.93, 0.62), "𝑒 = 0", Anchor::Right, Color::Neutral);
    c.note(v(-2.0, 1.42), "0.55", Anchor::Center, Color::Orbit);
    c.note(v(-0.95, 2.3), "1", Anchor::Center, Color::Frame);
    c.note(v(0.62, 2.3), "1.7", Anchor::Center, Color::Motion);
    c
}

/// The velocity, split into a part along the radius and a part across it.
pub fn speed_split() -> Canvas {
    let mut c = Canvas::new(v(-2.75, -0.6), v(5.6, 3.6), 84.0);
    let orbit = Ellipse { a: 3.1, e: 0.45 };
    let turned = |p: DVec2| DVec2::from_angle(0.35).rotate(p);
    let arc = steps(-0.35, 2.05, 60).map(|angle| turned(orbit.at_true(angle)));
    c.curve(arc, Color::Orbit);
    planet(&mut c, DVec2::ZERO, 0.32, PI * 0.75);
    let angle = 1.1;
    let at = turned(orbit.at_true(angle));
    let velocity = turned(orbit.heading(angle)) * 1.75;
    let outward = at.normalize();
    let along = outward * velocity.dot(outward);
    let across = velocity - along;
    c.dashed(DVec2::ZERO, at, Color::Neutral);
    c.dashed(at + along, at + velocity, Color::Faint);
    c.dashed(at + across, at + velocity, Color::Faint);
    c.arrow(at, at + along, Color::Frame);
    c.arrow(at, at + across, Color::Other);
    c.arrow(at, at + velocity, Color::Motion);
    c.arrow(at, at - outward * 0.85, Color::Neutral);
    c.dot(at, Color::Orbit);
    c.label(at / 2.0 + v(0.12, -0.12), "𝑟", Anchor::Left, Color::Neutral);
    c.label(
        at + along + v(0.1, 0.02),
        "𝑣_{𝑟}",
        Anchor::Left,
        Color::Frame,
    );
    c.label(
        at + across + v(0.0, -0.2),
        "ℎ/𝑟",
        Anchor::Center,
        Color::Other,
    );
    c.label(
        at + velocity + v(0.0, 0.17),
        "𝐯",
        Anchor::Center,
        Color::Motion,
    );
    c.note(
        at - outward * 0.7 + v(0.16, -0.06),
        "gravity",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

/// Throws of equal speed from one point: one energy, one size, one period.
pub fn directions() -> Canvas {
    let mut c = Canvas::new(v(-2.75, -1.75), v(5.5, 3.95), 84.0);
    planet(&mut c, DVec2::ZERO, 0.3, PI * 0.75);
    let start = v(0.0, 1.0);
    // The semi-major axis of all of them is 1.2.
    let speed = (2.0_f64 - 1.0 / 1.2).sqrt();
    for (degrees, color) in [
        (0.0, Color::Orbit),
        (30.0, Color::Frame),
        (60.0, Color::Other),
        (150.0, Color::Motion),
    ] {
        let heading = unit(f64::to_radians(degrees));
        let state = StateVector {
            position: start.extend(0.0),
            velocity: (heading * speed).extend(0.0),
        };
        c.curve(path(state, 10.0), color);
        c.arrow(start, start + heading * 0.75, color);
    }
    c.dot(start, Color::Neutral);
    c
}

/// A shell cut into rings, and a ship outside.
pub fn shell() -> Canvas {
    let mut c = Canvas::new(v(-1.35, -1.25), v(5.4, 2.5), 104.0);
    let ship = v(3.3, 0.0);
    let angle = 1.12;
    c.curve(ring(DVec2::ZERO, 1.0), Color::Orbit);
    // The ring, seen a little from the side.
    let [near, far] = [angle - 0.06, angle + 0.06].map(unit);
    let band = |edge: DVec2, from: f64| {
        steps(from, from + PI, 40).map(move |turn| {
            v(edge.x - 0.16 * edge.y * turn.sin(), edge.y * turn.cos())
        })
    };
    let front: Vec<_> = band(near, 0.0)
        .chain(band(far, 0.0).collect::<Vec<_>>().into_iter().rev())
        .collect();
    c.fill(front, Color::Motion, 0.35);
    c.stroke(band(near, PI), Color::Motion, 0.8, "4 3");
    c.dashed(DVec2::ZERO, ship, Color::Neutral);
    let at = unit(angle);
    c.line(DVec2::ZERO, at, Color::Neutral);
    c.line(at, ship, Color::Frame);
    c.arc(DVec2::ZERO, 0.17, [0.0, angle], Color::Neutral);
    c.dot(DVec2::ZERO, Color::Neutral);
    c.dot(ship, Color::Frame);
    c.label(v(0.165, 0.12), "θ", Anchor::Left, Color::Neutral);
    c.label(v(0.18, 0.55), "𝑅", Anchor::Right, Color::Neutral);
    c.label(v(2.1, 0.62), "𝑠", Anchor::Left, Color::Frame);
    c.label(v(1.9, -0.16), "𝑟", Anchor::Center, Color::Neutral);
    c.note(ship + v(0.0, -0.2), "ship", Anchor::Center, Color::Frame);
    c.note(
        v(at.x, 1.08),
        "the same distance for the whole ring",
        Anchor::Left,
        Color::Motion,
    );
    c
}

/// The path of a body around the origin with μ = 1, by one of the simulator's methods.
fn run(
    method: Method,
    start: StateVector,
    step: f64,
) -> impl Iterator<Item = StateVector> {
    let gravity = falling(|_, position| pull(-position, 1.0));
    std::iter::successors(Some(start), move |&state| {
        Some(method.step(state, step, &gravity))
    })
}

/// The state at the periapsis of an orbit with the semi-major axis 1.
fn periapsis(e: f64) -> StateVector {
    StateVector {
        position: DVec3::X * (1.0 - e),
        velocity: DVec3::Y * ((1.0 + e) / (1.0 - e)).sqrt(),
    }
}

pub fn spiral() -> Canvas {
    let mut c = Canvas::new(v(-3.4, -3.2), v(6.0, 5.3), 84.0);
    let start = periapsis(0.0);
    let h = TAU / 60.0;
    c.curve(ring(DVec2::ZERO, 1.0), Color::Faint);
    let outward: Vec<_> = run(Method::Euler, start, h)
        .map(|state| state.position.truncate())
        .take(121)
        .collect();
    c.curve(outward.iter().copied(), Color::Motion);
    for r in &outward {
        c.dot(*r, Color::Motion);
    }
    for state in run(Method::Rk4, start, h).take(120) {
        c.dot(state.position.truncate(), Color::Orbit);
    }
    c.disc(DVec2::ZERO, 0.12, Color::Planet);
    for (y, line) in [(0.52, "Runge–Kutta,"), (0.3, "4th order")] {
        c.note(v(0.0, y), line, Anchor::Center, Color::Orbit);
    }
    c.note(
        v(-3.2, 1.8),
        "Euler: two revolutions",
        Anchor::Left,
        Color::Motion,
    );
    c
}

/// One long step of three methods, with the places where they look at gravity.
pub fn looks() -> Canvas {
    let mut c = Canvas::new(v(-0.42, -0.35), v(4.75, 1.8), 120.0);
    let start = StateVector {
        position: DVec3::Y,
        velocity: DVec3::X,
    };
    let step = 0.9;
    let rate = falling(|_, position| pull(-position, 1.0));
    let look = |from: StateVector, time: f64| start.moved(rate(0.0, from), time);
    let middle = look(start, step / 2.0);
    let better = look(middle, step / 2.0);
    let end = look(better, step);
    for (x, name, method, trials) in [
        (0.0, "Euler", Method::Euler, vec![start]),
        (1.6, "RK2", Method::Rk2, vec![start, middle]),
        (3.2, "RK4", Method::Rk4, vec![start, middle, better, end]),
    ] {
        let origin = v(x, 0.0);
        let place = |state: &StateVector| origin + state.position.truncate();
        let arc = steps(FRAC_PI_2, 0.42, 40).map(|angle| origin + unit(angle));
        c.curve(arc, Color::Faint);
        for trial in &trials {
            let at = place(trial);
            c.dashed(place(&start), at, Color::Neutral);
            let toward = pull(-trial.position, 1.0).truncate();
            c.arrow(at, at + toward * 0.3, Color::Motion);
            c.dot(at, Color::Motion);
        }
        let result = method.step(start, step, &rate);
        c.disc(origin + unit(FRAC_PI_2 - step), 0.035, Color::Faint);
        c.disc(place(&result), 0.035, Color::Orbit);
        planet(&mut c, origin, 0.13, PI * 0.75);
        c.note(origin + v(0.0, 1.28), name, Anchor::Center, Color::Neutral);
    }
    c
}

pub fn order() -> Canvas {
    let mut plot = Plot::sized(
        Axis::log("looks at gravity for one revolution", [1, 5]),
        Axis::log("error of the position (𝑎 = 1)", [-14, 1]),
        v(560.0, 340.0),
    );
    let start = periapsis(0.3);
    for (method, color, name, at) in [
        (Method::Euler, Color::Motion, "Euler", [2.2e3, 2.0]),
        (Method::Rk2, Color::Frame, "RK2", [5e3, 2e-3]),
        (Method::Rk4, Color::Orbit, "RK4", [3.4e3, 2e-7]),
        (Method::Rk6, Color::Other, "RK6", [3.4e3, 1e-10]),
        (Method::Rk8, Color::Neutral, "RK8", [3.2e2, 1e-9]),
    ] {
        let points: Vec<_> = steps(0.9, 5.0, 24)
            .map(|exponent| (10f64.powf(exponent) / f64::from(method.looks())).round())
            .filter(|&count| count >= 8.0)
            .map(|count| {
                let end = run(method, start, TAU / count).nth(count as usize);
                let end = end.expect("an endless iterator");
                let error = (end.position - start.position).length();
                (count * f64::from(method.looks()), error)
            })
            .collect();
        plot.curve(points, color);
        plot.label(at, DVec2::ZERO, name, (Anchor::Left, color));
    }
    plot.finish()
}

/// A patch of states of a pendulum: position to the right, velocity upward. A kick and a
/// drift are shears, and Euler's step is not.
pub fn shears() -> Canvas {
    let mut c = Canvas::new(v(-0.25, -0.45), v(7.1, 2.05), 78.0);
    let square: Vec<_> = [v(0.0, 0.0), v(1.0, 0.0), v(1.0, 1.0), v(0.0, 1.0)]
        .windows(2)
        .chain([[v(0.0, 1.0), v(0.0, 0.0)].as_slice()])
        .flat_map(|side| steps(0.0, 1.0, 12).map(|t| side[0].lerp(side[1], t)))
        .collect();
    let step = 0.55;
    let kick = |p: DVec2| p - v(0.0, p.x * step);
    let drift = |p: DVec2| p + v(p.y * step, 0.0);
    let euler = |p: DVec2| p + v(p.y, -p.x) * step;
    type Change<'a> = &'a dyn Fn(DVec2) -> DVec2;
    let shapes: [(f64, &str, Change, Color); 4] = [
        (0.0, "before", &|p| p, Color::Neutral),
        (1.55, "after a kick", &kick, Color::Orbit),
        (3.1, "and a drift", &|p| drift(kick(p)), Color::Orbit),
        (5.15, "Euler: larger", &euler, Color::Motion),
    ];
    for (x, name, change, color) in shapes {
        let origin = v(x, 0.45);
        let shape = square.iter().map(|&p| origin + change(p));
        c.stroke(square.iter().map(|&p| origin + p), Color::Faint, 1.0, "4 3");
        c.area(shape.clone(), color);
        c.curve(shape, color);
        c.note(v(x + 0.5, -0.33), name, Anchor::Center, color);
    }
    c
}

/// A patch of states of a pendulum, carried on by two methods.
pub fn patches() -> Canvas {
    let mut c = Canvas::new(v(-2.35, -2.3), v(9.0, 4.55), 62.0);
    // The pendulum swings with a period of 2π; position to the right, velocity upward.
    let falls = |_: f64, state: StateVector| Rate {
        velocity: state.velocity,
        acceleration: DVec3::X * -state.position.x.sin(),
    };
    let patch = ring(v(1.1, 0.0), 0.32).collect::<Vec<_>>();
    for (x, name, method, color) in [
        (0.0, "Euler", Method::Euler, Color::Motion),
        (4.4, "leapfrog", Method::Sy2, Color::Orbit),
    ] {
        let origin = v(x, 0.0);
        c.stroke([v(x - 2.2, 0.0), v(x + 2.2, 0.0)], Color::Faint, 1.0, "");
        c.stroke([v(x, -1.9), v(x, 1.9)], Color::Faint, 1.0, "");
        let mut states: Vec<_> = patch
            .iter()
            .map(|p| StateVector {
                position: DVec3::X * p.x,
                velocity: DVec3::X * p.y,
            })
            .collect();
        for count in 0..=20 {
            if count % 5 == 0 {
                let shape = states
                    .iter()
                    .map(|state| origin + v(state.position.x, state.velocity.x));
                c.area(shape.clone(), color);
                c.curve(shape, color);
            }
            for state in &mut states {
                *state = method.step(*state, 0.27, falls);
            }
        }
        c.note(v(x, -2.12), name, Anchor::Center, color);
    }
    c
}

pub fn drift() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("revolutions", [0.0, 100.0], 10.0),
        Axis::linear("relative error of the energy, in 0.1 %", [-16.0, 16.0], 4.0),
    );
    let start = periapsis(0.3);
    let count = 40;
    for (method, color) in [(Method::Sy2, Color::Orbit), (Method::Rk4, Color::Motion)] {
        let h = TAU / f64::from(count);
        let points = run(method, start, h)
            .zip((0..=100 * count).map(|i| f64::from(i) / f64::from(count)))
            .map(|(state, t)| (t, (state.energy(1.0) / start.energy(1.0) - 1.0) * 1e3));
        plot.curve(points.collect::<Vec<_>>(), color);
    }
    let left = |color| (Anchor::Left, color);
    plot.label(
        [4.0, 12.0],
        v(0.0, 0.0),
        "Runge–Kutta, order 4: every orbit adds a little",
        left(Color::Motion),
    );
    plot.label(
        [4.0, -13.0],
        v(0.0, 0.0),
        "leapfrog, order 2: comes back every time",
        left(Color::Orbit),
    );
    plot.finish()
}

pub fn flight_path() -> Canvas {
    let orbit = Ellipse { a: 2.4, e: 0.5 };
    let mut c = Canvas::new(v(-1.9, -0.75), v(4.4, 3.4), 110.0);
    c.curve(
        steps(-0.35, 2.3, 100).map(|angle| orbit.at_true(angle)),
        Color::Orbit,
    );
    let angle = 1.25;
    let ship = orbit.at_true(angle);
    let velocity = orbit.heading(angle) * 1.35;
    let [out, along] = [unit(angle), unit(angle).perp()];
    c.arrow(DVec2::ZERO, ship, Color::Neutral);
    c.dashed(ship, ship + along * 1.7, Color::Neutral);
    c.arrow(ship, ship + along * velocity.dot(along), Color::Frame);
    c.arrow(ship, ship + out * velocity.dot(out), Color::Frame);
    c.arrow(ship, ship + velocity, Color::Motion);
    let [level, climb] = [along.to_angle(), velocity.to_angle()];
    c.turn(ship, 0.75, [level, climb], Color::Other);
    c.label(
        ship + unit((level + climb) / 2.0) * 0.9,
        "γ",
        Anchor::Center,
        Color::Other,
    );
    c.label(
        ship + velocity + v(-0.1, 0.1),
        "𝐯",
        Anchor::Center,
        Color::Motion,
    );
    c.label(
        ship + out * velocity.dot(out) + v(0.18, 0.02),
        "𝑣_{r}",
        Anchor::Center,
        Color::Frame,
    );
    let horizontal = ship + along * velocity.dot(along);
    c.label(
        horizontal + v(-0.02, -0.17),
        "𝑣_{h}",
        Anchor::Center,
        Color::Frame,
    );
    c.label(
        ship / 2.0 + v(0.13, -0.04),
        "𝐫",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        ship + along * 1.7 + v(-0.06, 0.0),
        "horizon",
        Anchor::Right,
        Color::Neutral,
    );
    c.disc(DVec2::ZERO, 0.13, Color::Planet);
    c.dot(ship, Color::Orbit);
    c
}

pub fn speeds() -> Canvas {
    let earth = find("Earth").expect("a body");
    let mut plot = Plot::new(
        Axis::log("altitude above the Earth, in km", [2, 6]),
        Axis::linear("speed, in km/s", [0.0, 12.0], 2.0),
    );
    let circular = |altitude: f64| earth.circular_speed(altitude * 1e3) / 1e3;
    plot.function(circular, Color::Orbit);
    plot.function(|altitude| circular(altitude) * SQRT_2, Color::Motion);
    let marks = [
        (420.0, "ISS"),
        (20_200.0, "GPS"),
        (35_786.0, "geostationary"),
        (3.78e5, "Moon"),
    ];
    for (altitude, name) in marks {
        plot.dot(altitude, circular(altitude), Color::Orbit);
        let style = (Anchor::Right, Color::Neutral);
        plot.label([altitude, circular(altitude)], v(-6.0, -9.0), name, style);
    }
    let left = |color| (Anchor::Left, color);
    plot.label(
        [2e3, circular(2e3) * SQRT_2],
        v(12.0, 10.0),
        "escape",
        left(Color::Motion),
    );
    plot.label(
        [2.2e3, circular(2.2e3)],
        v(-8.0, -9.0),
        "circular orbit",
        (Anchor::Right, Color::Orbit),
    );
    plot.finish()
}
