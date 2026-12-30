//! The lights of ships, and who has turned them on.
//!
//! Port of: Src/Vessel/DeltaGlider/LightSubsys.cpp, Src/Vessel/DeltaGlider/DeltaGlider.cpp
//!
//! The light inside the cockpit is in [`cockpit_light`](crate::cockpit_light).

use std::collections::BTreeSet;

use bevy::prelude::*;
use orbiter_core::config::Mistake;
use orbiter_core::lamps::{Beacon, Lamp, Light, Source};
use orbiter_core::scenario::Notes;

// ANCHOR: lamps
/// The lights of a ship.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Lamps {
    /// Those that others shall see.
    pub beacons: Vec<Beacon>,
    /// Those that shine on something, with their engines if it is fire that shines.
    pub lights: Vec<(Light, Option<Entity>)>,
    /// What is turned on.
    pub lit: BTreeSet<Lamp>,
}

impl Lamps {
    /// Turns a lamp on or off. Only one of the two search lights can be on.
    /// C++: `LandDockLight::SetLight`.
    pub fn switch(&mut self, lamp: Lamp, is_on: bool) {
        if is_on {
            match lamp {
                Lamp::Docking => self.lit.remove(&Lamp::Landing),
                Lamp::Landing => self.lit.remove(&Lamp::Docking),
                _ => false,
            };
            self.lit.insert(lamp);
        } else {
            self.lit.remove(&lamp);
        }
    }

    /// Turns it to the other state.
    pub fn toggle(&mut self, lamp: Lamp) {
        self.switch(lamp, !self.lit.contains(&lamp));
    }

    /// Turns the lights that others shall see on, or all of them off if one is on.
    pub fn toggle_beacons(&mut self) {
        let three = [Lamp::Navigation, Lamp::Collision, Lamp::Strobe];
        let is_on = !three.iter().any(|lamp| self.lit.contains(lamp));
        for lamp in three {
            self.switch(lamp, is_on);
        }
    }

    /// From no search light to that for docking, that for landing, and back to none.
    pub fn next_search_light(&mut self) {
        if self.lit.contains(&Lamp::Landing) {
            self.switch(Lamp::Landing, false);
        } else if self.lit.contains(&Lamp::Docking) {
            self.switch(Lamp::Landing, true);
        } else {
            self.switch(Lamp::Docking, true);
        }
    }

    /// The beacons that shine at a time in seconds.
    pub fn shining(&self, time: f64) -> impl Iterator<Item = &Beacon> {
        self.beacons
            .iter()
            .filter(move |beacon| self.lit.contains(&beacon.lamp))
            .filter(move |beacon| beacon.shines_at(time))
    }

    /// How bright each light is at the moment, from 0 to 1. That of an engine depends on
    /// the level of the engine.
    pub fn levels(
        &self,
        engine_level: impl Fn(Entity) -> f64,
    ) -> impl Iterator<Item = (&Light, f64)> {
        self.lights.iter().map(move |(light, engine)| {
            let level = match light.source {
                Source::Lamp(lamp) => f64::from(u8::from(self.lit.contains(&lamp))),
                Source::Engine(_) => engine.map_or(0.0, &engine_level),
            };
            (light, level)
        })
    }
}
// ANCHOR_END: lamps

// ANCHOR: notes
impl Lamps {
    /// The four numbers after `LIGHTS`.
    const LIGHTS: [Lamp; 4] =
        [Lamp::Navigation, Lamp::Collision, Lamp::Strobe, Lamp::Port];

    /// Reads what is turned on, such as `LIGHTS 1 0 1 0` and `LANDDOCKLIGHT 2`.
    pub(crate) fn read(notes: &Notes) -> Result<BTreeSet<Lamp>, Mistake> {
        let four = notes.read("LIGHTS", |line| Ok(line.all_numbers().collect()));
        let four: Vec<f64> = four?.unwrap_or_default();
        let lights = Self::LIGHTS.into_iter().zip(four);
        let search = notes.read("LANDDOCKLIGHT", |line| line.number())?;
        let search = match search {
            Some(1.0) => Some(Lamp::Docking),
            Some(2.0) => Some(Lamp::Landing),
            _ => None,
        };
        let lit = lights.filter_map(|(lamp, number)| (number != 0.0).then_some(lamp));
        Ok(lit.chain(search).collect())
    }

    /// Writes it. C++: `DeltaGlider::clbkSaveState`, `LandDockLight::clbkSaveState`.
    pub(crate) fn write(&self, notes: &mut Notes) {
        let numbers = Self::LIGHTS.map(|lamp| u8::from(self.lit.contains(&lamp)));
        if numbers == [0; 4] {
            notes.remove("LIGHTS");
        } else {
            let [navigation, collision, strobe, port] = numbers;
            let line = format_args!("{navigation} {collision} {strobe} {port}");
            notes.set("LIGHTS", line);
        }
        let search = [Lamp::Docking, Lamp::Landing];
        match search.iter().position(|lamp| self.lit.contains(lamp)) {
            Some(place) => notes.set("LANDDOCKLIGHT", place + 1),
            None => notes.remove("LANDDOCKLIGHT"),
        }
    }
}
// ANCHOR_END: notes

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scenario_remembers_the_lights() {
        let mut notes = Notes::default();
        notes.set("LIGHTS", "1 0 1 0");
        notes.set("LANDDOCKLIGHT", 2);
        let mut lamps = Lamps {
            lit: Lamps::read(&notes).expect("numbers"),
            ..Lamps::default()
        };
        let lit = [Lamp::Navigation, Lamp::Strobe, Lamp::Landing];
        assert_eq!(lamps.lit, BTreeSet::from(lit));
        let mut again = Notes::default();
        lamps.write(&mut again);
        assert_eq!(again.get("LIGHTS"), Some("1 0 1 0"));
        assert_eq!(again.get("LANDDOCKLIGHT"), Some("2"));

        lamps.toggle(Lamp::Docking);
        assert!(!lamps.lit.contains(&Lamp::Landing));
        for lamp in Lamp::ALL {
            lamps.switch(lamp, false);
        }
        lamps.write(&mut again);
        assert_eq!([again.get("LIGHTS"), again.get("LANDDOCKLIGHT")], [None; 2]);
    }
}
