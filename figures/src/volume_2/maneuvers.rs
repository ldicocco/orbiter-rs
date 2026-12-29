//! Changing orbits and meeting other ships (Chapters 12, 13 and 19, Appendices A and B).

use std::f64::consts::{FRAC_PI_2, PI, SQRT_2, TAU};

use orbiter_core::bodies::{Body, find};
use orbiter_core::glam::{DMat3, DVec2, DVec3};
use orbiter_core::rendezvous::Relative;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, ring, steps, unit, v};
use crate::orbit::{Ellipse, Projection};
use crate::plot::{Axis, Plot};
use crate::shapes::{block, heading, planet, ship};

fn body(name: &str) -> &'static Body {
    find(name).expect("a body of the catalogue")
}

/// The two burns of a Hohmann transfer in units of the first circular speed, for a
/// second orbit `ratio` times as large as the first.
fn hohmann(ratio: f64) -> [f64; 2] {
    let first = (2.0 * ratio / (1.0 + ratio)).sqrt() - 1.0;
    let second = ratio.recip().sqrt() * (1.0 - (2.0 / (1.0 + ratio)).sqrt());
    [first, second]
}

/// The burn from a circular orbit to a hyperbola with the speed `excess` far away.
fn leave(body: &Body, altitude: f64, excess: f64) -> f64 {
    let circular = body.circular_speed(altitude);
    excess.hypot(circular * SQRT_2) - circular
}

pub fn transfer() -> Canvas {
    let mut c = Canvas::new(v(-3.0, -2.65), v(6.6, 5.3), 62.0);
    let [low, high] = [1.0, 2.4];
    planet(&mut c, DVec2::ZERO, 0.62, 2.4);
    c.curve(ring(DVec2::ZERO, low), Color::Frame);
    c.curve(ring(DVec2::ZERO, high), Color::Other);
    let path = Ellipse::between(low, high);
    c.stroke(
        steps(0.0, PI, 90).map(|angle| path.at_eccentric(angle)),
        Color::Orbit,
        2.2,
        "",
    );
    c.stroke(
        steps(PI, TAU, 90).map(|angle| path.at_eccentric(angle)),
        Color::Orbit,
        1.0,
        "4 3",
    );
    for (at, length, name, anchor, side) in [
        (v(low, 0.0), 1.15, "Δ𝑣_{1}", Anchor::Left, 1.0),
        (v(-high, 0.0), 0.8, "Δ𝑣_{2}", Anchor::Right, -1.0),
    ] {
        c.dot(at, Color::Motion);
        c.arrow(at, at + v(0.0, side * length), Color::Motion);
        c.label(
            at + v(0.12 * side, side * length * 0.8),
            name,
            anchor,
            Color::Motion,
        );
    }
    c.line(v(-high, 0.0), v(low, 0.0), Color::Neutral);
    c.label(v(0.45, -0.17), "𝑟_{1}", Anchor::Center, Color::Neutral);
    c.label(v(-1.6, -0.17), "𝑟_{2}", Anchor::Center, Color::Neutral);
    c.note(
        v(0.25, 1.62),
        "half an ellipse",
        Anchor::Center,
        Color::Orbit,
    );
    c.note(v(0.0, -1.18), "first orbit", Anchor::Center, Color::Frame);
    c.note(v(1.95, -1.72), "second orbit", Anchor::Left, Color::Other);
    c
}

pub fn plane_change() -> Canvas {
    let mut c = Canvas::new(v(-1.35, -1.15), v(4.9, 2.25), 102.0);
    let camera = Projection {
        azimuth: -0.55,
        elevation: 0.42,
    };
    planet(&mut c, DVec2::ZERO, 0.5, 2.3);
    let tilt = f64::to_radians(28.0);
    let circle = |inclination: f64| {
        let rotation = DMat3::from_rotation_x(inclination);
        move |angle: f64| {
            camera.place(rotation * DVec3::new(angle.cos(), angle.sin(), 0.0))
        }
    };
    for (inclination, color) in [(0.0, Color::Frame), (tilt, Color::Orbit)] {
        let place = circle(inclination);
        // The far half of an orbit is thinner.
        let near = |angle: f64| {
            let rotation = DMat3::from_rotation_x(inclination);
            camera.depth(rotation * DVec3::new(angle.cos(), angle.sin(), 0.0)) > 0.0
        };
        let angles: Vec<_> = steps(0.0, TAU, 180).collect();
        for piece in angles.chunk_by(|&a, &b| near(a) == near(b)) {
            let hidden = piece
                .iter()
                .any(|&angle| !near(angle) && place(angle).length() < 0.5);
            let (width, dashes) = match (near(piece[0]), hidden) {
                (true, _) => (1.9, ""),
                (false, _) => (1.0, "3 3"),
            };
            c.stroke(piece.iter().map(|&a| place(a)), color, width, dashes);
        }
    }
    let nodes = [DVec3::X, DVec3::NEG_X].map(|node| camera.place(node));
    c.dashed(nodes[0], nodes[1], Color::Neutral);
    for (node, name, offset) in [
        (nodes[0], "descending node", v(0.5, -0.13)),
        (nodes[1], "ascending node", v(-0.28, 0.15)),
    ] {
        c.dot(node, Color::Motion);
        c.note(node + offset, name, Anchor::Center, Color::Motion);
    }
    // The triangle of the velocities at a node.
    let foot = v(1.75, -0.55);
    let [old, new] = [unit(0.0), unit(tilt)].map(|direction| foot + direction * 1.45);
    c.arrow(foot, old, Color::Frame);
    c.arrow(foot, new, Color::Orbit);
    c.arrow(old, new, Color::Motion);
    c.arc(foot, 0.62, [0.0, tilt], Color::Neutral);
    c.label(
        foot + unit(tilt / 2.0) * 0.76,
        "𝑖",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(
        foot + v(0.9, -0.16),
        "𝑣 before",
        Anchor::Center,
        Color::Frame,
    );
    c.label(foot + v(0.5, 0.52), "𝑣 after", Anchor::Center, Color::Orbit);
    c.label(old + v(-0.02, 0.36), "Δ𝑣", Anchor::Left, Color::Motion);
    heading(&mut c, v(0.0, 0.98), "two planes");
    heading(&mut c, v(2.5, 0.98), "at a node");
    c
}

/// The speed that a ship with constant acceleration (in units where the orbit has the
/// radius and the speed 1) needs to reach an energy, pushing along its velocity.
fn long_burn(acceleration: f64, energy: f64) -> f64 {
    let step = (0.002 / acceleration).min(0.005);
    let rate = |[r, w]: [DVec2; 2]| {
        [w, -r / r.length().powi(3) + w.normalize() * acceleration]
    };
    let add =
        |[r, w]: [DVec2; 2], [dr, dw]: [DVec2; 2], h: f64| [r + dr * h, w + dw * h];
    let level = |[r, w]: [DVec2; 2]| w.length_squared() / 2.0 - 1.0 / r.length();
    let mut state = [v(1.0, 0.0), v(0.0, 1.0)];
    let mut time = 0.0;
    loop {
        let k1 = rate(state);
        let k2 = rate(add(state, k1, step / 2.0));
        let k3 = rate(add(state, k2, step / 2.0));
        let k4 = rate(add(state, k3, step));
        let sum = [0, 1].map(|i| (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) / 6.0);
        let next = add(state, sum, step);
        if level(next) >= energy {
            // The energy grows evenly within a step.
            let part = (energy - level(state)) / (level(next) - level(state));
            return acceleration * (time + part * step);
        }
        state = next;
        time += step;
    }
}

pub fn burn_losses() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("acceleration, m/s²", [-1, 2]),
        Axis::log("loss, m/s", [-2, 4]),
    );
    let earth = body("Earth");
    let altitude = 400e3;
    let radius = earth.radius + altitude;
    let speed = earth.circular_speed(altitude);
    let gravity = speed.powi(2) / radius;
    let moon = body("Moon").orbit.expect("an orbit").semi_major_axis;
    for (far, color, name, at) in [
        (moon, Color::Motion, "to the Moon: 3084 m/s", [2.6, 420.0]),
        (
            earth.radius + 1000e3,
            Color::Orbit,
            "to 1000 km: 161 m/s",
            [0.16, 0.9],
        ),
    ] {
        let ratio = far / radius;
        let energy = -1.0 / (1.0 + ratio);
        let sudden = hohmann(ratio)[0];
        let loss = |acceleration: f64| {
            (long_burn(acceleration / gravity, energy) - sudden) * speed
        };
        let points: Vec<_> = steps(-1.0, 2.0, 60)
            .map(|exponent| 10f64.powf(exponent))
            .map(|a| (a, loss(a)))
            .take_while(|&(_, lost)| lost > 0.01)
            .collect();
        plot.curve(points, color);
        plot.label(at, DVec2::ZERO, name, (Anchor::Left, color));
        for (a, ship) in [(0.6, "Atlantis"), (13.1, "Delta-glider")] {
            if far == moon {
                plot.dot(a, loss(a), color);
                plot.label(
                    [a, loss(a)],
                    v(8.0, 7.0),
                    ship,
                    (Anchor::Left, Color::Neutral),
                );
            }
        }
    }
    plot.finish()
}

pub fn phasing() -> Canvas {
    let mut c = Canvas::new(v(-1.75, -1.35), v(5.2, 2.6), 100.0);
    planet(&mut c, DVec2::ZERO, 0.62, 2.4);
    let lead = f64::to_radians(40.0);
    // One revolution on the ellipse must take 40 degrees less than the station's.
    let axis = (1.0 - lead / TAU).powf(2.0 / 3.0);
    let path = Ellipse::between(2.0 * axis - 1.0, 1.0);
    c.curve(ring(DVec2::ZERO, 1.0), Color::Frame);
    // The ellipse has its highest point at the ship's place.
    let start = -FRAC_PI_2;
    let turned = |p: DVec2| unit(start + PI).rotate(p);
    c.curve(path.points().map(turned), Color::Orbit);
    let here = unit(start);
    let station = unit(start + lead);
    c.disc(station, 0.045, Color::Frame);
    c.arrow(here, here - v(0.55, 0.0), Color::Motion);
    ship(&mut c, here, 0.0, 26.0, Color::Orbit);
    c.arc(DVec2::ZERO, 0.75, [start, start + lead], Color::Neutral);
    c.line(DVec2::ZERO, here, Color::Neutral);
    c.line(DVec2::ZERO, station, Color::Neutral);
    c.note(
        unit(start + lead / 2.0) * 0.86,
        "40°",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        station + v(0.1, -0.05),
        "station",
        Anchor::Left,
        Color::Frame,
    );
    c.note(
        here + v(-0.6, -0.12),
        "a push backward",
        Anchor::Right,
        Color::Motion,
    );
    // At this altitude the Earth is as large as in the picture.
    let period = body("Earth").circular_period(3900e3) / 60.0;
    for (row, text) in (0..).map(f64::from).zip([
        "Both are 3900 km high.".to_owned(),
        "The ship is 40° behind.".to_owned(),
        format!("Station: once around in {period:.1} min."),
        format!(
            "Ship: once around in {:.1} min.",
            period * (1.0 - lead / TAU)
        ),
        "After one revolution both".to_owned(),
        "are at the ship's place.".to_owned(),
    ]) {
        c.note(
            v(1.45, 0.75 - 0.22 * row),
            &text,
            Anchor::Left,
            Color::Neutral,
        );
    }
    c
}

/// Where a ship is in the plane of the station's orbit, forward and up in meters, if it
/// leaves a place with a velocity.
fn path(n: f64, place: DVec2, velocity: DVec2) -> impl Fn(f64) -> DVec2 {
    let start = Relative {
        position: place.extend(0.0),
        velocity: velocity.extend(0.0),
    };
    move |time| start.after(n, time).position.truncate()
}

pub fn relative_motion() -> Canvas {
    let mut c = Canvas::new(v(-21.5, -8.8), v(43.0, 17.6), 10.6);
    let earth = body("Earth");
    let period = earth.circular_period(400e3);
    let n = TAU / period;
    c.dashed(v(-20.5, 0.0), v(20.5, 0.0), Color::Faint);
    for (push, color) in [
        (v(1.0, 0.0), Color::Orbit),
        (v(-1.0, 0.0), Color::Motion),
        (v(0.0, 1.0), Color::Other),
        (v(0.0, -1.0), Color::Frame),
    ] {
        let path = path(n, DVec2::ZERO, push);
        let place = |part: f64| path(part * period) / 1e3;
        c.curve(steps(0.0, 1.0, 160).map(place), color);
        for part in [0.25, 0.5, 0.75, 1.0] {
            c.disc(place(part), c.pt(2.2), color);
        }
    }
    c.dot(DVec2::ZERO, Color::Neutral);
    for (at, text, color) in [
        (v(-12.5, 7.0), "pushed forward:", Color::Orbit),
        (v(-12.5, 5.7), "16.6 km behind", Color::Orbit),
        (v(12.5, -4.0), "pushed backward:", Color::Motion),
        (v(12.5, -5.3), "16.6 km ahead", Color::Motion),
        (v(-6.6, -2.9), "pushed outward", Color::Other),
        (v(6.6, 2.9), "pushed inward", Color::Frame),
    ] {
        c.note(at, text, Anchor::Center, color);
    }
    c.arrow(v(13.0, 7.2), v(17.0, 7.2), Color::Neutral);
    c.note(
        v(12.6, 7.2),
        "direction of flight",
        Anchor::Right,
        Color::Neutral,
    );
    c.arrow(v(0.0, -4.5), v(0.0, -7.6), Color::Neutral);
    c.note(v(0.5, -7.2), "to the Earth", Anchor::Left, Color::Neutral);
    c
}

pub fn approaches() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("along the orbit, km", [-3.5, 0.5], 0.5),
        Axis::linear("height, km", [-1.0, 0.4], 0.2),
    );
    let earth = body("Earth");
    let period = earth.circular_period(400e3);
    let n = TAU / period;
    let start = v(-3e3, 0.0);
    let slow = 3e3 / (3.0 * period);
    let half = 3e3 * n / 4.0;
    for (velocity, duration, color) in [
        (v(-slow, 0.0), period, Color::Orbit),
        (v(0.0, -half), period / 2.0, Color::Frame),
    ] {
        let path = path(n, start, velocity);
        let points = steps(0.0, duration, 200).map(|t| path(t) / 1e3);
        plot.curve(points.map(|p| (p.x, p.y)), color);
    }
    // Straight ahead with 3 m/s, held on the line against the Coriolis effect.
    let straight: f64 = 3.0;
    plot.curve([(-3.0, 0.0), (0.0, 0.0)], Color::Motion);
    let hold = 2.0 * n * 3e3;
    let left = |color| (Anchor::Left, color);
    let text = [
        (
            [-2.45, -0.88],
            format!(
                "a push inward: {:.2} m/s, {:.0} min",
                2.0 * half,
                period / 120.0
            ),
            Color::Frame,
        ),
        (
            [-2.3, 0.07],
            format!(
                "straight ahead: {:.1} m/s, {:.0} min",
                2.0 * straight + hold,
                3e3 / straight / 60.0
            ),
            Color::Motion,
        ),
        (
            [-2.1, -0.5],
            format!(
                "a push backward: {:.2} m/s, {:.0} min",
                2.0 * slow,
                period / 60.0
            ),
            Color::Orbit,
        ),
    ];
    for (at, text, color) in text {
        plot.label(at, DVec2::ZERO, &text, left(color));
    }
    plot.dot(0.0, 0.0, Color::Neutral);
    plot.label([0.0, 0.0], v(8.0, 9.0), "station", left(Color::Neutral));
    plot.finish()
}

/// A pilot who points at the station and pushes every five minutes, and one who pushes toward
/// the Earth and waits.
pub fn aiming() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("along the orbit, m", [-2250.0, 250.0], 250.0),
        Axis::linear("height, m", [-250.0, 2250.0], 250.0),
    );
    let n = TAU / body("Earth").circular_period(407e3);
    let start = Relative {
        position: DVec3::new(-500.0, 0.0, 0.0),
        velocity: DVec3::ZERO,
    };
    let mut ship = start;
    let mut points = vec![(-500.0, 0.0)];
    for _ in 0..8 {
        plot.dot(ship.position.x, ship.position.y, Color::Motion);
        ship.velocity -= 0.25 * ship.position.normalize();
        points.extend(steps(0.0, 300.0, 20).map(|time| {
            let DVec3 { x, y, .. } = ship.after(n, time).position;
            (x, y)
        }));
        ship = ship.after(n, 300.0);
    }
    plot.curve(points, Color::Motion);
    let half = PI / n;
    let velocity = start.velocity_to(DVec3::ZERO, n, half);
    let path = path(n, start.position.truncate(), velocity.truncate());
    let points: Vec<_> = steps(0.0, half, 60).map(path).map(|p| (p.x, p.y)).collect();
    plot.curve(points, Color::Orbit);
    plot.dot(0.0, 0.0, Color::Neutral);
    let left = |color| (Anchor::Left, color);
    for (at, text, color) in [
        (
            [-2150.0, 900.0],
            "eight pushes toward the station",
            Color::Motion,
        ),
        ([-1050.0, -180.0], "one push toward the Earth", Color::Orbit),
        ([20.0, 60.0], "station", Color::Neutral),
    ] {
        plot.label(at, DVec2::ZERO, text, left(color));
    }
    plot.finish()
}

/// The flight of the capstone: from 200 km, 60 degrees behind, to the station at 400 km.
pub fn chase() -> Canvas {
    let earth = body("Earth");
    let radius = earth.radius + 400e3;
    let low = (earth.radius + 200e3) / radius;
    let near = 1.0 - 10e3 / radius;
    // Lengths in radii and times in 1/n of the station's orbit.
    let rate = |r: f64| r.powf(-1.5);
    let half_way = |from: f64, to: f64| PI * (f64::midpoint(from, to)).powf(1.5);
    let hour = TAU / (earth.circular_period(400e3) / 3600.0);
    let mut angle = f64::to_radians(60.0);
    let mut time = 0.0;
    let mut record = vec![(0.0, angle, 1.0 - low)];
    let mut events = Vec::new();
    // Coasts until the angle is `until`, then rises along half an ellipse to `to`.
    let mut leg = |from: f64, to: f64, until: f64, name: &'static str| {
        let coast = (angle - until) / (rate(from) - 1.0);
        for part in steps(0.0, 1.0, 60).skip(1) {
            let behind = angle - (rate(from) - 1.0) * coast * part;
            record.push((time + coast * part, behind, 1.0 - from));
        }
        angle = until;
        time += coast;
        events.push((time, angle, 1.0 - from, name));
        let path = Ellipse::between(from, to);
        let duration = half_way(from, to);
        for part in steps(0.0, 1.0, 60).skip(1) {
            let place = path.at_mean(PI * part);
            let turned = place.to_angle().rem_euclid(TAU);
            let behind = until - turned + duration * part;
            record.push((time + duration * part, behind, 1.0 - place.length()));
        }
        angle = until - PI + duration;
        time += duration;
    };
    // The angle that remains after a rise is the one before it minus this gain.
    let gain = |from: f64, to: f64| PI - half_way(from, to);
    leg(low, near, 100e3 / radius + gain(low, near), "first rise");
    leg(near, 1.0, 1e3 / radius + gain(near, 1.0), "second rise");
    let mut plot = Plot::new(
        Axis::linear("time, hours", [0.0, 10.0], 1.0),
        Axis::log("distance to the station, km", [-2, 4]),
    );
    let distance = |angle: f64, down: f64| {
        (unit(angle) * (1.0 - down) - v(1.0, 0.0)).length() * radius / 1e3
    };
    plot.curve(
        record
            .iter()
            .map(|&(t, a, down)| (t / hour, distance(a, down))),
        Color::Orbit,
    );
    let arrival = time / hour;
    // The last kilometer: a three-hundredth of the distance per second.
    let last = steps(0.0, 4.6, 60).map(|x| (arrival + x * 300.0 / 3600.0, (-x).exp()));
    plot.curve(last, Color::Frame);
    for (when, angle, down, name) in events {
        let far = distance(angle, down);
        plot.dot(when / hour, far, Color::Motion);
        plot.label(
            [when / hour, far],
            v(-8.0, -9.0),
            name,
            (Anchor::Right, Color::Motion),
        );
    }
    plot.label(
        [arrival + 0.15, 0.4],
        DVec2::ZERO,
        "final approach",
        (Anchor::Left, Color::Frame),
    );
    plot.label(
        [0.4, 1900.0],
        v(0.0, -14.0),
        "200 km low, and catching up",
        (Anchor::Left, Color::Orbit),
    );
    plot.finish()
}

/// The port of a station that keeps its direction in space, at eight places of its orbit.
pub fn port_direction() -> Canvas {
    let mut c = Canvas::new(v(-6.4, -5.7), v(12.8, 11.0), 32.0);
    let radius = 4.4;
    c.area(ring(DVec2::ZERO, 2.2), Color::Neutral);
    c.note(DVec2::ZERO, "Earth", Anchor::Center, Color::Neutral);
    c.circle(DVec2::ZERO, radius, Color::Frame);
    // The port looks back along the orbit at the first place.
    let first = f64::to_radians(-45.0);
    let port = -unit(first).perp();
    for number in 0..8 {
        let angle = first + f64::from(number) * PI / 4.0;
        let place = radius * unit(angle);
        let behind = radius * unit(angle - 0.36);
        let (side, color) = (port.perp(), Color::Frame);
        let corners = [(-0.3, 0.55), (0.3, 0.55), (0.3, -0.55), (-0.3, -0.55)];
        c.area(
            corners.map(|(along, across)| place + port * along + side * across),
            color,
        );
        let is_good = number == 0;
        let arrow = if is_good { Color::Other } else { Color::Motion };
        c.arrow(place + port * 0.3, place + port * 1.25, arrow);
        c.dot(behind, Color::Orbit);
    }
    let flight = 1.2 * radius * unit(f64::to_radians(15.0));
    c.arrow(
        flight,
        flight + unit(f64::to_radians(105.0)) * 1.3,
        Color::Neutral,
    );
    for (at, text, anchor, color) in [
        (
            v(3.9, -4.7),
            "here the port looks at the ship",
            Anchor::Center,
            Color::Other,
        ),
        (
            v(-6.2, 4.9),
            "station with its port",
            Anchor::Left,
            Color::Frame,
        ),
        (v(-6.2, 4.35), "ship behind it", Anchor::Left, Color::Orbit),
    ] {
        c.note(at, text, anchor, color);
    }
    c
}

pub fn combined_burn() -> Canvas {
    let mut c = Canvas::new(v(-0.5, -0.55), v(8.0, 2.9), 55.0);
    let foot = v(0.3, 0.0);
    let old = foot + v(4.4, 0.0);
    let new = foot + unit(0.38) * 5.4;
    c.arrow(foot, old, Color::Frame);
    c.arrow(foot, new, Color::Orbit);
    c.arrow(old, new, Color::Motion);
    c.arc(foot, 1.5, [0.0, 0.38], Color::Neutral);
    c.label(foot + unit(0.19) * 1.8, "𝑖", Anchor::Center, Color::Neutral);
    c.label(foot + v(2.6, -0.3), "𝑣_{1}", Anchor::Center, Color::Frame);
    c.label(foot + v(2.3, 1.35), "𝑣_{2}", Anchor::Center, Color::Orbit);
    c.label(
        (old + new) / 2.0 + v(0.2, -0.05),
        "Δ𝑣",
        Anchor::Left,
        Color::Motion,
    );
    c
}

pub fn local_frame() -> Canvas {
    let mut c = Canvas::new(v(-3.6, -2.3), v(8.0, 4.4), 55.0);
    let center = v(0.0, -6.0);
    let radius = 6.0;
    let arc =
        |r: f64| steps(-0.62, 0.62, 60).map(move |a| center + unit(FRAC_PI_2 + a) * r);
    c.fill(
        arc(4.4).chain([center + v(2.6, 3.0), center + v(-2.6, 3.0)]),
        Color::Planet,
        0.35,
    );
    c.curve(arc(radius), Color::Orbit);
    c.arrow(DVec2::ZERO, v(2.6, 0.0), Color::Frame);
    c.arrow(DVec2::ZERO, v(0.0, 1.6), Color::Frame);
    c.dashed(DVec2::ZERO, v(0.0, -1.55), Color::Neutral);
    c.dot(DVec2::ZERO, Color::Neutral);
    let other = v(1.7, 0.95);
    ship(&mut c, other, 0.3, 24.0, Color::Motion);
    c.arrow(DVec2::ZERO, other * 0.86, Color::Motion);
    c.label(v(2.85, 0.0), "𝑥 forward", Anchor::Left, Color::Frame);
    c.label(v(0.15, 1.65), "𝑦 outward", Anchor::Left, Color::Frame);
    c.note(v(-0.15, 0.2), "station", Anchor::Right, Color::Neutral);
    c.note(v(2.0, 1.2), "ship at (𝑥, 𝑦)", Anchor::Left, Color::Motion);
    c.note(v(-3.4, -0.7), "orbit", Anchor::Left, Color::Orbit);
    c
}

pub fn transfer_costs() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("radius of the new orbit, in radii of the old one", [0, 3]),
        Axis::linear("burn, in units of the circular speed", [0.0, 0.6], 0.1),
    );
    plot.function(|ratio| hohmann(ratio)[0], Color::Orbit);
    plot.function(|ratio| hohmann(ratio)[1], Color::Frame);
    plot.function(|ratio| hohmann(ratio).iter().sum(), Color::Motion);
    plot.dashed([(1.0, SQRT_2 - 1.0), (1e3, SQRT_2 - 1.0)], Color::Neutral);
    let left = |color| (Anchor::Left, color);
    plot.label(
        [1.6, 0.32],
        DVec2::ZERO,
        "both",
        (Anchor::Right, Color::Motion),
    );
    plot.label([5.2, 0.24], DVec2::ZERO, "first burn", left(Color::Orbit));
    plot.label([30.0, 0.16], DVec2::ZERO, "second burn", left(Color::Frame));
    plot.label(
        [1.1, SQRT_2 - 1.0],
        v(0.0, 8.0),
        "leaving forever",
        left(Color::Neutral),
    );
    let earth = body("Earth");
    let geostationary = (earth.radius + 35_793e3) / (earth.radius + 400e3);
    for (ratio, name, offset) in [
        (geostationary, "geostationary", v(-6.0, 9.0)),
        (15.58, "the most expensive", v(4.0, 9.0)),
    ] {
        let sum: f64 = hohmann(ratio).iter().sum();
        plot.dot(ratio, sum, Color::Motion);
        let anchor = if offset.x < 0.0 {
            Anchor::Right
        } else {
            Anchor::Left
        };
        plot.label([ratio, sum], offset, name, (anchor, Color::Motion));
    }
    plot.finish()
}

pub fn cost_map() -> Canvas {
    let mut c = Canvas::points(560.0, 330.0);
    let [sun, earth, moon, mars] = ["Sun", "Earth", "Moon", "Mars"].map(body);
    let radius = earth.radius + 400e3;
    let speed = earth.circular_speed(400e3);
    let to = |distance: f64| hohmann(distance / radius).map(|part| part * speed);
    let from_ground = |body: &Body, altitude: f64| {
        let [first, second] = hohmann((body.radius + altitude) / body.radius);
        body.circular_speed(0.0) * (1.0 + first + second)
    };
    let geo = to(earth.radius + 35_793e3);
    let lunar_distance = moon.orbit.expect("an orbit").semi_major_axis;
    let lunar = to(lunar_distance);
    let moon_speed = ((earth.mu() + moon.mu()) / lunar_distance).sqrt();
    let at_moon =
        (earth.mu() * (2.0 / lunar_distance - 2.0 / (radius + lunar_distance))).sqrt();
    let home = earth.orbit.expect("an orbit").semi_major_axis;
    let there = mars.orbit.expect("an orbit").semi_major_axis;
    let excess = hohmann(there / home).map(|part| part * (sun.mu() / home).sqrt());
    let [y0, y1] = [165.0, 165.0];
    let nodes = [
        (v(52.0, y0), ["Earth", "ground"]),
        (v(172.0, y1), ["Earth", "400 km"]),
        (v(300.0, 285.0), ["orbit to", "36,000 km"]),
        (v(430.0, 285.0), ["geostationary", "orbit"]),
        (v(300.0, 165.0), ["way to", "the Moon"]),
        (v(400.0, 165.0), ["Moon", "100 km"]),
        (v(506.0, 165.0), ["Moon", "ground"]),
        (v(300.0, 45.0), ["way to", "Mars"]),
        (v(400.0, 45.0), ["Mars", "300 km"]),
        (v(506.0, 45.0), ["Mars", "ground"]),
    ];
    let edges = [
        (0, 1, from_ground(earth, 400e3)),
        (1, 2, geo[0]),
        (2, 3, geo[1]),
        (1, 4, lunar[0]),
        (4, 5, leave(moon, 100e3, moon_speed - at_moon)),
        (5, 6, from_ground(moon, 100e3)),
        (1, 7, leave(earth, 400e3, excess[0])),
        (7, 8, leave(mars, 300e3, excess[1])),
        (8, 9, from_ground(mars, 300e3)),
    ];
    let small = Text {
        font: Font::Sans,
        size: 11.0,
        bold: true,
        color: Color::Motion,
        ..Text::default()
    };
    for (from, to, cost) in edges {
        let [a, b] = [nodes[from].0, nodes[to].0];
        c.line(a, b, Color::Motion);
        let text = format!("{:.2}", cost / 1e3);
        let offset = if a.y == b.y {
            v(0.0, 9.0)
        } else {
            v(-16.0, 9.0 * (b.y - a.y).signum())
        };
        let middle = if a.y == b.y {
            // Between the boxes, not between the centers.
            (a + b) / 2.0
        } else {
            a.lerp(b, 0.5)
        };
        c.text(middle + offset, &text, small);
    }
    for (center, lines) in nodes {
        let width = if lines[0].len() > 10 { 92.0 } else { 62.0 };
        c.panel(
            center - v(width, 38.0) / 2.0,
            center + v(width, 38.0) / 2.0,
            Color::Paper,
            Color::Paper,
        );
        block(&mut c, center, v(width, 38.0), &lines, Color::Orbit);
    }
    c
}
