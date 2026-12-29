//! What the figures of the missions have in common: screens with readings, timelines.

use orbiter_core::glam::DVec2;
use orbiter_core::mfd::CELL;
use orbiter_core::sketch::Sketch;

use super::flight::Shape;
use crate::canvas::{Anchor, Canvas, Color, Font, Text, ring, steps, unit, v};
use crate::instruments::{self, SCREEN};

/// The width of a letter and the height of a line on the glass, in points.
const LETTER: f64 = 6.33;
const LINE: f64 = 12.7;

/// The glass of an MFD on a canvas. Columns and lines count from the upper left corner.
#[derive(Clone, Copy)]
pub struct Screen {
    corner: DVec2,
    /// The first letter of the first line, from the upper left corner, y downward.
    first: DVec2,
    /// The width of a letter and the height of a line.
    cell: DVec2,
}

impl Screen {
    /// A canvas with one MFD and room for remarks beside it: on the side of the readings
    /// that they explain.
    pub fn alone(
        remarks: Anchor,
        title: &str,
        buttons: [&[&'static str]; 2],
    ) -> (Canvas, Self) {
        let mut c = Canvas::points(560.0, SCREEN + 46.0);
        let screen = Self::new(&mut c, Self::beside(remarks), title, buttons);
        (c, screen)
    }

    /// The same with what the simulator itself draws.
    pub fn live(remarks: Anchor, labels: &[&str], sketch: &Sketch) -> (Canvas, Self) {
        let mut c = Canvas::points(560.0, SCREEN + 46.0);
        let corner = Self::beside(remarks);
        instruments::display(&mut c, corner, sketch, labels);
        let screen = Self {
            corner,
            first: v(0.0, CELL.y / 2.0),
            cell: CELL,
        };
        (c, screen)
    }

    /// The lower left corner of a screen with room for remarks.
    fn beside(remarks: Anchor) -> DVec2 {
        let left = match remarks {
            Anchor::Left => 560.0 - 38.0 - SCREEN,
            _ => 38.0,
        };
        v(left, 31.0)
    }

    pub fn new(
        c: &mut Canvas,
        corner: DVec2,
        title: &str,
        buttons: [&[&'static str]; 2],
    ) -> Self {
        let column = |labels: &[&'static str]| {
            std::array::from_fn(|i| labels.get(i).copied().unwrap_or_default())
        };
        instruments::frame(c, corner, column(buttons[0]), column(buttons[1]));
        let screen = Self {
            corner,
            first: v(4.0, 9.0),
            cell: v(LETTER, LINE),
        };
        screen.text(c, [0.0, 0.0], title, Color::Paper);
        screen
    }

    /// The left end of a line of text.
    pub fn place(self, [column, line]: [f64; 2]) -> DVec2 {
        let at = self.first + v(column, line) * self.cell;
        self.corner + v(at.x, SCREEN - at.y)
    }

    /// A point of the glass, in points from its middle.
    pub fn middle(self, offset: DVec2) -> DVec2 {
        self.corner + v(SCREEN, SCREEN) / 2.0 + offset
    }

    pub fn text(self, c: &mut Canvas, at: [f64; 2], text: &str, color: Color) {
        instruments::reading(c, self.place(at), text, color);
    }

    /// Several lines below each other.
    pub fn lines<S: AsRef<str>>(
        self,
        c: &mut Canvas,
        [column, line]: [f64; 2],
        lines: &[S],
        color: Color,
    ) {
        for (text, row) in lines.iter().zip((0..).map(f64::from)) {
            self.text(c, [column, line + row], text.as_ref(), color);
        }
    }

    /// A remark beside the frame, with a thin line to a reading.
    pub fn remark(self, c: &mut Canvas, at: [f64; 2], y: f64, lines: &[&str]) {
        self.point(c, self.place(at), y, lines);
    }

    /// The same for any point of the canvas.
    pub fn point(self, c: &mut Canvas, from: DVec2, y: f64, lines: &[&str]) {
        let (to, anchor, side) = if self.corner.x > 100.0 {
            (self.corner.x - 44.0, Anchor::Right, -1.0)
        } else {
            (self.corner.x + SCREEN + 44.0, Anchor::Left, 1.0)
        };
        c.stroke([from, v(to - 6.0 * side, y), v(to, y)], Color::Sun, 1.0, "");
        c.disc(from, 2.0, Color::Sun);
        for (text, row) in lines.iter().zip((0..).map(f64::from)) {
            c.note(
                v(to + 5.0 * side, y - row * 14.0),
                text,
                anchor,
                Color::Neutral,
            );
        }
    }

    /// An orbit as the MFDs draw it: the ellipse, a line to the ship, a filled mark at the
    /// lowest and an open one at the highest point. `turn` is the direction of the
    /// periapsis and `scale` the points per meter.
    pub fn orbit(
        self,
        c: &mut Canvas,
        shape: Shape,
        [turn, anomaly]: [f64; 2],
        scale: f64,
        color: Color,
    ) {
        let at =
            |angle: f64| self.middle(unit(turn + angle) * shape.radius(angle) * scale);
        c.stroke(
            steps(0.0, std::f64::consts::TAU, 160).map(at),
            color,
            1.3,
            "",
        );
        c.stroke([self.middle(DVec2::ZERO), at(anomaly)], color, 1.3, "");
        c.disc(at(0.0), 3.2, color);
        let apoapsis = at(std::f64::consts::PI);
        c.disc(apoapsis, 3.2, Color::Glass);
        c.stroke(ring(apoapsis, 3.2), color, 1.2, "");
    }
}

/// A number as the instruments write it, with `precision` digits and k, M or G. A
/// positive number has a blank where the sign would be.
pub fn digits(value: f64, precision: usize) -> String {
    let size = value.abs();
    let (scaled, unit) = match size {
        _ if size < 1e3 => (value, ""),
        _ if size < 1e6 => (value / 1e3, "k"),
        _ if size < 1e9 => (value / 1e6, "M"),
        _ => (value / 1e9, "G"),
    };
    // Three digits before the point leave fewer behind it.
    let before = match scaled.abs() {
        s if s < 10.0 => 1,
        s if s < 100.0 => 2,
        _ => 3,
    };
    let before = if size < 100.0 { 2 } else { before };
    let sign = if value < 0.0 { "-" } else { " " };
    format!("{sign}{:.*}{unit}", precision - before, scaled.abs())
}

/// What happens at a point of a timeline.
#[derive(Clone, Copy)]
pub enum Kind {
    /// The engines run.
    Burn,
    /// The ship coasts, or somebody reads an instrument.
    Coast,
    /// Contact: with the ground or a station.
    Contact,
}

/// The events of a flight in order, at equal distances; the times are written above, what
/// happens below. A row holds five events.
pub fn timeline(events: &[(&str, &[&str], Kind)]) -> Canvas {
    const ROW: f64 = 5.0;
    const HEIGHT: f64 = 92.0;
    let rows = (events.len() as f64 / ROW).ceil();
    let mut c = Canvas::points(560.0, rows * HEIGHT + 6.0);
    let place = |i: usize| {
        let i = i as f64;
        let row = (i / ROW).floor();
        v(58.0 + (i - row * ROW) * 111.0, (rows - row) * HEIGHT - 30.0)
    };
    for i in 1..events.len() {
        let (from, to) = (place(i - 1), place(i));
        if from.y == to.y {
            c.line(from, to, Color::Faint);
        } else {
            // The rest of the row, and the beginning of the next.
            c.arrow(from, from + v(50.0, 0.0), Color::Faint);
            c.line(to - v(50.0, 0.0), to, Color::Faint);
        }
    }
    for (i, (when, what, kind)) in events.iter().enumerate() {
        let at = place(i);
        let color = match kind {
            Kind::Burn => Color::Motion,
            Kind::Coast => Color::Orbit,
            Kind::Contact => Color::Frame,
        };
        c.disc(at, 6.0, color);
        let style = Text {
            font: Font::Sans,
            size: 11.0,
            bold: true,
            color,
            ..Text::default()
        };
        c.text(at + v(0.0, 18.0), when, style);
        for (text, row) in what.iter().zip((0..).map(f64::from)) {
            let below = at - v(0.0, 18.0 + row * 13.5);
            c.note(below, text, Anchor::Center, Color::Neutral);
        }
    }
    c
}
