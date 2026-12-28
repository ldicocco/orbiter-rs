//! Rockets, thrusters, meshes and the first flight (Chapters 4 to 7), and the keyboard
//! (Appendix D).

use std::f64::consts::FRAC_PI_2;

use orbiter_core::bodies::find;
use orbiter_core::glam::{DQuat, DVec2, DVec3};

use super::model::{FROM_ABOVE, FROM_BEHIND, FROM_THE_RIGHT, Model, Pose, turned};
use crate::canvas::{Anchor, Canvas, Color, Font, Text, ring, steps, v};
use crate::orbit::{Projection, fall};
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, planet};

pub fn throwing() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear(
            "mass thrown away, as a part of the start mass",
            [0.0, 0.8],
            0.1,
        ),
        Axis::linear("speed, in units of the throwing speed", [0.0, 1.0], 0.2),
    );
    // 60 % of the ship is thrown away in equal pieces, as fast as possible.
    let total = 0.6;
    for (count, color, name) in [
        (1, Color::Other, "one piece"),
        (3, Color::Frame, "3 pieces"),
        (10, Color::Motion, "10 pieces"),
    ] {
        let piece = total / f64::from(count);
        let mut points = vec![(0.0, 0.0)];
        let mut speed = 0.0;
        for thrown in (1..=count).map(|i| f64::from(i) * piece) {
            points.push((thrown, speed));
            // The piece and the ship fly apart with speed 1.
            speed += piece / (1.0 - thrown + piece);
            points.push((thrown, speed));
        }
        plot.curve(points, color);
        plot.label([total, speed], v(8.0, 0.0), name, (Anchor::Left, color));
    }
    let rocket = |part: f64| -(1.0 - part).ln();
    plot.curve(
        steps(0.0, total, 200).map(|part| (part, rocket(part))),
        Color::Orbit,
    );
    plot.label(
        [total, rocket(total)],
        v(8.0, 4.0),
        "a rocket: ln (𝑚_{0}/𝑚)",
        (Anchor::Left, Color::Orbit),
    );
    plot.finish()
}

pub fn mass_ratio() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("mass ratio 𝑚_{0}/𝑚_{1}", [1.0, 20.0], 1.0),
        Axis::linear("Δ𝑣 / 𝑣_{e}", [0.0, 3.0], 0.5),
    );
    plot.function(f64::ln, Color::Orbit);
    for (ratio, name, offset) in [
        (
            1.173,
            "Shuttle orbiter with its orbital engines",
            v(12.0, -3.0),
        ),
        (24.5 / 11.6, "Delta-glider", v(10.0, -7.0)),
        (2.5, "ShuttlePB", v(10.0, -5.0)),
        (87.2 / 15.7, "Shuttle-A without cargo", v(8.0, -9.0)),
        (10.0, "nine tenths propellant", v(6.0, -11.0)),
        (20.0, "95 % propellant", v(-4.0, -20.0)),
    ] {
        let value = f64::ln(ratio);
        plot.dot(ratio, value, Color::Motion);
        let anchor = if offset.x < 0.0 {
            Anchor::Right
        } else {
            Anchor::Left
        };
        plot.label([ratio, value], offset, name, (anchor, Color::Motion));
    }
    plot.finish()
}

pub fn full_tank() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, minutes", [0.0, 24.0], 4.0),
        Axis::linear("acceleration, m/s²; speed, km/s", [0.0, 60.0], 10.0),
    );
    // The ShuttlePB: 500 kg and 750 kg of propellant, 30 kN, 50 km/s.
    let [empty, propellant, thrust, exhaust] = [500.0, 750.0, 3e4, 5e4];
    let flow = thrust / exhaust;
    let end = propellant / flow / 60.0;
    let mass = |minutes: f64| empty + propellant - flow * minutes * 60.0;
    let acceleration = steps(0.0, end, 200).map(|t| (t, thrust / mass(t)));
    let speed = steps(0.0, end, 200)
        .map(|t| (t, exhaust * ((empty + propellant) / mass(t)).ln() / 1e3));
    plot.curve(acceleration, Color::Motion);
    plot.curve(speed.chain([(24.0, 45.81)]), Color::Orbit);
    plot.dashed([(end, 0.0), (end, 60.0)], Color::Neutral);
    let left = |color| (Anchor::Left, color);
    plot.label(
        [5.0, 31.5],
        DVec2::ZERO,
        "acceleration",
        left(Color::Motion),
    );
    plot.label([8.0, 12.0], DVec2::ZERO, "speed gained", left(Color::Orbit));
    plot.label(
        [end, 5.0],
        v(-8.0, 0.0),
        "tank empty",
        (Anchor::Right, Color::Neutral),
    );
    plot.finish()
}

/// The small thrusters of the ShuttlePB: the direction of the force, and the place.
const SMALL_THRUSTERS: [(DVec3, DVec3); 14] = [
    (DVec3::Y, DVec3::new(1.0, 0.0, 3.0)),
    (DVec3::NEG_Y, DVec3::new(1.0, 0.0, 3.0)),
    (DVec3::Y, DVec3::new(-1.0, 0.0, 3.0)),
    (DVec3::NEG_Y, DVec3::new(-1.0, 0.0, 3.0)),
    (DVec3::Y, DVec3::new(1.0, 0.0, -3.0)),
    (DVec3::NEG_Y, DVec3::new(1.0, 0.0, -3.0)),
    (DVec3::Y, DVec3::new(-1.0, 0.0, -3.0)),
    (DVec3::NEG_Y, DVec3::new(-1.0, 0.0, -3.0)),
    (DVec3::NEG_X, DVec3::new(1.0, 0.0, 3.0)),
    (DVec3::X, DVec3::new(-1.0, 0.0, 3.0)),
    (DVec3::NEG_X, DVec3::new(1.0, 0.0, -3.0)),
    (DVec3::X, DVec3::new(-1.0, 0.0, -3.0)),
    (DVec3::Z, DVec3::new(0.0, 0.0, -3.0)),
    (DVec3::NEG_Z, DVec3::new(0.0, 0.0, 3.0)),
];

pub fn small_thrusters() -> Canvas {
    let mut c = Canvas::new(v(-5.2, -10.2), v(36.4, 21.0), 12.2);
    let model = Model::shuttle_pb();
    let camera = Projection {
        azimuth: -2.35,
        elevation: 0.62,
    };
    let groups: [(&str, &[usize]); 6] = [
        ("nose up", &[0, 2, 5, 7]),
        ("nose left", &[8, 11]),
        ("bank left", &[0, 4, 3, 7]),
        ("up", &[0, 4, 2, 6]),
        ("left", &[8, 10]),
        ("forward", &[12]),
    ];
    let places = [0.0, -10.4]
        .into_iter()
        .flat_map(|y| [0.0, 12.6, 25.2].map(|x| v(x, y + 4.3)));
    for ((name, thrusters), at) in groups.into_iter().zip(places) {
        let pose = Pose {
            at,
            scale: 1.0,
            attitude: DQuat::IDENTITY,
            camera,
        };
        model.draw(&mut c, &pose, Color::Orbit);
        for &(force, place) in thrusters.iter().map(|&i| &SMALL_THRUSTERS[i]) {
            // The arrow is the force on the ship, and it ends at the thruster.
            c.arrow(
                pose.place(place),
                pose.place(place + force * 2.6),
                Color::Motion,
            );
            c.dot(pose.place(place), Color::Motion);
        }
        heading(&mut c, at + v(0.0, 5.4), name);
    }
    c
}

pub fn levers() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, seconds", [0.0, 12.0], 2.0),
        Axis::linear("level of the main engine", [0.0, 1.2], 0.2),
    );
    // Ctrl and + for three seconds: the lever moves by 0.2 per second and stays.
    let lever = |t: f64| (0.2 * (t - 1.0)).clamp(0.0, 0.6);
    // + alone for one second: full thrust as long as the key is down.
    let held = |t: f64| (7.0..8.5).contains(&t);
    let sum = |t: f64| (lever(t) + if held(t) { 1.0 } else { 0.0 }).min(1.0);
    for (from, to) in [(1.0, 4.0), (7.0, 8.5)] {
        let corners = [
            plot.at(from, 0.0),
            plot.at(to, 0.0),
            plot.at(to, 1.2),
            plot.at(from, 1.2),
        ];
        plot.canvas().fill(corners, Color::Faint, 0.35);
    }
    plot.dashed(steps(0.0, 12.0, 240).map(|t| (t, lever(t))), Color::Frame);
    plot.curve(steps(0.0, 12.0, 1200).map(|t| (t, sum(t))), Color::Orbit);
    let note = |color| (Anchor::Center, color);
    plot.label(
        [2.5, 1.1],
        DVec2::ZERO,
        "Ctrl and + held",
        note(Color::Neutral),
    );
    plot.label([7.75, 1.1], DVec2::ZERO, "+ held", note(Color::Neutral));
    plot.label(
        [5.4, 0.68],
        DVec2::ZERO,
        "the lever stays",
        note(Color::Frame),
    );
    plot.label(
        [10.4, 0.68],
        DVec2::ZERO,
        "and still stands there",
        note(Color::Frame),
    );
    plot.finish()
}

pub fn mesh() -> Canvas {
    let mut c = Canvas::new(v(-4.6, -3.2), v(15.4, 5.9), 28.0);
    let model = Model::shuttle_pb();
    for (x, azimuth) in [(0.0, -2.2), (7.6, 0.75)] {
        let pose = Pose {
            at: v(x, 0.1),
            scale: 1.0,
            attitude: DQuat::IDENTITY,
            camera: Projection {
                azimuth,
                elevation: 0.35,
            },
        };
        model.draw(&mut c, &pose, Color::Orbit);
    }
    c.note(v(0.0, -2.9), "from behind", Anchor::Center, Color::Neutral);
    c.note(
        v(7.6, -2.9),
        "from the front",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn winding() -> Canvas {
    let mut c = Canvas::new(v(-0.6, -0.8), v(14.2, 4.5), 36.0);
    let corners = [v(0.3, 0.2), v(1.2, 2.6), v(3.3, 0.7)];
    let names = ["0", "1", "2"];
    let mirrored = corners.map(|p| v(8.0 - p.x, p.y));
    // After the mirror the same list runs the other way around; exchanging the last two
    // corners repairs it.
    for (shift, triangle, numbers, title, note, color) in [
        (
            0.0,
            corners,
            names,
            "in the file",
            "clockwise: front",
            Color::Orbit,
        ),
        (
            0.1,
            mirrored,
            names,
            "mirrored",
            "seen as the back",
            Color::Motion,
        ),
        (
            4.9,
            mirrored,
            ["0", "2", "1"],
            "two corners exchanged",
            "the front again",
            Color::Frame,
        ),
    ] {
        let places = triangle.map(|p| p + v(shift, 0.0));
        c.area(places, color);
        let center = (places[0] + places[1] + places[2]) / 3.0;
        for (place, number) in places.into_iter().zip(numbers) {
            c.dot(place, color);
            let out = (place - center).normalize() * 0.36;
            c.label(place + out, number, Anchor::Center, Color::Neutral);
        }
        let area = {
            let mut order = [center; 3];
            for (place, number) in places.into_iter().zip(numbers) {
                if let Some(slot) = names.iter().position(|&name| name == number) {
                    order[slot] = place;
                }
            }
            (order[1] - order[0]).perp_dot(order[2] - order[0])
        };
        let sweep = if area < 0.0 { [2.6, -1.6] } else { [0.4, 4.6] };
        c.turn(center, 0.42, sweep, color);
        heading(&mut c, v(center.x, 3.35), title);
        c.note(v(center.x, -0.45), note, Anchor::Center, color);
    }
    c
}

pub fn flaps() -> Canvas {
    let mut c = Canvas::new(v(-4.4, -4.3), v(27.6, 7.6), 16.4);
    let camera = Projection {
        azimuth: -1.95,
        elevation: 0.55,
    };
    // The elevator of the ShuttlePB: both flaps, 30 degrees between the states 0 and 1.
    let flaps = [
        (
            2,
            DVec3::new(-1.3, -0.725, -1.5),
            DVec3::new(-0.9619, -0.2735, 0.0),
            30.0,
        ),
        (
            3,
            DVec3::new(1.3, -0.725, -1.5),
            DVec3::new(0.9619, -0.2735, 0.0),
            -30.0,
        ),
    ];
    for (state, x) in [(0.0, 0.0), (0.5, 9.2), (1.0, 18.4)] {
        let model = flaps.into_iter().fold(
            Model::shuttle_pb(),
            |model, (group, hinge, axis, range)| {
                let angle = f64::to_radians(range) * (state - 0.5);
                model.with_turned_group(
                    group,
                    hinge,
                    DQuat::from_axis_angle(axis.normalize(), angle),
                )
            },
        );
        let pose = Pose {
            at: v(x, 0.2),
            scale: 1.3,
            attitude: DQuat::IDENTITY,
            camera,
        };
        model.draw(&mut c, &pose, Color::Orbit);
        let text = format!("state {state}");
        heading(&mut c, v(x, -3.9), &text);
    }
    c
}

pub fn three_views() -> Canvas {
    let mut c = Canvas::new(v(-6.4, -10.4), v(21.4, 15.4), 21.0);
    let model = Model::shuttle_pb();
    let pose = |x: f64, y: f64, camera| Pose {
        at: v(x, y),
        scale: 1.0,
        attitude: DQuat::IDENTITY,
        camera,
    };
    let side = pose(0.0, 0.0, FROM_THE_RIGHT);
    let above = pose(0.0, -6.2, FROM_ABOVE);
    let behind = pose(9.6, 0.0, FROM_BEHIND);
    // From above, but with the nose to the right, under the side view.
    let above = Pose {
        attitude: turned(DVec3::Y, -FRAC_PI_2),
        ..above
    };
    for pose in [side, above, behind] {
        model.draw(&mut c, &pose, Color::Orbit);
        c.dot(pose.at, Color::Neutral);
    }
    let main = DVec3::new(0.0, 0.0, -4.35);
    c.arrow(
        side.place(main) - v(1.6, 0.0),
        side.place(main),
        Color::Motion,
    );
    c.note(v(-6.2, -1.15), "main: 30 kN", Anchor::Left, Color::Motion);
    c.arrow(
        v(0.0, -3.1),
        side.place(DVec3::new(0.0, -1.5, 0.0)),
        Color::Motion,
    );
    c.note(v(0.35, -2.7), "hover: 15 kN", Anchor::Left, Color::Motion);
    let dock = side.place(DVec3::new(0.0, 1.3, -1.0));
    c.arrow(dock, dock + v(0.0, 1.3), Color::Frame);
    c.note(
        dock + v(0.3, 1.0),
        "docking port",
        Anchor::Left,
        Color::Frame,
    );
    let eye = side.place(DVec3::new(0.0, 0.8, 0.0));
    c.dot(eye, Color::Other);
    c.note(
        eye + v(0.9, 0.75),
        "the pilot's eye",
        Anchor::Left,
        Color::Other,
    );
    c.line(eye, eye + v(0.8, 0.65), Color::Other);
    c.dimension(v(-3.8, -9.3), v(3.0, -9.3), "6.8 m", Color::Neutral);
    c.dimension(v(7.0, -2.2), v(12.2, -2.2), "5.2 m", Color::Neutral);
    for (y, text) in (0..).map(f64::from).zip([
        "empty 500 kg, propellant 750 kg",
        "exhaust speed 50 km/s",
        "Δ𝑣 = 45.8 km/s",
        "14 small thrusters of 200 N",
        "160 triangles",
    ]) {
        c.note(v(5.6, -4.6 - 0.85 * y), text, Anchor::Left, Color::Neutral);
    }
    c
}

pub fn four_burns() -> Canvas {
    let earth = find("Earth").expect("a body");
    let altitude = 2000e3;
    let radius = 1.0 + altitude / earth.radius;
    let mut c = Canvas::new(v(-3.0, -1.65), v(6.2, 4.4), 70.0);
    planet(&mut c, DVec2::ZERO, 1.0, 0.7);
    let start = v(0.0, -radius);
    let speed = radius.recip().sqrt();
    // A burn of 1000 m/s, as a part of the circular speed.
    let burn = 1000.0 / earth.circular_speed(altitude) * speed;
    c.stroke(ring(DVec2::ZERO, radius), Color::Neutral, 1.0, "4 3");
    for (direction, color) in [
        (v(1.0, 0.0), Color::Orbit),
        (v(-1.0, 0.0), Color::Motion),
        (v(0.0, 1.0), Color::Frame),
        (v(0.0, -1.0), Color::Other),
    ] {
        let velocity = v(speed, 0.0) + direction * burn;
        let path = fall(start, velocity, 0.01).map(|[r, _]| r);
        // Once around, or to the ground.
        let mut left = false;
        let around = path.take_while(|r| {
            left |= r.y > 0.0;
            r.length() > 0.985 && !(left && r.y < 0.0 && r.x >= -0.005)
        });
        c.curve(around, color);
    }
    c.dot(start, Color::Neutral);
    c.arrow(start, start + v(0.55, 0.0), Color::Neutral);
    for (name, at, anchor, color) in [
        ("forward", v(0.0, 2.35), Anchor::Center, Color::Orbit),
        (
            "backward: into the ground",
            v(1.0, -1.45),
            Anchor::Left,
            Color::Motion,
        ),
        ("outward", v(2.06, 0.1), Anchor::Left, Color::Other),
        ("inward", v(-2.06, 0.1), Anchor::Right, Color::Frame),
    ] {
        c.note(at, name, anchor, color);
    }
    c
}

/// A key: its place and width in units of a normal key, its label and what it does.
type Key = (f64, f64, f64, &'static str, &'static str);

fn draw_key(c: &mut Canvas, (x, y, width, label, action): Key, color: Color) {
    let low = v(x + 0.05, y + 0.05);
    let high = v(x + width - 0.05, y + 0.95);
    c.panel(low, high, Color::Paper, color);
    if color != Color::Faint {
        c.fill([low, v(high.x, low.y), high, v(low.x, high.y)], color, 0.12);
    }
    let style = Text {
        font: Font::Sans,
        size: 11.0,
        bold: true,
        color: if color == Color::Faint {
            Color::Ground
        } else {
            Color::Neutral
        },
        ..Text::default()
    };
    let middle = (low + high) / 2.0;
    let up = if action.is_empty() { 0.0 } else { 0.2 };
    c.text(middle + v(0.0, up), label, style);
    let small = Text {
        font: Font::Sans,
        size: 9.0,
        ..Text::default()
    };
    c.text(middle - v(0.0, 0.2), action, small);
}

/// The digits of a numeric pad, with what they do.
fn draw_pad(c: &mut Canvas, corner: DVec2, actions: [(&'static str, Color); 10]) {
    const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
    let keys = DIGITS.into_iter().zip(0u8..).zip(actions);
    for ((label, digit), (action, color)) in keys {
        let (column, row, width) = match digit.checked_sub(1) {
            None => (0, 0, 2.0),
            Some(key) => (key % 3, key / 3 + 1, 1.0),
        };
        let place = corner + v(f64::from(column), f64::from(row));
        draw_key(c, (place.x, place.y, width, label, action), color);
    }
    for (x, y, label, action) in [
        (2.0, 0.0, ".", "hover −"),
        (1.0, 4.0, "/", "turn, move"),
        (2.0, 4.0, "∗", "engines off"),
        (3.0, 4.0, "−", "retro"),
        (3.0, 3.0, "+", "main"),
    ] {
        let place = corner + v(x, y);
        draw_key(c, (place.x, place.y, 1.0, label, action), Color::Other);
    }
}

pub fn number_pad() -> Canvas {
    const NONE: (&str, Color) = ("", Color::Faint);
    let mut c = Canvas::new(v(-0.2, -0.75), v(9.4, 6.4), 54.0);
    let hover = ("hover +", Color::Other);
    let stop = ("stop turn", Color::Motion);
    let turning = [
        hover,
        ("nose left", Color::Orbit),
        ("nose up", Color::Orbit),
        ("nose right", Color::Orbit),
        ("bank left", Color::Orbit),
        stop,
        ("bank right", Color::Orbit),
        NONE,
        ("nose down", Color::Orbit),
        NONE,
    ];
    let moving = [
        hover,
        ("left", Color::Frame),
        ("up", Color::Frame),
        ("right", Color::Frame),
        NONE,
        stop,
        ("forward", Color::Frame),
        NONE,
        ("down", Color::Frame),
        ("back", Color::Frame),
    ];
    for (x, title, actions) in [(0.0, "turning", turning), (5.0, "moving", moving)] {
        draw_pad(&mut c, v(x, 0.0), actions);
        heading(&mut c, v(x + 2.0, 5.3), title);
    }
    c.note(
        v(4.5, -0.42),
        "With Ctrl, the small thrusters work at a tenth, and + and − move the lever.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn compact_layout() -> Canvas {
    const FREE: Color = Color::Faint;
    let mut c = Canvas::new(v(-0.15, -1.75), v(12.3, 5.95), 45.0);
    let digits = [
        ("1", "", FREE),
        ("2", "", FREE),
        ("3", "", FREE),
        ("4", "", FREE),
        ("5", "", FREE),
        ("6", "", FREE),
        ("7", "", Color::Orbit),
        ("8", "nose dn", Color::Orbit),
        ("9", "back", Color::Frame),
        ("0", "cut all", Color::Other),
        ("−", "", FREE),
    ];
    let upper = [
        ("Q", "", FREE),
        ("W", "", FREE),
        ("E", "", FREE),
        ("R", "", FREE),
        ("T", "", FREE),
        ("Y", "", FREE),
        ("U", "bank L", Color::Orbit),
        ("I", "stop", Color::Motion),
        ("O", "bank R", Color::Orbit),
        ("P", "retro", Color::Other),
        ("[", "", FREE),
    ];
    let home = [
        ("A", "", FREE),
        ("S", "", FREE),
        ("D", "", FREE),
        ("F", "", FREE),
        ("G", "", FREE),
        ("H", "", FREE),
        ("J", "yaw L", Color::Orbit),
        ("K", "nose up", Color::Orbit),
        ("L", "yaw R", Color::Orbit),
        (";", "main", Color::Other),
        ("'", "", FREE),
    ];
    let lower = [
        ("Z", "", FREE),
        ("X", "", FREE),
        ("C", "", FREE),
        ("V", "", FREE),
        ("B", "", FREE),
        ("N", "", FREE),
        ("M", "hover +", Color::Other),
        (",", "", FREE),
        (".", "hover −", Color::Other),
        ("/", "turn/mv", Color::Other),
    ];
    // The rows of an American keyboard, shifted against each other as on the desk.
    let rows = [
        (v(0.0, 3.0), digits.as_slice()),
        (v(0.5, 2.0), &upper),
        (v(0.75, 1.0), &home),
        (v(1.25, 0.0), &lower),
    ];
    for (corner, keys) in rows {
        for (&(label, action, color), column) in keys.iter().zip((0..).map(f64::from)) {
            let key = (corner.x + column, corner.y, 1.0, label, action);
            draw_key(&mut c, key, color);
        }
    }
    draw_key(
        &mut c,
        (
            3.0,
            -1.0,
            5.0,
            "space",
            "held: the colored keys are the pad",
        ),
        Color::Motion,
    );
    c.note(
        v(6.0, -1.42),
        "7 8 9, U I O, J K L and M stand for 7 8 9, 4 5 6, 1 2 3 and 0 of the pad.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}
