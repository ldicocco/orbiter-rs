//! Part I: real ships, drawn with the numbers of their source files.

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::animation::Motion;
use orbiter_core::atmosphere::{Air, US_STANDARD_1976};
use orbiter_core::bodies::find;
use orbiter_core::docking::mated;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::ramjet::Inflow;
use orbiter_core::ships::atlantis;
use orbiter_core::ships::glider::ramjet;
use orbiter_core::ships::shuttle_a::{container, shuttle_a};
use orbiter_core::vessel::{Design, FlightModel};
use orbiter_sim::orders::Order;
use orbiter_sim::panels::Act;
use orbiter_sim::panels::cockpit::room;
use orbiter_sim::panels::glider::panels;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, steps, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, ship_side};

/// The ratio of the specific heats of air, and its gas constant in J/(kg K).
const GAMMA: f64 = 1.4;
const GAS_CONSTANT: f64 = 286.91;

/// ½ϱv² for a Mach number, in pascals.
fn dynamic_pressure(air: Air, mach: f64) -> f64 {
    0.5 * GAMMA * air.pressure * mach * mach
}

/// The thrust of one ramjet of the Delta-glider at full throttle, in newtons.
fn ramjet_thrust(mach: f64, air: Air) -> f64 {
    let inflow = Inflow {
        air,
        mach,
        gamma: GAMMA,
        gas_constant: GAS_CONSTANT,
    };
    ramjet(FlightModel::Complex).run(&inflow, 1.0).thrust
}

pub fn scramjet() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("Mach number", [0.0, 9.0], 1.0),
        Axis::linear("thrust of one engine, in kN", [0.0, 400.0], 100.0),
    );
    plot.dashed([(0.0, 160.0), (9.0, 160.0)], Color::Neutral);
    plot.label(
        [0.15, 160.0],
        v(0.0, 9.0),
        "one main engine",
        (Anchor::Left, Color::Neutral),
    );
    for (kilometers, place, shift, color) in [
        (15.0, 5.0, v(0.0, 10.0), Color::Orbit),
        (20.0, 6.0, v(0.0, -12.0), Color::Frame),
        (25.0, 5.4, v(-6.0, 6.0), Color::Motion),
        (30.0, 5.2, v(-6.0, 6.0), Color::Other),
    ] {
        let air = US_STANDARD_1976.at(kilometers * 1e3);
        let thrust = move |mach: f64| ramjet_thrust(mach, air) / 1e3;
        plot.function(thrust, color);
        let anchor = match shift.x {
            0.0 => Anchor::Center,
            _ => Anchor::Right,
        };
        plot.label(
            [place, thrust(place)],
            shift,
            &format!("{kilometers} km"),
            (anchor, color),
        );
    }
    plot.finish()
}

/// The greatest altitude, in meters, at which `value` is at least `least`. Above `from` it
/// must become smaller with the altitude.
fn ceiling(from: f64, least: f64, value: impl Fn(Air) -> f64) -> Option<f64> {
    let [mut low, mut high] = [from, 80e3];
    if value(US_STANDARD_1976.at(low)) < least {
        return None;
    }
    for _ in 0..40 {
        let middle = f64::midpoint(low, high);
        match value(US_STANDARD_1976.at(middle)) >= least {
            true => low = middle,
            false => high = middle,
        }
    }
    Some(low)
}

/// The climb of Chapter 1: Mach numbers and altitudes in kilometers.
fn climb() -> Vec<(f64, f64)> {
    const LOG: &str = include_str!("../../../volume-4/code/output/ch01_ascent.txt");
    let rows = LOG.lines().skip(2).map_while(|line| {
        let words: Vec<_> = line.split_whitespace().collect();
        let [_, "s", altitude, "km", mach, ..] = words[..] else {
            return None;
        };
        Some((mach.parse().ok()?, altitude.parse().ok()?))
    });
    rows.collect()
}

pub fn corridor() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("Mach number", [0.0, 9.0], 1.0),
        Axis::linear("altitude, in km", [0.0, 60.0], 10.0),
    );
    let machs = || steps(0.4, 9.0, 344);
    let curve = |least: f64| {
        machs()
            .filter_map(move |mach| {
                let altitude = ceiling(9e3, least, |air| ramjet_thrust(mach, air))?;
                Some((mach, altitude / 1e3))
            })
            .collect::<Vec<_>>()
    };
    let limit: Vec<_> = machs()
        .filter_map(|mach| {
            Some((
                mach,
                ceiling(0.0, 300e3, |air| dynamic_pressure(air, mach))? / 1e3,
            ))
        })
        .collect();
    let below = limit
        .iter()
        .copied()
        .chain([(9.0, 0.0)])
        .map(|(mach, altitude)| plot.at(mach, altitude))
        .collect::<Vec<_>>();
    plot.canvas().fill(below, Color::Motion, 0.12);
    plot.curve(limit, Color::Motion);
    plot.label(
        [5.4, 8.0],
        v(0.0, 0.0),
        "more than 300 kPa: damage",
        (Anchor::Center, Color::Motion),
    );
    for (thrust, color) in [
        (20e3, Color::Faint),
        (50e3, Color::Frame),
        (100e3, Color::Orbit),
    ] {
        plot.curve(curve(thrust), color);
        let at = ceiling(9e3, thrust, |air| ramjet_thrust(6.0, air))
            .unwrap_or_default()
            / 1e3;
        let color = match color {
            Color::Faint => Color::Neutral,
            color => color,
        };
        plot.label(
            [6.0, at],
            v(0.0, 8.0),
            &format!("{:.0} kN", thrust / 1e3),
            (Anchor::Center, color),
        );
    }
    plot.dashed([(7.812, 0.0), (7.812, 60.0)], Color::Neutral);
    plot.label(
        [7.812, 55.0],
        v(-6.0, 0.0),
        "no air gets in",
        (Anchor::Right, Color::Neutral),
    );
    let climb = climb();
    for &(mach, altitude) in &climb {
        plot.dot(mach, altitude, Color::Other);
    }
    plot.curve(climb, Color::Other);
    plot.label(
        [1.0, 8.0],
        v(-6.0, 6.0),
        "the climb",
        (Anchor::Right, Color::Other),
    );
    plot.finish()
}

/// What a hand does at a place of the panel.
#[derive(Clone, Copy, PartialEq)]
enum Use {
    AtOnce,
    WhileHeld,
    Follows,
    Display,
}

impl Use {
    fn of(act: Act) -> Self {
        match act {
            Act::Order(_) => Self::AtOnce,
            Act::Hold(_) | Act::Dim(..) | Act::Repeat(_) | Act::Wish(..) => {
                Self::WhileHeld
            }
            Act::Pull(_) => Self::Follows,
            Act::Press(..) | Act::PressBelow(..) | Act::Page(_) => Self::Display,
        }
    }

    fn look(self) -> (Color, f64) {
        match self {
            Self::AtOnce => (Color::Frame, 0.55),
            Self::WhileHeld => (Color::Orbit, 0.55),
            Self::Follows => (Color::Motion, 0.6),
            Self::Display => (Color::Neutral, 0.6),
        }
    }
}

/// Screens and instruments that only show something. Their corners come from the panel's
/// mesh, `dg_2dpanel0.msh`, and from the files of the instruments.
const SHOWN: [[f64; 4]; 8] = [
    [216.0, 63.0, 504.0, 351.0],
    [778.0, 63.0, 1066.0, 351.0],
    [828.0, 396.0, 1094.0, 562.0],
    [1137.0, 155.0, 1262.0, 290.0],
    [571.0, 252.0, 615.0, 370.0],
    [660.0, 252.0, 704.0, 370.0],
    [565.0, 74.0, 717.0, 226.0],
    [565.0, 397.0, 717.0, 549.0],
];

pub fn panel_areas() -> Canvas {
    let [width, height] = [1280.0, 572.0];
    let scale = 440.0 / width;
    let mut c = Canvas::new(v(0.0, -80.0), v(width, height + 80.0), scale);
    c.fill(rectangle(DVec2::ZERO, v(width, height)), Color::Faint, 0.35);
    let corners = |[left, top, right, bottom]: [f64; 4]| {
        rectangle(v(left, height - bottom), v(right, height - top))
    };
    for shown in SHOWN {
        c.fill(corners(shown), Color::Glass, 0.8);
    }
    let panels = panels(true);
    let touched = panels[0]
        .console
        .elements
        .iter()
        .flat_map(|element| &element.touch);
    for &(area, act) in touched {
        let (color, opacity) = Use::of(act).look();
        let far = area.corner + area.right + area.down;
        // One area is longer than the panel.
        let bottom = far.y.min(height);
        let area = [area.corner.x, area.corner.y, far.x, bottom];
        c.fill(corners(area), color, opacity);
    }
    for (x, (color, opacity), text) in [
        (0.0, Use::AtOnce.look(), "at once"),
        (205.0, Use::WhileHeld.look(), "while held"),
        (445.0, Use::Follows.look(), "follows the hand"),
        (760.0, Use::Display.look(), "display button"),
        (1040.0, (Color::Glass, 0.8), "only shows"),
    ] {
        c.fill(rectangle(v(x, -58.0), v(x + 34.0, -30.0)), color, opacity);
        c.note(v(x + 46.0, -44.0), text, Anchor::Left, Color::Neutral);
    }
    c
}

pub fn atlas() -> Canvas {
    let mut c = Canvas::points(440.0, 228.0);
    heading(&mut c, v(105.0, 216.0), "texture");
    heading(&mut c, v(330.0, 216.0), "on the panel");
    c.panel(v(20.0, 26.0), v(190.0, 202.0), Color::Paper, Color::Neutral);
    c.panel(
        v(230.0, 26.0),
        v(430.0, 202.0),
        Color::Paper,
        Color::Neutral,
    );
    // A tape with numbers, higher than the window that shows a part of it.
    let [bottom, spacing] = [46.0, 20.0];
    let [from, to] = [55.0, 97.0];
    c.fill(rectangle(v(42.0, 34.0), v(82.0, 194.0)), Color::Glass, 1.0);
    c.fill(rectangle(v(270.0, from), v(310.0, to)), Color::Glass, 1.0);
    for i in 0..8 {
        let y = bottom + spacing * f64::from(i);
        let shown = (from + 5.0..to - 5.0).contains(&y);
        for x in [Some(62.0), shown.then_some(290.0)].into_iter().flatten() {
            c.text(
                v(x, y),
                &(10 * i).to_string(),
                Text {
                    color: Color::Phosphor,
                    font: Font::Mono,
                    size: 10.0,
                    ..Text::default()
                },
            );
        }
    }
    for y in [from, to] {
        c.line(v(38.0, y), v(86.0, y), Color::Motion);
        c.dashed(v(86.0, y), v(266.0, y), Color::Motion);
    }
    // The two positions of a switch, and a lamp, dark and lit.
    for (x, up, lamp) in [
        (110.0, true, Color::Faint),
        (150.0, false, Color::Amber),
        (350.0, false, Color::Amber),
    ] {
        switch(&mut c, v(x, 150.0), up);
        c.panel(v(x, 116.0), v(x + 26.0, 136.0), lamp, Color::Neutral);
    }
    for y in [126.0, 170.0] {
        c.dashed(v(178.0, y), v(348.0, y), Color::Orbit);
    }
    c.note(
        v(220.0, 9.0),
        "The corners on the panel stay; their texture coordinates move.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// A toggle switch with its lower left corner at `corner`.
fn switch(c: &mut Canvas, corner: DVec2, up: bool) {
    c.panel(corner, corner + v(26.0, 40.0), Color::Faint, Color::Neutral);
    let middle = corner + v(13.0, 20.0);
    let tip = middle + v(0.0, if up { 13.0 } else { -13.0 });
    c.disc(middle, 5.0, Color::Neutral);
    c.stroke([middle, tip], Color::Neutral, 5.0, "");
    c.disc(tip, 4.0, Color::Motion);
}

/// Where the pilot of the Delta-glider has the eye, as height and distance to the front.
const EYE: DVec2 = v(6.782, 1.467);

pub fn pick() -> Canvas {
    let mut c = Canvas::new(v(6.62, 0.86), v(0.92, 0.73), 478.0);
    eye(&mut c, EYE);
    // The row of buttons below an MFD, and the screen above it, from MfdSubsys.cpp.
    let button = [v(7.2238, 1.0745), v(7.218, 1.0587)];
    let screen = [v(7.29, 1.3), v(7.226, 1.0875)];
    let panel = [v(7.33, 1.42), v(7.3, 1.33), v(7.215, 1.04), v(7.16, 0.95)];
    c.stroke(panel, Color::Neutral, 1.4, "");
    c.stroke(screen, Color::Glass, 5.0, "");
    c.stroke(button, Color::Motion, 6.0, "");
    c.note(v(7.315, 1.2), "screen", Anchor::Left, Color::Neutral);
    c.note(
        v(7.245, 1.062),
        "a row of buttons:",
        Anchor::Left,
        Color::Motion,
    );
    c.note(
        v(7.245, 1.033),
        "one area for each",
        Anchor::Left,
        Color::Motion,
    );
    let hit = button[0].midpoint(button[1]);
    c.arrow(EYE, hit, Color::Orbit);
    c.label(
        EYE.lerp(hit, 0.45) + v(-0.025, -0.02),
        "ray",
        Anchor::Right,
        Color::Orbit,
    );
    // The handle of the undocking lever, from cockpit.rs, is nearer than the panel.
    let lever = room(false).console.elements;
    let lever = lever.iter().flat_map(|element| &element.touch);
    let mut lever = lever.filter(|(_, act)| *act == Act::Order(Order::Undock));
    if let Some((area, _)) = lever.next() {
        let place = |down: f64| {
            let place = area.corner + down * area.down;
            v(place.z, place.y)
        };
        c.stroke([place(0.0), place(1.0)], Color::Frame, 6.0, "");
        c.note(
            place(0.5) + v(-0.02, 0.0),
            "a lever: one area",
            Anchor::Right,
            Color::Frame,
        );
    }
    c.note(EYE + v(0.0, 0.055), "eye", Anchor::Center, Color::Neutral);
    c
}

fn eye(c: &mut Canvas, at: DVec2) {
    let size = c.pt(14.0);
    let lid = |sign: f64| {
        [
            at + v(-0.7, 0.0) * size,
            at + v(0.1, 0.62 * sign) * size,
            at + v(1.0, 0.05 * sign) * size,
        ]
    };
    c.stroke(lid(1.0), Color::Neutral, 1.4, "");
    c.stroke(lid(-1.0), Color::Neutral, 1.4, "");
    c.disc(at + v(0.45, 0.0) * size, 0.28 * size, Color::Neutral);
}

/// A lever of the main engines and the area for the hand. The numbers are those of
/// `cockpit.rs`.
pub fn lever() -> Canvas {
    let mut c = Canvas::new(v(6.78, 0.66), v(0.5, 0.36), 860.0);
    let hinge = v(6.9856, 0.72);
    let [near, far] = [v(6.905, 0.918), v(7.11, 0.885)];
    c.stroke([near, far], Color::Frame, 5.0, "");
    c.note(
        far + v(0.012, -0.004),
        "area for the hand",
        Anchor::Left,
        Color::Frame,
    );
    let handle = |value: f64| {
        let shown = if value > 0.0 {
            (1.0 + 2.0 * value) / 3.0
        } else {
            (1.0 + value) / 3.0
        };
        let angle = ((shown - 0.4) * 50.0).to_radians();
        v(angle.sin(), angle.cos())
    };
    let steps = (-10..=10).map(|step| hinge + 0.2 * handle(f64::from(step) / 10.0));
    c.stroke(steps, Color::Orbit, 1.2, "4 3");
    for (value, name, anchor) in [
        (-1.0, "retro engines", Anchor::Right),
        (0.0, "off", Anchor::Center),
        (1.0, "full thrust", Anchor::Left),
    ] {
        let color = if value == 0.0 {
            Color::Motion
        } else {
            Color::Neutral
        };
        let way = handle(value);
        let tip = hinge + 0.23 * way;
        c.stroke([hinge, tip], color, 5.0, "");
        c.disc(tip, 0.009, color);
        let aside = v(0.02 * value, 0.03 - 0.008 * value.abs());
        c.note(tip + aside, name, anchor, color);
    }
    c.disc(hinge, 0.007, Color::Neutral);
    c.note(
        hinge + v(0.02, -0.004),
        "hinge",
        Anchor::Left,
        Color::Neutral,
    );
    c.arrow(v(7.13, 0.70), v(7.25, 0.70), Color::Neutral);
    c.note(
        v(7.19, 0.722),
        "to the nose",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn glass() -> Canvas {
    let mut c = Canvas::new(v(-0.075, -0.205), v(0.9, 0.42), 490.0);
    // Distances from the eye to the glass, and the height of the glass, in meters.
    let [distance, half] = [7.09 - EYE.x, 0.075];
    eye(&mut c, DVec2::ZERO);
    c.stroke(
        [v(distance, -half), v(distance, half)],
        Color::Orbit,
        3.0,
        "",
    );
    c.dimension(
        v(distance + 0.035, -half),
        v(distance + 0.035, half),
        "15 cm",
        Color::Orbit,
    );
    c.dimension(v(0.0, -0.13), v(distance, -0.13), "31 cm", Color::Neutral);
    for sign in [1.0, -1.0] {
        c.dashed(DVec2::ZERO, v(distance, half * sign) * 1.9, Color::Faint);
    }
    c.note(v(0.1, 0.0), "27°", Anchor::Left, Color::Neutral);
    // Two eye positions look along the same direction and see the mark at the same star.
    let direction = unit(0.09);
    for (start, color) in [(v(0.0, 0.0), Color::Motion), (v(0.0, 0.045), Color::Frame)]
    {
        let end = start + direction * 0.72;
        let on_glass = start + direction * (distance / direction.x);
        c.arrow(start, end, color);
        c.dot(on_glass, color);
    }
    c.note(
        v(0.6, 0.155),
        "both rays go to the same star",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(v(distance, 0.108), "glass", Anchor::Center, Color::Orbit);
    c
}

pub fn pods() -> Canvas {
    let mut c = Canvas::points(440.0, 190.0);
    for (i, (angle, name, use_)) in [
        (0.0, "0°", "brake"),
        (FRAC_PI_2, "90°", "hover"),
        (PI, "180°", "push"),
    ]
    .into_iter()
    .enumerate()
    {
        let center = v(75.0 + 145.0 * i as f64, 105.0);
        heading(&mut c, center + v(0.0, 72.0), name);
        // The skeleton with its containers, seen from the left: the nose is on the right.
        c.panel(
            center + v(-58.0, -7.0),
            center + v(50.0, 9.0),
            Color::Faint,
            Color::Neutral,
        );
        for x in [-52.0, -18.0, 14.0] {
            c.panel(
                center + v(x, -16.0),
                center + v(x + 29.0, 12.0),
                Color::Paper,
                Color::Neutral,
            );
        }
        c.fill(
            [v(50.0, 9.0), v(64.0, 4.0), v(64.0, -4.0), v(50.0, -7.0)]
                .map(|p| center + p),
            Color::Neutral,
            1.0,
        );
        // The original tilts the thrust from backward (0) over upward to forward.
        let thrust = v(-angle.cos(), angle.sin());
        let pod = center + v(0.0, 2.0);
        c.stroke(
            [pod - thrust * 13.0, pod + thrust * 13.0],
            Color::Neutral,
            10.0,
            "",
        );
        c.arrow(pod, pod + thrust * 48.0, Color::Motion);
        c.fill(
            [
                pod - thrust * 13.0 + thrust.perp() * 4.0,
                pod - thrust * 38.0,
                pod - thrust * 13.0 - thrust.perp() * 4.0,
            ],
            Color::Amber,
            0.7,
        );
        c.label(center - v(0.0, 58.0), use_, Anchor::Center, Color::Motion);
    }
    c.note(
        v(220.0, 16.0),
        "one of the two pods; the arrow is its force on the ship",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// The six containers where they hang, and what the hover engines do about them.
pub fn cargo_balance() -> Canvas {
    let ship = shuttle_a();
    let load = container();
    // From the left: the nose is on the right. The drawing is in meters.
    let mut c = Canvas::new(v(-24.0, -11.5), v(48.0, 22.0), 9.0);
    c.panel(v(-13.8, -0.6), v(12.5, 0.6), Color::Faint, Color::Neutral);
    c.fill(
        [v(12.5, 1.6), v(17.0, 1.2), v(18.3, -0.4), v(12.5, -1.6)],
        Color::Neutral,
        1.0,
    );
    let hook = load.attachments[0].place.z;
    // The holds on the left side hide those on the right one.
    let middles: Vec<_> = ship
        .attachments
        .iter()
        .take(3)
        .map(|hold| hold.place.z - hook)
        .collect();
    for &middle in &middles {
        c.panel(
            v(middle - 2.4, -2.0),
            v(middle + 2.4, 2.0),
            Color::Paper,
            Color::Neutral,
        );
    }
    // The masses of the scenario "Shuttle-A Drop", in tonnes.
    let [cargo, whole] = [6.0 * load.empty_mass / 1e3, 194.0];
    let middle = middles.iter().sum::<f64>() / 3.0;
    let center = middle * cargo / whole;
    let place = |engine: usize| ship.thrusters[engine].engine.place.z;
    let [front, back] = [place(2), place(3)];
    let level = (center - back) / (front - center);
    for (x, share) in [(front, level), (back, 1.0)] {
        c.arrow(v(x, -8.5), v(x, -8.5 + 6.5 * share), Color::Motion);
        c.label(
            v(x + 0.7, -6.4),
            &format!("{:.0} %", 100.0 * share),
            Anchor::Left,
            Color::Motion,
        );
    }
    c.arrow(v(center, 0.0), v(center, -6.2), Color::Orbit);
    c.dot(v(center, 0.0), Color::Orbit);
    c.circle(DVec2::ZERO, 0.45, Color::Neutral);
    c.dashed(v(center, 0.0), v(center, 5.2), Color::Orbit);
    c.dashed(v(0.0, 0.5), v(0.0, 7.6), Color::Neutral);
    c.note(
        v(0.6, 7.2),
        "center of the ship",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(
        v(center - 0.5, 4.8),
        "center of ship and cargo",
        Anchor::Right,
        Color::Orbit,
    );
    for x in [front, back] {
        let low = v(center.min(x), -10.0);
        let high = v(center.max(x), -10.0);
        let arm = (x - center).abs();
        c.dimension(low, high, &format!("{arm:.1} m"), Color::Neutral);
    }
    c
}

pub fn lift_with_cargo() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("containers of 20 tonnes", [0.0, 6.0], 1.0),
        Axis::linear("acceleration, in m/s²", [0.0, 30.0], 5.0),
    );
    // From ShuttleA.h: skeleton, main tank and small tank, in kilograms, and newtons.
    let mass = |containers: f64| 13_000.0 + 71_500.0 + 2_700.0 + containers * 20_000.0;
    let [hover, pods] = [1_489_950.0, 770_000.0];
    plot.function(|n| (hover + pods) / mass(n), Color::Motion);
    plot.function(|n| hover / mass(n), Color::Orbit);
    plot.label(
        [1.0, (hover + pods) / mass(1.0)],
        v(6.0, 8.0),
        "hover engines and pods",
        (Anchor::Left, Color::Motion),
    );
    plot.label(
        [1.6, hover / mass(1.6)],
        v(6.0, 8.0),
        "hover engines",
        (Anchor::Left, Color::Orbit),
    );
    for name in ["Earth", "Mars", "Moon"] {
        let body = find(name).expect("a body of the catalogue");
        let gravity = body.mu() / (body.radius * body.radius);
        plot.dashed([(0.0, gravity), (6.0, gravity)], Color::Frame);
        plot.label(
            [0.1, gravity],
            v(0.0, 8.0),
            &format!(
                "gravity on {}",
                if name == "Mars" {
                    name.to_owned()
                } else {
                    format!("the {name}")
                }
            ),
            (Anchor::Left, Color::Frame),
        );
    }
    plot.finish()
}

/// The parts of a Space Shuttle, with the masses of the design, in kilograms.
struct Shuttle {
    orbiter: Design,
    tank: Design,
    booster: Design,
}

impl Shuttle {
    fn new() -> Self {
        Self {
            orbiter: atlantis::orbiter(),
            tank: atlantis::tank(),
            booster: atlantis::booster(),
        }
    }

    fn propellant(part: &Design) -> f64 {
        part.tanks.iter().map(|tank| tank.capacity).sum()
    }

    /// The center of the tank in the axes of the orbiter, as forward (z) and up (y).
    fn tank_center(&self) -> DVec2 {
        let [own, other] = [
            &self.orbiter.ports[atlantis::PORT_BELOW],
            &self.tank.ports[atlantis::PORT_FOR_ORBITER],
        ];
        let place = mated(own, other).origin;
        v(place.z, place.y)
    }

    /// The center of mass without boosters, and the direction in which the main engines
    /// have to push, for a tank that is so full.
    fn balance(&self, full: f64) -> (DVec2, DVec2) {
        let own = self.orbiter.empty_mass + Self::propellant(&self.orbiter);
        let below = self.tank.empty_mass + full * Self::propellant(&self.tank);
        let center = self.tank_center() * below / (own + below);
        (center, (center - self.nozzles()).normalize())
    }

    /// The middle of the three main engines.
    fn nozzles(&self) -> DVec2 {
        let engines = atlantis::ENGINES_OF_THE_STACK;
        let places = engines.map(|engine| self.orbiter.thrusters[engine].engine.place);
        let middle = places.into_iter().sum::<DVec3>() / 3.0;
        v(middle.z, middle.y)
    }
}

/// The flight of Chapter 5 every five seconds: the time, the altitude in kilometers,
/// and what the crew feels, in units of the weight on the ground.
fn launch() -> Vec<[f64; 3]> {
    const LOG: &str = include_str!("../../../volume-4/code/output/ch05_shuttle.txt");
    let rows = LOG.lines().skip_while(|line| !line.starts_with("seconds,"));
    let numbers: Vec<f64> = rows
        .skip(1)
        .flat_map(str::split_whitespace)
        .filter_map(|word| word.parse().ok())
        .collect();
    numbers.as_chunks().0.to_vec()
}

pub fn shuttle_masses() -> Canvas {
    let shuttle = Shuttle::new();
    let propellant = Shuttle::propellant;
    let [boosters, boosters_propellant] =
        [shuttle.booster.empty_mass, propellant(&shuttle.booster)].map(|one| 2.0 * one);
    let [tank, tank_propellant] = [shuttle.tank.empty_mass, propellant(&shuttle.tank)];
    let orbiter = shuttle.orbiter.empty_mass + propellant(&shuttle.orbiter);
    let mut c = Canvas::points(440.0, 172.0);
    let parts = [
        (
            "booster propellant",
            boosters_propellant,
            Color::Motion,
            0.55,
        ),
        ("empty boosters", boosters, Color::Neutral, 0.6),
        ("tank propellant", tank_propellant, Color::Orbit, 0.5),
        ("empty tank", tank, Color::Amber, 0.7),
        ("orbiter", orbiter, Color::Frame, 0.6),
    ];
    let total: f64 = parts.iter().map(|part| part.1).sum();
    let scale = 420.0 / total;
    let mut x = 10.0;
    for (name, mass, color, opacity) in parts {
        let width = mass * scale;
        c.fill(rectangle(v(x, 112.0), v(x + width, 150.0)), color, opacity);
        if width > 120.0 {
            let middle = x + width / 2.0;
            c.note(v(middle, 136.0), name, Anchor::Center, Color::Neutral);
            c.note(
                v(middle, 122.0),
                &format!("{:.0} t", mass / 1e3),
                Anchor::Center,
                Color::Neutral,
            );
        }
        x += width;
    }
    // The small parts have their names below, with a line to them.
    let boosters_end = 10.0 + (boosters_propellant + boosters / 2.0) * scale;
    let orbiter_start = 430.0 - (orbiter / 2.0) * scale;
    let tank_middle = 430.0 - (orbiter + tank / 2.0) * scale;
    for (at, place, anchor, text) in [
        (
            boosters_end,
            v(boosters_end, 88.0),
            Anchor::Center,
            format!("empty boosters: {:.0} t", boosters / 1e3),
        ),
        (
            tank_middle,
            v(tank_middle - 8.0, 66.0),
            Anchor::Right,
            format!("empty tank: {:.0} t", tank / 1e3),
        ),
        (
            orbiter_start,
            v(430.0, 44.0),
            Anchor::Right,
            format!("orbiter with its own propellant: {:.0} t", orbiter / 1e3),
        ),
    ] {
        c.line(v(at, 112.0), v(at, place.y + 8.0), Color::Neutral);
        c.note(place, &text, anchor, Color::Neutral);
    }
    c.dimension(v(10.0, 160.0), v(430.0, 160.0), "", Color::Neutral);
    c.label(
        v(220.0, 16.0),
        &format!("{:.0} tonnes on the launch pad", total / 1e3),
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn shuttle_balance() -> Canvas {
    let shuttle = Shuttle::new();
    let tank_center = shuttle.tank_center();
    let nozzles = shuttle.nozzles();
    let mut c = Canvas::new(v(-25.5, -13.0), v(65.0, 29.0), 6.75);
    // The tank and the orbiter, both seen from the left with their noses to the right.
    let tank = |x: f64| {
        let end = 24.0;
        let half = 4.2;
        match x {
            x if x > 12.0 => half * (1.0 - ((x - 12.0) / (end - 12.0)).powi(2)).sqrt(),
            x if x < -20.0 => {
                half * (1.0 - ((-20.0 - x) / 3.0).powi(2)).max(0.0).sqrt()
            }
            _ => half,
        }
    };
    let outline = |sign: f64| {
        steps(-23.0, 24.0, 120).map(move |x| tank_center + v(x, sign * tank(x)))
    };
    c.area(
        outline(1.0).chain(outline(-1.0).collect::<Vec<_>>().into_iter().rev()),
        Color::Amber,
    );
    ship_side(&mut c, v(2.5, 1.2), 0.0, 235.0, Color::Neutral);
    let (full, _) = shuttle.balance(0.75);
    for (part, color, text, place, lift) in [
        (
            0.75,
            Color::Orbit,
            "center of mass, tank 75% full",
            full + v(1.2, 1.2),
            0.7,
        ),
        (
            0.0,
            Color::Motion,
            "with an empty tank",
            v(13.0, -2.6),
            -0.9,
        ),
    ] {
        let (center, thrust) = shuttle.balance(part);
        c.dashed(nozzles, center + thrust * 9.0, color);
        c.dot(center, color);
        let tail = nozzles - thrust * 9.0;
        c.arrow(tail, nozzles, color);
        c.note(place, text, Anchor::Left, color);
        c.note(
            tail + v(-0.4, lift),
            &format!("{:.0}°", -thrust.to_angle().to_degrees()),
            Anchor::Right,
            color,
        );
    }
    c.dashed(nozzles - v(6.0, 0.0), nozzles, Color::Faint);
    c
}

pub fn shuttle_ascent() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("seconds after liftoff", [0.0, 500.0], 100.0),
        Axis::linear("altitude, in km", [0.0, 150.0], 30.0),
    );
    let path = launch();
    let color = (Anchor::Left, Color::Neutral);
    for (time, height, text) in [
        (126.0, 12.0, "the boosters leave"),
        (345.0, 60.0, "it turns around"),
    ] {
        plot.dashed([(time, 0.0), (time, 150.0)], Color::Faint);
        plot.label([time, height], v(4.0, 0.0), text, color);
    }
    plot.curve(path.iter().map(|&[time, km, _]| (time, km)), Color::Orbit);
    if let Some(&[time, km, _]) = path.last() {
        plot.dot(time, km, Color::Orbit);
        let color = (Anchor::Right, Color::Neutral);
        plot.label([time, km], v(-6.0, 4.0), "the tank is still there", color);
    }
    plot.finish()
}

pub fn shuttle_acceleration() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("seconds after liftoff", [0.0, 500.0], 100.0),
        Axis::linear("felt acceleration, in units of 𝑔", [0.0, 3.5], 0.5),
    );
    let path = launch();
    plot.dashed([(0.0, 1.0), (500.0, 1.0)], Color::Faint);
    plot.curve(
        path.iter().map(|&[time, _, felt]| (time, felt)),
        Color::Motion,
    );
    let at = |time: f64| {
        let row = path.iter().find(|[now, ..]| *now >= time);
        row.map_or(0.0, |[_, _, felt]| *felt)
    };
    for (time, shift, text, anchor) in [
        (50.0, v(2.0, -14.0), "throttled", Anchor::Center),
        (105.0, v(6.0, 6.0), "the boosters burn out", Anchor::Left),
        (300.0, v(-6.0, 8.0), "the tank empties", Anchor::Right),
        (450.0, v(-10.0, 9.0), "the limit", Anchor::Right),
    ] {
        plot.label([time, at(time)], shift, text, (anchor, Color::Neutral));
    }
    plot.finish()
}

/// The joints of the arm for these states, and the end of its hand, in the axes of the
/// orbiter as forward (z) and up (y).
fn arm(joints: [f64; 6]) -> Vec<DVec2> {
    let ship = atlantis::orbiter();
    let animations = &ship.animations;
    let mut states: Vec<_> = animations.list.iter().map(|one| one.start).collect();
    for (joint, state) in atlantis::ARM.into_iter().zip(joints) {
        states[joint] = state;
    }
    let changes = animations.changes(&states);
    let seen = |place: DVec3| v(place.z, place.y);
    let parts = animations.parts.iter();
    let hinges = parts.filter(|part| atlantis::ARM.contains(&part.animation));
    let hinges = hinges.filter_map(|part| match part.motion {
        Motion::Turn { hinge, .. } => Some(match part.parent {
            Some(parent) => changes[parent].transform_point3(hinge),
            None => hinge,
        }),
        _ => None,
    });
    let hand = ship.attachments[atlantis::HAND].moved(&changes).place;
    hinges.chain([hand]).map(seen).collect()
}

/// The arm in the bay, and with its hand at the handle of a satellite.
pub fn shuttle_arm() -> Canvas {
    const LOG: &str = include_str!("../../../volume-4/code/output/ch05_arm.txt");
    let mut c = Canvas::new(v(-13.5, -4.0), v(29.0, 13.8), 12.0);
    let row = LOG
        .lines()
        .find_map(|line| line.trim().strip_prefix("joints "));
    let words = row.into_iter().flat_map(str::split_whitespace);
    let found: Vec<f64> = words.filter_map(|word| word.parse().ok()).collect();
    // The floor and the ends of the bay.
    c.line(v(-12.0, -2.2), v(11.0, -2.2), Color::Neutral);
    c.line(v(-12.0, -2.2), v(-12.0, 1.4), Color::Neutral);
    c.line(v(11.0, -2.2), v(11.0, 1.4), Color::Neutral);
    c.note(v(-11.6, -3.2), "payload bay", Anchor::Left, Color::Neutral);
    c.note(v(14.4, -3.2), "to the nose", Anchor::Right, Color::Neutral);
    // The satellite, five meters long, with its handle.
    c.fill(rectangle(v(-2.4, -1.6), v(2.4, 0.7)), Color::Orbit, 0.35);
    c.line(v(0.1, 0.7), v(0.1, 0.9), Color::Orbit);
    c.note(v(0.0, -0.9), "satellite", Anchor::Center, Color::Neutral);
    let folded = [0.5, 0.0, 0.0, 0.5, 0.5, 0.5];
    let found = <[f64; 6]>::try_from(found).unwrap_or(folded);
    for (joints, color) in [(folded, Color::Faint), (found, Color::Motion)] {
        let points = arm(joints);
        c.curve(points.iter().copied(), color);
        for point in points {
            c.dot(point, color);
        }
    }
    let points = arm(found);
    for (point, shift, text, anchor) in [
        (points[0], v(0.4, 0.5), "shoulder", Anchor::Left),
        (points[2], v(0.0, 0.7), "elbow", Anchor::Center),
        (points[3], v(-0.6, 0.0), "wrist", Anchor::Right),
        (points[6], v(0.6, 0.5), "hand", Anchor::Left),
    ] {
        c.note(point + shift, text, anchor, Color::Neutral);
    }
    c
}
