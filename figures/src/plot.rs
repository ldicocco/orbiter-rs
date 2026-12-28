//! Diagrams with two axes.

use orbiter_core::glam::DVec2;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, steps, v};

/// One axis: its name, its range and where its numbers are.
#[derive(Clone, Copy, Debug)]
pub struct Axis {
    name: &'static str,
    from: f64,
    to: f64,
    /// The distance between numbers, or `None` for powers of ten.
    step: Option<f64>,
}

impl Axis {
    pub const fn linear(name: &'static str, [from, to]: [f64; 2], step: f64) -> Self {
        Self {
            name,
            from,
            to,
            step: Some(step),
        }
    }

    /// A logarithmic axis between two powers of ten, given by their exponents.
    pub const fn log(name: &'static str, [from, to]: [i32; 2]) -> Self {
        Self {
            name,
            from: from as f64,
            to: to as f64,
            step: None,
        }
    }

    /// Where a value is, from 0 to 1.
    fn fraction(&self, value: f64) -> f64 {
        let value = if self.step.is_some() {
            value
        } else {
            value.log10()
        };
        (value - self.from) / (self.to - self.from)
    }

    /// The numbers on the axis: their places from 0 to 1, and their texts. An axis that is
    /// shorter than its step has none.
    fn ticks(&self) -> Vec<(f64, String)> {
        let span = self.to - self.from;
        if self.step.is_some_and(|step| step > span) {
            return Vec::new();
        }
        // At most ten powers of ten get a number.
        let step = self.step.unwrap_or_else(|| (span / 10.0).ceil());
        let count = (span / step + 1e-9).floor() as u32;
        (0..=count)
            .map(|i| {
                let value = self.from + step * f64::from(i);
                let text = match self.step {
                    Some(step) => {
                        let decimals = (0..6).find(|d| {
                            let scaled = step * 10f64.powi(*d);
                            (scaled - scaled.round()).abs() < 1e-6
                        });
                        format!("{value:.*}", decimals.unwrap_or(6) as usize)
                    }
                    None if value == 0.0 => "1".to_owned(),
                    None if value == 1.0 => "10".to_owned(),
                    None => format!("10^{{{value:.0}}}"),
                };
                ((value - self.from) / span, text.replace('-', "−"))
            })
            .collect()
    }
}

/// A diagram. Its methods take positions in the units of its axes.
pub struct Plot {
    canvas: Canvas,
    x: Axis,
    y: Axis,
    low: DVec2,
    size: DVec2,
}

impl Plot {
    /// A diagram of the usual size, as wide as the text of the book.
    pub fn new(x: Axis, y: Axis) -> Self {
        Self::sized(x, y, v(560.0, 300.0))
    }

    /// A diagram on a canvas of `size` points.
    pub fn sized(x: Axis, y: Axis, size: DVec2) -> Self {
        let low = v(64.0, 46.0);
        let mut plot = Self {
            canvas: Canvas::points(size.x, size.y),
            x,
            y,
            low,
            size: size - low - v(18.0, 18.0),
        };
        plot.draw_axes();
        plot
    }

    fn draw_axes(&mut self) {
        let (low, high) = (self.low, self.low + self.size);
        let small = Text {
            size: 11.5,
            ..Text::default()
        };
        for (place, text) in self.x.ticks() {
            let x = low.x + place * self.size.x;
            self.canvas
                .stroke([v(x, low.y), v(x, high.y)], Color::Faint, 0.6, "");
            self.canvas.text(v(x, low.y - 12.0), &text, small);
        }
        for (place, text) in self.y.ticks() {
            let y = low.y + place * self.size.y;
            self.canvas
                .stroke([v(low.x, y), v(high.x, y)], Color::Faint, 0.6, "");
            let right = Text {
                anchor: Anchor::Right,
                ..small
            };
            self.canvas.text(v(low.x - 6.0, y), &text, right);
        }
        let mut frame = rectangle(low, high).to_vec();
        frame.push(low);
        self.canvas.stroke(frame, Color::Neutral, 0.9, "");
        let name = Text {
            size: 12.5,
            font: Font::Math,
            ..Text::default()
        };
        let middle = low + self.size / 2.0;
        self.canvas.text(v(middle.x, 14.0), self.x.name, name);
        let upright = Text {
            turn: std::f64::consts::FRAC_PI_2,
            ..name
        };
        self.canvas.text(v(14.0, middle.y), self.y.name, upright);
    }

    /// The place on the canvas, in points.
    pub fn at(&self, x: f64, y: f64) -> DVec2 {
        self.low + v(self.x.fraction(x), self.y.fraction(y)) * self.size
    }

    fn visible(&self, x: f64, y: f64) -> bool {
        let inside = |fraction: f64| (-1e-6..=1.0 + 1e-6).contains(&fraction);
        inside(self.x.fraction(x)) && inside(self.y.fraction(y))
    }

    /// A curve through points; it is interrupted where it leaves the diagram.
    pub fn curve(
        &mut self,
        points: impl IntoIterator<Item = (f64, f64)>,
        color: Color,
    ) {
        self.stroke(points, color, 1.8, "");
    }

    pub fn dashed(
        &mut self,
        points: impl IntoIterator<Item = (f64, f64)>,
        color: Color,
    ) {
        self.stroke(points, color, 1.2, "5 4");
    }

    fn stroke(
        &mut self,
        points: impl IntoIterator<Item = (f64, f64)>,
        color: Color,
        width: f64,
        dashes: &str,
    ) {
        let places: Vec<_> = points
            .into_iter()
            .map(|(x, y)| self.visible(x, y).then(|| self.at(x, y)))
            .collect();
        for piece in places
            .split(Option::is_none)
            .filter(|piece| piece.len() > 1)
        {
            self.canvas
                .stroke(piece.iter().flatten().copied(), color, width, dashes);
        }
    }

    /// The graph of a function over the whole width.
    pub fn function(&mut self, f: impl Fn(f64) -> f64, color: Color) {
        let value = |x: f64| {
            if self.x.step.is_some() {
                x
            } else {
                10f64.powf(x)
            }
        };
        let points: Vec<_> = steps(self.x.from, self.x.to, 400)
            .map(value)
            .map(|x| (x, f(x)))
            .collect();
        self.curve(points, color);
    }

    pub fn dot(&mut self, x: f64, y: f64, color: Color) {
        self.canvas.dot(self.at(x, y), color);
    }

    /// A label next to a point, moved by some points.
    pub fn label(
        &mut self,
        [x, y]: [f64; 2],
        offset: DVec2,
        text: &str,
        style: (Anchor, Color),
    ) {
        let at = self.at(x, y) + offset;
        self.canvas.note(at, text, style.0, style.1);
    }

    /// The canvas, for whatever the diagram cannot do itself. Its units are points.
    pub fn canvas(&mut self) -> &mut Canvas {
        &mut self.canvas
    }

    pub fn finish(self) -> Canvas {
        self.canvas
    }
}
