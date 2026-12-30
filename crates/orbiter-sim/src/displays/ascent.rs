//! The display for the ascent of a Space Shuttle.
//!
//! Port of: Src/Vessel/Atlantis/Atlantis/AscentAP.cpp
//!
//! What it shows is decided in [`orbiter_core::mfd::ascent`].

use std::f64::consts::TAU;

use bevy::prelude::*;
use orbiter_core::ascent::inclination;
use orbiter_core::elements::Orbit;
use orbiter_core::glam::DVec3;
use orbiter_core::mfd::Button;
use orbiter_core::mfd::ascent::{Burn, Facts, Flight, MissionTime, Page, Plan, draw};
use orbiter_core::sketch::Sketch;

use super::{About, Answer, Cockpit, Instrument, nothing};
use crate::ascent::{AscentPilot, EARLY, Raise, disengage, engage};
use crate::celestials::Rotation;
use crate::ships::Course;
use crate::stack::{Shuttle, Stage};

// ANCHOR: mode
/// The display of the ascent autopilot. Only a shuttle has it. C++: `AscentApMfd`.
#[derive(Clone, Copy, Debug, Default)]
pub struct AscentMode {
    /// Whether the page with the engines is open. C++: `cpg`.
    shows_engines: bool,
    /// What the ship was doing when the display looked last.
    seen: Option<Seen>,
}

/// Which buttons there are depends on this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seen {
    /// It waits on the pad.
    Waiting,
    /// The autopilot flies, also during the countdown.
    Guided,
    /// The crew flies.
    ByHand,
}

impl Seen {
    fn new(cockpit: Cockpit) -> Option<Self> {
        let Cockpit { world, ship } = cockpit;
        let (pilot, shuttle) = pilot(world, ship)?;
        Some(match shuttle.stage {
            _ if pilot.is_on => Self::Guided,
            Stage::Pad => Self::Waiting,
            _ => Self::ByHand,
        })
    }
}

fn pilot(world: &World, ship: Entity) -> Option<(&AscentPilot, &Shuttle)> {
    world.get(ship).zip(world.get(ship))
}

impl Instrument for AscentMode {
    fn about(&self) -> About {
        About {
            name: "Ascent",
            kind: "AscentAP",
            key: 'B',
        }
    }

    fn is_for(&self, cockpit: Cockpit) -> bool {
        pilot(cockpit.world, cockpit.ship).is_some()
    }

    /// C++: `AscentApMfd::ButtonMenu`.
    fn buttons(&self) -> &[Button] {
        const PAGES: [Button; 2] = [
            Button::new("PG-", ',', ["Prev page", ""]),
            Button::new("PG+", '.', ["Next page", ""]),
        ];
        const LAUNCH: Button = Button::new("L", 'L', ["Launch", ""]);
        const PLAN: [Button; 8] = [
            LAUNCH,
            PAGES[0],
            PAGES[1],
            Button::new("AZ-", ';', ["Decrease Launch", "azimuth"]).speeding_up(),
            Button::new("AZ+", '\'', ["Increase Launch", "azimuth"]).speeding_up(),
            Button::new("AL-", '-', ["Decrease Target", "altitude"]).speeding_up(),
            Button::new("AL+", '=', ["Increase Target", "altitude"]).speeding_up(),
            Button::new("OM2", 'O', ["Schedule OMS2", ""]),
        ];
        const ENGINES: [Button; 3] = [LAUNCH, PAGES[0], PAGES[1]];
        const GUIDED: [Button; 3] = [
            Button::new("DA", 'D', ["Disengage AP", ""]),
            PAGES[0],
            PAGES[1],
        ];
        const BY_HAND: [Button; 3] = [
            Button::new("EA", 'E', ["Engage AP", ""]),
            PAGES[0],
            PAGES[1],
        ];
        match self.seen {
            None => &[],
            Some(Seen::Waiting) if self.shows_engines => &ENGINES,
            Some(Seen::Waiting) => &PLAN,
            Some(Seen::Guided) => &GUIDED,
            Some(Seen::ByHand) => &BY_HAND,
        }
    }

    fn observe(&mut self, cockpit: Cockpit) {
        self.seen = Seen::new(cockpit);
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        let facts = self.facts(cockpit);
        facts.map_or_else(|| nothing("Ascent"), |facts| draw(&facts))
    }

    /// C++: `AscentApMfd::ConsumeKeyBuffered`.
    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
        /// The smallest change of an angle, in radians, and of a distance, in meters.
        const STEP: [f64; 2] = [0.1 * TAU / 360.0, 100.0];
        let Some(mut pilot) = world.get_mut::<AscentPilot>(ship) else {
            return Answer::Ignored;
        };
        match key {
            ',' | '.' => self.shows_engines = !self.shows_engines,
            // DIVERGES: in the original, an azimuth ends at north, from both sides.
            ';' => pilot.azimuth = (pilot.azimuth - STEP[0]).rem_euclid(TAU),
            '\'' => pilot.azimuth = (pilot.azimuth + STEP[0]).rem_euclid(TAU),
            '-' => pilot.altitude = (pilot.altitude - STEP[1]).max(0.0),
            '=' => pilot.altitude += STEP[1],
            'O' => pilot.makes_round = !pilot.makes_round,
            'L' | 'E' => engage(world, ship),
            'D' => disengage(world, ship),
            _ => return Answer::Ignored,
        }
        self.seen = Seen::new(Cockpit { world, ship });
        Answer::Done
    }

    // DIVERGES: the time has tenths of a second, and the original draws it in every frame.
    fn interval(&self) -> f64 {
        0.1
    }
}
// ANCHOR_END: mode

// ANCHOR: facts
impl AscentMode {
    /// C++: `AscentApMfd::Update`.
    fn facts(&self, cockpit: Cockpit) -> Option<Facts> {
        let Cockpit { world, ship } = cockpit;
        let (pilot, shuttle) = pilot(world, ship)?;
        let time = shuttle.time(cockpit.clock().now());
        let has_boosters = shuttle.stage.has_boosters();
        let page = if self.shows_engines {
            let gimbal = shuttle.gimbal;
            let main = shuttle
                .stage
                .has_tank()
                .then(|| gimbal.main_engines(has_boosters));
            let boosters = has_boosters.then(|| gimbal.boosters());
            Page::Engines(main.unwrap_or([DVec3::Z; 3]), boosters)
        } else if shuttle.stage == Stage::Pad {
            Page::Plan(plan(cockpit, pilot)?)
        } else {
            Page::Flight(flight(cockpit, pilot, shuttle)?)
        };
        Some(Facts {
            time: MissionTime(time.unwrap_or_default()),
            is_on: pilot.is_on,
            page,
        })
    }
}

fn plan(cockpit: Cockpit, pilot: &AscentPilot) -> Option<Plan> {
    let body = cockpit.center(cockpit.ship)?;
    let around = cockpit.nearby()?;
    let radius = cockpit.radius(body)?;
    let Rotation(spin) = cockpit.world.get(body)?;
    let latitude = around.place.latitude;
    let speeds = [
        (cockpit.mu(body)? / (radius + pilot.altitude)).sqrt(),
        spin.rate() * radius * latitude.cos(),
    ];
    Some(Plan {
        azimuth: pilot.azimuth,
        inclination: inclination(latitude, pilot.azimuth, speeds),
        altitude: pilot.altitude,
        makes_round: pilot.makes_round,
    })
}

fn flight(cockpit: Cockpit, pilot: &AscentPilot, shuttle: &Shuttle) -> Option<Flight> {
    let Cockpit { world, ship } = cockpit;
    let body = cockpit.center(ship)?;
    let around = cockpit.nearby()?;
    let orbit = Orbit::from_state(world.get::<Course>(ship)?.0, cockpit.mu(body)?);
    let far = orbit.apoapsis_distance().unwrap_or(f64::INFINITY);
    let distances = [far, orbit.periapsis_distance()];
    let radius = cockpit.radius(body)?;
    let is_alone = pilot.is_on && !shuttle.stage.has_tank();
    let burn = match (pilot.raise, shuttle.log.round) {
        _ if !is_alone => None,
        (Some(Raise::At(_)), _) => None,
        (Some(Raise::Burning), _) => Some(Burn::Raise),
        (None, [None, _]) if pilot.makes_round => {
            let wait = orbit.time_to_apoapsis(0.0)? - EARLY;
            let time = shuttle.time(cockpit.clock().now())?;
            Some(Burn::Later(time + wait))
        }
        (None, [Some(_), None]) => Some(Burn::Round),
        _ => None,
    };
    Some(Flight {
        azimuth: [around.angles.heading, pilot.aim.azimuth],
        pitch: [around.angles.pitch, pilot.aim.pitch],
        heights: distances.map(|distance| distance - radius),
        goal: pilot.altitude,
        burn,
    })
}
// ANCHOR_END: facts
