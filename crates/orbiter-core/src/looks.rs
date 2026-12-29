//! How a body looks from afar: its color, its map and its rings.
//!
//! Port of: Src/Orbiter/Body.cpp, Src/Orbiter/Planet.cpp
//! Not ported: the horizon, clouds, the lights of cities and all pictures larger than the
//!   globe (Volume 3)

use crate::config::{Config, Mistake};
use crate::files::{FileError, FileProblem, Installation};
use crate::pictures::Picture;

// ANCHOR: looks
/// What the picture of a body needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Looks {
    /// How much red, green and blue light it reflects. C++: `Body::albedo`.
    pub color: Option<[f64; 3]>,
    /// The map of its surface. The left edge is at 180 degrees west.
    pub map: Option<Picture>,
    /// Its rings.
    pub rings: Option<Rings>,
}

/// Rings in the plane of a planet's equator.
#[derive(Clone, Debug, PartialEq)]
pub struct Rings {
    /// The inner edge, in radii of the planet. C++: `Planet::ringmin`.
    pub inner: f64,
    /// The outer edge, in radii of the planet. C++: `Planet::ringmax`.
    pub outer: f64,
    /// The colors from the outer edge to the inner one. They have an opacity.
    pub bands: Vec<[u8; 4]>,
}

impl Looks {
    /// Finds everything about the body with this name.
    ///
    /// A body without a file or without a picture is no mistake: it stays plain.
    pub fn read(orbiter: &Installation, name: &str) -> Result<Self, FileError> {
        let map = Self::map(orbiter, name)?;
        let file = match orbiter.read(&format!("Config/{name}.cfg")) {
            Err(error) if matches!(error.problem, FileProblem::Missing) => {
                return Ok(Self {
                    map,
                    ..Self::default()
                });
            }
            file => file?,
        };
        let config = Config::parse(&file.text);
        let numbers = |key| config.number(key);
        let read = || -> Result<_, Mistake> {
            Ok((
                config.numbers("AlbedoRGB")?,
                numbers("RingMinRadius")?.zip(numbers("RingMaxRadius")?),
            ))
        };
        let (color, edges) = read().map_err(|mistake| file.wrong(mistake))?;
        let rings = edges.map(|(inner, outer)| {
            let bands = bands(orbiter, name)?;
            Ok(Rings {
                inner,
                outer,
                bands,
            })
        });
        Ok(Self {
            color,
            map,
            rings: rings.transpose()?,
        })
    }

    /// The map of a body, from the globe of the simulator or, without one, from the small
    /// picture that the original's instrument *Map* shows.
    fn map(orbiter: &Installation, name: &str) -> Result<Option<Picture>, FileError> {
        /// Tiles of 256 pixels, eight around the equator.
        const FINEST: usize = 6;
        let globe = orbiter.read_picture(&format!("Textures/{name}.tex"), |bytes| {
            Picture::globe(bytes, FINEST)
        })?;
        if globe.is_some() {
            return Ok(globe);
        }
        let small =
            orbiter.read_picture(&format!("Textures/{name}M.bmp"), Picture::bmp)?;
        Ok(small.map(|picture| match name {
            "Earth" => earth(picture),
            "Moon" => two_colors(&picture, [150, 147, 141], [95, 93, 91]),
            "Mars" => two_colors(&picture, [176, 104, 62], [140, 78, 46]),
            _ => picture,
        }))
    }
}
// ANCHOR_END: looks

// ANCHOR: bands
/// The colors of rings, from the outer edge to the inner one.
///
/// The file has the same picture in three sizes. It shows a piece of the rings, with the
/// outer edge at the top. The rings are the same all around, so its middle column says
/// everything.
fn bands(orbiter: &Installation, name: &str) -> Result<Vec<[u8; 4]>, FileError> {
    let picture =
        orbiter.read_picture(&format!("Textures/{name}_ring.tex"), |bytes| {
            let pictures = std::iter::successors(Picture::dds(bytes), |(_, rest)| {
                Picture::dds(rest)
            });
            pictures.last().map(|(picture, _)| picture)
        })?;
    Ok(picture
        .map(|picture| {
            let middle = picture.pixels.iter().skip(picture.width / 2);
            middle.step_by(picture.width).copied().collect()
        })
        .unwrap_or_else(|| vec![[150, 140, 120, 100]]))
}
// ANCHOR_END: bands

impl Installation {
    /// Reads a picture. A file that does not exist is no mistake, but one that cannot be read
    /// is.
    pub(crate) fn read_picture(
        &self,
        path: &str,
        read: impl FnOnce(&[u8]) -> Option<Picture>,
    ) -> Result<Option<Picture>, FileError> {
        let (path, bytes) = match self.read_bytes(path) {
            Err(error) if matches!(error.problem, FileProblem::Missing) => {
                return Ok(None);
            }
            file => file?,
        };
        read(&bytes).map(Some).ok_or(FileError {
            path,
            problem: FileProblem::NotAPicture,
        })
    }
}

// ANCHOR: painted
/// Whether a pixel of a line drawing is black.
fn is_black(pixel: &[u8; 4]) -> bool {
    pixel[..3].iter().all(|part| *part < 64)
}

/// Gives a drawing with two colors two others.
fn two_colors(picture: &Picture, black: [u8; 3], other: [u8; 3]) -> Picture {
    let paint = |pixel| {
        let [r, g, b] = if is_black(pixel) { black } else { other };
        [r, g, b, 255]
    };
    Picture {
        pixels: picture.pixels.iter().map(paint).collect(),
        ..*picture
    }
}

/// Paints the Earth into a map that has only its coastlines, like a globe for children: the
/// sea is blue, and the land has the color that is common at its latitude.
fn earth(drawing: Picture) -> Picture {
    /// How many pixels are made of one, so that the coasts become curves.
    const FINER: usize = 8;
    const SEA: [f64; 3] = [24.0, 62.0, 116.0];
    /// Colors of the land at latitudes in degrees.
    const LAND: [(f64, [f64; 3]); 9] = [
        (-90.0, [240.0, 243.0, 247.0]),
        (-62.0, [240.0, 243.0, 247.0]),
        (-50.0, [116.0, 128.0, 80.0]),
        (0.0, [62.0, 112.0, 52.0]),
        (12.0, [104.0, 126.0, 66.0]),
        (24.0, [196.0, 170.0, 118.0]),
        (48.0, [94.0, 122.0, 68.0]),
        (64.0, [120.0, 126.0, 98.0]),
        (76.0, [240.0, 243.0, 247.0]),
    ];
    let sea = connected(&drawing, drawing.width / 2, drawing.height / 2);
    let is_land = |x: usize, y: usize| {
        let index = y.min(drawing.height - 1) * drawing.width + x % drawing.width;
        f64::from(u8::from(!sea[index]))
    };
    // How much land is around a place, in pixels of the drawing. Their centers are at .5.
    let land_near = |x: f64, y: f64| {
        let [x, y] = [x + drawing.width as f64 - 0.5, (y - 0.5).max(0.0)];
        let [left, top] = [x, y].map(|place| place.floor() as usize);
        let [right, low] = [x, y].map(f64::fract);
        let row = |y| is_land(left, y) * (1.0 - right) + is_land(left + 1, y) * right;
        row(top) * (1.0 - low) + row(top + 1) * low
    };
    let [width, height] = [drawing.width * FINER, drawing.height * FINER];
    let place = |pixel: usize| (pixel as f64 + 0.5) / FINER as f64;
    let pixels = (0..height).flat_map(|row| {
        let latitude = 90.0 - 180.0 * place(row) / drawing.height as f64;
        let above = LAND.partition_point(|(other, _)| *other <= latitude);
        let (south, low) = LAND[above - 1];
        let (north, high) = LAND.get(above).copied().unwrap_or((90.0, low));
        let share = (latitude - south) / (north - south);
        let ground: [f64; 3] =
            std::array::from_fn(|part| low[part] + share * (high[part] - low[part]));
        let land_near = &land_near;
        (0..width).map(move |column| {
            // The line of a coast is half on the land. A narrow edge is a little of both.
            let land = ((land_near(place(column), place(row)) - 0.5) * 4.0 + 0.5)
                .clamp(0.0, 1.0);
            let color = |part: usize| {
                (SEA[part] + land * (ground[part] - SEA[part])).round() as u8
            };
            [color(0), color(1), color(2), 255]
        })
    });
    Picture {
        width,
        height,
        pixels: pixels.collect(),
    }
}

/// The black pixels that can be reached from one of them without crossing a line. The map
/// goes around the globe, so its left edge touches the right one.
fn connected(picture: &Picture, x: usize, y: usize) -> Vec<bool> {
    let [width, height] = [picture.width, picture.height];
    let mut found = vec![false; picture.pixels.len()];
    let mut open = vec![(x, y)];
    while let Some((x, y)) = open.pop() {
        let index = y * width + x;
        if found[index] || !is_black(&picture.pixels[index]) {
            continue;
        }
        found[index] = true;
        open.extend([((x + 1) % width, y), ((x + width - 1) % width, y)]);
        open.extend(y.checked_sub(1).map(|y| (x, y)));
        open.extend(Some((x, y + 1)).filter(|(_, y)| *y < height));
    }
    found
}
// ANCHOR_END: painted

#[cfg(test)]
mod tests {
    use super::*;

    /// A drawing in letters: `#` is a line.
    fn drawing(rows: &[&str]) -> Picture {
        let pixels = rows.concat();
        Picture {
            width: rows[0].len(),
            height: rows.len(),
            pixels: pixels
                .chars()
                .map(|letter| match letter {
                    '#' => [0, 128, 0, 255],
                    _ => [0, 0, 0, 255],
                })
                .collect(),
        }
    }

    #[test]
    fn the_sea_goes_around_the_globe_and_not_over_a_coast() {
        let picture = drawing(&[
            "........", //
            ".####...", ".#..#...", ".####...", "........",
        ]);
        let sea = connected(&picture, 7, 2);
        let dry: Vec<_> = (0..sea.len()).filter(|index| !sea[*index]).collect();
        let island = [9, 10, 11, 12, 17, 18, 19, 20, 25, 26, 27, 28];
        assert_eq!(dry, island);
        // Across the edge of the map.
        assert!(connected(&drawing(&[".#......"]), 0, 0)[7]);
    }

    #[test]
    fn the_south_pole_is_white_and_the_sea_blue() {
        let picture = earth(drawing(&["........", "........", "########"]));
        assert_eq!((picture.width, picture.height), (64, 24));
        let [sea, pole] = [picture.pixels[0], picture.pixels[23 * 64]];
        assert!(sea[2] > 2 * sea[0]);
        assert!(pole[0] > 200);
    }

    #[test]
    fn a_body_without_files_is_plain() {
        let looks = Looks::read(&Installation::new("nowhere"), "Vesta");
        assert_eq!(looks.expect("no mistake"), Looks::default());
    }
}
