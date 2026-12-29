//! Ships that stand, roll and brake.

use orbiter_core::attitude::Leveled;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::system::System;
use orbiter_core::vessel::Group;
use orbiter_sim::advance;
use orbiter_sim::feet::Brakes;
use orbiter_sim::ground::Landed;
use orbiter_sim::pilot::Wheel;
use orbiter_sim::turning::Standing;

use crate::flight::{Failure, Flight};

/// A ship that stands on the ground, with its angles in degrees.
#[derive(Clone, Copy, Debug)]
pub struct Parked {
    /// The date, as a modified Julian day.
    pub date: f64,
    /// The class of the ship.
    pub class: &'static str,
    /// The body on which it stands.
    pub body: &'static str,
    /// The longitude and the latitude.
    pub place: [f64; 2],
    /// Where the nose points, from the north to the east.
    pub heading: f64,
    /// More lines for the ship, as in a scenario.
    pub notes: &'static str,
}

/// At the southeastern end of the runway in Florida, as in the scenario "DG-S ready for
/// takeoff".
impl Default for Parked {
    fn default() -> Self {
        Self {
            date: MJD_J2000,
            class: "DeltaGlider",
            body: "Earth",
            place: [-80.682_594, 28.596_924],
            heading: 330.01,
            notes: "GEAR 1 0",
        }
    }
}

impl Parked {
    /// The world at the beginning.
    pub fn begin(&self, orbiter: &Installation) -> Result<Flight, Failure> {
        self.begin_in(orbiter, |system| system)
    }

    /// The same in a solar system that is a little different.
    pub fn begin_in(
        &self,
        orbiter: &Installation,
        change: impl FnOnce(System) -> System,
    ) -> Result<Flight, Failure> {
        let [longitude, latitude] = self.place;
        let Self {
            date,
            class,
            body,
            heading,
            notes,
            ..
        } = self;
        let scenario = format!(
            "BEGIN_ENVIRONMENT\nSystem Sol\nDate MJD {date}\nEND_ENVIRONMENT\n\
             BEGIN_FOCUS\nShip Ship\nEND_FOCUS\n\
             BEGIN_SHIPS\nShip:{class}\nSTATUS Landed {body}\n\
             POS {longitude} {latitude}\nHEADING {heading}\n{notes}\nEND\nEND_SHIPS\n"
        );
        Flight::begin_in(orbiter, &scenario, change)
    }
}

impl Flight {
    /// Whether the ship stands so still that nobody computes it any more.
    pub fn is_landed(&self) -> bool {
        self.app.world().get::<Landed>(self.ship).is_some()
    }

    /// Lets go of a ship that stands, as a short push of an engine would.
    pub fn wake(&mut self) {
        let world = self.app.world_mut();
        world.entity_mut(self.ship).remove::<(Landed, Standing)>();
    }

    /// Lets the time pass while the pilot pulls both brakes, from 0 to 1. Returns the way
    /// over the ground, in meters.
    pub fn roll(&mut self, seconds: f64, step: f64, brakes: f64) -> f64 {
        let steps = (seconds / step).round() as u32;
        (0..steps).fold(0.0, |way, _| {
            let world = self.app.world_mut();
            if let Some(mut pedals) = world.get_mut::<Brakes>(self.ship) {
                pedals.hold(Wheel::Left, brakes);
                pedals.hold(Wheel::Right, brakes);
            }
            advance(world, step);
            let DVec3 { x, z, .. } = self.around().velocity;
            way + x.hypot(z) * step
        })
    }

    // ANCHOR: take_off
    /// Rolls with full thrust, and lifts the nose when it is fast enough: at a speed in
    /// m/s, by an angle in degrees. Returns the way over the ground when the ship
    /// leaves it.
    pub fn take_off(&mut self, speed: f64, pitch: f64) -> f64 {
        const STEP: f64 = 0.1;
        let runway = self.around().angles.heading;
        let start = self.around().height();
        let mut way = 0.0;
        self.throttle(Group::Main, 1.0);
        self.fly_as(120.0, |flight| {
            let around = flight.around();
            way += around.speed() * STEP;
            let pitch = if around.speed() > speed { pitch } else { 0.0 };
            let angles = Leveled {
                heading: runway,
                pitch: pitch.to_radians(),
                bank: 0.0,
            };
            (around.height() < start + 1.0).then(|| DQuat::from(angles))
        });
        way
    }
    // ANCHOR_END: take_off
}
