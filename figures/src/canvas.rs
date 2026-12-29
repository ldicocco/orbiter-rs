//! A small SVG writer.
//!
//! Positions are points of the plane in the figure's own units, with y pointing up. Numbers
//! are rounded to two decimals, so that the files are the same on every machine.

use std::f64::consts::TAU;
use std::fmt::{self, Write};

use orbiter_core::glam::{DVec2, Vec2Swizzles};

/// Short for a point, because figures are full of them.
pub const fn v(x: f64, y: f64) -> DVec2 {
    DVec2::new(x, y)
}

/// The unit vector at an angle from the x axis, in radians.
pub fn unit(angle: f64) -> DVec2 {
    DVec2::from_angle(angle)
}

/// `count + 1` numbers from `from` to `to`, both included.
pub fn steps(from: f64, to: f64, count: u32) -> impl Iterator<Item = f64> + Clone {
    (0..=count).map(move |i| from + (to - from) * f64::from(i) / f64::from(count))
}

/// The colors of the books, one per kind of thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    /// Orbits, positions, and whatever a figure is about.
    Orbit,
    /// Velocities, forces, burns: what moves or pushes.
    Motion,
    /// Reference frames, planes and the second thing to compare.
    Frame,
    /// A third thing to compare.
    Other,
    /// Text and outlines.
    Neutral,
    /// Grids and axes.
    Faint,
    /// The body in the middle.
    Planet,
    /// The Sun, and warnings.
    Sun,
    /// Rock and runways.
    Ground,
    Paper,
    /// The glass of an instrument.
    Glass,
    /// Lines and text on the glass.
    Phosphor,
    Amber,
    Cyan,
    Red,
}

impl Color {
    fn hex(self) -> &'static str {
        match self {
            Self::Orbit => "#1d4ed8",
            Self::Motion => "#c2410c",
            Self::Frame => "#15803d",
            Self::Other => "#7e22ce",
            Self::Neutral => "#334155",
            Self::Faint => "#cbd5e1",
            Self::Planet => "#60a5fa",
            Self::Sun => "#f59e0b",
            Self::Ground => "#a8a29e",
            Self::Paper => "#ffffff",
            Self::Glass => "#0b1220",
            Self::Phosphor => "#4ade80",
            Self::Amber => "#fbbf24",
            Self::Cyan => "#67e8f9",
            Self::Red => "#ef4444",
        }
    }
}

/// Which side of its position a label is on.
#[derive(Clone, Copy, Debug, Default)]
pub enum Anchor {
    /// The text starts at the position.
    Left,
    #[default]
    Center,
    /// The text ends at the position.
    Right,
}

#[derive(Clone, Copy, Debug, Default)]
pub enum Font {
    /// Mathematics and labels.
    #[default]
    Math,
    /// Buttons, keys and headings.
    Sans,
    /// Instruments, code and numbers in columns.
    Mono,
}

/// How a piece of text looks.
#[derive(Clone, Copy, Debug)]
pub struct Text {
    pub anchor: Anchor,
    pub color: Color,
    pub font: Font,
    pub size: f64,
    pub bold: bool,
    /// The angle to the horizontal, counterclockwise, in radians.
    pub turn: f64,
}

impl Default for Text {
    fn default() -> Self {
        Self {
            anchor: Anchor::Center,
            color: Color::Neutral,
            font: Font::Math,
            size: 14.0,
            bold: false,
            turn: 0.0,
        }
    }
}

/// A drawing, `size` units large.
#[derive(Clone, Debug)]
pub struct Canvas {
    /// The lower left corner.
    corner: DVec2,
    size: DVec2,
    /// Points per unit.
    scale: f64,
    background: Color,
    body: String,
    /// Where the text is, to find labels that are cut off or cover each other.
    written: Vec<Written>,
}

/// A text and the rectangle it takes, roughly, in points from the upper left corner.
#[derive(Clone, Debug)]
struct Written {
    text: String,
    low: DVec2,
    high: DVec2,
}

impl Canvas {
    pub fn new(corner: DVec2, size: DVec2, scale: f64) -> Self {
        Self {
            corner,
            size,
            scale,
            background: Color::Paper,
            body: String::new(),
            written: Vec::new(),
        }
    }

    /// A canvas measured in points, with the origin at the lower left.
    pub fn points(width: f64, height: f64) -> Self {
        Self::new(DVec2::ZERO, v(width, height), 1.0)
    }

    pub fn with_background(self, background: Color) -> Self {
        Self { background, ..self }
    }

    /// A length in points, as a length in the figure's units.
    pub fn pt(&self, points: f64) -> f64 {
        points / self.scale
    }

    /// The position in SVG's coordinates, whose second axis points down.
    fn place(&self, position: DVec2) -> Point {
        let from_corner = position - self.corner;
        Point(
            hundredths(from_corner.x * self.scale),
            hundredths((self.size.y - from_corner.y) * self.scale),
        )
    }

    fn write(&mut self, element: fmt::Arguments) {
        // Writing to a `String` cannot fail.
        self.body.write_fmt(element).expect("a string grows");
        self.body.push('\n');
    }

    fn list(&self, points: impl IntoIterator<Item = DVec2>) -> String {
        let places = points.into_iter().map(|p| self.place(p).to_string());
        places.collect::<Vec<_>>().join(" ")
    }

    /// A line through the points, with its width in points and SVG's dash pattern.
    pub fn stroke(
        &mut self,
        points: impl IntoIterator<Item = DVec2>,
        color: Color,
        width: f64,
        dashes: &str,
    ) {
        let points = self.list(points);
        let dashes = match dashes {
            "" => String::new(),
            pattern => format!(r#" stroke-dasharray="{pattern}""#),
        };
        self.write(format_args!(
            r#"<polyline points="{points}" fill="none" stroke="{}" stroke-width="{width}"{dashes} stroke-linejoin="round" stroke-linecap="round"/>"#,
            color.hex()
        ));
    }

    pub fn line(&mut self, from: DVec2, to: DVec2, color: Color) {
        self.stroke([from, to], color, 1.4, "");
    }

    pub fn dashed(&mut self, from: DVec2, to: DVec2, color: Color) {
        self.stroke([from, to], color, 1.0, "4 3");
    }

    pub fn curve(&mut self, points: impl IntoIterator<Item = DVec2>, color: Color) {
        self.stroke(points, color, 1.8, "");
    }

    /// A filled area in light color, with a thin outline.
    pub fn area(&mut self, corners: impl IntoIterator<Item = DVec2>, color: Color) {
        self.fill(corners, color, 0.16);
    }

    /// A filled area; an outline is drawn unless it is opaque.
    pub fn fill(
        &mut self,
        corners: impl IntoIterator<Item = DVec2>,
        color: Color,
        opacity: f64,
    ) {
        let points = self.list(corners);
        let hex = color.hex();
        let opacity = hundredths(opacity);
        let outline = match opacity < 1.0 {
            true => {
                format!(r#" stroke="{hex}" stroke-width="0.8" stroke-linejoin="round""#)
            }
            false => String::new(),
        };
        self.write(format_args!(
            r#"<polygon points="{points}" fill="{hex}" fill-opacity="{opacity}"{outline}/>"#
        ));
    }

    /// A rectangle with round corners: filled with one color and outlined with another.
    pub fn panel(&mut self, low: DVec2, high: DVec2, fill: Color, outline: Color) {
        let (low, high) = (self.place(low), self.place(high));
        let [width, height] = [high.0 - low.0, low.1 - high.1];
        self.write(format_args!(
            r#"<rect x="{:.2}" y="{:.2}" width="{width:.2}" height="{height:.2}" rx="4" fill="{}" stroke="{}" stroke-width="1.2"/>"#,
            low.0,
            high.1,
            fill.hex(),
            outline.hex()
        ));
    }

    /// A filled disc.
    pub fn disc(&mut self, center: DVec2, radius: f64, color: Color) {
        let Point(x, y) = self.place(center);
        self.write(format_args!(
            r#"<circle cx="{x:.2}" cy="{y:.2}" r="{:.2}" fill="{}"/>"#,
            radius * self.scale,
            color.hex()
        ));
    }

    /// A disc that one can look through, without an outline.
    pub fn haze(&mut self, center: DVec2, radius: f64, color: Color, opacity: f64) {
        let Point(x, y) = self.place(center);
        self.write(format_args!(
            r#"<circle cx="{x:.2}" cy="{y:.2}" r="{:.2}" fill="{}" fill-opacity="{opacity:.3}"/>"#,
            radius * self.scale,
            color.hex()
        ));
    }

    /// The outline of a circle.
    pub fn circle(&mut self, center: DVec2, radius: f64, color: Color) {
        let Point(x, y) = self.place(center);
        self.write(format_args!(
            r#"<circle cx="{x:.2}" cy="{y:.2}" r="{:.2}" fill="none" stroke="{}" stroke-width="1.4"/>"#,
            radius * self.scale,
            color.hex()
        ));
    }

    /// A small mark, of the same size in every figure.
    pub fn dot(&mut self, at: DVec2, color: Color) {
        self.disc(at, self.pt(3.2), color);
    }

    /// An arrow whose tip ends exactly at `to`.
    pub fn arrow(&mut self, from: DVec2, to: DVec2, color: Color) {
        let Some(direction) = (to - from).try_normalize() else {
            return;
        };
        self.stroke([from, to - direction * self.pt(6.0)], color, 2.0, "");
        self.tip(to, direction, color);
    }

    /// A thin line with a tip at both ends and a label in the middle, for a length.
    pub fn dimension(&mut self, from: DVec2, to: DVec2, text: &str, color: Color) {
        let Some(direction) = (to - from).try_normalize() else {
            return;
        };
        let inset = direction * self.pt(6.0);
        self.stroke([from + inset, to - inset], color, 1.0, "");
        self.tip(to, direction, color);
        self.tip(from, -direction, color);
        let middle = from.midpoint(to);
        if direction.x.abs() > 0.6 {
            let above = direction.perp() * direction.x.signum();
            self.label(middle + above * self.pt(11.0), text, Anchor::Center, color);
        } else {
            self.label(middle + DVec2::X * self.pt(8.0), text, Anchor::Left, color);
        }
    }

    /// An arrowhead at `at` that points along the unit vector `direction`.
    fn tip(&mut self, at: DVec2, direction: DVec2, color: Color) {
        let back = at - direction * self.pt(10.0);
        let side = direction.perp() * self.pt(3.8);
        let points = self.list([at, back + side, back - side]);
        self.write(format_args!(
            r#"<polygon points="{points}" fill="{}"/>"#,
            color.hex()
        ));
    }

    /// An arc from one angle to another, in radians, with an arrowhead.
    pub fn turn(&mut self, center: DVec2, radius: f64, angles: [f64; 2], color: Color) {
        let [from, to] = angles;
        self.arc(center, radius, angles, color);
        // The tip follows the chord of its own length, not the tangent.
        let before = to - (to - from).signum() * (self.pt(8.0) / radius);
        if let Some(direction) = (unit(to) - unit(before)).try_normalize() {
            self.tip(center + unit(to) * radius, direction, color);
        }
    }

    /// An arc from one angle to another, in radians.
    pub fn arc(
        &mut self,
        center: DVec2,
        radius: f64,
        [from, to]: [f64; 2],
        color: Color,
    ) {
        let points = steps(from, to, 48).map(|angle| center + unit(angle) * radius);
        self.stroke(points, color, 1.6, "");
    }

    /// A label of the usual size. Mathematics uses Unicode's italic and bold letters (𝑎, 𝐯,
    /// ν); `_{..}` and `^{..}` make an index and an exponent.
    pub fn label(&mut self, at: DVec2, text: &str, anchor: Anchor, color: Color) {
        let style = Text {
            anchor,
            color,
            ..Text::default()
        };
        self.text(at, text, style);
    }

    /// A smaller label, for remarks.
    pub fn note(&mut self, at: DVec2, text: &str, anchor: Anchor, color: Color) {
        let style = Text {
            anchor,
            color,
            size: 11.5,
            ..Text::default()
        };
        self.text(at, text, style);
    }

    /// Text in any style. Its vertical middle is at the position.
    pub fn text(&mut self, at: DVec2, text: &str, style: Text) {
        if text.is_empty() {
            return;
        }
        let Point(x, y) = self.place(at);
        self.remember(v(x, y), text, style);
        let anchor = match style.anchor {
            Anchor::Left => "start",
            Anchor::Center => "middle",
            Anchor::Right => "end",
        };
        let font = match style.font {
            Font::Math => "",
            Font::Sans => {
                r#" font-family="Helvetica Neue, Helvetica, Arial, sans-serif""#
            }
            Font::Mono => r#" font-family="Menlo, DejaVu Sans Mono, monospace""#,
        };
        let weight = if style.bold {
            r#" font-weight="bold""#
        } else {
            ""
        };
        let turn = match style.turn {
            0.0 => String::new(),
            angle => format!(
                r#" transform="rotate({:.2} {x:.2} {y:.2})""#,
                -angle.to_degrees()
            ),
        };
        self.write(format_args!(
            r#"<text x="{x:.2}" y="{:.2}" text-anchor="{anchor}" font-size="{}"{font}{weight} fill="{}"{turn} xml:space="preserve">{}</text>"#,
            y + style.size * 0.33,
            style.size,
            style.color.hex(),
            markup(text, style.size)
        ));
    }

    fn remember(&mut self, at: DVec2, text: &str, style: Text) {
        let per_letter = match style.font {
            Font::Math => 0.46,
            Font::Sans => 0.52,
            Font::Mono => 0.6,
        };
        let letters = text.chars().filter(|c| !"_^{}".contains(*c)).count();
        let half = v(letters as f64 * per_letter, 0.7) * style.size / 2.0;
        // Sideways text is rare enough to treat it as upright or lying.
        let half = match style.turn.sin().abs() > 0.7 {
            true => half.yx(),
            false => half,
        };
        let middle = match style.anchor {
            Anchor::Left => at + v(half.x, 0.0),
            Anchor::Center => at,
            Anchor::Right => at - v(half.x, 0.0),
        };
        self.written.push(Written {
            text: text.to_owned(),
            low: middle - half,
            high: middle + half,
        });
    }

    /// What is wrong with the labels: text beyond the edge, or on top of other text.
    pub fn complaints(&self) -> Vec<String> {
        let edge = self.size * self.scale;
        let cut = self.written.iter().filter_map(|w| {
            let inside =
                w.low.cmpge(DVec2::splat(-2.0)).all() && w.high.cmple(edge + 2.0).all();
            (!inside).then(|| format!("\"{}\" is cut off", w.text))
        });
        let covered = self.written.iter().enumerate().flat_map(|(i, a)| {
            self.written[i + 1..].iter().filter_map(move |b| {
                let shared = a.high.min(b.high) - a.low.max(b.low);
                (shared.x > 2.0 && shared.y > 2.0)
                    .then(|| format!("\"{}\" and \"{}\" overlap", a.text, b.text))
            })
        });
        cut.chain(covered).collect()
    }

    /// The complete SVG document.
    pub fn into_svg(self) -> String {
        let DVec2 { x, y } = self.size * self.scale;
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{x:.0}\" height=\"{y:.0}\" \
             viewBox=\"0 0 {x:.0} {y:.0}\" font-family=\"STIX Two Math, Cambria Math, serif\" \
             font-size=\"14\">\n<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n{}</svg>\n",
            self.background.hex(),
            self.body
        )
    }
}

/// Rounds to two decimals, in the same way on every computer.
///
/// The last digits of `sin` and `ln` depend on the system. The small push keeps a value on
/// the border between two results on one side. Adding 0.0 turns a rounded -0 into 0.
fn hundredths(x: f64) -> f64 {
    (x * 100.0 + 1e-6).round() / 100.0 + 0.0
}

/// The points of a circle.
pub fn ring(center: DVec2, radius: f64) -> impl Iterator<Item = DVec2> {
    steps(0.0, TAU, 96).map(move |angle| center + unit(angle) * radius)
}

/// The corners of a rectangle.
pub fn rectangle(low: DVec2, high: DVec2) -> [DVec2; 4] {
    [low, v(high.x, low.y), high, v(low.x, high.y)]
}

/// Escapes the text and turns `_{..}` and `^{..}` into shifted, smaller pieces.
fn markup(text: &str, size: f64) -> String {
    let escaped = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let mut result = String::new();
    let mut rest = escaped.as_str();
    while let Some(start) = rest.find("_{").into_iter().chain(rest.find("^{")).min() {
        let Some(length) = rest[start..].find('}') else {
            break;
        };
        let shift = size
            * if rest[start..].starts_with('_') {
                0.22
            } else {
                -0.36
            };
        let small = size * 0.72;
        let piece = &rest[start + 2..start + length];
        result += &rest[..start];
        // An empty piece cannot move the text back, so a zero-width space does it.
        result += &format!(
            r#"<tspan dy="{shift:.2}" font-size="{small:.2}">{piece}</tspan><tspan dy="{:.2}">&#8203;</tspan>"#,
            -shift
        );
        rest = &rest[start + length + 1..];
    }
    result + rest
}

/// A position in SVG's coordinates.
struct Point(f64, f64);

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2},{:.2}", self.0, self.1)
    }
}
