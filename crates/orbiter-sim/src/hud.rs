//! What the pilot has chosen for the head-up display.
//!
//! Port of: Src/Orbiter/Pane.cpp
//! Not ported: the brightness of the display; displays that a module draws itself
//!
//! What it shows is decided in [`orbiter_core::hud`].

use bevy::prelude::*;
use orbiter_core::hud::{INKS, Mode};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::Ink;

use crate::displays::Cockpit;
use crate::docking::Guide;
use crate::panels::Highlight;
use crate::session::FlightResources;

// ANCHOR: head_up
/// The head-up display. C++: `Pane::hud`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeadUp {
    /// Whether it is on.
    pub is_on: bool,
    /// What it shows.
    pub mode: Mode,
    /// The number of its color. C++: `Pane::colidx`.
    pub color: usize,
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

    /// The display of a scenario. The function finds a body or a ship by its name.
    /// C++: `HUD::Create`, `HUD::ReadParams`.
    pub(crate) fn read(
        notes: &Notes,
        find: &dyn Fn(&str) -> Option<Entity>,
    ) -> Option<Self> {
        let mode = notes.get("TYPE")?.parse().ok()?;
        let mut display = Self::showing(mode);
        match mode {
            Mode::Orbit => display.reference = notes.get("REF").and_then(find),
            Mode::Docking => display.guide = Guide::read(notes, "REF", find),
            Mode::Surface => {}
        }
        Some(display)
    }

    /// The notes for a scenario, or none if it is off. C++: `HUD::Write`.
    pub(crate) fn write(self, name: &dyn Fn(Entity) -> String) -> Option<Notes> {
        let mut notes = Notes::default();
        notes.set("TYPE", self.mode);
        match self.mode {
            Mode::Orbit => {
                let body = self.reference.map_or("AUTO".to_owned(), name);
                notes.set("REF", body);
            }
            Mode::Docking => self.guide.write(&mut notes, "REF", name),
            Mode::Surface => {}
        }
        self.is_on.then_some(notes)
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

    /// What the pilot has to type for another reference. C++: `HUD_Orbit::SelectReference`,
    /// `HUD_Docking::SelectReferenceOld`.
    pub fn question(self) -> Option<&'static str> {
        match self.mode {
            _ if !self.is_on => None,
            Mode::Orbit => Some("HUD reference body (a for auto):"),
            Mode::Docking => Some("Docking target (+ optional port #), e.g. 'ISS 1':"),
            Mode::Surface => None,
        }
    }

    /// Takes the answer, and says whether it knows the name. C++: `HUD_Orbit::SelectRef`,
    /// `HUD_Docking::SelectRef`.
    pub fn enter(&mut self, cockpit: Cockpit, text: &str) -> bool {
        let text = text.trim();
        let find = |things: Vec<Entity>, name: &str| {
            let is_it =
                |thing: &Entity| cockpit.name(*thing).eq_ignore_ascii_case(name);
            things.into_iter().find(is_it)
        };
        match self.mode {
            Mode::Orbit if text.eq_ignore_ascii_case("a") => self.reference = None,
            Mode::Orbit => match find(cockpit.bodies(), text) {
                Some(body) => self.reference = Some(body),
                None => return false,
            },
            Mode::Docking => {
                // The ship can have the number of a port behind its name.
                let port = || {
                    let (ship, number) = text.rsplit_once(char::is_whitespace)?;
                    let ship = find(cockpit.ships(), ship.trim_end())?;
                    let before = number.parse::<usize>().ok()?.checked_sub(1)?;
                    cockpit.ports(ship).nth(before).map(Guide::Port)
                };
                let ship = find(cockpit.ships(), text).map(Guide::Ship);
                match ship.or_else(port) {
                    Some(guide) => self.guide = guide,
                    None => return false,
                }
            }
            Mode::Surface => {}
        }
        true
    }

    /// The next receiver finds the port. C++: `HUD_Docking::SelectReference`.
    pub fn change_receiver(&mut self, cockpit: Cockpit) {
        self.guide = self.guide.next_receiver(cockpit);
    }

    /// The color of all marks.
    pub fn ink(self) -> Ink {
        INKS[self.color % INKS.len()]
    }
}
// ANCHOR_END: head_up

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<HeadUp>()
        .init_flight_resource::<Highlight>();
}

#[cfg(test)]
mod tests {
    use orbiter_core::glam::DVec3;
    use orbiter_core::ships::shuttle_pb;

    use super::*;
    use crate::docking::tests::{before, glider};

    #[test]
    fn it_is_written_as_it_was_read() {
        let mut world = World::new();
        let things = ["Sun", "ISS 2"].map(|name| (name, world.spawn_empty().id()));
        let find = |name: &str| things.iter().find(|(n, _)| *n == name).map(|t| t.1);
        let name = |thing| {
            let found = things.iter().find(|(_, other)| *other == thing);
            found.map_or_else(String::new, |(name, _)| name.to_string())
        };
        for lines in [
            &["TYPE Orbit", "REF Sun"][..],
            &["TYPE Orbit", "REF AUTO"],
            &["TYPE Surface"],
            &["TYPE Docking", "NAV 1"],
            &["TYPE Docking", "REF ISS 2"],
        ] {
            let mut notes = Notes::default();
            for (key, value) in lines.iter().filter_map(|line| line.split_once(' ')) {
                notes.set(key, value);
            }
            let display = HeadUp::read(&notes, &find).expect("a known mode");
            assert!(display.is_on);
            assert_eq!(display.write(&name), Some(notes), "{lines:?}");
        }
        assert_eq!(HeadUp::default().write(&name), None);
    }

    #[test]
    fn a_typed_name_is_the_new_reference() {
        let (mut app, planet, ship) = glider();
        let place = DVec3::new(0.0, 0.0, 60.0);
        let visitor = before(&mut app, &shuttle_pb(), ship, place, DVec3::ZERO);
        let world = app.world();
        let from = |ship| Cockpit { world, ship };
        let mut display = HeadUp::showing(Mode::Orbit);
        let name = from(ship).name(planet).to_lowercase();
        assert!(display.enter(from(ship), &format!(" {name} ")));
        assert_eq!(display.reference, Some(planet));
        // There is no such body, and a ship is none.
        for unknown in ["Vulcan", "PB-01", ""] {
            assert!(!display.enter(from(ship), unknown), "{unknown}");
        }
        assert_eq!(display.reference, Some(planet));
        assert!(display.enter(from(ship), "A"));
        assert_eq!(display.reference, None);

        display.mode = Mode::Docking;
        let port = from(visitor).ports(ship).next().expect("a port");
        for (text, guide) in [
            ("gl-01", Some(Guide::Ship(ship))),
            ("GL-01 1", Some(Guide::Port(port))),
            ("GL-01 0", None),
            ("GL-01 2", None),
            ("ISS", None),
        ] {
            let mut display = display;
            assert_eq!(
                display.enter(from(visitor), text),
                guide.is_some(),
                "{text}"
            );
            assert_eq!(display.guide, guide.unwrap_or_default(), "{text}");
        }

        display.mode = Mode::Surface;
        assert_eq!(display.question(), None);
        assert_eq!(HeadUp::default().question(), None);
    }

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
