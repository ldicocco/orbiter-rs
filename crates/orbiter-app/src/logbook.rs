//! Which flights somebody can choose, and how they are saved.
//!
//! Port of: Src/Orbiter/Orbiter.cpp, Src/Orbiter/TabScenario.cpp
//! Not ported: the picture of the last moment

use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

use bevy::prelude::*;
use orbiter_core::blocks::describe;
use orbiter_core::catalog::Folder;
use orbiter_core::config::Mistake;
use orbiter_core::files::{FileError, Installation, TextFile};
use orbiter_core::recording::files::FLIGHTS;
use orbiter_sim::Clock;
use orbiter_sim::loading;
use orbiter_view::saving;

use crate::places;

// ANCHOR: choice
/// The folder with scenarios in an installation, and in that of the saved flights.
pub(crate) const SCENARIOS: &str = "Scenarios";

/// The flight that was saved when it ended. C++: `CurrentScenario`.
pub(crate) const LAST: &str = "(Current state)";

/// The folder for flights that were saved with a key.
pub(crate) const QUICKSAVES: &str = "Quicksave";

/// A flight that can begin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    /// The planets of this moment, and no ship.
    OnlyPlanets,
    /// A scenario of the original, such as `Delta-glider/Docked at ISS`.
    Original(String),
    /// A flight that somebody has saved.
    Saved(String),
    /// A file somewhere else.
    File(PathBuf),
}

impl Choice {
    /// What somebody means on the command line.
    pub(crate) fn named(
        name: Option<&str>,
        orbiter: &Installation,
        flights: Option<&Installation>,
    ) -> Self {
        let Some(name) = name else {
            return Self::OnlyPlanets;
        };
        if Path::new(name).is_file() {
            return Self::File(name.into());
        }
        let name = name.strip_suffix(".scn").unwrap_or(name).replace('\\', "/");
        let path = scenario(&name);
        let is_saved = orbiter.find(&path).is_err()
            && flights.is_some_and(|flights| flights.find(&path).is_ok());
        if is_saved {
            Self::Saved(name)
        } else {
            Self::Original(name)
        }
    }

    /// Its name, without the folder.
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::OnlyPlanets => "The planets",
            Self::Original(path) | Self::Saved(path) => {
                path.rsplit('/').next().unwrap_or(path)
            }
            Self::File(path) => path
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or("Flight"),
        }
    }

    /// The folder and the path in it of the file, if there is one.
    pub(crate) fn file(
        &self,
        orbiter: &Installation,
        flights: Option<&Installation>,
    ) -> Option<(Installation, String)> {
        match self {
            Self::OnlyPlanets => None,
            Self::Original(name) => Some((orbiter.clone(), scenario(name))),
            Self::Saved(name) => Some((flights?.clone(), scenario(name))),
            Self::File(path) => {
                let folder = path.parent().unwrap_or(Path::new(""));
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                Some((Installation::new(folder), name.into_owned()))
            }
        }
    }

    /// Reads the file. Without one, the scenario is empty.
    pub(crate) fn read(
        &self,
        orbiter: &Installation,
        flights: Option<&Installation>,
    ) -> Result<TextFile, FileError> {
        match self.file(orbiter, flights) {
            Some((folder, path)) => folder.read(&path),
            None => Ok(TextFile {
                path: "nothing".into(),
                text: String::new(),
            }),
        }
    }
}

fn scenario(name: &str) -> String {
    format!("{SCENARIOS}/{name}.scn")
}
// ANCHOR_END: choice

// ANCHOR: save
/// Saves the world as a scenario. C++: `Orbiter::SaveScenario`.
pub(crate) fn save(
    world: &mut World,
    path: &Path,
    description: &str,
) -> Result<(), SaveError> {
    let text = loading::save(world)?;
    let text = describe(&saving::save(world, &text), description);
    places::write(path, &text)?;
    Ok(())
}

/// Saves the flight when it ends. The next one overwrites it.
pub(crate) fn save_last(world: &mut World, flights: &Path) -> Result<(), SaveError> {
    let path = flights.join(scenario(LAST));
    save(world, &path, "The last flight, as it was when it ended.")
}

// ANCHOR: quicksave
/// Saves the flight in between, and never overwrites anything. The answer is the name
/// of the scenario. C++: `Orbiter::Quicksave`.
pub(crate) fn quicksave(
    world: &mut World,
    flights: &Path,
    name: &str,
) -> Result<String, SaveError> {
    let folder = Folder::read(
        &Installation::new(flights),
        &format!("{SCENARIOS}/{QUICKSAVES}"),
    );
    let name = original_name(name);
    let number = 1 + last_number(&folder.scenarios, name);
    let name = format!("{QUICKSAVES}/{name} {number:04}");
    let seconds = world.resource::<Clock>().now();
    let description = format!("Saved {seconds:.0} seconds after the beginning.");
    save(world, &flights.join(scenario(&name)), &description)?;
    Ok(name)
}

/// The highest number that a flight with this name has in a folder, or 0. On most Macs
/// and on Windows, a file is the same with small and with large letters.
// DIVERGES: the original counts from 1 again after every start, and overwrites older files.
fn last_number(names: &[String], name: &str) -> u32 {
    let name = name.to_lowercase();
    let numbers = names.iter().filter_map(|other| {
        let (first, number) = other.rsplit_once(' ')?;
        number.parse().ok().filter(|_| first.to_lowercase() == name)
    });
    numbers.max().unwrap_or(0)
}
// ANCHOR_END: quicksave

/// The name without the number of an earlier quicksave.
pub(crate) fn original_name(name: &str) -> &str {
    match name.rsplit_once(' ') {
        Some((first, last))
            if last.len() == 4 && last.bytes().all(|b| b.is_ascii_digit()) =>
        {
            first
        }
        _ => name,
    }
}

/// Copies a saved flight, so that nothing overwrites it. The answer is the name of the
/// copy.
/// C++: `ScenarioTab::SaveCurScenarioAs`.
pub(crate) fn keep(saved: &str, flights: &Path, name: &str) -> io::Result<String> {
    check_name(name)?;
    let text = fs::read_to_string(flights.join(scenario(saved)))?;
    let text = describe(&text, &format!("Kept as “{name}”."));
    let path = flights.join(scenario(name));
    let written = File::create_new(&path)?.write_all(text.as_bytes());
    if written.is_err() {
        // Otherwise half a flight would have this name.
        fs::remove_file(path).ok();
    }
    written?;
    // The scenario of a film finds the recording by its own name.
    let recording = saved.rsplit('/').next().unwrap_or(saved);
    let [old, new] = [recording, name].map(|name| flights.join(FLIGHTS).join(name));
    if old.is_dir() && !new.exists() {
        fs::create_dir(&new)?;
        for entry in fs::read_dir(old)? {
            let entry = entry?;
            fs::copy(entry.path(), new.join(entry.file_name()))?;
        }
    }
    Ok(name.to_owned())
}

/// Whether a file can have this name.
pub(crate) fn check_name(name: &str) -> io::Result<()> {
    if name.is_empty() || name.contains(['/', '\\', ':']) || name.starts_with('.') {
        let reason = "a name begins with a letter, and has no `/`, `\\` or `:` in it";
        return Err(io::Error::new(io::ErrorKind::InvalidInput, reason));
    }
    Ok(())
}

/// The file of a saved flight with this name.
pub(crate) fn file_of(flights: &Path, name: &str) -> PathBuf {
    flights.join(scenario(name))
}

/// Saves the flight under a name, also if there is one with this name already.
/// C++: `ScenarioTab::SaveProc`.
pub(crate) fn save_as(
    world: &mut World,
    flights: &Path,
    name: &str,
) -> Result<(), SaveError> {
    check_name(name)?;
    let description = format!("Saved as “{name}”.");
    save(world, &file_of(flights, name), &description)
}

/// Deletes all flights that were saved with the key, and says how many there were.
/// C++: `ScenarioTab::ClearQSFolder`.
pub(crate) fn clear_quicksaves(flights: &Path) -> io::Result<usize> {
    let folder = flights.join(SCENARIOS).join(QUICKSAVES);
    let mut count = 0;
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "scn") {
            fs::remove_file(path)?;
            count += 1;
        }
    }
    Ok(count)
}
// ANCHOR_END: save

/// Why a flight cannot be saved.
#[derive(Debug)]
pub(crate) enum SaveError {
    /// The old text of the scenario does not fit.
    Text(Mistake),
    /// The file cannot be written.
    File(io::Error),
}

impl From<Mistake> for SaveError {
    fn from(mistake: Mistake) -> Self {
        Self::Text(mistake)
    }
}

impl From<io::Error> for SaveError {
    fn from(error: io::Error) -> Self {
        Self::File(error)
    }
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(mistake) => mistake.fmt(f),
            Self::File(error) => error.fmt(f),
        }
    }
}

impl Error for SaveError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_go_on() {
        let names = ["ISS 0001", "ISS 0007", "ISS", "ISS 2 0009", "Moon 0003"];
        let names = names.map(str::to_owned);
        assert_eq!(last_number(&names, "ISS"), 7);
        assert_eq!(last_number(&names, "Moon"), 3);
        assert_eq!(last_number(&names, "Mars"), 0);
        // On some disks this would be the same file.
        assert_eq!(last_number(&names, "iss"), 7);
        // A saved flight that is saved again belongs to the same row.
        assert_eq!(original_name("ISS 0007"), "ISS");
        assert_eq!(original_name("Mission 2"), "Mission 2");
        assert_eq!(original_name("ISS"), "ISS");
    }

    #[test]
    fn a_copy_overwrites_nothing() {
        let home = std::env::temp_dir();
        let home = home.join(format!("orbiter-copies-{}", std::process::id()));
        fs::create_dir_all(home.join(SCENARIOS)).expect("a folder");
        let old = "BEGIN_DESC\nThe last flight.\nEND_DESC\n\nBEGIN_SHIPS\nEND_SHIPS\n";
        fs::write(home.join(scenario(LAST)), old).expect("a file");
        assert_eq!(keep(LAST, &home, "Mine").expect("a copy"), "Mine");
        let text = fs::read_to_string(home.join(scenario("Mine"))).expect("the copy");
        assert!(text.contains("Kept as “Mine”.") && text.contains("BEGIN_SHIPS"));
        assert!(!text.contains("The last flight."), "{text}");
        let mistake = keep(LAST, &home, "Mine").map_err(|error| error.kind());
        assert_eq!(mistake, Err(io::ErrorKind::AlreadyExists));
        let mistake = keep(LAST, &home, "../Mine").map_err(|error| error.kind());
        assert_eq!(mistake, Err(io::ErrorKind::InvalidInput));
        fs::remove_dir_all(home).expect("our own folder");
    }

    #[test]
    fn a_flight_has_the_name_of_its_file() {
        let original = Choice::Original("Delta-glider/Docked at ISS".to_owned());
        assert_eq!(original.name(), "Docked at ISS");
        assert_eq!(Choice::Saved(LAST.to_owned()).name(), LAST);
        assert_eq!(
            Choice::File("/tmp/My flight.scn".into()).name(),
            "My flight"
        );
        let nothing = Installation::new("/nowhere");
        let named = |name| Choice::named(name, &nothing, None);
        assert_eq!(named(None), Choice::OnlyPlanets);
        assert_eq!(
            named(Some("Demo\\Moon.scn")),
            Choice::Original("Demo/Moon".to_owned())
        );
    }
}
