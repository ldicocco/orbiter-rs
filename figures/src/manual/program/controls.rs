//! Chapter 10 and Appendix A: keyboard, numeric keypad and joystick.

use std::f64::consts::PI;

use orbiter_core::glam::DVec2;

use super::{lines, sans, title};
use crate::canvas::{Anchor, Canvas, Color, rectangle, ring, steps, v};

/// A key with its label in the corner and up to two short lines about what it does.
struct Cap<'a> {
    label: &'a str,
    does: &'a str,
    color: Color,
}

impl Cap<'_> {
    /// Draws the key into a rectangle. The lines of `does` are separated by `|`.
    fn draw(&self, c: &mut Canvas, low: DVec2, high: DVec2, size: f64) {
        let used = !self.does.is_empty();
        let edge = if used { self.color } else { Color::Faint };
        c.panel(low, high, Color::Paper, edge);
        if used {
            c.fill(
                rectangle(low + v(1.5, 1.5), high - v(1.5, 1.5)),
                self.color,
                0.14,
            );
        }
        let corner = v(low.x + 3.5, high.y - 0.9 * size);
        let ink = if used { Color::Neutral } else { Color::Ground };
        sans(c, corner, self.label, 1.15 * size, Anchor::Left, ink);
        let count = self.does.split('|').count() as f64;
        for (line, row) in self.does.split('|').zip((0..).map(f64::from)) {
            let y = low.y + (count - row) * 1.1 * size - 0.02 * size;
            sans(
                c,
                v(low.midpoint(high).x, y),
                line,
                size,
                Anchor::Center,
                Color::Neutral,
            );
        }
    }
}

/// The keys of a numeric keypad: label, column, row from above, width, height.
const KEYPAD: [(&str, f64, f64, f64, f64); 17] = [
    ("Num", 0.0, 0.0, 1.0, 1.0),
    ("/", 1.0, 0.0, 1.0, 1.0),
    ("*", 2.0, 0.0, 1.0, 1.0),
    ("−", 3.0, 0.0, 1.0, 1.0),
    ("7", 0.0, 1.0, 1.0, 1.0),
    ("8", 1.0, 1.0, 1.0, 1.0),
    ("9", 2.0, 1.0, 1.0, 1.0),
    ("+", 3.0, 1.0, 1.0, 2.0),
    ("4", 0.0, 2.0, 1.0, 1.0),
    ("5", 1.0, 2.0, 1.0, 1.0),
    ("6", 2.0, 2.0, 1.0, 1.0),
    ("1", 0.0, 3.0, 1.0, 1.0),
    ("2", 1.0, 3.0, 1.0, 1.0),
    ("3", 2.0, 3.0, 1.0, 1.0),
    ("Enter", 3.0, 3.0, 1.0, 2.0),
    ("0", 0.0, 4.0, 2.0, 1.0),
    (".", 2.0, 4.0, 1.0, 1.0),
];

/// Draws a keypad whose upper left corner is `corner`, with keys `unit` points wide.
fn keypad(
    c: &mut Canvas,
    corner: DVec2,
    unit: f64,
    size: f64,
    does: impl Fn(&str) -> (&'static str, Color),
) {
    for (label, column, row, width, height) in KEYPAD {
        let low = corner + v(column, -row - height) * unit + v(1.0, 1.0);
        let high = corner + v(column + width, -row) * unit - v(1.0, 1.0);
        let (does, color) = does(label);
        Cap { label, does, color }.draw(c, low, high, size);
    }
}

fn turning(label: &str) -> (&'static str, Color) {
    let does = match label {
        "8" => "nose|down",
        "2" => "nose|up",
        "4" => "roll|left",
        "6" => "roll|right",
        "1" => "nose|left",
        "3" => "nose|right",
        "5" => "stop|turning",
        _ => "",
    };
    (does, Color::Orbit)
}

fn moving(label: &str) -> (&'static str, Color) {
    let does = match label {
        "8" => "down",
        "2" => "up",
        "1" => "left",
        "3" => "right",
        "6" => "forward",
        "9" => "back",
        "5" => "stop|turning",
        _ => "",
    };
    (does, Color::Frame)
}

fn pushing(label: &str) -> (&'static str, Color) {
    match label {
        "+" => ("main|full,|while|pressed", Color::Motion),
        "−" => ("retro|full", Color::Motion),
        "*" => ("engines|off", Color::Motion),
        "0" => ("hover engines|more", Color::Motion),
        "." => ("hover|less", Color::Motion),
        "/" => ("turn or|move", Color::Other),
        _ => ("", Color::Motion),
    }
}

/// What a key of the keypad does in one of its jobs, and the color for it.
type Job = fn(&str) -> (&'static str, Color);

/// The numeric keypad in its three jobs.
pub fn keypads() -> Canvas {
    let mut c = Canvas::points(440.0, 234.0);
    let columns: [(f64, &str, &[&str], Job); 3] = [
        (2.0, "turning the ship", &["rotation mode"], turning),
        (150.0, "moving it", &["translation mode"], moving),
        (298.0, "engines", &["in both modes"], pushing),
    ];
    for (left, name, note, does) in columns {
        title(&mut c, v(left + 2.0, 222.0), name);
        lines(
            &mut c,
            v(left + 2.0, 206.0),
            note,
            Anchor::Left,
            Color::Neutral,
        );
        keypad(&mut c, v(left, 194.0), 35.0, 6.6, does);
    }
    c.note(
        v(220.0, 8.0),
        "Ctrl with a key for turning or moving: a tenth of the force, for fine work.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// A joystick and what its parts do.
pub fn joystick() -> Canvas {
    let mut c = Canvas::points(440.0, 300.0);
    let base = v(210.0, 66.0);
    c.fill(
        ring(base, 1.0).map(|p| base + (p - base) * v(84.0, 24.0)),
        Color::Ground,
        0.8,
    );
    let handle = [
        (-9.0, 0.0),
        (9.0, 0.0),
        (13.0, 118.0),
        (4.0, 134.0),
        (-12.0, 128.0),
    ];
    c.fill(handle.map(|(x, y)| base + v(x, y)), Color::Neutral, 1.0);
    let head = base + v(0.0, 116.0);
    for (from, to) in [(v(30.0, 0.0), v(84.0, 0.0)), (v(-30.0, 0.0), v(-84.0, 0.0))] {
        c.arrow(head + from, head + to, Color::Orbit);
    }
    // Forward and back, drawn as if into the page.
    c.arrow(head + v(20.0, 26.0), head + v(56.0, 62.0), Color::Frame);
    c.arrow(head + v(-20.0, -26.0), head + v(-56.0, -62.0), Color::Frame);
    let twist = steps(PI * 1.1, PI * 2.2, 40)
        .map(|a| base + v(34.0 * a.cos(), 34.0 + 9.0 * a.sin()));
    c.stroke(twist, Color::Motion, 1.8, "");
    let end = base + v(34.0 * (PI * 2.2).cos(), 34.0 + 9.0 * (PI * 2.2).sin());
    c.arrow(end - v(1.0, 9.0), end + v(-1.0, 3.0), Color::Motion);
    c.disc(head + v(0.0, 16.0), 5.0, Color::Other);
    c.stroke(
        [head + v(0.0, 24.0), v(196.0, 262.0)],
        Color::Other,
        1.0,
        "",
    );
    let lever = v(76.0, 62.0);
    c.fill(
        rectangle(lever - v(5.0, 14.0), lever + v(5.0, 46.0)),
        Color::Ground,
        0.8,
    );
    c.fill(
        rectangle(lever + v(-12.0, 14.0), lever + v(12.0, 22.0)),
        Color::Motion,
        1.0,
    );
    c.arrow(lever + v(20.0, -8.0), lever + v(20.0, 44.0), Color::Motion);
    let texts: [(DVec2, &[&str], Anchor, Color); 5] = [
        (
            v(300.0, 186.0),
            &["left and right: roll"],
            Anchor::Left,
            Color::Orbit,
        ),
        (
            v(276.0, 262.0),
            &["forward: nose down", "back: nose up"],
            Anchor::Left,
            Color::Frame,
        ),
        (
            v(254.0, 112.0),
            &["twist, or pedals: yaw"],
            Anchor::Left,
            Color::Motion,
        ),
        (
            v(186.0, 276.0),
            &["hat: look around"],
            Anchor::Right,
            Color::Other,
        ),
        (
            v(8.0, 132.0),
            &["throttle:", "main engines"],
            Anchor::Left,
            Color::Motion,
        ),
    ];
    for (at, text, anchor, color) in texts {
        lines(&mut c, at, text, anchor, color);
    }
    c.note(
        v(220.0, 14.0),
        "In translation mode the stick moves the ship up, down, left and right instead.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// Dead zone of the stick and the ends of the throttle, with the original's settings.
pub fn dead_zone() -> Canvas {
    let mut c = Canvas::points(440.0, 236.0);
    let side = 150.0;
    let stick = |x: f64| x.signum() * ((x.abs() - 0.25) / 0.75).max(0.0);
    let lever = |x: f64| ((x - 0.05) / 0.9).clamp(0.0, 1.0);
    let left = v(44.0, 48.0);
    let right = v(270.0, 48.0);
    for corner in [left, right] {
        c.stroke(
            rectangle(corner, corner + v(side, side))
                .into_iter()
                .chain([corner]),
            Color::Faint,
            1.2,
            "",
        );
    }
    let place = |x: f64, y: f64| left + v(x + 1.0, y + 1.0) * side / 2.0;
    c.fill(
        rectangle(place(-0.25, -1.0), place(0.25, 1.0)),
        Color::Frame,
        0.12,
    );
    c.dashed(place(-1.0, 0.0), place(1.0, 0.0), Color::Faint);
    c.curve(
        steps(-1.0, 1.0, 200).map(|x| place(x, stick(x))),
        Color::Orbit,
    );
    let place = |x: f64, y: f64| right + v(x, y) * side;
    for x in [0.0, 0.95] {
        c.fill(
            rectangle(place(x, 0.0), place(x + 0.05, 1.0)),
            Color::Frame,
            0.2,
        );
    }
    c.curve(
        steps(0.0, 1.0, 200).map(|x| place(x, lever(x))),
        Color::Motion,
    );
    title(&mut c, v(44.0, 222.0), "stick");
    title(&mut c, v(270.0, 222.0), "throttle");
    lines(
        &mut c,
        left + v(side / 2.0, 34.0),
        &["dead zone"],
        Anchor::Center,
        Color::Frame,
    );
    c.note(
        right + v(20.0, 126.0),
        "full thrust a little",
        Anchor::Left,
        Color::Frame,
    );
    c.note(
        right + v(20.0, 112.0),
        "before the end",
        Anchor::Left,
        Color::Frame,
    );
    for (corner, from, middle, to) in [
        (left, "left", "middle", "right"),
        (right, "closed", "", "open"),
    ] {
        c.note(corner - v(0.0, 14.0), from, Anchor::Left, Color::Neutral);
        c.note(
            corner + v(side / 2.0, -14.0),
            middle,
            Anchor::Center,
            Color::Neutral,
        );
        c.note(corner + v(side, -14.0), to, Anchor::Right, Color::Neutral);
    }
    c.note(
        v(220.0, 14.0),
        "across: your hand; upward: what the ship gets",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// A letter key, the key of the keypad for which it stands, what that does, and its color.
type StandIn = (&'static str, &'static str, &'static str, Color);

/// The plan for keyboards without a numeric keypad.
pub fn laptop() -> Canvas {
    let mut c = Canvas::points(440.0, 222.0);
    let unit = 52.0;
    let rows: [(f64, &[StandIn]); 4] = [
        (
            0.0,
            &[
                ("7", "Num 7", "", Color::Orbit),
                ("8", "Num 8", "nose down", Color::Orbit),
                ("9", "Num 9", "back", Color::Frame),
                ("0", "Num *", "engines off", Color::Motion),
                ("-", "", "", Color::Neutral),
            ],
        ),
        (
            0.5,
            &[
                ("U", "Num 4", "roll left", Color::Orbit),
                ("I", "Num 5", "stop turning", Color::Orbit),
                ("O", "Num 6", "roll right", Color::Orbit),
                ("P", "Num −", "retro", Color::Motion),
                ("[", "", "", Color::Neutral),
            ],
        ),
        (
            0.75,
            &[
                ("J", "Num 1", "nose left", Color::Orbit),
                ("K", "Num 2", "nose up", Color::Orbit),
                ("L", "Num 3", "nose right", Color::Orbit),
                (";", "Num +", "main", Color::Motion),
                ("'", "", "", Color::Neutral),
            ],
        ),
        (
            1.25,
            &[
                ("M", "Num 0", "hover more", Color::Motion),
                (",", "", "", Color::Neutral),
                (".", "Num .", "hover less", Color::Motion),
                ("/", "Num /", "turn or move", Color::Other),
            ],
        ),
    ];
    for ((shift, keys), row) in rows.into_iter().zip((0..).map(f64::from)) {
        for ((label, number, does, color), i) in keys.iter().zip((0..).map(f64::from)) {
            let low = v(40.0 + (shift + i) * unit, 216.0 - (row + 1.0) * 48.0);
            let high = low + v(unit - 3.0, 45.0);
            Cap {
                label,
                does: "",
                color: Color::Neutral,
            }
            .draw(&mut c, low, high, 8.6);
            if number.is_empty() {
                continue;
            }
            c.fill(
                rectangle(low + v(1.5, 1.5), high - v(1.5, 1.5)),
                *color,
                0.14,
            );
            sans(
                &mut c,
                v(high.x - 3.5, high.y - 9.0),
                number,
                8.4,
                Anchor::Right,
                *color,
            );
            sans(
                &mut c,
                v(low.midpoint(high).x, low.y + 11.0),
                does,
                7.0,
                Anchor::Center,
                Color::Neutral,
            );
        }
    }
    c.note(
        v(220.0, 10.0),
        "While the space bar is held, this block is the numeric keypad.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

const VIEW: Color = Color::Orbit;
const PUSH: Color = Color::Motion;
const FLY: Color = Color::Frame;
const PROGRAM: Color = Color::Other;
const SHIP: Color = Color::Sun;

/// The rows of the main block: a gap before the key, its label and its width.
const MAIN: [&[(f64, &str, f64)]; 6] = [
    &[
        (0.0, "Esc", 1.0),
        (1.0, "F1", 1.0),
        (0.0, "F2", 1.0),
        (0.0, "F3", 1.0),
        (0.0, "F4", 1.0),
        (0.5, "F5", 1.0),
        (0.0, "F6", 1.0),
        (0.0, "F7", 1.0),
        (0.0, "F8", 1.0),
        (0.5, "F9", 1.0),
        (0.0, "F10", 1.0),
        (0.0, "F11", 1.0),
        (0.0, "F12", 1.0),
    ],
    &[
        (0.0, "`", 1.0),
        (0.0, "1", 1.0),
        (0.0, "2", 1.0),
        (0.0, "3", 1.0),
        (0.0, "4", 1.0),
        (0.0, "5", 1.0),
        (0.0, "6", 1.0),
        (0.0, "7", 1.0),
        (0.0, "8", 1.0),
        (0.0, "9", 1.0),
        (0.0, "0", 1.0),
        (0.0, "-", 1.0),
        (0.0, "=", 1.0),
        (0.0, "Backspace", 2.0),
    ],
    &[
        (0.0, "Tab", 1.5),
        (0.0, "Q", 1.0),
        (0.0, "W", 1.0),
        (0.0, "E", 1.0),
        (0.0, "R", 1.0),
        (0.0, "T", 1.0),
        (0.0, "Y", 1.0),
        (0.0, "U", 1.0),
        (0.0, "I", 1.0),
        (0.0, "O", 1.0),
        (0.0, "P", 1.0),
        (0.0, "[", 1.0),
        (0.0, "]", 1.0),
        (0.0, "\\", 1.5),
    ],
    &[
        (0.0, "Caps Lock", 1.75),
        (0.0, "A", 1.0),
        (0.0, "S", 1.0),
        (0.0, "D", 1.0),
        (0.0, "F", 1.0),
        (0.0, "G", 1.0),
        (0.0, "H", 1.0),
        (0.0, "J", 1.0),
        (0.0, "K", 1.0),
        (0.0, "L", 1.0),
        (0.0, ";", 1.0),
        (0.0, "'", 1.0),
        (0.0, "Enter", 2.25),
    ],
    &[
        (0.0, "Shift: left MFD", 2.25),
        (0.0, "Z", 1.0),
        (0.0, "X", 1.0),
        (0.0, "C", 1.0),
        (0.0, "V", 1.0),
        (0.0, "B", 1.0),
        (0.0, "N", 1.0),
        (0.0, "M", 1.0),
        (0.0, ",", 1.0),
        (0.0, ".", 1.0),
        (0.0, "/", 1.0),
        (0.0, "Shift: right MFD", 2.75),
    ],
    &[
        (0.0, "Ctrl", 1.5),
        (0.0, "Alt", 1.5),
        (1.0, "Space", 7.0),
        (1.0, "Alt", 1.5),
        (0.0, "Ctrl", 1.5),
    ],
];

/// The keys between the main block and the keypad: label, column, row.
const ISLAND: [(&str, f64, f64); 11] = [
    ("PrtSc", 0.0, 0.0),
    ("Ins", 0.0, 1.0),
    ("Home", 1.0, 1.0),
    ("PgUp", 2.0, 1.0),
    ("Del", 0.0, 2.0),
    ("End", 1.0, 2.0),
    ("PgDn", 2.0, 2.0),
    ("↑", 1.0, 3.0),
    ("←", 0.0, 4.0),
    ("↓", 1.0, 4.0),
    ("→", 2.0, 4.0),
];

/// A whole keyboard. `does` gets a label, and "Num ..." for the keys of the keypad.
fn keyboard(
    does: impl Fn(&str) -> (&'static str, Color),
    legend: &[(&str, Color)],
) -> Canvas {
    // As wide as the page, so that the labels can be read when it is printed.
    const WIDTH: f64 = 600.0;
    const UNIT: f64 = 39.6;
    const SIZE: f64 = 8.2;
    let mut c = Canvas::points(WIDTH, 462.0);
    let top = 460.0;
    for (keys, row) in MAIN.into_iter().zip((0..).map(f64::from)) {
        let mut x = 3.0;
        for (gap, label, width) in keys {
            x += gap * UNIT;
            let low = v(x + 0.8, top - (row + 1.0) * UNIT + 0.8);
            let high = v(x + width * UNIT - 0.8, top - row * UNIT - 0.8);
            let (does, color) = does(label);
            Cap { label, does, color }.draw(&mut c, low, high, SIZE);
            x += width * UNIT;
        }
    }
    let top = top - 6.0 * UNIT - 18.0;
    let left = WIDTH - 7.0 * UNIT - 14.0;
    for (label, column, row) in ISLAND {
        let low = v(left + column * UNIT + 0.8, top - (row + 1.0) * UNIT + 0.8);
        let high = low + v(UNIT - 1.6, UNIT - 1.6);
        let (does, color) = does(label);
        Cap { label, does, color }.draw(&mut c, low, high, SIZE);
    }
    let corner = v(left + 3.0 * UNIT + 11.0, top);
    keypad(&mut c, corner, UNIT, SIZE, |label| {
        does(&format!("Num {label}"))
    });
    for ((name, color), row) in legend.iter().zip((0..).map(f64::from)) {
        let y = top - 16.0 - row * 28.0;
        c.fill(rectangle(v(8.0, y - 8.0), v(33.0, y + 8.0)), *color, 0.3);
        sans(&mut c, v(41.0, y), name, 13.0, Anchor::Left, Color::Neutral);
    }
    c
}

/// The keyboard without modifier keys.
pub fn keyboard_plain() -> Canvas {
    let does = |label: &str| match label {
        "F1" => ("inside,|outside", VIEW),
        "F2" => ("follow|mode", VIEW),
        "F3" => ("choose|a ship", PROGRAM),
        "F4" => ("menu|bar", PROGRAM),
        "F6" => ("options", PROGRAM),
        "F8" => ("cockpit|type", VIEW),
        "F9" => ("plane-|tarium", VIEW),
        "R" => ("time|slower", PROGRAM),
        "T" => ("time|faster", PROGRAM),
        "[" => ("pro-|grade", FLY),
        "]" => ("retro-|grade", FLY),
        ";" => ("normal", FLY),
        "'" => ("anti-|normal", FLY),
        "A" => ("hold|altitude", FLY),
        "L" => ("level|horizon", FLY),
        "H" => ("HUD|mode", FLY),
        "Z" => ("zoom|in", VIEW),
        "X" => ("zoom|out", VIEW),
        "," => ("left|brake", PUSH),
        "." => ("right|brake", PUSH),
        "Ins" => ("trim|down", PUSH),
        "Del" => ("trim|up", PUSH),
        "Home" => ("look|ahead", VIEW),
        "PgUp" => ("away,|higher", VIEW),
        "PgDn" => ("closer,|lower", VIEW),
        "↑" | "↓" | "←" | "→" => ("move|panel", VIEW),
        "G" => ("gear", SHIP),
        "B" => ("air-|brake", SHIP),
        "K" => ("nose|cone", SHIP),
        "O" => ("outer|airlock", SHIP),
        "U" => ("roof|hatch", SHIP),
        "D" => ("radiator", SHIP),
        "Num 5" => ("stop|turning", FLY),
        "Num 8" => ("nose|down", PUSH),
        "Num 2" => ("nose|up", PUSH),
        "Num 4" => ("roll|left", PUSH),
        "Num 6" => ("roll|right", PUSH),
        "Num 1" => ("nose|left", PUSH),
        "Num 3" => ("nose|right", PUSH),
        "Num /" => ("turn or|move", PUSH),
        "Num *" => ("engines|off", PUSH),
        "Num −" => ("retro|full", PUSH),
        "Num +" => ("main|full", PUSH),
        "Num 0" => ("hover more", PUSH),
        "Num ." => ("hover|less", PUSH),
        _ => ("", Color::Faint),
    };
    let legend = [
        ("camera and cockpit", VIEW),
        ("engines, thrusters, brakes", PUSH),
        ("autopilots and head-up display", FLY),
        ("program and time", PROGRAM),
        ("the ship's own (Delta-glider)", SHIP),
    ];
    keyboard(does, &legend)
}

/// The keyboard while Ctrl is pressed.
pub fn keyboard_ctrl() -> Canvas {
    let does = |label: &str| match label {
        "F1" => ("camera", PROGRAM),
        "F2" => ("time", PROGRAM),
        "F3" => ("last|ship", PROGRAM),
        "F4" => ("func-|tions", PROGRAM),
        "F5" => ("recorder", PROGRAM),
        "F9" => ("visual|helpers", PROGRAM),
        "Q" => ("quit", PROGRAM),
        "R" => ("HUD|body", FLY),
        "I" => ("info", PROGRAM),
        "P" => ("pause", PROGRAM),
        "S" => ("quick-|save", PROGRAM),
        "D" => ("undock", FLY),
        "H" => ("HUD|on, off", FLY),
        "Z" => ("zoom in|10°", VIEW),
        "X" => ("zoom|out 10°", VIEW),
        "C" => ("record", PROGRAM),
        "M" => ("map", PROGRAM),
        "B" => ("airbrake|in", SHIP),
        "K" => ("retro|doors", SHIP),
        "L" => ("beacons", SHIP),
        "O" => ("inner|airlock", SHIP),
        "Space" => ("the ship's own dialog", SHIP),
        "PrtSc" => ("picture", PROGRAM),
        "↑" | "↓" | "←" | "→" => ("rotate,|panel", VIEW),
        "Num /" => ("thrust.|on, off", PUSH),
        "Num −" => ("main|less", PUSH),
        "Num +" => ("main|more", PUSH),
        "Num 1" | "Num 2" | "Num 3" | "Num 4" | "Num 6" | "Num 8" | "Num 9" => {
            ("one|tenth", PUSH)
        }
        _ => ("", Color::Faint),
    };
    let legend = [
        ("camera and cockpit", VIEW),
        ("engines and thrusters", PUSH),
        ("head-up display and docking", FLY),
        ("program and dialogs", PROGRAM),
        ("the ship's own (Delta-glider)", SHIP),
    ];
    keyboard(does, &legend)
}
