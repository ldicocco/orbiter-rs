//! Things that appear in many figures: planets, ships, boxes with text.

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::glam::DVec2;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, steps, unit, v};

/// A planet lit from the direction `sun` (an angle), with its night side darker.
pub fn planet(c: &mut Canvas, center: DVec2, radius: f64, sun: f64) {
    c.disc(center, radius, Color::Planet);
    let night = steps(sun + FRAC_PI_2, sun + FRAC_PI_2 + PI, 48);
    c.fill(
        night.map(|angle| center + unit(angle) * radius),
        Color::Neutral,
        0.45,
    );
}

/// A star with short rays.
pub fn sun(c: &mut Canvas, center: DVec2, radius: f64) {
    c.disc(center, radius, Color::Sun);
    for i in 0..12 {
        let ray = unit(f64::from(i) * PI / 6.0);
        let from = center + ray * (radius + c.pt(3.0));
        c.line(from, from + ray * c.pt(6.0), Color::Sun);
    }
}

/// A winged ship from above, flying in the direction `heading` (an angle), about
/// `length` points long.
pub fn ship(c: &mut Canvas, at: DVec2, heading: f64, length: f64, color: Color) {
    const OUTLINE: [(f64, f64); 10] = [
        (0.55, 0.0),
        (0.3, 0.08),
        (0.05, 0.12),
        (-0.3, 0.42),
        (-0.42, 0.42),
        (-0.4, 0.0),
        (-0.42, -0.42),
        (-0.3, -0.42),
        (0.05, -0.12),
        (0.3, -0.08),
    ];
    let (forward, size) = (unit(heading), c.pt(length));
    let corners = OUTLINE.map(|(x, y)| at + (forward * x + forward.perp() * y) * size);
    c.fill(corners, color, 1.0);
}

/// A winged ship from the side, with its nose in the direction `heading`.
pub fn ship_side(c: &mut Canvas, at: DVec2, heading: f64, length: f64, color: Color) {
    const OUTLINE: [(f64, f64); 9] = [
        (0.55, -0.03),
        (0.32, 0.07),
        (0.1, 0.11),
        (-0.22, 0.1),
        (-0.4, 0.3),
        (-0.48, 0.3),
        (-0.42, 0.08),
        (-0.44, -0.07),
        (0.3, -0.08),
    ];
    let (forward, size) = (unit(heading), c.pt(length));
    let up = if heading.cos() < 0.0 {
        -forward.perp()
    } else {
        forward.perp()
    };
    let corners = OUTLINE.map(|(x, y)| at + (forward * x + up * y) * size);
    c.fill(corners, color, 1.0);
}

/// A box with lines of text, for block diagrams.
pub fn block(c: &mut Canvas, center: DVec2, size: DVec2, lines: &[&str], color: Color) {
    let [low, high] = [center - size / 2.0, center + size / 2.0];
    c.area(rectangle(low, high), color);
    let step = c.pt(16.0);
    let top = center.y + step * (lines.len() as f64 - 1.0) / 2.0;
    for (line, y) in lines.iter().zip((0..).map(|i| top - step * f64::from(i))) {
        c.label(v(center.x, y), line, Anchor::Center, Color::Neutral);
    }
}

/// A heading inside a figure, in bold sans-serif letters.
pub fn heading(c: &mut Canvas, at: DVec2, text: &str) {
    let style = Text {
        font: Font::Sans,
        size: 12.5,
        bold: true,
        ..Text::default()
    };
    c.text(at, text, style);
}
