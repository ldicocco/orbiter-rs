//! What a rocket engine does: thrust, torque, and the propellant that it costs.
//!
//! Port of: Src/Orbiter/Vessel.cpp

use glam::{DAffine3, DVec3};

// ANCHOR: engine
/// An engine. The place and the direction are in the axes of the ship.
/// C++: `ThrustSpec`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Engine {
    /// Where it pushes. C++: `ref`.
    pub place: DVec3,
    /// To where it pushes the ship, with length 1. C++: `dir`.
    pub direction: DVec3,
    /// The largest thrust in vacuum, in newtons. C++: `maxth0`.
    pub thrust: f64,
    /// The speed of the exhaust in vacuum, in m/s. C++: `isp0`.
    pub exhaust_speed: f64,
    /// How much of the thrust is lost per pascal of air pressure. C++: `pfac`.
    pub loss_in_air: f64,
}

impl Engine {
    /// How much propellant leaves the engine each second, in kg/s, at a level from 0 to 1.
    /// The air does not change it.
    pub fn flow(&self, level: f64) -> f64 {
        self.thrust * level / self.exhaust_speed
    }

    /// The force on the ship, in newtons, at a level and in air of a pressure in pascals.
    /// C++: `Vessel::ThrusterAtmScale`.
    pub fn force(&self, level: f64, pressure: f64) -> DVec3 {
        let left = (1.0 - pressure * self.loss_in_air).max(0.0);
        self.direction * (self.thrust * level * left)
    }

    /// The torque of a force that acts where the engine is, in N·m. The frame is
    /// left-handed, and the force comes first in the product.
    pub fn torque(&self, force: DVec3) -> DVec3 {
        force.cross(self.place)
    }
}
// ANCHOR_END: engine

// ANCHOR: moved
impl Engine {
    /// This engine where a moving part of the ship has carried it.
    /// C++: `VESSEL::SetThrusterDir`.
    #[must_use]
    pub fn moved(&self, change: &DAffine3) -> Self {
        Self {
            place: change.transform_point3(self.place),
            direction: change.transform_vector3(self.direction).normalize(),
            ..*self
        }
    }
}
// ANCHOR_END: moved

// ANCHOR: rocket
/// How much faster a ship becomes that burns from one mass to another, in m/s: the equation
/// of Tsiolkovsky.
pub fn gain(exhaust_speed: f64, before: f64, after: f64) -> f64 {
    exhaust_speed * (before / after).ln()
}

/// The propellant for a change of the velocity, in the unit of the mass `before`.
pub fn propellant(exhaust_speed: f64, before: f64, change: f64) -> f64 {
    before * -(-change / exhaust_speed).exp_m1()
}

/// How long an engine with a thrust in newtons burns for a change of the velocity, in
/// seconds.
pub fn burn_time(thrust: f64, exhaust_speed: f64, before: f64, change: f64) -> f64 {
    propellant(exhaust_speed, before, change) * exhaust_speed / thrust
}
// ANCHOR_END: rocket

// ANCHOR: mean
/// The mass with which a constant force gives a ship the same speed as if its mass went
/// down from `before` by `burned` during the push.
pub fn mean_mass(before: f64, burned: f64) -> f64 {
    let part = burned / before;
    if part == 0.0 {
        before
    } else {
        burned / -(-part).ln_1p()
    }
}
// ANCHOR_END: mean

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_close;

    use super::*;

    const MAIN: Engine = Engine {
        place: DVec3::new(1.0, 0.0, -7.7),
        direction: DVec3::Z,
        thrust: 1.6e5,
        exhaust_speed: 4e4,
        loss_in_air: 0.2 / 101.4e3,
    };

    #[test]
    fn thrust_is_the_momentum_of_the_exhaust() {
        assert_eq!(MAIN.flow(1.0), 4.0);
        assert_eq!(MAIN.force(0.5, 0.0), DVec3::Z * 8e4);
        assert_eq!(MAIN.flow(0.5) * MAIN.exhaust_speed, 8e4);
    }

    #[test]
    fn air_takes_a_part_of_the_thrust() {
        assert_close(MAIN.force(1.0, 101.4e3).z, 1.28e5, 1e-15);
        // Deep in the air of Venus nothing is left, but the engine does not pull.
        assert_eq!(MAIN.force(1.0, 9.2e6), DVec3::ZERO);
    }

    #[test]
    fn an_engine_on_the_right_turns_the_nose_to_the_left() {
        let torque = MAIN.torque(MAIN.force(1.0, 0.0));
        assert_eq!(torque, DVec3::Y * 1.6e5);
    }

    #[test]
    fn the_two_forms_of_the_rocket_equation_agree() {
        let before = 24_500.0;
        let after = before - propellant(4e4, before, 5000.0);
        assert_close(gain(4e4, before, after), 5000.0, 1e-13);
    }

    // ANCHOR: test_mean
    #[test]
    fn one_long_step_is_as_good_as_many_short_ones() {
        let (before, burned) = (24_500.0, 12_900.0);
        let time = burned / MAIN.flow(1.0);
        let gained = MAIN.thrust / mean_mass(before, burned) * time;
        assert_close(gained, gain(4e4, before, before - burned), 1e-14);
        assert_close(burn_time(1.6e5, 4e4, before, gained), time, 1e-14);
        // Nearly nothing and nothing at all are no special cases.
        assert_close(mean_mass(before, 1e-6), before, 1e-10);
        assert_eq!(mean_mass(before, 0.0), before);
    }
    // ANCHOR_END: test_mean
}
