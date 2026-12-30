//! Which scenarios there are, and what one can know about them without a flight.
//!
//! Port of: Src/Orbiter/TabScenario.cpp

use std::path::PathBuf;

use crate::config::Config;
use crate::description::{self, Paragraph};
use crate::files::{FileError, Installation};
use crate::scenario::Scenario;
use crate::vessel::{Support, support};

// ANCHOR: folder
/// A folder with scenarios.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folder {
    /// Its name.
    pub name: String,
    /// The way to it from the folder in which the search began, with `/` at the end. The
    /// first folder has an empty one.
    pub path: String,
    /// The names of the scenarios in it, without `.scn`, sorted.
    pub scenarios: Vec<String>,
    /// The folders in it, sorted.
    pub folders: Vec<Folder>,
}

impl Folder {
    /// Reads the names of all files, and no file. C++: `ScenarioTab::ScanDirectory`.
    pub fn read(files: &Installation, root: &str) -> Self {
        Self::below(files, root, String::new(), String::new())
    }

    fn below(files: &Installation, root: &str, path: String, name: String) -> Self {
        let here = format!("{root}/{path}");
        let names = files.names(&here, "scn").into_iter();
        let folders = files.folders(&here).into_iter();
        Self {
            scenarios: names
                .filter_map(|name| Some(name.rsplit_once('.')?.0.to_owned()))
                .collect(),
            folders: folders
                .map(|name| {
                    let path = format!("{path}{name}/");
                    Self::below(files, root, path, name)
                })
                .collect(),
            path,
            name,
        }
    }

    /// The scenarios in this folder and in all folders below, each with its way.
    pub fn all(&self) -> Vec<String> {
        let own = self
            .scenarios
            .iter()
            .map(|name| format!("{}{name}", self.path));
        let others = self.folders.iter().flat_map(Self::all);
        own.chain(others).collect()
    }
}
// ANCHOR_END: folder

// ANCHOR: preview
/// What one can know about a scenario without the files of its planets and ships.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preview {
    /// The file.
    pub path: PathBuf,
    /// What it tells about itself.
    pub description: Vec<Paragraph>,
    /// The date at the beginning, in terrestrial time. Without one, a flight begins now.
    pub date: Option<f64>,
    /// The name of the ship in which the pilot sits.
    pub ship: Option<String>,
    /// The ships that cannot do everything here, with their classes.
    pub strangers: Vec<(String, Support)>,
}

impl Preview {
    /// Looks into a file, such as `Scenarios/Space Stations/ISS.scn`. The descriptions
    /// of its ships are in `orbiter`.
    pub fn read(
        files: &Installation,
        path: &str,
        orbiter: &Installation,
    ) -> Result<Self, FileError> {
        let file = files.read(path)?;
        let config = Config::parse(&file.text);
        let scenario = Scenario::from_config(&config);
        let scenario = scenario.map_err(|mistake| file.wrong(mistake))?;
        let first = scenario.ships.first().map(|ship| ship.name.clone());
        let mut classes: Vec<_> =
            scenario.ships.into_iter().map(|ship| ship.class).collect();
        classes.sort();
        classes.dedup();
        let strangers = classes.into_iter().filter_map(|class| {
            let support = support(orbiter, &class);
            (support != Support::Complete).then_some((class, support))
        });
        Ok(Self {
            path: file.path,
            description: description::read(&file.text),
            date: scenario.date,
            ship: scenario.focus.or(first),
            strangers: strangers.collect(),
        })
    }
}
// ANCHOR_END: preview

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn the_original_has_many_scenarios() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let orbiter = Installation::new(data);
        let folder = Folder::read(&orbiter, "Scenarios");
        let all = folder.all();
        assert!(all.len() > 100);
        assert!(all.contains(&"Delta-glider/Docked at ISS".to_owned()));
        let previews = all.iter().map(|path| {
            let path = format!("Scenarios/{path}.scn");
            Preview::read(&orbiter, &path, &orbiter).expect("a scenario")
        });
        let previews: Vec<_> = previews.collect();
        let told = previews.iter().filter(|it| !it.description.is_empty());
        assert!(told.count() > 100);
        let strangers = previews.iter().flat_map(|preview| &preview.strangers);
        let mut names: Vec<_> = strangers.map(|(class, _)| class.as_str()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names, ["Dragonfly", "Quadcopter", "SolarSail"]);
    }
}
