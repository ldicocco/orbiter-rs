//! Docking, ships that fly as one, and cargo (Chapters 14 to 16).

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::animation::{Animation, Animations, Motion, MovingPart};
use orbiter_core::composite::{Composite, Member};
use orbiter_core::docking::mated;
use orbiter_core::frames::Frame;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::mfd;
use orbiter_core::rigid::RigidBody;
use orbiter_core::ships::{delta_glider, shuttle_pb};
use orbiter_core::vessel::{Attachment, Group};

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

/// The errors of a ship before a port, from above.
pub fn errors() -> Canvas {
    let mut c = Canvas::new(v(-5.2, -4.6), v(18.4, 7.4), 28.0);
    let turned = -16_f64.to_radians();
    let ahead = unit(turned);
    let port = v(0.0, -2.4);
    let goal = v(10.4, 0.0);
    c.area(
        rectangle(goal + v(0.4, -2.0), goal + v(2.4, 2.0)),
        Color::Frame,
    );
    c.area(
        rectangle(goal + v(0.0, -0.5), goal + v(0.4, 0.5)),
        Color::Frame,
    );
    ship(&mut c, port - ahead * 1.95, turned, 110.0, Color::Orbit);
    // The path, and the plane of the own port.
    c.dashed(v(-4.4, 0.0), goal, Color::Frame);
    let aside = ahead.perp();
    let on_path = port + aside * (-port.y / aside.y);
    c.arrow(port, on_path, Color::Motion);
    c.dashed(port, port + ahead * 6.0, Color::Neutral);
    // The same direction as that of the path.
    c.arrow(port, port + v(6.4, 0.0), Color::Frame);
    c.arc(port, 4.6, [turned, 0.0], Color::Other);

    c.line(port, goal, Color::Neutral);
    c.dot(port, Color::Neutral);
    c.dot(goal, Color::Neutral);

    for (at, text, anchor, color) in [
        (
            on_path + v(-0.55, -1.0),
            "offset",
            Anchor::Right,
            Color::Motion,
        ),
        (v(4.9, -3.15), "aim", Anchor::Left, Color::Other),
        (
            v(4.2, 0.4),
            "path to the port",
            Anchor::Center,
            Color::Frame,
        ),
        (v(7.2, -1.3), "way", Anchor::Left, Color::Neutral),
        (goal + v(1.4, 2.4), "station", Anchor::Center, Color::Frame),
    ] {
        c.note(at, text, anchor, color);
    }
    c
}

pub fn corridor() -> Canvas {
    // One unit is ten meters; heights and lengths have the same scale.
    let mut c = Canvas::new(v(-4.5, -7.6), v(60.0, 15.2), 7.6);
    let cone = |distance: f64| mfd::docking::corridor(10.0 * distance) / 10.0;
    c.area(
        [
            v(0.0, cone(0.0)),
            v(54.0, cone(54.0)),
            v(54.0, -cone(54.0)),
            v(0.0, -cone(0.0)),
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
    let ship = delta_glider(false);
    let back = ship.groups.iter().find(|(group, _)| *group == Group::Back);
    let thrusters = back.into_iter().flat_map(|(_, members)| members);
    let thrust: f64 = thrusters
        .map(|&member| ship.thrusters[member].engine.thrust)
        .sum();
    // The main tank is filled to 40 percent, and the small one is full.
    let mass = ship.empty_mass + 0.4 * ship.tanks[0].capacity + ship.tanks[1].capacity;
    let limit = |distance: f64| (2.0 * thrust / mass * distance).sqrt();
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

pub fn composite_axes() -> Canvas {
    let mut c = Canvas::new(v(-9.5, -7.4), v(29.0, 13.4), 15.6);
    // A ShuttlePB on the nose port of a Delta-glider: its top looks back.
    let ships = [delta_glider(false), shuttle_pb()];
    let small = mated(&ships[0].ports[0], &ships[1].ports[0]);
    let member = |frame, mass, inertia| Member {
        frame,
        mass,
        body: RigidBody {
            inertia,
            damping: 0.0,
        },
    };
    let whole = Composite::new(&[
        member(Frame::default(), 16_760.0, DELTA_GLIDER),
        member(small, 1_250.0, SHUTTLE_PB),
    ]);
    ship_side(&mut c, v(0.0, 0.0), 0.0, 270.0, Color::Planet);
    let pose = Pose {
        at: side(small.origin),
        scale: 1.0,
        attitude: small.rotation,
        camera: FROM_THE_RIGHT,
    };
    Model::shuttle_pb().draw(&mut c, &pose, Color::Orbit);
    // The angle between the glider's axes and the principal ones, in the plane y, z.
    let ahead = whole.principal * DVec3::Z;
    let tilt = (ahead.y / ahead.z).atan();
    let middle = side(whole.center);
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
            "Delta-glider, 16.8 t".to_owned(),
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
    let tilt = 0.35;
    let hold = Attachment {
        to_parent: false,
        place: DVec3::new(2.8, 0.85, 0.0),
        direction: unit(FRAC_PI_2 - tilt).extend(0.0),
        up: unit(-tilt).extend(0.0),
        name: String::new(),
        is_loose: false,
        part: None,
    };
    let below = Attachment {
        to_parent: true,
        place: DVec3::NEG_Y * 2.4,
        direction: DVec3::NEG_Y,
        up: DVec3::X,
        ..hold.clone()
    };
    let frame = hold.frame() * hold.grip(&below, None);
    let place = |x, y| {
        let place = frame.origin + frame.rotation * DVec3::new(x, y, 0.0);
        parent + place.truncate()
    };
    let hook = place(0.0, -2.4);
    let child = place(0.0, 0.0);
    let corners = rectangle(v(-1.3, -0.9), v(1.3, 0.9)).map(|p| place(p.x, p.y));
    c.area(corners, Color::Orbit);
    c.line(hook, place(0.0, -0.9), Color::Neutral);
    for (vector, color) in [(hold.direction, Color::Motion), (hold.up, Color::Other)] {
        c.arrow(hook, hook + vector.truncate() * 1.5, color);
    }
    c.arrow(child, place(1.9, 0.0), Color::Neutral);
    c.arrow(child, place(0.0, 1.7), Color::Neutral);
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

/// A robot arm in three positions, and the triangle from which its joints follow.
pub fn arm() -> Canvas {
    let mut c = Canvas::new(v(-4.6, -2.0), v(15.4, 8.4), 28.0);
    let length = 3.0;
    let shoulder = DVec3::ZERO;
    let part = |hinge, parent| MovingPart {
        animation: usize::from(parent == Some(0)),
        during: [0.0, 1.0],
        mesh: 0,
        groups: Vec::new(),
        motion: Motion::Turn {
            hinge,
            axis: DVec3::NEG_X,
            angle: PI,
        },
        parent,
    };
    let joint = Animation {
        drawn: 0.0,
        start: 0.0,
        word: None,
    };
    let elbow = shoulder + length * DVec3::Z;
    let animations = Animations {
        list: vec![joint; 2],
        parts: vec![part(shoulder, None), part(elbow, Some(0))],
    };
    let hand = Attachment {
        to_parent: false,
        place: elbow + length * DVec3::Z,
        direction: DVec3::Z,
        up: DVec3::Y,
        name: String::new(),
        is_loose: true,
        part: Some(1),
    };
    // Seen from the side, with the nose to the right.
    let flat = |place: DVec3| v(place.z, place.y);
    ship_side(&mut c, v(-0.9, -0.72), 0.0, 170.0, Color::Planet);
    let mut bent = [DVec2::ZERO; 2];
    for (angles, color) in [
        ([0.0, 0.0], Color::Faint),
        ([35.0, 0.0], Color::Faint),
        ([75.0, 70.0], Color::Orbit),
    ] {
        let changes = animations.changes(&angles.map(|angle| angle / 180.0));
        let knee = flat(changes[0].transform_point3(elbow));
        let end = hand.moved(&changes);
        let tip = flat(end.place);
        let width = if color == Color::Orbit { 4.0 } else { 2.5 };
        c.stroke([flat(shoulder), knee, tip], color, width, "");
        c.dot(knee, color);
        if color == Color::Orbit {
            bent = [knee, tip];
            c.arrow(tip, tip + flat(end.direction) * 1.3, Color::Motion);
            c.arrow(tip, tip + flat(end.up) * 1.3, Color::Other);
        }
    }
    let [knee, tip] = bent;
    let foot = flat(shoulder);
    c.dashed(foot, tip, Color::Neutral);
    c.dashed(knee, knee + (knee - foot) * 0.45, Color::Neutral);
    c.dot(foot, Color::Neutral);
    c.dot(tip, Color::Neutral);
    let angle = |way: DVec2| way.y.atan2(way.x);
    c.arc(foot, 1.1, [0.0, angle(knee - foot)], Color::Frame);
    c.arc(
        knee,
        0.8,
        [angle(knee - foot), angle(tip - knee)],
        Color::Frame,
    );
    for (at, text, anchor, color) in [
        (v(1.2, 0.45), "shoulder", Anchor::Left, Color::Frame),
        (knee + v(0.45, 0.75), "elbow", Anchor::Left, Color::Frame),
        (v(6.2, 0.35), "at rest", Anchor::Left, Color::Neutral),
        (
            (foot + tip) / 2.0 + v(-0.25, 0.2),
            "𝑠",
            Anchor::Right,
            Color::Neutral,
        ),
        (
            (foot + knee) / 2.0 + v(0.25, 0.0),
            "𝐿",
            Anchor::Left,
            Color::Orbit,
        ),
        (
            (tip + knee) / 2.0 + v(0.0, -0.45),
            "𝐿",
            Anchor::Center,
            Color::Orbit,
        ),
        (tip + v(-0.5, 0.95), "hand", Anchor::Right, Color::Motion),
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
