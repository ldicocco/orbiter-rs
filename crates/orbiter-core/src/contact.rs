//! What the ground does to a ship that touches it: feet, wheels, and a hull that scrapes.
//!
//! Port of: Src/Orbiter/Vessel.cpp
//! Not ported: a nose wheel that steers, which the original has switched off; its older
//!   model of the contact, the only one that knows a largest force of the brakes

use glam::{DMat3, DQuat, DVec3};

use crate::attitude::Leveled;
use crate::constants::DAY;
use crate::frames::Place;
use crate::gravity::StateVector;
use crate::rigid::{Load, Turning};
use crate::surroundings::{Ground, Neighborhood};

// ANCHOR: foot
/// A point with which a ship can touch the ground. Behind it there is a spring.
/// C++: `TOUCHDOWNVTX`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    /// Where it is, in the axes of the ship.
    pub place: DVec3,
    /// How hard the spring pushes, in newtons per meter.
    pub stiffness: f64,
    /// How much it brakes, in newtons per m/s.
    pub damping: f64,
    /// The coefficient of friction to the side, or for a wheel whose brake is pulled.
    /// C++: `mu`.
    pub grip: f64,
    /// The coefficient of friction in the direction in which a wheel rolls.
    /// C++: `mu_lng`.
    pub roll: f64,
}

/// Everything with which a ship can touch the ground. It stands on the first three of its
/// feet: the nose, the left and the right one. C++: `Vessel::SetTouchdownPoints`.
#[derive(Clone, Debug, PartialEq)]
pub struct Gear {
    feet: Vec<Foot>,
    /// Straight away from the plane of the first three. C++: `touchdown_nm`.
    up: DVec3,
    /// How far each of them sinks in per newton of weight, in m/N. C++: `compression`.
    softness: DVec3,
}
// ANCHOR_END: foot

/// What the original assumes for a ship that says nothing about its feet.
/// C++: `Vessel::DefaultGenericCaps`.
impl Default for Gear {
    fn default() -> Self {
        let [nose, left, right] = [
            DVec3::new(0.0, -2.0, 10.0),
            DVec3::new(-3.0, -2.0, -5.0),
            DVec3::new(3.0, -2.0, -5.0),
        ];
        Self::new([nose, left, right].map(Foot::usual), &[])
    }
}

impl Foot {
    /// A foot with the usual spring. C++: `Vessel::OpenConfigFile`.
    pub fn usual(place: DVec3) -> Self {
        Self {
            place,
            stiffness: 1e6,
            damping: 1e5,
            grip: 0.5,
            roll: 0.1,
        }
    }
}

// ANCHOR: stance
/// How a ship stands on its feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    /// How high its center is above the ground, in meters.
    pub height: f64,
    /// The direction away from the ground, in the axes of the ship.
    pub up: DVec3,
}

impl Gear {
    /// A ship that stands on three legs, and other places that may touch the ground.
    pub fn new(legs: [Foot; 3], hull: &[Foot]) -> Self {
        let [nose, left, right] = legs.map(|foot| foot.place);
        let up = (nose - (left + right) / 2.0)
            .cross(right - left)
            .normalize();
        let mut gear = Self {
            feet: legs.iter().chain(hull).copied().collect(),
            up,
            softness: DVec3::ZERO,
        };
        gear.softness = gear.softness();
        gear
    }

    /// The ship is at rest if the three springs carry its weight and if their torques
    /// about the center cancel each other. These are three equations for three lengths.
    fn softness(&self) -> DVec3 {
        let ahead = self.up.any_orthogonal_vector();
        let aside = self.up.cross(ahead);
        let [nose, left, right] = self.legs().map(|foot| {
            let lever = DVec3::new(1.0, foot.place.dot(ahead), foot.place.dot(aside));
            lever * foot.stiffness
        });
        DMat3::from_cols(nose, left, right).inverse() * DVec3::X
    }

    /// The three feet on which the ship stands.
    pub fn legs(&self) -> [Foot; 3] {
        [self.feet[0], self.feet[1], self.feet[2]]
    }

    /// All points that can touch the ground.
    pub fn feet(&self) -> &[Foot] {
        &self.feet
    }

    /// How far the springs of the nose, the left and the right leg are pushed together by
    /// this weight, in newtons. The answer is in meters.
    pub fn compression(&self, weight: f64) -> DVec3 {
        self.softness * weight
    }

    /// How a ship of this weight, in newtons, stands on flat ground.
    /// C++: `Vessel::InitLanded`.
    pub fn stance(&self, weight: f64) -> Stance {
        let sink = self.compression(weight);
        let [nose, left, right] = self.legs().map(|foot| foot.place);
        let nose = nose + self.up * sink.x;
        let left = left + self.up * sink.y;
        let right = right + self.up * sink.z;
        let up = (nose - (left + right) / 2.0)
            .cross(right - left)
            .normalize();
        let height = -up.dot(nose);
        Stance { height, up }
    }
}

impl Stance {
    /// The attitude of a ship that stands like this, in the axes of the horizon: x to
    /// the east, y up, z to the north. The heading is in radians. `ground` is the
    /// direction away from the ground there.
    // DIVERGES: in the original a ship that is put onto a slope stands upright.
    pub fn attitude(&self, heading: f64, ground: DVec3) -> DQuat {
        let heading = Leveled {
            heading,
            ..Leveled::default()
        };
        DQuat::from_rotation_arc(DVec3::Y, ground)
            * DQuat::from(heading)
            * DQuat::from_rotation_arc(self.up, DVec3::Y)
    }
}
// ANCHOR_END: stance

// ANCHOR: many_legs
impl Gear {
    /// A ship that stands on four legs, whose ends are in one plane.
    ///
    /// Three equations are not enough for the lengths of four springs. But the ship is
    /// rigid: the ends of its legs stay in one plane, which has a height and two slopes.
    /// These are three numbers again.
    // DIVERGES: the original lets every ship stand on its first three feet. One with four
    // legs leans until it is woken, because its weight is not between those three.
    pub fn on_legs(legs: &[Foot; 4], hull: &[Foot]) -> Self {
        let [nose, left, right, last] = *legs;
        let first = [nose, left, right];
        let others: Vec<_> = std::iter::once(&last).chain(hull).copied().collect();
        let mut gear = Self::new(first, &others);
        let ahead = gear.up.any_orthogonal_vector();
        let aside = gear.up.cross(ahead);
        let lever =
            |foot: &Foot| DVec3::new(1.0, foot.place.dot(ahead), foot.place.dot(aside));
        // How much weight and torque the springs give for a plane one meter lower, and for
        // each of the two slopes.
        let springs: DMat3 = legs
            .iter()
            .map(|foot| {
                let lever = lever(foot);
                DMat3::from_cols(lever * lever.x, lever * lever.y, lever * lever.z)
                    * foot.stiffness
            })
            .sum();
        let plane = springs.inverse() * DVec3::X;
        gear.softness = DVec3::from(first.map(|foot| lever(&foot).dot(plane)));
        gear
    }
}
// ANCHOR_END: many_legs

// ANCHOR: touch
/// A ship that is close to the ground. All directions are in the axes of the ship.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    /// The direction away from the ground.
    pub up: DVec3,
    /// The velocity over the ground, in m/s.
    pub velocity: DVec3,
    /// The spin, in rad/s.
    pub spin: DVec3,
    /// How far the brakes of the left and of the right wheel are pulled, from 0 to 1.
    pub brakes: [f64; 2],
}

/// What the ground does to one foot.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Press {
    place: DVec3,
    /// How the foot moves over the ground: to the right, up, and ahead, in m/s.
    velocity: DVec3,
    /// How hard the spring pushes, in newtons.
    weight: f64,
    /// The whole force in the same three directions, in newtons.
    force: DVec3,
}
// ANCHOR_END: touch

// ANCHOR: rub
impl Gear {
    /// The directions to the right, up, and ahead along the ground, as the wheels roll,
    /// in the axes of the ship.
    fn track(&self, up: DVec3) -> DMat3 {
        let [nose, left, right] = self.legs().map(|foot| foot.place);
        let ahead = (nose - (left + right) / 2.0)
            .reject_from_normalized(up)
            .normalize();
        DMat3::from_cols(up.cross(ahead), up, ahead)
    }

    /// The forces on all feet that are in the ground, before friction is kept from
    /// pushing a ship back. `depths` says how deep they are, in meters.
    fn presses(&self, touch: &Touch, depths: &[f64]) -> Vec<Press> {
        /// Where a foot is deeper than this, its spring does not push harder.
        const DEEPEST: f64 = 1.0;
        /// The same for friction.
        const FIRMEST: f64 = 0.1;
        /// Below this speed, in m/s, friction becomes weaker.
        const SLOW: f64 = 10.0;

        let to_track = self.track(touch.up).transpose();
        let [left, right] = touch.brakes;
        let brakes = [0.0, left, right].map(Some).into_iter();
        let brakes = brakes.chain(std::iter::repeat(None));
        let feet = self.feet.iter().zip(depths).zip(brakes);
        let touching = feet.filter(|((_, depth), _)| **depth > 0.0);
        touching
            .map(|((foot, depth), brake)| {
                let velocity =
                    to_track * (touch.velocity + foot.place.cross(touch.spin));
                let weight = foot.stiffness * depth.min(DEEPEST);
                let rub = |friction: f64, speed: f64| {
                    let pressure = foot.stiffness * depth.min(FIRMEST);
                    let slowly = (speed.abs() / SLOW).min(1.0).sqrt();
                    -speed.signum() * friction * pressure * slowly
                };
                // Only the wheels of the first three feet roll.
                let roll = brake.map_or(foot.grip, |brake| {
                    foot.roll + (foot.grip - foot.roll) * brake
                });
                let force = DVec3::new(
                    rub(foot.grip, velocity.x),
                    weight - foot.damping * velocity.y,
                    rub(roll, velocity.z),
                );
                Press {
                    place: foot.place,
                    velocity,
                    weight,
                    force,
                }
            })
            .collect()
    }
}
// ANCHOR_END: rub

// ANCHOR: contact_load
impl Gear {
    /// The force and the torque of the ground on a ship with a mass, along its axes, in N
    /// and N·m. C++: `Vessel::AddSurfaceForces`.
    // DIVERGES: the original keeps friction from pushing a ship back by a limit for the
    // sum over all feet that depends on the length of the step, and a torque from
    // turning it by more than ten degrees. This limit counts for each foot and is the
    // same for all steps.
    pub fn load(&self, touch: &Touch, depths: &[f64], mass: f64) -> [DVec3; 2] {
        /// Friction takes away a slow motion in this time, in seconds.
        const TIME: f64 = 1.0 / 30.0;
        let presses = self.presses(touch, depths);
        let weight: f64 = presses.iter().map(|press| press.weight).sum();
        let to_ship = self.track(touch.up);
        presses.iter().fold([DVec3::ZERO; 2], |sum, press| {
            let share = mass * press.weight / weight;
            let most = press.velocity.abs() * share / TIME;
            let rub = press.force.clamp(-most, most);
            let force = to_ship * DVec3::new(rub.x, press.force.y, rub.z);
            // Turns in a left-handed frame: the force comes first.
            [sum[0] + force, sum[1] + force.cross(press.place)]
        })
    }
}
// ANCHOR_END: contact_load

// ANCHOR: tread
/// A ship that may touch the ground during a step.
#[derive(Clone, Debug)]
pub struct Tread<'a> {
    /// The body on which it stands.
    pub body: Neighborhood<'a>,
    /// The date at the beginning of the step.
    pub date: f64,
    /// Its feet.
    pub gear: &'a Gear,
    /// How far its wheel brakes are pulled.
    pub brakes: [f64; 2],
    /// Its mass, in kilograms.
    pub mass: f64,
    /// Its moments of inertia per kilogram, in m².
    pub inertia: DVec3,
}

/// The ground as a ship finds it below.
struct Below {
    /// Takes a direction from the global frame to the axes of the body.
    to_body: DQuat,
    /// The direction away from the ground, in the axes of the body.
    up: DVec3,
    /// How high the center of the ship is above the ground, in meters.
    height: f64,
    /// The velocity over the ground, in the axes of the body.
    velocity: DVec3,
    /// How much of it leads away from the center of the body.
    climb: f64,
}

impl Tread<'_> {
    /// How the ship is above the ground, `time` seconds after the beginning of the step.
    fn below(&self, time: f64, course: StateVector) -> Below {
        let to_body = self.to_body(time);
        let position = to_body * course.position;
        let place = Place::from(position);
        let ground = self.ground(place);
        let velocity =
            to_body * course.velocity - self.body.spin.velocity_of_ground(position);
        Below {
            to_body,
            up: place.horizon().rotation * ground.normal,
            height: place.radius - self.body.radius - ground.elevation,
            velocity,
            climb: velocity.dot(position.normalize()),
        }
    }

    fn to_body(&self, time: f64) -> DQuat {
        let date = self.date + time / DAY;
        self.body.spin.attitude_at(date).inverse()
    }

    /// The ground below a place. A ship that stands on a mountain needs it as exactly
    /// as one by the sea.
    // DIVERGES: the original uses coarser heights for a higher ship, also if it stands
    // there.
    fn ground(&self, place: Place) -> Ground {
        /// In meters.
        const NEAR: f64 = 100.0;
        let ground = self.body.ground(place);
        match self.body.relief {
            Some(relief)
                if place.radius - self.body.radius - ground.elevation < NEAR =>
            {
                relief.ground(place, 0.0)
            }
            _ => ground,
        }
    }

    /// The distance from the center to the farthest foot, in meters.
    fn reach(&self) -> f64 {
        let feet = self.gear.feet.iter();
        feet.map(|foot| foot.place.length()).fold(0.0, f64::max)
    }

    /// How deep each foot is in the ground, in meters. Above it, this is negative.
    fn depths(
        &self,
        to_body: DQuat,
        course: StateVector,
        turning: Turning,
    ) -> Vec<f64> {
        let depth = |foot: &Foot| {
            let place = course.position + turning.attitude * foot.place;
            let place = Place::from(to_body * place);
            self.body.radius + self.ground(place).elevation - place.radius
        };
        self.gear.feet.iter().map(depth).collect()
    }

    /// Whether at least one foot is in the ground.
    pub fn touches(&self, time: f64, course: StateVector, turning: Turning) -> bool {
        let below = self.below(time, course);
        below.height < self.reach()
            && self
                .depths(below.to_body, course, turning)
                .iter()
                .any(|depth| *depth > 0.0)
    }

    /// Where a ship is at another moment of the step if it turns with the body.
    pub fn carried(
        &self,
        [now, then]: [f64; 2],
        course: StateVector,
        turning: Turning,
    ) -> (StateVector, Turning) {
        let place = self.to_body(now) * course.position;
        let standing = self.to_body(now) * turning.attitude;
        let from_body = self.to_body(then).inverse();
        let spin = self.body.spin;
        let course = StateVector {
            position: from_body * place,
            velocity: from_body * spin.velocity_of_ground(place),
        };
        let date = self.date + then / DAY;
        (course, Turning::carried(standing, spin, date))
    }
}

impl Load for Tread<'_> {
    fn at(&self, time: f64, course: StateVector, turning: Turning) -> [DVec3; 2] {
        let below = self.below(time, course);
        if below.height > self.reach() {
            return [DVec3::ZERO; 2];
        }
        let to_ship = (below.to_body * turning.attitude).inverse();
        let touch = Touch {
            up: to_ship * below.up,
            velocity: to_ship * below.velocity,
            spin: turning.spin,
            brakes: self.brakes,
        };
        let depths = self.depths(below.to_body, course, turning);
        let load = self.gear.load(&touch, &depths, self.mass);
        load.map(|push| push / self.mass)
    }

    fn longest_part(&self, time: f64, course: StateVector, _: Turning) -> f64 {
        /// The part of a radian of a swing, or of a second of braking, that a piece may
        /// cover.
        const PART: f64 = 0.5;
        /// Gravity and engines rarely pull a ship down harder than this, in m/s².
        const STEEP: f64 = 30.0;
        let feet = self.gear.feet.iter();
        // How fast the hardest of the springs swings, and how fast it brakes.
        let fastest = feet.map(|foot| {
            let lever = foot.place.length_squared() / self.inertia.min_element();
            let ease = (1.0 + lever) / self.mass;
            (foot.stiffness * ease).sqrt().max(foot.damping * ease)
        });
        let shortest = PART / fastest.fold(0.0, f64::max);
        let below = self.below(time, course);
        // Half of the way down with the speed of now. In front of the ship, a mountain
        // may rise as steeply as a stair.
        let closing = below.velocity.length() - below.climb.max(0.0);
        let way = (below.height - self.reach()).max(0.0);
        let flight = way / (2.0 * closing.max(1.0));
        // And no more than the other half by falling.
        let fall = (way / STEEP).sqrt();
        shortest + flight.min(fall)
    }

    fn resting(
        &self,
        times: [f64; 2],
        course: StateVector,
        turning: Turning,
    ) -> Option<(StateVector, Turning)> {
        self.touches(times[0], course, turning)
            .then(|| self.carried(times, course, turning))
    }
}
// ANCHOR_END: tread

#[cfg(test)]
mod tests {
    use orbiter_golden::{
        Value, assert_close, assert_near, cases, number, numbers, section,
    };

    use super::*;
    use crate::encke::LongSteps;
    use crate::flight::{Attractor, Field, Flight};
    use crate::rigid::{Craft, RigidBody};
    use crate::system::Spin;

    fn vector(value: &Value) -> DVec3 {
        numbers::<3>(value).into()
    }

    /// The feet that the generator of the golden numbers gives to its ships.
    fn gear(class: &str) -> Gear {
        let foot =
            |[x, y, z]: [f64; 3], stiffness, damping, [grip, roll]: [f64; 2]| Foot {
                place: DVec3::new(x, y, z),
                stiffness,
                damping,
                grip,
                roll,
            };
        if class == "ShuttlePB" {
            let foot = |place, grips| foot(place, 2e4, 1e3, grips);
            let hull = [
                [-0.5, -0.75, 3.0],
                [0.5, -0.75, 3.0],
                [-2.6, -1.1, -1.9],
                [2.6, -1.1, -1.9],
                [0.0, 0.3, -3.8],
            ];
            let legs = [
                foot([0.0, -1.5, 2.0], [1.6, 1.0]),
                foot([-1.0, -1.5, -1.5], [3.0, 1.0]),
                foot([1.0, -1.5, -1.5], [3.0, 1.0]),
            ];
            Gear::new(legs, &hull.map(|place| foot(place, [3.0; 2])))
        } else {
            let hull = [-8.5, 8.5].map(|x| foot([x, -0.3, -7.05], 1e7, 1e5, [3.0; 2]));
            let legs = [
                foot([0.0, -2.57, 10.0], 1e6, 1e5, [1.6, 0.1]),
                foot([-3.5, -2.57, -1.0], 1e6, 1e5, [3.0, 0.2]),
                foot([3.5, -2.57, -1.0], 1e6, 1e5, [3.0, 0.2]),
            ];
            Gear::new(legs, &hull)
        }
    }

    // ANCHOR: test_golden
    /// The original's own limits for the sum of all friction and for the torque.
    fn limited(
        presses: &[Press],
        touch: &Touch,
        track: DMat3,
        body: RigidBody,
        [mass, step]: [f64; 2],
    ) -> [DVec3; 2] {
        let speed = track.transpose() * touch.velocity;
        let sum: DVec3 = presses.iter().map(|press| press.force).sum();
        let scale = |sum: f64, speed: f64| {
            let most = -speed * mass / step;
            let is_too_much =
                (most >= 0.0 && sum > most) || (most <= 0.0 && sum < most);
            if is_too_much { most / sum } else { 1.0 }
        };
        let scale = DVec3::new(scale(sum.x, speed.x), 1.0, scale(sum.z, speed.z));
        let torque = presses.iter().map(|press| {
            let force = track * (press.force * scale);
            force.cross(press.place)
        });
        let torque: DVec3 = torque.sum();
        let turn = body
            .angular_acceleration(torque / mass, touch.spin)
            .length()
            * step
            * step;
        let most = 10f64.to_radians();
        let calmer = if turn > most { most / turn } else { 1.0 };
        [track * (sum * scale), torque * calmer]
    }

    #[test]
    fn the_ground_pushes_as_in_the_original() {
        let radius = 6.371e6;
        for case in cases(&section("flight", "ground")) {
            let class = case["class"].as_str().expect("a name");
            let gear = gear(class);
            assert_near(gear.softness, numbers(&case["compression"]), 1e-12);
            let height = gear.stance(0.0).height;
            assert_close(height, number(&case["elevation"]), 1e-12);

            let axes = ["x", "y", "z"].map(|axis| vector(&case[axis]));
            let to_ship = DMat3::from_cols(axes[0], axes[1], axes[2]).transpose();
            let position = vector(&case["position"]);
            let touch = Touch {
                up: to_ship * position.normalize(),
                velocity: to_ship * vector(&case["velocity"]),
                spin: vector(&case["spin"]),
                brakes: numbers(&case["brakes"]),
            };
            let depth = |foot: &Foot| {
                radius - (position + to_ship.transpose() * foot.place).length()
            };
            let depths: Vec<_> = gear.feet().iter().map(depth).collect();
            let presses = gear.presses(&touch, &depths);
            let body = RigidBody {
                inertia: vector(&case["pmi"]),
                damping: 0.0,
            };
            let times = [number(&case["mass"]), number(&case["step"])];
            let [force, torque] =
                limited(&presses, &touch, gear.track(touch.up), body, times);
            // A depth of centimeters is the difference of two numbers of millions.
            assert_near(force, numbers(&case["force"]), 1e-6);
            assert_near(torque, numbers(&case["torque"]), 1e-6);
        }
    }
    // ANCHOR_END: test_golden

    /// A glider with full tanks on a ball that turns, `height` meters above its stance.
    fn drop(height: f64, seconds: f64) -> (Stance, Below, Turning, StateVector) {
        throw(height, DVec3::ZERO, DQuat::IDENTITY, seconds)
    }

    /// The same with a velocity to the north, up, and to the east, and turned out of its
    /// stance.
    fn throw(
        height: f64,
        velocity: DVec3,
        turn: DQuat,
        seconds: f64,
    ) -> (Stance, Below, Turning, StateVector) {
        const RADIUS: f64 = 6.371e6;
        const MASS: f64 = 24_500.0;
        let spin = Spin {
            period: 86_164.1,
            ..Spin::default()
        };
        let gear = gear("DeltaGlider");
        let mu = 3.986e14;
        let stance = gear.stance(MASS * mu / RADIUS.powi(2));
        let body = RigidBody {
            inertia: DVec3::new(15.5, 22.1, 7.7),
            damping: 0.0,
        };
        let tread = Tread {
            body: Neighborhood {
                radius: RADIUS,
                spin: &spin,
                atmosphere: None,
                relief: None,
                sun: DVec3::X,
            },
            date: 60_000.0,
            gear: &gear,
            brakes: [0.0; 2],
            mass: MASS,
            inertia: body.inertia,
        };
        let place = Place {
            longitude: 0.4,
            latitude: 0.5,
            radius: RADIUS + stance.height + height,
        };
        let attitude = spin.attitude_at(tread.date);
        let start = StateVector {
            position: attitude * DVec3::from(place),
            velocity: attitude
                * (spin.velocity_of_ground(place.into())
                    + place.horizon().rotation * velocity),
        };
        let standing = place.horizon().rotation * stance.attitude(1.0, DVec3::Y) * turn;
        let turning = Turning::carried(standing, &spin, tread.date);
        let craft = Craft {
            body,
            push: DVec3::ZERO,
            torque: DVec3::ZERO,
            tides: false,
            load: Some(&tread),
        };
        let attractor = Attractor {
            mu,
            ends: [StateVector::default(); 2],
            lumps: None,
        };
        let field = |step| Field {
            date: tread.date,
            step,
            bodies: vec![attractor.clone()],
        };
        let flight = Flight {
            center: 0,
            state: start,
        };
        let (flight, turning) =
            flight.after_with(turning, &craft, &field(seconds), LongSteps::default());
        let below = tread.below(seconds, flight.state);
        (stance, below, turning, flight.state)
    }

    // ANCHOR: test_drop
    #[test]
    fn a_glider_that_falls_comes_to_rest_on_its_springs() {
        // It stands from the beginning, or it falls one meter, or five.
        for height in [0.0, 1.0, 5.0] {
            let (stance, below, turning, _) = drop(height, 10.0);
            assert!(
                (below.height - stance.height).abs() < 1e-3,
                "{}",
                below.height
            );
            assert!(below.velocity.length() < 2e-3, "{}", below.velocity);
            let up = (below.to_body * turning.attitude).inverse() * below.up;
            assert!(up.angle_between(stance.up) < 1e-4);
            // The springs are 2.4 to 11 centimeters shorter than without weight.
            assert!((2.46..2.52).contains(&stance.height), "{}", stance.height);
        }
    }
    // ANCHOR_END: test_drop

    // ANCHOR: test_crash
    #[test]
    fn nobody_leaves_a_crash_faster_than_before() {
        let energy = |speed: f64, height: f64| 0.5 * speed.powi(2) + 9.82 * height;
        for speed in [0.0, 50.0, 200.0] {
            for [pitch, bank] in [[0.0, 0.0], [1.2, 0.0], [0.4, 1.5], [0.1, 3.0]] {
                let turn = DQuat::from_rotation_x(pitch) * DQuat::from_rotation_z(bank);
                for (height, seconds) in [(20.0, 2.6), (100.0, 7.0), (430.0, 17.0)] {
                    let start = DVec3::new(speed, -speed / 4.0, 0.0);
                    let (stance, below, ..) = throw(height, start, turn, seconds);
                    let before = energy(start.length(), height + stance.height);
                    let after = energy(below.velocity.length(), below.height);
                    assert!(
                        after < 0.7 * before,
                        "{before} {after}: {height} m, {turn}"
                    );
                }
            }
        }
    }
    // ANCHOR_END: test_crash
}
