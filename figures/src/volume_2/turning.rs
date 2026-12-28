//! Attitude, torque and autopilots (Chapters 1, 2 and 8).

use std::f64::consts::{FRAC_PI_2, TAU};

use orbiter_core::glam::{DQuat, DVec2, DVec3, Vec3Swizzles};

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

/// Euler's equations in the original's convention: the angular acceleration of a body
/// under a torque per kilogram.
pub fn angular_acceleration(j: DVec3, w: DVec3, torque: DVec3) -> DVec3 {
    (torque - (j.yzx() - j.zxy()) * w.yzx() * w.zxy()) / j
}

/// A torque-free rotation, one step after the other.
fn spinning(j: DVec3, start: DVec3, step: f64) -> impl Iterator<Item = DVec3> {
    let rate = move |w| angular_acceleration(j, w, DVec3::ZERO);
    std::iter::successors(Some(start), move |&w| {
        let k1 = rate(w);
        let k2 = rate(w + k1 * step / 2.0);
        let k3 = rate(w + k2 * step / 2.0);
        let k4 = rate(w + k3 * step);
        Some(w + (k1 + 2.0 * k2 + 2.0 * k3 + k4) * step / 6.0)
    })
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
        let attitude = start * turned(DVec3::X, turned_by.to_radians());
        let [right, up, forward] =
            [DVec3::X, DVec3::Y, DVec3::Z].map(|axis| attitude * axis);
        [
            forward.x.atan2(forward.z),
            forward.y.asin(),
            right.y.atan2(up.y),
        ]
        .map(f64::to_degrees)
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
    // The space station: moments of inertia per kilogram about x, y and z.
    let j = DVec3::new(385.0, 719.0, 508.0);
    let stiffness = 1.5 * (j.y - j.z) / j.x;
    let step = 0.005;
    for (start, color, name, at) in [
        (20.0f64, Color::Orbit, "released at 20°", [0.86, 20.0]),
        (80.0, Color::Motion, "released at 80°", [1.72, 66.0]),
    ] {
        // Time in units of 1/n, so that one orbit takes 2π.
        let rate = |[angle, spin]: [f64; 2]| [spin, -stiffness * (2.0 * angle).sin()];
        let swing = std::iter::successors(Some([start.to_radians(), 0.0]), |&state| {
            let half = rate(state);
            let middle = [0, 1].map(|i| state[i] + half[i] * step / 2.0);
            let full = rate(middle);
            Some([0, 1].map(|i| state[i] + full[i] * step))
        });
        let points = (0..)
            .map(|i| f64::from(i) * step / TAU)
            .zip(swing.map(|[angle, _]| angle.to_degrees()))
            .take_while(|&(orbits, _)| orbits <= 4.0);
        let points: Vec<_> = points.collect();
        plot.curve(points, color);
        plot.label(at, v(6.0, 8.0), name, (Anchor::Left, color));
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

/// A ship that turns about its own axes with thrusters of limited torque.
struct Turning {
    /// Moments of inertia per kilogram, in m².
    j: DVec3,
    /// The largest torque per kilogram about each axis, in m²/s².
    torque: DVec3,
}

impl Turning {
    /// A ShuttlePB with full tanks: 1250 kg, 2400, 1200 and 800 newton meters.
    const SHUTTLE_PB: Self = Self {
        j: SHUTTLE_PB,
        torque: DVec3::new(2400.0 / 1250.0, 1200.0 / 1250.0, 800.0 / 1250.0),
    };
}

pub fn killrot() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, seconds", [0.0, 2.0], 0.5),
        Axis::linear("angular velocity, degrees per second", [-10.0, 40.0], 10.0),
    );
    let Turning { j, torque } = Turning::SHUTTLE_PB;
    let step = 1.0 / 60.0;
    let start = DVec3::new(30.0, -8.0, 18.0).map(f64::to_radians);
    let history = std::iter::successors(Some(start), |&w| {
        // The torque that would stop everything in this step, a tenth of it, and no more
        // than the thrusters can do.
        let coupling = (j.yzx() - j.zxy()) * w.yzx() * w.zxy();
        let wanted = -w * j / step + coupling;
        let level = (wanted / (torque * 10.0)).clamp(DVec3::NEG_ONE, DVec3::ONE);
        Some(w + angular_acceleration(j, w, level * torque) * step)
    });
    let history: Vec<_> = history.map(|w| w.map(f64::to_degrees)).take(121).collect();
    for (axis, color, name, at) in [
        (0, Color::Orbit, "pitch", [0.22, 21.0]),
        (1, Color::Frame, "yaw", [0.1, -6.0]),
        (2, Color::Motion, "bank", [0.02, 6.0]),
    ] {
        let points = (0..)
            .map(|i| f64::from(i) * step)
            .zip(history.iter().map(|w| w[axis]));
        plot.curve(points, color);
        plot.label(at, v(6.0, 0.0), name, (Anchor::Left, color));
    }
    plot.finish()
}

pub fn prograde_turn() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("angle that is left, degrees", [0.0, 90.0], 15.0),
        Axis::linear("rate of turn, degrees per second", [0.0, 70.0], 10.0),
    );
    let Turning { j, torque } = Turning::SHUTTLE_PB;
    let strongest = (torque.x / j.x).to_degrees();
    // The original: 5 degrees per second, and less within the last 20 degrees.
    let step = 1.0 / 60.0;
    let turn = std::iter::successors(Some([90.0, 0.0]), |&[left, rate]: &[f64; 2]| {
        let wanted = (left / 20.0).min(1.0) * 5.0;
        let limit = 0.4 * strongest * step;
        let rate = rate + (wanted - rate).clamp(-limit, limit);
        Some([left - rate * step, rate])
    });
    let turn: Vec<_> = turn
        .take_while(|&[left, _]| left > 0.1)
        .map(|[left, rate]| (left, rate))
        .collect();
    let slow = turn.len() as f64 * step;
    plot.curve(turn, Color::Orbit);
    // As fast as possible: full torque for half the way, and full torque against it.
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
