//! Rockets, thrusters, meshes and the first flight (Chapters 4 to 7), and the keyboard
//! (Appendix D).

use std::f64::consts::FRAC_PI_2;

use orbiter_core::bodies::find;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::engine::{Engine, gain};
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::mesh::Paint;
use orbiter_core::ships::{delta_glider, shuttle_pb};
use orbiter_core::vessel::Group;

use super::model::{FROM_ABOVE, FROM_BEHIND, FROM_THE_RIGHT, Model, Pose, turned};
use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, ring, steps, v};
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
    let rocket = |part: f64| gain(1.0, 1.0, 1.0 - part);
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
    plot.function(|ratio| gain(1.0, ratio, 1.0), Color::Orbit);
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
        let value = gain(1.0, ratio, 1.0);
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
    let ship = shuttle_pb();
    let engine = ship.thrusters[14].engine;
    let full = ship.empty_mass + ship.tanks[0].capacity;
    let end = ship.tanks[0].capacity / engine.flow(1.0) / 60.0;
    let mass = |minutes: f64| full - engine.flow(1.0) * minutes * 60.0;
    let gained = |mass: f64| gain(engine.exhaust_speed, full, mass) / 1e3;
    let acceleration = steps(0.0, end, 200).map(|t| (t, engine.thrust / mass(t)));
    let speed = steps(0.0, end, 200).map(|t| (t, gained(mass(t))));
    plot.curve(acceleration, Color::Motion);
    plot.curve(speed.chain([(24.0, gained(ship.empty_mass))]), Color::Orbit);
    plot.dashed([(end, 0.0), (end, 60.0)], Color::Neutral);
    let left = |color| (Anchor::Left, color);
    plot.label(
        [2.5, 32.5],
        DVec2::ZERO,
        "acceleration",
        left(Color::Motion),
    );
    plot.label([9.0, 11.0], DVec2::ZERO, "speed gained", left(Color::Orbit));
    plot.label(
        [end, 5.0],
        v(-8.0, 0.0),
        "tank empty",
        (Anchor::Right, Color::Neutral),
    );
    plot.finish()
}

pub fn small_thrusters() -> Canvas {
    let mut c = Canvas::new(v(-5.2, -10.2), v(36.4, 21.0), 12.2);
    let model = Model::shuttle_pb();
    let camera = Projection {
        azimuth: -2.35,
        elevation: 0.62,
    };
    let ship = shuttle_pb();
    let groups = [
        Group::PitchUp,
        Group::YawLeft,
        Group::BankLeft,
        Group::Up,
        Group::Left,
        Group::Forward,
    ];
    let places = [0.0, -10.4]
        .into_iter()
        .flat_map(|y| [0.0, 12.6, 25.2].map(|x| v(x, y + 4.3)));
    for (group, at) in groups.into_iter().zip(places) {
        let pose = Pose {
            at,
            scale: 1.0,
            attitude: DQuat::IDENTITY,
            camera,
        };
        model.draw(&mut c, &pose, Color::Orbit);
        let members = ship.groups.iter().filter(|(other, _)| *other == group);
        let members = members.flat_map(|(_, members)| members);
        for engine in members.map(|&member| ship.thrusters[member].engine) {
            let Engine {
                place, direction, ..
            } = engine;
            // The arrow is the force on the ship, and it ends at the thruster.
            c.arrow(
                pose.place(place),
                pose.place(place + direction * 2.6),
                Color::Motion,
            );
            c.dot(pose.place(place), Color::Motion);
        }
        heading(&mut c, at + v(0.0, 5.4), &group.to_string());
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
    let mut c = Canvas::new(v(-0.8, -1.3), v(17.6, 5.6), 30.0);
    let corners = [v(0.3, 0.2), v(1.2, 2.6), v(3.3, 0.7)];
    // The picture is the same in all three cases. Only the list of the corners changes, and
    // the rule that says which side is the front.
    for (shift, order, title, note, color) in [
        (
            0.0,
            [0, 1, 2],
            "Direct3D",
            "clockwise is the front",
            Color::Orbit,
        ),
        (
            6.0,
            [0, 1, 2],
            "Bevy, the same list",
            "clockwise is the back",
            Color::Motion,
        ),
        (
            12.0,
            [0, 2, 1],
            "Bevy, two exchanged",
            "the front again",
            Color::Frame,
        ),
    ] {
        let places = corners.map(|p| p + v(shift, 0.0));
        c.area(places, color);
        let center = (places[0] + places[1] + places[2]) / 3.0;
        for (number, corner) in order.into_iter().enumerate() {
            let place = places[corner];
            c.dot(place, color);
            let out = (place - center).normalize() * 0.36;
            c.label(
                place + out,
                &number.to_string(),
                Anchor::Center,
                Color::Neutral,
            );
        }
        let [a, b, d] = order.map(|corner| places[corner]);
        let is_clockwise = (b - a).perp_dot(d - a) < 0.0;
        let sweep = if is_clockwise {
            [2.6, -1.6]
        } else {
            [0.4, 4.6]
        };
        c.turn(center, 0.42, sweep, color);
        heading(&mut c, v(center.x, 3.55), title);
        c.note(v(center.x, -0.75), note, Anchor::Center, color);
    }
    c
}

/// The bright spot of an old material and of the modern one that takes its place.
pub fn spot() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("tilt of the tiny mirrors, degrees", [0.0, 40.0], 10.0),
        Axis::linear("brightness", [0.0, 1.0], 0.2),
    );
    for (sharpness, color, place) in [
        (10.0, Color::Orbit, [18.6, 0.62]),
        (40.0, Color::Motion, [11.3, 0.53]),
        (100.0, Color::Frame, [2.0, 0.16]),
    ] {
        let paint = Paint {
            sharpness,
            ..Paint::default()
        };
        let old = |degrees: f64| degrees.to_radians().cos().powf(sharpness);
        // The distribution of Trowbridge and Reitz, which Bevy uses, with 1 in the middle.
        let width = paint.roughness().powi(4);
        let modern = |degrees: f64| {
            let cosine = degrees.to_radians().cos().powi(2);
            (width / (cosine * (width - 1.0) + 1.0)).powi(2)
        };
        plot.function(old, color);
        plot.dashed(steps(0.0, 40.0, 200).map(|x| (x, modern(x))), color);
        let name = format!("{sharpness}");
        plot.label(place, DVec2::ZERO, &name, (Anchor::Left, color));
    }
    plot.finish()
}

pub fn flaps() -> Canvas {
    let mut c = Canvas::new(v(-4.4, -4.3), v(27.6, 7.6), 16.4);
    let camera = Projection {
        azimuth: -1.95,
        elevation: 0.55,
    };
    let animations = shuttle_pb().animations;
    for (state, x) in [(0.0, 0.0), (0.5, 9.2), (1.0, 18.4)] {
        // The ailerons stay in the middle.
        let model = Model::shuttle_pb().animated(&animations, &[0.5, 0.5, state]);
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

/// When the parts of the Delta-glider's landing gear move.
pub fn gear() -> Canvas {
    let animations = delta_glider(true).animations;
    let gear = animations.parts.iter().filter(|part| part.animation == 0);
    // Both sides of the ship do the same: the left one is enough.
    let names = [
        (97, "nose wheel"),
        (67, "front door"),
        (68, "side doors"),
        (96, "main wheels"),
        (65, "outer doors"),
        (64, "inner doors"),
    ];
    let mut c = Canvas::new(v(-3.2, -1.3), v(13.8, 6.1), 36.0);
    for (row, (group, name)) in names.into_iter().enumerate() {
        let y = 4.0 - 0.7 * row as f64;
        c.note(v(-0.3, y), name, Anchor::Right, Color::Neutral);
        let moves = gear.clone().filter(|part| part.groups.contains(&group));
        for part in moves {
            let [begin, end] = part.during.map(|state| 10.0 * state);
            let bar = rectangle(v(begin, y - 0.17), v(end, y + 0.17));
            let is_door = name.contains("door");
            c.area(bar, if is_door { Color::Motion } else { Color::Orbit });
        }
    }
    for tenth in [0, 3, 7, 10] {
        let x = f64::from(tenth);
        c.dashed(v(x, 0.1), v(x, 4.4), Color::Neutral);
        let text = (x / 10.0).to_string();
        c.note(v(x, -0.3), &text, Anchor::Center, Color::Neutral);
    }
    c.note(v(5.0, -0.95), "state", Anchor::Center, Color::Neutral);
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
    let [back, front] = model.extent(DVec3::Z);
    let length = format!("{:.1} m", front - back);
    c.dimension(v(back, -9.3), v(front, -9.3), &length, Color::Neutral);
    let [left, right] = model.extent(DVec3::X).map(|x| behind.at.x + x);
    let width = format!("{:.1} m", right - left);
    c.dimension(v(left, -2.2), v(right, -2.2), &width, Color::Neutral);
    let ship = shuttle_pb();
    let (empty, fuel) = (ship.empty_mass, ship.tanks[0].capacity);
    let speed = ship.thrusters[0].engine.exhaust_speed;
    let small = ship
        .thrusters
        .iter()
        .filter(|small| small.engine.thrust == 200.0);
    let words = [
        format!("empty {empty} kg, propellant {fuel} kg"),
        format!("exhaust speed {} km/s", speed / 1e3),
        format!("Δ𝑣 = {:.1} km/s", gain(speed, empty + fuel, empty) / 1e3),
        format!("{} small thrusters of 200 N", small.count()),
        format!("{} triangles", model.len()),
    ];
    for (y, text) in (0..).map(f64::from).zip(&words) {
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

pub fn visit() -> Canvas {
    let earth = find("Earth").expect("a body");
    let mu = earth.mu();
    let radius = earth.radius + 2000e3;
    let station = Orbit::new(
        Elements {
            semi_major_axis: radius,
            ..Elements::default()
        },
        mu,
    );
    // The station is ahead by this time.
    let ahead = 200.0 / (radius * station.mean_motion);
    let push = |change: f64| {
        let mut ship = station.state_at(-ahead);
        ship.velocity += change * ship.velocity.normalize();
        Orbit::from_state(ship, mu)
    };
    // Where the ship is, as seen from the station: ahead and above.
    let seen = |ship: &Orbit, time: f64| {
        let center = station.state_at(time);
        let way = ship.state_at(time).position - center.position;
        v(
            way.dot(center.velocity.normalize()),
            way.dot(center.position.normalize()),
        )
    };
    let mut c = Canvas::new(v(-250.0, -45.0), v(540.0, 205.0), 1.05);
    c.dashed(v(-230.0, 0.0), v(270.0, 0.0), Color::Neutral);
    c.arrow(v(195.0, 0.0), v(270.0, 0.0), Color::Neutral);
    c.note(
        v(270.0, -16.0),
        "direction of flight",
        Anchor::Right,
        Color::Neutral,
    );
    c.arrow(v(-200.0, -8.0), v(-200.0, -40.0), Color::Neutral);
    c.note(
        v(-190.0, -36.0),
        "to the Earth",
        Anchor::Left,
        Color::Neutral,
    );
    c.dot(DVec2::ZERO, Color::Other);
    c.note(v(0.0, -16.0), "Mir", Anchor::Center, Color::Other);
    for (change, last, color, name) in [
        (0.8, 350, Color::Motion, "0.8 m/s forward"),
        (4.0, 100, Color::Orbit, "4 m/s forward"),
    ] {
        let ship = push(change);
        c.curve((0..=last).map(|time| seen(&ship, f64::from(time))), color);
        for time in (0..=last).step_by(50) {
            c.dot(seen(&ship, f64::from(time)), color);
        }
        let end = seen(&ship, f64::from(last));
        c.note(end + v(0.0, 10.0), name, Anchor::Center, color);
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
