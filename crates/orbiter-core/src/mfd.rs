//! The frame of a multifunction display with its buttons, and the pages that every mode
//! shares.
//!
//! Port of: Src/Orbiter/Mfd.cpp, Src/Orbiter/Defpanel.cpp
//! Not ported: colors from `Config/MFD/Default.cfg`
//!
//! Everything is drawn on a square with a side of [`SIDE`], whatever the number of
//! pixels.

pub mod align;
pub mod ascent;
pub mod chart;
pub mod docking;
pub mod hsi;
pub mod map;
pub mod orbit;
pub mod radios;
pub mod surface;
pub mod sync;
pub mod transfer;
pub mod vtol;

use glam::DVec2;

use crate::sketch::{Align, Ink, Sketch};

// ANCHOR: page
/// The side of the screen.
pub const SIDE: f64 = 256.0;
/// The width of a letter, and the height of a row. C++: `cw`, `ch`.
pub const CELL: DVec2 = DVec2::new(7.0, 12.0);

/// Each color in a bright and in a dim version. C++: `Instrument::draw`.
pub const GREEN: [Ink; 2] = [Ink([0, 255, 0]), Ink([0, 128, 0])];
/// For the target.
pub const YELLOW: [Ink; 2] = [Ink([255, 255, 0]), Ink([128, 128, 0])];
/// For titles and scales.
pub const WHITE: [Ink; 2] = [Ink([240; 3]), Ink([144; 3])];
/// For warnings.
pub const RED: [Ink; 2] = [Ink([255, 96, 96]), Ink([160, 32, 32])];

/// Writes words at a column and a row, counted in letters from the upper left corner.
pub fn write(sketch: &mut Sketch, [column, row]: [f64; 2], align: Align, text: &str) {
    let at = DVec2::new(column, row + 0.5) * CELL;
    sketch.write(text, at, align, CELL.x / crate::sketch::Words::ADVANCE);
}

/// An empty screen with a title. C++: `Instrument::DisplayTitle`.
pub fn page(title: &str) -> Sketch {
    let mut sketch = Sketch::new(WHITE[0]);
    write(&mut sketch, [0.5, 0.0], Align::Begin, title);
    sketch.ink = GREEN[0];
    sketch
}
// ANCHOR_END: page

/// A direction on the screen: 0 is up, and it turns with the hands of a clock.
fn toward(angle: f64) -> DVec2 {
    let (sin, cos) = angle.sin_cos();
    DVec2::new(sin, -cos)
}

// ANCHOR: button
/// A function of a mode, with everything that has to be known about it. C++: `BtnLabel`,
/// `BtnMenu` and the cases of `KeyBuffered`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Button {
    /// Up to three letters for the button.
    pub label: &'static str,
    /// The key that does the same, together with `Shift`.
    pub key: char,
    /// Up to two lines for the menu.
    pub help: [&'static str; 2],
    /// Whether it goes on while the button is held.
    pub repeats: bool,
    /// Whether it goes on ten times as fast after a second.
    pub speeds_up: bool,
}

impl Button {
    /// A button that acts once.
    pub const fn new(label: &'static str, key: char, help: [&'static str; 2]) -> Self {
        Self {
            label,
            key,
            help,
            repeats: false,
            speeds_up: false,
        }
    }

    /// The same, but it goes on while it is held.
    pub const fn repeating(self) -> Self {
        Self {
            repeats: true,
            ..self
        }
    }

    /// The same, but it goes on while it is held, and soon it goes on faster.
    pub const fn speeding_up(self) -> Self {
        Self {
            repeats: true,
            speeds_up: true,
            ..self
        }
    }
}
// ANCHOR_END: button

// ANCHOR: frame
/// The buttons beside the screen, on both sides together.
pub const BUTTONS: usize = 12;
/// The width and the height of the display with its frame.
pub const FRAME: DVec2 = DVec2::new(324.0, 292.0);
/// The upper left corner of the screen in the frame.
pub const SCREEN: DVec2 = DVec2::new(34.0, 10.0);

/// Something on the frame that can be pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    /// One of the buttons that belong to the mode: first those on the left side, from
    /// above.
    Function(usize),
    /// `PWR`: on or off.
    Power,
    /// `SEL`: another mode.
    Select,
    /// `MNU`: what the buttons do.
    Menu,
}

impl Knob {
    /// Half the width and half the height.
    const HALF: DVec2 = DVec2::new(13.0, 8.0);

    /// All of them.
    fn all() -> impl Iterator<Item = Self> {
        let functions = (0..BUTTONS).map(Self::Function);
        functions.chain([Self::Power, Self::Select, Self::Menu])
    }

    /// The middle of the button on the frame.
    fn center(self) -> DVec2 {
        let below = SIDE + 13.0;
        SCREEN
            + match self {
                Self::Function(number) => {
                    let is_left = number < BUTTONS / 2;
                    let row = (0..).nth(number % (BUTTONS / 2)).map_or(0.0, f64::from);
                    let x = if is_left { -17.0 } else { SIDE + 17.0 };
                    DVec2::new(x, row_of(row))
                }
                Self::Power => DVec2::new(0.15 * SIDE, below),
                Self::Select => DVec2::new(0.5 * SIDE, below),
                Self::Menu => DVec2::new(0.85 * SIDE, below),
            }
    }

    /// The button at a place of the frame.
    pub fn at(place: DVec2) -> Option<Self> {
        Self::all().find(|knob| {
            let away = (place - knob.center()).abs();
            away.cmple(Self::HALF).all()
        })
    }
}

/// The height of a row of buttons on the screen. C++: `DefaultPanel::GetMFDSpec`.
fn row_of(row: f64) -> f64 {
    SIDE / 6.0 + row * SIDE / 7.0
}

/// The display with its frame. A screen that is off is dark.
pub fn frame<'a>(
    screen: Option<Sketch>,
    labels: impl IntoIterator<Item = &'a str>,
) -> Sketch {
    const METAL: Ink = Ink([38, 42, 48]);
    const BUTTON: Ink = Ink([78, 84, 92]);
    let mut sketch = Sketch::new(METAL);
    let mut fill = |low: DVec2, high: DVec2, ink: Ink| {
        sketch.ink = ink;
        sketch.area([
            low,
            DVec2::new(high.x, low.y),
            high,
            DVec2::new(low.x, high.y),
        ]);
    };
    let end = SCREEN + SIDE;
    fill(DVec2::ZERO, DVec2::new(SCREEN.x, FRAME.y), METAL);
    fill(DVec2::new(end.x, 0.0), FRAME, METAL);
    fill(
        DVec2::new(SCREEN.x, 0.0),
        DVec2::new(end.x, SCREEN.y),
        METAL,
    );
    fill(
        DVec2::new(SCREEN.x, end.y),
        DVec2::new(end.x, FRAME.y),
        METAL,
    );
    for knob in Knob::all() {
        fill(
            knob.center() - Knob::HALF,
            knob.center() + Knob::HALF,
            BUTTON,
        );
    }
    sketch.ink = WHITE[0];
    let fixed = [
        (Knob::Power, "PWR"),
        (Knob::Select, "SEL"),
        (Knob::Menu, "MNU"),
    ];
    let labels = (0..BUTTONS).map(Knob::Function).zip(labels);
    for (knob, label) in labels.chain(fixed) {
        sketch.write(label, knob.center(), Align::Middle, 7.0);
    }
    if let Some(screen) = screen {
        sketch.put(screen, SCREEN);
    }
    sketch
}
// ANCHOR_END: frame

// ANCHOR: list
/// A page with something to choose beside every button, and with the keys for it.
/// `shift` is the key that has to be held with them.
/// C++: `Instrument::DisplayModes`, `Instrument::DrawMenu`.
pub fn list<'a>(
    title: &str,
    shift: &str,
    entries: impl IntoIterator<Item = ([&'a str; 2], char)>,
) -> Sketch {
    let mut sketch = page(title);
    for ((lines, key), number) in entries.into_iter().zip(0..BUTTONS) {
        let (x, align) = if number < BUTTONS / 2 {
            (0.5, Align::Begin)
        } else {
            (SIDE / CELL.x - 0.5, Align::End)
        };
        let center = Knob::Function(number).center().y - SCREEN.y;
        let lines = lines.into_iter().filter(|line| !line.is_empty());
        let key = format!("[{shift}{key}]");
        let count = lines.clone().map(|_| 1.0).sum::<f64>() + 1.0;
        let first = center / CELL.y - count / 2.0;
        let rows = (0..).map(|row| first + f64::from(row));
        let texts = lines.map(|line| (line, GREEN[0]));
        for ((text, ink), row) in texts.chain([(&*key, WHITE[1])]).zip(rows) {
            sketch.ink = ink;
            write(&mut sketch, [x, row], align, text);
        }
    }
    sketch
}
// ANCHOR_END: list

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_is_where_it_is_drawn() {
        for knob in Knob::all() {
            assert_eq!(Knob::at(knob.center()), Some(knob));
            assert_eq!(Knob::at(knob.center() + DVec2::new(12.0, -7.0)), Some(knob));
            let [low, high] = [-1.0, 1.0].map(|side| knob.center() + side * Knob::HALF);
            assert!(low.cmpge(DVec2::ZERO).all() && high.cmple(FRAME).all());
        }
        assert_eq!(Knob::at(FRAME / 2.0), None);
        let left = Knob::Function(0).center();
        let right = Knob::Function(BUTTONS / 2).center();
        assert!(left.x < right.x && left.y == right.y);
    }
}
