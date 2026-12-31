//! What pushes a ship at this moment, for people who want to see it.
//!
//! Port of: Src/Orbiter/Vessel.cpp
//!
//! The simulation itself adds up all pushes and forgets the parts. Here they are computed
//! again, one by one, and only when somebody asks.

use bevy::prelude::*;
use orbiter_core::aerodynamics::Posture;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::glam::DVec3;
use orbiter_core::radiation::on_hull;

use crate::air::{Nearby, Rudders, Wings};
use crate::animations::AnimationStates;
use crate::celestials::{Mass, Orbits};
use crate::radiation::{RadiationPressure, Sail, Sunshine};
use crate::ships::Course;
use crate::turning::Attitude;
use crate::vessels::{Hull, Parts, Throttle, Thruster};

// ANCHOR: forces
/// The forces on a ship, along its own axes and in newtons.
/// C++: `Vessel::GetWeightVector`, `GetThrustVector`, `GetLiftVector`, `GetDragVector`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Forces {
    /// The pull of the body around which it flies.
    pub weight: DVec3,
    /// The push of all engines.
    pub thrust: DVec3,
    /// The part of the air's push that is at a right angle to the way.
    pub lift: DVec3,
    /// The part against the way.
    pub drag: DVec3,
    /// The push of the sunlight, if it counts and nobody else computes it.
    pub light: DVec3,
    /// The torque of the air and the engines, in N·m.
    pub torque: DVec3,
}

impl Forces {
    /// Everything together.
    pub fn sum(&self) -> DVec3 {
        self.weight + self.thrust + self.lift + self.drag + self.light
    }

    /// The forces on a ship, or `None` if it is none or has no attitude.
    pub fn on(world: &World, ship: Entity) -> Option<Self> {
        let ship = world.get_entity(ship).ok()?;
        let Attitude(turning) = *ship.get()?;
        let Course(course) = *ship.get()?;
        let Mass(mass) = *ship.get()?;
        let Mass(body) = *world.get(ship.get::<Orbits>()?.0)?;
        let place = course.position;
        let pull = -place * (GRAVITATIONAL_CONSTANT * body / place.length().powi(3));
        let mut forces = Self {
            weight: turning.attitude.inverse() * pull * mass,
            ..default()
        };
        let nearby = ship.get::<Nearby>().copied().unwrap_or_default();
        let parts = ship.get::<Parts>().into_iter().flat_map(Parts::iter);
        for part in parts {
            let engine = world.get::<Thruster>(part).zip(world.get(part));
            let Some((Thruster(engine), Throttle { level, .. })) = engine else {
                continue;
            };
            let force = engine.force(*level, nearby.pressure());
            forces.thrust += force;
            forces.torque += engine.torque(force);
        }
        let around = nearby.0.filter(|around| around.air.is_some());
        if let (Some(around), Some(Wings(frame))) = (around, ship.get()) {
            let states = ship.get::<AnimationStates>();
            let states = states.map_or_else(Vec::new, AnimationStates::states);
            let rudders = ship.get::<Rudders>();
            let load = frame.load(&Posture {
                stream: around.stream,
                spin: turning.spin,
                controls: rudders.map_or_else(default, Rudders::levels),
                states: &states,
                stopping: DVec3::INFINITY,
                bulk: mass * ship.get::<Hull>().map_or(0.0, |hull| hull.size),
            });
            let ahead = around.stream.velocity.normalize_or_zero();
            forces.drag = ahead * load.force.dot(ahead);
            forces.lift = load.force - forces.drag;
            forces.torque += load.torque;
        }
        let is_on = world.get_resource::<RadiationPressure>();
        if is_on.is_some_and(|is_on| is_on.0)
            && !ship.contains::<Sail>()
            && let (Some(light), Some(hull)) =
                (ship.get::<Sunshine>(), ship.get::<Hull>())
        {
            forces.light = on_hull(light.0, hull.size);
        }
        Some(forces)
    }
}
// ANCHOR_END: forces

#[cfg(test)]
mod tests {
    use super::*;
    use crate::composites::tests::pair;
    use crate::engines::put_lever;
    use crate::pilot::Lever;

    #[test]
    fn an_engine_pushes_as_much_as_it_can() {
        let (mut app, _, [glider, _]) = pair(DVec3::ZERO);
        let world = app.world_mut();
        put_lever(world, glider, Lever::Main, None, 1.0);
        crate::advance(world, 0.01);
        let forces = Forces::on(world, glider).expect("a ship");
        assert!((forces.thrust.z - 3.2e5).abs() < 1.0, "{}", forces.thrust);
        // In space there is no air.
        assert_eq!((forces.lift, forces.drag), default());
        let Mass(mass) = *world.get(glider).expect("a mass");
        let weight = forces.weight.length() / mass;
        let expected = crate::ships::tests::MU / 7e6_f64.powi(2);
        assert!((weight / expected - 1.0).abs() < 1e-3, "{weight}");
        crate::collisions::destroy(world, glider);
        assert_eq!(Forces::on(world, glider), None);
    }
}
