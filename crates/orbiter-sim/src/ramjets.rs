//! Engines whose thrust depends on the air, and engines behind doors.
//!
//! Port of: Src/Vessel/DeltaGlider/ScramSubsys.cpp,
//!   Src/Vessel/DeltaGlider/MainRetroSubsys.cpp, Src/Vessel/DeltaGlider/DeltaGlider.cpp

use bevy::prelude::*;
use orbiter_core::ramjet::{Cycle, Inflow, Ramjet};

use crate::SimStep;
use crate::air::{Envelope, Nearby, steer};
use crate::animations::AnimationStates;
use crate::celestials::Orbits;
use crate::engines::Thrust;
use crate::vessels::{PartOf, Throttle, Thruster};

// ANCHOR: breathe
/// A thruster that takes its oxygen from the air.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Breathing {
    /// What it is made of.
    pub engine: Ramjet,
    /// What happens in it.
    pub cycle: Cycle,
}

impl Breathing {
    /// How bright its fire is, from 0 to 1. C++: `ScramSubsystem::scram_intensity`.
    pub fn glow(&self) -> f64 {
        (self.cycle.thrust / self.engine.bright).min(1.0)
    }
}

/// Finds out what the ramjets can do in this air at this speed. After that they are
/// engines like all others. C++: `ScramSubsystem::clbkPostStep`.
pub(crate) fn breathe(
    mut engines: Query<(&mut Breathing, &Throttle, &mut Thruster, &PartOf)>,
    ships: Query<(&Nearby, &Orbits)>,
    bodies: Query<&Envelope>,
) {
    for (mut breathing, throttle, mut thruster, part) in &mut engines {
        let inflow = ships.get(part.0).ok().and_then(|(nearby, orbits)| {
            let around = nearby.0.as_ref()?;
            let Envelope(atmosphere) = bodies.get(orbits.0).ok()?;
            Some(Inflow {
                air: around.air?,
                mach: around.stream.mach,
                gamma: atmosphere.gamma,
                gas_constant: atmosphere.gas_constant,
            })
        });
        let level = (throttle.lever + throttle.held).clamp(0.0, 1.0);
        let cycle = inflow.map(|inflow| breathing.engine.run(&inflow, level));
        let cycle = cycle.unwrap_or_default();
        breathing.cycle = cycle;
        // An engine has its full thrust at the level 1, and this one a part of it.
        let Thruster(engine) = &mut *thruster;
        (engine.thrust, engine.exhaust_speed) = if cycle.thrust > 0.0 {
            (cycle.thrust / level, cycle.thrust / cycle.fuel)
        } else {
            (0.0, 1.0)
        };
    }
}
// ANCHOR_END: breathe

// ANCHOR: doors
/// The door in front of a thruster, as the index of its animation.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BehindDoor(pub usize);

/// Cuts off the engines whose doors are not quite open.
/// C++: `DeltaGlider::EnableRetroThrusters`.
fn cut_off(
    mut engines: Query<(&BehindDoor, &mut Throttle, &PartOf)>,
    ships: Query<&AnimationStates>,
) {
    for (door, mut throttle, part) in &mut engines {
        let states = ships.get(part.0).ok();
        let door = states.and_then(|states| states.0.get(door.0));
        if door.is_some_and(|door| door.state < 1.0) {
            throttle.set_if_neq(Throttle::default());
        }
    }
}
// ANCHOR_END: doors

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        SimStep,
        (breathe, cut_off)
            .chain()
            .after(Thrust::Command)
            .before(Thrust::Burn)
            .before(steer),
    );
}

#[cfg(test)]
mod tests {
    use orbiter_core::ramjet::Limit;
    use orbiter_core::vessel::{Device, Group};

    use super::*;
    use crate::advance;
    use crate::air::look_around;
    use crate::air::tests::flight;
    use crate::animations::{Turn, operate};
    use crate::engines::{Helm, parts_with};
    use crate::vessels::{Tank, equip};
    use orbiter_core::ships::delta_glider;

    fn command(app: &mut App, ship: Entity, group: Group, level: f64) {
        let world = app.world_mut();
        let mut state = bevy::ecs::system::SystemState::<Helm>::new(world);
        let mut helm = state.get_mut(world).expect("a valid world");
        helm.set(ship, group, level);
    }

    // ANCHOR: test_ramjet
    #[test]
    fn a_ramjet_needs_speed_and_takes_its_own_fuel() {
        for (speed, runs) in [(100.0, false), (1500.0, true)] {
            let (mut app, ship) = flight(25e3, speed);
            equip(app.world_mut(), ship, &delta_glider(true));
            look_around(app.world_mut());
            command(&mut app, ship, Group::Ramjet, 1.0);
            advance(app.world_mut(), 0.1);

            let engines = parts_with::<Breathing>(app.world(), ship);
            let thrust = |app: &App, engine| {
                let breathing = app.world().get::<Breathing>(engine);
                breathing.map_or(0.0, |breathing| breathing.cycle.thrust)
            };
            assert_eq!(engines.len(), 2);
            assert_eq!(thrust(&app, engines[0]) > 1e5, runs);
            assert_eq!(thrust(&app, engines[0]), thrust(&app, engines[1]));
            let tanks = parts_with::<Tank>(app.world(), ship);
            let burned = |tank: usize| {
                let tank = app.world().get::<Tank>(tanks[tank]).expect("a tank");
                tank.capacity - tank.contents
            };
            // Their tank is the first one.
            assert_eq!(burned(0) > 0.1, runs);
            assert_eq!([burned(1), burned(2)], [0.0; 2]);
        }
    }
    // ANCHOR_END: test_ramjet

    #[test]
    fn it_ends_with_the_air() {
        let (mut app, ship) = flight(99e3, 1500.0);
        equip(app.world_mut(), ship, &delta_glider(true));
        look_around(app.world_mut());
        command(&mut app, ship, Group::Ramjet, 1.0);
        advance(app.world_mut(), 0.1);
        let engine = parts_with::<Breathing>(app.world(), ship)[0];
        let breathing = app.world().get::<Breathing>(engine).expect("a ramjet");
        assert_eq!(breathing.cycle.limit, Limit::Vacuum);
        assert_eq!(breathing.glow(), 0.0);
    }

    // ANCHOR: test_doors
    #[test]
    fn engines_behind_closed_doors_do_nothing() {
        let (mut app, ship) = flight(99e3, 0.0);
        let retro = parts_with::<BehindDoor>(app.world(), ship)[0];
        let level = |app: &mut App, seconds| {
            command(app, ship, Group::Retro, 0.5);
            advance(app.world_mut(), seconds);
            let throttle = app.world().get::<Throttle>(retro).expect("an engine");
            [throttle.lever, throttle.level]
        };
        assert_eq!(level(&mut app, 0.1), [0.0; 2]);
        // The doors need three seconds and a third.
        operate(app.world_mut(), ship, Device::RetroDoors, Turn::Open);
        assert_eq!(level(&mut app, 3.0), [0.0; 2]);
        assert_eq!(level(&mut app, 0.5), [0.0; 2]);
        assert_eq!(level(&mut app, 0.1), [0.5; 2]);
        operate(app.world_mut(), ship, Device::RetroDoors, Turn::Close);
        advance(app.world_mut(), 0.1);
        assert_eq!(level(&mut app, 0.1), [0.0; 2]);
    }
    // ANCHOR_END: test_doors
}
