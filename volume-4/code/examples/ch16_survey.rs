// harness: run data
//! Chapter 16: how much of the original's flights works, and what a ship consists of here.

use std::collections::BTreeSet;

use bevy::prelude::*;
use orbiter_core::catalog::{Folder, Preview};
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_script::scripts::ScriptPlugin;
use orbiter_sim::engines::parts_with;
use orbiter_sim::loading::Loaded;
use orbiter_sim::modules::Programs;
use orbiter_sim::pilot::Focus;
use orbiter_sim::vessels::{Tank, Throttle};
use orbiter_sim::{SimStep, SimulationPlugin, advance, session};

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    app.add_plugins(orbiter_extras::plugin);
    app.add_plugins(ScriptPlugin::reading(orbiter.clone()));
    let orbiter = app.world().resource::<Programs>().install(orbiter);

    // ANCHOR: flights
    let flights = Folder::read(&orbiter, "Scenarios").all();
    let mut complete = 0;
    let mut strangers = BTreeSet::new();
    for name in &flights {
        let path = format!("Scenarios/{name}.scn");
        let preview = Preview::read(&orbiter, &path, &orbiter)?;
        complete += usize::from(preview.strangers.is_empty());
        strangers.extend(preview.strangers.into_iter().map(|(class, _)| class));
    }
    println!(
        "{} flights, {complete} of them with complete ships",
        flights.len()
    );
    println!("not complete: {strangers:?}");
    // ANCHOR_END: flights

    let loaded = Loaded::read(&orbiter, "Scenarios/Delta-glider/Docked at ISS.scn")?;
    let world = app.world_mut();
    session::begin(world, loaded, 0.0);
    advance(world, 0.02);

    // ANCHOR: parts
    let glider = world.resource::<Focus>().0.ok_or("a ship with a pilot")?;
    let components = world.entity(glider).archetype().component_count();
    let engines = parts_with::<Throttle>(world, glider).len();
    let tanks = parts_with::<Tank>(world, glider).len();
    println!("\nthe glider: {components} components on one entity");
    println!(
        "            {engines} engines and {tanks} tanks, each an entity of its own"
    );
    println!("the world:  {} entities", world.entities().len());
    // ANCHOR_END: parts

    // ANCHOR: systems
    let step = app.get_schedule(SimStep).ok_or("a schedule")?;
    let all = step
        .systems_with_access()?
        .map(|(_, system)| system.access());
    let (whole, some): (Vec<_>, Vec<_>) = all.partition(|access| access.is_exclusive());
    let count = whole.len() + some.len();
    println!(
        "a step:     {count} systems, {} of them alone with the world",
        whole.len()
    );
    // ANCHOR_END: systems
    Ok(())
}
