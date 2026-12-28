//! Chapter 14: the MFD itself, its pages and its keys.

use std::array;

use orbiter_core::glam::DVec2;

use super::glass::{self, CH, CW, GREEN, GREY, callout};
use crate::canvas::{Anchor, Canvas, Color, Font, Text, v};
use crate::instruments::SCREEN;
use crate::shapes::heading;

/// The modes in the order of the original, with their keys.
const MODES: [(&str, char); 10] = [
    ("Orbit", 'O'),
    ("Surface", 'S'),
    ("Map", 'M'),
    ("HSI", 'H'),
    ("VOR/VTOL", 'L'),
    ("Docking", 'D'),
    ("Align Planes", 'A'),
    ("Sync Orbit", 'Y'),
    ("Transfer", 'X'),
    ("COM/NAV", 'C'),
];

/// The height of the middle of a button beside the glass, from the top of the glass.
fn button_row(row: usize) -> f64 {
    26.0 + 38.0 * row as f64
}

/// Text at the left or the right edge of the glass, beside a button.
fn edge(slot: usize, text: &str) -> f64 {
    if slot < 6 {
        CW / 2.0
    } else {
        SCREEN - CW * (text.chars().count() as f64 + 0.5)
    }
}

/// The page on which the pilot chooses a mode.
pub fn selection() -> Canvas {
    let names: [String; 12] = array::from_fn(|slot| {
        let name = MODES.get(slot).map_or("", |(name, _)| *name);
        name.chars().take(3).collect::<String>().to_uppercase()
    });
    glass::screen(array::from_fn(|slot| names[slot].as_str()), |g| {
        g.title("MODE SELECT");
        for (slot, (name, key)) in MODES.into_iter().enumerate() {
            let y = button_row(slot % 6) - CH;
            let key = format!("[LShift-{key}]");
            g.text(v(edge(slot, name), y), name, GREEN);
            g.text(v(edge(slot, &key), y + CH), &key, GREY);
        }
    })
}

/// The page that explains the buttons of the current mode: here of the Orbit MFD.
pub fn menu() -> Canvas {
    let buttons = [
        ("REF", ["Orbit reference", ""], 'R'),
        ("AR", ["Auto reference", ""], 'A'),
        ("TGT", ["Select target", ""], 'T'),
        ("NT", ["Unselect target", ""], 'N'),
        ("MOD", ["Display mode", ""], 'M'),
        ("FRM", ["Reference frame", "ECL/EQU"], 'F'),
        ("PRJ", ["Projection plane", ""], 'P'),
        ("DST", ["Distance display", "Radius/Altitude"], 'D'),
        ("HUD", ["Copy data to HUD", ""], 'H'),
    ];
    let label = |slot: usize| buttons.get(slot).map_or("", |(label, ..)| *label);
    glass::screen(array::from_fn(label), |g| {
        g.title("MFD MENU");
        for (slot, (_, lines, key)) in buttons.into_iter().enumerate() {
            let lines = lines.into_iter().filter(|line| !line.is_empty());
            let up = if lines.clone().count() == 2 { 1.5 } else { 1.0 };
            let y = button_row(slot % 6) - up * CH;
            let key = format!("[LShift-{key}]");
            let mut at = y;
            for line in lines {
                g.text(v(edge(slot, line), at), line, GREEN);
                at += CH;
            }
            g.text(v(edge(slot, &key), at), &key, GREY);
        }
    })
}

/// The parts of an MFD.
pub fn parts() -> Canvas {
    let labels = [
        "REF", "SRC", "TGT", "NT", "HTO", "NUM", "UPD", "STP", "EJ-", "EJ+", "DV-",
        "DV+",
    ];
    let mut c = glass::screen(labels, |g| {
        g.title("Transfer");
        for (text, y, color) in [
            ("the screen of the mode", 0.40, GREEN),
            ("(here the Transfer MFD,", 0.47, GREY),
            ("whose buttons have", 0.53, GREY),
            ("a second page)", 0.59, GREY),
        ] {
            let x = (SCREEN - text.len() as f64 * CW) / 2.0;
            g.text(v(x, y * SCREEN), text, color);
        }
    });

    for (number, at) in [
        (1, v(156.0, 278.5)),
        (2, v(48.0, 260.0)),
        (3, v(392.0, 260.0)),
        (4, v(110.0, 17.0)),
        (5, v(198.0, 17.0)),
        (6, v(286.0, 17.0)),
    ] {
        callout(&mut c, at, number);
    }
    c
}

/// A key of a keyboard with its text.
fn key(c: &mut Canvas, low: DVec2, width: f64, text: &str, color: Color) {
    let high = low + v(width, 20.0);
    c.panel(low, high, Color::Paper, color);
    let style = Text {
        color,
        font: Font::Sans,
        size: if text.chars().count() > 1 { 8.0 } else { 10.0 },
        bold: true,
        ..Text::default()
    };
    c.text(low + v(width / 2.0, 10.0), text, style);
}

/// The keyboard: which Shift key speaks to which MFD, and the letters of the modes.
pub fn keyboard() -> Canvas {
    let mut c = Canvas::new(v(-14.0, 0.0), v(440.0, 186.0), 1.0);
    let rows: [(&str, f64); 4] = [
        ("`1234567890-=", 28.0),
        ("QWERTYUIOP[]", 65.0),
        ("ASDFGHJKL;'", 72.0),
        ("ZXCVBNM,./", 85.0),
    ];
    for ((letters, left), row) in rows.into_iter().zip((0..).map(f64::from)) {
        let y = 100.0 - 24.0 * row;
        for (letter, column) in letters.chars().zip((0..).map(f64::from)) {
            let is_mode = MODES.iter().any(|(_, key)| *key == letter);
            let color = if is_mode {
                Color::Frame
            } else if letter == '`' {
                Color::Motion
            } else {
                Color::Neutral
            };
            let at = v(left + 25.0 * column, y);
            key(&mut c, at, 22.0, &letter.to_string(), color);
        }
    }
    for (at, width, text) in [
        (v(28.0, 124.0), 22.0, "Esc"),
        (v(78.0, 124.0), 22.0, "F1"),
        (v(103.0, 124.0), 22.0, "F2"),
    ] {
        key(&mut c, at, width, text, Color::Motion);
    }
    key(&mut c, v(28.0, 28.0), 54.0, "left Shift", Color::Orbit);
    key(&mut c, v(335.0, 28.0), 68.0, "right Shift", Color::Orbit);
    for (at, text, anchor, color) in [
        (v(28.0, 12.0), "the left MFD", Anchor::Left, Color::Orbit),
        (v(403.0, 12.0), "the right MFD", Anchor::Right, Color::Orbit),
        (v(39.0, 156.0), "PWR", Anchor::Center, Color::Motion),
        (v(84.0, 156.0), "SEL", Anchor::Center, Color::Motion),
        (v(114.0, 170.0), "next page", Anchor::Center, Color::Motion),
        (v(8.0, 110.0), "MNU", Anchor::Center, Color::Motion),
    ] {
        c.note(at, text, anchor, color);
    }
    c.stroke([v(114.0, 163.0), v(114.0, 147.0)], Color::Motion, 0.8, "");
    c.note(
        v(403.0, 156.0),
        "green: the ten modes, after SEL",
        Anchor::Right,
        Color::Frame,
    );
    c
}

/// The way from page to page with the three buttons at the bottom.
pub fn pages() -> Canvas {
    let mut c = Canvas::points(440.0, 170.0);
    let size = v(92.0, 62.0);
    let mut page = |low: DVec2, title: &str, lines: [&str; 2]| {
        c.panel(low, low + size, Color::Glass, Color::Neutral);
        let center = low + size / 2.0;
        let mut write = |y: f64, text: &str, color: Color| {
            let style = Text {
                color,
                font: Font::Mono,
                size: 8.5,
                ..Text::default()
            };
            c.text(center + v(0.0, y), text, style);
        };
        write(20.0, title, Color::Paper);
        write(0.0, lines[0], GREEN);
        write(-14.0, lines[1], GREEN);
    };
    page(v(174.0, 54.0), "a mode", ["its screen,", "its buttons"]);
    page(v(12.0, 54.0), "MODE SELECT", ["the names of", "all modes"]);
    page(v(336.0, 54.0), "MFD MENU", ["what every", "button does"]);
    for (from, to, text) in [
        (v(170.0, 98.0), v(108.0, 98.0), "SEL"),
        (v(108.0, 72.0), v(170.0, 72.0), "a mode"),
        (v(270.0, 98.0), v(332.0, 98.0), "MNU"),
        (v(332.0, 72.0), v(270.0, 72.0), "a function"),
    ] {
        c.arrow(from, to, Color::Motion);
        let above = if from.y > 80.0 { 10.0 } else { -11.0 };
        let middle = from.midpoint(to) + v(0.0, above);
        c.note(middle, text, Anchor::Center, Color::Motion);
    }
    heading(&mut c, v(220.0, 152.0), "SEL and MNU");
    let foot = "SEL or MNU again: the next page, and after the last page back";
    c.note(v(220.0, 26.0), foot, Anchor::Center, Color::Neutral);
    c
}
