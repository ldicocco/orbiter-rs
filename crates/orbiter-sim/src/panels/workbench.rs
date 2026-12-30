//! The mesh of a console: from a file, or made here piece by piece.
//!
//! Port of: Src/Vessel/Common/Instrument.cpp

use std::ops::Range;
use std::sync::Arc;

use orbiter_core::files::{FileError, Installation};
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::mesh::{Corner, MeshGroup, Model};
use orbiter_core::panel::Area;

// ANCHOR: form
/// Where the mesh of a console comes from.
#[derive(Clone, Debug)]
pub enum Form {
    /// From a file of the original.
    File(&'static str),
    /// From the code.
    Made(Arc<Model>),
}

impl Default for Form {
    fn default() -> Self {
        Self::Made(Arc::default())
    }
}

impl Form {
    /// The mesh.
    pub fn model(&self, orbiter: &Installation) -> Result<Model, FileError> {
        match self {
            Self::File(name) => Model::load(orbiter, name),
            Self::Made(model) => Ok(Model::clone(model)),
        }
    }
}
// ANCHOR_END: form

// ANCHOR: workbench
/// A mesh on which somebody works. Its groups are drawn in the order in which they were
/// begun.
#[derive(Debug, Default)]
pub(super) struct Workbench {
    pictures: Vec<Picture>,
    groups: Vec<MeshGroup>,
}

/// A picture for a mesh, and its width and height in pixels.
pub(super) type Picture = (&'static str, DVec2);

impl Workbench {
    pub fn new(pictures: impl Into<Vec<Picture>>) -> Self {
        Self {
            pictures: pictures.into(),
            groups: Vec::new(),
        }
    }

    /// Begins a group that shows pieces of a picture. Returns its number.
    pub fn begin(&mut self, picture: usize) -> usize {
        self.groups.push(MeshGroup {
            texture: Some(picture),
            ..MeshGroup::default()
        });
        self.groups.len() - 1
    }

    /// Adds corners to a group, each with its place on the panel and on the picture, in
    /// pixels, and the triangles between them. Returns the numbers of the corners.
    /// C++: `PanelElement::AddGeometry`.
    pub fn add(
        &mut self,
        group: usize,
        corners: impl IntoIterator<Item = (DVec3, DVec2)>,
        triangles: &[[u16; 3]],
    ) -> Range<usize> {
        let group = &mut self.groups[group];
        let picture = group
            .texture
            .map_or(DVec2::ONE, |number| self.pictures[number].1);
        let first = group.corners.len();
        let corners = corners.into_iter().map(|(place, piece)| Corner {
            place,
            picture: piece / picture,
            ..Corner::default()
        });
        group.corners.extend(corners);
        let shift = u16::try_from(first).expect("a panel is small");
        let shifted = triangles.iter().map(|triangle| triangle.map(|n| n + shift));
        group.triangles.extend(shifted);
        first..group.corners.len()
    }

    /// Adds a rectangle that shows a piece of the picture, given by its left, upper, right
    /// and lower edge in pixels.
    pub fn square(
        &mut self,
        group: usize,
        area: Area,
        [left, top, right, bottom]: [f64; 4],
    ) -> Range<usize> {
        let ends = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
        let corners = ends.map(|[x, y]| {
            let place = area.corner + x * area.right + y * area.down;
            let piece = [left + x * (right - left), top + y * (bottom - top)];
            (place, piece.into())
        });
        self.add(group, corners, &SQUARE)
    }

    /// The finished mesh.
    pub fn finish(self) -> Form {
        let names = self.pictures.into_iter();
        Form::Made(Arc::new(Model {
            groups: self.groups,
            textures: names.map(|(name, _)| Some(name.to_owned())).collect(),
            ..Model::default()
        }))
    }
}

/// The triangles of a rectangle.
pub(super) const SQUARE: [[u16; 3]; 2] = [[0, 1, 2], [3, 2, 1]];
// ANCHOR_END: workbench
