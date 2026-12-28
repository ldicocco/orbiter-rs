//! Docking, ships that fly as one, and cargo (Chapters 14 to 16).

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::glam::{DMat3, DQuat, DVec2, DVec3};

use super::model::{FROM_THE_RIGHT, Model, Pose, turned};
use super::turning::{DELTA_GLIDER, SHUTTLE_PB};
use crate::canvas::{Anchor, Canvas, Color, rectangle, ring, steps, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, ship, ship_side};

pub fn ports() -> Canvas {
    let mut c = Canvas::new(v(-4.6, -4.2), v(15.6, 8.0), 28.0);
    // The ship stands on its nose, so that the port on its back looks at the station's.
    let pose = Pose {
        at: DVec2::ZERO,
        scale: 0.95,
        attitude: turned(DVec3::X, -FRAC_PI_2),
        camera: FROM_THE_RIGHT,
    };
    Model::shuttle_pb().draw(&mut c, &pose, Color::Orbit);
    let port = pose.place(DVec3::new(0.0, 1.3, -1.0));
    let along = pose.place(DVec3::new(0.0, 3.4, -1.0));
    let around = pose.place(DVec3::new(0.0, 1.3, -3.4));
    let wall = v(8.4, port.y);
    c.area(
        rectangle(wall + v(0.0, -2.2), wall + v(2.4, 2.2)),
        Color::Frame,
    );
    c.area(
        rectangle(wall + v(-0.5, -0.7), wall + v(0.0, 0.7)),
        Color::Frame,
    );
    let gate = wall - v(0.5, 0.0);
    c.dashed(port, gate, Color::Neutral);
    c.arrow(port, along, Color::Motion);
    c.arrow(port, around, Color::Other);
    c.arrow(gate, gate - v(2.0, 0.0), Color::Motion);
    c.arrow(gate, gate + v(0.0, 2.3), Color::Other);
    c.dot(port, Color::Neutral);
    c.dot(gate, Color::Neutral);
    c.label(along + v(0.0, -0.4), "𝐝", Anchor::Center, Color::Motion);
    c.label(gate + v(-1.9, -0.4), "𝐝", Anchor::Center, Color::Motion);
    c.label(around + v(0.3, 0.0), "𝐮", Anchor::Left, Color::Other);
    c.label(gate + v(-0.3, 2.2), "𝐮", Anchor::Right, Color::Other);
    c.note(
        port + v(0.2, -0.95),
        "reference",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(v(0.0, -3.9), "ShuttlePB", Anchor::Center, Color::Orbit);
    c.note(wall + v(1.2, 0.0), "station", Anchor::Center, Color::Frame);
    c
}

pub fn corridor() -> Canvas {
    // One unit is ten meters; heights and lengths have the same scale.
    let mut c = Canvas::new(v(-4.5, -7.6), v(60.0, 15.2), 7.6);
    let cone = |distance: f64| 0.0875 * distance + 0.03;
    c.area(
        [
            v(0.0, 0.03),
            v(54.0, cone(54.0)),
            v(54.0, -cone(54.0)),
            v(0.0, -0.03),
        ],
        Color::Frame,
    );
    c.dashed(v(0.0, 0.0), v(54.0, 0.0), Color::Neutral);
    for gate in (1..=10).map(|i| f64::from(i) * 5.0) {
        c.stroke([v(gate, -0.5), v(gate, 0.5)], Color::Orbit, 2.0, "");
    }
    c.fill(rectangle(v(-3.6, -2.6), v(-0.3, 2.6)), Color::Neutral, 0.35);
    c.fill(rectangle(v(-0.3, -0.35), v(0.0, 0.35)), Color::Motion, 1.0);
    c.arc(DVec2::ZERO, 32.0, [0.0, 0.0875f64.atan()], Color::Neutral);
    c.note(v(33.2, 1.35), "5°", Anchor::Left, Color::Neutral);
    ship_side(&mut c, v(43.0, 2.2), PI, 24.0, Color::Orbit);
    c.arrow(v(41.0, 2.2), v(36.4, 1.95), Color::Motion);
    for (at, text, anchor, color) in [
        (v(0.0, 5.6), "port", Anchor::Center, Color::Motion),
        (
            v(16.0, 3.4),
            "the cross is green inside",
            Anchor::Center,
            Color::Frame,
        ),
        (
            v(16.0, -3.4),
            "and red outside",
            Anchor::Center,
            Color::Motion,
        ),
        (
            v(27.0, -6.2),
            "ten gates of the head-up display, 50 m apart",
            Anchor::Center,
            Color::Orbit,
        ),
        (v(43.0, 6.4), "ship", Anchor::Center, Color::Orbit),
    ] {
        c.note(at, text, anchor, color);
    }
    c.dashed(v(0.0, 4.6), v(0.0, 0.8), Color::Motion);
    c
}

pub fn braking() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("distance, m", [-1, 4]),
        Axis::log("closing speed, m/s", [-2, 2]),
    );
    // The small thrusters that push backward: 200 N on 1250 kg.
    let limit = |distance: f64| (2.0 * 200.0 / 1250.0 * distance).sqrt();
    let area: Vec<_> = steps(-1.0, 4.0, 60)
        .map(|exponent| 10f64.powf(exponent))
        .filter(|&distance| limit(distance) <= 100.0)
        .map(|distance| plot.at(distance, limit(distance)))
        .chain([plot.at(1e4, 100.0), plot.at(0.1, 100.0)])
        .collect();
    plot.canvas().fill(area, Color::Motion, 0.12);
    plot.function(limit, Color::Motion);
    plot.function(|distance| (distance / 100.0).max(0.05), Color::Orbit);
    let left = |color| (Anchor::Left, color);
    plot.label(
        [1.0, 25.0],
        DVec2::ZERO,
        "too fast to stop",
        left(Color::Motion),
    );
    plot.label(
        [25.0, 0.13],
        DVec2::ZERO,
        "a hundredth of the distance per second",
        left(Color::Orbit),
    );
    plot.dashed([(0.5, 0.01), (0.5, 100.0)], Color::Neutral);
    plot.label([0.5, 0.017], v(6.0, 0.0), "caught", left(Color::Neutral));
    plot.finish()
}

/// Where the original puts six equal masses that have the inertia `j` per kilogram: the
/// distances from the center along x, y and z.
fn point_distances(j: DVec3) -> DVec3 {
    let sum = j.x + j.y + j.z;
    ((DVec3::splat(sum) - 2.0 * j) * 1.5).abs().map(f64::sqrt)
}

/// The sides of a DG from its right: up (y) and forward (z).
fn side(p: DVec3) -> DVec2 {
    v(p.z, p.y)
}

pub fn six_points() -> Canvas {
    let mut c = Canvas::new(v(-9.5, -9.0), v(41.0, 16.4), 11.0);
    let j = DELTA_GLIDER;
    let far = point_distances(j);
    // From above and from the right.
    for (x, title, flat, names) in [
        (0.0, "from above", [2, 0], ["𝑧", "𝑥"]),
        (20.5, "from the right", [2, 1], ["𝑧", "𝑦"]),
    ] {
        let center = v(x, 0.0);
        if title == "from above" {
            ship(&mut c, center - v(0.6, 0.0), 0.0, 176.0, Color::Faint);
        } else {
            ship_side(&mut c, center, 0.0, 176.0, Color::Faint);
        }
        // Forward is to the right; from above, the ship's right side is below.
        let sign = if title == "from above" { -1.0 } else { 1.0 };
        for (axis, direction) in flat.into_iter().zip([v(1.0, 0.0), v(0.0, sign)]) {
            for end in [-1.0, 1.0] {
                let at = center + direction * far[axis] * end;
                c.stroke([center, at], Color::Orbit, 0.9, "3 3");
                c.disc(at, c.pt(6.0), Color::Orbit);
            }
        }
        c.disc(center, c.pt(6.0), Color::Orbit);
        c.dot(center, Color::Motion);
        let [ahead, aside] = flat.map(|axis| far[axis]);
        c.note(
            center + v(ahead + 0.2, 1.1),
            &format!("{} = ±{ahead:.1} m", names[0]),
            Anchor::Center,
            Color::Orbit,
        );
        c.note(
            center + v(0.9, aside * 1.0 + 0.9),
            &format!("{} = ±{aside:.1} m", names[1]),
            Anchor::Left,
            Color::Orbit,
        );
        heading(&mut c, v(x, -8.4), title);
    }
    c
}

/// The inertia of a body per kilogram about a point `offset` meters away from its center.
fn shifted(j: DMat3, offset: DVec3) -> DMat3 {
    let outer =
        DMat3::from_cols(offset * offset.x, offset * offset.y, offset * offset.z);
    j + DMat3::from_diagonal(DVec3::splat(offset.length_squared())) - outer
}

pub fn composite_axes() -> Canvas {
    let mut c = Canvas::new(v(-9.5, -7.4), v(29.0, 13.4), 15.6);
    // A ShuttlePB on the nose port of a Delta-glider: its top looks back.
    let [glider, small] = [24_500.0, 1_250.0];
    let nose = DVec3::new(0.0, -0.49, 10.076);
    let top = DVec3::new(0.0, 1.3, -1.0);
    // The small ship's y axis is the glider's -z, and its -z axis the glider's y.
    let turn = DMat3::from_cols(DVec3::NEG_X, DVec3::NEG_Z, DVec3::NEG_Y);
    let place = nose - turn * top;
    let center = place * small / (glider + small);
    let total = shifted(DMat3::from_diagonal(DELTA_GLIDER), -center) * glider
        + shifted(
            turn * DMat3::from_diagonal(SHUTTLE_PB) * turn.transpose(),
            place - center,
        ) * small;
    ship_side(&mut c, v(0.0, 0.0), 0.0, 270.0, Color::Planet);
    let pose = Pose {
        at: side(place),
        scale: 1.0,
        attitude: DQuat::from_mat3(&turn),
        camera: FROM_THE_RIGHT,
    };
    Model::shuttle_pb().draw(&mut c, &pose, Color::Orbit);
    // The angle between the glider's axes and the principal ones, in the plane y, z.
    let tilt = 0.5 * (-2.0 * total.y_axis.z).atan2(total.y_axis.y - total.z_axis.z);
    let middle = side(center);
    for (angle, color) in [(0.0, Color::Neutral), (tilt, Color::Motion)] {
        for (direction, length) in [(unit(angle), 16.5), (unit(angle).perp(), 4.8)] {
            let far = direction * length;
            let near = direction * -length.min(8.0);
            if color == Color::Motion {
                c.stroke([middle + near, middle + far], color, 1.6, "");
            } else {
                c.dashed(middle + near, middle + far, color);
            }
        }
    }
    c.dot(middle, Color::Motion);
    c.dot(DVec2::ZERO, Color::Neutral);
    let degrees = tilt.to_degrees().abs();
    for (at, text, anchor, color) in [
        (
            v(-9.2, -5.4),
            "dashed: the axes that the original uses".to_owned(),
            Anchor::Left,
            Color::Neutral,
        ),
        (
            v(-9.2, -6.7),
            format!("orange: the true principal axes, turned by {degrees:.2}°"),
            Anchor::Left,
            Color::Motion,
        ),
        (
            v(-3.4, 5.0),
            "Delta-glider, 24.5 t".to_owned(),
            Anchor::Center,
            Color::Orbit,
        ),
        (
            v(13.8, 4.6),
            "ShuttlePB, 1.25 t".to_owned(),
            Anchor::Center,
            Color::Orbit,
        ),
    ] {
        c.note(at, &text, anchor, color);
    }
    c
}

pub fn attachment_frames() -> Canvas {
    let mut c = Canvas::new(v(-7.2, -4.0), v(21.6, 9.0), 20.4);
    ship_side(&mut c, v(-1.0, -0.8), 0.0, 240.0, Color::Planet);
    let parent = v(-1.2, -0.3);
    c.arrow(parent, parent + v(1.9, 0.0), Color::Neutral);
    c.arrow(parent, parent + v(0.0, 1.9), Color::Neutral);
    c.dot(parent, Color::Neutral);
    c.note(
        parent + v(-0.2, -0.5),
        "ship",
        Anchor::Right,
        Color::Neutral,
    );
    // A satellite on the back of the ship, a little turned.
    let hook = v(1.6, 0.55);
    let tilt = 0.35;
    let direction = unit(FRAC_PI_2 - tilt);
    let child = hook + direction * 2.4;
    let corners =
        rectangle(v(-1.3, -0.9), v(1.3, 0.9)).map(|p| child + unit(-tilt).rotate(p));
    c.area(corners, Color::Orbit);
    c.line(hook, child - direction * 0.9, Color::Neutral);
    c.arrow(hook, hook + direction * 1.35, Color::Motion);
    c.arrow(hook, hook + unit(-tilt) * 1.6, Color::Other);
    c.arrow(child, child + unit(-tilt) * 1.9, Color::Neutral);
    c.arrow(child, child + direction * 1.7, Color::Neutral);
    c.arrow(parent, hook, Color::Frame);
    c.dot(hook, Color::Motion);
    c.dot(child, Color::Neutral);
    for (at, text, anchor, color) in [
        (
            v(4.9, 0.3),
            "𝐮: which side is up",
            Anchor::Left,
            Color::Other,
        ),
        (v(5.9, 3.0), "satellite", Anchor::Left, Color::Orbit),
        (
            v(5.9, 2.2),
            "its place follows from",
            Anchor::Left,
            Color::Neutral,
        ),
        (
            v(5.9, 1.55),
            "the two points and directions",
            Anchor::Left,
            Color::Neutral,
        ),
        (v(0.95, 1.75), "𝐝", Anchor::Right, Color::Motion),
        (v(0.1, -0.55), "𝐚", Anchor::Center, Color::Frame),
    ] {
        c.note(at, text, anchor, color);
    }
    c
}

pub fn release() -> Canvas {
    let mut c = Canvas::new(v(-9.5, -7.0), v(37.0, 16.4), 12.6);
    let spin = f64::to_radians(10.0);
    let arm = 4.0;
    let push = 0.3;
    let foot = v(0.0, arm);
    // The point of the ship moves with the spin, and the spring adds its push.
    let velocity = foot.perp() * spin + v(0.0, push);
    let free = |time: f64| foot + velocity * time;
    let other = v(19.0, 0.0);
    for (center, title) in [
        (DVec2::ZERO, "seen from outside"),
        (other, "seen from the ship"),
    ] {
        ship(&mut c, center, 0.0, 78.0, Color::Planet);
        c.dot(center, Color::Neutral);
        c.stroke(ring(center, arm), Color::Faint, 1.0, "3 3");
        heading(&mut c, center + v(0.0, -6.3), title);
    }
    let limits = |p: &DVec2| p.y < 8.8 && p.x.abs() < 9.2 && p.y > -7.4;
    c.curve(
        steps(0.0, 14.0, 60).map(free).take_while(limits),
        Color::Orbit,
    );
    let seen = |time: f64| unit(-spin * time).rotate(free(time));
    c.curve(
        steps(0.0, 40.0, 200)
            .map(seen)
            .take_while(limits)
            .map(|p| other + p),
        Color::Orbit,
    );
    for time in (0..20).map(|i| f64::from(i) * 2.0) {
        if limits(&free(time)) && time <= 14.0 {
            c.disc(free(time), c.pt(2.4), Color::Orbit);
        }
        if steps(0.0, time, 40).map(seen).all(|p| limits(&p)) {
            c.disc(other + seen(time), c.pt(2.4), Color::Orbit);
        }
    }
    c.arrow(foot, foot + foot.perp() * spin * 3.6, Color::Frame);
    c.arrow(foot, foot + v(0.0, push) * 8.0, Color::Motion);
    c.turn(DVec2::ZERO, 5.4, [-0.5, 0.35], Color::Neutral);
    c.note(v(5.8, 0.4), "10°/s", Anchor::Left, Color::Neutral);
    c.note(v(0.4, 6.4), "spring", Anchor::Left, Color::Motion);
    c.note(v(-0.7, 3.2), "spin", Anchor::Right, Color::Frame);
    c
}
