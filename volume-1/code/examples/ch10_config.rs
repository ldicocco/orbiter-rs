// harness: run data
//! Chapter 10: every text file of an installation of Orbiter, and what they say.

use std::path::{Path, PathBuf};

use orbiter_core::config::Config;
use orbiter_core::files::{FileError, Installation};
use orbiter_core::scenario::{Relative, Scenario, Whereabouts};
use orbiter_core::system::System;

/// All files below a folder with this extension, in alphabetical order.
fn files(folder: &Path, extension: &str) -> std::io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(files(&path, extension)?);
        } else if path
            .extension()
            .is_some_and(|other| other.eq_ignore_ascii_case(extension))
        {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// Counts what is special about the files of one kind.
fn survey(root: &Path, folder: &str, extension: &str) -> std::io::Result<()> {
    let ends_with_space =
        |line: &str| line.trim_end_matches('\r').ends_with([' ', '\t']);
    let paths = files(&root.join(folder), extension)?;
    let mut lines = 0;
    let [mut foreign, mut cut, mut untidy] = [0; 3];
    for path in &paths {
        let bytes = std::fs::read(path)?;
        let text = orbiter_core::files::decode(&bytes);
        lines += text.lines().count();
        foreign += u32::from(!bytes.is_ascii());
        cut += u32::from(text.lines().any(|line| line.trim() == "END_PARSE"));
        untidy += u32::from(text.lines().any(ends_with_space));
    }
    println!("{} files .{extension} with {lines} lines", paths.len());
    println!("  {foreign:>3} with letters that are not ASCII");
    println!("  {cut:>3} with END_PARSE");
    println!("  {untidy:>3} with invisible spaces at the end of a line");
    Ok(())
}

// ANCHOR: tree
/// Prints a body and everything that goes around it.
fn print_tree(system: &System, index: usize, depth: usize) {
    let body = &system.bodies[index];
    let source = match (&body.orbit.theory, &body.orbit.elements) {
        (Some(theory), _) => theory.as_str(),
        (None, Some(_)) => "six numbers",
        (None, None) => "nothing",
    };
    let name = format!("{:indent$}{}", "", body.name, indent = 2 * depth);
    println!(
        "{name:<14}{:>10.3e} kg {:>9.1} km  {source}",
        body.mass,
        body.radius / 1e3
    );
    for (child, body) in system.bodies.iter().enumerate() {
        if body.parent == Some(index) {
            print_tree(system, child, depth + 1);
        }
    }
}
// ANCHOR_END: tree

// ANCHOR: ships
/// Prints the ships of a flight.
fn print_ships(orbiter: &Installation, path: &str) -> Result<(), FileError> {
    let file = orbiter.read(path)?;
    let scenario = Scenario::from_config(&Config::parse(&file.text))
        .map_err(|mistake| file.wrong(mistake))?;
    match scenario.date {
        Some(date) => println!("{path}, MJD {date:.4}"),
        None => println!("{path}, now"),
    }
    for ship in &scenario.ships {
        let place = match &ship.place {
            Whereabouts::Unknown => "somewhere".to_owned(),
            Whereabouts::Landed { body, .. } => format!("on the ground, {body}"),
            Whereabouts::Orbiting { body, relative } => match relative {
                None => format!("docked, {body}"),
                Some(Relative::State(state)) => format!(
                    "{:.0} km from the center, {body}",
                    state.position.length() / 1e3
                ),
                Some(Relative::Orbit(orbit)) => format!(
                    "semi-major axis {:.0} km, {body}",
                    orbit.elements.semi_major_axis / 1e3
                ),
            },
        };
        println!("  {:<10}{:<18}{place}", ship.name, ship.class);
    }
    Ok(())
}
// ANCHOR_END: ships

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ANCHOR: open
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(&folder);
    // ANCHOR_END: open

    survey(Path::new(&folder), "Config", "cfg")?;
    survey(Path::new(&folder), "Scenarios", "scn")?;

    println!();
    let system = System::read(&orbiter, "Sol")?;
    print_tree(&system, 0, 0);

    println!();
    print_ships(&orbiter, r"scenarios\demo\TODAY.scn")?;
    print_ships(&orbiter, "Scenarios/Demo/Docked at ISS.scn")?;

    println!();
    let broken = "Name = Terra\nSize = 6371 km\nMass = heavy ; how much?\n";
    let config = Config::parse(broken);
    println!("{:?}", config.number("Size"));
    match config.number("Mass") {
        Ok(mass) => println!("{mass:?}"),
        Err(mistake) => println!("{mistake}"),
    }
    if let Err(error) = orbiter.read("Config/Terra.cfg") {
        println!("{:?}", error.problem);
    }
    Ok(())
}
