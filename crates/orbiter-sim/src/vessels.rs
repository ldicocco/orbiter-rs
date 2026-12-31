//! Ships with parts: tanks, thrusters, docking ports and what else belongs to them.
//!
//! Port of: Src/Orbiter/Vessel.cpp

use bevy::prelude::*;
use orbiter_core::cabin::Cabin;
use orbiter_core::damage::Damage;
use orbiter_core::engine::Engine;
use orbiter_core::exhaust::{Flame, Jet};
use orbiter_core::glam::DVec3;
use orbiter_core::lamps::Source;
use orbiter_core::radio::Channel;
use orbiter_core::ramjet::Cycle;
use orbiter_core::vessel::{self, Design, Group};

use crate::air::Wings;
use crate::animations::{AnimationStates, Hidden, Shape, Switches};
use crate::cabin::{Crew, LifeSupport};
use crate::cargo::Clamps;
use crate::celestials::Mass;
use crate::damage::Fragile;
use crate::feet::Feet;
use crate::lamps::Lamps;
use crate::panels::install;
use crate::parachutes::Canopies;
use crate::pilot::Pilot;
use crate::pods::{Mounted, Pods, Swivel};
use crate::radio::{Beacon, Receivers, Transponder};
use crate::ramjets::{BehindDoor, Breathing};
use crate::stack::cast;
use crate::turning::{Attitude, Rigid};

// ANCHOR: parts
/// The ship to which something belongs. A part disappears with its ship.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[relationship(relationship_target = Parts)]
pub struct PartOf(pub Entity);

/// All parts of a ship, in the order in which its [`Design`] has them.
#[derive(Component, Debug)]
#[relationship_target(relationship = PartOf, linked_spawn)]
pub struct Parts(Vec<Entity>);

impl Parts {
    /// The parts, in their order.
    pub fn iter(&self) -> impl Iterator<Item = Entity> {
        self.0.iter().copied()
    }
}

/// What a ship is without its parts.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Hull {
    /// The distance from the center to the farthest part, roughly, in meters.
    pub size: f64,
    /// The mass with empty tanks, in kilograms.
    pub empty_mass: f64,
    /// The eyes of the pilot, as seen from the center of mass, in meters.
    pub seat: DVec3,
    /// Whether the ship feels the mass of what hangs on it.
    pub feels_loads: bool,
}
// ANCHOR_END: parts

// ANCHOR: tank
/// A tank.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Tank {
    /// How much fits in, in kilograms.
    pub capacity: f64,
    /// How much is in it, in kilograms.
    pub contents: f64,
    /// How much better the engines use this propellant than others.
    pub efficiency: f64,
}

/// An engine.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Throttle)]
pub struct Thruster(pub Engine);

/// The tank from which an engine drinks. Without one it never runs.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FedBy(pub Entity);

/// How much an engine shall do, and how much it does, as parts of its largest thrust.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Throttle {
    /// A lever stays where it is put. C++: `level_permanent`.
    pub lever: f64,
    /// A key counts for one step. C++: `level_override`.
    pub held: f64,
    /// What the engine did in the last step, from 0 to 1. C++: `level`.
    pub level: f64,
}

impl Throttle {
    /// An engine that runs when the flight begins has run before, too.
    /// C++: `Vessel::SetThrusterLevel`.
    pub(crate) fn begin(&mut self, lever: f64) {
        (self.lever, self.level) = (lever, lever);
    }

    /// Puts the lever to a place. An engine that shall do less does it at once, one that
    /// shall do more waits for the next step, which knows whether there is fuel.
    pub(crate) fn put(&mut self, lever: f64) {
        self.lever = lever.clamp(0.0, 1.0);
        self.level = self.level.min(self.lever);
    }
}

/// Engines that work together.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct ThrusterGroup {
    /// What they do.
    pub kind: Group,
    /// The engines.
    pub thrusters: Vec<Entity>,
}

/// A place where another ship can dock.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct DockingPort(pub vessel::Port);

/// A place where something can be attached.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Attachment(pub vessel::Attachment);
// ANCHOR_END: tank

/// The fire and the smoke behind the engines of a ship, each with its engine.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Fire {
    /// The flames.
    pub flames: Vec<(Entity, Flame)>,
    /// The puffs.
    pub jets: Vec<(Entity, Jet)>,
}

// ANCHOR: equip
/// Gives a ship everything that its design has, with full tanks. Parts that it had before
/// disappear.
pub fn equip(world: &mut World, ship: Entity, design: &Design) {
    let full: f64 = design.tanks.iter().map(|tank| tank.capacity).sum();
    let hull = Hull {
        size: design.size,
        empty_mass: design.empty_mass,
        seat: design.camera,
        feels_loads: design.feels_loads,
    };
    let mass = Mass(design.empty_mass + full);
    let shape = Shape {
        meshes: design.meshes.clone(),
        animations: design.animations.clone(),
    };
    let states = AnimationStates::from(&design.animations);
    let switches = Switches(design.switches.clone());
    let wings = Wings(design.airframe.clone());
    let feet = Feet::new(design.gear.clone(), design.belly.clone());
    let mut entity = world.entity_mut(ship);
    entity
        .despawn_related::<Parts>()
        .insert((
            hull,
            mass,
            Rigid(design.body()),
            shape,
            states,
            switches,
            wings,
            feet,
            Hidden::default(),
        ))
        .insert_if_new(Attitude::default());
    if design.has_pilot {
        entity.insert_if_new(Pilot::default());
        entity.insert(Receivers(vec![Channel::default(); design.receivers]));
    } else {
        entity.remove::<(Pilot, Receivers)>();
    }
    furnish(&mut entity, design);

    let tanks: Vec<_> = (1..)
        .zip(&design.tanks)
        .map(|(number, tank)| {
            let name = Name::new(format!("tank {number}"));
            let tank = Tank {
                capacity: tank.capacity,
                contents: tank.capacity,
                efficiency: tank.efficiency,
            };
            world.spawn((name, PartOf(ship), tank)).id()
        })
        .collect();
    let thrusters: Vec<_> = (1..)
        .zip(&design.thrusters)
        .map(|(number, thruster)| {
            let name = Name::new(format!("thruster {number}"));
            let engine = (Thruster(thruster.engine), Swivel::from(thruster.engine));
            let mut part = world.spawn((name, PartOf(ship), engine));
            if let Some(&tank) = thruster.tank.and_then(|tank| tanks.get(tank)) {
                part.insert(FedBy(tank));
            }
            part.id()
        })
        .collect();
    let engine = |index: usize| thrusters.get(index).copied();
    let flames = design.flames.iter();
    let flames = flames.filter_map(|flame| Some((engine(flame.thruster)?, *flame)));
    let jets = design.jets.iter();
    let jets = jets.filter_map(|jet| Some((engine(jet.thruster)?, *jet)));
    let fire = Fire {
        flames: flames.collect(),
        jets: jets.collect(),
    };
    world.entity_mut(ship).insert(fire);
    fit(world, ship, design, &thrusters);
    for (kind, members) in &design.groups {
        let members = members.iter().filter_map(|&member| thrusters.get(member));
        let group = ThrusterGroup {
            kind: *kind,
            thrusters: members.copied().collect(),
        };
        world.spawn((Name::new(format!("group {kind}")), PartOf(ship), group));
    }
    for (number, port) in (1..).zip(&design.ports) {
        let name = Name::new(format!("port {number}"));
        let mut part = world.spawn((name, PartOf(ship), DockingPort(*port)));
        if let Some(channel) = port.channel {
            let channel = Channel::new(channel).unwrap_or_default();
            part.insert(Beacon::new(channel));
        }
    }
    for (number, place) in (1..).zip(&design.attachments) {
        let name = Name::new(format!("attachment {number}"));
        world.spawn((name, PartOf(ship), Attachment(place.clone())));
    }
}
// ANCHOR_END: equip

// ANCHOR: furnish
/// Everything in a ship that serves the people in it, or that they can break.
fn furnish(ship: &mut EntityWorldMut, design: &Design) {
    ship.insert(Crew::new(&design.seats));
    match design.transponder {
        Some(channel) => {
            let channel = Channel::new(channel).unwrap_or_default();
            ship.insert(Transponder(channel))
        }
        None => ship.remove::<Transponder>(),
    };
    install(ship, design);
    match &design.strength {
        Some(strength) => ship.insert(Fragile {
            strength: strength.clone(),
            damage: Damage::default(),
            whole: design.airframe.clone(),
        }),
        None => ship.remove::<Fragile>(),
    };
    match &design.cabin {
        Some(rooms) => ship.insert(LifeSupport {
            cabin: Cabin::from(rooms),
            design: rooms.clone(),
        }),
        None => ship.remove::<LifeSupport>(),
    };
    match design.grapple {
        Some(grapple) => ship.insert(Clamps::from(grapple)),
        None => ship.remove::<Clamps>(),
    };
    match &design.parachutes {
        Some(bag) => ship.insert(Canopies::from(bag.clone())),
        None => ship.remove::<Canopies>(),
    };
    ship.insert(Pods(design.pods.clone()));
    cast(ship, design.role);
}
// ANCHOR_END: furnish

/// The parts that only some ships have: engines that breathe, doors before engines,
/// engines that turn, and lamps.
fn fit(world: &mut World, ship: Entity, design: &Design, thrusters: &[Entity]) {
    let engine = |index: usize| thrusters.get(index).copied();
    for &(index, ramjet) in &design.ramjets {
        if let Some(thruster) = engine(index) {
            world.entity_mut(thruster).insert(Breathing {
                engine: ramjet,
                cycle: Cycle::default(),
            });
        }
    }
    for &(index, door) in &design.doors {
        if let Some(thruster) = engine(index) {
            world.entity_mut(thruster).insert(BehindDoor(door));
        }
    }
    for &(index, part) in &design.mounts {
        if let Some(thruster) = engine(index) {
            world.entity_mut(thruster).insert(Mounted(part));
        }
    }
    let lights = design.lights.iter().map(|light| {
        let source = match light.source {
            Source::Engine(index) => engine(index),
            Source::Lamp(_) => None,
        };
        (*light, source)
    });
    world.entity_mut(ship).insert(Lamps {
        beacons: design.beacons.clone(),
        lights: lights.collect(),
        ..default()
    });
}

#[cfg(test)]
mod tests {
    use orbiter_core::ships::shuttle_pb;

    use super::*;

    #[test]
    fn a_ship_takes_its_parts_with_it() {
        let mut world = World::new();
        let ship = world.spawn_empty().id();
        equip(&mut world, ship, &shuttle_pb());
        // A tank, 16 thrusters, 14 groups and a port.
        let count = |world: &mut World| world.query::<&PartOf>().iter(world).count();
        assert_eq!(count(&mut world), 32);
        assert_eq!(world.get(ship), Some(&Mass(1250.0)));

        // A new design takes the place of the old one.
        equip(&mut world, ship, &Design::default());
        assert_eq!(count(&mut world), 0);
        equip(&mut world, ship, &shuttle_pb());
        world.despawn(ship);
        assert_eq!(count(&mut world), 0);
    }
}
