//! Maps of planets: the picture formats of the original's textures.
//!
//! New: the original leaves this to Windows and to its graphics clients. The formats are
//!   those of Microsoft; the order of the tiles was found by comparing them with each
//!   other (Volume 1, Chapter 21).

use std::borrow::Cow;

// ANCHOR: picture
/// A picture in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// How many pixels a row has.
    pub width: usize,
    /// The number of rows.
    pub height: usize,
    /// Red, green, blue and opacity, row by row from the top left corner.
    pub pixels: Vec<[u8; 4]>,
}
// ANCHOR_END: picture

/// The number with two or four bytes at a place, the smallest byte first.
fn number(bytes: &[u8], at: usize, size: usize) -> Option<usize> {
    let bytes = bytes.get(at..at + size)?.iter().rev();
    Some(bytes.fold(0, |number, byte| (number << 8) | usize::from(*byte)))
}

/// Unpacks rows in which equal bytes are written as their number and their value.
fn run_lengths(mut packed: &[u8], row: usize, height: usize) -> Vec<u8> {
    let mut pixels = vec![0; row * height];
    let [mut x, mut y] = [0, 0];
    let mut put = |x: &mut usize, y: usize, bytes: &mut dyn Iterator<Item = u8>| {
        for byte in bytes {
            if let Some(pixel) = pixels.get_mut(y * row + *x) {
                *pixel = byte;
            }
            *x += 1;
        }
    };
    while let [count, value, rest @ ..] = packed {
        packed = rest;
        match (*count, *value) {
            // A number of 0 has a special meaning: the end of a row, the end of the
            // picture, a jump, or bytes that are not packed.
            (0, 0) => [x, y] = [0, y + 1],
            (0, 1) => break,
            (0, 2) => {
                let [right, up, rest @ ..] = packed else {
                    break;
                };
                [x, y] = [x + usize::from(*right), y + usize::from(*up)];
                packed = rest;
            }
            (0, count) => {
                let count = usize::from(count);
                put(&mut x, y, &mut packed.iter().copied().take(count));
                packed = packed.get(count.next_multiple_of(2)..).unwrap_or_default();
            }
            (count, value) => {
                let equal = std::iter::repeat_n(value, usize::from(count));
                put(&mut x, y, &mut { equal });
            }
        }
    }
    pixels
}

impl Picture {
    // ANCHOR: bmp
    /// Reads a Windows bitmap with 24 bits per pixel or a table of up to 256 colors. For
    /// anything else the answer is `None`.
    pub fn bmp(bytes: &[u8]) -> Option<Self> {
        if !bytes.starts_with(b"BM") {
            return None;
        }
        let [width, height] = [number(bytes, 18, 4)?, number(bytes, 22, 4)?];
        if width.min(height) == 0 || width.max(height) > 1 << 14 {
            return None;
        }
        // The table of colors begins after two headers. The second one knows its size.
        let table = 14 + number(bytes, 14, 4)?;
        let pixels = bytes.get(number(bytes, 10, 4)?..)?;
        let [bits, compression] = [number(bytes, 28, 2)?, number(bytes, 30, 4)?];
        // Every row is filled up to a multiple of four bytes.
        let row = (width * bits / 8).next_multiple_of(4);
        let pixels = match (bits, compression) {
            (8 | 24, 0) => Cow::Borrowed(pixels),
            (8, 1) => Cow::Owned(run_lengths(pixels, row, height)),
            _ => return None,
        };
        let color = |bytes: &[u8]| {
            // Blue comes first.
            let color = bytes.first_chunk::<3>()?;
            Some([color[2], color[1], color[0], 255])
        };
        // The lowest row is the first.
        let places = (0..height)
            .rev()
            .flat_map(|y| (0..width).map(move |x| y * row + x * bits / 8));
        let pixels = places.map(|place| {
            let pixel = pixels.get(place..)?;
            if bits == 24 {
                color(pixel)
            } else {
                let entry = usize::from(*pixel.first()?);
                color(bytes.get(table + 4 * entry..)?)
            }
        });
        Some(Self {
            width,
            height,
            pixels: pixels.collect::<Option<_>>()?,
        })
    }
    // ANCHOR_END: bmp

    // ANCHOR: dds
    /// Reads a picture from the beginning of `bytes`, and returns the rest. It can be
    /// compressed as DXT1, DXT3 or DXT5, or have two to four bytes for each pixel.
    pub fn dds(bytes: &[u8]) -> Option<(Self, &[u8])> {
        const HEADER: usize = 128;
        if !bytes.starts_with(b"DDS ") {
            return None;
        }
        let [height, width] = [number(bytes, 12, 4)?, number(bytes, 16, 4)?];
        if width.min(height) == 0 || width.max(height) > 1 << 14 {
            return None;
        }
        // The others have eight more bytes in front of every block, with the opacity.
        let kind = bytes.get(84..88)?;
        let opacity = match kind {
            b"DXT1" => 0,
            b"DXT3" | b"DXT5" => 8,
            [0, 0, 0, 0] => {
                let (pixels, rest) = masked(bytes, HEADER, width * height)?;
                let picture = Self {
                    width,
                    height,
                    pixels,
                };
                return Some((picture, rest));
            }
            _ => return None,
        };
        if width % 4 != 0 || height % 4 != 0 {
            return None;
        }
        let size = width * height / 16 * (8 + opacity);
        let (blocks, rest) = bytes.get(HEADER..)?.split_at_checked(size)?;
        let mut pixels = vec![[0; 4]; width * height];
        for (index, block) in blocks.chunks_exact(8 + opacity).enumerate() {
            let (alpha, colors) = block.split_at(opacity);
            let opacities = match alpha.first_chunk() {
                Some(alpha) if kind == b"DXT5" => Some(Shades(*alpha).unpack()),
                // Four bits per pixel: 0 to 15 become 0 to 255.
                Some(alpha) => Some(std::array::from_fn(|inside| {
                    ((alpha[inside / 2] >> (inside % 2 * 4)) & 15) * 17
                })),
                None => None,
            };
            let [left, top] = [index % (width / 4) * 4, index / (width / 4) * 4];
            for (inside, mut color) in block_colors(colors, opacity == 0).enumerate() {
                if let Some(opacities) = opacities {
                    color[3] = opacities[inside];
                }
                pixels[(top + inside / 4) * width + left + inside % 4] = color;
            }
        }
        let picture = Self {
            width,
            height,
            pixels,
        };
        Some((picture, rest))
    }
    // ANCHOR_END: dds
}

// ANCHOR: masked
/// Pixels that are not compressed. The header says how many bits a pixel has, and which of
/// them belong to red, green, blue and the opacity.
fn masked(bytes: &[u8], start: usize, count: usize) -> Option<(Vec<[u8; 4]>, &[u8])> {
    let size = match number(bytes, 88, 4)? {
        bits @ (16 | 24 | 32) => bits / 8,
        _ => return None,
    };
    let mut masks = [0; 4];
    for (mask, at) in masks.iter_mut().zip((92..).step_by(4)) {
        *mask = number(bytes, at, 4)?;
    }
    let (pixels, rest) = bytes.get(start..)?.split_at_checked(size * count)?;
    let pixels = pixels.chunks_exact(size).map(|pixel| {
        let pixel = number(pixel, 0, size).unwrap_or_default();
        masks.map(|mask| match mask {
            // A picture without bits for the opacity is opaque.
            0 => 255,
            // The lowest bit of the mask is the unit of this part.
            mask => ((pixel & mask) * 255 / mask) as u8,
        })
    });
    Some((pixels.collect(), rest))
}
// ANCHOR_END: masked

// ANCHOR: block
/// The 16 colors of a block of 4 × 4 pixels. It has two colors in 16 bits each, and two
/// bits per pixel that say where between the two its color lies.
fn block_colors(block: &[u8], may_be_clear: bool) -> impl Iterator<Item = [u8; 4]> {
    let word = |at: usize| u32::from(block[at]) | u32::from(block[at + 1]) << 8;
    let [first, second] = [word(0), word(2)];
    // Five bits for red, six for green, five for blue.
    let color = |word: u32| {
        [(word >> 11, 31), (word >> 5 & 63, 63), (word & 31, 31)]
            .map(|(part, largest)| part * 255 / largest)
    };
    let [a, b] = [first, second].map(color);
    let mix = |[p, q]: [u32; 2]| -> [u8; 4] {
        let part = |i: usize| ((a[i] * p + b[i] * q) / (p + q)) as u8;
        [part(0), part(1), part(2), 255]
    };
    let palette = if first > second || !may_be_clear {
        [[1, 0], [0, 1], [2, 1], [1, 2]].map(mix)
    } else {
        // The order of the two colors says that the last one is transparent.
        [mix([1, 0]), mix([0, 1]), mix([1, 1]), [0; 4]]
    };
    let places = word(4) | word(6) << 16;
    (0..16).map(move |pixel| palette[(places >> (2 * pixel) & 3) as usize])
}
// ANCHOR_END: block

// ANCHOR: shades
/// The opacity of 4 × 4 pixels in a DXT5 picture: two values, and three bits per pixel
/// that say where between the two it lies. Graphics cards know such blocks without
/// colors, too, under the name BC4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shades(pub [u8; 8]);

impl Shades {
    /// The eight values that the pixels can have.
    fn palette([first, second]: [u8; 2]) -> [u8; 8] {
        let [a, b] = [first, second].map(u16::from);
        let between = |step: usize, steps: u16| {
            let step = step as u16 - 1;
            ((a * (steps - step) + b * step) / steps) as u8
        };
        std::array::from_fn(|index| match index {
            0 => first,
            1 => second,
            _ if first > second => between(index, 7),
            6 => 0,
            7 => 255,
            _ => between(index, 5),
        })
    }

    /// The values of the pixels, row by row.
    pub fn unpack(self) -> [u8; 16] {
        let [first, second, places @ ..] = self.0;
        let palette = Self::palette([first, second]);
        let places = places.iter().rev();
        let places = places.fold(0_u64, |bits, byte| bits << 8 | u64::from(*byte));
        std::array::from_fn(|pixel| palette[(places >> (3 * pixel) & 7) as usize])
    }

    /// The block that comes nearest to these values.
    pub fn pack(pixels: [u8; 16]) -> Self {
        let first = pixels.iter().copied().max().unwrap_or(0);
        let second = pixels.iter().copied().min().unwrap_or(0);
        let palette = Self::palette([first, second]);
        let nearest = |pixel: u8| {
            let entries = palette.iter().enumerate();
            let entry = entries.min_by_key(|(_, entry)| entry.abs_diff(pixel));
            entry.map_or(0, |(index, _)| index as u64)
        };
        let places = pixels.iter().rev();
        let places = places.fold(0, |bits, pixel| bits << 3 | nearest(*pixel));
        let places = places.to_le_bytes();
        Self(std::array::from_fn(|byte| match byte {
            0 => first,
            1 => second,
            _ => places[byte - 2],
        }))
    }
}
// ANCHOR_END: shades

// ANCHOR: globe
/// How many tiles go around the globe in each row from the pole to the equator, for the
/// levels from the fifth on.
const ROWS: [&[usize]; 4] = [
    &[4],
    &[4, 8],
    &[6, 12, 16, 16],
    &[6, 12, 18, 24, 28, 30, 32, 32],
];

/// Whether all these tiles are squares of the same size. In a damaged file they may not be.
fn fit_together(tiles: &&[Picture]) -> bool {
    let size = tiles.first().map_or(0, |tile| tile.width);
    tiles
        .iter()
        .all(|tile| [tile.width, tile.height] == [size; 2])
}

impl Picture {
    /// Reads the map of a whole globe from a texture file of the original (`.tex`).
    /// Such a file has the same map in several sizes, each cut into more tiles than the
    /// one before. The result has the finest level that is not larger than `largest`.
    ///
    /// The left edge is at 180 degrees west, and the top at the north pole.
    pub fn globe(bytes: &[u8], largest: usize) -> Option<Self> {
        let tiles: Vec<_> =
            std::iter::successors(Self::dds(bytes), |(_, rest)| Self::dds(rest))
                .map(|(tile, _)| tile)
                .collect();
        // The first three levels have one picture each. The fourth one has two, for the
        // west and the east, and all others have two halves, for the north and the
        // south.
        let mut begin = 5;
        let mut finest = None;
        for rows in ROWS.into_iter().take(largest.saturating_sub(4)) {
            let count = rows.iter().sum::<usize>();
            let level = tiles.get(begin..begin + 2 * count);
            let Some(level) = level.filter(fit_together) else {
                break;
            };
            begin += 2 * count;
            finest = Some((rows, level.split_at(count)));
        }
        if let Some((rows, (north, south))) = finest {
            let north = Self::half(north, rows);
            // The southern half is made like the northern one and stands on its head.
            let south = Self::half(south, rows).pixels.into_iter().rev();
            return Some(Self {
                height: 2 * north.height,
                pixels: north.pixels.into_iter().chain(south).collect(),
                ..north
            });
        }
        match tiles.get(3..5).filter(fit_together) {
            Some(sides) if largest >= 4 => Some(Self::half(sides, &[2])),
            _ => tiles.into_iter().take(largest.min(3)).next_back(),
        }
    }

    /// Puts the tiles of a hemisphere together. Near the pole there are fewer of them,
    /// and they are stretched.
    fn half(tiles: &[Self], rows: &[usize]) -> Self {
        let size = tiles[0].width;
        let width = size * rows.last().copied().unwrap_or(1);
        let mut pixels = Vec::with_capacity(width * size * rows.len());
        let mut begin = 0;
        for &around in rows {
            let row = &tiles[begin..begin + around];
            begin += around;
            for y in 0..size {
                pixels.extend((0..width).map(|x| {
                    let across = x * around * size / width;
                    row[across / size].pixels[y * size + across % size]
                }));
            }
        }
        Self {
            width,
            height: size * rows.len(),
            pixels,
        }
    }
    // ANCHOR_END: globe

    // ANCHOR: halved
    /// The same picture in half the size. Every pixel is the mean of four.
    pub fn halved(&self) -> Self {
        let [width, height] = [self.width, self.height].map(|size| (size / 2).max(1));
        let pixel = |x: usize, y: usize| {
            self.pixels[y.min(self.height - 1) * self.width + x.min(self.width - 1)]
        };
        let pixels = (0..height).flat_map(|y| (0..width).map(move |x| (2 * x, 2 * y)));
        let pixels = pixels.map(|(x, y)| {
            let four = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)];
            let four = four.map(|(x, y)| pixel(x, y));
            std::array::from_fn(|part| {
                let sum: u16 = four.iter().map(|pixel| u16::from(pixel[part])).sum();
                (sum / 4) as u8
            })
        });
        Self {
            width,
            height,
            pixels: pixels.collect(),
        }
    }
    // ANCHOR_END: halved
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];

    /// The headers of a bitmap.
    fn header(width: u32, height: u32, bits: u16, start: u32) -> Vec<u8> {
        let mut bytes = b"BM".to_vec();
        bytes.extend([0; 8]);
        for number in [start, 40, width, height] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend([1, 0]);
        bytes.extend(bits.to_le_bytes());
        bytes.resize(54, 0);
        bytes
    }

    #[test]
    fn a_bitmap_has_its_lowest_row_first() {
        let mut bytes = header(1, 2, 24, 54);
        // Blue, green, red, and one byte to fill the row.
        bytes.extend([255, 0, 0, 0]);
        bytes.extend([0, 0, 255, 0]);
        let picture = Picture::bmp(&bytes).expect("a bitmap");
        assert_eq!((picture.width, picture.height), (1, 2));
        assert_eq!(picture.pixels, [RED, BLUE]);

        // The same with a table of colors.
        let mut bytes = header(1, 2, 8, 62);
        bytes.extend([0, 0, 255, 0, 255, 0, 0, 0]);
        bytes.extend([1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(Picture::bmp(&bytes).as_ref(), Some(&picture));
        assert_eq!(Picture::bmp(&bytes[..64]), None);

        // Newer programs write a longer header, and the table comes after it.
        bytes.splice(54..54, [9; 84]);
        [bytes[10], bytes[14]] = [62 + 84, 40 + 84];
        assert_eq!(Picture::bmp(&bytes), Some(picture));
        assert_eq!(Picture::bmp(&header(0, 2, 24, 54)), None);
    }

    #[test]
    fn equal_bytes_may_be_counted() {
        let packed = [
            3, 7, 0, 3, 1, 2, 3, 0, 0,
            0, // Three times 7, then 1 2 3, and the row ends.
            0, 2, 4, 0, 2, 9, 0, 1, 5,
            5, // Four to the right, twice 9, and the end.
        ];
        let rows = [[7, 7, 7, 1, 2, 3, 0, 0], [0, 0, 0, 0, 9, 9, 0, 0]];
        assert_eq!(run_lengths(&packed, 8, 2), rows.concat());
        // A file that ends too early or runs over the edge is no reason to stop.
        assert_eq!(run_lengths(&[0], 4, 1), [0; 4]);
        assert_eq!(run_lengths(&[9, 1, 0, 9, 1], 4, 1), [1; 4]);
    }

    /// A tile of 4 × 4 pixels. The first pixel is red, and the others are blue.
    fn tile(kind: &[u8; 4]) -> Vec<u8> {
        let mut bytes = b"DDS ".to_vec();
        bytes.resize(128, 0);
        bytes[12] = 4;
        bytes[16] = 4;
        bytes[84..88].copy_from_slice(kind);
        if kind == b"DXT3" {
            bytes.extend([0xf8, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]);
        }
        // Red is 0b11111_000000_00000 and blue 0b11111. Two bits per pixel choose.
        bytes.extend([0x00, 0xf8, 0x1f, 0x00, 0b0101_0100, 0x55, 0x55, 0x55]);
        bytes
    }

    #[test]
    fn a_block_has_two_colors_and_what_lies_between() {
        let bytes = [tile(b"DXT1"), tile(b"DXT3")].concat();
        let (first, rest) = Picture::dds(&bytes).expect("a picture");
        let mut expected = vec![BLUE; 16];
        expected[0] = RED;
        assert_eq!(first.pixels, expected);
        let (second, rest) = Picture::dds(rest).expect("another one");
        expected[0][3] = 8 * 17;
        assert_eq!(second.pixels, expected);
        assert!(rest.is_empty());
        assert_eq!(Picture::dds(rest), None);

        // 0 0 1 1, 2 2 3 3: the colors in between.
        let block = [0x00, 0xf8, 0x1f, 0x00, 0b0101_0000, 0b1111_1010, 0, 0];
        let colors: Vec<_> = block_colors(&block, true).collect();
        assert_eq!(colors[..4], [RED, RED, BLUE, BLUE]);
        let [near_red, near_blue] = [[170, 0, 85, 255], [85, 0, 170, 255]];
        assert_eq!(colors[4..8], [near_red, near_red, near_blue, near_blue]);
    }

    #[test]
    fn a_header_says_which_bits_are_red() {
        let picture = |bits: u32, masks: [u32; 4], pixels: &[u8]| {
            let mut bytes = b"DDS ".to_vec();
            bytes.resize(128, 0);
            let numbers = [(12, 1), (16, 2), (88, bits)];
            let masks = [92, 96, 100, 104].into_iter().zip(masks);
            for (at, number) in numbers.into_iter().chain(masks) {
                bytes[at..at + 4].copy_from_slice(&u32::to_le_bytes(number));
            }
            bytes.extend(pixels);
            bytes.push(7);
            let (picture, rest) = Picture::dds(&bytes).expect("a picture");
            assert_eq!(rest, [7]);
            picture.pixels
        };
        let four_bits = [0x0f00, 0x00f0, 0x000f, 0xf000];
        let seen = picture(16, four_bits, &[0x1f, 0x82, 0x00, 0x0f]);
        assert_eq!(seen, [[34, 17, 255, 136], [255, 0, 0, 0]]);
        // Three bytes, and no opacity.
        let bytes = [0xff_0000, 0xff00, 0xff, 0];
        let seen = picture(24, bytes, &[1, 2, 3, 0, 0, 255]);
        assert_eq!(seen, [[3, 2, 1, 255], [255, 0, 0, 255]]);
    }

    #[test]
    fn shades_lie_between_two_values() {
        // 0, 1, 2 to 7 are in the first eight pixels, and 0 in all others.
        let places = 0o76_543_210_u64.to_le_bytes();
        let block = |first, second| {
            let mut block = [first, second, 0, 0, 0, 0, 0, 0];
            block[2..].copy_from_slice(&places[..6]);
            Shades(block).unpack()
        };
        assert_eq!(block(140, 0)[..8], [140, 0, 120, 100, 80, 60, 40, 20]);
        assert_eq!(block(0, 100)[..8], [0, 100, 20, 40, 60, 80, 0, 255]);

        let flat = [77; 16];
        assert_eq!(Shades::pack(flat).unpack(), flat);
        let slope: [u8; 16] = std::array::from_fn(|pixel| 10 * pixel as u8);
        let packed = Shades::pack(slope).unpack();
        // The steps are 150/7 apart.
        assert!(slope.iter().zip(packed).all(|(a, b)| a.abs_diff(b) <= 11));
    }

    #[test]
    fn the_south_stands_on_its_head() {
        // Levels one to four, and four tiles for each half in the fifth.
        let bytes = tile(b"DXT1").repeat(5 + 8);
        let globe = Picture::globe(&bytes, 8).expect("a globe");
        assert_eq!((globe.width, globe.height), (16, 8));
        let red: Vec<_> = globe
            .pixels
            .iter()
            .enumerate()
            .filter(|(_, pixel)| **pixel == RED)
            .map(|(index, _)| (index % 16, index / 16))
            .collect();
        let top = [0, 4, 8, 12].map(|x| (x, 0));
        let bottom = [3, 7, 11, 15].map(|x| (x, 7));
        assert_eq!(red, [top, bottom].concat());
        // Smaller ones if we want no more, or if there is no more.
        let width = |tiles, largest| {
            Picture::globe(&tile(b"DXT1").repeat(tiles), largest)
                .map(|globe| globe.width)
        };
        assert_eq!([width(13, 4), width(5, 8)], [Some(8), Some(8)]);
        assert_eq!([width(13, 3), width(2, 8)], [Some(4), Some(4)]);
        assert_eq!(width(0, 8), None);
    }

    #[test]
    fn tiles_of_different_sizes_are_no_globe() {
        let mut wide = tile(b"DXT1");
        wide[16] = 8;
        wide.extend([0; 8]);
        let tiles = |count| tile(b"DXT1").repeat(count);
        let width = |bytes: &[u8]| Picture::globe(bytes, 8).map(|globe| globe.width);
        // The finest level is damaged, so the one before it has to do.
        let globe = [tiles(5), wide.clone(), tiles(7)].concat();
        assert_eq!(width(&globe), Some(8));
        assert_eq!(width(&[tiles(3), wide.clone(), tiles(1)].concat()), Some(4));
        // A picture without pixels ends the file.
        let mut empty = tile(b"DXT1");
        empty[16] = 0;
        assert_eq!(Picture::dds(&empty), None);
    }

    #[test]
    fn half_the_size_has_the_same_mean() {
        let picture = Picture {
            width: 2,
            height: 2,
            pixels: vec![RED, BLUE, BLUE, RED],
        };
        let half = picture.halved();
        assert_eq!((half.width, half.height), (1, 1));
        assert_eq!(half.pixels, [[127, 0, 127, 255]]);
        assert_eq!(half.halved(), half);
    }
}
