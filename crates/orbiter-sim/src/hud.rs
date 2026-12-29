//! What the pilot has chosen for the head-up display.
//!
//! Port of: Src/Orbiter/Pane.cpp
//! Not ported: the brightness of the display; displays that a module draws itself
//!
//! What it shows is decided in [`orbiter_core::hud`].

use bevy::prelude::*;
use orbiter_core::hud::{INKS, Mode};
use orbiter_core::sketch::Ink;

use crate::displays::Cockpit;
use crate::docking::Guide;

// ANCHOR: head_up
/// The head-up display. C++: `Pane::hud`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeadUp {
    /// Whether it is on.
    pub is_on: bool,
    /// What it shows.
    pub mode: Mode,
    /// The number of its color. C++: `Pane::colidx`.
    color: usize,
    /// The body that the pilot has chosen, or none for the one around which the ship flies.
    pub reference: Option<Entity>,
    /// In the docking mode, how it finds the port.
    pub guide: Guide,
}

impl HeadUp {
    /// A display that is on, in this mode.
    pub fn showing(mode: Mode) -> Self {
        Self {
            is_on: true,
            mode,
            ..Self::default()
        }
    }

    /// Shows the next mode. C++: `Pane::SwitchHUDMode`.
    pub fn change_mode(&mut self) {
        // The first time, it shows the first one.
        if self.is_on {
            self.mode = self.mode.next();
        }
        self.is_on = true;
    }

    /// The next color. C++: `Pane::ToggleHUDColour`.
    pub fn change_color(&mut self) {
        self.color = (self.color + 1) % INKS.len();
    }

    /// Shows the orbit around a body. C++: `HUD_Orbit::SetReference`.
    pub fn show_orbit(&mut self, reference: Option<Entity>) {
        self.is_on = true;
        self.mode = Mode::Orbit;
        self.reference = reference;
    }

    /// Shows the way to a port. C++: `HUD_Docking::SetNav`.
    pub fn show_way(&mut self, guide: Guide) {
        self.is_on = true;
        self.mode = Mode::Docking;
        self.guide = guide;
    }

    /// The next receiver finds the port. C++: `HUD_Docking::SelectReference`.
    pub fn change_receiver(&mut self, cockpit: Cockpit) {
        self.guide = self.guide.next_receiver(cockpit);
    }

    /// The color of all marks.
    pub fn ink(self) -> Ink {
        INKS[self.color]
    }
}
// ANCHOR_END: head_up

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<HeadUp>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_key_switches_it_on() {
        let mut display = HeadUp::default();
        let seen = [(); 4].map(|()| {
            display.change_mode();
            (display.is_on, display.mode)
        });
        assert_eq!(
            seen,
            [
                (true, Mode::Orbit),
                (true, Mode::Surface),
                (true, Mode::Docking),
                (true, Mode::Orbit)
            ]
        );
        for _ in INKS {
            display.change_color();
        }
        assert_eq!(display.ink(), INKS[0]);
    }
}
