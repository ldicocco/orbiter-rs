//! A Delta-glider that comes down on the Moon by the laws in `landing.rs`, for Chapter 17.

use std::f64::consts::PI;

use orbiter_core::attitude::Leveled;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::vessel::Group;

use crate::flight::Flight;
use crate::landing::{Gate, Way};

impl Flight {
    // ANCHOR: engines
    /// The acceleration that a group of engines can give now, in m/s².
    fn strength(&self, group: Group) -> f64 {
        let thrusts = self
            .engines(group)
            .map(|(engine, _)| engine.force(1.0, 0.0));
        thrusts.sum::<DVec3>().length() / self.mass()
    }

    /// Puts all levers so that the ship accelerates like this, in the frame of the
    /// horizon.
    fn accelerate(&mut self, wish: DVec3) {
        let attitude = DQuat::from(self.around().angles);
        let mut along = attitude.inverse() * wish;
        // To the side there are only small thrusters. If they are too weak, the large
        // engines wait for them, or the push would have a wrong direction.
        let aside = (self.strength(Group::Right) / along.x.abs()).min(1.0);
        along *= DVec3::new(aside, 1.0, aside);
        for (push, [plus, minus]) in along.to_array().into_iter().zip([
            [Group::Right, Group::Left],
            [Group::Hover, Group::Down],
            [Group::Main, Group::Retro],
        ]) {
            self.throttle(plus, push / self.strength(plus));
            self.throttle(minus, -push / self.strength(minus));
        }
    }
    // ANCHOR_END: engines

    // ANCHOR: follow
    /// The way to a pad, and how the ship goes there.
    fn leg_to(&self, pad: Place) -> Leg {
        let around = self.around();
        let course = around.place.course_to(pad);
        let ahead = level(course.bearing);
        Leg {
            way: Way {
                distance: course.angle * pad.radius,
                height: around.place.radius - pad.radius,
            },
            velocity: ahead.inverse() * around.velocity,
            bearing: course.bearing,
        }
    }

    /// Follows a law until it has nothing to say. The law gives the acceleration, along
    /// the way to the pad, and the direction of the nose.
    pub fn follow(
        &mut self,
        pad: Place,
        mut law: impl FnMut(&mut Self, Leg) -> Option<(DVec3, f64)>,
    ) {
        self.fly_as(1000.0, |flight| {
            let leg = flight.leg_to(pad);
            let (push, nose) = law(flight, leg)?;
            // What gravity takes, and the curve around the Moon gives back.
            let [circle, weight] = flight.circle();
            let DVec3 { x, z, .. } = flight.velocity();
            let weight = weight * (1.0 - (x * x + z * z) / circle.powi(2));
            flight.accelerate(level(leg.bearing) * push + weight * DVec3::Y);
            Some(level(nose))
        });
        self.accelerate(DVec3::ZERO);
    }
    // ANCHOR_END: follow

    // ANCHOR: descent
    /// Flies level and backward until it is time to brake.
    pub fn wait_for(&mut self, pad: Place, gate: Gate, share: f64) {
        self.fly_as(1000.0, |flight| {
            let Leg {
                way,
                velocity,
                bearing,
            } = flight.leg_to(pad);
            let braking = share * flight.strength(Group::Main);
            (way.distance > gate.begin(velocity.z, braking))
                .then(|| level(bearing + PI))
        });
    }

    /// Brakes until the ship is at the gate.
    pub fn brake_to(&mut self, pad: Place, gate: Gate) {
        self.follow(pad, |_, leg| {
            let push = gate.brake(leg.way, leg.velocity)?;
            // The main engines push where the nose points.
            Some((push, leg.bearing + push.x.atan2(push.z)))
        });
    }

    /// Flies from the gate to the pad, and stands.
    pub fn touch_down(&mut self, pad: Place, gate: Gate) {
        /// The feet touch the ground when the center of the ship is so high, in meters.
        const FEET: f64 = 2.6;
        let mut nose = self.leg_to(pad).bearing;
        self.follow(pad, |flight, leg| {
            // Above the pad the direction to it means nothing.
            if leg.way.distance > 100.0 {
                nose = leg.bearing;
            }
            let is_up = flight.around().height() > FEET;
            is_up.then(|| (gate.settle(leg.way, leg.velocity), nose))
        });
        while !self.is_landed() {
            self.wait(1.0, 0.1);
        }
    }
    // ANCHOR_END: descent
}

/// The way to a pad, and how the ship goes there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg {
    /// What is left.
    pub way: Way,
    /// The velocity: to the right of the way, up, and toward the pad, in m/s.
    pub velocity: DVec3,
    /// The direction to the pad, from the north to the east, in radians.
    pub bearing: f64,
}

/// A ship that lies level, with its nose in a direction in radians.
fn level(heading: f64) -> DQuat {
    DQuat::from(Leveled {
        heading,
        ..Leveled::default()
    })
}
