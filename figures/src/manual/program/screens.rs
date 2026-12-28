//! Chapters 4 and 8: the launchpad, the screen, its bars and dialogs.

use std::f64::consts::PI;

use orbiter_core::glam::DVec2;

use super::{camera, key, lines, mono, sans, title, window};
use crate::canvas::{
    Anchor, Canvas, Color, Font, Text, rectangle, ring, steps, unit, v,
};
use crate::shapes::{block, planet, ship, ship_side};

/// A numbered mark that the text explains.
fn number(c: &mut Canvas, at: DVec2, n: u32) {
    c.disc(at, 8.0, Color::Motion);
    sans(c, at, &n.to_string(), 10.5, Anchor::Center, Color::Paper);
}

/// A button of a dialog.
fn push(c: &mut Canvas, low: DVec2, size: DVec2, name: &str, color: Color) {
    c.panel(low, low + size, Color::Paper, color);
    sans(
        c,
        low + size / 2.0,
        name,
        8.8,
        Anchor::Center,
        Color::Neutral,
    );
}

pub fn launchpad() -> Canvas {
    let mut c = Canvas::points(440.0, 300.0);
    window(&mut c, v(4.0, 4.0), v(436.0, 296.0), "orbiter-rs launchpad");
    let tabs = ["Scenarios", "Options", "Modules", "Video", "Extra", "About"];
    for (name, row) in tabs.into_iter().zip((0..).map(f64::from)) {
        let low = v(12.0, 244.0 - row * 25.0);
        let color = if row == 0.0 {
            Color::Orbit
        } else {
            Color::Faint
        };
        push(&mut c, low, v(66.0, 20.0), name, color);
    }
    let [low, high] = [v(88.0, 72.0), v(238.0, 264.0)];
    c.panel(low, high, Color::Paper, Color::Faint);
    let chosen = high.y - 58.0;
    c.fill(
        rectangle(v(90.0, chosen - 7.5), v(236.0, chosen + 7.5)),
        Color::Orbit,
        0.18,
    );
    let tree = [
        "▸ (Current state)",
        "▸ Checklists",
        "▾ Delta-glider",
        "     Brighton Beach",
        "     Cape Canaveral",
        "     Docked at ISS",
        "     Glass cockpit",
        "▸ Demo",
        "▸ Navigation",
        "▸ Playback",
        "▸ Quicksave",
        "▸ Tutorials",
    ];
    for (name, row) in tree.into_iter().zip((0..).map(f64::from)) {
        let inside = if name.starts_with(' ') { 14.0 } else { 0.0 };
        let at = v(94.0 + inside, high.y - 13.0 - row * 15.0);
        sans(
            &mut c,
            at,
            name.trim_start(),
            9.5,
            Anchor::Left,
            Color::Neutral,
        );
    }
    c.panel(v(246.0, 72.0), v(428.0, 264.0), Color::Paper, Color::Faint);
    title(&mut c, v(254.0, 248.0), "Brighton Beach");
    lines(
        &mut c,
        v(254.0, 228.0),
        &[
            "Launch from the Moon: a",
            "Delta-glider stands ready on",
            "a pad of the lunar spaceport.",
        ],
        Anchor::Left,
        Color::Neutral,
    );
    c.panel(v(254.0, 82.0), v(420.0, 178.0), Color::Glass, Color::Faint);
    let ground = [
        (254.0, 82.0),
        (420.0, 82.0),
        (420.0, 106.0),
        (350.0, 112.0),
        (254.0, 104.0),
    ];
    c.fill(ground.map(|(x, y)| v(x, y)), Color::Ground, 1.0);
    ship_side(&mut c, v(336.0, 119.0), 0.0, 58.0, Color::Faint);
    planet(&mut c, v(392.0, 158.0), 7.0, PI);
    push(
        &mut c,
        v(84.0, 44.0),
        v(74.0, 20.0),
        "Save current ...",
        Color::Faint,
    );
    push(
        &mut c,
        v(161.0, 44.0),
        v(78.0, 20.0),
        "Clear quicksaves",
        Color::Faint,
    );
    c.panel(v(350.0, 48.0), v(360.0, 58.0), Color::Paper, Color::Neutral);
    sans(
        &mut c,
        v(365.0, 53.0),
        "Start paused",
        9.5,
        Anchor::Left,
        Color::Neutral,
    );
    push(
        &mut c,
        v(88.0, 12.0),
        v(150.0, 24.0),
        "Launch",
        Color::Orbit,
    );
    push(&mut c, v(310.0, 14.0), v(54.0, 20.0), "Help", Color::Faint);
    push(&mut c, v(372.0, 14.0), v(54.0, 20.0), "Exit", Color::Faint);
    let marks = [
        (v(78.0, 266.0), 1),
        (v(230.0, 256.0), 2),
        (v(420.0, 256.0), 3),
        (v(341.0, 53.0), 4),
        (v(80.0, 54.0), 5),
        (v(80.0, 24.0), 6),
    ];
    for (at, n) in marks {
        number(&mut c, at, n);
    }
    c
}

/// A scenario is a moment, written down.
pub fn scenario() -> Canvas {
    let mut c = Canvas::points(440.0, 268.0);
    let [low, high] = [v(150.0, 16.0), v(290.0, 252.0)];
    c.panel(low, high, Color::Paper, Color::Neutral);
    title(&mut c, v(168.0, 238.0), "a scenario file");
    let parts = [
        ("the date", Color::Orbit),
        ("which ship you fly", Color::Motion),
        ("the camera", Color::Frame),
        ("the instruments", Color::Other),
        ("every ship:", Color::Neutral),
        ("on a pad, or", Color::Neutral),
        ("in an orbit", Color::Neutral),
    ];
    for ((name, color), row) in parts.into_iter().zip((0..).map(f64::from)) {
        let y = 212.0 - row * 30.0;
        c.fill(
            rectangle(v(156.0, y - 11.0), v(284.0, y + 11.0)),
            color,
            0.14,
        );
        c.note(v(220.0, y), name, Anchor::Center, Color::Neutral);
    }
    let link = |c: &mut Canvas, y: f64, to: DVec2, color: Color| {
        let from = v(if to.x < 220.0 { 156.0 } else { 284.0 }, y);
        c.stroke([from, to], color, 1.0, "");
        c.dot(from, color);
    };
    // The date: a clock.
    let dial = v(66.0, 218.0);
    c.circle(dial, 24.0, Color::Orbit);
    c.line(dial, dial + unit(1.0) * 15.0, Color::Orbit);
    c.line(dial, dial + unit(-0.5) * 20.0, Color::Orbit);
    link(&mut c, 212.0, dial + v(26.0, 0.0), Color::Orbit);
    ship(&mut c, v(384.0, 206.0), 0.4, 54.0, Color::Motion);
    link(&mut c, 182.0, v(350.0, 196.0), Color::Motion);
    camera(&mut c, v(66.0, 152.0), 0.0, Color::Frame);
    c.fill(
        [v(72.0, 152.0), v(112.0, 170.0), v(112.0, 134.0)],
        Color::Frame,
        0.14,
    );
    link(&mut c, 152.0, v(114.0, 152.0), Color::Frame);
    let screen = v(360.0, 104.0);
    c.panel(screen, screen + v(48.0, 48.0), Color::Glass, Color::Other);
    let orbit = ring(DVec2::ZERO, 1.0)
        .map(|p| screen + v(24.0 + p.x * 18.0, 24.0 + p.y * 12.0));
    c.stroke(orbit, Color::Phosphor, 1.2, "");
    link(&mut c, 122.0, v(358.0, 126.0), Color::Other);
    let pad = v(66.0, 58.0);
    c.fill(
        rectangle(pad - v(46.0, 10.0), pad + v(46.0, 0.0)),
        Color::Ground,
        1.0,
    );
    ship_side(&mut c, pad + v(0.0, 8.0), 0.0, 50.0, Color::Neutral);
    link(&mut c, 62.0, v(116.0, 62.0), Color::Neutral);
    let globe = v(384.0, 42.0);
    planet(&mut c, globe, 20.0, 0.6);
    c.circle(globe, 30.0, Color::Neutral);
    ship(
        &mut c,
        globe + unit(2.5) * 30.0,
        2.5 + PI / 2.0,
        16.0,
        Color::Neutral,
    );
    link(&mut c, 32.0, v(352.0, 38.0), Color::Neutral);
    c
}

/// Where a flight is saved, and by what.
pub fn saving() -> Canvas {
    let mut c = Canvas::points(440.0, 212.0);
    let boxes: [(DVec2, &[&str], Color); 5] = [
        (
            v(68.0, 106.0),
            &["a scenario", "of the launchpad"],
            Color::Neutral,
        ),
        (v(208.0, 106.0), &["your flight"], Color::Orbit),
        (
            v(366.0, 182.0),
            &["Quicksave", "name 0001, 0002 ..."],
            Color::Frame,
        ),
        (v(366.0, 106.0), &["(Current state)"], Color::Frame),
        (
            v(366.0, 30.0),
            &["your own name", "and folder"],
            Color::Frame,
        ),
    ];
    for (center, text, color) in boxes {
        block(&mut c, center, v(120.0, 42.0), text, color);
    }
    c.arrow(v(130.0, 106.0), v(146.0, 106.0), Color::Neutral);
    c.arrow(v(268.0, 118.0), v(304.0, 172.0), Color::Orbit);
    c.arrow(v(270.0, 106.0), v(304.0, 106.0), Color::Orbit);
    c.arrow(v(366.0, 83.0), v(366.0, 53.0), Color::Orbit);
    key(&mut c, v(224.0, 170.0), v(34.0, 18.0), "Ctrl", Color::Orbit);
    key(&mut c, v(254.0, 170.0), v(20.0, 18.0), "S", Color::Orbit);
    c.note(
        v(208.0, 74.0),
        "when you leave",
        Anchor::Center,
        Color::Orbit,
    );
    c.note(
        v(358.0, 68.0),
        "Save current ...",
        Anchor::Right,
        Color::Orbit,
    );
    c.stroke(
        [v(304.0, 10.0), v(68.0, 10.0), v(68.0, 74.0)],
        Color::Neutral,
        1.2,
        "4 3",
    );
    c.arrow(v(68.0, 72.0), v(68.0, 84.0), Color::Neutral);
    c.note(
        v(76.0, 22.0),
        "all of them are scenarios again",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

/// The whole screen in an outside view.
pub fn screen() -> Canvas {
    let mut c = Canvas::points(440.0, 275.0).with_background(Color::Glass);
    // The planet's limb: the part of a large disc that is inside the picture.
    let center = v(250.0, -330.0);
    let limb = steps(0.0, 440.0, 60).map(|x| {
        let dx = x - center.x;
        v(x, center.y + (400.0f64.powi(2) - dx * dx).sqrt())
    });
    c.fill(
        limb.chain([v(440.0, 0.0), v(0.0, 0.0)]),
        Color::Planet,
        0.75,
    );
    ship_side(&mut c, v(236.0, 138.0), 0.15, 96.0, Color::Faint);
    let bars: [(DVec2, DVec2, &[&str]); 2] = [
        (
            v(4.0, 226.0),
            v(130.0, 271.0),
            &["Tgt GL-01", "Cam track (rel-pos)", "FoV 50°   Dst 63.50"],
        ),
        (
            v(290.0, 226.0),
            v(436.0, 271.0),
            &[
                "Sat Apr 07 17:57:51 2001",
                "MJD 52006.7485",
                "Sim      125s",
            ],
        ),
    ];
    for (low, high, rows) in bars {
        c.panel(low, high, Color::Glass, Color::Neutral);
        for (text, row) in rows.iter().zip((0..).map(f64::from)) {
            let at = v(low.x + 5.0, high.y - 9.0 - row * 13.5);
            mono(&mut c, at, text, 8.6, Color::Paper);
        }
    }
    c.panel(
        v(140.0, 250.0),
        v(280.0, 271.0),
        Color::Neutral,
        Color::Neutral,
    );
    for i in 0..12 {
        let at = v(149.0 + 11.0 * f64::from(i), 260.5);
        c.fill(
            rectangle(at - v(4.0, 4.0), at + v(4.0, 4.0)),
            Color::Faint,
            1.0,
        );
    }
    window(&mut c, v(12.0, 54.0), v(118.0, 174.0), "Camera");
    let rows = [
        "Camera mode",
        "    Track",
        "Tracking target",
        "    GL-01",
        "Reference frame",
        "    target-relative",
    ];
    for (name, row) in rows.into_iter().zip((0..).map(f64::from)) {
        let inside = if name.starts_with(' ') { 8.0 } else { 0.0 };
        let at = v(20.0 + inside, 144.0 - row * 15.5);
        sans(
            &mut c,
            at,
            name.trim_start(),
            9.0,
            Anchor::Left,
            Color::Neutral,
        );
    }
    let note = Text {
        color: Color::Amber,
        size: 12.0,
        font: Font::Sans,
        ..Text::default()
    };
    c.text(v(260.0, 44.0), "Next: turn prograde.", note);
    let marks = [
        (v(139.0, 219.0), 1),
        (v(210.0, 238.0), 2),
        (v(284.0, 219.0), 3),
        (v(127.0, 114.0), 4),
        (v(338.0, 44.0), 5),
    ];
    for (at, n) in marks {
        number(&mut c, at, n);
    }
    c
}

/// The entries of the menu bar in their order, with their keys.
pub fn menu() -> Canvas {
    let mut c = Canvas::points(440.0, 158.0);
    let entries: [(&str, &[&str]); 12] = [
        ("Ship", &["F3"]),
        ("Camera", &["Ctrl", "F1"]),
        ("Speed", &["Ctrl", "F2"]),
        ("Pause", &["Ctrl", "P"]),
        ("Function", &["Ctrl", "F4"]),
        ("Info", &["Ctrl", "I"]),
        ("Options", &["F6"]),
        ("Map", &["Ctrl", "M"]),
        ("Record", &["Ctrl", "F5"]),
        ("Help", &["Alt", "F1"]),
        ("Save", &["Ctrl", "S"]),
        ("Exit", &["Ctrl", "Q"]),
    ];
    c.panel(
        v(3.0, 98.0),
        v(437.0, 150.0),
        Color::Neutral,
        Color::Neutral,
    );
    for ((name, keys), i) in entries.into_iter().zip((0..).map(f64::from)) {
        let x = 22.0 + i * 36.0;
        let at = v(x, 130.0);
        c.panel(
            at - v(14.0, 14.0),
            at + v(14.0, 14.0),
            Color::Glass,
            Color::Faint,
        );
        symbol(&mut c, at, name);
        sans(&mut c, v(x, 107.0), name, 8.0, Anchor::Center, Color::Paper);
        for (label, row) in keys.iter().zip((0..).map(f64::from)) {
            key(
                &mut c,
                v(x, 78.0 - row * 22.0),
                v(30.0, 18.0),
                label,
                Color::Orbit,
            );
        }
    }
    c.note(
        v(220.0, 26.0),
        "The bar appears when the mouse touches the upper edge; F4 keeps it there.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// A picture for an entry of the menu.
fn symbol(c: &mut Canvas, at: DVec2, name: &str) {
    let ink = Color::Paper;
    let triangle = |x: f64| [v(x, 7.0), v(x, -7.0), v(x + 9.0, 0.0)].map(|p| at + p);
    match name {
        "Ship" => ship(c, at, PI / 2.0, 22.0, ink),
        "Camera" => camera(c, at + v(4.0, 0.0), 0.0, ink),
        "Speed" => {
            c.fill(triangle(-9.0), ink, 1.0);
            c.fill(triangle(0.0), ink, 1.0);
        }
        "Pause" => {
            for x in [-5.0, 2.0] {
                c.fill(rectangle(at + v(x, -7.0), at + v(x + 3.5, 7.0)), ink, 1.0);
            }
        }
        "Function" => {
            for x in [-6.0, 0.0, 6.0] {
                c.disc(at + v(x, 0.0), 2.0, ink);
            }
        }
        "Info" | "Help" => {
            c.circle(at, 9.0, ink);
            let letter = if name == "Info" { "i" } else { "?" };
            sans(c, at, letter, 12.0, Anchor::Center, ink);
        }
        "Options" => {
            for (y, x) in [(6.0, 3.0), (0.0, -4.0), (-6.0, 1.0)] {
                c.line(at + v(-9.0, y), at + v(9.0, y), ink);
                c.disc(at + v(x, y), 2.4, ink);
            }
        }
        "Map" => {
            c.circle(at, 9.0, ink);
            c.line(at - v(9.0, 0.0), at + v(9.0, 0.0), ink);
            let meridian = ring(DVec2::ZERO, 9.0).map(|p| at + v(p.x * 0.45, p.y));
            c.stroke(meridian, ink, 1.2, "");
        }
        "Record" => c.disc(at, 7.0, Color::Red),
        "Save" => {
            c.arrow(at + v(0.0, 10.0), at + v(0.0, -4.0), ink);
            let tray = [v(-8.0, -3.0), v(-8.0, -8.0), v(8.0, -8.0), v(8.0, -3.0)];
            c.stroke(tray.map(|p| at + p), ink, 1.6, "");
        }
        _ => {
            c.line(at + v(-6.0, -6.0), at + v(6.0, 6.0), ink);
            c.line(at + v(-6.0, 6.0), at + v(6.0, -6.0), ink);
        }
    }
}

/// The two info boxes, enlarged, and the small signs next to the time.
pub fn info_bars() -> Canvas {
    let mut c = Canvas::points(440.0, 246.0);
    let [low, high] = [v(118.0, 158.0), v(318.0, 232.0)];
    c.panel(low, high, Color::Glass, Color::Neutral);
    let rows = ["Tgt GL-01", "Cam track (rel-pos)", "FoV 50°   Dst 63.50"];
    for (text, row) in rows.into_iter().zip((0..).map(f64::from)) {
        mono(
            &mut c,
            v(128.0, 218.0 - row * 23.0),
            text,
            14.0,
            Color::Paper,
        );
    }
    let notes = [
        (
            v(110.0, 218.0),
            v(125.0, 218.0),
            Anchor::Right,
            "the camera looks at",
        ),
        (
            v(326.0, 195.0),
            v(292.0, 195.0),
            Anchor::Left,
            "camera mode",
        ),
        (
            v(110.0, 172.0),
            v(125.0, 172.0),
            Anchor::Right,
            "field of view",
        ),
        (
            v(326.0, 172.0),
            v(292.0, 172.0),
            Anchor::Left,
            "its distance, m",
        ),
    ];
    for (from, to, anchor, text) in notes {
        c.line(from, to, Color::Motion);
        let gap = if matches!(anchor, Anchor::Left) {
            4.0
        } else {
            -4.0
        };
        c.note(from + v(gap, 0.0), text, anchor, Color::Motion);
    }
    title(&mut c, v(8.0, 134.0), "Signs next to the time");
    let signs = [
        ("recording", "blinks red"),
        ("playing back", "a recorded flight"),
        ("paused", "nothing moves"),
        ("time warp", "always shown"),
    ];
    for ((name, note), i) in signs.into_iter().zip(0u32..) {
        let center = v(56.0 + 109.0 * f64::from(i), 88.0);
        let half = v(26.0, 17.0);
        c.panel(center - half, center + half, Color::Glass, Color::Faint);
        let triangle = |x: f64, size: f64| {
            [v(x, size), v(x, -size), v(x + size * 1.3, 0.0)].map(|p| center + p)
        };
        match i {
            0 => c.disc(center, 7.0, Color::Red),
            1 => c.fill(triangle(-6.0, 9.0), Color::Amber, 1.0),
            2 => {
                for x in [-7.0, 2.0] {
                    let bar = rectangle(center + v(x, -9.0), center + v(x + 5.0, 9.0));
                    c.fill(bar, Color::Amber, 1.0);
                }
            }
            _ => {
                c.fill(triangle(-12.0, 9.0), Color::Paper, 1.0);
                c.fill(triangle(0.0, 9.0), Color::Paper, 1.0);
            }
        }
        lines(
            &mut c,
            center - v(0.0, 32.0),
            &[name, note],
            Anchor::Center,
            Color::Neutral,
        );
    }
    let text = "next to it a number: 10x, or 0.1x";
    c.note(v(436.0, 22.0), text, Anchor::Right, Color::Neutral);
    c
}

/// The visual helper that draws the forces on a ship, here for a climbing Delta-glider.
pub fn forces() -> Canvas {
    let mut c = Canvas::points(440.0, 290.0).with_background(Color::Glass);
    let at = v(214.0, 128.0);
    let (heading, path) = (0.32, 0.14);
    ship_side(&mut c, at, heading, 150.0, Color::Neutral);
    // Newtons, for 22 tons in level air at a third of the main engines' thrust.
    let arrows = [
        ("G", "weight", v(0.0, -216e3), Color::Amber),
        ("T", "thrust", unit(heading) * 260e3, Color::Planet),
        ("L", "lift", unit(path + PI / 2.0) * 235e3, Color::Phosphor),
        ("D", "drag", -unit(path) * 120e3, Color::Red),
    ];
    let scale = 1.0 / 2100.0;
    let total: DVec2 = arrows.iter().map(|(_, _, force, _)| *force).sum();
    for (letter, name, force, color) in
        arrows
            .into_iter()
            .chain([("F", "sum", total, Color::Paper)])
    {
        let tip = at + force * scale;
        c.arrow(at, tip, color);
        let beyond = tip + force.normalize() * 12.0;
        let text = format!("{letter}  {name}");
        let shift = match letter {
            "D" => v(-26.0, 2.0),
            "T" => v(22.0, -4.0),
            "F" => v(14.0, 8.0),
            _ => v(0.0, 0.0),
        };
        sans(&mut c, beyond + shift, &text, 11.5, Anchor::Center, color);
    }
    c.disc(at, 3.5, Color::Paper);
    c
}

/// What the recorder writes down, and what happens at the end of the playback.
pub fn recording() -> Canvas {
    let mut c = Canvas::points(440.0, 214.0);
    let path = |x: f64| v(x, 96.0 + 74.0 / (1.0 + (-(x - 190.0) / 42.0).exp()));
    c.stroke(steps(24.0, 300.0, 80).map(path), Color::Orbit, 1.6, "");
    c.stroke(steps(300.0, 432.0, 30).map(path), Color::Motion, 1.8, "5 4");
    // A sample after equal times, and more of them where the path bends.
    let samples = [
        24.0, 70.0, 112.0, 142.0, 164.0, 182.0, 200.0, 218.0, 240.0, 270.0, 300.0,
    ];
    for x in samples {
        c.dot(path(x), Color::Orbit);
    }
    ship_side(
        &mut c,
        path(46.0) + v(0.0, 13.0),
        0.08,
        36.0,
        Color::Neutral,
    );
    ship_side(&mut c, path(388.0) + v(0.0, 14.0), 0.0, 36.0, Color::Motion);
    c.note(
        v(24.0, 196.0),
        "position and attitude,",
        Anchor::Left,
        Color::Orbit,
    );
    c.note(
        v(24.0, 182.0),
        "more often in a turn",
        Anchor::Left,
        Color::Orbit,
    );
    let events = [
        (112.0, "gear up"),
        (200.0, "engine 60 %"),
        (270.0, "warp 10x"),
    ];
    for (x, name) in events {
        c.dashed(path(x), v(x, 62.0), Color::Faint);
        c.note(v(x, 54.0), name, Anchor::Center, Color::Frame);
    }
    c.note(v(24.0, 54.0), "events:", Anchor::Left, Color::Frame);
    c.line(v(300.0, 200.0), v(300.0, 26.0), Color::Neutral);
    c.arrow(v(24.0, 34.0), v(298.0, 34.0), Color::Neutral);
    c.arrow(v(302.0, 34.0), v(434.0, 34.0), Color::Motion);
    c.note(
        v(160.0, 18.0),
        "playback: you watch",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        v(368.0, 18.0),
        "then you fly on",
        Anchor::Center,
        Color::Motion,
    );
    c
}
