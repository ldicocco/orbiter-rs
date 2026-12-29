//! Attitude, torque and autopilots (Chapters 1, 2 and 8).

use std::f64::consts::{FRAC_PI_2, TAU};

use orbiter_core::attitude::Leveled;
use orbiter_core::autopilot::{Direction, Steering};
use orbiter_core::bodies::find;
use orbiter_core::encke::LongSteps;
use orbiter_core::flight::{Attractor, Field, Flight};
use orbiter_core::frames::turn;
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::{Craft, RigidBody, Turning as Free};
use orbiter_core::ships::shuttle_pb;
use orbiter_core::vessel::{Design, Group};

use super::model::{
    FROM_ABOVE, FROM_BEHIND, FROM_THE_RIGHT, Model, Pose, textbook, turned,
};
use crate::canvas::{Anchor, Canvas, Color, ring, steps, v};
use crate::orbit::Projection;
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, planet, ship};

/// The Delta-glider's principal moments of inertia per kilogram, in m².
pub const DELTA_GLIDER: DVec3 = DVec3::new(15.5, 22.1, 7.7);
/// The same for the ShuttlePB.
pub const SHUTTLE_PB: DVec3 = DVec3::new(2.28, 2.31, 0.79);

/// A body with these moments of inertia.
pub fn rigid(inertia: DVec3) -> RigidBody {
    RigidBody {
        inertia,
        damping: 0.0,
    }
}

/// The spins of a ship that is left alone, one step after the other.
fn spinning(j: DVec3, spin: DVec3, step: f64) -> impl Iterator<Item = DVec3> {
    let start = Free {
        attitude: DQuat::IDENTITY,
        spin,
    };
    let later = move |&turning: &Free| Some(rigid(j).spun(turning, step));
    std::iter::successors(Some(start), later).map(|turning| turning.spin)
}

pub fn axes() -> Canvas {
    let mut c = Canvas::new(v(-4.6, -5.0), v(32.0, 10.2), 14.0);
    let model = Model::shuttle_pb();
    let views = [
        (
            0.0,
            FROM_THE_RIGHT,
            "from the right",
            ["𝑧", "𝑦"],
            "𝑤_{x} > 0: nose up",
        ),
        (
            11.4,
            FROM_ABOVE,
            "from above",
            ["𝑥", "𝑧"],
            "𝑤_{y} > 0: nose left",
        ),
        (
            22.8,
            FROM_BEHIND,
            "from behind",
            ["𝑥", "𝑦"],
            "𝑤_{z} > 0: right wing down",
        ),
    ];
    for (x, camera, title, [right, up], turn) in views {
        let at = v(x, 0.0);
        let pose = Pose {
            at,
            scale: 0.85,
            attitude: DQuat::IDENTITY,
            camera,
        };
        model.draw(&mut c, &pose, Color::Orbit);
        c.arrow(at, at + v(3.9, 0.0), Color::Frame);
        c.arrow(at, at + v(0.0, 3.4), Color::Frame);
        c.label(at + v(4.3, 0.0), right, Anchor::Center, Color::Frame);
        c.label(at + v(0.55, 3.4), up, Anchor::Center, Color::Frame);
        // Seen from behind, the third axis points away, and the sense turns around.
        let turning = if title == "from behind" {
            [2.6, 1.95]
        } else {
            [0.55, 1.2]
        };
        c.turn(at, 3.2, turning, Color::Motion);
        c.note(at + v(0.0, -4.2), turn, Anchor::Center, Color::Motion);
        heading(&mut c, at + v(0.0, 4.6), title);
    }
    c
}

pub fn order() -> Canvas {
    let mut c = Canvas::new(v(-4.0, -9.8), v(29.0, 14.6), 15.0);
    let model = Model::shuttle_pb();
    let camera = Projection {
        azimuth: -1.05,
        elevation: 0.42,
    };
    let up = turned(DVec3::X, FRAC_PI_2);
    let left = turned(DVec3::Y, FRAC_PI_2);
    let rows = [
        (0.0, [up, left], ["nose up 90°", "nose left 90°"]),
        (-6.6, [left, up], ["nose left 90°", "nose up 90°"]),
    ];
    for (y, [first, second], names) in rows {
        // Each turn is about an axis of the ship, so it is applied on the right.
        let attitudes = [DQuat::IDENTITY, first, first * second];
        for (attitude, x) in attitudes.into_iter().zip([0.0, 10.4, 20.8]) {
            let pose = Pose {
                at: v(x, y),
                scale: 0.8,
                attitude,
                camera,
            };
            model.draw(&mut c, &pose, Color::Orbit);
        }
        for (name, x) in names.into_iter().zip([5.2, 15.6]) {
            c.arrow(v(x - 1.3, y), v(x + 1.3, y), Color::Motion);
            c.note(v(x, y + 0.65), name, Anchor::Center, Color::Motion);
        }
    }
    heading(&mut c, v(0.0, 4.0), "start");
    heading(&mut c, v(10.4, 4.0), "after one turn");
    heading(&mut c, v(20.8, 4.0), "after both");
    c
}

pub fn looping() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("the ship has turned by, degrees", [0.0, 360.0], 45.0),
        Axis::linear("degrees", [-180.0, 180.0], 45.0),
    );
    // A loop with the left wing 6 degrees low.
    let start = turned(DVec3::Z, -6f64.to_radians());
    let angles = |turned_by: f64| {
        let Leveled {
            heading,
            pitch,
            bank,
        } = (start * turned(DVec3::X, turned_by.to_radians())).into();
        let [heading, pitch, bank] = [heading, pitch, bank].map(f64::to_degrees);
        [
            if heading > 180.0 {
                heading - 360.0
            } else {
                heading
            },
            pitch,
            bank,
        ]
    };
    let curves = [
        (0, Color::Motion, "heading", [100.0, -120.0]),
        (1, Color::Orbit, "pitch", [20.0, 58.0]),
        (2, Color::Frame, "bank", [120.0, 148.0]),
    ];
    for (which, color, name, label) in curves {
        // Break the curve where an angle jumps from 180° to -180°.
        let points: Vec<_> = steps(0.0, 360.0, 720)
            .map(|x| (x, angles(x)[which]))
            .collect();
        for piece in points.chunk_by(|a, b| (a.1 - b.1).abs() < 90.0) {
            plot.curve(piece.iter().copied(), color);
        }
        plot.label(label, DVec2::ZERO, name, (Anchor::Left, color));
    }
    plot.finish()
}

/// One step of the original: along the tangent, and back to the circle.
pub fn tangent() -> Canvas {
    let mut c = Canvas::new(v(-0.8, -0.16), v(3.1, 1.35), 150.0);
    let half: f64 = 1.1;
    let on_circle = |angle: f64| DVec2::from_angle(angle);
    let start = on_circle(0.0);
    let sum = start + v(0.0, half);
    let reached = sum.normalize();
    let right = on_circle(half);
    c.curve(steps(-0.12, 1.45, 80).map(on_circle), Color::Faint);
    c.curve(steps(0.0, half, 60).map(on_circle), Color::Frame);
    c.dashed(DVec2::ZERO, sum, Color::Neutral);
    c.arrow(DVec2::ZERO, start, Color::Neutral);
    c.arrow(start, sum, Color::Motion);
    c.dot(right, Color::Frame);
    c.dot(reached, Color::Motion);
    c.dot(start, Color::Neutral);
    let left = Anchor::Left;
    c.label(start + v(0.04, -0.06), "𝑞", left, Color::Neutral);
    c.note(
        start + v(0.05, 0.52 * half),
        "the change in this step, 𝑤 ∆𝑡 / 2",
        left,
        Color::Motion,
    );
    c.note(
        sum + v(0.05, 0.0),
        "the sum is too long",
        left,
        Color::Motion,
    );
    c.note(
        reached + v(-0.12, 0.0),
        "after the division: arctan (𝑤 ∆𝑡 / 2)",
        Anchor::Right,
        Color::Motion,
    );
    c.note(
        right + v(0.1, 0.18),
        "the right angle, 𝑤 ∆𝑡 / 2",
        Anchor::Right,
        Color::Frame,
    );
    c
}

pub fn attitude_steps() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("angle per step, degrees", [-3, 2]),
        Axis::log("error after one turn, degrees", [-10, 2]),
    );
    // One step of the original turns by 2 atan(h/2) instead of h.
    let error = |degrees: f64| {
        let step = degrees.to_radians();
        let series = step.powi(2) / 12.0;
        let relative = if step < 1e-3 {
            series
        } else {
            1.0 - 2.0 * (step / 2.0).atan() / step
        };
        360.0 * relative
    };
    plot.function(error, Color::Orbit);
    let left = |color| (Anchor::Left, color);
    for (rate, warp, text) in [
        (1.0, 1.0, "1°/s, real time"),
        (20.0, 1.0, "20°/s, real time"),
        (20.0, 10.0, "20°/s, 10 times"),
    ] {
        let step = rate * warp / 60.0;
        plot.dot(step, error(step), Color::Motion);
        plot.label([step, error(step)], v(9.0, -7.0), text, left(Color::Motion));
    }
    plot.finish()
}

pub fn lever() -> Canvas {
    let mut c = Canvas::new(v(-3.6, -2.7), v(10.8, 5.0), 40.0);
    ship(&mut c, v(-0.35, 0.0), 0.0, 170.0, Color::Planet);
    let engine = v(-2.1, -0.95);
    c.dashed(engine, v(5.4, -0.95), Color::Motion);
    c.arrow(engine, engine + v(1.7, 0.0), Color::Motion);
    c.arrow(v(0.0, 0.0), v(3.6, 0.0), Color::Orbit);
    c.arrow(DVec2::ZERO, engine, Color::Frame);
    c.dot(DVec2::ZERO, Color::Neutral);
    c.dimension(v(4.4, 0.0), v(4.4, -0.95), "lever arm 𝑑", Color::Neutral);
    c.turn(DVec2::ZERO, 1.75, [0.35, 1.5], Color::Motion);
    c.label(v(-1.3, -0.3), "𝐫", Anchor::Center, Color::Frame);
    c.label(v(-1.2, -1.3), "𝐅", Anchor::Center, Color::Motion);
    c.note(v(0.55, 2.0), "torque 𝑀 = 𝐹𝑑", Anchor::Left, Color::Motion);
    c.note(v(2.2, 0.3), "acceleration 𝐅/𝑚", Anchor::Left, Color::Orbit);
    c.note(
        v(-0.1, 0.35),
        "center of mass",
        Anchor::Right,
        Color::Neutral,
    );
    c.note(
        v(-2.5, -2.35),
        "only the right engine works",
        Anchor::Left,
        Color::Motion,
    );
    c
}

pub fn tumble() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, seconds", [0.0, 300.0], 50.0),
        Axis::linear("angular velocity, degrees per second", [-15.0, 15.0], 5.0),
    );
    let step = 0.05;
    let start = DVec3::new(10.0, 0.1, 0.0).map(f64::to_radians);
    let history: Vec<_> = spinning(DELTA_GLIDER, start, step)
        .map(|w| w.map(f64::to_degrees))
        .take(6001)
        .collect();
    for (axis, color) in [Color::Orbit, Color::Frame, Color::Motion]
        .into_iter()
        .enumerate()
    {
        let points = (0..)
            .map(|i| f64::from(i) * step)
            .zip(history.iter().map(|w| w[axis]));
        plot.curve(points, color);
    }
    let left = |color| (Anchor::Left, color);
    plot.label([4.0, 12.0], DVec2::ZERO, "pitch 𝑤_{x}", left(Color::Orbit));
    plot.label([4.0, 2.0], DVec2::ZERO, "yaw 𝑤_{y}", left(Color::Frame));
    plot.label([4.0, -2.2], DVec2::ZERO, "bank 𝑤_{z}", left(Color::Motion));
    plot.finish()
}

pub fn momentum_sphere() -> Canvas {
    let mut c = Canvas::new(v(-1.55, -1.3), v(3.9, 2.6), 125.0);
    let camera = Projection {
        azimuth: -0.95,
        elevation: 0.45,
    };
    let place = |l: DVec3| camera.place(textbook(l));
    c.fill(ring(DVec2::ZERO, 1.0), Color::Faint, 0.25);
    let j = DELTA_GLIDER;
    let mut path = |start: DVec3, color: Color, seconds: u32| {
        let w = start.normalize() / j;
        // The momentum 𝐉𝐰 keeps its length; its tip stays on the sphere.
        let tips: Vec<_> = spinning(j, w, 0.2)
            .map(|w| w * j)
            .take(seconds as usize * 5)
            .collect();
        for piece in tips.chunk_by(|a, b| {
            let front = |l: &DVec3| camera.depth(textbook(*l)) > 0.0;
            front(a) == front(b)
        }) {
            let front = camera.depth(textbook(piece[0])) > 0.0;
            let (width, dashes) = if front { (1.5, "") } else { (0.6, "3 3") };
            c.stroke(piece.iter().map(|&l| place(l)), color, width, dashes);
        }
    };
    for sign in [1.0, -1.0] {
        for tilt in [0.18, 0.4, 0.62] {
            let (sin, cos) = f64::sin_cos(tilt);
            path(DVec3::new(sin, sign * cos, 0.0), Color::Frame, 700);
            path(DVec3::new(sin, 0.0, sign * cos), Color::Orbit, 700);
        }
        // Through the middle axis: the orbits that separate the two kinds.
        path(DVec3::new(sign, 2e-4, 0.0), Color::Motion, 520);
        path(DVec3::new(sign, -2e-4, 0.0), Color::Motion, 520);
    }
    for (axis, name, color) in [
        (DVec3::X, "pitch axis 𝑥: the middle one", Color::Motion),
        (DVec3::Y, "yaw axis 𝑦: the largest 𝐽", Color::Frame),
        (DVec3::NEG_Z, "bank axis 𝑧: the smallest 𝐽", Color::Orbit),
    ] {
        c.arrow(place(axis), place(axis * 1.25), color);
        let at = if axis == DVec3::NEG_Z {
            v(-1.5, -1.2)
        } else {
            place(axis * 1.25) + v(0.08, 0.03)
        };
        c.note(at, name, Anchor::Left, color);
    }
    c
}

pub fn gravity_gradient() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("orbits", [0.0, 4.0], 0.5),
        Axis::linear("angle from the vertical, degrees", [-90.0, 90.0], 30.0),
    );
    // The satellite LDEF, 476 kilometers above the Earth.
    let mu = find("Earth").expect("a planet").mu();
    let (radius, step) = (6.847e6_f64, 10.0);
    let rate = (mu / radius.powi(3)).sqrt();
    let craft = Craft {
        body: rigid(DVec3::new(11.7, 11.7, 2.85)),
        push: DVec3::ZERO,
        torque: DVec3::ZERO,
        tides: true,
        load: None,
    };
    let earth = Field {
        step,
        bodies: vec![Attractor {
            mu,
            ends: Default::default(),
            lumps: None,
        }],
        ..Field::default()
    };
    let flight = Flight {
        center: 0,
        state: StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::Z * rate * radius,
        },
    };
    for (start, color, name, at) in [
        (20.0f64, Color::Orbit, "released at 20°", [0.45, 28.0]),
        (80.0, Color::Motion, "released at 80°", [1.42, 80.0]),
    ] {
        // The nose points up, but for the angle, and the satellite turns with its orbit.
        let turning = Free {
            attitude: turn(-DVec3::Y * (FRAC_PI_2 - start.to_radians())),
            spin: DVec3::Y * rate,
        };
        let swing =
            std::iter::successors(Some((flight, turning)), |(flight, turning)| {
                Some(flight.after_with(*turning, &craft, &earth, LongSteps::Integrate))
            });
        let points = (0..)
            .map(|number| f64::from(number) * step * rate / TAU)
            .zip(swing.map(|(flight, turning)| {
                let nose = turning.attitude * DVec3::Z;
                let up = flight.state.position.normalize();
                nose.cross(up).y.atan2(nose.dot(up)).to_degrees()
            }))
            .take_while(|&(orbits, _)| orbits <= 4.0);
        plot.curve(points.collect::<Vec<_>>(), color);
        plot.label(at, v(6.0, 0.0), name, (Anchor::Left, color));
    }
    plot.finish()
}

pub fn directions() -> Canvas {
    let mut c = Canvas::new(v(-2.8, -2.1), v(6.2, 3.4), 86.0);
    let camera = Projection {
        azimuth: -0.7,
        elevation: 0.5,
    };
    let orbit = |angle: f64| DVec3::new(angle.cos(), angle.sin(), 0.0) * 2.1;
    planet(&mut c, DVec2::ZERO, 0.45, 2.2);
    c.curve(
        steps(0.0, TAU, 120).map(|angle| camera.place(orbit(angle))),
        Color::Orbit,
    );
    let at = -0.25;
    let here = orbit(at);
    let outward = here.normalize();
    let forward = DVec3::new(-at.sin(), at.cos(), 0.0);
    let place = |p: DVec3| camera.place(p);
    let names = [
        (forward, "prograde", Color::Motion),
        (-forward, "retrograde", Color::Motion),
        (outward, "outward", Color::Frame),
        (-outward, "inward", Color::Frame),
        (DVec3::Z, "normal", Color::Other),
        (DVec3::NEG_Z, "antinormal", Color::Other),
    ];
    for (direction, name, color) in names {
        let tip = place(here + direction * 0.72);
        c.arrow(place(here), tip, color);
        let away = (tip - place(here)).normalize() * c.pt(9.0);
        let anchor = if away.x < 0.0 && color != Color::Other {
            Anchor::Right
        } else {
            Anchor::Left
        };
        c.note(tip + away, name, anchor, color);
    }
    c.dot(place(here), Color::Neutral);
    c
}

/// What the autopilots know about a ShuttlePB with full tanks: 2400, 1200 and 800 newton
/// meters turn 1250 kilograms.
const PILOT: Steering = Steering {
    inertia: DVec3::new(1250.0 * 2.28, 1250.0 * 2.31, 1250.0 * 0.79),
    plus: DVec3::new(2400.0, 1200.0, 800.0),
    minus: DVec3::new(2400.0, 1200.0, 800.0),
    step: 1.0 / 60.0,
};

/// The torque of a ship's thrusters, in newton meters, for the level that an autopilot asks
/// for about each axis. A thruster that works for two axes gets both wishes, and it has only
/// one full thrust.
fn torque(ship: &Design, levels: DVec3) -> DVec3 {
    const TURNS: [[Group; 2]; 3] = [
        [Group::PitchUp, Group::PitchDown],
        [Group::YawLeft, Group::YawRight],
        [Group::BankRight, Group::BankLeft],
    ];
    let asked = levels.to_array().into_iter().zip(TURNS);
    let asked = asked.map(|(level, [plus, minus])| {
        (if level < 0.0 { minus } else { plus }, level.abs())
    });
    let asked: Vec<_> = asked.collect();
    let thrusters = ship.thrusters.iter().enumerate();
    let torques = thrusters.map(|(number, thruster)| {
        let wishes = ship.groups.iter().flat_map(|(group, members)| {
            let is_member = members.contains(&number);
            asked
                .iter()
                .filter(move |(asked, _)| is_member && asked == group)
        });
        let level = wishes.map(|(_, level)| level).sum::<f64>().min(1.0);
        thruster.engine.torque(thruster.engine.force(level, 0.0))
    });
    torques.sum()
}

pub fn killrot() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, seconds", [0.0, 2.0], 0.5),
        Axis::linear("angular velocity, degrees per second", [-10.0, 40.0], 10.0),
    );
    let start = DVec3::new(30.0, -8.0, 18.0).map(f64::to_radians);
    let ship = rigid(SHUTTLE_PB);
    let design = shuttle_pb();
    let history = std::iter::successors(Some(start), |&spin| {
        let torque = torque(&design, PILOT.stop(spin)) / 1250.0;
        Some(spin + ship.angular_acceleration(torque, spin) * PILOT.step)
    });
    let history: Vec<_> = history.map(|w| w.map(f64::to_degrees)).take(121).collect();
    for (axis, color, name, at) in [
        (0, Color::Orbit, "pitch", [0.3, 26.0]),
        (1, Color::Frame, "yaw", [0.1, -6.0]),
        (2, Color::Motion, "bank", [0.3, 13.5]),
    ] {
        let points = (0..)
            .map(|i| f64::from(i) * PILOT.step)
            .zip(history.iter().map(|w| w[axis]));
        plot.curve(points, color);
        plot.label(at, v(6.0, 0.0), name, (Anchor::Left, color));
    }
    plot.finish()
}

/// The angular acceleration of pitch with full thrust, in rad/s².
fn strongest() -> f64 {
    PILOT.plus.x / PILOT.inertia.x
}

/// How the nose comes to its goal, as pairs of the angle that is left and the rate, both in
/// degrees, for each frame. The law says how strongly to push.
fn approach(
    from: f64,
    law: impl Fn(f64, f64) -> f64,
) -> impl Iterator<Item = [f64; 2]> {
    std::iter::successors(Some([from.to_radians(), 0.0]), move |&[left, rate]| {
        let rate = rate + law(left, rate) * strongest() * PILOT.step;
        Some([left - rate * PILOT.step, rate])
    })
    .map(|pair| pair.map(f64::to_degrees))
}

/// The law of the original for a nose that has to rise by an angle.
fn original(left: f64, rate: f64) -> f64 {
    let course = StateVector {
        position: DVec3::X,
        velocity: DVec3::new(0.0, left.sin(), left.cos()),
    };
    PILOT.toward(Direction::Prograde, course, DVec3::X * rate).x
}

pub fn overshoot() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, seconds", [0.0, 30.0], 5.0),
        Axis::linear("angle that is left, degrees", [-30.0, 30.0], 10.0),
    );
    let time = |i: u32| f64::from(i) * PILOT.step;
    let curve = |law: &dyn Fn(f64, f64) -> f64| -> Vec<_> {
        let left = approach(30.0, law).map(|[left, _]| left);
        (0..=1800).map(time).zip(left).collect()
    };
    const PUSH: f64 = 0.4;
    let only_angle = curve(&|left, _| (PUSH * left).clamp(-0.4, 0.4));
    let with_rate = curve(&|left, rate| (PUSH * left - 0.25 * rate).clamp(-0.4, 0.4));
    let theirs = curve(&original);
    plot.curve(only_angle, Color::Motion);
    plot.curve(with_rate, Color::Frame);
    plot.curve(theirs, Color::Orbit);
    for (at, name, color) in [
        ([18.4, -22.0], "only the angle", Color::Motion),
        ([13.4, 11.0], "angle and rate", Color::Frame),
        ([2.2, 21.0], "the original's law", Color::Orbit),
    ] {
        plot.label(at, v(6.0, 0.0), name, (Anchor::Left, color));
    }
    plot.finish()
}

pub fn prograde_turn() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("angle that is left, degrees", [0.0, 90.0], 15.0),
        Axis::linear("rate of turn, degrees per second", [0.0, 70.0], 10.0),
    );
    let turn = approach(90.0, original).take_while(|&[left, _]| left > 0.1);
    let turn: Vec<_> = turn.map(<(f64, f64)>::from).collect();
    let slow = turn.len() as f64 * PILOT.step;
    plot.curve(turn, Color::Orbit);
    // As fast as possible: full torque for half the way, and full torque against it.
    let strongest = strongest().to_degrees();
    let fastest = |left: f64| (2.0 * strongest * left.min(90.0 - left)).sqrt();
    plot.function(fastest, Color::Motion);
    let fast = 2.0 * (90.0 / strongest).sqrt();
    let left = |color| (Anchor::Left, color);
    let slow = format!("the original's autopilot: {slow:.0} s to 0.1°");
    plot.label([32.0, 5.0], v(0.0, 10.0), &slow, left(Color::Orbit));
    let fast = format!("the fastest turn: {fast:.1} s");
    plot.label([62.0, 62.0], DVec2::ZERO, &fast, left(Color::Motion));
    plot.finish()
}
