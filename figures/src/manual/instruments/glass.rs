//! The screen of an MFD: text in rows and columns, lines, and the numbers of the callouts.
//!
//! What the instruments show is drawn by the simulator's own code, see [`live`]. Only a few
//! screens that explain the frame itself are drawn here.
//!
//! Positions on the glass are measured in points from its upper left corner, with y pointing
//! down, because that is how the original lays out its screens.

use orbiter_core::glam::DVec2;
use orbiter_core::mfd::CELL;
use orbiter_core::sketch::Sketch;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, v};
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

    pub fn title(&mut self, text: &str) {
        self.text(v(CW / 2.0, 1.0), text, Color::Faint);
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
