//! What is written on a panel.
//!
//! Port of: Src/Vessel/DeltaGlider/FuelMfd.cpp, Src/Vessel/DeltaGlider/HoverSubsys.cpp,
//!   Src/Vessel/DeltaGlider/MfdSubsys.cpp, Src/Vessel/DeltaGlider/PressureSubsys.cpp,
//!   Src/Vessel/Atlantis/Atlantis/Atlantis.cpp, Src/Vessel/Atlantis/Atlantis/PlBayOp.cpp

use bevy::prelude::Entity;
use orbiter_core::engine::gain;
use orbiter_core::glam::DVec2;
use orbiter_core::mfd::WHITE;
use orbiter_core::panel::{Dials, short, signed};
use orbiter_core::sketch::{Align, Ink, Sketch};
use orbiter_core::vessel::{Device, Group};

use super::{Dashboard, Reading};
use crate::air::Nearby;
use crate::autopilots::Autopilot;
use crate::cabin::LifeSupport;
use crate::displays::{Cockpit, Displays, FEW, Side};
use crate::vessels::{FedBy, Thruster};

// ANCHOR: text
/// What can be written on a sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Text {
    /// What a button beside a display does. The first six are on its left side.
    Label(Side, usize),
    /// What the six buttons below a display do.
    Row(Side),
    /// A window with one of two words: for something that is closed, and for something that
    /// is open. In between it is clear.
    Talkback(Device, [&'static str; 2]),
    /// The propellant in these tanks: how many kilograms, the change of speed that is
    /// possible with them, and how many flow away each second.
    Fuel(&'static [usize]),
    /// The pressures behind and before the doors.
    Pressures,
    /// The altitude that the autopilot holds.
    Altitude,
    /// One of the nine numbers about turns, see [`Dials::turns`].
    Turn(usize),
    /// The thrust of a group of engines in kilonewtons, and how fast it makes the ship.
    Thrust(Group),
    /// The kilograms in one tank, and the change of speed that is possible with them.
    Stock(usize),
    /// What the attitude ball measures.
    Attitude,
    /// The tanks and the pipes of the Shuttle-A.
    Propellant,
    /// The thrust of all large engines, as round instruments.
    Gauges,
    /// The angles of the engines that turn.
    Tilts,
    /// The buttons of the autopilots that are on.
    Programs,
    /// The places for cargo that are open or can be opened.
    Holds,
    /// One of three words: for 0 or less, for 1 and for 2.
    State(Reading, [&'static str; 3]),
}
// ANCHOR_END: text

/// The green of the numbers that shine on the original's panels.
const LIT: Ink = Ink([90, 255, 66]);

// ANCHOR: write
impl Cockpit<'_> {
    /// The text on a sheet.
    pub fn write(self, text: Text, dials: &Dials) -> Sketch {
        match text {
            Text::Label(display, button) => self.label(display, button),
            Text::Row(display) => self.row(display),
            Text::Talkback(device, words) => self.talkback(device, words),
            Text::Fuel(shown) => self.fuel(shown),
            Text::Pressures => self.pressures(),
            Text::Altitude => self.held_altitude(),
            Text::Turn(number) => {
                let mut sketch = Sketch::new(LIT);
                let number = dials.turns().get(number).copied().unwrap_or_default();
                let at = DVec2::new(2.5, 8.0);
                sketch.write(signed(number).trim_end(), at, Align::Begin, 9.0);
                sketch
            }
            Text::Thrust(group) => self.thrust_of(group),
            Text::Stock(tank) => self.stock(tank),
            Text::Attitude => self.attitude_text(),
            Text::Propellant => self.pipes(),
            Text::Gauges => self.gauges(),
            Text::Tilts => self.tilts(),
            Text::Programs => self.programs(),
            Text::Holds => self.frames(),
            Text::State(reading, words) => self.state(reading, words),
        }
    }

    fn label(self, display: Side, button: usize) -> Sketch {
        let mut sketch = Sketch::new(WHITE[0]);
        let displays = self.world.resource::<Displays>();
        if let Some(label) = displays.at(display).labels().nth(button) {
            sketch.write(label, DVec2::new(12.5, 9.0), Align::Middle, 8.0);
        }
        sketch
    }

    /// C++: `Atlantis::RedrawPanel_MFDButton`.
    fn row(self, display: Side) -> Sketch {
        /// The size of the strip, in pixels.
        const STRIP: DVec2 = DVec2::new(256.0, 14.0);
        let display = self.world.resource::<Displays>().at(display);
        let mut sketch = Sketch::new(Ink([0, 255, 216]));
        if !display.is_on() {
            // This covers the lines between the buttons.
            sketch.ink = Ink([0; 3]);
            sketch.area(corners(DVec2::ZERO, STRIP));
            return sketch;
        }
        let labels = (0..FEW).filter_map(|button| Some(display.below(button)?.1));
        let places = (0..).map(|button| 24.0 + 42.0 * f64::from(button));
        let labels = labels.zip(places).chain([("PG".to_owned(), 234.0)]);
        for (label, x) in labels {
            sketch.write(label, DVec2::new(x, 7.0), Align::Middle, 8.0);
        }
        sketch
    }

    /// C++: `PayloadBayOp::VCRedrawEvent`.
    fn talkback(self, device: Device, words: [&'static str; 2]) -> Sketch {
        /// The size of the window, in pixels.
        const WINDOW: DVec2 = DVec2::new(32.0, 18.0);
        let mut sketch = Sketch::new(Ink([0; 3]));
        let state = self.read(Reading::Stage(device), 0);
        if let Some(word) = words.get(state as usize) {
            sketch.area(corners(DVec2::ZERO, WINDOW));
            sketch.ink = WHITE[0];
            sketch.write(*word, WINDOW / 2.0, Align::Middle, 9.0);
        }
        sketch
    }

    /// C++: `FuelMFD::Redraw`.
    fn fuel(self, shown: &[usize]) -> Sketch {
        let mut sketch = Sketch::new(LIT);
        let empty = Dashboard::default();
        let flows = &self.dashboard().unwrap_or(&empty).flows;
        let columns = (0..).map(|column| 92.0 * f64::from(column));
        let tanks: Vec<_> = self.tanks().collect();
        for (&number, x) in shown.iter().zip(columns) {
            let Some(&(tank, contents)) = tanks.get(number) else {
                continue;
            };
            let change = self.gain(tank, contents.contents);
            let flow = flows.get(number).copied().unwrap_or_default();
            for (y, text) in [
                (0.0, format!("{:.0}", contents.contents)),
                (28.0, format!("{change:.0}")),
                (78.0, format!("{flow:.2}")),
            ] {
                sketch.write(text, DVec2::new(x + 36.0, y + 5.5), Align::End, 7.5);
            }
        }
        sketch
    }

    /// The change of speed that is possible with what is in a tank.
    pub(super) fn gain(self, tank: Entity, contents: f64) -> f64 {
        let engine = self.parts().find_map(|part| {
            let FedBy(source) = self.world.get(part)?;
            let Thruster(engine) = self.world.get(part)?;
            (*source == tank).then_some(engine)
        });
        let mass = self.mass(self.ship).unwrap_or_default();
        engine.map_or(0.0, |engine| {
            gain(engine.exhaust_speed, mass, mass - contents)
        })
    }

    /// C++: `PressureIndicator::Redraw`.
    fn pressures(self) -> Sketch {
        let mut sketch = Sketch::new(LIT);
        let Some(LifeSupport { cabin, .. }) = self.part() else {
            return sketch;
        };
        let outside = self.part::<Nearby>().map_or(0.0, Nearby::pressure);
        let rooms = cabin.pressures.iter().copied();
        let pressures = std::iter::once(outside).chain(rooms).chain([cabin.tunnel]);
        for (pressure, column) in pressures.zip((0..).map(f64::from)) {
            let text = match pressure / 1e3 {
                pressure if pressure > 300.0 => "-----".into(),
                pressure => format!("{pressure:.1}"),
            };
            let at = DVec2::new(61.0 * column + 51.5, 21.0);
            sketch.write(text, at, Align::End, 9.0);
        }
        sketch
    }

    /// C++: `HoverHoldAltIndicator::Redraw`.
    fn held_altitude(self) -> Sketch {
        let mut sketch = Sketch::new(LIT);
        let altitude = self.part::<Autopilot>().and_then(Autopilot::altitude);
        sketch.write("ALT", DVec2::new(2.0, 5.0), Align::Begin, 6.0);
        if let Some(altitude) = altitude {
            sketch.write("HOLD", DVec2::new(55.0, 5.0), Align::End, 6.0);
            let altitude = short(altitude);
            sketch.write(altitude.trim(), DVec2::new(28.0, 14.5), Align::Middle, 8.0);
        }
        sketch
    }
}
// ANCHOR_END: write

/// The corners of a rectangle.
pub(super) fn corners(corner: DVec2, size: DVec2) -> [DVec2; 4] {
    [DVec2::ZERO, size.with_y(0.0), size, size.with_x(0.0)].map(|way| corner + way)
}
