//! Where files are: those that the program only reads, and those that it writes.
//!
//! New: the original lives in one folder and writes into it.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

use directories::ProjectDirs;
use orbiter_core::files::Installation;

// ANCHOR: places
/// The folders into which the program writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Places {
    /// The folder with the settings and the keys.
    settings: PathBuf,
    /// The folder with saved flights.
    flights: PathBuf,
}

impl Places {
    /// The variable of the environment that names one folder for everything.
    pub(crate) const HOME: &str = "ORBITER_HOME";

    /// The folders where this computer expects such files. There is no answer if the
    /// user has no home.
    pub(crate) fn of_this_computer() -> Option<Self> {
        if let Some(home) = env::var_os(Self::HOME) {
            return Some(Self::below(home));
        }
        let usual = ProjectDirs::from("", "", "orbiter-rs")?;
        Some(Self {
            settings: usual.config_dir().to_owned(),
            flights: usual.data_dir().to_owned(),
        })
    }

    /// Everything in one folder.
    pub(crate) fn below(home: impl Into<PathBuf>) -> Self {
        let home = home.into();
        Self {
            settings: home.clone(),
            flights: home,
        }
    }

    /// The file with the settings.
    pub(crate) fn settings(&self) -> PathBuf {
        self.settings.join("settings.toml")
    }

    /// The folder in which the pilot's own `keymap.cfg` may be.
    pub(crate) fn keys(&self) -> Installation {
        Installation::new(&self.settings)
    }

    /// The shelf: every folder in here is an add-on.
    pub(crate) fn add_ons(&self) -> PathBuf {
        self.flights.join("Add-ons")
    }

    /// Whatever scripts write goes in here.
    pub(crate) fn scripts(&self) -> PathBuf {
        self.flights.join("Script files")
    }

    /// Saved flights are in a folder `Scenarios` in here, as in the original.
    pub(crate) fn flights(&self) -> &Path {
        &self.flights
    }
}
// ANCHOR_END: places

/// Writes a text file, and its folder if it is missing. The old file stays until the
/// new one is complete, so a full disk costs nobody an older flight or the settings.
pub(crate) fn write(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    // Behind a link, the file itself gets the new text.
    let path = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    let mut draft = path.clone().into_os_string();
    draft.push(".new");
    let result = fs::write(&draft, text).and_then(|()| fs::rename(&draft, &path));
    if result.is_err() {
        // Half a file helps nobody. The first error says what is wrong.
        fs::remove_file(&draft).ok();
    }
    result
}

// ANCHOR: search
/// Where the files of the original could be. Whoever says it on the command line gets
/// nothing else.
pub(crate) fn candidates(
    option: Option<&Path>,
    settings: Option<&Path>,
) -> Vec<PathBuf> {
    if let Some(folder) = option {
        return vec![folder.to_owned()];
    }
    let variable = env::var_os("ORBITER_DATA").map(PathBuf::from);
    let program = env::current_exe().ok();
    let beside = program.and_then(|program| Some(program.parent()?.join("data")));
    let here = env::current_dir().ok().map(|folder| folder.join("data"));
    let settings = settings.map(Path::to_owned);
    let folders = [variable, settings, beside, here];
    let mut folders: Vec<_> = folders.into_iter().flatten().collect();
    // Whoever starts the program in its own folder has the same place twice.
    folders.dedup();
    folders
}

/// Whether the files of the original are in this folder.
pub(crate) fn has_files(folder: &Path) -> bool {
    let folder = Installation::new(folder);
    let mut needed = ["Config/Sol.cfg", "Textures"].into_iter();
    needed.all(|name| folder.find(name).is_ok())
}
// ANCHOR_END: search

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_option_is_the_last_word() {
        let [option, settings] = ["/option", "/settings"].map(Path::new);
        assert_eq!(candidates(Some(option), Some(settings)), [option]);
        let others = candidates(None, Some(settings));
        assert!(others.contains(&settings.to_owned()));
        // Beside the program, and in the folder where somebody started it.
        assert_eq!(
            others.iter().filter(|path| path.ends_with("data")).count(),
            2
        );
    }

    #[test]
    fn a_folder_without_planets_is_no_installation() {
        assert!(!has_files(Path::new(env!("CARGO_MANIFEST_DIR"))));
    }

    #[test]
    fn everything_can_be_in_one_folder() {
        let places = Places::below("/stick");
        assert_eq!(places.settings(), Path::new("/stick/settings.toml"));
        assert_eq!(places.flights(), Path::new("/stick"));
    }
}
