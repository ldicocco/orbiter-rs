// harness: run data timeout=300
//! Answers to the exercises of Volume 4, Chapter 6.

use std::collections::BTreeSet;

use bevy::prelude::*;
use orbiter_core::catalog::Folder;
use orbiter_core::files::Installation;
use orbiter_core::settings::{Physics, Rules, Settings};
use orbiter_core::stick::without_middle;
use orbiter_sim::loading::Loaded;
use orbiter_sim::session::{self, BeginFlight, OfFlight};
use orbiter_sim::{SimulationPlugin, advance};

// ANCHOR: round_zone
/// The way of a stick in two directions, with a round zone in the middle.
fn without_disk([x, y]: [f64; 2], dead_zone: f64) -> [f64; 2] {
    let way = x.hypot(y);
    let effect = without_middle(way, dead_zone);
    [x, y].map(|part| if way > 0.0 { part * effect / way } else { 0.0 })
}
// ANCHOR_END: round_zone

// ANCHOR: culprit
/// The names of all entities that are there after a flight and were not there before it.
fn left_behind(
    world: &mut World,
    flight: impl FnOnce(&mut World) -> Result,
) -> Result<Vec<String>> {
    let all = |world: &mut World| -> BTreeSet<Entity> {
        let mut entities = world.query::<Entity>();
        entities.iter(world).collect()
    };
    let before = all(world);
    flight(world)?;
    let after = all(world);
    let names = after.difference(&before).map(|thing| {
        let name = world.get::<Name>(*thing).map(ToString::to_string);
        name.unwrap_or_else(|| thing.to_string())
    });
    Ok(names.collect())
}
// ANCHOR_END: culprit

// ANCHOR: rotate
/// The files that can go, if only the last few of every flight shall stay.
fn superfluous(names: &[&str], keep: usize) -> Vec<String> {
    let mut numbered: Vec<_> = names
        .iter()
        .filter_map(|name| {
            let (flight, number) = name.rsplit_once(' ')?;
            Some((flight, number.parse::<u32>().ok()?, *name))
        })
        .collect();
    numbered.sort();
    let flights = numbered.chunk_by(|one, other| one.0 == other.0);
    let old = flights.flat_map(|files| &files[..files.len().saturating_sub(keep)]);
    old.map(|(_, _, name)| (*name).to_owned()).collect()
}
// ANCHOR_END: rotate

// ANCHOR: distance
/// How many letters somebody has to change, add or take away to turn one word into the
/// other.
fn distance(one: &str, other: &str) -> usize {
    let other: Vec<char> = other.chars().collect();
    // The distances from the letters so far to every beginning of the other word.
    let mut row: Vec<usize> = (0..=other.len()).collect();
    for (i, letter) in one.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, expected) in other.iter().enumerate() {
            let changed = diagonal + usize::from(letter != *expected);
            diagonal = row[j + 1];
            row[j + 1] = changed.min(row[j] + 1).min(diagonal + 1);
        }
    }
    row.last().copied().unwrap_or_default()
}
// ANCHOR_END: distance

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("1. a zone in the middle of a stick");
    println!(
        "   half of the effect at {:.3} of the way",
        0.25 + 0.5 * 0.75
    );
    println!("        stick         each axis      round zone");
    for stick in [[0.3, 0.3], [0.2, 0.2], [0.9, 0.1], [0.7, 0.7]] {
        let square = stick.map(|way| without_middle(way, 0.25));
        let round = without_disk(stick, 0.25);
        let show = |[x, y]: [f64; 2]| format!("{x:>5.2} {y:>5.2}");
        println!("   {}   {}   {}", show(stick), show(square), show(round));
    }

    println!("\n3. who wins?");
    for (in_file, option, later) in [
        (false, Some(true), None),
        (false, Some(true), Some(false)),
        (true, Some(false), Some(true)),
        (false, None, Some(true)),
    ] {
        let mut file = Settings::default();
        file.rules.damage = in_file;
        let mut before = file.clone();
        before.rules.damage = option.unwrap_or(in_file);
        let mut now = before.clone();
        now.rules.damage = later.unwrap_or(before.rules.damage);
        let after = file.updated(&before, &now).rules.damage;
        println!("   file {in_file}, option {option:?}, then {later:?}: file {after}");
    }

    println!("\n4. what a flight has left behind");
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 0.0 });
    app.add_systems(BeginFlight, |mut commands: Commands| {
        commands.spawn((Name::new("a lamp"), OfFlight));
        commands.spawn(Name::new("a forgotten lamp"));
    });
    let fly = |world: &mut World| {
        let file = orbiter.read("Scenarios/Delta-glider/Docked at ISS.scn")?;
        let (rules, physics) = (Rules::default(), Physics::default());
        let loaded = Loaded::with_rules(&orbiter, file, &rules, &physics)?;
        session::begin(world, loaded, 0.0);
        advance(world, 0.1);
        session::end(world);
        Ok(())
    };
    fly(app.world_mut())?;
    let names = left_behind(app.world_mut(), fly)?;
    println!("   the second time: {}", names.join(", "));

    println!("\n5. which files can go");
    let names = [
        "ISS 0001",
        "ISS 0002",
        "Moon 0004",
        "ISS 0010",
        "ISS 0003",
        "My flight",
    ];
    println!("   {}", superfluous(&names, 2).join(", "));

    println!("\n6. somebody types `dokced at iss`");
    let all = Folder::read(&orbiter, "Scenarios").all();
    let mut found: Vec<_> = all
        .iter()
        .map(|path| {
            let name = path.rsplit('/').next().unwrap_or(path);
            (distance("dokced at iss", &name.to_lowercase()), path)
        })
        .collect();
    found.sort();
    for (distance, path) in found.iter().take(3) {
        println!("   {distance:>2}  {path}");
    }
    Ok(())
}
