//! The instruments of the cockpit, drawn as they look in the simulator.

use std::array;

use orbiter_core::camera::{Aperture, View, Viewfinder};
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::hud::{Glass, INKS};
use orbiter_core::mfd::{self, surface};
use orbiter_core::sketch::{Align, Ink, Mark, Sketch, Words};

use crate::canvas::{Anchor, Canvas, Color, Font, Text, v};

/// The side of an MFD's screen, in points.
pub const SCREEN: f64 = 256.0;

/// A multifunction display with its buttons. The screen is `SCREEN` points large and has
/// its lower left corner at `corner`; the frame around it needs 34 points on the left and
/// right, 10 at the top and 26 at the bottom.
pub fn frame(c: &mut Canvas, corner: DVec2, left: [&str; 6], right: [&str; 6]) {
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

/// The colors of the figures for those of the simulator's displays.
fn color_of(ink: Ink) -> Color {
    match ink {
        _ if ink == mfd::GREEN[0] => Color::Phosphor,
        _ if ink == mfd::YELLOW[0] => Color::Amber,
        _ if ink == mfd::WHITE[0] => Color::Paper,
        _ if ink == mfd::RED[0] => Color::Red,
        _ if ink == mfd::GREEN[1] => Color::Frame,
        _ if ink == mfd::YELLOW[1] => Color::Sun,
        _ if ink == surface::BLACK => Color::Glass,
        Ink([red, green, blue]) if red == green && green == blue && red < 100 => {
            Color::Neutral
        }
        _ if ink == surface::TAPE => Color::Orbit,
        _ if ink == surface::SKY => Color::Planet,
        _ if ink == surface::EARTH => Color::Ground,
        _ if ink == surface::BELOW_ZERO => Color::Amber,
        _ => Color::Faint,
    }
}

/// The pieces of a line that are on the screen.
fn visible(points: &[DVec2]) -> Vec<Vec<DVec2>> {
    let mut pieces: Vec<Vec<DVec2>> = Vec::new();
    for line in points.windows(2) {
        let (from, way) = (line[0], line[1] - line[0]);
        // Between these parts of the way, the line is between the edges.
        let [low, high] = [0.0, mfd::SIDE].map(|edge| (edge - from) / way);
        let part = |x: [f64; 2]| if x[0].is_nan() { [0.0, 1.0] } else { x };
        let [x, y] = [part([low.x, high.x]), part([low.y, high.y])];
        let start = x[0].min(x[1]).max(y[0].min(y[1])).max(0.0);
        let end = x[0].max(x[1]).min(y[0].max(y[1])).min(1.0);
        if start >= end {
            continue;
        }
        let [start, end] = [start, end].map(|part| from + way * part);
        match pieces.last_mut() {
            Some(piece) if piece.last() == Some(&start) => piece.push(end),
            _ => pieces.push(vec![start, end]),
        }
    }
    pieces
}

/// What the simulator draws on a screen, with its upper left corner here.
pub fn show(c: &mut Canvas, corner: DVec2, scale: f64, screen: &Sketch) {
    let place = |point: DVec2| corner + v(point.x, -point.y) * scale;
    let is_visible = |point: DVec2| {
        point.cmpge(DVec2::ZERO).all() && point.cmple(DVec2::splat(mfd::SIDE)).all()
    };
    for (ink, mark) in screen.marks() {
        let color = color_of(ink);
        match mark {
            Mark::Line(points) => {
                for piece in visible(points) {
                    c.stroke(piece.into_iter().map(place), color, 1.1, "");
                }
            }
            Mark::Area(corners) if !corners.iter().copied().any(is_visible) => {}
            Mark::Area(corners) => {
                c.fill(corners.iter().copied().map(place), color, 1.0);
            }
            Mark::Words(words) => {
                let style = Text {
                    anchor: match words.align {
                        Align::Begin => Anchor::Left,
                        Align::Middle => Anchor::Center,
                        Align::End => Anchor::Right,
                    },
                    color,
                    font: Font::Mono,
                    // The letters of this font are 0.6 times as wide as its size.
                    size: words.size * Words::ADVANCE / 0.6 * scale,
                    ..Text::default()
                };
                c.text(place(words.at), &words.text, style);
            }
        }
    }
}

/// A display of the simulator with its frame, and with the screen's lower left corner here.
pub fn display(c: &mut Canvas, corner: DVec2, screen: &Sketch, buttons: &[&str]) {
    let label = |number: usize| buttons.get(number).copied().unwrap_or_default();
    frame(
        c,
        corner,
        array::from_fn(label),
        array::from_fn(|number| label(number + 6)),
    );
    show(c, corner + v(0.0, SCREEN), 1.0, screen);
}

/// The size of the pilot's window in a figure, in points.
pub const WINDOW: DVec2 = v(440.0, 300.0);

/// The window has more pixels than the figure has points.
const PIXELS: f64 = 1.6;

/// The glass of a pilot who looks straight ahead.
pub fn glass(view: View) -> Glass {
    Glass {
        finder: Viewfinder {
            view,
            aperture: Aperture::new(f64::to_radians(25.0)),
            size: (WINDOW * PIXELS).into(),
        },
        nose: view.attitude * DVec3::Z,
        ink: INKS[0],
    }
}

/// Draws what the simulator draws on the glass.
pub fn show_glass(c: &mut Canvas, sketch: &Sketch) {
    for (_, stroke) in sketch.strokes() {
        let points = stroke.into_iter().map(|point| {
            let point = point / PIXELS;
            v(point.x, WINDOW.y - point.y)
        });
        c.stroke(points, Color::Phosphor, 1.1, "");
    }
}
