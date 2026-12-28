//! Chapter 12: wings, speed and the approach.

use std::f64::consts::FRAC_PI_2;

use orbiter_core::glam::DVec2;

use super::{glider, lines, sans, title};
use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, v};
use crate::plot::{Axis, Plot};
use crate::shapes::ship_side;

/// Lift coefficients of the Delta-glider's wing: angle of attack in degrees, coefficient.
const LIFT: [(f64, f64); 9] = [
    (-180.0, 0.0),
    (-60.0, 0.0),
    (-30.0, -0.4),
    (-2.0, 0.0),
    (15.0, 0.7),
    (20.0, 1.0),
    (25.0, 0.8),
    (60.0, 0.0),
    (180.0, 0.0),
];

/// The table with straight lines between its rows, as the original reads it.
fn lift(angle: f64) -> f64 {
    LIFT.windows(2)
        .find(|pair| (pair[0].0..=pair[1].0).contains(&angle))
        .map_or(0.0, |pair| {
            let [(a, low), (b, high)] = [pair[0], pair[1]];
            low + (high - low) * (angle - a) / (b - a)
        })
}

/// A symmetric wing section 12 % thick, from the formula of the NACA four-digit series.
fn section(chord: f64) -> impl Iterator<Item = DVec2> {
    let half = |x: f64| {
        0.6 * (0.2969 * x.sqrt() - 0.126 * x - 0.3516 * x * x + 0.2843 * x.powi(3)
            - 0.1036 * x.powi(4))
    };
    let upper = steps(1.0, 0.0, 50).map(move |x| v(0.35 - x, half(x)) * chord);
    let lower = steps(0.0, 1.0, 50).map(move |x| v(0.35 - x, -half(x)) * chord);
    upper.chain(lower)
}

/// Lift and drag on a wing, and the angle between the wing and the air.
pub fn wing_forces() -> Canvas {
    let mut c = Canvas::points(440.0, 250.0);
    let at = v(216.0, 104.0);
    let attack = 0.21;
    let turn = DVec2::from_angle(attack);
    for y in [-62.0, -36.0, 36.0, 62.0] {
        let from = at + v(212.0, y);
        c.arrow(from, from - v(58.0, 0.0), Color::Faint);
    }
    c.arrow(at + v(212.0, 0.0), at + v(130.0, 0.0), Color::Neutral);
    c.fill(
        section(200.0).map(|p| at + turn.rotate(p)),
        Color::Ground,
        0.8,
    );
    c.dashed(at - turn * 150.0, at + turn * 116.0, Color::Neutral);
    c.dashed(at, at + v(130.0, 0.0), Color::Faint);
    c.arc(at, 98.0, [0.0, attack], Color::Other);
    c.note(at + v(104.0, 11.0), "α", Anchor::Left, Color::Other);
    c.arrow(at, at + v(0.0, 112.0), Color::Frame);
    c.arrow(at, at + v(-52.0, 0.0), Color::Red);
    let total = v(-52.0, 112.0);
    c.arrow(at, at + total, Color::Motion);
    c.dashed(at + v(0.0, 112.0), at + total, Color::Faint);
    c.dashed(at + v(-52.0, 0.0), at + total, Color::Faint);
    c.note(
        at + v(8.0, 104.0),
        "lift: across the airflow",
        Anchor::Left,
        Color::Frame,
    );
    c.note(
        at + v(-58.0, 8.0),
        "drag: with the airflow",
        Anchor::Right,
        Color::Red,
    );
    c.note(
        at + v(-60.0, 118.0),
        "what the wing does",
        Anchor::Right,
        Color::Motion,
    );
    c.note(v(434.0, 114.0), "the air", Anchor::Right, Color::Neutral);
    c.note(
        v(220.0, 14.0),
        "α is the angle of attack, between the wing and the air that meets it.",
        Anchor::Center,
        Color::Other,
    );
    c
}

/// The table of the wing, with the stall.
pub fn lift_curve() -> Canvas {
    let mut plot = Plot::sized(
        Axis::linear("angle of attack in degrees", [-40.0, 70.0], 10.0),
        Axis::linear("lift coefficient", [-0.6, 1.2], 0.2),
        v(440.0, 280.0),
    );
    let stall = [(20.0, -0.6), (60.0, -0.6), (60.0, 1.2), (20.0, 1.2)];
    let area = stall.map(|(x, y)| plot.at(x, y));
    plot.canvas().fill(area, Color::Red, 0.08);
    plot.dashed([(-40.0, 0.0), (70.0, 0.0)], Color::Neutral);
    plot.function(lift, Color::Orbit);
    for (angle, value) in LIFT {
        if (-40.0..=70.0).contains(&angle) {
            plot.dot(angle, value, Color::Orbit);
        }
    }
    let style = |color| (Anchor::Left, color);
    plot.label(
        [20.0, 1.0],
        v(10.0, 9.0),
        "most lift: 20°",
        style(Color::Orbit),
    );
    plot.label(
        [39.0, 0.62],
        v(0.0, 6.0),
        "stall: more angle,",
        style(Color::Red),
    );
    plot.label([39.0, 0.62], v(0.0, -8.0), "less lift", style(Color::Red));
    let end = (Anchor::Right, Color::Neutral);
    plot.label([-2.0, 0.0], v(-8.0, 12.0), "no lift at −2°", end);
    plot.finish()
}

/// Density of the standard atmosphere up to 32 km, in kg/m³.
fn density(altitude: f64) -> f64 {
    const GAS: f64 = 287.053;
    const GRAVITY: f64 = 9.806_65;
    // Base altitude, temperature there and its change per meter.
    const LAYERS: [(f64, f64, f64); 3] = [
        (0.0, 288.15, -0.0065),
        (11e3, 216.65, 0.0),
        (20e3, 216.65, 0.001),
    ];
    let mut pressure = 101_325.0;
    let mut temperature = 288.15;
    for (i, (base, start, slope)) in LAYERS.into_iter().enumerate() {
        let next = LAYERS.get(i + 1).map_or(f64::INFINITY, |layer| layer.0);
        let height = altitude.min(next) - base;
        if height < 0.0 {
            break;
        }
        temperature = start + slope * height;
        pressure *= match slope {
            0.0 => (-GRAVITY * height / (GAS * start)).exp(),
            slope => (temperature / start).powf(-GRAVITY / (GAS * slope)),
        };
    }
    pressure / (GAS * temperature)
}

/// The speed at which the wings carry a full Delta-glider.
pub fn speed_and_height() -> Canvas {
    let speed = |altitude: f64, angle: f64| {
        (2.0 * 22e3 * 9.81 / (density(altitude) * 90.0 * lift(angle))).sqrt()
    };
    let mut plot = Plot::sized(
        Axis::linear("speed in m/s", [0.0, 800.0], 100.0),
        Axis::linear("altitude in km", [0.0, 30.0], 5.0),
        v(440.0, 290.0),
    );
    let cases = [
        (20.0, Color::Red, "20°"),
        (10.0, Color::Orbit, "10°"),
        (5.0, Color::Frame, "5°"),
    ];
    for (angle, color, name) in cases {
        let points = steps(0.0, 30e3, 120).map(|h| (speed(h, angle), h / 1e3));
        plot.curve(
            points.filter(|(s, _)| *s <= 800.0).collect::<Vec<_>>(),
            color,
        );
        let height = 25.5;
        let at = [speed(height * 1e3, angle), height];
        plot.label(at, v(9.0, -6.0), name, (Anchor::Left, color));
    }
    plot.finish()
}

/// The surfaces that steer the Delta-glider in air, and what they do.
pub fn surfaces() -> Canvas {
    const SCALE: f64 = 10.4;
    let mut c = Canvas::points(440.0, 286.0);
    let at = v(118.0, 166.0);
    let place = |x: f64, z: f64| at + v(x, z) * SCALE;
    glider::above(&mut c, at, FRAC_PI_2, SCALE, Color::Faint);
    for side in [-1.0, 1.0] {
        let flap = rectangle(place(4.24 * side, -7.05), place(8.3 * side, -5.95));
        c.fill(flap, Color::Orbit, 0.85);
        let rudder = rectangle(place(8.45 * side, -7.07), place(8.86 * side, -6.01));
        c.fill(rudder, Color::Motion, 1.0);
    }
    c.arrow(place(0.0, 11.4), place(0.0, 7.6), Color::Neutral);
    c.note(place(1.2, 10.9), "the air", Anchor::Left, Color::Neutral);
    c.line(place(-6.3, -6.6), v(52.0, 58.0), Color::Orbit);
    c.note(v(52.0, 50.0), "flaps", Anchor::Center, Color::Orbit);
    c.line(place(8.65, -6.6), v(210.0, 58.0), Color::Motion);
    c.note(v(210.0, 50.0), "rudders", Anchor::Center, Color::Motion);
    lines(
        &mut c,
        v(8.0, 28.0),
        &["The flaps do three jobs at once: elevator, ailerons, airbrake."],
        Anchor::Left,
        Color::Neutral,
    );
    // Small views from behind and from the side for each job.
    let rows: [(&str, &str, [f64; 2]); 3] = [
        ("elevator: both the same way", "nose up or down", [1.0, 1.0]),
        ("ailerons: one up, one down", "roll", [-1.0, 1.0]),
        ("airbrake: they split open", "slower", [0.0, 0.0]),
    ];
    for ((name, effect, ups), row) in rows.into_iter().zip((0..).map(f64::from)) {
        let y = 232.0 - row * 60.0;
        let middle = v(298.0, y);
        glider::behind(&mut c, middle, 0.0, 4.6, Color::Faint);
        for (side, up) in [-1.0, 1.0].into_iter().zip(ups) {
            let edge = [4.24, 8.3].map(|x| middle + v(x * side, -0.4) * 4.6);
            let ways: &[f64] = if up == 0.0 { &[1.0, -1.0] } else { &[up] };
            for way in ways {
                let open = edge.map(|p| p + v(0.0, 7.0 * way));
                c.fill([edge[0], edge[1], open[1], open[0]], Color::Orbit, 0.85);
            }
        }
        c.note(v(256.0, y + 28.0), name, Anchor::Left, Color::Orbit);
        c.note(v(346.0, y), effect, Anchor::Left, Color::Neutral);
    }
    c.note(
        v(256.0, 68.0),
        "rudders: nose to the left or right",
        Anchor::Left,
        Color::Motion,
    );
    c
}

/// The Shuttle's way to the runway: steep, then flat. True to scale except for the ships.
pub fn approach() -> Canvas {
    let mut c = Canvas::points(440.0, 208.0);
    let scale = 430.0 / 13_500.0;
    let place = |x: f64, y: f64| v(5.0 + (x + 8.4e3) * scale, 48.0 + y * scale);
    let (steep, flat) = (f64::to_radians(20.0).tan(), f64::to_radians(1.5).tan());
    let outer = |x: f64| steep * (-2000.0 - x);
    let inner = |x: f64| flat * (670.0 - x);
    // Where the two lines cross.
    let bend = (-2000.0 * steep - 670.0 * flat) / (steep - flat);
    c.fill(rectangle(v(0.0, 40.0), v(440.0, 48.0)), Color::Ground, 0.35);
    c.fill(
        rectangle(place(0.0, -150.0), place(4572.0, 0.0)),
        Color::Neutral,
        1.0,
    );
    c.stroke(
        [place(-8.3e3, outer(-8.3e3)), place(bend, outer(bend))],
        Color::Orbit,
        1.8,
        "",
    );
    c.dashed(place(bend, outer(bend)), place(-2000.0, 0.0), Color::Orbit);
    c.stroke(
        [place(bend, inner(bend)), place(670.0, 0.0)],
        Color::Motion,
        2.2,
        "",
    );
    c.dot(place(-2000.0, 0.0), Color::Orbit);
    c.dot(place(670.0, 0.0), Color::Motion);
    ship_side(
        &mut c,
        place(-6.2e3, outer(-6.2e3) + 60.0),
        -0.35,
        44.0,
        Color::Neutral,
    );
    ship_side(&mut c, place(-0.7e3, 230.0), 0.09, 34.0, Color::Neutral);
    c.note(
        place(-5.6e3, 2000.0),
        "20°: steep, engines off, airbrakes",
        Anchor::Left,
        Color::Orbit,
    );
    c.note(
        place(-1.5e3, 640.0),
        "flare, then 1.5° to the ground",
        Anchor::Left,
        Color::Motion,
    );
    c.note(
        place(-2000.0, -700.0),
        "PAPI lights",
        Anchor::Center,
        Color::Orbit,
    );
    c.note(place(670.0, -700.0), "VASI", Anchor::Center, Color::Motion);
    c.note(
        place(3000.0, -700.0),
        "runway, 4.6 km",
        Anchor::Center,
        Color::Neutral,
    );
    c.dimension(
        place(-6.2e3, 0.0),
        place(-6.2e3, outer(-6.2e3)),
        "1.5 km",
        Color::Neutral,
    );
    title(&mut c, v(236.0, 194.0), "The way of the Space Shuttle");
    c.dimension(
        place(-2000.0, -1180.0),
        place(0.0, -1180.0),
        "",
        Color::Neutral,
    );
    c.note(place(200.0, -1180.0), "2 km", Anchor::Left, Color::Neutral);
    c
}

/// What the lights at the runway look like on, above and below the right way.
pub fn lights() -> Canvas {
    let mut c = Canvas::points(440.0, 210.0);
    title(&mut c, v(6.0, 198.0), "PAPI, far away: 20°");
    let rows = [
        "too high",
        "a little high",
        "right",
        "a little low",
        "too low",
    ];
    for (name, i) in rows.into_iter().zip(0u32..) {
        let low = v(4.0 + 88.0 * f64::from(i), 144.0);
        c.panel(low, low + v(80.0, 34.0), Color::Glass, Color::Neutral);
        for light in 0..4 {
            let color = if light < 4 - i {
                Color::Paper
            } else {
                Color::Red
            };
            c.disc(low + v(13.0 + 18.0 * f64::from(light), 17.0), 7.0, color);
        }
        let ink = if i == 2 { Color::Frame } else { Color::Neutral };
        c.note(low + v(40.0, -10.0), name, Anchor::Center, ink);
    }
    title(&mut c, v(6.0, 108.0), "VASI, just before the runway: 1.5°");
    for (name, i) in ["too high", "right", "too low"].into_iter().zip(0u32..) {
        let low = v(4.0 + 148.0 * f64::from(i), 40.0);
        c.panel(low, low + v(136.0, 50.0), Color::Glass, Color::Neutral);
        c.fill(
            rectangle(low + v(22.0, 21.0), low + v(114.0, 29.0)),
            Color::Red,
            1.0,
        );
        let y = 25.0 + 14.0 * (f64::from(i) - 1.0);
        for x in [54.0, 68.0, 82.0] {
            c.disc(low + v(x, y), 5.0, Color::Paper);
        }
        let ink = if i == 1 { Color::Frame } else { Color::Neutral };
        c.note(low + v(68.0, -10.0), name, Anchor::Center, ink);
    }
    let text = "The white lights stand in front of the red bar and higher.";
    sans(
        &mut c,
        v(220.0, 10.0),
        text,
        9.6,
        Anchor::Center,
        Color::Neutral,
    );
    c
}
