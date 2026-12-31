//! Thousands of tiles in one file.
//!
//! Port of: Src/Orbiter/ZTreeMgr.cpp, Src/Orbiter/elevmgr.cpp

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::files::{FileError, FileProblem, Installation};
use crate::tiles::{Layer, Tile};

// ANCHOR: archive
/// A file `<Layer>.tree`: a table of contents, and the tiles, each compressed on its own.
/// C++: `ZTreeMgr`.
#[derive(Debug)]
pub struct Archive {
    /// Only one thread can read at a time.
    file: Mutex<File>,
    nodes: Vec<Node>,
    /// The nodes of the levels 1 to 3, and of the two tiles of level 4.
    roots: [u32; 5],
    /// Where the tiles begin, and how long all of them are, in bytes.
    data: [u64; 2],
}

/// A tile in the table. C++: `TreeNode`.
#[derive(Clone, Copy, Debug)]
struct Node {
    /// Where it begins, counted from the first tile.
    place: u64,
    /// Its size after unpacking. 0 if it only leads to its children.
    size: u32,
    /// The nodes of its children: northwest, northeast, southwest, southeast.
    children: [u32; 4],
}
// ANCHOR_END: archive

/// No such node.
const NONE: u32 = u32::MAX;

/// Numbers of a table, one after the other, the lowest byte first.
struct Fields<'a>(&'a [u8]);

impl Fields<'_> {
    fn u32(&mut self) -> u32 {
        let (number, rest) = self.0.split_first_chunk().unwrap_or((&[0; 4], &[]));
        self.0 = rest;
        u32::from_le_bytes(*number)
    }

    fn u64(&mut self) -> u64 {
        let [low, high] = [self.u32(), self.u32()].map(u64::from);
        low | high << 32
    }
}

impl Archive {
    // ANCHOR: open
    /// The archive of a planet with the tiles of a layer. Many planets have none.
    pub fn open(
        orbiter: &Installation,
        planet: &str,
        layer: Layer,
    ) -> Result<Self, FileError> {
        let path = orbiter.find(&format!("Textures/{planet}/Archive/{layer}.tree"))?;
        Self::read_table(&path).map_err(|error| FileError {
            path,
            problem: FileProblem::Unreadable(error),
        })
    }

    /// Reads the header and the table, and leaves the tiles on the disk.
    /// C++: `ZTreeMgr::OpenArchive`.
    fn read_table(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut header = [0; 48];
        file.read_exact(&mut header)?;
        if !header.starts_with(b"TX\x01\x00") {
            return Err(io::Error::other("this is not an archive of tiles"));
        }
        let mut fields = Fields(&header[4..]);
        let [size, _flags, start] = [fields.u32(), fields.u32(), fields.u32()];
        let length = fields.u64();
        let count = fields.u32();
        let roots = std::array::from_fn(|_| fields.u32());

        file.seek(SeekFrom::Start(size.into()))?;
        let mut table = Vec::new();
        file.by_ref()
            .take(32 * u64::from(count))
            .read_to_end(&mut table)?;
        let node = |bytes: &[u8; 32]| {
            let mut fields = Fields(bytes);
            Node {
                place: fields.u64(),
                size: fields.u32(),
                children: std::array::from_fn(|_| fields.u32()),
            }
        };
        Ok(Self {
            file: Mutex::new(file),
            nodes: table.as_chunks().0.iter().map(node).collect(),
            roots,
            data: [start.into(), length],
        })
    }
    // ANCHOR_END: open

    // ANCHOR: node
    /// The node of a tile. C++: `ZTreeMgr::Idx`.
    fn node(&self, tile: Tile) -> Option<usize> {
        let node = match tile.parent() {
            Some(parent) => {
                let quarter = 2 * (tile.row % 2) + tile.column % 2;
                self.nodes.get(self.node(parent)?)?.children[quarter as usize]
            }
            None if tile.level == 4 => self.roots[3 + tile.column as usize % 2],
            None => *self.roots.get(tile.level.checked_sub(1)? as usize)?,
        };
        (node != NONE).then_some(node as usize)
    }

    /// Whether the archive has something for this tile.
    pub fn has(&self, tile: Tile) -> bool {
        let node = self.node(tile).and_then(|node| self.nodes.get(node));
        node.is_some_and(|node| node.size > 0)
    }
    // ANCHOR_END: node

    // ANCHOR: read
    /// Reads a tile and unpacks it. C++: `ZTreeMgr::ReadData`.
    pub fn read(&self, tile: Tile) -> Option<Vec<u8>> {
        let index = self.node(tile)?;
        let node = self.nodes.get(index).filter(|node| node.size > 0)?;
        let [start, length] = self.data;
        // The next tile begins where this one ends.
        let end = self.nodes.get(index + 1).map_or(length, |next| next.place);
        let mut packed = Vec::new();
        {
            let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
            let place = start.checked_add(node.place)?;
            file.seek(SeekFrom::Start(place)).ok()?;
            let mut tile = file.by_ref().take(end.checked_sub(node.place)?);
            tile.read_to_end(&mut packed).ok()?;
        }
        let size = usize::try_from(node.size).ok()?;
        miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&packed, size).ok()
    }
    // ANCHOR_END: read

    /// The number of tiles on each level, beginning with level 1.
    pub fn census(&self) -> Vec<usize> {
        let [one, two, three, west, east] = self.roots;
        let is_full = |node: &u32| {
            let node = self.nodes.get(*node as usize);
            node.is_some_and(|node| node.size > 0)
        };
        let mut counts: Vec<_> = [one, two, three]
            .iter()
            .map(|node| usize::from(is_full(node)))
            .collect();
        let mut level = vec![west, east];
        while !level.is_empty() {
            counts.push(level.iter().filter(|node| is_full(node)).count());
            let nodes = level
                .iter()
                .filter_map(|&node| self.nodes.get(node as usize));
            level = nodes
                .flat_map(|node| node.children)
                .filter(|&child| child != NONE)
                .collect();
        }
        counts
    }
}

// ANCHOR: source
/// The tiles of a layer: single files, and an archive.
#[derive(Debug, Default)]
pub struct TileSource {
    archive: Option<Archive>,
    /// Where single files can be: first in the add-ons, then in the installation.
    folders: Vec<PathBuf>,
    /// The extension of these files.
    extension: &'static str,
    files: BTreeSet<Tile>,
}

impl TileSource {
    /// Looks what there is for a planet.
    pub fn open(orbiter: &Installation, planet: &str, layer: Layer) -> Self {
        let folder = format!("Textures/{planet}/{layer}");
        let names = |path: &str, extension| {
            let names = orbiter.names(&format!("{folder}/{path}"), extension);
            names
                .into_iter()
                .filter_map(|name| name.split('.').next()?.parse::<u32>().ok())
        };
        let mut files = BTreeSet::new();
        for level in 4..=22 {
            for row in orbiter.folders(&format!("{folder}/{level:02}")) {
                let columns = names(&format!("{level:02}/{row}"), layer.extension());
                let Ok(row) = row.parse() else { continue };
                files.extend(columns.map(|column| Tile { level, row, column }));
            }
        }
        Self {
            archive: Archive::open(orbiter, planet, layer).ok(),
            folders: orbiter.all(&folder).collect(),
            extension: layer.extension(),
            files,
        }
    }

    /// Whether there is nothing at all.
    pub fn is_empty(&self) -> bool {
        self.archive.is_none() && self.files.is_empty()
    }

    /// Whether there is something for this tile.
    pub fn has(&self, tile: Tile) -> bool {
        self.files.contains(&tile)
            || self
                .archive
                .as_ref()
                .is_some_and(|archive| archive.has(tile))
    }

    /// The file of a tile. Single files come first, so that people can replace a part
    /// of an archive.
    pub fn read(&self, tile: Tile) -> Option<Vec<u8>> {
        let file = self.files.contains(&tile).then(|| {
            let path = format!("{}.{}", tile.path(), self.extension);
            let mut folders = self.folders.iter();
            folders.find_map(|folder| fs::read(folder.join(&path)).ok())
        });
        let archived = || self.archive.as_ref()?.read(tile);
        file.flatten().or_else(archived)
    }
}
// ANCHOR_END: source

#[cfg(test)]
mod tests {
    use miniz_oxide::deflate::compress_to_vec_zlib;

    use super::*;

    /// A small archive: the western half of a planet with one child, and nothing in the
    /// east.
    fn write(path: &Path) {
        let texts: [&[u8]; 2] = [b"the west", b"its southeastern quarter"];
        let packed = texts.map(|text| compress_to_vec_zlib(text, 6));
        let mut bytes = b"TX\x01\x00".to_vec();
        let number = |number: usize| u32::try_from(number).unwrap().to_le_bytes();
        let length = packed[0].len() + packed[1].len();
        for field in [48, 1, 48 + 2 * 32, length, 0, 2] {
            bytes.extend(number(field));
        }
        for root in [NONE, NONE, NONE, 0, NONE] {
            bytes.extend(root.to_le_bytes());
        }
        for (place, text, children) in [
            (0, texts[0], [NONE, NONE, NONE, 1]),
            (packed[0].len(), texts[1], [NONE; 4]),
        ] {
            bytes.extend(number(place));
            bytes.extend(number(0));
            bytes.extend(number(text.len()));
            bytes.extend(children.into_iter().flat_map(u32::to_le_bytes));
            bytes.extend(number(0));
        }
        bytes.extend(packed.concat());
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn single_files_can_be_in_several_folders() {
        let place = std::env::temp_dir().join(format!("tiles-{}", std::process::id()));
        for (path, text) in [
            ("root/Textures/Mars/Surf/05/000001/000002.dds", "old"),
            ("root/Textures/Mars/Surf/05/000001/000003.dds", "far"),
            ("add-on/Textures/Mars/Surf/05/000001/000002.dds", "new"),
        ] {
            let path = place.join(path);
            fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
            fs::write(path, text).expect("a file");
        }
        let orbiter =
            Installation::new(place.join("root")).with_add_ons([place.join("add-on")]);
        let tiles = TileSource::open(&orbiter, "Mars", Layer::Surf);
        let read = |column| {
            let tile = Tile {
                level: 5,
                row: 1,
                column,
            };
            tiles.has(tile).then(|| tiles.read(tile))
        };
        let read = [2, 3, 4].map(read);
        fs::remove_dir_all(place).expect("our own folder");
        assert_eq!(
            read,
            [
                Some(Some(b"new".to_vec())),
                Some(Some(b"far".to_vec())),
                None
            ]
        );
    }

    #[test]
    fn a_tile_comes_back() {
        let path = std::env::temp_dir().join("orbiter-rs-test.tree");
        write(&path);
        let archive = Archive::read_table(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let west = Tile {
            level: 4,
            row: 0,
            column: 0,
        };
        assert_eq!(archive.read(west).unwrap(), b"the west");
        let [_, _, southwest, southeast] = west.children();
        assert_eq!(
            archive.read(southeast).unwrap(),
            b"its southeastern quarter"
        );
        assert!(archive.has(southeast) && !archive.has(southwest));
        assert!(archive.read(southeast.children()[0]).is_none());
        assert_eq!(archive.census(), [0, 0, 0, 1, 1]);
    }
}
