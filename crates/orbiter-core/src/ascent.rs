//! The way of the Space Shuttle into orbit: when to turn, where to, and with how much
//! thrust.
//!
//! Port of: Src/Vessel/Atlantis/Atlantis/AscentAP.cpp,
//!   Src/Vessel/Atlantis/Atlantis_SRB/Atlantis_SRB.cpp

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DQuat, DVec3};

use crate::attitude::Leveled;
use crate::frames::Place;

/// Reads a table with a straight line between two rows. Before the first row and after the
/// last one, nothing changes.
fn read(table: &[[f64; 2]], at: f64) -> f64 {
    let next = table.iter().position(|[time, _]| *time > at);
    match next {
        Some(0) => table[0][1],
        Some(next) => {
            let [[before, from], [after, to]] = [table[next - 1], table[next]];
            from + (to - from) * (at - before) / (after - before)
        }
        None => table.last().map_or(0.0, |[_, value]| *value),
    }
}

// ANCHOR: thrust
/// How long the main engines run before the boosters burn, in seconds: they need this
/// time to reach their full thrust. C++: `SRB_STABILISATION_TIME`.
pub const START: f64 = 4.0;
/// When the boosters leave, in seconds after liftoff. C++: `SRB_SEPARATION_TIME`.
pub const BOOSTERS_LEAVE: f64 = 126.0;

/// The thrust of a booster, as a part of its largest thrust, some seconds after it was lit.
/// Nobody can throttle a solid rocket: this curve is the shape of its propellant.
/// C++: `Atlantis_SRB::ThrustProfile`.
pub fn booster(time: f64) -> f64 {
    const BURN: [[f64; 2]; 9] = [
        [0.0, 0.9153],
        [8.0, 0.9772],
        [22.0, 1.0],
        [50.0, 0.7329],
        [78.0, 0.8306],
        [110.0, 0.5375],
        [117.0, 0.1954],
        [126.0, 0.05],
        [135.0, 0.0],
    ];
    if time > 0.0 { read(&BURN, time) } else { 0.0 }
}

/// The lever of the main engines, some seconds after liftoff. They run with less thrust
/// while the air presses hardest. From 400 seconds on, a [`Limiter`] takes over.
/// C++: `AscentAP::SSMEThrustProfile`.
pub fn main_engines(time: f64) -> f64 {
    const LEVER: [[f64; 2]; 5] = [
        [0.0, 1.0],
        [35.0, 1.0],
        [42.0, 0.67],
        [70.0, 0.67],
        [77.0, 1.0],
    ];
    if time < 0.0 {
        ((START + time) * 0.4).clamp(0.0, 1.0)
    } else {
        read(&LEVER, time)
    }
}

/// When the acceleration has to be limited, in seconds after liftoff.
pub const LIMITED_FROM: f64 = 400.0;
// ANCHOR_END: thrust

// ANCHOR: limiter
/// Keeps the acceleration at 3 g while the tank becomes empty.
/// C++: `AscentAP::SSMEThrustProfile`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limiter {
    /// The speed over the ground at the last step, in m/s.
    speed: f64,
    /// The acceleration at the last step, in m/s².
    acceleration: f64,
}

impl Limiter {
    /// Begins with a speed over the ground.
    pub fn new(speed: f64) -> Self {
        Self {
            speed,
            acceleration: 0.0,
        }
    }

    /// The new place of the lever, from the old one and from the speed after a step.
    pub fn lever(&mut self, lever: f64, speed: f64, step: f64) -> f64 {
        /// The largest acceleration, in m/s².
        const WANTED: f64 = 29.5;
        let acceleration = (speed - self.speed) / step;
        let change = (acceleration - self.acceleration) / step;
        *self = Self {
            speed,
            acceleration,
        };
        let faster = -0.05 * (acceleration - WANTED) - 0.01 * change;
        (lever + faster * step).clamp(0.0, 1.0)
    }
}
// ANCHOR_END: limiter

// ANCHOR: plane
/// The great circle over the turning planet above which the shuttle climbs. It goes through
/// the launchpad. C++: `AscentAP::SetLaunchAzimuth`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaunchPlane {
    /// The normal of the plane, in the frame of the planet.
    normal: DVec3,
}

impl LaunchPlane {
    /// The circle that leaves a place in a direction: an angle from north over east, in
    /// radians.
    pub fn new(launch: Place, azimuth: f64) -> Self {
        let (east, north) = azimuth.sin_cos();
        let horizon = launch.horizon();
        let ahead = horizon.direction_to_parent(DVec3::new(east, 0.0, north));
        let up = DVec3::from(launch).normalize();
        Self {
            normal: ahead.cross(up),
        }
    }

    /// The direction of the circle at another place. If the place is beside the circle,
    /// this is the direction at the point that is closest to it.
    /// C++: `AscentAP::CalcTargetAzimuth`.
    pub fn azimuth(&self, here: Place) -> f64 {
        let up = DVec3::from(here).normalize();
        let ahead = here
            .horizon()
            .direction_from_parent(up.cross(self.normal).normalize());
        ahead.x.atan2(ahead.z)
    }
}
// ANCHOR_END: plane

// ANCHOR: inclination
/// The inclination of the orbit behind a launch, in radians. The pad already moves to
/// the east with the planet, at `ground` m/s, and the orbit goes on from there with
/// `orbit` m/s.
/// C++: `AscentAP::GetTargetInclination`.
pub fn inclination(latitude: f64, azimuth: f64, [orbit, ground]: [f64; 2]) -> f64 {
    let (east, north) = azimuth.sin_cos();
    let course = (orbit * east + ground).atan2(orbit * north);
    FRAC_PI_2 - (latitude.cos() * course.sin()).asin()
}
// ANCHOR_END: inclination

// ANCHOR: aim
/// The shuttle climbs on its back, and turns around at this time, in seconds after liftoff.
/// C++: `AscentAP::t_roll_upright`.
pub const UPRIGHT: f64 = 345.0;

/// To where the nose shall point: an angle from north over east, and one above the horizon.
/// C++: `AscentAP::TGTPRM`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aim {
    /// The angle from north over east, in radians.
    pub azimuth: f64,
    /// The angle above the horizon.
    pub pitch: f64,
}

impl Aim {
    /// Straight up, as before the launch.
    pub fn up(azimuth: f64) -> Self {
        Self {
            azimuth,
            pitch: FRAC_PI_2,
        }
    }

    /// The aim some seconds after liftoff, for the azimuth of the plane and the bank.
    /// C++: `AscentAP::CalcTargetPitch`, `CalcTargetAzimuth`.
    pub fn new(time: f64, azimuth: f64, bank: f64, has_tank: bool) -> Self {
        /// Seconds and degrees above the horizon.
        const PITCH: [[f64; 2]; 20] = [
            [0.0, 90.0],
            [5.0, 90.0],
            [10.0, 85.8],
            [20.0, 76.8],
            [30.0, 69.3],
            [40.0, 62.8],
            [50.0, 56.8],
            [60.0, 51.8],
            [70.0, 47.5],
            [80.0, 42.7],
            [90.0, 38.3],
            [100.0, 34.8],
            [120.0, 28.6],
            [140.0, 22.7],
            [164.0, 17.0],
            [195.0, 12.3],
            [250.0, 7.2],
            [300.0, 3.8],
            [420.0, -1.0],
            [530.0, -5.0],
        ];
        /// The engines do not push along the nose, and the table is for a shuttle on its
        /// back. While it turns around, the nose must go to the other side of the thrust.
        const TILT: f64 = 15.1_f64.to_radians();
        let mut aim = Self {
            azimuth,
            pitch: read(&PITCH, time).to_radians(),
        };
        if time >= UPRIGHT {
            aim.pitch += (bank.cos() + 1.0) * TILT;
            if has_tank {
                aim.azimuth -= bank.sin() * TILT;
            }
        }
        aim
    }

    /// The same direction in the frame of the horizon.
    fn direction(self) -> DVec3 {
        let (up, level) = self.pitch.sin_cos();
        let (east, north) = self.azimuth.sin_cos();
        DVec3::new(level * east, up, level * north)
    }
}
// ANCHOR_END: aim

// ANCHOR: rates
/// How fast the shuttle shall turn about its three axes, in rad/s, so that it comes to its
/// aim. `attitude` leads from its axes to the horizon. C++: `AscentAP::GetTargetRate`.
pub fn rates(aim: Aim, time: f64, attitude: DQuat, spin: DVec3) -> DVec3 {
    /// It must not touch the tower.
    const FREE: f64 = 5.0;
    /// Until then, only the roll brings the nose to the right side.
    const ROLL: f64 = 35.0;
    if time <= FREE {
        return DVec3::ZERO;
    }
    let ahead = attitude.inverse() * aim.direction();
    let pitch = 0.15 * ahead.y.clamp(-1.0, 1.0).asin() + 0.15 * spin.x;
    let yaw = if time < ROLL {
        0.0
    } else {
        -0.1 * ahead.x.atan2(ahead.z) + 0.1 * spin.y
    };
    let roll = if time <= ROLL {
        // Its back turns to where the flight goes. Then the nose sinks to there.
        let back = attitude * DVec3::Y;
        let angle = turned(back.x.atan2(back.z) - aim.azimuth);
        (0.6 * angle + 0.3 * spin.z).clamp(-0.25, 0.25)
    } else {
        let wanted = if time <= UPRIGHT { PI } else { 0.0 };
        let angle = turned(Leveled::from(attitude).bank - wanted);
        (0.15 * angle + 0.075 * spin.z).clamp(-0.15, 0.15)
    };
    DVec3::new(pitch, yaw, roll)
}

/// The same angle between −π and π.
fn turned(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}
// ANCHOR_END: rates

#[cfg(test)]
mod tests {
    use glam::DMat3;
    use orbiter_golden::{assert_close, assert_near, cases, number, numbers, section};

    use super::*;

    #[test]
    fn the_engines_burn_as_in_the_original() {
        for case in cases(&section("shuttle", "levels")) {
            let [time, solid, liquid] = numbers(case);
            assert_close(booster(time), solid, 1e-13);
            // Before the start, the original asks for less than nothing.
            assert_close(main_engines(time), liquid.max(0.0), 1e-13);
        }
    }

    // ANCHOR: test_limiter
    #[test]
    fn nobody_feels_more_than_three_g() {
        let golden = section("shuttle", "limiter");
        let steps: Vec<[f64; 3]> = cases(&golden).iter().map(numbers).collect();
        let ([_, begin, _], steps) = steps.split_first().expect("a first step");
        let mut limiter = Limiter::new(*begin);
        let mut lever = 1.0;
        for [step, speed, wanted] in steps {
            lever = limiter.lever(lever, *speed, *step);
            assert_close(lever, *wanted, 1e-9);
        }
        assert!((limiter.acceleration - 29.5).abs() < 0.2);
        assert!(lever < 0.8);
    }
    // ANCHOR_END: test_limiter

    // ANCHOR: test_rates
    #[test]
    fn the_autopilot_steers_as_in_the_original() {
        for case in cases(&section("shuttle", "aims")) {
            let [longitude, latitude, azimuth] = numbers(&case["launch"]);
            let radius = 6.4e6;
            let launch = Place {
                longitude,
                latitude,
                radius,
            };
            let [longitude, latitude] = numbers(&case["here"]);
            let here = Place {
                longitude,
                latitude,
                radius,
            };
            let time = number(&case["time"]);
            let rows = DMat3::from_cols_array(&numbers(&case["attitude"]));
            let attitude = DQuat::from_mat3(&rows.transpose());
            let bank = Leveled::from(attitude).bank;
            let azimuth = LaunchPlane::new(launch, azimuth).azimuth(here);
            let aim = Aim::new(time, azimuth, bank, number(&case["tank"]) == 1.0);
            assert_near([aim.azimuth, aim.pitch], numbers(&case["aim"]), 1e-10);
            let spin = DVec3::from_array(numbers(&case["spin"]));
            assert_near(
                rates(aim, time, attitude, spin),
                numbers(&case["rate"]),
                1e-9,
            );
        }
    }
    // ANCHOR_END: test_rates

    #[test]
    fn orbits_are_inclined_as_in_the_original() {
        let [mu, radius, period] = numbers(&section("shuttle", "planet"));
        for case in cases(&section("shuttle", "inclinations")) {
            let [latitude, azimuth, altitude]: [f64; 3] = numbers(&case["in"]);
            let orbit = (mu / (radius + altitude)).sqrt();
            let ground = TAU * radius / period * latitude.cos();
            let inclined = inclination(latitude, azimuth, [orbit, ground]);
            assert_close(inclined, number(&case["out"]), 1e-12);
        }
    }

    #[test]
    fn a_launch_to_the_east_stays_on_its_circle() {
        let pad = Place {
            longitude: -80.6_f64.to_radians(),
            latitude: 28.6_f64.to_radians(),
            radius: 1.0,
        };
        let plane = LaunchPlane::new(pad, FRAC_PI_2);
        assert_close(plane.azimuth(pad), FRAC_PI_2, 1e-12);
        // A quarter around the Earth later, the circle crosses the equator to the south.
        let crossing = Place {
            longitude: pad.longitude + FRAC_PI_2,
            latitude: 0.0,
            radius: 1.0,
        };
        assert_close(plane.azimuth(crossing), FRAC_PI_2 + pad.latitude, 1e-12);
    }
}
