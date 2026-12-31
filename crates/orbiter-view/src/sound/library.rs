//! The recordings: which file belongs to a sound, and what is in it.
//!
//! Port of: Sound/XRSound/src/DefaultSoundGroupPreSteps.cpp
//! Not ported: music in the order of the names

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use kira::Frame;
use kira::sound::static_sound::{StaticSoundData, StaticSoundSettings};
use orbiter_core::dice::Dice;
use orbiter_core::files::Installation;
use orbiter_core::sound::{Book, RATE, Record, Sound, homemade};

// ANCHOR: library
/// Everything that has been read since the start of the program.
#[derive(Default)]
pub(super) struct Library {
    /// Where the sounds of each class are.
    sources: BTreeMap<(String, Sound), Source>,
    shelf: BTreeMap<Source, Slot>,
    /// Whether whoever wants a recording waits for it. Otherwise it is read while the
    /// program goes on.
    pub(super) waits: bool,
}

/// Where a sound comes from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Source {
    File(PathBuf),
    /// One of these, and each time another one.
    OneOf(Vec<PathBuf>),
    Homemade(Sound),
    Nowhere,
}

/// A place on the shelf.
enum Slot {
    /// Somebody is on the way with it.
    Coming(Task<Option<Recorded>>),
    /// There it is, unless it cannot be played.
    There(Option<Recorded>),
}

/// Something that can be played.
#[derive(Clone)]
pub(super) enum Recorded {
    /// All of it is in the memory.
    Short(Box<StaticSoundData>),
    /// It is so long that it is read from the file while it plays.
    Long(PathBuf),
}

/// An answer of the library.
pub(super) enum Answer {
    Here(Recorded),
    /// It will be there soon.
    Later,
    /// This sound is silent.
    Never,
}
// ANCHOR_END: library

impl Library {
    // ANCHOR: take
    /// Asks for the recording of a sound of a ship.
    pub(super) fn take(
        &mut self,
        orbiter: Option<&Installation>,
        (class, book): (&str, &Book),
        sound: Sound,
        dice: &mut Dice,
    ) -> Answer {
        let key = (class.to_owned(), sound);
        let sources = self.sources.entry(key);
        let source = sources.or_insert_with(|| Source::new(orbiter, book, sound));
        let source = match source {
            Source::OneOf(files) => match draw(files, dice) {
                Some(file) => Source::File(file),
                None => return Answer::Never,
            },
            Source::Nowhere => return Answer::Never,
            source => source.clone(),
        };
        let slot = self.shelf.entry(source.clone()).or_insert_with(|| {
            if self.waits {
                return Slot::There(source.read(true));
            }
            let pool = AsyncComputeTaskPool::get();
            Slot::Coming(pool.spawn(async move { source.read(false) }))
        });
        if let Slot::Coming(task) = slot {
            let Some(recorded) = check_ready(task) else {
                return Answer::Later;
            };
            *slot = Slot::There(recorded);
        }
        match slot {
            Slot::There(Some(recorded)) => Answer::Here(recorded.clone()),
            _ => Answer::Never,
        }
    }
    // ANCHOR_END: take
}

/// Any of these files, but not the same one twice in a row: the one that was drawn goes
/// to the end of the list, and nobody draws the last one.
/// C++: `DefaultSoundGroupPreStep::GetRandomSoundFile`.
fn draw(files: &mut Vec<PathBuf>, dice: &mut Dice) -> Option<PathBuf> {
    let choice = files.len().saturating_sub(1).max(1) as u64;
    if files.is_empty() {
        return None;
    }
    let file = files.remove((dice.bits() % choice) as usize);
    files.push(file.clone());
    Some(file)
}

// ANCHOR: source
impl Source {
    /// Looks for the files of a sound.
    /// C++: `DefaultSoundGroupPreStep::LoadWavWithBasename`, `SetFolder`.
    fn new(orbiter: Option<&Installation>, book: &Book, sound: Sound) -> Self {
        /// The endings of files that we can play. C++: `SupportedSoundFileTypes`.
        const ENDINGS: [&str; 4] = ["wav", "ogg", "mp3", "flac"];
        let Some(orbiter) = orbiter.filter(|_| !book.is_empty()) else {
            return Self::Homemade(sound);
        };
        let file = match book.find(sound) {
            None => return Self::Nowhere,
            Some(Record::File(path)) => orbiter.find(&path).ok(),
            Some(Record::Named(folder, name)) => ENDINGS.iter().find_map(|ending| {
                let path = format!("{folder}/{name}.{ending}");
                orbiter.find(&path).ok()
            }),
            Some(Record::Any(folder)) => {
                let names = ENDINGS.iter();
                let names = names.flat_map(|ending| orbiter.names(&folder, ending));
                let paths = names
                    .filter_map(|name| orbiter.find(&format!("{folder}/{name}")).ok());
                return Self::OneOf(paths.collect());
            }
        };
        file.map_or(Self::Homemade(sound), Self::File)
    }

    /// Reads a file, or makes the sound.
    fn read(self, all_of_it: bool) -> Option<Recorded> {
        match self {
            Self::File(path) if !all_of_it && is_long(&path) => {
                Some(Recorded::Long(path))
            }
            Self::File(path) => match StaticSoundData::from_file(&path) {
                Ok(data) => Some(Recorded::Short(data.into())),
                Err(error) => {
                    warn!("{} cannot be played: {error}", path.display());
                    None
                }
            },
            Self::Homemade(sound) => homemade(sound).map(|samples| {
                let frames = samples.into_iter().map(Frame::from_mono);
                let data = StaticSoundData {
                    sample_rate: RATE,
                    frames: frames.collect::<Arc<[_]>>(),
                    settings: StaticSoundSettings::default(),
                    slice: None,
                };
                Recorded::Short(data.into())
            }),
            Self::OneOf(_) | Self::Nowhere => None,
        }
    }
}

/// Whether a file would need too much memory. There, every sample needs eight bytes, and in
/// most of these files two.
fn is_long(path: &Path) -> bool {
    /// In bytes.
    const LONG: u64 = 1_500_000;
    fs::metadata(path).is_ok_and(|about| about.len() > LONG)
}
// ANCHOR_END: source

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_does_not_come_twice_in_a_row() {
        let names = ["a", "b", "c", "d"].map(PathBuf::from);
        let mut files = names.to_vec();
        let mut dice = Dice(5);
        let songs = (0..400).filter_map(|_| draw(&mut files, &mut dice));
        let songs: Vec<_> = songs.collect();
        assert!(songs.windows(2).all(|pair| pair[0] != pair[1]));
        for name in names {
            let count = songs.iter().filter(|song| **song == name).count();
            assert!((60..140).contains(&count), "{} {count}", name.display());
        }
        // Who has only one song hears it again and again.
        let mut one = vec![PathBuf::from("a")];
        assert!((0..3).all(|_| draw(&mut one, &mut dice) == Some("a".into())));
        assert_eq!(draw(&mut vec![], &mut dice), None);
    }

    #[test]
    fn without_recordings_there_are_homemade_sounds() {
        let mut library = Library {
            waits: true,
            ..default()
        };
        let book = Book::default();
        let mut take = |sound| library.take(None, ("", &book), sound, &mut Dice(1));
        let Answer::Here(Recorded::Short(engine)) = take(Sound::MainEngines) else {
            panic!("no engine");
        };
        assert!(engine.duration().as_secs_f64() > 1.0);
        assert!(matches!(take(Sound::Touchdown), Answer::Never), "no voice");
    }

    #[test]
    fn who_wants_silence_gets_it() {
        let text = "[SOUND_FILES]\nMainEngines = none\nHoverEngines = Lost.wav\n";
        let book = Book::default().changed_by(text, "");
        let nowhere = Installation::new("nowhere");
        let source = |sound| Source::new(Some(&nowhere), &book, sound);
        assert_eq!(source(Sound::MainEngines), Source::Nowhere);
        assert_eq!(source(Sound::RetroEngines), Source::Nowhere);
        // A file that is not there is no reason for silence.
        let engine = Sound::HoverEngines;
        assert_eq!(source(engine), Source::Homemade(engine));
    }
}
