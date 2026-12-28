//! The instruments of the cockpit, drawn as they look in the simulator.

use orbiter_core::glam::DVec2;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, v};

/// The side of an MFD's screen, in points.
pub const SCREEN: f64 = 256.0;

/// A multifunction display with its buttons. The screen is `SCREEN` points large and has
/// its lower left corner at `corner`; the frame around it needs 34 points on the left and
/// right, 10 at the top and 26 at the bottom.
pub fn mfd(c: &mut Canvas, corner: DVec2, left: [&str; 6], right: [&str; 6]) {
    let size = v(SCREEN, SCREEN);
    c.panel(
        corner - v(34.0, 26.0),
        corner + size + v(34.0, 10.0),
        Color::Neutral,
        Color::Neutral,
    );
    c.panel(corner, corner + size, Color::Glass, Color::Glass);
    let columns = [(corner.x - 17.0, left), (corner.x + SCREEN + 17.0, right)];
    for (x, labels) in columns {
        for (label, row) in labels.iter().zip((0..).map(f64::from)) {
            let center = v(x, corner.y + SCREEN - 26.0 - row * 38.0);
            button(c, center, label);
        }
    }
    for (label, x) in ["PWR", "SEL", "MNU"].iter().zip([40.0, 128.0, 216.0]) {
        button(c, corner + v(x, -13.0), label);
    }
}

/// A button with a label of up to three letters.
pub fn button(c: &mut Canvas, center: DVec2, label: &str) {
    let half = v(13.0, 8.0);
    c.panel(center - half, center + half, Color::Glass, Color::Faint);
    let style = Text {
        color: Color::Paper,
        font: Font::Mono,
        size: 9.0,
        bold: true,
        ..Text::default()
    };
    c.text(center, label, style);
}

/// A line of text on the glass. `at` is the left end, measured from the lower left corner
/// of the canvas.
pub fn reading(c: &mut Canvas, at: DVec2, text: &str, color: Color) {
    let style = Text {
        anchor: Anchor::Left,
        color,
        font: Font::Mono,
        size: 10.5,
        ..Text::default()
    };
    c.text(at, text, style);
}
