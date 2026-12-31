//! The Space Shuttle as one body, computed from its parts: where its center of mass is, and
//! where its engines have to push.

use orbiter_core::composite::{Composite, Member};
use orbiter_core::docking::mated;
use orbiter_core::frames::Frame;
use orbiter_core::gimbal::Gimbal;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::ships::atlantis::{
    ENGINES_OF_THE_STACK, MOTOR, PORT_BELOW, PORT_FOR_ORBITER, PORTS_FOR_BOOSTERS,
    booster, orbiter, tank,
};
use orbiter_core::vessel::Design;

// ANCHOR: stack
/// A shuttle with so much propellant in the tank and in each booster, in kilograms.
/// Without a second number, the boosters have left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stack {
    /// The propellant in the tank.
    pub tank: f64,
    /// The propellant in each booster.
    pub boosters: Option<f64>,
}

/// How much the engines push, and against what.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Push {
    /// The levels of the main engines and of the boosters, from 0 to 1.
    pub levels: [f64; 2],
    /// The pressure of the air, in pascals.
    pub pressure: f64,
}

impl Stack {
    /// All its parts in the axes of the orbiter: the tank hangs at a port of the orbiter,
    /// and the boosters hang at ports of the tank.
    fn parts(&self) -> Vec<(Design, Member)> {
        let [orbiter, tank] = [orbiter(), tank()];
        let below = mated(&orbiter.ports[PORT_BELOW], &tank.ports[PORT_FOR_ORBITER]);
        let beside = PORTS_FOR_BOOSTERS.map(|port| {
            let booster = booster();
            let frame = mated(&tank.ports[port], &booster.ports[0]);
            let frame = Frame {
                origin: below.point_to_parent(frame.origin),
                rotation: below.rotation * frame.rotation,
            };
            Some((booster, frame, self.boosters?))
        });
        let own = orbiter.tanks.iter().map(|tank| tank.capacity).sum();
        let start = Frame {
            origin: DVec3::ZERO,
            rotation: DQuat::IDENTITY,
        };
        let parts = [Some((orbiter, start, own)), Some((tank, below, self.tank))];
        let parts = parts.into_iter().chain(beside).flatten();
        let parts = parts.map(|(design, frame, propellant)| {
            let member = Member {
                frame,
                mass: design.empty_mass + propellant,
                body: design.body(),
            };
            (design, member)
        });
        parts.collect()
    }

    /// All of it as one body.
    pub fn whole(&self) -> Composite {
        let members: Vec<_> = self.parts().iter().map(|(_, member)| *member).collect();
        Composite::new(&members)
    }

    // ANCHOR: torque
    /// The torque that lifts the nose, in N·m, if the engines are turned so far.
    pub fn torque(&self, push: Push, gimbal: &Gimbal) -> f64 {
        let parts = self.parts();
        let center = self.whole().center;
        let mut sum = DVec3::ZERO;
        let mut add = |number: usize, engine: usize, way: DVec3, level: f64| {
            let (design, Member { frame, .. }) = &parts[number];
            let mut engine = design.thrusters[engine].engine;
            engine.direction = way;
            let force = frame.direction_to_parent(engine.force(level, push.pressure));
            // The frame is left-handed, and the force comes first in the product.
            sum += force.cross(frame.point_to_parent(engine.place) - center);
        };
        let [main, solid] = push.levels;
        let ways = gimbal.main_engines(self.boosters.is_some());
        for (engine, way) in ENGINES_OF_THE_STACK.into_iter().zip(ways) {
            add(0, engine, way, main);
        }
        if self.boosters.is_some() {
            for (number, way) in (2..).zip(gimbal.boosters()) {
                add(number, MOTOR, way, solid);
            }
        }
        sum.x
    }

    /// The angle for the engines at which nothing turns, in radians. It is found by cutting
    /// the range of the nozzles into halves.
    pub fn balance(&self, push: Push) -> f64 {
        let mut range = [-21.0, 5.0_f64].map(f64::to_radians);
        for _ in 0..50 {
            let middle = (range[0] + range[1]) / 2.0;
            let is_too_far = self.torque(push, &Gimbal(DVec3::X * middle)) < 0.0;
            range[usize::from(is_too_far)] = middle;
        }
        range[0]
    }
    // ANCHOR_END: torque
}
// ANCHOR_END: stack
