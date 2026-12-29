//! An installation of Orbiter on a disk: finding files as Windows does, and reading them.
//!
//! Port of: Src/Orbiter/Config.cpp
//! Not ported: the settings that move the folders elsewhere

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

use crate::config::Mistake;

// ANCHOR: installation
/// The folder that contains `Config`, `Scenarios` and the others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installation {
    root: PathBuf,
}

impl Installation {
    /// An installation in this folder.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Finds a file by its path below the folder, such as `Config\Earth.cfg`. Upper and
    /// lower case do not matter, and both kinds of slashes separate folders.
    pub fn find(&self, path: &str) -> Result<PathBuf, FileError> {
        path.split(['/', '\\'])
            .filter(|name| !name.is_empty())
            .try_fold(self.root.clone(), |folder, name| entry(&folder, name))
            .ok_or_else(|| FileError {
                path: self.root.join(path),
                problem: FileProblem::Missing,
            })
    }

    /// The names of the files in a folder that end with `.extension`, sorted. A folder
    /// that does not exist has none.
    pub fn names(&self, folder: &str, extension: &str) -> Vec<String> {
        let entries = self.find(folder).and_then(|path| {
            fs::read_dir(&path).map_err(|error| FileError {
                path,
                problem: FileProblem::Unreadable(error),
            })
        });
        let mut names: Vec<_> = entries
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| {
                name.rsplit_once('.')
                    .is_some_and(|(_, end)| end.eq_ignore_ascii_case(extension))
            })
            .collect();
        names.sort();
        names
    }

    /// The names of the folders in a folder, sorted.
    pub fn folders(&self, folder: &str) -> Vec<String> {
        let entries = self
            .find(folder)
            .ok()
            .and_then(|path| fs::read_dir(path).ok());
        let folders = entries.into_iter().flatten().flatten();
        let mut names: Vec<_> = folders
            .filter(|entry| entry.path().is_dir())
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        names.sort();
        names
    }

    /// Reads a text file.
    pub fn read(&self, path: &str) -> Result<TextFile, FileError> {
        let (path, bytes) = self.read_bytes(path)?;
        let text = decode(&bytes).into_owned();
        Ok(TextFile { path, text })
    }

    /// Reads any file, and says where it was.
    pub fn read_bytes(&self, path: &str) -> Result<(PathBuf, Vec<u8>), FileError> {
        let path = self.find(path)?;
        match fs::read(&path) {
            Ok(bytes) => Ok((path, bytes)),
            Err(error) => Err(FileError {
                path,
                problem: FileProblem::Unreadable(error),
            }),
        }
    }
}

/// The file or folder with this name in `folder`. No name leads out of it.
fn entry(folder: &Path, name: &str) -> Option<PathBuf> {
    if name == ".." || name == "." {
        return None;
    }
    let exact = folder.join(name);
    if exact.exists() {
        return Some(exact);
    }
    let mut same: Vec<_> = fs::read_dir(folder)
        .ok()?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            path.file_name()
                .is_some_and(|other| other.eq_ignore_ascii_case(name))
        })
        .collect();
    // The order of a folder is not the same on all disks.
    same.sort();
    same.into_iter().next()
}
// ANCHOR_END: installation

// ANCHOR: decode
/// The text of a file. New files are in UTF-8, old ones in the code page 1252 of Windows.
pub fn decode(bytes: &[u8]) -> Cow<'_, str> {
    /// What Windows has where Latin-1 has control characters. Five places are empty.
    const WINDOWS: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}',
        'Ž', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›',
        'œ', '\u{9d}', 'ž', 'Ÿ',
    ];
    str::from_utf8(bytes).map_or_else(
        |_| {
            let letters = bytes.iter().map(|&byte| match byte {
                0x80..=0x9f => WINDOWS[usize::from(byte - 0x80)],
                _ => char::from(byte),
            });
            Cow::Owned(letters.collect())
        },
        Cow::Borrowed,
    )
}
// ANCHOR_END: decode

/// A text and where it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextFile {
    /// The place on the disk.
    pub path: PathBuf,
    /// The contents.
    pub text: String,
}

// ANCHOR: error
impl TextFile {
    /// Adds the name of the file to a mistake in it.
    pub fn wrong(&self, mistake: Mistake) -> FileError {
        FileError {
            path: self.path.clone(),
            problem: FileProblem::Wrong(mistake),
        }
    }
}

/// A file that cannot be used.
#[derive(Debug)]
pub struct FileError {
    /// The file.
    pub path: PathBuf,
    /// The reason.
    pub problem: FileProblem,
}

/// Why a file cannot be used.
#[derive(Debug)]
#[non_exhaustive]
pub enum FileProblem {
    /// It is not there.
    Missing,
    /// The system does not let us read it.
    Unreadable(io::Error),
    /// A value in it makes no sense.
    Wrong(Mistake),
    /// Something that must be there is not.
    Without(&'static str),
    /// It is not a picture of a kind that we know.
    NotAPicture,
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.path.display())?;
        match &self.problem {
            FileProblem::Missing => f.write_str("not found"),
            FileProblem::Unreadable(error) => error.fmt(f),
            FileProblem::Wrong(mistake) => mistake.fmt(f),
            FileProblem::Without(key) => write!(f, "there is no `{key}`"),
            FileProblem::NotAPicture => f.write_str("not a picture that can be read"),
        }
    }
}

impl std::error::Error for FileError {}
// ANCHOR_END: error

#[cfg(test)]
mod tests {
    use super::*;

    /// The sources of this crate, as a folder that surely exists.
    fn here() -> Installation {
        Installation::new(env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn case_and_slashes_do_not_matter() {
        let path = here().find(r"SRC\Files.RS").expect("this file");
        assert!(path.ends_with("files.rs") || path.ends_with("Files.RS"));
        assert!(
            here()
                .read("src/files.rs")
                .unwrap()
                .text
                .contains("fn here")
        );
    }

    #[test]
    fn the_names_of_a_folder_are_sorted() {
        let names = here().names("SRC", "RS");
        assert!(names.is_sorted() && names.iter().any(|name| name == "files.rs"));
        assert!(here().names("nowhere", "rs").is_empty());
    }

    #[test]
    fn nothing_leads_out() {
        for path in ["src/../src/files.rs", "../orbiter-core", "nowhere.cfg"] {
            let error = here().find(path).unwrap_err();
            assert!(matches!(error.problem, FileProblem::Missing), "{error}");
        }
    }

    #[test]
    fn old_letters_are_readable() {
        assert_eq!(decode(b"Peenem\xfcnde \x96 V\x80"), "Peenemünde – V€");
        assert_eq!(decode("Peenemünde".as_bytes()), "Peenemünde");
    }
}
