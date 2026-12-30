//! Engines that turn, so that a rocket flies to where it shall.
//!
//! Port of: Src/Vessel/Atlantis/Atlantis/Atlantis.cpp,
//!   Src/Vessel/Atlantis/Atlantis_Tank/Atlantis_Tank.cpp

use glam::DVec3;

// ANCHOR: gimbal
/// How far the engines of the shuttle are turned, in radians: for pitch, for yaw and for
/// roll. C++: `Atlantis::gimbal_pos`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gimbal(pub DVec3);

/// How a ship turns at the moment, and how it shall turn, about its axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    /// The spin, in rad/s.
    pub spin: DVec3,
    /// How the spin changes, in rad/s².
    pub change: DVec3,
    /// The spin that it shall have.
    pub wanted: DVec3,
}

/// The angles before the launch: through the center of mass of the whole stack, roughly.
/// C++: `THRUSTGIMBAL_LAUNCH`.
// DIVERGES: the original writes the sine of the angle into the variable for the angle.
impl Default for Gimbal {
    fn default() -> Self {
        Self(DVec3::X * -2.3_f64.to_radians())
    }
}
// ANCHOR_END: gimbal

// ANCHOR: follow
impl Gimbal {
    /// Turns the engines a little. If the shuttle turns too fast, or begins to, they push
    /// against it. C++: `Atlantis::AutoGimbal`.
    // DIVERGES: the original adds the same angles for yaw and roll in every frame. On a
    // faster computer its engines are quicker. Here, 60 frames per second are the limit.
    pub fn follow(&mut self, swing: &Swing, step: f64, has_boosters: bool) {
        /// The frames per second for which the numbers below are made.
        const RATE: f64 = 60.0;
        /// The fastest turn for the pitch, in rad/s.
        const FASTEST: f64 = 0.3;
        let error = swing.spin - swing.wanted;
        let part = (step * RATE).min(1.0);
        let pitch = 2.0 * error.x + swing.change.x;
        let yaw = 0.1 * error.y + 0.03 * swing.change.y;
        let (roll, most) = if has_boosters {
            (0.1 * error.z + 0.03 * swing.change.z, 8.0_f64)
        } else {
            (0.08 * error.z + 0.05 * swing.change.z, 6.0_f64)
        };
        let most = DVec3::new(0.0, 4.0_f64.to_radians(), most.to_radians());
        let least = DVec3::new(-21.0_f64.to_radians(), -most.y, -most.z);
        let pitch = pitch.clamp(-FASTEST * step, FASTEST * step);
        let turn = DVec3::new(pitch, yaw * part, roll * part);
        self.0 = (self.0 + turn).clamp(least, most);
    }
}
// ANCHOR_END: follow

// ANCHOR: directions
impl Gimbal {
    /// To where the left, the right and the upper main engine push. As long as there are
    /// boosters, the main engines do nothing for yaw and roll.
    /// C++: `Atlantis::SetSSMEGimbal`.
    pub fn main_engines(&self, has_boosters: bool) -> [DVec3; 3] {
        let DVec3 { x: pitch, y, z } = self.0;
        let [yaw, roll] = if has_boosters { [0.0; 2] } else { [y, z] };
        [pitch - roll, pitch + roll, pitch].map(|up| direction(up, -yaw))
    }

    /// To where the left and the right booster push, each in its own axes. The right one
    /// hangs on the tank the other way round. C++: `Atlantis_Tank::SetSRBGimbal`.
    pub fn boosters(&self) -> [DVec3; 2] {
        let DVec3 {
            x: pitch,
            y: yaw,
            z: roll,
        } = self.0;
        [direction(pitch - roll, -yaw), direction(-pitch - roll, yaw)]
    }
}

/// Forward, but this far up and to the right.
fn direction(up: f64, right: f64) -> DVec3 {
    let [x, y] = [right.sin(), up.sin()];
    DVec3::new(x, y, (1.0 - x * x - y * y).sqrt())
}
// ANCHOR_END: directions

// ANCHOR: thrusters
/// The small thrusters when the main engines are off: three levels from −1 to 1, for
/// the nose up, the nose to the left, and the right wing down.
/// C++: `Atlantis::AutoRCS`.
pub fn thrusters(swing: &Swing) -> DVec3 {
    const HARD: DVec3 = DVec3::new(4.0, 0.2, 0.2);
    const CALM: DVec3 = DVec3::new(2.0, 0.06, 0.06);
    let levels = HARD * (swing.wanted - swing.spin) - CALM * swing.change;
    levels.clamp(DVec3::NEG_ONE, DVec3::ONE)
}
// ANCHOR_END: thrusters

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_near, cases, numbers, section};

    use super::*;

    // ANCHOR: test_gimbal
    #[test]
    fn the_engines_turn_as_in_the_original() {
        let mut gimbal = Gimbal::default();
        for (number, case) in cases(&section("shuttle", "gimbals")).iter().enumerate() {
            let vector = |key| DVec3::from_array(numbers(&case[key]));
            let swing = Swing {
                spin: vector("spin"),
                change: vector("change"),
                wanted: vector("wanted"),
            };
            let has_boosters = number < 100;
            gimbal.follow(&swing, 1.0 / 60.0, has_boosters);
            assert_near(gimbal.0, numbers(&case["angles"]), 1e-13);
            let engines = gimbal.main_engines(has_boosters);
            for (engine, key) in engines.into_iter().zip(["left", "right", "top"]) {
                assert_near(engine, numbers(&case[key]), 1e-14);
            }
            if has_boosters {
                let keys = ["booster_left", "booster_right"];
                for (engine, key) in gimbal.boosters().into_iter().zip(keys) {
                    assert_near(engine, numbers(&case[key]), 1e-14);
                }
            }
            assert_near(thrusters(&swing), numbers(&case["thrusters"]), 1e-13);
        }
    }
    // ANCHOR_END: test_gimbal

    #[test]
    fn a_fast_computer_does_not_make_the_engines_faster() {
        let swing = Swing {
            spin: DVec3::new(0.0, 0.01, 0.01),
            change: DVec3::ZERO,
            wanted: DVec3::ZERO,
        };
        let [slow, fast] = [1, 10].map(|parts| {
            let mut gimbal = Gimbal::default();
            for _ in 0..12 * parts {
                gimbal.follow(&swing, 1.0 / 60.0 / f64::from(parts), true);
            }
            gimbal.0
        });
        assert_near(slow, fast.into(), 1e-12);
    }
}
