//! Chapters 9 and 11: engines, thrusters and autopilots.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use orbiter_core::glam::{DVec2, DVec3};

use super::{flame, glider, key, lines, sans, title};
use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, steps, unit, v};
use crate::orbit::{Ellipse, Projection};
use crate::plot::{Axis, Plot};
use crate::shapes::{planet, ship, ship_side};

/// The engines of the Delta-glider at their real places; flames are as long as their
/// thrust is strong.
pub fn engines() -> Canvas {
    const SCALE: f64 = 9.6;
    let mut c = Canvas::points(440.0, 292.0);
    let flames = |c: &mut Canvas, from: DVec2, along: DVec2, kilonewtons: f64| {
        flame(c, from, along * kilonewtons * 0.24, 7.0);
    };
    // From above: x to the right, z up.
    let above = v(104.0, 146.0);
    let top = |x: f64, z: f64| above + v(x, z) * SCALE;
    for side in [-1.0, 1.0] {
        flames(&mut c, top(side, -7.7), v(0.0, -1.0), 160.0);
        flames(&mut c, top(side * 3.0, 5.6), v(0.0, 1.0), 34.0);
    }
    glider::above(&mut c, above, FRAC_PI_2, SCALE, Color::Faint);
    for (x, z) in [(1.0, -7.7), (-1.0, -7.7), (3.0, 5.6), (-3.0, 5.6)] {
        c.dot(top(x, z), Color::Motion);
    }
    for (x, z) in [(0.0, 3.0), (3.0, -4.55), (-3.0, -4.55)] {
        c.circle(top(x, z), 4.0, Color::Orbit);
    }
    title(&mut c, v(8.0, 280.0), "from above");
    c.note(top(4.0, 6.6), "retro engines", Anchor::Left, Color::Motion);
    c.note(top(2.2, -9.6), "main engines", Anchor::Left, Color::Motion);
    // From the side: z to the right, y up.
    let beside = v(322.0, 156.0);
    let side = |z: f64, y: f64| beside + v(z, y) * SCALE;
    flames(&mut c, side(3.0, -0.6), v(0.0, -1.0), 110.0);
    flames(&mut c, side(-4.55, -0.6), v(0.0, -1.0), 2.0 * 36.0);
    flames(&mut c, side(-7.7, 0.0), v(-1.0, 0.0), 160.0);
    glider::beside(&mut c, beside, 0.0, SCALE, Color::Faint);
    for (z, y) in [(3.0, -0.6), (-4.55, -0.6)] {
        c.dot(side(z, y), Color::Orbit);
    }
    c.dot(side(-7.7, 0.0), Color::Motion);
    title(&mut c, v(234.0, 280.0), "from the side");
    c.note(
        side(-1.0, -6.0),
        "hover engines",
        Anchor::Center,
        Color::Orbit,
    );
    c.arrow(side(-0.8, 1.6), side(-0.8, 6.0), Color::Orbit);
    c.note(
        side(-0.2, 5.0),
        "they carry the ship",
        Anchor::Left,
        Color::Orbit,
    );
    lines(
        &mut c,
        v(234.0, 52.0),
        &[
            "main 2 × 160 kN,  retro 2 × 34 kN,",
            "hover 110 kN + 2 × 36 kN",
        ],
        Anchor::Left,
        Color::Neutral,
    );
    c
}

/// The level of the main and retro engines while keys are pressed.
pub fn throttle() -> Canvas {
    let level = |t: f64| match t {
        t if t < 1.0 => 0.0,
        t if t < 4.0 => (t - 1.0) * 20.0,
        t if (7.0..8.5).contains(&t) => 100.0,
        t if t < 11.0 => 60.0,
        // First the main engines close, then the retro engines open.
        t if t < 15.5 => 60.0 - (t - 11.0) * 20.0,
        t if t < 18.0 => -30.0,
        _ => 0.0,
    };
    let mut plot = Plot::sized(
        Axis::linear("time in seconds", [0.0, 20.0], 2.0),
        Axis::linear("engines, % (below 0: retro)", [-60.0, 140.0], 20.0),
        v(440.0, 290.0),
    );
    plot.dashed([(0.0, 0.0), (20.0, 0.0)], Color::Neutral);
    let points: Vec<_> = steps(0.0, 20.0, 800).map(|t| (t, level(t))).collect();
    plot.curve(points, Color::Motion);
    let presses = [
        (1.0, 4.0, "Ctrl + Num +"),
        (7.0, 8.5, "Num +"),
        (11.0, 15.5, "Ctrl + Num −"),
        (17.9, 18.3, "Num *"),
    ];
    for (from, to, name) in presses {
        let (low, high) = (plot.at(from, 118.0), plot.at(to, 126.0));
        let c = plot.canvas();
        c.fill(rectangle(low, high), Color::Orbit, 0.5);
        sans(
            c,
            low.midpoint(high) + v(0.0, 14.0),
            name,
            9.5,
            Anchor::Center,
            Color::Orbit,
        );
    }
    let text = (Anchor::Center, Color::Neutral);
    plot.label([5.5, 60.0], v(0.0, 9.0), "it stays", text);
    plot.label([16.8, -30.0], v(0.0, -10.0), "retro engines", text);
    plot.finish()
}

/// The force of a small thruster on the ship, and its flame on the other side.
fn push(c: &mut Canvas, at: DVec2, along: DVec2, color: Color) {
    flame(c, at, -along * 15.0, 6.0);
    c.arrow(at, at + along * 28.0, color);
}

/// The heading of a column, with its key and the effect.
fn column(
    c: &mut Canvas,
    x: f64,
    name: &str,
    button: &str,
    effect: &str,
    color: Color,
) {
    let style = Text {
        font: Font::Sans,
        size: 12.5,
        bold: true,
        ..Text::default()
    };
    c.text(v(x, 200.0), name, style);
    key(c, v(x - 30.0, 20.0), v(38.0, 20.0), button, color);
    c.note(v(x - 6.0, 20.0), effect, Anchor::Left, Color::Neutral);
}

/// How pairs of thrusters turn the ship; each has its real place.
pub fn rotation() -> Canvas {
    const SCALE: f64 = 6.2;
    let mut c = Canvas::points(440.0, 210.0);
    let blue = Color::Orbit;
    let [pitch, yaw, bank] = [v(72.0, 112.0), v(226.0, 106.0), v(368.0, 112.0)];
    glider::beside(&mut c, pitch, 0.0, SCALE, Color::Faint);
    push(&mut c, pitch + v(8.0 * SCALE, 0.0), v(0.0, 1.0), blue);
    push(&mut c, pitch + v(-8.0 * SCALE, 0.0), v(0.0, -1.0), blue);
    c.turn(pitch, 24.0, [0.4, 2.4], Color::Frame);
    glider::above(&mut c, yaw, FRAC_PI_2, SCALE, Color::Faint);
    push(&mut c, yaw + v(0.0, 6.0 * SCALE), v(-1.0, 0.0), blue);
    push(&mut c, yaw + v(0.0, -6.0 * SCALE), v(1.0, 0.0), blue);
    c.turn(yaw, 18.0, [0.6, 2.8], Color::Frame);
    glider::behind(&mut c, bank, 0.0, SCALE, Color::Faint);
    push(&mut c, bank + v(-6.0 * SCALE, 0.0), v(0.0, -1.0), blue);
    push(&mut c, bank + v(6.0 * SCALE, 0.0), v(0.0, 1.0), blue);
    c.turn(bank, 26.0, [0.6, 2.6], Color::Frame);
    for (x, view) in [
        (72.0, "from the side"),
        (226.0, "from above"),
        (368.0, "from behind"),
    ] {
        c.note(v(x, 185.0), view, Anchor::Center, Color::Neutral);
    }
    column(&mut c, 72.0, "pitch", "Num 2", "nose up", blue);
    column(&mut c, 226.0, "yaw", "Num 1", "nose left", blue);
    column(&mut c, 368.0, "bank", "Num 4", "roll left", blue);
    c
}

/// The same thrusters in the other mode: they move the ship without turning it.
pub fn translation() -> Canvas {
    const SCALE: f64 = 6.2;
    let mut c = Canvas::points(440.0, 210.0);
    let green = Color::Frame;
    let [up, left, forward] = [v(72.0, 106.0), v(226.0, 106.0), v(368.0, 106.0)];
    glider::beside(&mut c, up, 0.0, SCALE, Color::Faint);
    push(&mut c, up + v(8.0 * SCALE, 0.0), v(0.0, 1.0), green);
    push(&mut c, up + v(-8.0 * SCALE, 0.0), v(0.0, 1.0), green);
    glider::above(&mut c, left, FRAC_PI_2, SCALE, Color::Faint);
    push(&mut c, left + v(0.0, 6.0 * SCALE), v(-1.0, 0.0), green);
    push(&mut c, left + v(0.0, -6.0 * SCALE), v(-1.0, 0.0), green);
    glider::above(&mut c, forward, FRAC_PI_2, SCALE, Color::Faint);
    let tail = forward + v(0.0, -7.0 * SCALE);
    flame(&mut c, tail, v(0.0, -20.0), 8.0);
    c.arrow(tail, forward + v(0.0, 5.0 * SCALE), green);
    column(&mut c, 72.0, "up", "Num 2", "down: Num 8", green);
    column(&mut c, 226.0, "left", "Num 1", "right: Num 3", green);
    column(&mut c, 368.0, "forward", "Num 6", "back: Num 9", green);
    c
}

/// The Delta-glider with full tanks: 11,000 kg empty, 12,900 and 600 kg of fuel.
pub const FULL_GLIDER: f64 = 24.5e3;

/// The speed of a turn after a short press, and how the autopilot ends it.
pub fn coasting() -> Canvas {
    // Two thrusters of 2.5 kN, 8 m from the middle, against the ship's inertia.
    let gain = (2.0 * 2.5e3 * 8.0 / (FULL_GLIDER * 15.5)).to_degrees();
    let rate = |t: f64| match t {
        t if t < 1.0 => 0.0,
        t if t < 2.0 => gain * (t - 1.0),
        t if t < 11.0 => gain,
        t if t < 12.0 => gain * (12.0 - t),
        _ => 0.0,
    };
    let mut plot = Plot::sized(
        Axis::linear("time in seconds", [0.0, 14.0], 2.0),
        Axis::linear("turning, degrees per second", [0.0, 14.0], 2.0),
        v(440.0, 280.0),
    );
    let points: Vec<_> = steps(0.0, 14.0, 560).map(|t| (t, rate(t))).collect();
    plot.curve(points, Color::Orbit);
    let turned =
        |time: f64| steps(0.0, time, 400).map(rate).sum::<f64>() * time / 401.0;
    for t in [0.95, 2.6, 4.6, 6.6, 8.6, 10.6, 12.8] {
        let at = plot.at(t, 10.6);
        let heading = turned(t).to_radians();
        ship_side(plot.canvas(), at, heading, 42.0, Color::Neutral);
    }
    let text = |color| (Anchor::Left, color);
    plot.label(
        [1.75, 3.0],
        v(5.0, 0.0),
        "Num 2 for one second",
        text(Color::Motion),
    );
    plot.label(
        [4.6, gain],
        v(0.0, 9.0),
        "nobody presses anything",
        text(Color::Orbit),
    );
    let end = (Anchor::Right, Color::Motion);
    plot.label([11.4, 3.0], v(-4.0, 0.0), "Num 5: stop turning", end);
    plot.finish()
}

/// The directions that the autopilots know, at a ship on a tilted orbit.
pub fn directions() -> Canvas {
    let mut c = Canvas::points(440.0, 300.0);
    let view = Projection {
        azimuth: 0.0,
        elevation: 0.55,
    };
    let center = v(168.0, 152.0);
    let place = |p: DVec3| center + view.place(p) * 118.0;
    let orbit = |a: f64| DVec3::new(a.cos(), a.sin(), 0.0);
    planet(&mut c, center, 62.0, 2.4);
    let (behind, before): (Vec<_>, Vec<_>) =
        steps(0.0, TAU, 180).map(orbit).partition(|p| p.x < 0.0);
    let near = |p: &DVec3| p.y;
    let mut before = before;
    before.sort_by(|a, b| near(a).total_cmp(&near(b)));
    let hidden = |p: &DVec3| (place(*p) - center).length() < 62.0;
    c.stroke(before.iter().map(|p| place(*p)), Color::Orbit, 1.8, "");
    for side in [1.0, -1.0] {
        let arc = behind.iter().filter(|p| !hidden(p) && p.y * side > 0.0);
        let mut arc: Vec<_> = arc.copied().collect();
        arc.sort_by(|a, b| near(a).total_cmp(&near(b)));
        c.stroke(arc.iter().map(|p| place(*p)), Color::Orbit, 1.8, "");
    }
    let angle = 1.0;
    let here = orbit(angle);
    let along = DVec3::new(-angle.sin(), angle.cos(), 0.0);
    let north = DVec3::Z;
    let at = place(here);
    let arrows = [
        (along * 0.95, "prograde", "[", Color::Motion, v(8.0, 16.0)),
        (
            along * -0.95,
            "retrograde",
            "]",
            Color::Motion,
            v(-4.0, -17.0),
        ),
        (north * 0.95, "normal", ";", Color::Frame, v(30.0, 6.0)),
        (
            north * -0.95,
            "antinormal",
            "'",
            Color::Frame,
            v(26.0, -14.0),
        ),
    ];
    for (arrow, name, button, color, shift) in arrows {
        let tip = place(here + arrow);
        c.arrow(at, tip, color);
        sans(&mut c, tip + shift, name, 11.5, Anchor::Center, color);
        key(
            &mut c,
            tip + shift + v(44.0, 0.0),
            v(18.0, 18.0),
            button,
            color,
        );
    }
    c.dot(at, Color::Neutral);
    c.note(
        v(8.0, 288.0),
        "The orbit is the blue line; the ship",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(
        v(8.0, 274.0),
        "flies along it, counterclockwise.",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

/// A ship left alone keeps its nose on a star; the autopilot follows the path.
pub fn around_the_orbit() -> Canvas {
    let mut c = Canvas::points(440.0, 236.0);
    let orbit = Ellipse::between(66.0, 88.0);
    let cases = [(112.0, "no autopilot", false), (332.0, "prograde", true)];
    for (x, name, holds) in cases {
        let center = v(x, 112.0);
        planet(&mut c, center, 40.0, 0.7);
        c.stroke(orbit.points().map(|p| center + p), Color::Faint, 1.4, "");
        let first = orbit.heading(0.0).to_angle();
        for i in 0..8 {
            // Equal times lie between the ships.
            let mean = TAU * f64::from(i) / 8.0;
            let at = orbit.at_mean(mean);
            let heading = match holds {
                true => orbit.heading(at.to_angle()).to_angle(),
                false => first,
            };
            let color = if holds { Color::Motion } else { Color::Orbit };
            ship(&mut c, center + at, heading, 26.0, color);
        }
        title(&mut c, v(x - 104.0, 226.0), name);
    }
    c.note(
        v(112.0, 8.0),
        "the nose points to the same star",
        Anchor::Center,
        Color::Orbit,
    );
    c.note(
        v(332.0, 8.0),
        "the nose follows the path",
        Anchor::Center,
        Color::Motion,
    );
    c
}

/// What the autopilot for the horizon levels, and what it leaves alone.
pub fn level() -> Canvas {
    let mut c = Canvas::points(440.0, 176.0);
    let columns = [
        (74.0, "bank", "from behind"),
        (222.0, "pitch", "from the side"),
        (368.0, "heading", "from above"),
    ];
    for (x, name, view) in columns {
        title(&mut c, v(x - 60.0, 164.0), name);
        c.note(v(x + 62.0, 164.0), view, Anchor::Right, Color::Neutral);
    }
    for (x, y) in [(74.0, 112.0), (74.0, 48.0), (222.0, 112.0), (222.0, 48.0)] {
        c.dashed(v(x - 60.0, y), v(x + 60.0, y), Color::Frame);
    }
    glider::behind(&mut c, v(74.0, 112.0), 0.4, 4.7, Color::Faint);
    glider::behind(&mut c, v(74.0, 48.0), 0.0, 4.7, Color::Orbit);
    glider::beside(&mut c, v(216.0, 112.0), 0.35, 4.7, Color::Faint);
    glider::beside(&mut c, v(216.0, 48.0), 0.0, 4.7, Color::Orbit);
    for x in [74.0, 222.0] {
        c.arrow(v(x + 56.0, 98.0), v(x + 56.0, 60.0), Color::Motion);
    }
    let center = v(368.0, 86.0);
    c.circle(center, 46.0, Color::Faint);
    for (i, name) in ["N", "E", "S", "W"].into_iter().enumerate() {
        let toward = unit(FRAC_PI_2 - i as f64 * FRAC_PI_2);
        c.note(center + toward * 54.0, name, Anchor::Center, Color::Neutral);
    }
    glider::above(&mut c, center, FRAC_PI_2 - 0.9, 3.6, Color::Orbit);
    c.note(
        v(148.0, 12.0),
        "above: before, below: after",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        v(368.0, 12.0),
        "stays as it is",
        Anchor::Center,
        Color::Orbit,
    );
    c
}

/// Hold altitude measures from the mean radius, not from the ground.
pub fn hold_altitude() -> Canvas {
    let mut c = Canvas::points(440.0, 214.0);
    let mean = 44.0;
    let height = 104.0;
    let ground = |x: f64| {
        let peak = |center: f64, width: f64, top: f64| {
            top * (-((x - center) / width).powi(2)).exp()
        };
        mean - 6.0
            + peak(232.0, 34.0, 62.0)
            + peak(282.0, 20.0, 36.0)
            + peak(404.0, 46.0, 128.0)
            + 2.0 * (x / 7.0).sin()
    };
    let surface = steps(0.0, 440.0, 220).map(|x| v(x, ground(x)));
    c.fill(
        surface.chain([v(440.0, 6.0), v(0.0, 6.0)]),
        Color::Ground,
        0.85,
    );
    c.dashed(v(0.0, mean), v(440.0, mean), Color::Frame);
    let y = mean + height;
    c.stroke([v(56.0, y), v(384.0, y)], Color::Orbit, 1.6, "5 4");
    c.dimension(v(150.0, mean), v(150.0, y), "held", Color::Orbit);
    c.dimension(v(232.0, ground(232.0)), v(232.0, y), "", Color::Motion);
    c.note(v(238.0, 126.0), "less than", Anchor::Left, Color::Motion);
    c.note(v(238.0, 112.0), "you think", Anchor::Left, Color::Motion);
    for x in [72.0, 330.0] {
        ship_side(&mut c, v(x, y), 0.0, 58.0, Color::Neutral);
        for dx in [10.0, -14.0] {
            flame(&mut c, v(x + dx, y - 4.0), v(0.0, -18.0), 6.0);
        }
    }
    let radius = "the planet's mean radius (sea level on Earth)";
    c.note(v(8.0, 24.0), radius, Anchor::Left, Color::Neutral);
    lines(
        &mut c,
        v(8.0, 200.0),
        &["the hover engines hold the height above the mean radius"],
        Anchor::Left,
        Color::Orbit,
    );
    let danger = v(384.0, y);
    for slope in [PI / 4.0, 3.0 * PI / 4.0] {
        c.stroke(
            [danger - unit(slope) * 8.0, danger + unit(slope) * 8.0],
            Color::Red,
            2.4,
            "",
        );
    }
    c
}
