//! An installation of Orbiter on a disk: finding files as Windows does, and reading them.
//!
//! Port of: Src/Orbiter/Config.cpp
//! Not ported: the settings that move the folders elsewhere

use std::borrow::Cow;
use std::path::{Component, Path, PathBuf};
use std::{fmt, fs, io, iter};

use crate::blueprint::Flaw;
use crate::config::Mistake;
use crate::ships::Modules;
use crate::spk::SpkError;

// ANCHOR: installation
/// The folder that contains `Config`, `Scenarios` and the others, and the folders of
/// add-ons, which look the same.
#[derive(Clone, Debug)]
pub struct Installation {
    root: PathBuf,
    /// What is in the first of them hides a file with the same path in all others.
    add_ons: Vec<PathBuf>,
    /// Programs that describe ships.
    modules: Modules,
}

impl Installation {
    /// An installation in this folder.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            add_ons: Vec::new(),
            modules: Modules::default(),
        }
    }

    /// Finds a file by its path below the folder, such as `Config\Earth.cfg`. Upper and
    /// lower case do not matter, and both kinds of slashes separate folders.
    pub fn find(&self, path: &str) -> Result<PathBuf, FileError> {
        self.all(path).next().ok_or_else(|| FileError {
            path: self.root.join(path),
            problem: FileProblem::Missing,
        })
    }

    /// All files or folders with a path below one of the folders. The one that counts is
    /// the first.
    pub(crate) fn all(&self, path: &str) -> impl Iterator<Item = PathBuf> {
        let roots = self.add_ons.iter().chain([&self.root]);
        roots.flat_map(move |root| below(root.clone(), path))
    }

    /// The names of the files in a folder that end with `.extension`, sorted. A folder
    /// that does not exist has none.
    pub fn names(&self, folder: &str, extension: &str) -> Vec<String> {
        self.entries(folder, |name, _| {
            name.rsplit_once('.')
                .is_some_and(|(_, end)| end.eq_ignore_ascii_case(extension))
        })
    }

    /// The names of the folders in a folder, sorted.
    pub fn folders(&self, folder: &str) -> Vec<String> {
        self.entries(folder, |_, path| path.is_dir())
    }

    /// The names of everything in a folder that the caller wants, sorted.
    fn entries(
        &self,
        folder: &str,
        is_wanted: impl Fn(&str, &Path) -> bool,
    ) -> Vec<String> {
        let entries = self
            .all(folder)
            .filter_map(|path| fs::read_dir(path).ok())
            .flatten()
            .flatten();
        let mut names: Vec<_> = entries
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                is_wanted(&name, &entry.path()).then_some(name)
            })
            .collect();
        names.sort();
        names.dedup();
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

/// Everything with this path below a folder, the most exact one first.
fn below(folder: PathBuf, path: &str) -> Box<dyn Iterator<Item = PathBuf> + '_> {
    const SLASHES: [char; 2] = ['/', '\\'];
    let path = path.trim_start_matches(SLASHES);
    let (name, rest) = path.split_once(SLASHES).unwrap_or((path, ""));
    if name.is_empty() {
        return Box::new(iter::once(folder));
    }
    Box::new(spellings(folder, name).flat_map(|inside| below(inside, rest)))
}

/// The files and folders with this name in `folder`: first the one that is written in the
/// same way, then all others. No name leads out of the folder.
fn spellings(folder: PathBuf, name: &str) -> impl Iterator<Item = PathBuf> {
    // `..` is not the only way out. On Windows `C:` is one, too.
    let mut parts = Path::new(name).components();
    let is_inside = matches!(parts.next(), Some(Component::Normal(_)));
    let is_inside = is_inside && parts.next().is_none();
    let exact = Some(folder.join(name)).filter(|path| is_inside && path.exists());
    let found = exact.clone();
    let others = iter::once_with(move || {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        let mut same: Vec<_> = entries
            .filter(|entry| entry.file_name().eq_ignore_ascii_case(name))
            .map(|entry| entry.path())
            .collect();
        // The order of a folder is not the same on all disks.
        same.sort();
        match found {
            // This disk makes no difference between the two ways to write it.
            Some(exact) if !same.contains(&exact) => Vec::new(),
            Some(exact) => same.into_iter().filter(|path| *path != exact).collect(),
            None => same,
        }
    });
    exact.into_iter().chain(others.flatten())
}
// ANCHOR_END: installation

// ANCHOR: add_ons
impl Installation {
    /// The same with folders of add-ons. The first one wins over all others.
    #[must_use]
    pub fn with_add_ons(mut self, folders: impl IntoIterator<Item = PathBuf>) -> Self {
        self.add_ons.extend(folders);
        self
    }

    /// The same with programs that describe ships.
    #[must_use]
    pub fn with_modules(mut self, modules: Modules) -> Self {
        self.modules = modules;
        self
    }

    /// The programs that describe ships.
    pub fn modules(&self) -> &Modules {
        &self.modules
    }
}

/// All add-ons on a shelf, in the order of the alphabet. An add-on is a folder with at
/// least one of the folders that an installation has.
pub fn shelf(folder: &Path) -> Vec<PathBuf> {
    let is_add_on = |path: &PathBuf| {
        let known = ["Config", "Meshes", "Textures", "Scenarios"];
        let mut inside = known.iter().flat_map(|name| spellings(path.clone(), name));
        inside.any(|path| path.is_dir())
    };
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let paths = entries.map(|entry| entry.path());
    let mut add_ons: Vec<_> = paths.filter(is_add_on).collect();
    add_ons.sort();
    add_ons
}
// ANCHOR_END: add_ons

// ANCHOR: decode
/// The text of a file. New files are in UTF-8, old ones in the code page 1252 of Windows.
pub fn decode(bytes: &[u8]) -> Cow<'_, str> {
    /// What Windows has where Latin-1 has control characters. Five places are empty.
    const WINDOWS: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}',
        'Ž', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›',
        'œ', '\u{9d}', 'ž', 'Ÿ',
    ];
    // Some editors put an invisible mark in front of UTF-8.
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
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

    /// The same for a ship file.
    pub fn flawed(&self, flaw: Flaw) -> FileError {
        FileError {
            path: self.path.clone(),
            problem: FileProblem::NotAShip(flaw),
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

impl FileError {
    /// Whether there is no such file. Some files are allowed to be missing.
    pub fn is_missing(&self) -> bool {
        matches!(self.problem, FileProblem::Missing)
    }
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
    /// It is a ship file, and something in it makes no sense.
    NotAShip(Flaw),
    /// Something that must be there is not.
    Without(&'static str),
    /// It is not a picture of a kind that we know.
    NotAPicture,
    /// It has no paths of planets and moons, or it is damaged.
    NotAKernel(SpkError),
    /// It asks for a path that no kernel has.
    WithoutPath,
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.path.display())?;
        match &self.problem {
            FileProblem::Missing => f.write_str("not found"),
            FileProblem::Unreadable(error) => error.fmt(f),
            FileProblem::Wrong(mistake) => mistake.fmt(f),
            FileProblem::NotAShip(flaw) => flaw.fmt(f),
            FileProblem::Without(key) => write!(f, "there is no `{key}`"),
            FileProblem::NotAPicture => f.write_str("not a picture that can be read"),
            FileProblem::NotAKernel(problem) => problem.fmt(f),
            FileProblem::WithoutPath => f.write_str("no kernel knows this body"),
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

    // ANCHOR: test_add_ons
    #[test]
    fn an_add_on_hides_files_and_brings_new_ones() {
        let shelf = std::env::temp_dir().join(format!("shelf-{}", std::process::id()));
        for (path, text) in [
            ("root/Config/Sol.cfg", "the Sun"),
            ("root/Config/Mars.cfg", "the old Mars"),
            ("shelf/B/Config/Mars.cfg", "Mars from B"),
            // On some disks this is another folder than the one above.
            ("shelf/B/config/Vesta.cfg", "a small one"),
            ("shelf/A/Config/Mars.cfg", "Mars from A"),
            ("shelf/notes/readme.txt", "no add-on"),
        ] {
            let path = shelf.join(path);
            fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
            fs::write(path, text).expect("a file");
        }
        let root = shelf.join("root");
        let add_ons = super::shelf(&shelf.join("shelf"));
        assert_eq!(
            add_ons,
            ["A", "B"].map(|name| shelf.join("shelf").join(name))
        );
        let orbiter = Installation::new(&root).with_add_ons(add_ons);
        let text = |path| orbiter.read(path).map(|file| file.text).ok();
        assert_eq!(text("Config/Mars.cfg").as_deref(), Some("Mars from A"));
        assert_eq!(text("Config/Vesta.cfg").as_deref(), Some("a small one"));
        assert_eq!(text("Config/Sol.cfg").as_deref(), Some("the Sun"));
        let names = orbiter.names("Config", "cfg");
        assert_eq!(names, ["Mars.cfg", "Sol.cfg", "Vesta.cfg"]);
        let missing = orbiter.find("Config/Venus.cfg").unwrap_err();
        assert!(missing.path.starts_with(&root));
        // Without a shelf there is just nothing on it.
        assert!(super::shelf(&shelf.join("nowhere")).is_empty());
        fs::remove_dir_all(shelf).expect("our own folder");
    }
    // ANCHOR_END: test_add_ons

    #[test]
    fn nothing_leads_out() {
        for path in [
            "src/../src/files.rs",
            "src/./files.rs",
            "../orbiter-core",
            "C:/Windows",
            "nowhere.cfg",
        ] {
            let error = here().find(path).unwrap_err();
            assert!(matches!(error.problem, FileProblem::Missing), "{error}");
        }
    }

    #[test]
    fn old_letters_are_readable() {
        assert_eq!(decode(b"Peenem\xfcnde \x96 V\x80"), "Peenemünde – V€");
        assert_eq!(decode("Peenemünde".as_bytes()), "Peenemünde");
        assert_eq!(decode("\u{feff}Peenemünde".as_bytes()), "Peenemünde");
    }
}
