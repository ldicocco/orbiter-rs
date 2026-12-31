//! The settings while the program runs, and their file.
//!
//! Port of: Src/Orbiter/Config.cpp

use std::error::Error;
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

use bevy::prelude::*;
use orbiter_core::settings::Settings;

use crate::options::Options;
use crate::places::{self, Places};

// ANCHOR: choices
/// What somebody has chosen: in the file, on the command line, and since then.
#[derive(Resource, Clone, Debug, PartialEq)]
pub(crate) struct Choices {
    /// The settings as they are now.
    pub(crate) now: Settings,
    /// As they were at the start, with the options of the command line.
    start: Settings,
    /// As they are in the file.
    file: Settings,
    /// The file, if we may write it.
    path: Option<PathBuf>,
}

impl Choices {
    /// Reads the file, and changes what the command line says.
    pub(crate) fn read(places: &Places, options: &Options) -> Result<Self, BadFile> {
        let path = options.config.clone().unwrap_or_else(|| places.settings());
        let file = match fs::read_to_string(&path) {
            Ok(text) => {
                let (settings, strange) = Settings::read(&text)
                    .map_err(|error| BadFile::new(&path, &error))?;
                for name in strange {
                    warn!("{}: there is no setting `{name}`", path.display());
                }
                settings
            }
            // Nobody has changed anything yet.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Settings::default()
            }
            Err(error) => return Err(BadFile::new(&path, &error)),
        };
        let mut choices = Self::unwritten(file);
        choices.path = (!options.config_read_only).then_some(path);
        choices.obey(options);
        Ok(choices)
    }

    /// Settings that no file will ever contain.
    pub(crate) fn unwritten(settings: Settings) -> Self {
        Self {
            now: settings.clone(),
            start: settings.clone(),
            file: settings,
            path: None,
        }
    }

    /// Applies the options of the command line.
    pub(crate) fn obey(&mut self, options: &Options) {
        for assignment in &options.settings {
            // The parser has tried it already.
            if let Err(mistake) = self.now.set(assignment) {
                warn!("{assignment}: {mistake}");
            }
        }
        self.start = self.now.clone();
    }

    /// Writes the file if somebody has changed something since the last time. Options
    /// are for one start of the program and do not come into the file.
    /// C++: `Config::Write`.
    pub(crate) fn write(&mut self) -> io::Result<()> {
        let updated = self.file.updated(&self.start, &self.now);
        if updated == self.file {
            return Ok(());
        }
        if let Some(path) = &self.path {
            places::write(path, &updated.changes())?;
        }
        self.file = updated;
        self.start = self.now.clone();
        Ok(())
    }
}
// ANCHOR_END: choices

/// The file with the settings cannot be used. Nobody overwrites it then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BadFile {
    path: PathBuf,
    reason: String,
}

impl BadFile {
    fn new(path: &Path, reason: &impl fmt::Display) -> Self {
        Self {
            path: path.to_owned(),
            reason: reason.to_string(),
        }
    }
}

impl fmt::Display for BadFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.reason.trim_end())
    }
}

impl Error for BadFile {}

#[cfg(test)]
mod tests {
    use std::{env, process};

    use super::*;

    #[test]
    fn options_do_not_come_into_the_file() {
        let home = env::temp_dir().join(format!("orbiter-choices-{}", process::id()));
        let places = Places::below(&home);
        let options = Options {
            settings: vec!["rules.damage=true".to_owned()],
            ..Options::default()
        };
        let read = |options| Choices::read(&places, options).expect("a good file");
        let mut choices = read(&options);
        assert!(choices.now.rules.damage);
        choices.write().expect("nothing to write");
        assert!(!home.exists(), "nobody has changed anything");

        choices.now.view.names = false;
        choices.write().expect("a file");
        let text = fs::read_to_string(places.settings()).expect("the file");
        assert_eq!(text, "[view]\nnames = false\n");
        // The next start without the option.
        let again = read(&Options::default());
        assert!(!again.now.rules.damage && !again.now.view.names);

        // Where the draft should be is a folder. A full disk has the same effect.
        fs::create_dir(home.join("settings.toml.new")).expect("a folder");
        choices.now.view.names = true;
        choices.write().expect_err("nobody can write here");
        let after = fs::read_to_string(places.settings()).expect("the old file");
        assert_eq!(after, text);

        // A file with a mistake is not overwritten.
        fs::write(places.settings(), "[view\n").expect("a file");
        let mistake = Choices::read(&places, &options).unwrap_err().to_string();
        assert!(mistake.contains("settings.toml"), "{mistake}");
        fs::remove_dir_all(home).expect("our own folder");
    }
}
