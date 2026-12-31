//! The triangles of a base: buildings from walls and roofs, runways, panels and mesh
//! files.
//!
//! Port of: Src/Orbiter/Baseobj.cpp
//! Not ported: `PRELOAD`: every mesh is read when somebody comes near

use std::collections::BTreeMap;

use glam::{DAffine3, DVec2, DVec3, dvec2, dvec3};

use super::{Base, Fields, Object, Runway, Site, Skin, Stand, count};
use crate::config::Mistake;
use crate::files::{FileError, Installation};
use crate::frames::Place;
use crate::mesh::{Corner, MeshGroup, Model};

// ANCHOR: part
/// Triangles of a base that have the same picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    /// The name of the picture, below the folder `Textures`.
    pub picture: Option<String>,
    /// Whether it lies on the ground like paint. Then it throws no shadow.
    /// C++: `undershadow`.
    pub lies_flat: bool,
    /// The corners, in the axes of the base.
    pub corners: Vec<Corner>,
    /// Three corners each, clockwise when their front is seen.
    pub triangles: Vec<[u16; 3]>,
}
// ANCHOR_END: part

/// A corner from its three attributes.
pub(super) fn corner(place: DVec3, normal: DVec3, picture: DVec2) -> Corner {
    Corner {
        place,
        normal,
        picture,
    }
}

// ANCHOR: strokes
/// The most corners of a part. The corners of a triangle have numbers of 16 bits.
const MOST: usize = 1 << 16;

/// The strokes from which all shapes are drawn.
impl Part {
    /// Adds corners with triangles between them.
    pub(super) fn add(
        &mut self,
        corners: impl IntoIterator<Item = Corner>,
        triangles: impl IntoIterator<Item = [u16; 3]>,
    ) {
        let first = self.corners.len();
        self.corners.extend(corners);
        if self.corners.len() > MOST {
            // The triangles cannot name so many corners.
            return self.corners.truncate(first);
        }
        // So `as` is exact.
        let first = first as u16;
        let triangles = triangles.into_iter();
        self.triangles
            .extend(triangles.map(|corners| corners.map(|corner| first + corner)));
    }

    /// A flat face without dents. Its corners go around it clockwise.
    pub(super) fn fan(&mut self, corners: impl IntoIterator<Item = Corner>) {
        let corners: Vec<_> = corners.into_iter().collect();
        let last = corners.len().saturating_sub(1) as u16;
        self.add(corners, (1..last).map(|corner| [0, corner, corner + 1]));
    }

    /// A band between two lines. Each pair has a corner of both.
    pub(super) fn strip(&mut self, pairs: impl IntoIterator<Item = [Corner; 2]>) {
        let corners: Vec<_> = pairs.into_iter().flatten().collect();
        let steps = (corners.len() / 2).saturating_sub(1) as u16;
        let triangles = (0..steps).flat_map(|step| {
            let a = 2 * step;
            [[a, a + 1, a + 2], [a + 3, a + 2, a + 1]]
        });
        self.add(corners, triangles);
    }

    /// An upright wall from one place on the ground to another, seen with the first one
    /// on its right side. The picture is given at the lower corner there and at the
    /// upper one on the left.
    fn wall(&mut self, ends: [DVec2; 2], heights: [f64; 2], picture: [DVec2; 2]) {
        let along = (ends[1] - ends[0]).normalize();
        let normal = dvec3(-along.y, 0.0, along.x);
        let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(end, height)| {
            let DVec2 { x, y: z } = ends[end];
            corner(
                dvec3(x, heights[height], z),
                normal,
                dvec2(picture[end].x, picture[height].y),
            )
        });
        self.fan(corners);
    }
}
// ANCHOR_END: strokes

// ANCHOR: building
/// A building without a mesh file.
#[derive(Clone, Debug, PartialEq)]
pub struct Building {
    /// Its shape.
    pub form: Form,
    /// Where it is.
    pub stand: Stand,
    /// Its pictures. What each one is for depends on the form.
    pub skins: [Option<Skin>; 3],
}

/// The shapes that the language knows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Form {
    /// `BLOCK`: a box. Pictures: along x, along z, roof.
    Block,
    /// `HANGAR`: a barn with a roof of five planes. Pictures: walls, door, roof.
    Barn,
    /// `HANGAR2`: a house with a roof of two planes. The number is the height of the roof
    /// in meters. Pictures: front and back, sides, roof.
    Gable(Option<f64>),
    /// `HANGAR3`: half a barrel. Pictures: front and back, door, roof.
    Barrel,
    /// `TANK`: a round body with so many sides. Its size is a radius. Pictures: side, top.
    Tank(u32),
}
// ANCHOR_END: building

impl Building {
    pub(super) fn read(form: Form, fields: &Fields) -> Result<Self, Mistake> {
        Ok(Self {
            form,
            stand: Stand::read(fields)?,
            skins: ["TEX1", "TEX2", "TEX3"].map(|key| fields.skin(key)),
        })
    }

    // ANCHOR: parts
    /// Its triangles, on a flat ground.
    fn parts(&self) -> Vec<Part> {
        let repeats =
            |skin: &Option<Skin>| skin.as_ref().map_or(DVec2::ONE, |s| s.repeats);
        let repeats = self.skins.each_ref().map(repeats);
        let size = self.stand.size;
        let mut parts = match self.form {
            Form::Block => block(size, repeats),
            Form::Barn => barn(size, repeats),
            Form::Gable(roof) => gable(size, roof, repeats),
            Form::Barrel => barrel(size, repeats),
            Form::Tank(sides) => tank(size, sides, repeats),
        };
        for (part, skin) in parts.iter_mut().zip(&self.skins) {
            part.picture = skin.as_ref().map(|skin| skin.picture.clone());
            for corner in &mut part.corners {
                corner.place = self.stand.place + self.stand.turned(corner.place);
                corner.normal = self.stand.turned(corner.normal);
            }
        }
        parts.into()
    }
    // ANCHOR_END: parts
}

// ANCHOR: block
/// The corners of a rectangle on the ground: right and front, right and back, and so on.
fn around(size: DVec3) -> [DVec2; 4] {
    let [x, z] = [size.x / 2.0, size.z / 2.0];
    [dvec2(x, z), dvec2(x, -z), dvec2(-x, -z), dvec2(-x, z)]
}

fn block(size: DVec3, repeats: [DVec2; 3]) -> [Part; 3] {
    let [a, b, c, d] = around(size);
    let mut parts = <[Part; 3]>::default();
    for (side, ends) in [[a, b], [b, c], [c, d], [d, a]].into_iter().enumerate() {
        let index = (side + 1) % 2;
        parts[index].wall(ends, [0.0, size.y], [repeats[index], DVec2::ZERO]);
    }
    let on_roof = [
        (b, dvec2(1.0, 1.0)),
        (c, DVec2::Y),
        (d, DVec2::ZERO),
        (a, DVec2::X),
    ];
    parts[2].fan(on_roof.map(|(DVec2 { x, y: z }, picture)| {
        corner(dvec3(x, size.y, z), DVec3::Y, picture * repeats[2])
    }));
    parts
}
// ANCHOR_END: block

// ANCHOR: roof
/// A line over the roof, from the right eave to the left one: places and normals, both as
/// x and y.
type Profile = Vec<[DVec2; 2]>;

/// The left half of a line over the roof is the mirror image of the right one.
fn mirrored(right: &[[DVec2; 2]]) -> Profile {
    let left = right.iter().rev().filter(|[place, _]| place.x != 0.0);
    let left = left.map(|pair| pair.map(|DVec2 { x, y }| dvec2(-x, y)));
    right.iter().copied().chain(left).collect()
}

impl Part {
    /// A roof with this profile, `depth` meters long to both sides. The picture is asked
    /// for with the number of the line and with −1 or 1 for its two ends.
    fn roof(
        &mut self,
        profile: &[[DVec2; 2]],
        depth: f64,
        picture: impl Fn(usize, f64) -> DVec2,
    ) {
        let pairs = profile.iter().enumerate().map(|(line, [place, normal])| {
            [1.0, -1.0].map(|end| {
                corner(
                    place.extend(end * depth),
                    normal.extend(0.0),
                    picture(line, end),
                )
            })
        });
        self.strip(pairs);
    }

    /// The front of a house at z = −`depth`, or its back if `side` is −1 and not 1. The
    /// outline goes up on the left side and down on the right one, each place with the
    /// one on the picture.
    fn front(&mut self, outline: &[[DVec2; 2]], depth: f64, side: f64) {
        self.fan(outline.iter().map(|&[place, picture]| {
            let place = dvec3(side * place.x, place.y, -side * depth);
            corner(place, dvec3(0.0, 0.0, -side), picture)
        }));
    }
}
// ANCHOR_END: roof

// ANCHOR: gable
fn gable(size: DVec3, roof: Option<f64>, repeats: [DVec2; 3]) -> [Part; 3] {
    let roof = roof.filter(|height| (0.0..=size.y).contains(height));
    let roof = roof.unwrap_or(size.y / 2.0);
    let (eave, x, z) = (size.y - roof, size.x / 2.0, size.z / 2.0);
    let mut parts = <[Part; 3]>::default();

    // On the triangle below the roof the picture of the wall goes on.
    let [across, up] = repeats[0].to_array();
    let outline = [
        [dvec2(-x, 0.0), dvec2(across, up)],
        [dvec2(-x, eave), dvec2(across, 0.0)],
        [dvec2(0.0, size.y), dvec2(across / 2.0, -up * roof / eave)],
        [dvec2(x, eave), DVec2::ZERO],
        [dvec2(x, 0.0), dvec2(0.0, up)],
    ];
    parts[0].front(&outline, z, 1.0);
    parts[0].front(&outline, z, -1.0);
    let [a, b, c, d] = around(size);
    for ends in [[a, b], [c, d]] {
        let [across, up] = repeats[1].to_array();
        parts[1].wall(ends, [0.0, eave], [dvec2(0.0, up), dvec2(across, 0.0)]);
    }
    let normal = dvec2(roof, x).normalize();
    for side in [1.0, -1.0] {
        let normal = dvec2(side * normal.x, normal.y);
        let mut slope = [
            [dvec2(side * x, eave), normal],
            [dvec2(0.0, size.y), normal],
        ];
        let mut down = [1.0, 0.0];
        if side < 0.0 {
            slope.reverse();
            down.reverse();
        }
        parts[2].roof(&slope, z, |line, end| {
            dvec2((1.0 + end) / 2.0, down[line]) * repeats[2]
        });
    }
    parts
}
// ANCHOR_END: gable

// ANCHOR: barn
fn barn(size: DVec3, repeats: [DVec2; 3]) -> [Part; 3] {
    let (x, z) = (size.x / 2.0, size.z / 2.0);
    let eave = size.y / 2.0;
    let mut parts = <[Part; 3]>::default();
    let profile = mirrored(&[
        [dvec2(x, eave), dvec2(0.707, 0.707)],
        [dvec2(0.72 * x, 1.55 * eave), dvec2(0.5, 0.82)],
        [dvec2(0.28 * x, 1.95 * eave), dvec2(0.18, 0.96)],
    ]);

    // The picture of the front stands on its head: 0 is at the ground.
    let picture = |place: DVec2, up| dvec2((place.x / x + 1.0) / 2.0, up) * repeats[0];
    let heights = [0.5, 0.75, 1.0, 1.0, 0.75, 0.5];
    let above_door = profile.iter().zip(heights).rev();
    let above_door = above_door.map(|([place, _], up)| [*place, picture(*place, up)]);
    let above_door: Vec<_> = above_door.collect();
    parts[0].front(&above_door, z, 1.0);
    let [left, right] = [-x, x].map(|x| dvec2(x, 0.0));
    let mut whole = above_door;
    whole.insert(0, [left, picture(left, 0.0)]);
    whole.push([right, picture(right, 0.0)]);
    parts[0].front(&whole, z, -1.0);

    // Left and right of the door.
    let door = 0.72 * x;
    for ends in [[x, door], [-door, -x]] {
        let picture = [
            picture(dvec2(ends[0], 0.0), 0.0),
            picture(dvec2(ends[1], 0.0), 0.5),
        ];
        let ends = ends.map(|end| dvec2(end, -z));
        parts[0].wall(ends, [0.0, eave], picture);
    }
    let [a, b, c, d] = around(size);
    for ends in [[a, b], [c, d]] {
        let picture = [dvec2(z / x, 0.0), dvec2(0.0, 0.5)];
        parts[0].wall(ends, [0.0, eave], picture.map(|place| place * repeats[0]));
    }
    let ends = [dvec2(door, -z), dvec2(-door, -z)];
    let picture = [dvec2(repeats[1].x, 0.0), dvec2(0.0, repeats[1].y)];
    parts[1].wall(ends, [0.0, eave], picture);

    parts[2].roof(&profile, z, |line, end| {
        dvec2(line as f64 / 5.0, (1.0 - end) / 2.0) * repeats[2]
    });
    parts
}
// ANCHOR_END: barn

// ANCHOR: barrel
fn barrel(size: DVec3, repeats: [DVec2; 3]) -> [Part; 3] {
    /// How deep the door is behind the front, in meters.
    const RECESS: f64 = 2.0;

    let (x, y, z) = (size.x / 2.0, size.y, size.z / 2.0);
    let mut parts = <[Part; 3]>::default();
    let profile = mirrored(&[
        [dvec2(x, 0.0), dvec2(0.707, 0.707)],
        [dvec2(0.707 * x, 0.543 * y), dvec2(0.5, 0.866)],
        [dvec2(0.366 * x, 0.884 * y), dvec2(0.259, 0.966)],
        [dvec2(0.0, y), DVec2::Y],
    ]);

    // Front and back have only one color, that of the first pixel of the picture. In the
    // original a comment says about this: "still need to be done".
    let bare = |place: DVec2| [place, DVec2::ZERO];
    let outline: Vec<_> = profile
        .iter()
        .rev()
        .map(|[place, _]| bare(*place))
        .collect();
    parts[0].front(&outline, z, 1.0);
    let (door, lintel) = (dvec2(0.366 * x, 0.0), dvec2(0.366 * x, 0.543 * y));
    let left = |place: DVec2| dvec2(-place.x, place.y);
    // The front with the door is at the positive end of the z axis here.
    let [corner_left, knee_left, hip_left] = [0, 1, 2].map(|line| outline[line][0]);
    let beside = [corner_left, knee_left, hip_left, left(door)].map(bare);
    let above = [
        left(lintel),
        hip_left,
        dvec2(0.0, y),
        left(hip_left),
        lintel,
    ]
    .map(bare);
    let other_side =
        [door, left(hip_left), left(knee_left), left(corner_left)].map(bare);
    for face in [&beside[..], &above, &other_side] {
        parts[0].front(face, z, -1.0);
    }

    // DIVERGES: the original lights both walls beside the door from the wrong side, and
    // the lintel like the door.
    let [right, left] = [door.x, -door.x];
    let bare = [DVec2::ZERO; 2];
    let heights = [0.0, lintel.y];
    let deep = z - RECESS;
    for ends in [
        [dvec2(right, deep), dvec2(right, z)],
        [dvec2(left, deep), dvec2(right, deep)],
        [dvec2(left, z), dvec2(left, deep)],
    ] {
        parts[1].wall(ends, heights, bare);
    }
    let below = [(right, deep), (right, z), (left, z), (left, deep)];
    parts[1].fan(
        below.map(|(x, z)| corner(dvec3(x, lintel.y, z), DVec3::NEG_Y, DVec2::ZERO)),
    );

    parts[2].roof(&profile, z, |line, end| {
        let from_ridge = (line as f64 - 3.0).abs() / 3.0;
        dvec2((1.0 + end) / 2.0, from_ridge) * repeats[2]
    });
    parts
}
// ANCHOR_END: barrel

// ANCHOR: tank
fn tank(size: DVec3, sides: u32, repeats: [DVec2; 3]) -> [Part; 3] {
    let mut parts = <[Part; 3]>::default();
    let edge = |side: u32| {
        let part = f64::from(side) / f64::from(sides);
        (part, DVec2::from_angle(part * std::f64::consts::TAU))
    };
    parts[0].strip((0..=sides).map(edge).map(|(part, normal)| {
        [0.0, 1.0].map(|height| {
            let place = dvec3(normal.x, height, normal.y) * size;
            let normal = dvec3(normal.x, 0.0, normal.y);
            corner(place, normal, dvec2(part, height) * repeats[0])
        })
    }));
    parts[1].fan((0..sides).rev().map(edge).map(|(_, place)| {
        let picture = (place + 0.5) * repeats[1];
        corner(dvec3(place.x, 1.0, place.y) * size, DVec3::Y, picture)
    }));
    parts
}
// ANCHOR_END: tank

// ANCHOR: runway
impl Runway {
    /// Its triangles, on a flat ground.
    fn part(&self) -> Part {
        let mut part = Part {
            picture: self.picture.clone(),
            lies_flat: true,
            ..Part::default()
        };
        let way = self.ends[1] - self.ends[0];
        let along = dvec2(way.x, way.z).normalize_or_zero();
        let right = dvec3(along.y, 0.0, -along.x) * self.width / 2.0;
        let mut start = self.ends[0];
        for piece in self.pieces.iter().filter(|piece| piece.count > 0) {
            let [[left_part, right_part], heights] = piece.part;
            let step = way * piece.length / f64::from(piece.count);
            part.strip((0..=piece.count).map(|line| {
                let middle = start + step * f64::from(line);
                // Every second time the picture runs backwards.
                let height = heights[if line % 2 == 0 { 0 } else { 1 }];
                [(right, left_part), (-right, right_part)].map(|(aside, across)| {
                    let place = (middle + aside).with_y(0.0);
                    corner(place, DVec3::Y, dvec2(across, height))
                })
            }));
            start += way * piece.length;
        }
        part
    }
}
// ANCHOR_END: runway

// ANCHOR: panels
/// Panels that follow the Sun. C++: `SolarPlant`.
#[derive(Clone, Debug, PartialEq)]
pub struct Panels {
    /// Where the middle of the field is.
    pub stand: Stand,
    /// The distances between the panels, in meters.
    pub spacing: [f64; 2],
    /// How many there are along both axes.
    pub grid: [u32; 2],
    /// Their picture.
    pub skin: Option<Skin>,
}

impl Panels {
    pub(super) fn read(fields: &Fields) -> Result<Self, Mistake> {
        let grid = fields.numbers("GRID")?.unwrap_or([2.0; 2]);
        Ok(Self {
            stand: Stand::read(fields)?,
            spacing: fields.numbers("SPACING")?.unwrap_or([40.0; 2]),
            grid: grid.map(count),
            skin: fields.skin("TEX"),
        })
    }

    /// The middles of all panels.
    fn places(&self) -> impl Iterator<Item = DVec3> {
        let [rows, columns] = self.grid;
        let along = |index: u32, count: u32, spacing: f64| {
            (f64::from(index) - (f64::from(count) - 1.0) / 2.0) * spacing
        };
        (0..rows).flat_map(move |row| {
            (0..columns).map(move |column| {
                let x = along(row, rows, self.spacing[0]);
                let z = along(column, columns, self.spacing[1]);
                let up = DVec3::Y * 10.0 * self.stand.size.x;
                self.stand.place + self.stand.turned(dvec3(x, 0.0, z)) + up
            })
        })
    }

    /// Their triangles on this ground if the Sun is in this direction.
    // DIVERGES: the original turns them only once a minute, and the light on their backs
    // comes from a wrong side.
    pub fn part(&self, sun: DVec3, land: &Land) -> Part {
        let mut part = Part {
            picture: self.skin.as_ref().map(|skin| skin.picture.clone()),
            ..Part::default()
        };
        let scale = self.stand.size.x;
        let normal = sun.with_y(sun.y.max(0.0)).normalize_or(DVec3::Y);
        let across = DVec3::NEG_Y.cross(normal).normalize_or(DVec3::Z);
        let up = normal.cross(across);
        let lift = DVec3::Y * land.lift(self.stand.place);
        for middle in self.places().map(|place| place + lift) {
            let at =
                |[a, b]: [f64; 2]| middle + (up * a * 8.0 + across * b * 4.0) * scale;
            let edges = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0], [1.0, -1.0]];
            let picture = |[a, b]: [f64; 2], top: f64| {
                dvec2((b + 1.0) / 8.0, (a + 1.0) / 4.0 + top)
            };
            part.fan(edges.map(|edge| corner(at(edge), normal, picture(edge, 0.0))));
            let back = edges.into_iter().rev();
            part.fan(back.map(|edge| corner(at(edge), -normal, picture(edge, 0.5))));

            // The stand is a pyramid with three sides.
            let foot = middle - DVec3::Y * 10.0 * scale;
            let top =
                corner(foot + DVec3::Y * 14.0 * scale, DVec3::Y, dvec2(0.375, 0.5));
            let feet = [
                (dvec2(2.5, -1.44), 0.25),
                (dvec2(-2.5, -1.44), 0.5),
                (dvec2(0.0, 2.89), 0.375),
            ];
            let feet = feet.map(|(place, across)| {
                let place = dvec3(place.x, 0.0, place.y);
                corner(foot + place * scale, place.normalize(), dvec2(across, 1.0))
            });
            part.add(
                [top].into_iter().chain(feet),
                [[0, 1, 2], [0, 2, 3], [0, 3, 1]],
            );
        }
        part
    }
}
// ANCHOR_END: panels

// ANCHOR: scenery
/// A mesh file in a base. C++: `MeshObject`.
#[derive(Clone, Debug, PartialEq)]
pub struct Scenery {
    /// The name of the file, below the folder `Meshes`.
    pub file: String,
    /// Where it is.
    pub stand: Stand,
    /// Whether it has its own materials and pictures.
    pub is_painted: bool,
    /// The picture for all of it, if it has none of its own.
    pub picture: Option<String>,
    /// Whether it follows the ground like a road.
    pub follows_ground: bool,
    /// Whether it lies on the ground like paint.
    pub lies_flat: bool,
}

impl Scenery {
    pub(super) fn read(fields: &Fields) -> Result<Option<Self>, Mistake> {
        let has = |key| fields.last(key).is_some();
        let Some(file) = fields.last("FILE") else {
            return Ok(None);
        };
        Ok(Some(Self {
            file: file.value.to_owned(),
            stand: Stand::read(fields)?,
            is_painted: has("OWNMATERIAL"),
            picture: fields.skin("TEX").map(|skin| skin.picture),
            follows_ground: has("WRAPTOSURFACE"),
            lies_flat: has("UNDERSHADOWS"),
        }))
    }

    /// The mesh in the axes of the base. C++: `MeshObject::LoadMesh`.
    pub fn model(
        &self,
        orbiter: &Installation,
        land: &Land,
    ) -> Result<Model, FileError> {
        let mut model = Model::load(orbiter, &self.file)?;
        let lift = DVec3::Y * land.lift(self.stand.place);
        for corner in model.groups.iter_mut().flat_map(|group| &mut group.corners) {
            let place = self.stand.turned(corner.place * self.stand.size);
            corner.place = self.stand.place + place + lift;
            corner.normal = self.stand.turned(corner.normal);
            if self.follows_ground {
                corner.place.y += land.rise(corner.place) - land.rise(self.stand.place);
            }
        }
        Ok(model)
    }
}
// ANCHOR_END: scenery

// ANCHOR: land
/// The ground on which a base is built.
#[derive(Clone, Copy)]
pub struct Land<'a> {
    site: Site,
    follows_globe: bool,
    height: &'a dyn Fn(Place) -> f64,
    center: f64,
}

impl<'a> Land<'a> {
    /// The ground around a base. The function gives the height of the terrain at a place,
    /// in meters above the usual radius of the body.
    pub fn new(base: &Base, radius: f64, height: &'a dyn Fn(Place) -> f64) -> Self {
        let site = Site {
            center: base.location,
            radius,
        };
        Self {
            site,
            follows_globe: base.follows_globe,
            height,
            center: height(site.below(DVec3::ZERO)),
        }
    }

    /// How much higher the terrain is here than at the center of the base.
    pub fn rise(&self, point: DVec3) -> f64 {
        (self.height)(self.site.below(point)) - self.center
    }

    /// The height of the ground here, in the axes of the base. The globe falls away below
    /// the plane of a base.
    pub fn ground(&self, point: DVec3) -> f64 {
        self.rise(point) - self.site.fall(point)
    }

    /// How far an object is moved up from the place in the file.
    /// C++: `BaseObject::Setup`.
    pub fn lift(&self, point: DVec3) -> f64 {
        if self.follows_globe {
            self.ground(point)
        } else {
            self.rise(point)
        }
    }

    /// The axes of the base in the frame of the body.
    pub fn frame(&self) -> crate::frames::Frame {
        self.site.frame(self.center)
    }
}
// ANCHOR_END: land

// ANCHOR: raise
impl Object {
    /// Its triangles on this ground. Mesh files, panels and trains are not among them.
    pub fn parts(&self, land: &Land) -> Vec<Part> {
        match self {
            Self::Building(building) => {
                let lift = DVec3::Y * land.lift(building.stand.place);
                let mut parts = building.parts();
                for corner in parts.iter_mut().flat_map(|part| &mut part.corners) {
                    corner.place += lift;
                }
                parts
            }
            Self::Pad(pad) => {
                let place = pad.stand.place;
                let lift = land.lift(place) - land.rise(place);
                let mut part = pad.part();
                for corner in &mut part.corners {
                    corner.place.y += lift + land.rise(corner.place);
                }
                vec![part]
            }
            Self::Runway(runway) => {
                let mut part = runway.part();
                for corner in &mut part.corners {
                    corner.place.y += land.ground(corner.place);
                }
                vec![part]
            }
            Self::Train(train) => vec![train.rail(land)],
            _ => Vec::new(),
        }
    }

    /// Whether a ship can hit it.
    pub fn is_solid(&self) -> bool {
        match self {
            Self::Building(building) => building.stand.is_solid,
            Self::Pad(pad) => pad.stand.is_solid,
            Self::Scenery(scenery) => scenery.stand.is_solid,
            Self::Train(train) => train.is_solid,
            _ => false,
        }
    }

    /// What a ship can hit, as meshes whose connected parts have no dents. A mesh file
    /// that is not there cannot be hit.
    pub fn obstacles(&self, orbiter: &Installation, land: &Land) -> Vec<Model> {
        let model = |groups| Model {
            groups,
            ..Model::default()
        };
        match self {
            Self::Scenery(scenery) => {
                scenery.model(orbiter, land).into_iter().collect()
            }
            // A ship can fly below the rail and between the posts.
            Self::Train(train) => {
                let rail = train.rail(land);
                let triangles = rail.triangles.iter().map(|&triangle| MeshGroup {
                    corners: rail.corners.clone(),
                    triangles: vec![triangle],
                    ..MeshGroup::default()
                });
                vec![model(triangles.collect())]
            }
            _ => {
                let mut whole = Part::default();
                for part in self.parts(land) {
                    whole.add(part.corners, part.triangles);
                }
                vec![model(vec![whole.into()])]
            }
        }
    }
}
// ANCHOR_END: raise

// ANCHOR: gather
/// Joins all parts with the same picture, so that a base of five hundred buildings is
/// drawn in a few strokes. What lies flat comes first.
pub fn gather(parts: impl IntoIterator<Item = Part>) -> Vec<Part> {
    let mut heaps: BTreeMap<_, Vec<Part>> = BTreeMap::new();
    for part in parts.into_iter().filter(|part| !part.triangles.is_empty()) {
        let picture = part.picture.as_ref().map(|name| name.to_ascii_lowercase());
        let heap = heaps.entry((!part.lies_flat, picture)).or_default();
        match heap.last_mut() {
            Some(last) if last.corners.len() + part.corners.len() <= MOST => {
                last.add(part.corners, part.triangles);
            }
            _ => heap.push(part),
        }
    }
    heaps.into_values().flatten().collect()
}
// ANCHOR_END: gather

impl From<Part> for MeshGroup {
    fn from(part: Part) -> Self {
        Self {
            corners: part.corners,
            triangles: part.triangles,
            ..Self::default()
        }
    }
}

impl Part {
    /// Moves all corners.
    pub(super) fn moved(mut self, change: DAffine3) -> Self {
        for corner in &mut self.corners {
            corner.place = change.transform_point3(corner.place);
            corner.normal = change.transform_vector3(corner.normal);
        }
        self
    }
}
