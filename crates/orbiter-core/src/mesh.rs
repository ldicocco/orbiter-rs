//! The shapes of ships and buildings: the text files in the folder `Meshes`.
//!
//! Port of: Src/Orbiter/Mesh.cpp
//! Not ported: everything that prepares a mesh for Direct3D
//!
//! Places are in meters in the axes of the ship, which are left-handed: x to the right,
//! y up, z forward. The renderer gets them through `orbiter_view::frame`, like
//! everything else.

use std::fmt::{self, Display};

use glam::{DVec2, DVec3};

use crate::config::{Item, Line, Mistake, Problem};
use crate::files::{FileError, Installation};
use crate::pictures::Picture;

// ANCHOR: model
/// A shape made of triangles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    /// The parts of the shape. A program refers to them by their number.
    pub groups: Vec<MeshGroup>,
    /// What the surfaces are made of.
    pub materials: Vec<Paint>,
    /// The names of the pictures, below the folder `Textures`.
    pub textures: Vec<Option<String>>,
}

/// Triangles that have the same material and the same picture, and that move together.
/// C++: `GroupSpec`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshGroup {
    /// Its name.
    pub label: Option<String>,
    /// Its material, as an index.
    pub material: Option<usize>,
    /// Its picture, as an index.
    pub texture: Option<usize>,
    /// Bits with a meaning for the renderer or for a program. C++: `UsrFlag`.
    pub flags: u32,
    /// The corners.
    pub corners: Vec<Corner>,
    /// Three corners each, clockwise when their front is seen.
    pub triangles: Vec<[u16; 3]>,
}

/// A corner. C++: `NTVERTEX`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Corner {
    /// Where it is, in meters.
    pub place: DVec3,
    /// The direction away from the surface, with the length 1.
    pub normal: DVec3,
    /// Its place on the picture: to the right and down, with 1 for the whole picture.
    pub picture: DVec2,
}

/// A material of the 1990s. Colors are red, green, blue and opacity. C++: `D3DMATERIAL7`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paint {
    /// Its name.
    pub name: String,
    /// The color in the light of a lamp.
    pub diffuse: [f64; 4],
    /// The color in the light that comes from everywhere.
    pub ambient: [f64; 4],
    /// The color of the bright spot in which we see the lamp.
    pub specular: [f64; 4],
    /// How small that spot is. With 0 there is none. C++: `power`.
    pub sharpness: f64,
    /// The light that it sends out itself.
    pub emissive: [f64; 4],
}
// ANCHOR_END: model

// ANCHOR: roughness
impl Paint {
    /// How rough the surface is, from 0 for a mirror to 1, as modern renderers measure it.
    ///
    /// Both numbers describe how far the tiny mirrors of a surface are tilted: once as an
    /// exponent, and once as a width. The spots are similar, but not the same: a modern one
    /// is sharper in the middle and fades out more slowly.
    pub fn roughness(&self) -> f64 {
        (2.0 / (self.sharpness + 2.0)).powf(0.25)
    }
}
// ANCHOR_END: roughness

// ANCHOR: lines
/// The lines of a file, one after the other.
struct Lines<'a, I> {
    rest: I,
    last: Line<'a>,
}

impl<'a, I: Iterator<Item = Line<'a>>> Lines<'a, I> {
    /// The next line, or the mistake that there is none.
    fn next(&mut self) -> Result<Line<'a>, Mistake> {
        self.last = self.rest.next().ok_or_else(|| Mistake {
            line: self.last.number,
            text: self.last.text.to_owned(),
            problem: Problem::End,
        })?;
        Ok(self.last)
    }

    /// Skips lines until one begins with this word. What follows the word is the value.
    fn find(&mut self, word: &str) -> Result<Item<'a>, Mistake> {
        loop {
            let item = keyword(self.next()?);
            if item.is(word) {
                return Ok(item);
            }
        }
    }

    /// A line of four numbers or more.
    fn color(&mut self) -> Result<([f64; 4], Option<f64>), Mistake> {
        let line = whole(self.next()?);
        Ok((line.numbers()?, line.all_numbers().nth(4)))
    }
}

/// A line as a word and its value. One mesh of the original begins with `GROUPS1`: the word
/// ends where its letters end.
fn keyword(line: Line) -> Item {
    let letters = line.text.find(|c: char| !c.is_ascii_alphabetic());
    let (key, value) = line.text.split_at(letters.unwrap_or(line.text.len()));
    Item {
        line,
        key,
        value: value.trim_start(),
    }
}

/// A line in which every word belongs to the value.
fn whole(line: Line) -> Item {
    Item {
        line,
        key: "",
        value: line.text,
    }
}
// ANCHOR_END: lines

// ANCHOR: texture
impl Installation {
    /// Reads a picture that belongs on a mesh. The folder `Textures2` has larger
    /// versions of some of them.
    pub fn texture(&self, name: &str) -> Result<Option<Picture>, FileError> {
        for folder in ["Textures2", "Textures"] {
            let picture = self.read_picture(&format!("{folder}/{name}"), |bytes| {
                Picture::dds(bytes)
                    .map(|(picture, _)| picture)
                    .or_else(|| Picture::bmp(bytes))
            })?;
            if picture.is_some() {
                return Ok(picture);
            }
        }
        Ok(None)
    }
}
// ANCHOR_END: texture

/// A number from a file as an index or a count. The original reads them with `%d`.
fn count(number: f64) -> usize {
    number as usize
}

// ANCHOR: read
impl Model {
    /// Reads the text of a mesh file. C++: `operator>> (istream &is, Mesh &mesh)`.
    // DIVERGES: the original uses what it has understood up to a mistake and stays silent.
    pub fn read(text: &str) -> Result<Self, Mistake> {
        let start = Line {
            number: 1,
            text: "",
        };
        let rest = text.lines().zip(1..).map(|(text, number)| {
            let content = text.split_once(';').map_or(text, |(content, _)| content);
            Line {
                number,
                text: content.trim(),
            }
        });
        let mut lines = Lines { rest, last: start };
        lines.find("MSHX")?;
        let groups = count(lines.find("GROUPS")?.number()?);
        let mut model = Self::default();
        for _ in 0..groups {
            let group = MeshGroup::read(&mut lines, model.groups.last())?;
            model.groups.push(group);
        }

        // A file may end here.
        if let Ok(materials) = lines.find("MATERIALS") {
            let materials = count(materials.number()?);
            // First there is a list of their names, which come again later.
            for _ in 0..materials {
                lines.next()?;
            }
            for _ in 0..materials {
                let name = lines.find("MATERIAL")?.value.to_owned();
                let (diffuse, _) = lines.color()?;
                let (ambient, _) = lines.color()?;
                let (specular, sharpness) = lines.color()?;
                let (emissive, _) = lines.color()?;
                model.materials.push(Paint {
                    name,
                    diffuse,
                    ambient,
                    specular,
                    sharpness: sharpness.unwrap_or(0.0),
                    emissive,
                });
            }
        }
        if let Ok(textures) = lines.find("TEXTURES") {
            for _ in 0..count(textures.number()?) {
                let name = lines.next()?.entry().key;
                model.textures.push((name != "0").then(|| name.to_owned()));
            }
        }
        Ok(model)
    }

    /// Reads a file from the folder `Meshes`.
    pub fn load(orbiter: &Installation, name: &str) -> Result<Self, FileError> {
        let file = orbiter.read(&format!("Meshes/{name}.msh"))?;
        Self::read(&file.text).map_err(|mistake| file.wrong(mistake))
    }
}
// ANCHOR_END: read

// ANCHOR: write
/// The text of a mesh file. C++: `operator<< (ostream &os, const Mesh &mesh)`.
// DIVERGES: the original counts the textures from 0 when it writes them and from 1 when it
// reads them, and it forgets the names of the materials.
impl Display for Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let words = |numbers: &[f64]| {
            let words: Vec<_> = numbers.iter().map(f64::to_string).collect();
            words.join(" ")
        };
        let index = |index: Option<usize>| index.map_or(0, |index| index + 1);
        writeln!(f, "MSHX1\nGROUPS {}", self.groups.len())?;
        for group in &self.groups {
            if let Some(label) = &group.label {
                writeln!(f, "LABEL {label}")?;
            }
            writeln!(f, "MATERIAL {}", index(group.material))?;
            writeln!(f, "TEXTURE {}", index(group.texture))?;
            if group.flags != 0 {
                writeln!(f, "FLAG {:X}", group.flags)?;
            }
            let [corners, triangles] = [group.corners.len(), group.triangles.len()];
            writeln!(f, "GEOM {corners} {triangles}")?;
            for Corner {
                place,
                normal,
                picture,
            } in &group.corners
            {
                let [place, normal] = [place, normal].map(|v| words(&v.to_array()));
                writeln!(f, "{place} {normal} {}", words(&picture.to_array()))?;
            }
            for [a, b, c] in &group.triangles {
                writeln!(f, "{a} {b} {c}")?;
            }
        }
        writeln!(f, "MATERIALS {}", self.materials.len())?;
        for paint in &self.materials {
            writeln!(f, "{}", paint.name)?;
        }
        for paint in &self.materials {
            writeln!(f, "MATERIAL {}", paint.name)?;
            writeln!(f, "{}", words(&paint.diffuse))?;
            writeln!(f, "{}", words(&paint.ambient))?;
            writeln!(f, "{} {}", words(&paint.specular), paint.sharpness)?;
            writeln!(f, "{}", words(&paint.emissive))?;
        }
        writeln!(f, "TEXTURES {}", self.textures.len())?;
        for texture in &self.textures {
            writeln!(f, "{}", texture.as_deref().unwrap_or("0"))?;
        }
        Ok(())
    }
}
// ANCHOR_END: write

// ANCHOR: group
impl MeshGroup {
    /// Reads a group. What it does not say about its material and its picture, it has from
    /// the group before it.
    fn read<'a>(
        lines: &mut Lines<'a, impl Iterator<Item = Line<'a>>>,
        before: Option<&Self>,
    ) -> Result<Self, Mistake> {
        let mut group = Self {
            material: before.and_then(|before| before.material),
            texture: before.and_then(|before| before.texture),
            ..Self::default()
        };
        let [mut has_normals, mut flipped] = [true, false];
        let size = loop {
            let line = keyword(lines.next()?);
            match line.key.to_ascii_uppercase().as_str() {
                // The first one has the number 1, and 0 means none.
                "MATERIAL" => group.material = count(line.number()?).checked_sub(1),
                "TEXTURE" => group.texture = count(line.number()?).checked_sub(1),
                "LABEL" => group.label = Some(line.value.to_owned()),
                "FLAG" => {
                    // As C reads it: with or without `0x`, and up to the next space.
                    let digits = line.entry().key.trim_start_matches(['0', 'x', 'X']);
                    group.flags = u32::from_str_radix(digits, 16).unwrap_or(0);
                }
                "NONORMAL" => has_normals = false,
                "FLIP" => flipped = true,
                "GEOM" => break line.numbers::<2>()?,
                // TEXWRAP and ZBIAS are advice for Direct3D, STATIC and DYNAMIC as well.
                _ => {}
            }
        };
        let [corners, triangles] = size.map(count);
        let mut complete = has_normals;
        for _ in 0..corners {
            let line = whole(lines.next()?);
            let numbers: Vec<_> = line.all_numbers().take(8).collect();
            let [x, y, z, rest @ ..] = numbers.as_slice() else {
                return line.numbers::<3>().map(|_| group);
            };
            let mut corner = Corner {
                place: DVec3::new(*x, *y, *z),
                ..Corner::default()
            };
            // With fewer than six numbers there is no normal, and what follows the place is
            // the place on the picture.
            let picture = match rest {
                [x, y, z, picture @ ..] if has_normals => {
                    corner.normal = DVec3::new(*x, *y, *z);
                    picture
                }
                picture => {
                    complete = false;
                    picture
                }
            };
            if let [u, v, ..] = picture {
                corner.picture = DVec2::new(*u, *v);
            }
            group.corners.push(corner);
        }
        for _ in 0..triangles {
            let line = whole(lines.next()?);
            // The number of a corner that does not exist counts as no number.
            let numbers = line.all_numbers().map(count);
            let exist = numbers.filter(|&corner| corner < corners).take(3);
            let known: Vec<_> = exist.filter_map(|c| u16::try_from(c).ok()).collect();
            let [a, b, c] = known[..] else {
                return Err(line.mistake(Problem::Numbers {
                    wanted: 3,
                    found: known.len(),
                }));
            };
            let triangle = if flipped { [a, c, b] } else { [a, b, c] };
            group.triangles.push(triangle);
        }
        if !complete {
            group.find_normals();
        }
        for corner in &mut group.corners {
            corner.normal = corner.normal.normalize_or_zero();
        }
        Ok(group)
    }
    // ANCHOR_END: group

    // ANCHOR: normals
    /// Computes the normals that are missing: the mean of the triangles around a corner. A
    /// triangle counts as much as the angle that it has there.
    /// C++: `Mesh::CalcNormals (grp, true)`.
    fn find_normals(&mut self) {
        let missing: Vec<_> = self
            .corners
            .iter()
            .map(|corner| corner.normal.length_squared() <= 0.1)
            .collect();
        for (corner, _) in self.corners.iter_mut().zip(&missing).filter(|(_, m)| **m) {
            corner.normal = DVec3::ZERO;
        }
        for triangle in &self.triangles {
            let triangle = triangle.map(usize::from);
            let places = triangle.map(|corner| self.corners[corner].place);
            let normal = (places[1] - places[0]).cross(places[2] - places[0]);
            // A triangle without an area has no direction.
            if normal.length() < 1e-8 {
                continue;
            }
            for (here, &corner) in triangle.iter().enumerate() {
                if missing[corner] {
                    let [next, last] =
                        [1, 2].map(|step| places[(here + step) % 3] - places[here]);
                    self.corners[corner].normal +=
                        normal.normalize() * next.angle_between(last);
                }
            }
        }
    }
    // ANCHOR_END: normals
}

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: test_text
    /// Two groups: a triangle in the plane z = 0 whose front looks back, and a roof.
    const ROOF: &str = "\
MSHX1
GROUPS2
LABEL sign
MATERIAL 2
TEXTURE 1
GEOM 3 1 ; one triangle
0 0 0 0 0 -2 0 1
0 1 0 0 0 -2 0 0
1 0 0 0 0 -2 1 1
0 1 2
NONORMAL
FLIP
GEOM 4 2
-1 0 0
0 1 0 0.5 0.25
0 1 4
1 0 0
0 1 2
1 3 2
MATERIALS 2
White
Red
MATERIAL White
1 1 1 1
1 1 1 1
0 0 0 1
0 0 0 1
MATERIAL Red
1 0 0 1
1 0 0 1
1 1 1 1 20
0 0 0 1
TEXTURES 2
sign.dds D
0
";

    #[test]
    fn a_small_file() {
        let model = Model::read(ROOF).expect("a mesh");
        let [sign, roof] = &model.groups[..] else {
            panic!("two groups");
        };
        assert_eq!(sign.label.as_deref(), Some("sign"));
        assert_eq!(sign.corners[2].place, DVec3::X);
        assert_eq!(sign.corners[2].picture, DVec2::ONE);
        // The normals of a file can have any length.
        assert_eq!(sign.corners[2].normal, -DVec3::Z);
        // The roof says nothing about its material, and has that of the sign.
        assert_eq!([sign.material, sign.texture], [Some(1), Some(0)]);
        assert_eq!([roof.material, roof.texture], [Some(1), Some(0)]);
        assert_eq!(roof.corners[1].picture, DVec2::new(0.5, 0.25));
        assert_eq!(roof.triangles, [[0, 2, 1], [1, 2, 3]]);
        assert_eq!(model.materials[1].sharpness, 20.0);
        assert_eq!(model.textures, [Some("sign.dds".to_owned()), None]);
    }
    // ANCHOR_END: test_text

    // ANCHOR: test_write
    #[test]
    fn a_mesh_that_is_written_can_be_read_again() {
        let model = Model::read(ROOF).expect("a mesh");
        assert_eq!(Model::read(&model.to_string()).as_ref(), Ok(&model));
    }
    // ANCHOR_END: test_write

    #[test]
    fn flags_are_read_like_c_does() {
        for (line, flags) in [("FLAG 1F", 31), ("FLAG 0x3 old", 3), ("FLAG 0", 0)] {
            let text = ROOF.replace("LABEL sign", line);
            let model = Model::read(&text).expect("a mesh");
            assert_eq!(model.groups[0].flags, flags, "{line}");
        }
    }

    #[test]
    fn missing_normals_are_computed() {
        let model = Model::read(ROOF).expect("a mesh");
        let normals: Vec<_> =
            model.groups[1].corners.iter().map(|c| c.normal).collect();
        let slope = 0.5_f64.sqrt();
        // At the wall, the normal of one side. On top, the mean of both: straight up.
        assert!(normals[0].distance(DVec3::new(-slope, slope, 0.0)) < 1e-12);
        assert!(normals[1].distance(DVec3::Y) < 1e-12);
        assert!(normals[2].distance(DVec3::Y) < 1e-12);
    }

    #[test]
    fn mistakes_have_a_line() {
        let line = |text: &str| Model::read(text).unwrap_err().to_string();
        assert_eq!(line(""), "line 1: ``: the file ends too early");
        let broken = ROOF.replace("1 3 2\n", "1 4 2\n");
        assert_eq!(
            line(&broken),
            "line 19: `1 4 2`: expected 3 numbers, found 2"
        );
        let broken = ROOF.replace("-1 0 0\n", "-1 0\n");
        assert_eq!(
            line(&broken),
            "line 14: `-1 0`: expected 3 numbers, found 2"
        );
    }

    // ANCHOR: test_all
    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn all_meshes_of_the_original() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
        let orbiter = Installation::new(folder);
        let ships = [
            "Atlantis",
            "DG",
            "Dragonfly",
            "ISS",
            "Quadcopter",
            "ShuttleA",
        ];
        let folders = ships.map(|ship| format!("{ship}/")).into_iter();
        let (mut models, mut lost) = (0, Vec::new());
        for folder in folders.chain([String::new()]) {
            for name in orbiter.names(&format!("Meshes/{folder}"), "msh") {
                // One file of the original is empty.
                if name == "Hyperion.msh" {
                    continue;
                }
                let name = name.trim_end_matches(".msh");
                let model = Model::load(&orbiter, &format!("{folder}{name}"));
                let model = model.unwrap_or_else(|error| panic!("{error}"));
                let past = |index: Option<usize>, all: usize| {
                    index.is_some_and(|index| index >= all)
                };
                for group in &model.groups {
                    assert!(!group.triangles.is_empty());
                    assert!(!past(group.texture, model.textures.len()), "{name}");
                    if past(group.material, model.materials.len()) {
                        lost.push(name.to_owned());
                    }
                }
                models += 1;
            }
        }
        assert_eq!(models, 61);
        // The station asks for materials 38 and 39, and has 36.
        assert!(lost.iter().all(|name| name == "ProjectAlpha_ISS"));
        assert!(!lost.is_empty());
    }
    // ANCHOR_END: test_all
}
