//! The figures of Chapter 26: the ships and stations, as simple outlines in their true
//! proportions.

use orbiter_core::glam::DVec2;

use super::flight::glider;
use crate::canvas::{Anchor, Canvas, Color, ring, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes;

/// A place and a scale for the outline of a ship.
#[derive(Clone, Copy)]
struct Spot {
    at: DVec2,
    /// Points per meter.
    scale: f64,
}

impl Spot {
    fn place(self, x: f64, y: f64) -> DVec2 {
        self.at + v(x, y) * self.scale
    }

    /// An outline that is the same on both sides, given by its right half from the nose to
    /// the tail.
    fn mirrored(self, c: &mut Canvas, half: &[(f64, f64)], color: Color) {
        let right = half.iter().copied();
        let left = half.iter().rev().map(|&(x, y)| (-x, y));
        let corners: Vec<_> =
            right.chain(left).map(|(x, y)| self.place(x, y)).collect();
        c.fill(corners.iter().copied(), color, 0.35);
        c.stroke(
            corners.iter().chain(corners.first()).copied(),
            Color::Neutral,
            1.2,
            "",
        );
    }

    fn polygon(self, c: &mut Canvas, corners: &[(f64, f64)], color: Color) {
        let corners: Vec<_> = corners.iter().map(|&(x, y)| self.place(x, y)).collect();
        c.fill(corners.iter().copied(), color, 0.35);
        c.stroke(
            corners.iter().chain(corners.first()).copied(),
            Color::Neutral,
            1.2,
            "",
        );
    }

    fn block(
        self,
        c: &mut Canvas,
        [x0, x1]: [f64; 2],
        [y0, y1]: [f64; 2],
        color: Color,
    ) {
        self.polygon(c, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], color);
    }

    fn round(self, c: &mut Canvas, x: f64, y: f64, radius: f64, color: Color) {
        let circle: Vec<_> = ring(self.place(x, y), radius * self.scale).collect();
        c.fill(circle.iter().copied(), color, 0.35);
        c.stroke(circle, Color::Neutral, 1.2, "");
    }
}

/// A remark with a thin line to a part.
fn point(c: &mut Canvas, part: DVec2, to: DVec2, text: &str) {
    let anchor = if to.x < part.x {
        Anchor::Right
    } else {
        Anchor::Left
    };
    let side = if to.x < part.x { -4.0 } else { 4.0 };
    c.stroke([part, to], Color::Sun, 1.0, "");
    c.disc(part, 2.0, Color::Sun);
    c.note(to + v(side, 0.0), text, anchor, Color::Neutral);
}

fn glider_above(c: &mut Canvas, spot: Spot) {
    let wing = [
        (0.0, 10.1),
        (0.6, 8.5),
        (1.1, 5.5),
        (1.5, 2.5),
        (3.2, -0.5),
        (8.95, -5.2),
        (8.95, -7.0),
        (4.5, -6.6),
        (2.6, -7.2),
        (2.4, -8.6),
        (0.0, -8.6),
    ];
    spot.mirrored(c, &wing, Color::Orbit);
    for side in [-1.0, 1.0] {
        spot.block(c, [side * 0.4, side * 2.0], [-8.6, -7.2], Color::Motion);
        let fin = [(side * 2.6, -3.6), (side * 3.6, -7.4), (side * 3.0, -7.4)];
        spot.polygon(c, &fin, Color::Neutral);
    }
    spot.mirrored(c, &[(0.3, 6.0), (0.8, 4.2), (0.8, 2.6)], Color::Glass);
}

fn hauler_above(c: &mut Canvas, spot: Spot) {
    spot.block(c, [-1.1, 1.1], [-13.0, 12.0], Color::Neutral);
    spot.mirrored(c, &[(1.0, 18.7), (2.6, 16.6), (2.6, 11.4)], Color::Orbit);
    for y in [-10.4, -3.4, 3.6] {
        for x in [[-6.3, -1.1], [1.1, 6.3]] {
            spot.block(c, x, [y, y + 6.6], Color::Frame);
        }
    }
    for side in [-1.0, 1.0] {
        spot.block(c, [side * 6.3, side * 7.7], [-1.6, 3.2], Color::Motion);
        spot.block(c, [side * 0.7, side * 3.3], [-16.3, -11.6], Color::Motion);
    }
}

fn hopper_above(c: &mut Canvas, spot: Spot) {
    let body = [
        (0.0, 3.4),
        (0.9, 2.8),
        (1.2, 1.2),
        (1.2, -1.8),
        (0.8, -3.0),
        (0.0, -3.0),
    ];
    for side in [-1.0, 1.0] {
        spot.block(c, [side * 1.2, side * 2.6], [-2.2, 0.8], Color::Motion);
    }
    spot.mirrored(c, &body, Color::Orbit);
    spot.mirrored(c, &[(0.2, 2.6), (0.7, 1.8), (0.7, 0.9)], Color::Glass);
}

fn tug_above(c: &mut Canvas, spot: Spot) {
    spot.block(c, [-1.4, 1.4], [-6.4, 5.4], Color::Orbit);
    spot.mirrored(c, &[(0.7, 7.4), (0.9, 5.4)], Color::Neutral);
    for y in [-5.4, 2.6] {
        for x in [[-3.6, -1.4], [1.4, 3.6]] {
            spot.block(c, x, [y, y + 1.6], Color::Motion);
        }
    }
    spot.block(c, [-1.0, 1.0], [-7.4, -6.4], Color::Neutral);
}

fn shuttle_above(c: &mut Canvas, spot: Spot) {
    let outline = [
        (0.0, 18.6),
        (1.6, 17.2),
        (2.6, 14.0),
        (2.7, 6.0),
        (3.4, 1.0),
        (5.5, -5.0),
        (11.9, -12.0),
        (11.9, -14.2),
        (3.2, -15.8),
        (3.0, -18.6),
        (0.0, -18.6),
    ];
    spot.mirrored(c, &outline, Color::Orbit);
    spot.block(c, [-2.3, 2.3], [-8.0, 10.3], Color::Faint);
    for side in [-1.0, 1.0] {
        spot.block(c, [side * 0.7, side * 2.7], [-18.4, -11.6], Color::Motion);
    }
}

/// All ships that you can fly, in one scale.
pub fn sizes() -> Canvas {
    const SCALE: f64 = 5.0;
    let mut c = Canvas::points(560.0, 250.0);
    let floor = 40.0;
    type Draw = fn(&mut Canvas, Spot);
    let fleet: [(&str, f64, f64, Draw); 5] = [
        ("Shuttle-PB", 38.0, 3.0, hopper_above),
        ("Dragonfly", 112.0, 7.4, tug_above),
        ("Delta-glider", 212.0, 8.6, glider_above),
        ("Shuttle-A", 326.0, 16.3, hauler_above),
        ("Atlantis", 452.0, 18.6, shuttle_above),
    ];
    for (name, x, tail, draw) in fleet {
        let spot = Spot {
            at: v(x, floor + tail * SCALE),
            scale: SCALE,
        };
        draw(&mut c, spot);
        shapes::heading(&mut c, v(x, 20.0), name);
    }
    c.dimension(
        v(20.0, 214.0),
        v(20.0 + 10.0 * SCALE, 214.0),
        "10 m",
        Color::Neutral,
    );
    // A person, 1.8 meters tall.
    let at = v(96.0, 210.0);
    c.disc(at + v(0.0, 7.6), 1.4, Color::Motion);
    c.stroke([at, at + v(0.0, 6.0)], Color::Motion, 2.4, "");
    c.note(at + v(8.0, 4.0), "a person", Anchor::Left, Color::Motion);
    c
}

/// The Delta-glider from above and from the side.
pub fn delta_glider() -> Canvas {
    let mut c = Canvas::points(560.0, 262.0);
    let above = Spot {
        at: v(148.0, 126.0),
        scale: 9.0,
    };
    glider_above(&mut c, above);
    let side = Spot {
        at: v(430.0, 126.0),
        scale: 9.0,
    };
    // Nose to the left.
    let body = [
        (-10.1, -0.6),
        (-8.0, 0.1),
        (-5.5, 1.2),
        (-3.2, 1.7),
        (1.0, 1.5),
        (5.0, 1.3),
        (6.5, 3.2),
        (8.4, 3.2),
        (7.6, 0.9),
        (8.6, 0.6),
        (8.6, -0.9),
        (-4.0, -1.3),
        (-8.5, -1.1),
    ];
    side.polygon(&mut c, &body, Color::Orbit);
    side.polygon(
        &mut c,
        &[(-6.0, 0.95), (-4.2, 1.5), (-3.0, 1.55), (-3.0, 0.8)],
        Color::Glass,
    );
    for x in [-6.2, 1.6] {
        c.stroke(
            [side.place(x, -1.2), side.place(x, -1.9)],
            Color::Neutral,
            2.0,
            "",
        );
        side.round(&mut c, x, -1.75, 0.35, Color::Neutral);
    }
    let part = |x: f64, y: f64| above.place(x, y);
    for (from, to, text) in [
        (
            part(0.0, 9.6),
            v(182.0, 236.0),
            "nose cone, dock and airlock",
        ),
        (part(0.0, 4.0), v(196.0, 196.0), "cockpit"),
        (part(0.0, 0.4), v(218.0, 160.0), "cabin for four"),
        (part(6.4, -5.6), v(236.0, 104.0), "elevons"),
        (part(1.2, -8.2), v(182.0, 34.0), "main engines"),
        (part(-3.1, -6.4), v(96.0, 34.0), "fins"),
    ] {
        point(&mut c, from, to, text);
    }
    c.note(
        v(430.0, 82.0),
        "18.7 m long, 17.9 m wide, 4.9 m high",
        Anchor::Center,
        Color::Neutral,
    );
    for x in [-5.0, 3.4] {
        c.arrow(side.place(x, -1.4), side.place(x, -3.4), Color::Motion);
    }
    c.note(
        side.place(-0.8, -2.8),
        "hover",
        Anchor::Center,
        Color::Motion,
    );
    c.arrow(side.place(8.7, -0.1), side.place(11.6, -0.1), Color::Motion);
    c
}

/// The Shuttle-A, with its pods in their two positions.
pub fn shuttle_a() -> Canvas {
    let mut c = Canvas::points(560.0, 236.0);
    let above = Spot {
        at: v(150.0, 108.0),
        scale: 5.8,
    };
    hauler_above(&mut c, above);
    for (from, to, text) in [
        (above.place(0.0, 18.4), v(196.0, 218.0), "dock"),
        (
            above.place(1.6, 14.4),
            v(210.0, 190.0),
            "cockpit and airlock",
        ),
        (
            above.place(4.0, 7.0),
            v(222.0, 152.0),
            "six containers of 20 t",
        ),
        (
            above.place(7.2, 0.6),
            v(222.0, 114.0),
            "pods that turn by 180°",
        ),
        (above.place(2.0, -15.0), v(210.0, 24.0), "main engines"),
    ] {
        point(&mut c, from, to, text);
    }
    let side = Spot {
        at: v(446.0, 78.0),
        scale: 5.0,
    };
    side.block(&mut c, [-10.0, 13.0], [-0.8, 1.4], Color::Neutral);
    side.polygon(
        &mut c,
        &[
            (-18.7, -0.6),
            (-18.7, 1.0),
            (-16.0, 2.6),
            (-11.0, 2.6),
            (-11.0, -1.6),
            (-16.0, -1.6),
        ],
        Color::Orbit,
    );
    for x in [-9.6, -2.6, 4.4] {
        side.block(&mut c, [x, x + 6.6], [-2.8, 1.8], Color::Frame);
    }
    side.block(&mut c, [11.6, 16.3], [-1.2, 1.2], Color::Motion);
    side.block(&mut c, [-2.4, 2.4], [1.8, 3.2], Color::Motion);
    for (to, text) in [
        (v(-12.0, 9.0), "backward"),
        (v(0.0, 10.5), "upward"),
        (v(12.0, 9.0), "forward"),
    ] {
        let base = side.place(0.0, 3.4);
        let tip = side.place(to.x * 0.8, to.y);
        c.arrow(base, tip, Color::Motion);
        c.note(tip + v(0.0, 9.0), text, Anchor::Center, Color::Motion);
    }
    c.note(
        v(446.0, 46.0),
        "the pods push in any of these directions",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        v(446.0, 30.0),
        "35 m long, 15.4 m wide, 6.9 m high",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// The two smallest ships.
pub fn small() -> Canvas {
    let mut c = Canvas::points(560.0, 208.0);
    let hopper = Spot {
        at: v(110.0, 100.0),
        scale: 17.0,
    };
    hopper_above(&mut c, hopper);
    shapes::heading(&mut c, v(110.0, 192.0), "Shuttle-PB");
    for (from, to, text) in [
        (hopper.place(0.0, 1.6), v(168.0, 160.0), "one seat"),
        (hopper.place(2.0, -0.6), v(178.0, 116.0), "engines"),
        (hopper.place(0.0, 3.3), v(140.0, 178.0), "dock"),
    ] {
        point(&mut c, from, to, text);
    }
    c.note(
        v(110.0, 20.0),
        "6.8 m long, 5.2 m wide, 2.4 m high",
        Anchor::Center,
        Color::Neutral,
    );
    let tug = Spot {
        at: v(372.0, 104.0),
        scale: 9.2,
    };
    tug_above(&mut c, tug);
    shapes::heading(&mut c, v(372.0, 192.0), "Dragonfly");
    for (from, to, text) in [
        (tug.place(0.0, 7.2), v(410.0, 166.0), "dock"),
        (tug.place(3.0, 3.4), v(424.0, 136.0), "thrusters, 1 kN each"),
        (
            tug.place(0.6, -1.0),
            v(424.0, 96.0),
            "cabin, tanks, fuel cells",
        ),
    ] {
        point(&mut c, from, to, text);
    }
    c.note(
        v(372.0, 20.0),
        "14.8 m long, 7.2 m wide, 7.4 m high",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// Atlantis on the pad, and the orbiter alone.
pub fn atlantis() -> Canvas {
    let mut c = Canvas::points(560.0, 262.0);
    // The stack from the side, tail down: x to the back of the orbiter, y up.
    let stack = Spot {
        at: v(222.0, 18.0),
        scale: 4.1,
    };
    let round_top = [(4.2, 0.0), (4.2, 38.0), (3.0, 43.0), (0.4, 46.9)];
    let tank = Spot {
        at: stack.place(0.0, 8.0),
        ..stack
    };
    let half: Vec<_> = round_top.iter().rev().copied().collect();
    tank.mirrored(&mut c, &half, Color::Motion);
    stack.mirrored(
        &mut c,
        &[(0.2, 45.5), (1.85, 41.0), (1.85, 3.0), (2.7, 0.0)],
        Color::Faint,
    );
    let orbiter = Spot {
        at: stack.place(4.4, 2.0),
        ..stack
    };
    orbiter.polygon(
        &mut c,
        &[
            (0.2, 2.0),
            (0.2, 34.0),
            (2.0, 37.0),
            (4.0, 33.6),
            (6.0, 31.0),
            (6.2, 10.0),
            (13.0, 4.6),
            (13.2, 1.0),
            (6.6, 2.6),
            (6.0, 0.4),
        ],
        Color::Orbit,
    );
    for (from, to, text) in [
        (
            stack.place(-2.6, 40.0),
            v(158.0, 196.0),
            "external tank, 729 t",
        ),
        (
            stack.place(-1.0, 18.0),
            v(158.0, 96.0),
            "two boosters, 502 t each",
        ),
        (orbiter.place(4.0, 20.0), v(282.0, 124.0), "orbiter, 78 t"),
    ] {
        point(&mut c, from, to, text);
    }
    let above = Spot {
        at: v(440.0, 128.0),
        scale: 5.4,
    };
    shuttle_above(&mut c, above);
    for (from, to, text) in [
        (above.place(1.0, 8.6), v(474.0, 200.0), "payload bay"),
        (above.place(0.0, 10.0), v(404.0, 214.0), "dock"),
        (above.place(1.8, -14.0), v(486.0, 14.0), "OMS engines"),
    ] {
        point(&mut c, from, to, text);
    }
    c
}

/// The three stations, each with its own scale.
pub fn stations() -> Canvas {
    let mut c = Canvas::points(560.0, 232.0);
    let iss = Spot {
        at: v(110.0, 122.0),
        scale: 1.65,
    };
    iss.block(&mut c, [-54.0, 54.0], [-1.6, 1.6], Color::Neutral);
    for x in [-53.0, -39.0, 28.0, 42.0] {
        for y in [[3.0, 35.0], [-35.0, -3.0]] {
            iss.block(&mut c, [x, x + 11.0], y, Color::Orbit);
        }
    }
    iss.block(&mut c, [-2.4, 2.4], [-34.0, 18.0], Color::Faint);
    iss.block(&mut c, [-11.0, 11.0], [9.0, 13.4], Color::Faint);
    let mir = Spot {
        at: v(292.0, 122.0),
        scale: 3.4,
    };
    mir.block(&mut c, [-2.1, 2.1], [-13.0, 9.0], Color::Faint);
    mir.block(&mut c, [-15.0, 15.0], [9.0, 13.0], Color::Faint);
    mir.block(&mut c, [-2.0, 2.0], [13.0, 22.0], Color::Faint);
    for x in [[-14.0, -3.0], [3.0, 14.0]] {
        mir.block(&mut c, x, [-6.0, -2.4], Color::Orbit);
    }
    for x in [[-12.0, -8.6], [8.6, 12.0]] {
        mir.block(&mut c, x, [13.0, 22.0], Color::Orbit);
        mir.block(&mut c, x, [0.0, 9.0], Color::Orbit);
    }
    let wheel = Spot {
        at: v(466.0, 122.0),
        scale: 0.31,
    };
    for radius in [250.0, 228.0] {
        c.stroke(
            ring(wheel.at, radius * wheel.scale),
            Color::Neutral,
            1.4,
            "",
        );
    }
    wheel.block(&mut c, [-7.0, 7.0], [-228.0, 228.0], Color::Faint);
    wheel.round(&mut c, 0.0, 0.0, 26.0, Color::Orbit);
    c.turn(wheel.at, 40.0, [0.5, 1.4], Color::Motion);
    for (x, name, scale, length, text) in [
        (110.0, "ISS", iss.scale, 50.0, "50 m"),
        (292.0, "Mir", mir.scale, 10.0, "10 m"),
        (466.0, "Luna-OB1", wheel.scale, 250.0, "250 m"),
    ] {
        shapes::heading(&mut c, v(x, 218.0), name);
        let half = length * scale / 2.0;
        c.dimension(v(x - half, 14.0), v(x + half, 14.0), text, Color::Neutral);
    }
    c
}

/// How quickly and how far: the acceleration and the change of speed with full tanks.
pub fn performance() -> Canvas {
    let mut p = Plot::sized(
        Axis::log("change of speed with full tanks (km/s)", [-1, 2]),
        Axis::log("acceleration at full thrust (m/s²)", [-2, 2]),
        v(560.0, 320.0),
    );
    // Exhaust speed (m/s), dry mass and fuel (kg), thrust (N).
    let ships = [
        (
            "Delta-glider",
            glider::EXHAUST,
            glider::DRY,
            glider::MAIN_TANK,
            glider::THRUST,
        ),
        ("DG-S, main engines", 4e4, 16_440.0, 10_400.0, 3.2e5),
        (
            "Shuttle-A, empty bays",
            3.3e4,
            15_700.0,
            71_500.0,
            2.128_8e6,
        ),
        (
            "Shuttle-A, 120 t of cargo",
            3.3e4,
            135_700.0,
            71_500.0,
            2.128_8e6,
        ),
        ("Shuttle-PB", 5e4, 500.0, 750.0, 3e4),
        ("Dragonfly", 4e3, 7_000.0, 4_000.0, 2e3),
        (
            "Atlantis in orbit",
            316.0 * 9.806_65,
            77_564.3,
            13_446.85,
            5.34e4,
        ),
    ];
    for (name, exhaust, dry, fuel, thrust) in ships {
        let full = dry + fuel;
        let place = [exhaust * (full / dry).ln() / 1e3, thrust / full];
        p.dot(place[0], place[1], Color::Motion);
        let (offset, anchor) = match name {
            "Shuttle-PB" => (v(-8.0, 0.0), Anchor::Right),
            "Shuttle-A, empty bays" => (v(8.0, 14.0), Anchor::Right),
            "DG-S, main engines" => (v(4.0, -14.0), Anchor::Left),
            "Delta-glider" => (v(8.0, 1.0), Anchor::Left),
            "Shuttle-A, 120 t of cargo" => (v(-8.0, 0.0), Anchor::Right),
            _ => (v(8.0, 0.0), Anchor::Left),
        };
        p.label(place, offset, name, (anchor, Color::Neutral));
    }
    let bottom = |x: f64| (x, 0.01);
    p.dashed([bottom(9.4), (9.4, 100.0)], Color::Frame);
    p.label(
        [9.4, 0.03],
        v(-6.0, 0.0),
        "from the ground into orbit",
        (Anchor::Right, Color::Frame),
    );
    p.finish()
}

/// Satellites and small things, each with its own scale.
pub fn cargo() -> Canvas {
    let mut c = Canvas::points(560.0, 186.0);
    let spot = |x: f64, scale: f64| Spot {
        at: v(x, 102.0),
        scale,
    };
    let hubble = spot(50.0, 7.0);
    hubble.block(&mut c, [-2.1, 2.1], [-6.6, 6.6], Color::Faint);
    for x in [[-5.4, -2.7], [2.7, 5.4]] {
        hubble.block(&mut c, x, [-5.0, 5.0], Color::Orbit);
    }
    let ldef = spot(144.0, 9.0);
    ldef.block(&mut c, [-2.15, 2.15], [-4.55, 4.55], Color::Faint);
    for y in [-3.0, -1.5, 0.0, 1.5, 3.0] {
        c.stroke(
            [ldef.place(-2.15, y), ldef.place(2.15, y)],
            Color::Neutral,
            0.8,
            "",
        );
    }
    let module = spot(236.0, 11.0);
    module.round(&mut c, 0.0, 0.0, 2.25, Color::Faint);
    module.round(&mut c, 0.0, 0.0, 0.7, Color::Neutral);
    let jets = spot(322.0, 34.0);
    jets.block(&mut c, [-0.42, 0.42], [-0.62, 0.62], Color::Faint);
    for x in [[-0.62, -0.42], [0.42, 0.62]] {
        jets.block(&mut c, x, [-0.3, 0.1], Color::Motion);
    }
    let drone = spot(414.0, 130.0);
    for angle in [0.785, 2.356] {
        let arm = unit(angle) * 0.2;
        c.stroke(
            [drone.place(-arm.x, -arm.y), drone.place(arm.x, arm.y)],
            Color::Neutral,
            3.0,
            "",
        );
        for side in [-1.0, 1.0] {
            drone.round(&mut c, arm.x * side, arm.y * side, 0.1, Color::Orbit);
        }
    }
    let sail = spot(510.0, 0.115);
    let corners = [(0.0, 353.0), (353.0, 0.0), (0.0, -353.0), (-353.0, 0.0)];
    sail.polygon(&mut c, &corners, Color::Sun);
    for (x, y) in corners {
        c.stroke([sail.at, sail.place(x, y)], Color::Neutral, 0.8, "");
    }
    for (x, name, scale, length, text) in [
        (50.0, "Hubble", hubble.scale, 5.0, "5 m"),
        (144.0, "LDEF", ldef.scale, 4.0, "4 m"),
        (236.0, "Leonardo", module.scale, 4.0, "4 m"),
        (322.0, "MMU", jets.scale, 1.0, "1 m"),
        (414.0, "Quadcopter", drone.scale, 0.3, "0.3 m"),
        (510.0, "Solar Sail", sail.scale, 500.0, "500 m"),
    ] {
        shapes::heading(&mut c, v(x, 172.0), name);
        let half = length * scale / 2.0;
        c.dimension(v(x - half, 14.0), v(x + half, 14.0), text, Color::Neutral);
    }
    c
}
