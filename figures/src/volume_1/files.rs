//! Orbiter's text files.

use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, v};

/// A line of a file, and what the parser remembers of it.
pub fn line() -> Canvas {
    const LINE: &str = "\tSize = 6.37101e6 ; mean radius";
    const CELL: f64 = 15.0;
    let mut c = Canvas::points(560.0, 190.0);
    let x = |index: usize| 44.0 + CELL * index as f64;
    let y = 112.0;
    let mono = |color| Text {
        font: Font::Mono,
        size: 14.0,
        color,
        ..Text::default()
    };
    let end_of_content = LINE.find(';').unwrap_or(LINE.len());
    c.fill(
        rectangle(v(x(0), y - 13.0), v(x(LINE.len()), y + 13.0)),
        Color::Faint,
        0.35,
    );
    for (index, letter) in LINE.chars().enumerate() {
        let color = match index < end_of_content {
            true => Color::Neutral,
            false => Color::Faint,
        };
        let shown = match letter {
            '\t' => "→".to_owned(),
            ' ' => "·".to_owned(),
            other => other.to_string(),
        };
        c.text(v(x(index) + CELL / 2.0, y), &shown, mono(color));
    }
    let mut bracket = |part: &str, height: f64, name: &str, color| {
        let from = LINE.find(part).unwrap_or_default();
        let [left, right] = [x(from) + 1.5, x(from + part.len()) - 1.5];
        let edge = y + 15.0 * height.signum();
        let corners = [
            v(left, edge),
            v(left, y + height),
            v(right, y + height),
            v(right, edge),
        ];
        c.stroke(corners, color, 1.4, "");
        let at = v((left + right) / 2.0, y + height + 11.0 * height.signum());
        c.text(
            at,
            name,
            Text {
                size: 12.0,
                ..mono(color)
            },
        );
    };
    bracket("Size = 6.37101e6", 34.0, "line.text", Color::Frame);
    bracket("Size", -32.0, "key", Color::Orbit);
    bracket("6.37101e6", -32.0, "value", Color::Motion);
    c.note(
        v(x(end_of_content) + 90.0, y + 45.0),
        "the comment is left out",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        v(280.0, 32.0),
        "Three slices of the same text. Nothing is copied.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}
