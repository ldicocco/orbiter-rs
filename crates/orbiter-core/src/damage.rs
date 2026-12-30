//! Wings that can break.
//!
//! Port of: Src/Vessel/DeltaGlider/DeltaGlider.cpp
//! Not ported: the top hatch that jams and is torn off in a strong wind

use glam::DVec3;

use crate::aerodynamics::{AirControl, Airframe, Lift};
use crate::dice::Dice;

// ANCHOR: strength
/// What the wings of a ship can bear.
#[derive(Clone, Debug, PartialEq)]
pub struct Strength {
    /// The area that carries the lift, in m².
    pub area: f64,
    /// The largest load on it from below, in pascals. C++: `WINGLOAD_MAX`.
    pub most: f64,
    /// The largest load from above, a negative number. C++: `WINGLOAD_MIN`.
    pub least: f64,
    /// The largest dynamic pressure, in pascals. C++: `DYNP_MAX`.
    pub pressure: f64,
    /// The meshes and groups of the left and the right aileron, which can come off.
    pub ailerons: [Vec<[usize; 2]>; 2],
}

impl Strength {
    /// How many times in a second something would break, on average, at a lift in newtons
    /// and a dynamic pressure in pascals. Zero as long as the ship can bear them.
    /// C++: `DeltaGlider::TestDamage`.
    pub fn danger(&self, lift: f64, pressure: f64) -> f64 {
        let load = lift / self.area;
        let overload = (load - self.most).max(self.least - load);
        let overpressure = pressure - self.pressure;
        (5e-5 * overload).max(1e-5 * overpressure).max(0.0)
    }
}

/// The probability that something happens within so many seconds that happens `rate` times
/// in a second on average: 1 − e^(−rate · seconds).
pub fn chance(rate: f64, seconds: f64) -> f64 {
    -(-rate * seconds).exp_m1()
}
// ANCHOR_END: strength

// ANCHOR: damage
/// What is left of the wings. The first of two is always the left one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Damage {
    /// How much each wing still carries, from 0 to 1. C++: `lwingstatus`.
    pub wings: [f64; 2],
    /// Whether each aileron is still there. C++: `aileronfail`.
    pub ailerons: [bool; 2],
}

impl Default for Damage {
    fn default() -> Self {
        Self {
            wings: [1.0; 2],
            ailerons: [true; 2],
        }
    }
}

impl Damage {
    /// Breaks something. The dice say what, and the danger how badly.
    pub fn strike(&mut self, danger: f64, dice: &mut Dice) {
        let side = usize::from(dice.hits(0.5));
        if dice.hits(0.5) {
            self.wings[side] *= (-danger * dice.roll()).exp();
        } else {
            self.ailerons[side] = false;
        }
    }

    /// The wings as they are now. C++: `DeltaGlider::ApplyDamage`.
    // DIVERGES: when the left aileron fails, the original takes away the force of the right
    // one, and the picture of any of them.
    pub fn applied_to(&self, whole: &Airframe) -> Airframe {
        let mut frame = whole.clone();
        let [left, right] = self.wings;
        for wing in &mut frame.airfoils {
            if wing.lift == Lift::Vertical {
                // Each wing carries 35 of the 90 square meters, and the hull the rest.
                wing.area *= (35.0 * (left + right) + 20.0) / 90.0;
                wing.place += DVec3::X * 3.0 * (right - left);
            }
        }
        frame.surfaces.retain(|surface| {
            let side = usize::from(surface.place.x > 0.0);
            surface.control != AirControl::Aileron || self.ailerons[side]
        });
        frame
    }
}
// ANCHOR_END: damage

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_close;

    use super::*;
    use crate::aerodynamics::{AirControls, Posture, Stream};
    use crate::ships::delta_glider;

    #[test]
    fn a_ship_bears_what_it_was_built_for() {
        let glider = delta_glider(false).strength.expect("wings that can break");
        assert_eq!(glider.danger(16e3 * 190.0, 300e3), 0.0);
        assert_eq!(glider.danger(-10e3 * 190.0, 0.0), 0.0);
        assert_close(glider.danger(0.0, 400e3), 1.0, 1e-12);
        assert_close(glider.danger(26e3 * 190.0, 0.0), 0.5, 1e-12);
        assert_close(glider.danger(-30e3 * 190.0, 0.0), 1.0, 1e-12);
    }

    // ANCHOR: test_chance
    /// The danger of a second is the same, however many steps it has.
    #[test]
    fn the_frame_rate_does_not_matter() {
        let survives = |steps: i32| {
            let step = chance(0.7, 1.0 / f64::from(steps));
            (1.0 - step).powi(steps)
        };
        assert_close(survives(1), survives(1000), 1e-12);

        // The same with dice instead of formulas.
        let broken = |steps: u32| {
            let mut dice = Dice(1);
            let step = chance(0.7, 1.0 / f64::from(steps));
            let ships = (0..20_000).filter(|_| (0..steps).any(|_| dice.hits(step)));
            ships.count() as f64 / 20_000.0
        };
        let expected = chance(0.7, 1.0);
        for steps in [1, 10, 60] {
            assert!((broken(steps) - expected).abs() < 0.01, "{steps}");
        }
    }
    // ANCHOR_END: test_chance

    #[test]
    fn a_ship_leans_to_its_broken_wing() {
        let whole = delta_glider(false).airframe;
        let load = |damage: Damage| {
            damage.applied_to(&whole).load(&Posture {
                stream: Stream {
                    velocity: DVec3::new(0.0, -20.0, 200.0),
                    density: 1.0,
                    mach: 0.6,
                },
                spin: DVec3::ZERO,
                controls: AirControls::default(),
                states: &[],
                stopping: DVec3::INFINITY,
                bulk: 1e5,
            })
        };
        let sound = load(Damage::default());
        assert!(sound.torque.z.abs() < 1e-6 * sound.lift);
        let hurt = load(Damage {
            wings: [0.5, 1.0],
            ..Damage::default()
        });
        assert!(hurt.lift < sound.lift);
        // The right wing lifts, so the ship banks to the left.
        assert!(hurt.torque.z < 0.0 && hurt.torque.z.abs() > hurt.lift);
    }

    #[test]
    fn dice_break_everything_in_the_end() {
        let mut dice = Dice(3);
        let mut damage = Damage::default();
        for _ in 0..50 {
            damage.strike(1.0, &mut dice);
        }
        assert_eq!(damage.ailerons, [false; 2]);
        assert!(damage.wings.iter().all(|&left| left < 0.1));
        let frame = damage.applied_to(&delta_glider(false).airframe);
        assert_eq!(frame.surfaces.len(), 3);
    }
}
