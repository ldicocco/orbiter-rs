//! What the pilot looks at: the head-up display and the displays (Chapters 9 to 11
//! and 14).

use std::f64::consts::{PI, TAU};

use orbiter_core::bodies::find;
use orbiter_core::glam::{DMat3, DQuat, DVec2, DVec3};

use super::model::turned;
use crate::canvas::{
    Anchor, Canvas, Color, Font, Text, rectangle, ring, steps, unit, v,
};
use crate::instruments::{SCREEN, mfd, reading};
use crate::orbit::Ellipse;
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, ship_side};

/// A number as the instruments write it: four digits and a prefix.
fn four_digits(value: f64) -> String {
    let (scaled, prefix) = match value.abs() {
        size if size < 1e3 => (value, ""),
        size if size < 1e6 => (value / 1e3, "k"),
        size if size < 1e9 => (value / 1e6, "M"),
        _ => (value / 1e9, "G"),
    };
    let decimals = match scaled.abs() {
        size if size < 10.0 && !prefix.is_empty() => 3,
        size if size < 100.0 => 2,
        _ => 1,
    };
    format!("{scaled:.decimals$}{prefix}")
}

pub fn pinhole() -> Canvas {
    let mut c = Canvas::new(v(-0.7, -1.4), v(9.6, 4.6), 46.0);
    let eye = DVec2::ZERO;
    let glass = 3.0;
    let object = v(8.0, 2.4);
    c.line(v(glass, -1.0), v(glass, 2.0), Color::Neutral);
    c.arrow(eye, v(8.6, 0.0), Color::Frame);
    c.dashed(eye, object, Color::Motion);
    let mark = object * (glass / object.x);
    c.dot(mark, Color::Motion);
    c.line(v(glass, 0.0), mark, Color::Motion);
    ship_side(&mut c, object, 0.3, 36.0, Color::Orbit);
    c.dashed(v(object.x, 0.0), object, Color::Neutral);
    c.dot(eye, Color::Neutral);
    c.note(v(0.0, -0.3), "eye", Anchor::Center, Color::Neutral);
    c.note(v(glass, 2.25), "glass", Anchor::Center, Color::Neutral);
    c.label(v(8.55, -0.35), "𝑧", Anchor::Center, Color::Frame);
    c.dimension(v(0.0, -0.75), v(glass, -0.75), "𝑓", Color::Neutral);
    c.label(
        v(5.2, -0.4),
        "component 𝑑_{z}",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(
        v(object.x + 0.12, 1.2),
        "𝑑_{y}",
        Anchor::Left,
        Color::Neutral,
    );
    c.label(
        v(glass + 0.15, 0.36),
        "𝑦 = 𝑓 𝑑_{y}/𝑑_{z}",
        Anchor::Left,
        Color::Motion,
    );
    c
}

/// Text on the glass of a head-up display.
fn glass_text(c: &mut Canvas, at: DVec2, text: &str, anchor: Anchor, color: Color) {
    let style = Text {
        anchor,
        color,
        font: Font::Mono,
        size: 11.0,
        ..Text::default()
    };
    c.text(at, text, style);
}

/// A window with a picture of the world on it.
struct Window {
    /// The ship's axes, seen from the outside.
    attitude: DQuat,
    center: DVec2,
    /// The distance of the eye from the glass, in points.
    focus: f64,
}

impl Window {
    /// The place of a direction on the glass, if it is in front of the eye.
    fn place(&self, direction: DVec3) -> Option<DVec2> {
        let seen = self.attitude.inverse() * direction;
        (seen.z > 0.0).then(|| self.center + v(seen.x, seen.y) * self.focus / seen.z)
    }
}

const HUD: DVec2 = v(440.0, 300.0);

pub fn orbit_hud() -> Canvas {
    let mut c = Canvas::points(HUD.x, HUD.y).with_background(Color::Glass);
    let earth = find("Earth").expect("a body");
    let radius = earth.radius + 400e3;
    // The scene: prograde is z, away from the planet is y, and x is antinormal.
    let [heading, pitch, bank] = [-7.0, 6.0, 9.0].map(f64::to_radians);
    let attitude =
        turned(DVec3::Y, heading) * turned(DVec3::X, pitch) * turned(DVec3::Z, -bank);
    let window = Window {
        attitude,
        center: HUD / 2.0,
        focus: 150.0 / f64::to_radians(25.0).tan(),
    };
    let color = Color::Phosphor;
    // The original's ladder: equal steps of tan 10° along the ship's vertical, tilted by
    // the bank angle, and not a true projection.
    let step = window.focus * f64::to_radians(10.0).tan();
    let (sin, cos) = bank.sin_cos();
    let along = v(cos, -sin);
    let up = v(sin, cos);
    for bar in -1i32..=2 {
        let degrees = bar * 10;
        let at = window.center
            + up * (f64::from(degrees) - pitch.to_degrees()) / 10.0 * step;
        if !(45.0..HUD.y - 62.0).contains(&at.y) {
            continue;
        }
        for side in [-1.0, 1.0] {
            let from = at + along * side * 42.0;
            let to = at + along * side * 92.0;
            c.line(from, to, color);
            if degrees != 0 {
                c.line(to, to - up * f64::from(degrees.signum()) * 7.0, color);
            }
            let number = degrees.to_string();
            glass_text(
                &mut c,
                to + along * side * 16.0,
                &number,
                Anchor::Center,
                color,
            );
        }
    }
    // Prograde: a circle with a cross.
    if let Some(at) = window.place(DVec3::Z) {
        c.stroke(ring(at, 8.0), color, 1.4, "");
        c.line(at - v(8.0, 0.0), at + v(8.0, 0.0), color);
        c.line(at - v(0.0, 8.0), at + v(0.0, 8.0), color);
    }
    // The ship's own axis.
    for side in [-1.0, 1.0] {
        c.line(
            window.center + v(side * 5.0, 0.0),
            window.center + v(side * 14.0, 0.0),
            color,
        );
    }
    let boxes = [
        (36.0, "OS", four_digits(earth.circular_speed(400e3))),
        (348.0, "RAD", four_digits(radius)),
    ];
    for (x, name, value) in boxes {
        c.stroke(
            rectangle(v(x, 246.0), v(x + 56.0, 262.0))
                .into_iter()
                .chain([v(x, 246.0)]),
            color,
            1.2,
            "",
        );
        glass_text(&mut c, v(x + 28.0, 254.0), &value, Anchor::Center, color);
        let (at, anchor) = if name == "OS" {
            (v(x - 4.0, 254.0), Anchor::Right)
        } else {
            (v(x + 60.0, 254.0), Anchor::Left)
        };
        glass_text(&mut c, at, name, anchor, color);
    }
    glass_text(&mut c, v(12.0, 285.0), "ORBIT [Earth]", Anchor::Left, color);
    c
}

pub fn docking_hud() -> Canvas {
    let mut c = Canvas::points(HUD.x, HUD.y).with_background(Color::Glass);
    // The port looks along -z; the ship is 420 m in front of it, too far left and low.
    let port = DVec3::new(38.0, 16.0, 420.0);
    let window = Window {
        attitude: turned(DVec3::Y, f64::to_radians(-5.0)),
        center: HUD / 2.0 + v(0.0, -10.0),
        focus: 150.0 / f64::to_radians(20.0).tan(),
    };
    let color = Color::Phosphor;
    // Ten gates, 14 m wide and 10 m high, every 50 m; the bar on top shows the way up.
    for gate in 1..=10 {
        let middle = port - DVec3::Z * 50.0 * f64::from(gate);
        let corners = [(7.0, 5.0), (-7.0, 5.0), (-7.0, -5.0), (7.0, -5.0)]
            .map(|(x, y)| window.place(middle + DVec3::new(x, y, 0.0)));
        if let [Some(a), Some(b), Some(d), Some(e)] = corners {
            c.stroke([a, b, d, e, a], color, 1.1, "");
        }
        let bar = [7.0, -7.0].map(|x| window.place(middle + DVec3::new(x, 6.0, 0.0)));
        if let [Some(a), Some(b)] = bar {
            c.line(a, b, color);
        }
    }
    let velocity = DVec3::new(-0.09, -0.07, 1.0);
    if let Some(at) = window.place(velocity) {
        c.stroke(ring(at, 8.0), color, 1.4, "");
        c.line(at - v(8.0, 0.0), at + v(8.0, 0.0), color);
        c.line(at - v(0.0, 8.0), at + v(0.0, 8.0), color);
        glass_text(&mut c, at + v(0.0, 16.0), "V[ISS]", Anchor::Center, color);
        glass_text(&mut c, at - v(0.0, 16.0), "2.31", Anchor::Center, color);
    }
    let station = port + DVec3::new(-26.0, 14.0, 30.0);
    if let Some(at) = window.place(station) {
        let half = v(8.0, 8.0);
        let mut square = rectangle(at - half, at + half).to_vec();
        square.push(at - half);
        c.stroke(square, color, 1.4, "");
        glass_text(&mut c, at + v(0.0, 17.0), "ISS", Anchor::Center, color);
        let distance = four_digits(station.length());
        glass_text(&mut c, at - v(14.0, 0.0), &distance, Anchor::Right, color);
    }
    let title = "DOCK [IDS ISS]   NAV1 137.40MHz";
    glass_text(&mut c, v(12.0, 285.0), title, Anchor::Left, color);
    c
}

pub fn pixels() -> Canvas {
    let mut c = Canvas::new(v(-0.5, -1.2), v(43.0, 12.6), 10.4);
    let slope = 0.37;
    for (shift, title) in [(0.0, "like GDI: on or off"), (22.0, "by covered area")] {
        for (x, y) in (0..20).flat_map(|x| (0..10).map(move |y| (x, y))) {
            let [x, y] = [x, y].map(f64::from);
            // The part of the pixel under a line 1.2 pixels wide, from 8 × 8 samples.
            let samples = (0..64).filter(|i| {
                let [sx, sy] = [i % 8, i / 8].map(|n| (f64::from(n) + 0.5) / 8.0);
                let distance =
                    (y + sy - 1.2 - slope * (x + sx)) / f64::hypot(1.0, slope);
                distance.abs() < 0.6 && (1.0..19.0).contains(&(x + sx))
            });
            let covered = f64::from(u32::try_from(samples.count()).unwrap_or(0)) / 64.0;
            let nearest = ((1.2 + slope * (x + 0.5)).floor() - y).abs() < 0.5;
            let shade = if shift > 0.0 {
                covered
            } else if nearest && (1.0..19.0).contains(&(x + 0.5)) {
                1.0
            } else {
                0.0
            };
            let low = v(shift + x, y);
            let pixel = rectangle(low, low + v(1.0, 1.0));
            c.fill(pixel, Color::Glass, 1.0);
            if shade > 0.0 {
                c.fill(pixel, Color::Phosphor, shade);
            }
            // The gap between the pixels, over the outlines.
            c.stroke(pixel.into_iter().chain([low]), Color::Paper, 1.2, "");
        }
        heading(&mut c, v(shift + 10.0, 10.7), title);
    }
    c
}

pub fn refresh() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("time warp", [-1, 5]),
        Axis::log("pictures per real second", [-1, 2]),
    );
    // Every half second of simulated time, but at most ten times per real second.
    plot.function(|warp| (2.0 * warp).min(10.0), Color::Orbit);
    plot.function(|warp| (4.0 * warp).min(10.0), Color::Frame);
    plot.dashed([(0.1, 60.0), (1e5, 60.0)], Color::Neutral);
    let left = |color| (Anchor::Left, color);
    plot.label(
        [1.0, 60.0],
        v(4.0, -10.0),
        "the simulation: every frame",
        left(Color::Neutral),
    );
    plot.label(
        [1.2, 2.4],
        v(8.0, -4.0),
        "most displays",
        left(Color::Orbit),
    );
    plot.label(
        [0.11, 5.0],
        DVec2::ZERO,
        "Surface and HSI",
        left(Color::Frame),
    );
    plot.label(
        [100.0, 10.0],
        v(0.0, -11.0),
        "never more than 10 per second",
        left(Color::Orbit),
    );
    plot.finish()
}

/// Lines of text on an MFD, from the top, 11.4 points apart.
fn column(
    c: &mut Canvas,
    corner: DVec2,
    x: f64,
    first: f64,
    lines: &[String],
    color: Color,
) {
    for (line, row) in lines.iter().zip((0..).map(f64::from)) {
        let at = corner + v(x, SCREEN - 11.4 * (first + row));
        reading(c, at, line, color);
    }
}

/// The lines of the Orbit MFD for an orbit around the Earth.
fn element_list(
    title: &str,
    orbit: Ellipse,
    anomaly: f64,
    angles: [f64; 3],
) -> Vec<String> {
    let earth = find("Earth").expect("a body");
    let mu = earth.mu();
    let radius = orbit.radius(anomaly);
    let period = TAU * (orbit.a.powi(3) / mu).sqrt();
    let eccentric = 2.0
        * ((1.0 - orbit.e).sqrt() * (anomaly / 2.0).sin())
            .atan2((1.0 + orbit.e).sqrt() * (anomaly / 2.0).cos());
    let mean = (eccentric - orbit.e * eccentric.sin()).rem_euclid(TAU);
    let since = mean / TAU * period;
    let speed = (mu * (2.0 / radius - 1.0 / orbit.a)).sqrt();
    let [inclination, node, argument] = angles;
    let degrees = |angle: f64| format!("{:7.2}°", angle.rem_euclid(360.0));
    let half = (period / 2.0 - since).rem_euclid(period);
    [
        title.to_owned(),
        format!("SMa {}", four_digits(orbit.a)),
        format!("SMi {}", four_digits(orbit.b())),
        format!("PeR {}", four_digits(orbit.a * (1.0 - orbit.e))),
        format!("ApR {}", four_digits(orbit.a * (1.0 + orbit.e))),
        format!("Rad {}", four_digits(radius)),
        format!("Ecc {:.4}", orbit.e),
        format!("T   {}", four_digits(period)),
        format!("PeT {}", four_digits(period - since)),
        format!("ApT {}", four_digits(half)),
        format!("Vel {}", four_digits(speed)),
        format!("Inc{}", degrees(inclination)),
        format!("LAN{}", degrees(node)),
        format!("LPe{}", degrees(node + argument)),
        format!("AgP{}", degrees(argument)),
        format!("TrA{}", degrees(anomaly.to_degrees())),
        format!("TrL{}", degrees(node + argument + anomaly.to_degrees())),
        format!("MnA{}", degrees(mean.to_degrees())),
        format!("MnL{}", degrees(node + argument + mean.to_degrees())),
    ]
    .to_vec()
}

pub fn orbit_mfd() -> Canvas {
    let mut c = Canvas::points(440.0, 292.0);
    let corner = v(92.0, 26.0);
    mfd(
        &mut c,
        corner,
        ["REF", "AR", "TGT", "NT", "MOD", "FRM"],
        ["PRJ", "DST", "HUD", "", "", ""],
    );
    let earth = find("Earth").expect("a body").radius;
    // The ship climbs to the station's orbit in the same plane.
    let own = Ellipse::between(earth + 220e3, earth + 408e3);
    let target = Ellipse::between(earth + 406e3, earth + 414e3);
    let [place, target_place] = [2.35, 2.75f64];
    let scale = SCREEN * 0.45 / (earth + 414e3);
    let center = corner + v(SCREEN, SCREEN) / 2.0;
    let turn = |p: DVec2, by: f64| center + unit(by).rotate(p) * scale;
    c.stroke(ring(center, earth * scale), Color::Ground, 1.0, "");
    for (orbit, by, anomaly, color) in [
        (target, 0.9, target_place, Color::Amber),
        (own, 0.6, place, Color::Phosphor),
    ] {
        c.stroke(orbit.points().map(|p| turn(p, by)), color, 1.2, "");
        c.stroke([center, turn(orbit.at_true(anomaly), by)], color, 1.2, "");
        let [low, high] = [0.0, PI].map(|angle| turn(orbit.at_true(angle), by));
        c.disc(low, 3.0, color);
        c.stroke(ring(high, 3.0), color, 1.2, "");
        // The nodes: a filled and an empty square, joined by a line.
        let [up, down] = [-0.7, PI - 0.7].map(|angle| turn(orbit.at_true(angle), by));
        c.stroke([up, down], color, 0.7, "2 3");
        c.fill(rectangle(up - v(2.5, 2.5), up + v(2.5, 2.5)), color, 1.0);
        c.fill(
            rectangle(down - v(2.5, 2.5), down + v(2.5, 2.5)),
            Color::Glass,
            1.0,
        );
        c.fill(
            rectangle(down - v(2.5, 2.5), down + v(2.5, 2.5)),
            color,
            0.1,
        );
    }
    let argument = 0.7f64.to_degrees();
    let list = element_list("--OSC.EL.--", own, place, [51.62, 126.0, argument]);
    column(&mut c, corner, 4.0, 1.9, &list, Color::Phosphor);
    let list = element_list(
        "----ISS----",
        target,
        target_place,
        [51.62, 126.0, argument + 17.2],
    );
    column(&mut c, corner, SCREEN - 74.0, 1.9, &list, Color::Amber);
    let line = |c: &mut Canvas, x: f64, row: f64, text: &str, color: Color| {
        reading(c, corner + v(x, SCREEN - 11.4 * row), text, color);
    };
    line(&mut c, 4.0, 0.8, "Orbit: Earth", Color::Paper);
    line(&mut c, 118.0, 0.8, "Frm EQU Prj SHP", Color::Faint);
    line(&mut c, 108.0, 21.6, "G 1.00", Color::Phosphor);
    c
}

pub fn gravity_shares() -> Canvas {
    let [sun, earth, moon] =
        ["Sun", "Earth", "Moon"].map(|name| find(name).expect("a body"));
    let distance = moon.orbit.expect("an orbit").semi_major_axis;
    let year = earth.orbit.expect("an orbit").semi_major_axis;
    let mut plot = Plot::new(
        Axis::linear("distance from the Earth, 1000 km", [0.0, 450.0], 50.0),
        Axis::linear("share of the attraction", [0.0, 1.0], 0.2),
    );
    // As the original does it: the strengths are added without their directions.
    let share = |thousands: f64| {
        let from_earth = (thousands * 1e6).max(earth.radius);
        let from_moon = (from_earth - distance).abs().max(moon.radius);
        let pulls = [
            earth.mu() / from_earth.powi(2),
            moon.mu() / from_moon.powi(2),
            sun.mu() / year.powi(2),
        ];
        let sum: f64 = pulls.iter().sum();
        pulls.map(|pull| pull / sum)
    };
    for (which, color, name, at) in [
        (0, Color::Orbit, "Earth", [20.0, 0.83]),
        (1, Color::Neutral, "Moon", [404.0, 0.86]),
        (2, Color::Sun, "Sun", [190.0, 0.27]),
    ] {
        plot.curve(steps(6.4, 450.0, 1200).map(|x| (x, share(x)[which])), color);
        plot.label(at, DVec2::ZERO, name, (Anchor::Left, color));
    }
    plot.finish()
}

pub fn planes_on_a_screen() -> Canvas {
    let mut c = Canvas::points(440.0, 206.0);
    let earth = find("Earth").expect("a body").radius;
    let own = Ellipse::between(earth + 300e3, earth + 6000e3);
    let other = Ellipse::between(earth + 5000e3, earth + 5200e3);
    let tilt = |angle: f64| {
        let rotation = DMat3::from_rotation_x(angle);
        move |p: DVec2| rotation * DVec3::new(p.x, p.y, 0.0)
    };
    let scale = 74.0 / (earth + 6000e3);
    // Seen from above the equator, and from above the ship's own orbit.
    for (x, title, view) in [
        (110.0, "Prj FRM: onto the equator", 0.0f64),
        (330.0, "Prj SHP: onto the ship's orbit", -1.05),
    ] {
        let center = v(x, 92.0);
        c.panel(
            center - v(92.0, 84.0),
            center + v(92.0, 84.0),
            Color::Glass,
            Color::Glass,
        );
        c.stroke(ring(center, earth * scale), Color::Ground, 1.0, "");
        for (orbit, inclination, color) in
            [(other, 0.1, Color::Amber), (own, 1.05, Color::Phosphor)]
        {
            let place = tilt(inclination + view);
            let flat = |p: DVec2| {
                let p = place(p);
                center + v(p.x, p.y) * scale
            };
            c.stroke(orbit.points().map(flat), color, 1.3, "");
            c.disc(flat(orbit.at_true(0.0)), 3.0, color);
            c.stroke([center, flat(orbit.at_true(1.9))], color, 1.2, "");
        }
        heading(&mut c, v(x, 191.0), title);
    }
    c
}

pub fn docking_mfd() -> Canvas {
    let mut c = Canvas::points(440.0, 292.0);
    let corner = v(92.0, 26.0);
    mfd(
        &mut c,
        corner,
        ["DCK", "NAV", "VIS", "TGT", "SCL", "HUD"],
        [""; 6],
    );
    let at = |x: f64, y: f64| corner + v(x, SCREEN - y);
    let middle = at(85.0, 147.0);
    let size = 79.0;
    // The state: distances in meters, speeds in m/s, angles in degrees.
    let [away, up, distance] = [2.4, -1.1, 61.6f64];
    let [vx, vy, closing] = [-0.05, 0.03, 0.42f64];
    let [yaw, pitch, bank] = [-3.1, 1.2, 6.0f64];
    for part in 1..=4 {
        let radius = size * f64::from(part) / 4.0;
        c.stroke(ring(middle, radius), Color::Neutral, 0.9, "");
    }
    for axis in [v(size, 0.0), v(0.0, size)] {
        c.stroke([middle - axis, middle + axis], Color::Neutral, 0.9, "");
    }
    let logarithmic =
        |value: f64, low: f64| ((value.log10() - low) / 4.0).clamp(0.0, 1.0);
    // The cone of 5 degrees around the approach path, and the cross that marks the path.
    let cone = 0.0875 * distance + 0.3;
    let offset = v(away, up);
    let inside = offset.length() < cone;
    let color = if inside { Color::Phosphor } else { Color::Red };
    c.stroke(ring(middle, size * logarithmic(cone, -1.0)), color, 1.3, "");
    let cross = middle + offset.normalize() * size * logarithmic(offset.length(), -1.0);
    for axis in [v(size / 2.0, 0.0), v(0.0, size / 2.0)] {
        c.stroke([cross - axis, cross + axis], color, 1.3, "");
    }
    // Sideways speed: an arrow from the center.
    let drift = v(vx, vy);
    let tip = middle + drift.normalize() * size * logarithmic(drift.length(), -2.0);
    c.arrow(middle, tip, Color::Amber);
    // Attitude: an X, white when it is better than 2.5 degrees.
    let good = f64::hypot(yaw, pitch) < 2.5;
    let color = if good { Color::Paper } else { Color::Red };
    let aim = middle + v(-yaw, pitch) / 20.0 * size;
    let arm = size / 2.83;
    c.stroke([aim - v(arm, arm), aim + v(arm, arm)], color, 1.3, "");
    c.stroke([aim - v(arm, -arm), aim + v(arm, -arm)], color, 1.3, "");
    // Bank: an arrowhead on the rim.
    let color = if bank.abs() < 2.5 {
        Color::Paper
    } else {
        Color::Red
    };
    let rim = |angle: f64, radius: f64| middle + v(angle.sin(), angle.cos()) * radius;
    let angle = -bank.to_radians();
    c.fill(
        [
            rim(angle, size),
            rim(angle - 0.07, size - 11.0),
            rim(angle + 0.07, size - 11.0),
        ],
        color,
        1.0,
    );
    for (x, name, value, unit, low, color) in [
        (177.0, "DST", distance, "", -1.0, Color::Phosphor),
        (222.0, "CVEL", closing, "", -2.0, Color::Amber),
    ] {
        let (foot, height) = (at(x, 226.0), 128.0);
        let filled = height * logarithmic(value, low);
        c.fill(rectangle(foot, foot + v(11.0, filled)), color, 1.0);
        let mut frame = rectangle(foot, foot + v(11.0, height)).to_vec();
        frame.push(foot);
        c.stroke(frame, Color::Neutral, 1.0, "");
        let small = Text {
            anchor: Anchor::Right,
            color,
            font: Font::Mono,
            size: 8.5,
            ..Text::default()
        };
        for mark in 0..=4 {
            let y = height * f64::from(mark) / 4.0;
            let label = format!("{}", f64::from(mark) + low);
            c.text(foot + v(-4.0, y), &label, small);
        }
        let shown = format!("{}{unit}", four_digits(value));
        for (text, y) in [(name, 74.0), (shown.as_str(), 86.0)] {
            glass_text(&mut c, at(x + 5.0, y), text, Anchor::Center, color);
        }
    }
    let text = |c: &mut Canvas, x: f64, y: f64, text: &str, color: Color| {
        reading(c, at(x, y), text, color);
    };
    text(&mut c, 4.0, 9.0, "APPR/DOCK", Color::Paper);
    text(&mut c, 80.0, 9.0, "IDS", Color::Amber);
    text(&mut c, 158.0, 9.0, "NAV1 137.40MHz", Color::Phosphor);
    text(&mut c, 4.0, 21.0, "IDS D-01 ISS", Color::Phosphor);
    for (row, [first, second]) in [
        (
            34.0,
            [format!("hD {away:.2}"), format!("vD {:.2}", f64::abs(up))],
        ),
        (
            46.0,
            [format!("hV {:.3}", f64::abs(vx)), format!("vV {vy:.3}")],
        ),
    ] {
        text(&mut c, 4.0, row, &first, Color::Phosphor);
        text(&mut c, 80.0, row, &second, Color::Phosphor);
    }
    let angles = [("Y", yaw), ("P", pitch), ("B", bank)];
    for ((name, value), x) in angles.into_iter().zip([4.0, 80.0, 156.0]) {
        let line = format!("{name}  {:.1}", value.abs());
        text(&mut c, x, 247.0, &line, Color::Phosphor);
    }
    c
}
