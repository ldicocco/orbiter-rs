//! Lights on ships: the ones that others shall see, and the ones that light the way.
//!
//! Port of: Orbitersdk/include/OrbiterAPI.h, Src/Orbiter/LightEmitter.cpp,
//!   Src/Vessel/DeltaGlider/LightSubsys.cpp
//! Not ported: the light of the instruments and the flood light in the cockpit
//!
//! The drawing is in `orbiter-view`.

use glam::DVec3;
use serde::Deserialize;

// ANCHOR: beacon
/// A light that others shall see. C++: `BEACONLIGHTSPEC`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beacon {
    /// The switch that turns it on.
    pub lamp: Lamp,
    /// Where it is, in the axes of the ship.
    pub place: DVec3,
    /// Its color: red, green and blue from 0 to 1.
    pub color: [f64; 3],
    /// Its radius, in meters.
    pub size: f64,
    /// How much of its size is left far away: 0 for a thing that shrinks like any other,
    /// 1 for a light that is always equally large in the picture.
    pub falloff: f64,
    /// When it flashes. Otherwise it is on all the time.
    pub flash: Option<Flash>,
}

/// The rhythm of a flashing light, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flash {
    /// From one flash to the next.
    pub period: f64,
    /// How long it lasts.
    pub duration: f64,
    /// When the first one begins.
    pub offset: f64,
}

impl Beacon {
    /// Whether it shines at a time in seconds, if somebody has turned it on.
    pub fn shines_at(&self, time: f64) -> bool {
        self.flash.is_none_or(|flash| {
            (time + flash.offset).rem_euclid(flash.period) < flash.duration
        })
    }

    /// Its radius in the picture from a distance, both in meters. A bright light far away
    /// looks larger than it is.
    pub fn seen_from(&self, distance: f64) -> f64 {
        /// Up to here it is as large as it is.
        const NEAR: f64 = 30.0;
        self.size * (distance / NEAR).max(1.0).powf(self.falloff)
    }
}
// ANCHOR_END: beacon

// ANCHOR: lamp
/// The switches of the lights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Lamp {
    /// Red on the left, green on the right, white behind.
    Navigation,
    /// The slow red flashes of a ship whose engines run.
    Collision,
    /// The quick white flashes at the ends of the wings.
    Strobe,
    /// A white light at the docking port.
    Port,
    /// A search light for the last meters before the dock.
    Docking,
    /// A search light for the runway.
    Landing,
}

impl Lamp {
    /// All of them.
    pub const ALL: [Self; 6] = [
        Self::Navigation,
        Self::Collision,
        Self::Strobe,
        Self::Port,
        Self::Docking,
        Self::Landing,
    ];
}

/// Something that lights the ground, a dock or the ship itself. C++: `LightEmitter`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// What turns it on.
    pub source: Source,
    /// Where it is, in the axes of the ship.
    pub place: DVec3,
    /// Its color: red, green and blue.
    pub color: [f64; 3],
    /// How far it reaches, in meters.
    pub range: f64,
    /// How it becomes weaker over a distance d: 1 / (a + b d + c d²).
    pub attenuation: [f64; 3],
    /// If it is a search light: its direction, and the angles of its bright cone and of
    /// its whole one, in radians.
    pub cone: Option<(DVec3, [f64; 2])>,
}

/// What makes a light shine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A switch.
    Lamp(Lamp),
    /// The fire of an engine, as an index.
    Engine(usize),
}

impl Light {
    /// How bright it is at a distance in meters, compared with its lamp.
    pub fn at(&self, distance: f64) -> f64 {
        let [constant, linear, square] = self.attenuation;
        if distance > self.range {
            0.0
        } else {
            1.0 / (constant + distance * (linear + distance * square))
        }
    }
}
// ANCHOR_END: lamp

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ships::delta_glider;

    #[test]
    fn the_strobes_flash_together_and_the_beacons_in_turn() {
        let glider = delta_glider(false);
        let flashes = |lamp, time: f64| {
            let beacons = glider.beacons.iter();
            let of_lamp = beacons.filter(move |beacon| beacon.lamp == lamp);
            of_lamp.filter(|beacon| beacon.shines_at(time)).count()
        };
        let most = |lamp| {
            let times = (0..4000).map(|step| f64::from(step) / 1000.0);
            times.map(|time| flashes(lamp, time)).max()
        };
        assert_eq!(flashes(Lamp::Navigation, 0.123), 3);
        assert_eq!(most(Lamp::Collision), Some(1));
        assert_eq!(most(Lamp::Strobe), Some(1));
        assert_eq!(flashes(Lamp::Port, 77.0), 1);
    }

    #[test]
    fn a_search_light_ends_at_its_range() {
        let glider = delta_glider(false);
        let mut lights = glider.lights.iter();
        let landing = lights
            .find(|light| light.source == Source::Lamp(Lamp::Landing))
            .expect("a light for landings");
        assert!(landing.at(100.0) > landing.at(1000.0));
        assert_eq!(landing.at(5001.0), 0.0);
    }
}
