// harness: run data timeout=120
//! Chapter 7: what the information window says, without the window.

use bevy::prelude::*;
use orbiter_core::files::Installation;
use orbiter_core::settings::{Physics, Rules};
use orbiter_sim::facts::about;
use orbiter_sim::loading::Loaded;
use orbiter_sim::{SimulationPlugin, session};

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let file = orbiter.read("Scenarios/Delta-glider/Docked at ISS.scn")?;
    let (rules, physics) = (Rules::default(), Physics::default());
    let loaded = Loaded::with_rules(&orbiter, file, &rules, &physics)?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 0.0 });
    session::begin(app.world_mut(), loaded, 0.0);
    let world = app.world_mut();
    let mut names = world.query::<(Entity, &Name)>();
    // ANCHOR: print
    for wanted in ["GL-02", "Mars", "Habana"] {
        let thing = names.iter(world).find(|(_, name)| name.as_str() == wanted);
        let Some((thing, _)) = thing else { continue };
        println!("{wanted}");
        for section in about(world, thing) {
            println!("  {}", section.title);
            for (name, value) in section.rows {
                println!("    {name:32} {value}");
            }
        }
    }
    // ANCHOR_END: print
    Ok(())
}
