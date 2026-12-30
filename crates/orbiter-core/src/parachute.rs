//! Parachutes that open by themselves.
//!
//! Port of: Src/Vessel/ShuttleA/ShuttleA_PL/ShuttleA_pl.cpp
//!
//! For the physics, a parachute is a wing without lift. For the picture, it is one more
//! mesh.

use glam::DVec3;

use crate::aerodynamics::Airfoil;

// ANCHOR: stage
/// How far a load has come on its way down. C++: `ShuttleA_PL::Parachute_mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Stage {
    /// Both parachutes are still in their bag.
    #[default]
    Folded,
    /// The small one brakes the load, and holds it steady.
    Small,
    /// The large one carries it.
    Large,
    /// It has touched the ground, and the parachutes are gone.
    Down,
}

impl Stage {
    /// All stages, in the order of their numbers in a scenario.
    pub const ALL: [Self; 4] = [Self::Folded, Self::Small, Self::Large, Self::Down];
}

/// What a parachute does to the load, and what it looks like.
#[derive(Clone, Debug, PartialEq)]
pub struct Parachute {
    /// The drag.
    pub airfoil: Airfoil,
    /// The name of its mesh, and where it is.
    pub mesh: (String, DVec3),
}

/// A bag with a small and a large parachute.
#[derive(Clone, Debug, PartialEq)]
pub struct Bag {
    /// The first one.
    pub small: Parachute,
    /// The second one.
    pub large: Parachute,
}

impl Bag {
    /// The parachute that is out at a stage.
    pub fn open(&self, stage: Stage) -> Option<&Parachute> {
        match stage {
            Stage::Folded | Stage::Down => None,
            Stage::Small => Some(&self.small),
            Stage::Large => Some(&self.large),
        }
    }
}
// ANCHOR_END: stage

// ANCHOR: descent
/// What the bag feels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surroundings {
    /// Whether the load still hangs on a ship.
    pub is_held: bool,
    /// The dynamic pressure of the air, in pascals.
    pub pressure: f64,
    /// The height above the mean radius, in meters.
    pub altitude: f64,
    /// Whether the load touches the ground.
    pub touches: bool,
}

/// A load with parachutes on its way down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Descent {
    /// Where on its way it is.
    pub stage: Stage,
    /// For how many seconds it has been alone. C++: `timer`.
    pub alone: f64,
}

impl Descent {
    /// The same after a step of some seconds. C++: `ShuttleA_PL::clbkPostStep`.
    #[must_use]
    pub fn after(self, around: &Surroundings, seconds: f64) -> Self {
        /// The ship has to be far enough away first. C++: `DROGUE_DEPLOY_DELAY`.
        const PATIENCE: f64 = 8.0;
        let Self { stage, alone } = self;
        let Surroundings {
            is_held,
            pressure,
            altitude,
            touches,
        } = *around;
        let next = |is_time, next| if is_time { next } else { stage };
        match stage {
            Stage::Folded => {
                let alone = if is_held { 0.0 } else { alone + seconds };
                let is_fast = pressure > 50e3 || (pressure > 1e3 && altitude < 5e3);
                Self {
                    stage: next(alone >= PATIENCE && is_fast, Stage::Small),
                    alone,
                }
            }
            Stage::Small => Self {
                stage: next(altitude < 3e3, Stage::Large),
                alone,
            },
            Stage::Large => Self {
                stage: next(touches, Stage::Down),
                alone,
            },
            Stage::Down => self,
        }
    }
}
// ANCHOR_END: descent

// ANCHOR: speed
/// The speed at which drag carries a weight, in m/s: a mass in kilograms on a drag area,
/// the drag coefficient times the area, in m². `gravity` is in m/s², and `density` that of
/// the air, in kg/m³.
pub fn sinking_speed(mass: f64, gravity: f64, density: f64, drag_area: f64) -> f64 {
    (2.0 * mass * gravity / (density * drag_area)).sqrt()
}
// ANCHOR_END: speed

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, cases, numbers, section};

    use super::*;

    // ANCHOR: test_descent
    #[test]
    fn they_open_when_those_of_the_original_do() {
        for fall in cases(&section("ships", "parachutes")) {
            let mut descent = Descent::default();
            for second in cases(fall) {
                let [held, pressure, altitude, touches, stage, alone] = numbers(second);
                let around = Surroundings {
                    is_held: held != 0.0,
                    pressure,
                    altitude,
                    touches: touches != 0.0,
                };
                descent = descent.after(&around, 1.0);
                assert_eq!(f64::from(descent.stage as u8), stage, "{second}");
                assert_eq!(descent.alone, alone);
            }
        }
    }
    // ANCHOR_END: test_descent

    #[test]
    fn a_container_comes_down_too_fast() {
        // The large one has a drag coefficient of 0.025 and 2500 m².
        let speed = sinking_speed(20_000.0, 9.81, 1.225, 0.025 * 2500.0);
        assert_close(speed, 71.6, 1e-3);
    }
}
