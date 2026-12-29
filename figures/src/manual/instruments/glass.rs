//! The screen of an MFD: text in rows and columns, lines, and the numbers of the callouts.
//!
//! The modes that work are drawn by the simulator's own code, see [`live`]. The others are
//! drawn here, as they will look.
//!
//! Positions on the glass are measured in points from its upper left corner, with y pointing
//! down, because that is how the original lays out its screens.

use orbiter_core::glam::DVec2;
use orbiter_core::mfd::CELL;
use orbiter_core::sketch::Sketch;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, ring, v};
use crate::instruments::{SCREEN, display, frame};

/// The width of a character, and the height of a line of text.
pub const CW: f64 = 6.3;
pub const CH: f64 = 12.0;

/// Main color, main color darkened, second color, light and dark grey.
pub const GREEN: Color = Color::Phosphor;
pub const DIM: Color = Color::Frame;
pub const YELLOW: Color = Color::Amber;
pub const WHITE: Color = Color::Paper;
pub const GREY: Color = Color::Ground;

pub struct Glass<'a> {
    canvas: &'a mut Canvas,
    /// The upper left corner of the glass on the canvas.
    corner: DVec2,
}

/// An MFD as wide as the text of the manual: the labels of its twelve buttons, the left
/// column first, and what is on the glass.
pub fn screen(labels: [&str; 12], draw: impl FnOnce(&mut Glass)) -> Canvas {
    let mut canvas = Canvas::points(440.0, 300.0);
    let low = v(92.0, 30.0);
    let column = |first: usize| std::array::from_fn(|row| labels[first + row]);
    frame(&mut canvas, low, column(0), column(6));
    draw(&mut Glass {
        canvas: &mut canvas,
        corner: low + v(0.0, SCREEN),
    });
    canvas
}

/// A screen that the simulator itself has drawn, with callouts on it.
pub fn live(labels: &[&str], sketch: &Sketch, mark: impl FnOnce(&mut Glass)) -> Canvas {
    let mut canvas = Canvas::points(440.0, 300.0);
    let low = v(92.0, 30.0);
    display(&mut canvas, low, sketch, labels);
    mark(&mut Glass {
        canvas: &mut canvas,
        corner: low + v(0.0, SCREEN),
    });
    canvas
}

/// A place on such a screen, counted in letters and rows.
pub fn cell(column: f64, row: f64) -> DVec2 {
    v(column, row + 0.5) * CELL
}

impl Glass<'_> {
    fn place(&self, at: DVec2) -> DVec2 {
        self.corner + v(at.x, -at.y)
    }

    fn styled(&mut self, at: DVec2, text: &str, style: Text) {
        let place = self.place(at);
        self.canvas.text(place, text, style);
    }

    /// Text of the usual size. `at` is the upper left corner of its first letter's cell.
    pub fn text(&mut self, at: DVec2, text: &str, color: Color) {
        let blanks = text.len() - text.trim_start().len();
        let style = Text {
            anchor: Anchor::Left,
            color,
            font: Font::Mono,
            size: 10.5,
            ..Text::default()
        };
        let first = at + v(blanks as f64 * CW, CH / 2.0);
        self.styled(first, text.trim(), style);
    }

    /// Text in small letters, with its vertical middle at the position.
    pub fn small(&mut self, at: DVec2, text: &str, anchor: Anchor, color: Color) {
        let style = Text {
            anchor,
            color,
            font: Font::Sans,
            size: 8.5,
            ..Text::default()
        };
        self.styled(at, text, style);
    }

    pub fn title(&mut self, text: &str) {
        self.text(v(CW / 2.0, 1.0), text, Color::Faint);
    }

    pub fn stroke(
        &mut self,
        points: impl IntoIterator<Item = DVec2>,
        color: Color,
        width: f64,
        dashes: &str,
    ) {
        let places: Vec<_> = points.into_iter().map(|p| self.place(p)).collect();
        self.canvas.stroke(places, color, width, dashes);
    }

    pub fn line(&mut self, from: DVec2, to: DVec2, color: Color) {
        self.stroke([from, to], color, 1.1, "");
    }

    pub fn thin(&mut self, from: DVec2, to: DVec2, color: Color) {
        self.stroke([from, to], color, 0.7, "");
    }

    pub fn circle(&mut self, center: DVec2, radius: f64, color: Color, width: f64) {
        self.stroke(ring(center, radius), color, width, "");
    }

    pub fn area(
        &mut self,
        corners: impl IntoIterator<Item = DVec2>,
        color: Color,
        opacity: f64,
    ) {
        let places: Vec<_> = corners.into_iter().map(|p| self.place(p)).collect();
        self.canvas.fill(places, color, opacity);
    }

    /// The outline of a rectangle.
    pub fn frame(&mut self, low: DVec2, high: DVec2, color: Color) {
        let corners = rectangle(low, high);
        self.stroke(corners.into_iter().chain([low]), color, 1.0, "");
    }

    /// The number of a callout. It belongs to the figure, not to the instrument.
    pub fn mark(&mut self, number: u32, at: DVec2) {
        let place = self.place(at);
        callout(self.canvas, place, number);
    }
}

/// The numbered disc of a callout, in a color that no instrument uses.
pub fn callout(canvas: &mut Canvas, at: DVec2, number: u32) {
    canvas.disc(at, canvas.pt(6.2), Color::Cyan);
    let style = Text {
        color: Color::Glass,
        font: Font::Sans,
        size: 8.5,
        bold: true,
        ..Text::default()
    };
    canvas.text(at, &number.to_string(), style);
}

/// A number as the instruments write it: a blank or a minus, as many digits as asked for,
/// and a letter for thousands, millions and so on.
pub fn number(value: f64, digits: usize) -> String {
    let size = value.abs();
    let (scaled, letter) = match size {
        _ if size < 1e3 => (size, ""),
        _ if size < 1e6 => (size / 1e3, "k"),
        _ if size < 1e9 => (size / 1e6, "M"),
        _ if size < 1e12 => (size / 1e9, "G"),
        _ => (size / 1e12, "T"),
    };
    let decimals = match scaled {
        _ if scaled < 10.0 && !letter.is_empty() => digits - 1,
        _ if scaled < 100.0 => digits - 2,
        _ => digits - 3,
    };
    let sign = if value < 0.0 { '-' } else { ' ' };
    format!("{sign}{scaled:.decimals$}{letter}")
}

/// Four digits, as nearly everywhere.
pub fn four(value: f64) -> String {
    number(value, 4)
}

/// The bright color, unless something is not as it should be.
pub fn good_or_bad(good: bool) -> Color {
    if good { GREEN } else { Color::Red }
}
