// harness: run data timeout=120 last-digits=33-35
//! Chapter 7: the scenario editor without its window. It makes a ship, moves it around, and
//! writes it into a scenario.

use bevy::prelude::*;
use orbiter_core::files::Installation;
use orbiter_core::settings::{Physics, Rules};
use orbiter_sim::editing::{Edit, Obstacle, create, edit, remove};
use orbiter_sim::facts::about;
use orbiter_sim::loading::{Loaded, save};
use orbiter_sim::{SimulationPlugin, session};

fn named(world: &mut World, name: &str) -> Result<Entity> {
    let mut all = world.query::<(Entity, &Name)>();
    let found = all.iter(world).find(|(_, other)| other.as_str() == name);
    Ok(found.ok_or_else(|| format!("no {name}"))?.0)
}

/// Says whether something has worked.
fn report<T>(what: &str, result: Result<T, Obstacle>) {
    let news = match result {
        Ok(_) => "done".to_owned(),
        Err(obstacle) => obstacle.to_string(),
    };
    // Only the end of a path: the beginning is different on every computer.
    let news = news.rsplit('/').next().unwrap_or_default();
    println!("{what}: {news}");
}

/// What the information window says about the place of a ship.
fn tell(world: &World, ship: Entity) {
    let is_place = |title: &str| ["Orbit", "Over the ground"].contains(&title);
    let sections = about(world, ship).into_iter();
    for section in sections.filter(|section| is_place(section.title)) {
        for (name, value) in section.rows.iter().take(3) {
            println!("    {name}: {value}");
        }
    }
}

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

    // ANCHOR: work
    let ferry = create(world, "Ferry", "ShuttlePB")?;
    tell(world, ferry);
    let moon = named(world, "Moon")?;
    let on_moon = Edit::Stand(moon, [-33.4375, 41.125], 90.0);
    report("To the Moon", edit(world, ferry, on_moon));
    tell(world, ferry);
    report("Half a tank", edit(world, ferry, Edit::Fill(None, 0.5)));
    let station = named(world, "ISS")?;
    let dock = |port| Edit::Dock(0, station, port);
    report("To port 1 of the station", edit(world, ferry, dock(0)));
    report("To port 2 of the station", edit(world, ferry, dock(1)));
    tell(world, ferry);
    // ANCHOR_END: work

    println!("\nWhat does not work:");
    let turn = Edit::Spin(orbiter_core::glam::DVec3::Y);
    let parked = named(world, "GL-01")?;
    report("Turn a parked glider", edit(world, parked, turn));
    report("Dock once more", edit(world, ferry, dock(2)));
    report("Fill a tank that is not there", {
        edit(world, ferry, Edit::Fill(Some(7), 1.0))
    });
    report("Another Ferry", create(world, "ferry", "ShuttlePB"));
    report("A ship of an unknown class", create(world, "UFO", "Saucer"));

    // ANCHOR: save
    let text = save(world)?;
    let lines = text.lines();
    let lines = lines.skip_while(|line| !line.starts_with("Ferry:"));
    let block = lines.take_while(|line| *line != "END");
    // ANCHOR_END: save
    println!("\nIn the scenario:");
    for line in block.chain(["END"]) {
        println!("{line}");
    }

    println!("\nWho can be removed:");
    for name in ["GL-02", "ISS", "GL-01", "SH-01", "Mir", "Luna-OB1", "Ferry"] {
        let ship = named(world, name)?;
        report(name, remove(world, ship));
    }
    Ok(())
}
