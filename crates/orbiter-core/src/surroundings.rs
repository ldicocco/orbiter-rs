//! What a ship finds around itself: the ground below, the horizon, and the air.
//!
//! Port of: Src/Orbiter/Vesselbase.cpp
//! Not ported: wind, which the original has switched off

use glam::{DQuat, DVec3};

use crate::aerodynamics::{AirControls, AirLoad, Airframe, Posture, Stream};
use crate::atmosphere::{Air, Atmosphere, Daylight};
use crate::attitude::Leveled;
use crate::composite::{Composite, Member, Moving};
use crate::constants::DAY;
use crate::contact::Tread;
use crate::elevation::Relief;
use crate::frames::Place;
use crate::gravity::StateVector;
use crate::rigid::{Load, Turning};
use crate::system::Spin;

// ANCHOR: world
/// The body that a ship is near to.
#[derive(Clone, Copy, Debug)]
pub struct Neighborhood<'a> {
    /// The mean radius, in meters.
    pub radius: f64,
    /// How the body turns.
    pub spin: &'a Spin,
    /// Its air, if it has some.
    pub atmosphere: Option<&'a Atmosphere>,
    /// Its mountains, if it is not a ball.
    pub relief: Option<&'a Relief>,
    /// The direction to the Sun, in the global frame.
    pub sun: DVec3,
}

impl Neighborhood<'_> {
    /// How the body points at a date, and where the Sun is in its zenith then.
    fn moment(&self, date: f64) -> (DQuat, Daylight) {
        let attitude = self.spin.attitude_at(date);
        let sun = Place::from(attitude.inverse() * self.sun);
        let sun = [sun.longitude, sun.latitude];
        (attitude, Daylight { date, sun })
    }

    /// The altitude that no mountain reaches, in meters.
    pub fn highest(&self) -> f64 {
        self.relief.map_or(0.0, Relief::highest)
    }

    /// The ground below a place. Seen from far away, every body is a ball.
    /// C++: `SurfParam::alt_max`.
    pub fn ground(&self, place: Place) -> Ground {
        /// In meters.
        const FAR: f64 = 1e5;
        let altitude = place.radius - self.radius;
        let relief = self.relief.filter(|_| altitude < FAR);
        relief.map_or_else(Ground::default, |relief| relief.ground(place, altitude))
    }
}
// ANCHOR_END: world

// ANCHOR: surroundings
/// Where a ship is and how it moves as seen from the ground. C++: `SurfParam`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surroundings {
    /// The longitude, the latitude and the distance from the center.
    pub place: Place,
    /// The altitude above the mean radius, in meters. C++: `alt0`.
    pub altitude: f64,
    /// The ground below.
    pub ground: Ground,
    /// Heading, pitch and bank.
    pub angles: Leveled,
    /// The velocity over the ground: to the east, up, and to the north, in m/s.
    pub velocity: DVec3,
    /// The air at this place.
    pub air: Option<Air>,
    /// The air as it meets the ship.
    pub stream: Stream,
}

/// The ground at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// Its altitude above the mean radius, in meters.
    pub elevation: f64,
    /// The direction away from it: to the east, up, and to the north.
    pub normal: DVec3,
}

/// A plain at the mean radius.
impl Default for Ground {
    fn default() -> Self {
        Self {
            elevation: 0.0,
            normal: DVec3::Y,
        }
    }
}

impl Surroundings {
    /// The surroundings of a ship at a date. The state is seen from the center of the
    /// body, and the attitude is that in the global frame. C++: `SurfParam::Set`.
    pub fn new(
        ship: StateVector,
        attitude: DQuat,
        body: &Neighborhood,
        date: f64,
    ) -> Self {
        let (body_attitude, daylight) = body.moment(date);
        let to_body = body_attitude.inverse();
        let position = to_body * ship.position;
        let place = Place::from(position);
        let horizon = place.horizon();
        let over_ground =
            to_body * ship.velocity - body.spin.velocity_of_ground(position);

        let altitude = place.radius - body.radius;
        let air = body.atmosphere.and_then(|atmosphere| {
            let place = [place.longitude, place.latitude];
            let air = atmosphere.at(altitude, place, &daylight)?;
            Some((air, atmosphere.speed_of_sound(&air)))
        });
        let speed = over_ground.length();
        Self {
            place,
            altitude,
            ground: body.ground(place),
            angles: (horizon.rotation.inverse() * to_body * attitude).into(),
            velocity: horizon.direction_from_parent(over_ground),
            air: air.map(|(air, _)| air),
            stream: Stream {
                velocity: attitude.inverse() * (body_attitude * over_ground),
                density: air.map_or(0.0, |(air, _)| air.density),
                mach: air.map_or(0.0, |(_, sound)| speed / sound),
            },
        }
    }

    /// The altitude above the ground, in meters. C++: `alt`.
    pub fn height(&self) -> f64 {
        self.altitude - self.ground.elevation
    }

    /// The pressure of the air, in pascals.
    pub fn pressure(&self) -> f64 {
        self.air.map_or(0.0, |air| air.pressure)
    }

    /// The speed over the ground, in m/s. C++: `groundspd`.
    pub fn speed(&self) -> f64 {
        self.velocity.length()
    }
}
// ANCHOR_END: surroundings

// ANCHOR: exposure
/// A ship that the air can touch during a step.
#[derive(Clone, Debug)]
pub struct Exposure<'a> {
    /// The body around which it flies.
    pub body: Neighborhood<'a>,
    /// The date at the beginning of the step.
    pub date: f64,
    /// Its wings and rudders.
    pub frame: &'a Airframe,
    /// Its mass, in kilograms.
    pub mass: f64,
    /// Its moments of inertia per kilogram, in m².
    pub inertia: DVec3,
    /// The distance from its center to the farthest part, in meters.
    pub size: f64,
    /// How far its rudders are turned.
    pub controls: AirControls,
    /// The states of its animations.
    pub states: Vec<f64>,
}

impl Exposure<'_> {
    /// What the ship finds around itself, `time` seconds after the beginning of the step.
    pub fn surroundings(
        &self,
        time: f64,
        course: StateVector,
        turning: Turning,
    ) -> Surroundings {
        let date = self.date + time / DAY;
        // The air does not ask for the mountains below.
        let body = Neighborhood {
            relief: None,
            ..self.body
        };
        Surroundings::new(course, turning.attitude, &body, date)
    }

    /// The force of the air.
    pub fn air_load(&self, stream: Stream, spin: DVec3) -> AirLoad {
        self.frame.load(&Posture {
            stream,
            spin,
            controls: self.controls,
            states: &self.states,
            // The parts of a step are short enough for the brake.
            stopping: DVec3::INFINITY,
            bulk: self.mass * self.size,
        })
    }
}

impl Load for Exposure<'_> {
    fn at(&self, time: f64, course: StateVector, turning: Turning) -> [DVec3; 2] {
        let stream = self.surroundings(time, course, turning).stream;
        if stream.density == 0.0 {
            return [DVec3::ZERO; 2];
        }
        let load = self.air_load(stream, turning.spin);
        [load.force, load.torque].map(|push| push / self.mass)
    }

    fn longest_part(&self, time: f64, course: StateVector, turning: Turning) -> f64 {
        /// The part of a radian of an oscillation that a piece may cover.
        const PART: f64 = 0.3;
        /// The part of the way through the air in which it hardly changes, in meters.
        const LAYER: f64 = 3e3;
        let around = self.surroundings(time, course, turning);
        let heaviness = self.inertia.min_element() * self.mass;
        let fastest =
            self.frame
                .fastest_change(&around.stream, heaviness, self.mass * self.size);
        let layer = LAYER.max(around.altitude.abs() / 10.0);
        (PART / fastest).min(layer / around.velocity.y.abs())
    }
}
// ANCHOR_END: exposure

// ANCHOR: outside
/// Everything outside a ship that can push it, besides gravity.
#[derive(Clone, Debug, Default)]
pub struct Outside<'a> {
    /// The air.
    pub air: Option<Exposure<'a>>,
    /// The ground.
    pub ground: Option<Tread<'a>>,
}

impl Outside<'_> {
    /// Whether there is nothing.
    pub fn is_empty(&self) -> bool {
        self.air.is_none() && self.ground.is_none()
    }

    fn loads(&self) -> impl Iterator<Item = &dyn Load> {
        let air = self.air.iter().map(|air| air as &dyn Load);
        air.chain(self.ground.iter().map(|ground| ground as &dyn Load))
    }
}

impl Load for Outside<'_> {
    fn at(&self, time: f64, course: StateVector, turning: Turning) -> [DVec3; 2] {
        let loads = self.loads().map(|load| load.at(time, course, turning));
        loads.fold([DVec3::ZERO; 2], |sum, load| {
            [sum[0] + load[0], sum[1] + load[1]]
        })
    }

    fn longest_part(&self, time: f64, course: StateVector, turning: Turning) -> f64 {
        self.loads()
            .map(|load| load.longest_part(time, course, turning))
            .fold(f64::INFINITY, f64::min)
    }

    fn resting(
        &self,
        times: [f64; 2],
        course: StateVector,
        turning: Turning,
    ) -> Option<Moving> {
        self.ground.as_ref()?.resting(times, course, turning)
    }
}
// ANCHOR_END: outside

// ANCHOR: formation
/// Docked ships in the air or on the ground. Each has its own wings and wheels, and all
/// of them turn one body.
/// C++: `SuperVessel::AddSurfaceForces`, `Vessel::UpdateAerodynamicForces`.
pub struct Formation<'a> {
    /// All ships together.
    pub whole: Composite,
    /// The ships, with their axes in those of the first one, and what pushes them.
    pub ships: Vec<(Member, Outside<'a>)>,
}

impl Formation<'_> {
    /// Whether nothing pushes any of them.
    pub fn is_empty(&self) -> bool {
        self.ships.iter().all(|(_, outside)| outside.is_empty())
    }

    /// How each ship moves, if the composite turns like this about its principal axes.
    fn moving(
        &self,
        course: StateVector,
        turning: Turning,
    ) -> impl Iterator<Item = (&Member, &Outside<'_>, Moving)> {
        let axes = self.whole.principal;
        let turning = Turning {
            attitude: turning.attitude * axes.inverse(),
            spin: axes * turning.spin,
        };
        self.ships.iter().map(move |(ship, outside)| {
            let moving = self.whole.ship((course, turning), &ship.frame);
            (ship, outside, moving)
        })
    }
}

impl Load for Formation<'_> {
    fn at(&self, time: f64, course: StateVector, turning: Turning) -> [DVec3; 2] {
        let ships = self.moving(course, turning);
        let sum = ships.fold([DVec3::ZERO; 2], |sum, (ship, outside, moving)| {
            let [force, torque] = outside
                .at(time, moving.0, moving.1)
                .map(|push| ship.frame.rotation * push * ship.mass);
            let lever = ship.frame.origin - self.whole.center;
            [sum[0] + force, sum[1] + torque + force.cross(lever)]
        });
        let along = self.whole.principal.inverse();
        sum.map(|push| along * push / self.whole.mass)
    }

    fn longest_part(&self, time: f64, course: StateVector, turning: Turning) -> f64 {
        self.moving(course, turning)
            .map(|(_, outside, moving)| outside.longest_part(time, moving.0, moving.1))
            .fold(f64::INFINITY, f64::min)
    }

    fn resting(
        &self,
        times: [f64; 2],
        course: StateVector,
        turning: Turning,
    ) -> Option<Moving> {
        // If one of them holds on to the ground, all of them stay.
        self.moving(course, turning)
            .filter_map(|(_, outside, moving)| Some((outside.ground.as_ref()?, moving)))
            .find(|(ground, moving)| ground.touches(times[0], moving.0, moving.1))
            .map(|(ground, _)| ground.carried(times, course, turning))
    }
}
// ANCHOR_END: formation

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, assert_near};

    use super::*;
    use crate::atmosphere::{Model, US_STANDARD_1976};

    const AIR: Atmosphere = Atmosphere {
        gas_constant: 287.05,
        gamma: 1.4,
        limit: 86e3,
        model: Model::Layered(US_STANDARD_1976),
    };

    /// Somebody who moves with the ground feels no wind, and a plane feels its own speed.
    #[test]
    fn the_air_turns_with_the_ground() {
        let spin = Spin {
            period: 86_164.1,
            ..Spin::default()
        };
        let body = Neighborhood {
            relief: None,
            radius: 6.371e6,
            spin: &spin,
            atmosphere: Some(&AIR),
            sun: DVec3::X,
        };
        let place = Place {
            longitude: 0.3,
            latitude: 0.5,
            radius: 6.371e6 + 11e3,
        };
        let date = 60_000.0;
        let attitude = spin.attitude_at(date);
        // The nose points to the north and 10 degrees up.
        let angles = Leveled {
            pitch: 10f64.to_radians(),
            ..Leveled::default()
        };
        let ship = attitude * place.horizon().rotation * DQuat::from(angles);
        let ground = attitude * spin.velocity_of_ground(place.into());
        let north = attitude * place.horizon().rotation * DVec3::Z;
        for speed in [0.0, 200.0] {
            let course = StateVector {
                position: attitude * DVec3::from(place),
                velocity: ground + north * speed,
            };
            let seen = Surroundings::new(course, ship, &body, date);
            assert_close(seen.height(), 11e3, 1e-9);
            assert!((seen.speed() - speed).abs() < 1e-9);
            assert_close(seen.angles.pitch, angles.pitch, 1e-9);
            let air = seen.air.expect("air");
            assert_close(air.density, 0.3648, 1e-3);
            if speed > 0.0 {
                // The nose is above the way, so the flow comes from below.
                assert_close(seen.stream.angle_of_attack(), angles.pitch, 1e-9);
                assert!((seen.velocity - DVec3::Z * speed).length() < 1e-9);
                assert_close(seen.stream.mach, 200.0 / 295.1, 1e-3);
            }
        }
        // From the place where the Sun is in the zenith, up is the way to the Sun.
        let (_, daylight) = body.moment(date);
        let [longitude, latitude] = daylight.sun;
        let zenith = Place {
            longitude,
            latitude,
            radius: 1.0,
        };
        assert_near(attitude * DVec3::from(zenith), body.sun.into(), 1e-14);
    }
}
