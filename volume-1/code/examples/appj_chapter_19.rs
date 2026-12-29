// harness: run data last-digits=2-3,6-7,17-19
//! Appendix J: answers to the exercises of Chapter 19.

use std::collections::BTreeMap;
use std::path::Path;

use bevy::prelude::*;
use orbiter_core::bodies::find;
use orbiter_core::config::{Config, Line};
use orbiter_core::files::{Installation, TextFile, decode};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::ground::touchdown;
use orbiter_core::scenario::Scenario;
use orbiter_sim::loading::{Loaded, save};
use orbiter_sim::{SimulationPlugin, State, advance};

const PATH: &str = "Scenarios/Delta-glider/Brighton Beach.scn";

fn world(orbiter: &Installation, file: TextFile) -> Result<App> {
    let loaded = Loaded::from_file(orbiter, file)?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 0.0 });
    loaded.spawn(app.world_mut(), 0.0);
    Ok(app)
}

/// Where a ship is.
fn place(app: &mut App, ship: &str) -> DVec3 {
    let mut ships = app.world_mut().query::<(&Name, &State)>();
    let mut ships = ships.iter(app.world());
    ships
        .find(|(name, _)| name.as_str() == ship)
        .map_or(DVec3::NAN, |(_, state)| state.position)
}

fn fly(app: &mut App, seconds: u32) {
    for _ in 0..seconds / 10 {
        advance(app.world_mut(), 10.0);
    }
}

// ANCHOR: round
/// The text with at most `decimals` digits after the point in the lines with this key.
fn rounded(text: &str, key: &str, decimals: usize) -> String {
    let round = |line: &str| {
        let words = line.split_whitespace().skip(1);
        let numbers = words.filter_map(|word| word.parse::<f64>().ok());
        numbers.fold(format!("  {key}"), |line, number| {
            format!("{line} {number:.decimals$}")
        })
    };
    let lines = text.lines().map(|line| {
        let is_it = line.trim_start().starts_with(key);
        if is_it { round(line) } else { line.to_owned() }
    });
    lines.collect::<Vec<_>>().join("\n")
}
// ANCHOR_END: round

// ANCHOR: count
/// Counts the first words of all lines about ships, in a folder and those below it.
fn count(folder: &Path, words: &mut BTreeMap<String, u32>) -> Result<u32> {
    let mut files = 0;
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            files += count(&path, words)?;
        } else if path.extension().is_some_and(|end| end == "scn") {
            files += 1;
            let bytes = std::fs::read(&path)?;
            let text = decode(&bytes);
            let config = Config::parse(&text);
            let lines = config.list("SHIPS").unwrap_or_default();
            let ships = lines.split(|line: &Line| line.is("END"));
            // The first line of a ship is its name.
            for line in ships.flat_map(|ship| ship.iter().skip(1)) {
                let word = line.entry().key.to_ascii_uppercase();
                *words.entry(word).or_default() += 1;
            }
        }
    }
    Ok(files)
}
// ANCHOR_END: count

fn main() -> Result {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(&folder);
    let file = orbiter.read(PATH)?;

    println!("1. A day after saving with the original's digits");
    let mut exact = world(&orbiter, file.clone())?;
    fly(&mut exact, 600);
    let text = save(exact.world_mut())?;
    let few = rounded(&rounded(&text, "RPOS", 3), "RVEL", 4);
    let mut coarse = world(
        &orbiter,
        TextFile {
            text: few,
            ..file.clone()
        },
    )?;
    for app in [&mut exact, &mut coarse] {
        fly(app, 86_400);
    }
    for ship in ["ISS", "Luna-OB1"] {
        let away = (place(&mut exact, ship) - place(&mut coarse, ship)).length();
        println!("{ship:<10}{away:>8.2} m away");
    }

    println!("\n2. A flight of two hours, and the same with a break");
    // ANCHOR: halves
    let mut whole = world(&orbiter, file.clone())?;
    fly(&mut whole, 7200);
    let mut first = world(&orbiter, file.clone())?;
    fly(&mut first, 3600);
    let text = save(first.world_mut())?;
    let mut second = world(
        &orbiter,
        TextFile {
            text,
            ..file.clone()
        },
    )?;
    fly(&mut second, 3600);
    // ANCHOR_END: halves
    let mut difference = |name| place(&mut whole, name) - place(&mut second, name);
    let [earth, station] = ["Earth", "ISS"].map(&mut difference);
    println!(
        "the Earth is {:.5} m away, and so is the ISS:",
        earth.length()
    );
    println!(
        "seen from the Earth, it is {:.7} m away",
        (station - earth).length()
    );

    println!("\n3. What is in the scenarios");
    let mut words = BTreeMap::new();
    let files = count(&Path::new(&folder).join("Scenarios"), &mut words)?;
    let places = [
        "STATUS", "RPOS", "RVEL", "ELEMENTS", "BASE", "POS", "HEADING", "ALT",
        "DOCKINFO", "ATTACHED",
    ];
    let all: u32 = words.values().sum();
    let ours: u32 = places.iter().filter_map(|word| words.get(*word)).sum();
    println!(
        "{all} lines about ships in {files} files, with {} words",
        words.len()
    );
    println!("{ours} of them are about places");

    println!("\n4. Who has the focus?");
    // ANCHOR: focus
    let config = Config::parse(&file.text);
    let focus = config.list("FOCUS").unwrap_or_default();
    let ship = focus
        .iter()
        .map(|line| line.entry())
        .find(|entry| entry.is("Ship"));
    let scenario = Scenario::from_config(&config)?;
    let ship = ship
        .and_then(|entry| scenario.ships.iter().find(|ship| ship.name == entry.value));
    // ANCHOR_END: focus
    println!("{}", ship.map_or("nobody", |ship| &ship.class));

    println!("\n5. A stone falls from a tower at the equator");
    // ANCHOR: tower
    let earth = find("Earth").ok_or("not in the catalogue")?;
    let rate = std::f64::consts::TAU / earth.rotation;
    for height in [100.0, 1000.0, 10_000.0] {
        let top = earth.radius + height;
        let stone = StateVector {
            position: DVec3::X * top,
            velocity: DVec3::Z * (rate * top),
        };
        let fall = touchdown(stone, earth.mu(), earth.radius, 1000.0);
        let (time, end) = fall.ok_or("it does not fall")?;
        // The angle of the stone, minus that of the foot of the tower.
        let angle = end.position.z.atan2(end.position.x) - rate * time;
        let east = angle * earth.radius;
        println!("{height:>7} m: {time:>6.2} s, {east:>7.3} m to the east");
    }
    // ANCHOR_END: tower
    Ok(())
}
