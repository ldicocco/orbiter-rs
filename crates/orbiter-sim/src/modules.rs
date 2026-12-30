//! Programs of other people: ships that a plugin brings, and the moments in a step that are
//! made for them.
//!
//! Port of: Orbitersdk/include/VesselAPI.h, Src/Orbiter/Vessel.cpp
//!
//! In the original a ship with a program is a library with the function `ovcInit`,
//! which makes an object with callbacks. Here it is a [`Module`]: a name and three
//! functions. What it does during the flight are systems, as everywhere in this crate.

use bevy::prelude::*;
use orbiter_core::config::Mistake;
use orbiter_core::files::Installation;
use orbiter_core::scenario::Notes;
use orbiter_core::ships::{Maker, Modules};

use crate::attachments::follow;
use crate::collisions::collide;
use crate::docking::catch;
use crate::engines::Thrust;
use crate::{SimStep, StepPhase};

// ANCHOR: module
/// A class of ships that is a program.
#[derive(Clone, Copy, Debug)]
pub struct Module {
    /// The name that a file in `Config/Vessels` has behind `Module =`. A scenario can also
    /// use it as the class of a ship, and then nobody needs such a file.
    pub name: &'static str,
    /// Says what the ship is made of, if this is not in a ship file.
    /// C++: `VESSEL2::clbkSetClassCaps`.
    pub design: Option<Maker>,
    /// Whether it only helps the files that name it. Then it is no class by itself.
    pub needs_file: bool,
    /// Gives a new ship what only this class has, and reads the notes of the scenario about
    /// it. C++: `ovcInit`, `VESSEL2::clbkLoadStateEx`.
    pub rig: fn(&mut EntityWorldMut, &Notes) -> Result<(), Mistake>,
    /// Writes these notes again. C++: `VESSEL2::clbkSaveState`.
    pub write: fn(&World, Entity, &mut Notes),
}

impl Module {
    /// The program for a ship file that names it. Its functions do nothing.
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            design: None,
            needs_file: false,
            rig: |_, _| Ok(()),
            write: |_, _, _| {},
        }
    }
}
// ANCHOR_END: module

// ANCHOR: programs
/// All modules that plugins have brought.
#[derive(Resource, Clone, Debug, Default)]
pub struct Programs(Vec<Module>);

impl Programs {
    /// An installation that knows the ships of these modules.
    pub fn install(&self, orbiter: Installation) -> Installation {
        let mut modules = Modules::default();
        for module in &self.0 {
            if module.needs_file {
                modules.add_helper(module.name, module.design);
            } else {
                modules.add(module.name, module.design);
            }
        }
        orbiter.with_modules(modules)
    }

    fn get(&self, name: &str) -> Option<Module> {
        let mut all = self.0.iter();
        all.find(|module| module.name.eq_ignore_ascii_case(name))
            .copied()
    }
}

/// What a plugin needs for bringing ships.
pub trait AddShips {
    /// Adds a class of ships. It takes the place of one with the same name.
    fn add_ship(&mut self, module: Module) -> &mut Self;
}

impl AddShips for App {
    fn add_ship(&mut self, module: Module) -> &mut Self {
        let world = self.world_mut();
        let mut programs = world.get_resource_or_init::<Programs>();
        let is_other = |other: &Module| !other.name.eq_ignore_ascii_case(module.name);
        programs.0.retain(is_other);
        programs.0.push(module);
        self
    }
}
// ANCHOR_END: programs

// ANCHOR: moments
/// The moments of a step in which a module can take part. The first two are in the phase
/// [`StepPhase::Forces`].
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Moment {
    /// Before the engines hear what the pilot wants. C++: `VESSEL2::clbkPreStep`.
    Steer,
    /// After the engines, for everything else that pushes a ship. Systems add to its
    /// [`Push`](crate::turning::Push). C++: `VESSEL::AddForce`.
    Push,
    /// At the very end, when everything is at its new place and nothing touches any more.
    /// C++: `VESSEL2::clbkPostStep`.
    Watch,
}

/// The longest step, in seconds, that a ship can take. Whoever steers looks only once in a
/// step, and sees what this has done one step later. If a frame is longer than this, the
/// world takes several steps.
// New: a plugin of the original has to live with whatever step comes.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct LongestStep(pub f64);
// ANCHOR_END: moments

// ANCHOR: words
/// What a ship does when a script calls it by a word that only this class has, with some
/// numbers. C++: `VESSEL3::clbkGeneric`, `VMSG_LUAINSTANCE`.
pub type Deed = fn(&mut World, Entity, &[f64]);

/// The words of a ship for scripts, such as `set_paddle`. The module needs to know nothing
/// about Lua.
#[derive(Component, Clone, Copy, Debug)]
pub struct Words(pub &'static [(&'static str, Deed)]);

impl Words {
    /// What the ship does for a word.
    pub fn deed(&self, word: &str) -> Option<Deed> {
        let mut words = self.0.iter();
        words.find(|(own, _)| *own == word).map(|(_, deed)| *deed)
    }
}
// ANCHOR_END: words

/// What modules did not understand in a scenario. The flight goes on without it.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Complaints(pub Vec<String>);

/// The module that looks after a ship.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct RunBy(Module);

// ANCHOR: rig
/// Lets the module of a ship do its part, if it has one.
pub(crate) fn rig(world: &mut World, ship: Entity, module: &str, notes: &Notes) {
    let programs = world.get_resource::<Programs>();
    let Some(module) = programs.and_then(|programs| programs.get(module)) else {
        return;
    };
    let mut entity = world.entity_mut(ship);
    entity.insert(RunBy(module));
    if let Err(mistake) = (module.rig)(&mut entity, notes) {
        let name = entity.get::<Name>().map_or("", Name::as_str);
        let complaint = format!("{name} ({}): {mistake}", module.name);
        world.resource_mut::<Complaints>().0.push(complaint);
    }
}

/// Lets the module write what the scenario shall say.
pub(crate) fn write(world: &World, ship: Entity, notes: &mut Notes) {
    if let Some(RunBy(module)) = world.get(ship) {
        (module.write)(world, ship, notes);
    }
}
// ANCHOR_END: rig

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Programs>()
        .init_resource::<Complaints>()
        .configure_sets(
            SimStep,
            (
                Moment::Steer
                    .in_set(StepPhase::Forces)
                    .before(Thrust::Command),
                Moment::Push.in_set(StepPhase::Forces).after(Thrust::Burn),
                Moment::Watch
                    .after(StepPhase::Publish)
                    .after(follow)
                    .after(catch)
                    .after(collide),
            ),
        );
}

#[cfg(test)]
mod tests {
    use orbiter_core::glam::DVec3;
    use orbiter_core::vessel::{Design, FlightModel};

    use super::*;
    use crate::outfit::ShipNotes;
    use crate::ships::Course;
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, world};
    use crate::turning::{Attitude, Push};
    use crate::vessels::equip;
    use crate::{Clock, SimulationPlugin, advance, advance_frame};

    // ANCHOR: test_plugin
    /// How much gas a balloon has, in kilograms of lift.
    #[derive(Component)]
    struct Gas(f64);

    fn rig(ship: &mut EntityWorldMut, notes: &Notes) -> Result<(), Mistake> {
        let gas = notes.read("GAS", |line| line.number())?;
        ship.insert(Gas(gas.unwrap_or(100.0)));
        Ok(())
    }

    fn write(world: &World, ship: Entity, notes: &mut Notes) {
        if let Some(Gas(gas)) = world.get(ship) {
            notes.set("GAS", gas);
        }
    }

    fn rise(mut balloons: Query<(&Gas, &mut Push)>) {
        for (gas, mut push) in &mut balloons {
            push.force += DVec3::Y * gas.0;
        }
    }

    fn balloons(app: &mut App) {
        app.add_ship(Module {
            rig,
            write,
            design: Some(|_| {
                Ok(Design {
                    empty_mass: 50.0,
                    ..Design::default()
                })
            }),
            ..Module::new("Balloon")
        })
        .add_systems(SimStep, rise.in_set(Moment::Push));
    }
    // ANCHOR_END: test_plugin

    #[test]
    fn a_plugin_brings_a_ship_that_the_simulation_does_not_know() {
        let (mut app, [_, planet, _]) = world();
        app.add_plugins(balloons);
        let world = app.world_mut();
        let ship = launch(world, "Red", planet, circle(MU, 7e6)).expect("a planet");
        let nowhere = Installation::new("nowhere");
        let orbiter = world.resource::<Programs>().install(nowhere);
        let design = Design::read_for(&orbiter, "balloon", FlightModel::default());
        let design = design.expect("a balloon");
        equip(world, ship, &design);
        let mut notes = Notes::default();
        notes.set("GAS", 30);
        super::rig(world, ship, design.module.as_deref().unwrap(), &notes);
        let lines = ShipNotes::new(world, ship, notes.clone());

        // A free fall without the gas, for comparison.
        let other = launch(world, "Lead", planet, circle(MU, 7e6)).expect("a planet");
        equip(world, other, &design);
        advance(world, 1.0);
        let speed = |ship| {
            let up = world.get::<Attitude>(ship).expect("a ship").0.attitude * DVec3::Y;
            world
                .get::<Course>(ship)
                .expect("a ship")
                .0
                .velocity
                .dot(up)
        };
        let gain = speed(ship) - speed(other);
        assert!((gain - 30.0 / 50.0).abs() < 1e-6, "{gain}");

        assert_eq!(lines.now(world, ship), notes);
        world.get_mut::<Gas>(ship).expect("a balloon").0 = 20.0;
        assert_eq!(lines.now(world, ship).get("GAS"), Some("20"));
    }

    #[test]
    fn a_ship_that_needs_short_steps_gets_them() {
        #[derive(Resource, Default)]
        struct Count(u32);
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 0.0 })
            .init_resource::<Count>()
            .add_systems(SimStep, |mut count: ResMut<Count>| count.0 += 1);
        let world = app.world_mut();
        advance_frame(world, 1.0);
        assert_eq!(world.resource::<Count>().0, 1);
        world.spawn_batch([LongestStep(0.5), LongestStep(0.24)]);
        advance_frame(world, 1.0);
        assert_eq!(world.resource::<Count>().0, 1 + 5);
        assert!((world.resource::<Clock>().now() - 2.0).abs() < 1e-12);
    }

    #[test]
    fn a_mistake_in_the_notes_does_not_stop_the_flight() {
        let mut app = App::new();
        app.add_plugins((SimulationPlugin { start: 0.0 }, balloons));
        let world = app.world_mut();
        let ship = world.spawn(Name::new("Red")).id();
        let mut notes = Notes::default();
        notes.set("GAS", "much");
        super::rig(world, ship, "Balloon", &notes);
        let Complaints(complaints) = world.resource::<Complaints>();
        assert_eq!(complaints.len(), 1);
        assert!(
            complaints[0].starts_with("Red (Balloon): "),
            "{complaints:?}"
        );
    }
}
