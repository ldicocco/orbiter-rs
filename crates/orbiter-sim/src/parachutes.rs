//! Loads that come down on parachutes.
//!
//! Port of: Src/Vessel/ShuttleA/ShuttleA_PL/ShuttleA_pl.cpp

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use orbiter_core::config::Mistake;
use orbiter_core::parachute::{Bag, Descent, Stage, Surroundings};
use orbiter_core::scenario::Notes;

use crate::air::{LookAround, Nearby, Wings};
use crate::animations::Shape;
use crate::attachments::AttachedTo;
use crate::feet::Footing;
use crate::ground::Landed;
use crate::{Clock, SimStep, StepPhase};

// ANCHOR: canopies
/// The parachutes of a ship, and which of them is out.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Canopies {
    /// Both of them.
    pub bag: Bag,
    /// How far the ship has come.
    pub descent: Descent,
}

impl From<Bag> for Canopies {
    fn from(bag: Bag) -> Self {
        Self {
            bag,
            descent: Descent::default(),
        }
    }
}

/// A load that may come down, and what it feels.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct Falling {
    canopies: &'static mut Canopies,
    wings: &'static mut Wings,
    shape: &'static mut Shape,
    nearby: &'static Nearby,
    footing: &'static Footing,
    is_landed: Has<Landed>,
    is_held: Has<AttachedTo>,
}

/// Opens parachutes, and lets them go on the ground.
pub(crate) fn open(clock: Res<Clock>, mut loads: Query<Falling>) {
    for mut load in &mut loads {
        let Some(around) = &load.nearby.0 else {
            continue;
        };
        let around = Surroundings {
            is_held: load.is_held,
            pressure: around.stream.dynamic_pressure(),
            altitude: around.altitude,
            touches: load.is_landed || load.footing.touches,
        };
        let before = load.canopies.descent;
        let after = before.after(&around, clock.step());
        if after == before {
            continue;
        }
        load.canopies.descent = after;
        if after.stage != before.stage {
            load.canopies.show(&mut load.wings, &mut load.shape);
        }
    }
}

impl Canopies {
    /// Gives a ship the wing and the mesh of the parachute that is out.
    /// C++: `ShuttleA_PL::SetDrogueConfig` and its neighbors.
    pub(crate) fn show(&self, wings: &mut Wings, shape: &mut Shape) {
        let Bag { small, large } = &self.bag;
        let is_canopy = |(mesh, _): &(String, _)| {
            [small, large]
                .iter()
                .any(|parachute| *mesh == parachute.mesh.0)
        };
        shape.meshes.retain(|mesh| !is_canopy(mesh));
        let out = self.bag.open(self.descent.stage);
        shape
            .meshes
            .extend(out.map(|parachute| parachute.mesh.clone()));
        if self.descent.stage != Stage::Folded {
            wings.0.airfoils = out
                .map(|parachute| parachute.airfoil.clone())
                .into_iter()
                .collect();
        }
    }
}
// ANCHOR_END: canopies

impl Canopies {
    /// Reads `PARACHUTE 1` and `TIMER 8.1`.
    pub(crate) fn read(notes: &Notes) -> Result<Descent, Mistake> {
        let number = |key| notes.read(key, |line| line.number());
        let stage = number("PARACHUTE")?.unwrap_or(0.0) as usize;
        Ok(Descent {
            stage: Stage::ALL.get(stage).copied().unwrap_or_default(),
            alone: number("TIMER")?.unwrap_or(0.0),
        })
    }

    /// Writes both.
    pub(crate) fn write(world: &World, ship: Entity, notes: &mut Notes) {
        if let Some(canopies) = world.get::<Self>(ship) {
            let Descent { stage, alone } = canopies.descent;
            notes.set("PARACHUTE", stage as u8);
            notes.set("TIMER", format_args!("{alone:.1}"));
        }
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(SimStep, open.in_set(StepPhase::Publish).after(LookAround));
}

#[cfg(test)]
mod tests {
    use orbiter_core::parachute::sinking_speed;
    use orbiter_core::ships::shuttle_a::container;

    use super::*;
    use crate::advance;
    use crate::air::tests::flight;
    use crate::vessels::equip;

    // ANCHOR: test_fall
    #[test]
    fn a_container_comes_down_on_its_parachutes() {
        let (mut app, load) = flight(9e3, 50.0);
        equip(app.world_mut(), load, &container());
        let mut last = Stage::Folded;
        let mut seen = Vec::new();
        for step in 1..30_000 {
            advance(app.world_mut(), 0.02);
            let ship = app.world().entity(load);
            let (Some(canopies), Some(Nearby(Some(around))), Some(shape)) = (
                ship.get::<Canopies>(),
                ship.get::<Nearby>(),
                ship.get::<Shape>(),
            ) else {
                panic!("a container above a planet");
            };
            let stage = canopies.descent.stage;
            if stage != last {
                let speed = -around.velocity.y;
                seen.push((stage, f64::from(step) * 0.02, around.altitude, speed));
                assert_eq!(shape.meshes.len(), 1 + usize::from(stage != Stage::Down));
                last = stage;
            }
            if stage == Stage::Down && ship.contains::<Landed>() {
                break;
            }
        }
        let stages: Vec<_> = seen.iter().map(|seen| seen.0).collect();
        assert_eq!(stages, Stage::ALL[1..]);
        let [small, large, down] = [seen[0], seen[1], seen[2]];
        // The dynamic pressure is above 1 kPa at once, but the parachute waits until the
        // load is below 5 km.
        assert!((4.9e3..5e3).contains(&small.2), "{small:?}");
        assert!((2.9e3..3e3).contains(&large.2), "{large:?}");
        // Weight and drag are in balance when it arrives.
        let speed = sinking_speed(20_000.0, 9.82, 1.225, 62.5);
        assert!(
            (down.3 - speed).abs() < 3.0 || down.3 < speed,
            "{down:?} {speed}"
        );
        assert!(app.world().get::<Landed>(load).is_some(), "{seen:?}");
    }
    // ANCHOR_END: test_fall

    #[test]
    fn a_scenario_says_how_far_it_is() {
        let mut world = World::new();
        let load = world.spawn_empty().id();
        equip(&mut world, load, &container());
        let mut notes = Notes::default();
        notes.set("PARACHUTE", 2);
        notes.set("TIMER", "8.1");
        let descent = Canopies::read(&notes).expect("numbers");
        assert_eq!((descent.stage, descent.alone), (Stage::Large, 8.1));
        world.get_mut::<Canopies>(load).expect("a bag").descent = descent;
        notes = Notes::default();
        Canopies::write(&world, load, &mut notes);
        assert_eq!(notes.get("PARACHUTE"), Some("2"));
        assert_eq!(notes.get("TIMER"), Some("8.1"));
    }
}
