//! Chapters 6 and 7: cameras and cockpits.

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::glam::DVec2;

use super::{camera, key, lines, mono, sans, title};
use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, steps, unit, v};
use crate::shapes::{ship, ship_side, sun};

/// The same turning ship, seen by the three cameras that follow it.
pub fn tracking() -> Canvas {
    let mut c = Canvas::points(440.0, 326.0);
    let modes: [(&str, &[&str], bool); 3] = [
        ("target-relative", &["turns with the ship"], true),
        (
            "absolute direction",
            &["keeps its direction,", "rolls with the ship"],
            false,
        ),
        (
            "global frame",
            &["keeps its direction,", "steady like the stars"],
            false,
        ),
    ];
    for ((name, notes, follows), column) in modes.into_iter().zip((0..).map(f64::from))
    {
        let x = 112.0 + column * 128.0;
        title(&mut c, v(x - 46.0, 314.0), name);
        for (moment, y) in [270.0, 188.0, 106.0].into_iter().enumerate() {
            let at = v(x, y);
            let heading = FRAC_PI_2 - moment as f64 * 0.8;
            let from = if follows { heading + PI } else { -FRAC_PI_2 };
            let eye = at + unit(from) * 36.0;
            c.dashed(eye, at, Color::Faint);
            c.fill(
                [
                    eye,
                    at + unit(from + 1.2) * 20.0,
                    at + unit(from - 1.2) * 20.0,
                ],
                Color::Orbit,
                0.12,
            );
            ship(&mut c, at, heading, 34.0, Color::Neutral);
            camera(&mut c, eye, from + PI, Color::Orbit);
        }
        lines(&mut c, v(x, 42.0), notes, Anchor::Center, Color::Orbit);
    }
    for (name, y) in [("first", 270.0), ("then", 188.0), ("later", 106.0)] {
        c.note(v(8.0, y), name, Anchor::Left, Color::Neutral);
    }
    c.note(
        v(220.0, 7.0),
        "The ship turns to the right; you look at it from above.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// The two modes that keep a second object in line.
pub fn two_objects() -> Canvas {
    let mut c = Canvas::points(440.0, 210.0);
    let rows = [
        (158.0, "target from Sun", "the sunlit side, always", 1.0),
        (58.0, "target to Sun", "the Sun behind the ship", -1.0),
    ];
    for (y, name, note, side) in rows {
        let (star, target) = (v(46.0, y), v(262.0, y));
        c.dashed(star, v(400.0, y), Color::Faint);
        sun(&mut c, star, 15.0);
        ship_side(&mut c, target, 0.25, 62.0, Color::Neutral);
        let eye = target - v(78.0 * side, 0.0);
        let toward = if side > 0.0 { 0.0 } else { PI };
        c.fill(
            [eye, target + v(0.0, 28.0), target - v(0.0, 28.0)],
            Color::Orbit,
            0.12,
        );
        camera(&mut c, eye, toward, Color::Orbit);
        title(&mut c, v(8.0, y + 42.0), name);
        c.note(v(432.0, y + 42.0), note, Anchor::Right, Color::Orbit);
    }
    c
}

/// The observer on the ground, free and locked.
pub fn ground() -> Canvas {
    let mut c = Canvas::points(440.0, 214.0);
    let hill = |x: f64| 30.0 + 9.0 * (x / 23.0).sin() + 5.0 * (x / 9.0 + 1.0).sin();
    for (left, name, locked) in
        [(6.0, "free", false), (226.0, "locked on the target", true)]
    {
        let right = left + 208.0;
        let surface: Vec<_> = steps(0.0, 208.0, 80)
            .map(|x| v(left + x, hill(x)))
            .collect();
        let bottom = [v(right, 8.0), v(left, 8.0)];
        c.fill(surface.iter().copied().chain(bottom), Color::Ground, 0.7);
        let eye = v(left + 42.0, hill(42.0) + 18.0);
        c.line(eye - v(0.0, 18.0), eye, Color::Neutral);
        let path = |x: f64| v(left + x, 62.0 + 0.0042 * (x - 18.0) * (x - 18.0));
        c.stroke(steps(74.0, 196.0, 40).map(path), Color::Faint, 1.4, "4 3");
        let places = [84.0, 138.0, 186.0].map(path);
        for (at, x) in places.into_iter().zip([84.0, 138.0, 186.0]) {
            let slope = (path(x + 1.0) - path(x)).to_angle();
            if locked {
                c.dashed(eye, at, Color::Orbit);
            }
            ship_side(&mut c, at, slope, 34.0, Color::Neutral);
        }
        let toward = match locked {
            true => (places[2] - eye).to_angle(),
            false => 0.32,
        };
        if !locked {
            let edges = [0.32 - 0.38, 0.32 + 0.38].map(|a| eye + unit(a) * 150.0);
            c.fill([eye, edges[0], edges[1]], Color::Orbit, 0.12);
        }
        camera(&mut c, eye, toward, Color::Orbit);
        title(&mut c, v(left, 204.0), name);
        let note = if locked {
            "it turns after the ship"
        } else {
            "ships fly through the picture"
        };
        c.note(v(left, 188.0), note, Anchor::Left, Color::Orbit);
    }
    c
}

/// Three fields of view, and what the picture shows in each.
pub fn field_of_view() -> Canvas {
    let mut c = Canvas::points(440.0, 366.0);
    let eye = v(28.0, 242.0);
    let distance = 112.0;
    let cases = [
        (90.0, Color::Motion),
        (50.0, Color::Orbit),
        (20.0, Color::Frame),
    ];
    for (degrees, color) in cases {
        let half = f64::to_radians(degrees / 2.0);
        let edges = [half, -half].map(|a| eye + v(1.0, a.tan()) * distance);
        c.fill([eye, edges[0], edges[1]], color, 0.12);
        c.label(
            edges[0] + v(16.0, -4.0),
            &format!("{degrees:.0}°"),
            Anchor::Center,
            color,
        );
    }
    ship_side(&mut c, eye + v(distance, 0.0), 0.0, 32.0, Color::Neutral);
    camera(&mut c, eye, 0.0, Color::Neutral);
    lines(
        &mut c,
        v(194.0, 296.0),
        &[
            "The field of view is the angle between the",
            "upper and the lower edge of the picture.",
            "",
            "A small angle works like a telescope:",
            "the ship is as far away as before, but it",
            "fills the picture.",
        ],
        Anchor::Left,
        Color::Neutral,
    );
    for ((degrees, color), column) in cases.into_iter().zip((0..).map(f64::from)) {
        let low = v(8.0 + column * 146.0, 24.0);
        let size = v(132.0, 88.0);
        c.panel(low, low + size, Color::Glass, color);
        let scale = f64::to_radians(degrees / 2.0).tan();
        let length = 32.0 / distance / scale * size.y / 2.0;
        ship_side(&mut c, low + size / 2.0, 0.0, length, Color::Faint);
        let name = format!("{degrees:.0}°");
        c.label(low + v(size.x / 2.0, -12.0), &name, Anchor::Center, color);
    }
    c
}

/// The three cockpits and the key that changes between them.
pub fn three_cockpits() -> Canvas {
    let mut c = Canvas::points(440.0, 190.0);
    let size = v(118.0, 78.0);
    let [glass, panel, cabin] = [8.0, 161.0, 314.0].map(|x| v(x, 78.0));
    for low in [glass, panel, cabin] {
        c.panel(low, low + size, Color::Glass, Color::Neutral);
        let middle = low + v(size.x / 2.0, 52.0);
        c.line(middle - v(26.0, 0.0), middle - v(8.0, 0.0), Color::Phosphor);
        c.line(middle + v(8.0, 0.0), middle + v(26.0, 0.0), Color::Phosphor);
        c.circle(middle, 4.0, Color::Phosphor);
    }
    let screen = |c: &mut Canvas, low: DVec2, side: f64| {
        c.panel(low, low + v(side, side), Color::Glass, Color::Phosphor);
    };
    // The generic cockpit has instruments and nothing around them.
    screen(&mut c, glass + v(6.0, 5.0), 30.0);
    screen(&mut c, glass + v(82.0, 5.0), 30.0);
    // A panel is a flat picture in front of the view.
    let board = [
        (0.0, 0.0),
        (118.0, 0.0),
        (118.0, 34.0),
        (84.0, 40.0),
        (34.0, 40.0),
        (0.0, 34.0),
    ];
    c.fill(board.map(|(x, y)| panel + v(x, y)), Color::Ground, 1.0);
    screen(&mut c, panel + v(14.0, 5.0), 26.0);
    screen(&mut c, panel + v(78.0, 5.0), 26.0);
    for i in 0..6 {
        c.disc(
            panel + v(46.0 + 5.0 * f64::from(i), 10.0),
            1.6,
            Color::Neutral,
        );
    }
    // The virtual cockpit is a room.
    let dash = [(0.0, 0.0), (118.0, 0.0), (104.0, 30.0), (14.0, 30.0)];
    c.fill(dash.map(|(x, y)| cabin + v(x, y)), Color::Ground, 1.0);
    for x in [28.0, 66.0] {
        let slanted = [(0.0, 5.0), (24.0, 5.0), (22.0, 24.0), (2.0, 24.0)];
        c.fill(
            slanted.map(|(dx, y)| cabin + v(x + dx, y)),
            Color::Glass,
            1.0,
        );
    }
    for x in [14.0, 104.0] {
        let lean = if x < 50.0 { 12.0 } else { -12.0 };
        c.stroke(
            [cabin + v(x, 30.0), cabin + v(x + lean, 78.0)],
            Color::Ground,
            5.0,
            "",
        );
    }
    let names: [(DVec2, &str, &[&str]); 3] = [
        (glass, "glass cockpit", &["every ship has it"]),
        (panel, "2D panel", &["flat, with switches"]),
        (cabin, "virtual cockpit", &["a room to look around in"]),
    ];
    for (low, name, note) in names {
        let middle = low + v(size.x / 2.0, 0.0);
        let style = Text {
            font: Font::Sans,
            size: 12.0,
            bold: true,
            ..Text::default()
        };
        c.text(middle + v(0.0, 92.0), name, style);
        lines(
            &mut c,
            middle - v(0.0, 13.0),
            note,
            Anchor::Center,
            Color::Neutral,
        );
    }
    for x in [143.5, 296.5] {
        key(&mut c, v(x, 132.0), v(24.0, 18.0), "F8", Color::Orbit);
        c.arrow(v(x - 13.0, 112.0), v(x + 13.0, 112.0), Color::Orbit);
    }
    let y = 34.0;
    c.stroke(
        [v(373.0, 54.0), v(373.0, y), v(67.0, y)],
        Color::Orbit,
        2.0,
        "",
    );
    c.arrow(v(67.0, y), v(67.0, 56.0), Color::Orbit);
    key(&mut c, v(220.0, y), v(24.0, 18.0), "F8", Color::Orbit);
    c.note(
        v(220.0, 12.0),
        "A ship that has no panel or no virtual cockpit skips it.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// The generic cockpit, with the proportions of the original at 1280 by 800 pixels.
pub fn glass() -> Canvas {
    const SCALE: f64 = 440.0 / 1280.0;
    const BELOW: f64 = 74.0;
    let mut c = Canvas::points(440.0, 275.0 + BELOW);
    // Pixels from the upper left corner, as in the original.
    let at = |x: f64, y: f64| v(x * SCALE, BELOW + (800.0 - y) * SCALE);
    c.fill(
        rectangle(at(0.0, 800.0), at(1280.0, 0.0)),
        Color::Glass,
        1.0,
    );
    let names = [(48.0, "left MFD"), (847.0, "right MFD")];
    for (x, name) in names {
        let (low, high) = (at(x, 763.0), at(x + 385.0, 378.0));
        c.panel(low, high, Color::Glass, Color::Phosphor);
        sans(
            &mut c,
            low.midpoint(high),
            name,
            13.0,
            Anchor::Center,
            Color::Phosphor,
        );
        for row in 0..6 {
            let y = 378.0 + 385.0 / 6.0 + f64::from(row) * 55.0;
            for left in [x - 46.0, x + 387.0] {
                c.panel(
                    at(left, y + 16.0),
                    at(left + 44.0, y - 16.0),
                    Color::Neutral,
                    Color::Faint,
                );
            }
        }
        for i in 0..3 {
            let left = x + 192.0 - 88.0 + f64::from(i) * 66.0;
            c.panel(
                at(left, 798.0),
                at(left + 44.0, 767.0),
                Color::Neutral,
                Color::Faint,
            );
        }
    }
    // Fuel, engines, thruster mode and trim.
    c.panel(at(2.0, 169.0), at(197.0, 48.0), Color::Glass, Color::Faint);
    let bars = [
        (56.0, 0.8, Color::Cyan),
        (80.0, 0.6, Color::Phosphor),
        (104.0, 0.25, Color::Phosphor),
    ];
    for (y, level, color) in bars {
        let bar = rectangle(at(48.0, y + 14.0), at(48.0 + 92.0 * level, y));
        c.fill(bar, color, 1.0);
    }
    for i in 0..3 {
        let left = 10.0 + f64::from(i) * 36.0;
        c.panel(
            at(left, 161.0),
            at(left + 29.0, 143.0),
            Color::Neutral,
            Color::Faint,
        );
    }
    c.panel(
        at(121.0, 163.0),
        at(131.0, 140.0),
        Color::Neutral,
        Color::Faint,
    );
    // The head-up display, only hinted at.
    let middle = at(640.0, 300.0);
    c.circle(middle, 6.0, Color::Phosphor);
    for side in [-1.0, 1.0] {
        c.line(
            middle + v(14.0 * side, 0.0),
            middle + v(44.0 * side, 0.0),
            Color::Phosphor,
        );
        for level in [-26.0, 26.0] {
            let end = middle + v(14.0 * side, level);
            c.line(end, end + v(18.0 * side, 0.0), Color::Phosphor);
        }
    }
    sans(
        &mut c,
        at(640.0, 420.0),
        "head-up display",
        11.0,
        Anchor::Center,
        Color::Phosphor,
    );
    lines(
        &mut c,
        at(214.0, 62.0),
        &[
            "fuel",
            "main and retro engines",
            "hover engines",
            "thruster mode, trim",
        ],
        Anchor::Left,
        Color::Cyan,
    );
    // The seven buttons, and once more below, large enough to read.
    let autopilots = [
        "KILLROT", "HORZLVL", "PROGRD", "RETRGRD", "NML+", "NML-", "HOLDALT",
    ];
    for (name, i) in autopilots.into_iter().zip((0..).map(f64::from)) {
        let left = 640.0 - 3.5 * 44.0 - 6.0 + i * 46.0;
        c.panel(
            at(left, 798.0),
            at(left + 44.0, 767.0),
            Color::Neutral,
            Color::Amber,
        );
        let center = v(37.0 + i * 61.0, 38.0);
        let half = v(28.0, 13.0);
        c.panel(center - half, center + half, Color::Neutral, Color::Amber);
        sans(&mut c, center, name, 9.0, Anchor::Center, Color::Paper);
    }
    for (x, below) in [(481.0, 9.0), (801.0, 431.0)] {
        c.stroke([at(x, 800.0), v(below, 53.0)], Color::Amber, 1.0, "");
    }
    c.note(
        v(220.0, 14.0),
        "the autopilot buttons, enlarged",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// Two panels that are larger than the screen.
pub fn panels() -> Canvas {
    let mut c = Canvas::points(440.0, 262.0);
    let boards = [(168.0, 74.0, "overhead"), (24.0, 104.0, "main")];
    for (y, height, name) in boards {
        let (low, high) = (v(20.0, y), v(296.0, y + height));
        c.panel(low, high, Color::Ground, Color::Neutral);
        sans(
            &mut c,
            v(252.0, high.y - 11.0),
            name,
            7.0,
            Anchor::Left,
            Color::Neutral,
        );
    }
    for x in [84.0, 172.0] {
        c.panel(v(x, 36.0), v(x + 60.0, 96.0), Color::Glass, Color::Neutral);
    }
    for i in 0..16 {
        let column = f64::from(i % 8);
        let row = f64::from(i / 8);
        c.disc(
            v(40.0 + column * 27.0, 188.0 + row * 22.0),
            4.0,
            Color::Neutral,
        );
    }
    let (low, high) = (v(52.0, 17.0), v(244.0, 137.0));
    c.stroke(
        rectangle(low, high).into_iter().chain([low]),
        Color::Orbit,
        2.6,
        "",
    );
    c.arrow(v(244.0, 76.0), v(284.0, 76.0), Color::Orbit);
    c.arrow(v(52.0, 76.0), v(24.0, 76.0), Color::Orbit);
    c.arrow(v(148.0, 132.0), v(148.0, 174.0), Color::Motion);
    lines(
        &mut c,
        v(306.0, 100.0),
        &["your screen shows a", "part of the panel;"],
        Anchor::Left,
        Color::Orbit,
    );
    for (i, name) in ["←", "→", "↑", "↓"].into_iter().enumerate() {
        key(
            &mut c,
            v(318.0 + 24.0 * i as f64, 62.0),
            v(20.0, 18.0),
            name,
            Color::Orbit,
        );
    }
    c.note(v(306.0, 42.0), "move it", Anchor::Left, Color::Orbit);
    c.note(
        v(306.0, 222.0),
        "to the next panel",
        Anchor::Left,
        Color::Motion,
    );
    for (y, arrow) in [(200.0, "↑"), (176.0, "↓")] {
        key(&mut c, v(324.0, y), v(34.0, 18.0), "Ctrl", Color::Motion);
        key(&mut c, v(356.0, y), v(20.0, 18.0), arrow, Color::Motion);
    }
    c
}

/// The seats of the Delta-glider from above, and how the pilot moves in one of them.
pub fn lean() -> Canvas {
    let mut c = Canvas::points(440.0, 280.0);
    // Seats: meters to the right and forward, from the ship's file.
    let seats = [
        (0.0, 6.782),
        (-0.7, 5.55),
        (0.7, 5.55),
        (-0.8, 4.4),
        (0.8, 4.4),
    ];
    let place = |x: f64, z: f64| v(118.0 + x * 60.0, 40.0 + (z - 3.9) * 60.0);
    let hull = [
        (-1.35, 3.6),
        (-1.3, 5.2),
        (-0.95, 6.6),
        (-0.45, 7.6),
        (0.45, 7.6),
        (0.95, 6.6),
        (1.3, 5.2),
        (1.35, 3.6),
    ];
    c.fill(hull.map(|(x, z)| place(x, z)), Color::Ground, 0.35);
    for (i, (x, z)) in seats.into_iter().enumerate() {
        let at = place(x, z);
        c.panel(
            at - v(15.0, 13.0),
            at + v(15.0, 13.0),
            Color::Paper,
            Color::Neutral,
        );
        let color = if i == 0 { Color::Orbit } else { Color::Neutral };
        c.disc(at, 7.0, color);
    }
    let pilot = place(0.0, 6.782);
    c.fill(
        [
            pilot,
            pilot + unit(1.13) * 50.0,
            pilot + unit(PI - 1.13) * 50.0,
        ],
        Color::Orbit,
        0.14,
    );
    mono(
        &mut c,
        v(12.0, 14.0),
        "pilot and four passengers",
        9.0,
        Color::Neutral,
    );
    title(&mut c, v(226.0, 264.0), "In the pilot's seat");
    let rows: [(&[&str], &str); 6] = [
        (&["Alt", "← → ↑ ↓"], "look around"),
        (&["Home"], "look ahead again"),
        (&["Ctrl", "Alt", "↑"], "lean forward"),
        (&["Ctrl", "Alt", "← →"], "lean to the side"),
        (&["Ctrl", "Alt", "↓"], "sit upright again"),
        (&["Ctrl", "← → ↑ ↓"], "change the seat"),
    ];
    for ((keys, meaning), row) in rows.into_iter().zip((0..).map(f64::from)) {
        let y = 238.0 - row * 40.0;
        let end = keys.iter().fold(226.0, |x, name| {
            let width = if name.chars().count() > 4 { 58.0 } else { 34.0 };
            key(
                &mut c,
                v(x + width / 2.0, y),
                v(width, 18.0),
                name,
                Color::Orbit,
            );
            x + width + 3.0
        });
        c.note(v(end + 4.0, y), meaning, Anchor::Left, Color::Neutral);
    }
    c
}
