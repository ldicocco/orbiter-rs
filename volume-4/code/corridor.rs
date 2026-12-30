//! A Delta-glider with ramjets on its way through the air: fast enough for the engines, and
//! not too fast for the wings.

use orbiter_core::attitude::Leveled;
use orbiter_core::glam::DQuat;
use orbiter_core::vessel::Group;
use orbiter_sim::engines::parts_with;
use orbiter_sim::ramjets::Breathing;
use orbiter_sim::vessels::Tank;
use volume_3::flight::Flight;

// ANCHOR: corridor
/// A climb at a constant dynamic pressure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corridor {
    /// The dynamic pressure that the pilot wants, in pascals: below the speed of sound,
    /// and for the ramjets.
    pub pressures: [f64; 2],
    /// The Mach number at which the ramjets begin to work.
    pub ignition: f64,
    /// The Mach number at which the rockets stop.
    pub handover: f64,
    /// The Mach number at which their work is done.
    pub end: f64,
    /// The angle of attack, in degrees.
    pub attack: f64,
}

/// The parts of the climb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    /// On the main engines.
    Rockets,
    /// On both.
    Both,
    /// On the ramjets.
    Ramjets,
}

impl Leg {
    /// Its engines.
    pub fn name(self) -> &'static str {
        match self {
            Self::Rockets => "rockets",
            Self::Both => "both",
            Self::Ramjets => "ramjets",
        }
    }
}

impl Corridor {
    /// Where the nose shall point: up if the air is too hard, and down if it is too thin.
    fn attitude(&self, flight: &Flight) -> DQuat {
        /// The path for a pressure that is right already, in degrees, and how much it
        /// changes for a pressure that is twice as large.
        const PATH: f64 = 4.0;
        const HASTE: f64 = 30.0;
        let around = flight.around();
        let pressure = around.stream.dynamic_pressure();
        let share = (around.stream.mach - 1.0) / (self.ignition - 1.0);
        let [gentle, hard] = self.pressures;
        let wanted = gentle + (hard - gentle) * share.clamp(0.0, 1.0);
        let path = PATH + HASTE * (pressure / wanted - 1.0);
        DQuat::from(Leveled {
            heading: around.angles.heading,
            pitch: (path.clamp(-2.0, 25.0) + self.attack).to_radians(),
            bank: 0.0,
        })
    }

    /// Flies along it, and calls `report` ten times per second.
    pub fn fly(&self, flight: &mut Flight, mut report: impl FnMut(Leg, &Flight)) {
        for (leg, until, levers) in [
            (Leg::Rockets, self.ignition, [1.0, 0.0]),
            (Leg::Both, self.handover, [1.0, 1.0]),
            (Leg::Ramjets, self.end, [0.0, 1.0]),
        ] {
            let [rockets, ramjets] = levers;
            flight.throttle(Group::Main, rockets);
            flight.throttle(Group::Ramjet, ramjets);
            flight.fly_as(1000.0, |flight| {
                report(leg, flight);
                let mach = flight.around().stream.mach;
                (mach < until && flight.around().altitude > 0.0)
                    .then(|| self.attitude(flight))
            });
        }
        flight.throttle(Group::Ramjet, 0.0);
    }
}
// ANCHOR_END: corridor

/// The thrust of the ramjets together, in newtons.
pub fn ramjets(flight: &Flight) -> f64 {
    let world = flight.app.world();
    let engines = parts_with::<Breathing>(world, flight.ship).into_iter();
    engines
        .filter_map(|engine| world.get::<Breathing>(engine))
        .map(|breathing| breathing.cycle.thrust)
        .sum()
}

/// What is in the tanks, in kilograms, in the order of the design.
pub fn tanks(flight: &Flight) -> Vec<f64> {
    let world = flight.app.world();
    let tanks = parts_with::<Tank>(world, flight.ship).into_iter();
    tanks
        .filter_map(|tank| Some(world.get::<Tank>(tank)?.contents))
        .collect()
}
