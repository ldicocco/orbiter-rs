//! A picture made of pixels, into which a [`Sketch`] is drawn by the processor.
//!
//! New: the original leaves this to the graphics client (`oapi::Sketchpad`).

use glam::{DVec2, Vec2Swizzles};

use crate::sketch::{Ink, Mark, Sketch};

// ANCHOR: canvas
/// A black picture, or a clear glass, that can get lines of light.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canvas {
    width: u32,
    height: u32,
    /// Red, green, blue and opacity, from the upper left corner, row by row.
    pixels: Vec<[u8; 4]>,
}

impl Canvas {
    /// A black picture with this width and height.
    pub fn new([width, height]: [u32; 2]) -> Self {
        let count = u64::from(width) * u64::from(height);
        let count = usize::try_from(count).expect("a picture fits into the memory");
        Self {
            width,
            height,
            pixels: vec![[0, 0, 0, 255]; count],
        }
    }

    /// A clear glass with this width and height.
    pub fn clear(size: [u32; 2]) -> Self {
        let mut canvas = Self::new(size);
        canvas.pixels.fill([0; 4]);
        canvas
    }

    /// The width and the height, in pixels.
    pub fn size(&self) -> [u32; 2] {
        [self.width, self.height]
    }

    /// All bytes of the picture, four for each pixel.
    pub fn bytes(&self) -> &[u8] {
        self.pixels.as_flattened()
    }

    // ANCHOR: glass
    /// The bytes of a glass for a graphics card that puts it before another picture. Where
    /// nothing is drawn, everybody sees what is behind the glass.
    pub fn glass(&self) -> Vec<u8> {
        let mix = |&[red, green, blue, cover]: &[u8; 4]| {
            let light = [red, green, blue].map(light_of);
            // Light covers as much as it shines. An area covers everything.
            let cover = f64::from(cover) / 255.0;
            let opacity = light.into_iter().fold(cover, f64::max);
            if opacity == 0.0 {
                return [0; 4];
            }
            let [red, green, blue] = light.map(|part| number_of(part / opacity));
            [red, green, blue, (255.0 * opacity).round() as u8]
        };
        self.pixels.iter().flat_map(mix).collect()
    }
    // ANCHOR_END: glass

    /// The color at a column and a row, or `None` outside of the picture.
    pub fn pixel(&self, column: i32, row: i32) -> Option<Ink> {
        let &[red, green, blue, _] = self.pixels.get(self.place(column, row)?)?;
        Some(Ink([red, green, blue]))
    }

    fn place(&self, column: i32, row: i32) -> Option<usize> {
        let column = u32::try_from(column).ok().filter(|x| *x < self.width)?;
        let row = u32::try_from(row).ok().filter(|y| *y < self.height)?;
        let [column, row, width] =
            [column, row, self.width].map(|number| usize::try_from(number).ok());
        Some(row? * width? + column?)
    }

    // ANCHOR: light
    /// Puts light onto a part of a pixel, if the pixel is in the picture.
    fn shine(&mut self, column: i32, row: i32, ink: Ink, part: f64) {
        let place = self.place(column, row);
        if let Some(pixel) = place.and_then(|place| self.pixels.get_mut(place)) {
            brighten(pixel, ink, part);
        }
    }
    // ANCHOR_END: light
}
// ANCHOR_END: canvas

// ANCHOR: light_of
/// The light of a pixel whose color has this number, from 0 to 1. Half the number is
/// about a fifth of the light: this is the standard sRGB.
fn light_of(number: u8) -> f64 {
    match f64::from(number) / 255.0 {
        dark if dark <= 0.04045 => dark / 12.92,
        part => ((part + 0.055) / 1.055).powf(2.4),
    }
}

/// The number for a light from 0 to 1, the other way round.
fn number_of(light: f64) -> u8 {
    let part = if light <= 0.0031308 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    };
    (255.0 * part).round() as u8
}
// ANCHOR_END: light_of

// ANCHOR: brighten
/// Where two lines meet, the brighter one counts: so a pixel under the joint of a line does
/// not become brighter than the line.
fn brighten(pixel: &mut [u8; 4], Ink(ink): Ink, part: f64) {
    for (old, new) in pixel.iter_mut().zip(ink) {
        *old = (*old).max((f64::from(new) * part).round() as u8);
    }
}
// ANCHOR_END: brighten

// ANCHOR: draw
/// The width of a line, in the units of the drawing.
const PEN: f64 = 1.0;

impl Canvas {
    /// Draws everything in a sketch. A unit of the sketch has so many pixels.
    pub fn draw(&mut self, sketch: &Sketch, scale: f64) {
        // A line is never thinner than a pixel.
        let width = (PEN * scale).max(1.0);
        for (ink, mark) in sketch.marks() {
            let mut line = |points: &[DVec2]| {
                for ends in points.windows(2) {
                    self.line([ends[0] * scale, ends[1] * scale], width, ink);
                }
            };
            match mark {
                Mark::Line(points) => line(points),
                Mark::Words(words) => words.strokes().for_each(|points| line(&points)),
                Mark::Area(corners) => {
                    let corners: Vec<_> =
                        corners.iter().map(|corner| *corner * scale).collect();
                    self.area(&corners, ink);
                }
            }
        }
    }

    // ANCHOR: line
    /// A straight line.
    fn line(&mut self, [from, to]: [DVec2; 2], width: f64, ink: Ink) {
        let way = to - from;
        let is_flat = way.x.abs() >= way.y.abs();
        // For every column of a flat line, or every row of a steep one, only the pixels
        // near the line are asked.
        let swapped = |point: DVec2| if is_flat { point } else { point.yx() };
        let [begin, end] = [swapped(from), swapped(to)];
        let slope = (end.y - begin.y) / (end.x - begin.x);
        let slope = if slope.is_finite() { slope } else { 0.0 };
        // Half a line, and half the diagonal of a pixel.
        let reach = width / 2.0 + 0.75;
        // A line can end far outside of the picture. Nobody has to walk there.
        let picture = swapped(DVec2::new(self.width.into(), self.height.into()));
        let first = (begin.x.min(end.x) - reach).max(0.0);
        let last = (begin.x.max(end.x) + reach).min(picture.x);
        for along in first.floor() as i32..=last.ceil() as i32 {
            let middle = begin.y + slope * (f64::from(along) + 0.5 - begin.x);
            let beside = reach * f64::hypot(1.0, slope);
            let low = (middle - beside).max(0.0);
            let high = (middle + beside).min(picture.y);
            for across in low.floor() as i32..=high.ceil() as i32 {
                let center = DVec2::new(f64::from(along), f64::from(across)) + 0.5;
                let part = covered(center, [begin, end], width);
                let [column, row] = if is_flat {
                    [along, across]
                } else {
                    [across, along]
                };
                self.shine(column, row, ink, part);
            }
        }
    }
    // ANCHOR_END: line

    // ANCHOR: area
    /// A filled area. Its outline may cross itself. On glass, it is like paper: nobody sees
    /// what is behind it.
    fn area(&mut self, corners: &[DVec2], ink: Ink) {
        /// A row of pixels is cut into thin slices.
        const SLICES: i32 = 4;
        let heights = || corners.iter().map(|corner| corner.y);
        let top = heights().fold(f64::from(self.height), f64::min).max(0.0);
        let bottom = heights().fold(0.0, f64::max).min(self.height.into());
        let width = f64::from(self.width);
        let rows = top.floor() as usize..bottom.ceil() as usize;
        let pixels = self.pixels.chunks_exact_mut(self.width.max(1) as usize);
        for (pixels, row) in pixels.zip(0..).take(rows.end).skip(rows.start) {
            let mut parts = vec![0.0; pixels.len()];
            for slice in 0..SLICES {
                let part = (f64::from(slice) + 0.5) / f64::from(SLICES);
                for [begin, end] in inside_at(corners, f64::from(row) + part) {
                    let [begin, end] = [begin, end].map(|x| x.clamp(0.0, width));
                    let columns = begin.floor() as usize..end.ceil() as usize;
                    let lefts = (columns.start as u32..).map(f64::from);
                    for (part, left) in parts[columns].iter_mut().zip(lefts) {
                        let covered = end.min(left + 1.0) - begin.max(left);
                        *part += covered / f64::from(SLICES);
                    }
                }
            }
            for (pixel, part) in pixels.iter_mut().zip(parts) {
                brighten(pixel, ink, part);
                pixel[3] = pixel[3].max((255.0 * part).round() as u8);
            }
        }
    }
    // ANCHOR_END: area
}
// ANCHOR_END: draw

// ANCHOR: covered
/// The part of a pixel, a square with a side of 1, that is on the inner side of a straight
/// edge. The center of the pixel is so far inside, and the edge has this direction.
fn inside(distance: f64, edge: DVec2) -> f64 {
    let edge = edge.abs();
    let [long, short] = [edge.max_element(), edge.min_element()];
    // Closer than this to the edge, the edge cuts two opposite sides of the square.
    // From here up to the farthest corner it only cuts off a triangle.
    let sides = (long - short) / 2.0;
    let corner = (long + short) / 2.0;
    let outside = |near: f64| match near {
        near if near <= sides => 0.5 - near / long,
        near if near < corner => (corner - near).powi(2) / (2.0 * long * short),
        _ => 0.0,
    };
    if distance < 0.0 {
        outside(-distance)
    } else {
        1.0 - outside(distance)
    }
}

/// The part of a pixel under a line. The line goes on for half its width at both ends, so
/// that nothing is missing where two lines meet.
fn covered(pixel: DVec2, [from, to]: [DVec2; 2], width: f64) -> f64 {
    let way = (to - from).normalize_or(DVec2::X);
    let place = pixel - (from + to) / 2.0;
    let half_length = (from.distance(to) + width) / 2.0;
    // Between two parallel edges is what neither of them cuts off.
    let between = |place: f64, half: f64, edge: DVec2| {
        inside(half - place, edge) + inside(half + place, edge) - 1.0
    };
    between(place.dot(way.perp()), width / 2.0, way)
        * between(place.dot(way), half_length, way.perp())
}
// ANCHOR_END: covered

// ANCHOR: inside_at
/// The parts of a horizontal line that are inside of an area. Each time the line
/// crosses the outline, it changes sides.
fn inside_at(corners: &[DVec2], height: f64) -> Vec<[f64; 2]> {
    let next = corners.iter().cycle().skip(1);
    let edges = corners.iter().zip(next);
    let mut crossings: Vec<_> = edges
        .filter(|(from, to)| (from.y > height) != (to.y > height))
        .map(|(from, to)| {
            from.x + (height - from.y) / (to.y - from.y) * (to.x - from.x)
        })
        .collect();
    crossings.sort_by(f64::total_cmp);
    crossings.as_chunks().0.to_vec()
}
// ANCHOR_END: inside_at

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketch::Align;

    const WHITE: Ink = Ink([255; 3]);

    fn light(canvas: &Canvas) -> f64 {
        let red = canvas
            .pixels
            .iter()
            .map(|[red, ..]| f64::from(*red) / 255.0);
        red.sum()
    }

    // ANCHOR: test_light
    #[test]
    fn a_line_is_as_bright_in_every_direction() {
        for degrees in (0..=90).step_by(5) {
            let way = DVec2::from_angle(f64::from(degrees).to_radians()) * 80.0;
            let mut sketch = Sketch::new(WHITE);
            sketch.line([DVec2::splat(10.3), DVec2::splat(10.3) + way]);
            let mut canvas = Canvas::new([100, 100]);
            canvas.draw(&sketch, 1.0);
            // Its length is 80 and half a pixel at each end, and its width is 1.
            let light = light(&canvas);
            assert!((light - 81.0).abs() < 0.2, "{degrees}: {light}");
        }
    }
    // ANCHOR_END: test_light

    #[test]
    fn a_line_through_the_middle_of_pixels_is_sharp() {
        let mut sketch = Sketch::new(WHITE);
        sketch.line([DVec2::new(2.5, 3.5), DVec2::new(6.5, 3.5)]);
        let mut canvas = Canvas::new([10, 8]);
        canvas.draw(&sketch, 1.0);
        let row = |row| (0..10).map(move |column| (column, row));
        let red = |(column, row)| canvas.pixel(column, row).map(|Ink([red, ..])| red);
        let line: Vec<_> = row(3).filter_map(red).collect();
        assert_eq!(line, [0, 0, 255, 255, 255, 255, 255, 0, 0, 0]);
        assert!(row(2).chain(row(4)).filter_map(red).all(|red| red == 0));
        assert_eq!(canvas.pixel(10, 0), None);
        assert_eq!(canvas.pixel(0, -1), None);
    }

    #[test]
    fn an_area_has_its_size() {
        let mut sketch = Sketch::new(WHITE);
        let corners = [(2.0, 2.0), (7.5, 2.0), (7.5, 5.0), (2.0, 5.0)];
        sketch.area(corners.map(DVec2::from));
        let mut canvas = Canvas::new([20, 20]);
        canvas.draw(&sketch, 1.0);
        assert!((light(&canvas) - 16.5).abs() < 0.02);
        // Twice as large, and partly outside of the picture.
        let mut canvas = Canvas::new([10, 20]);
        canvas.draw(&sketch, 2.0);
        assert!((light(&canvas) - 36.0).abs() < 0.02);
    }

    #[test]
    fn a_line_that_ends_far_away_costs_nothing() {
        for end in [DVec2::new(1e12, 3.5), DVec2::new(6.5, -1e12)] {
            let mut sketch = Sketch::new(WHITE);
            sketch.line([DVec2::new(6.5, 3.5), end]);
            let mut canvas = Canvas::new([10, 8]);
            canvas.draw(&sketch, 1.0);
            // From the middle of a pixel, and half a width before it, to the edge.
            assert!((light(&canvas) - 4.0).abs() < 0.01, "{}", light(&canvas));
        }
    }

    // ANCHOR: test_glass
    /// What a graphics card shows: the glass before a gray wall.
    #[test]
    fn glass_before_black_looks_like_a_black_picture() {
        let leaf = Ink([17, 153, 40]);
        let mut sketch = Sketch::new(leaf);
        let corners = [(6.0, 0.0), (9.0, 0.0), (9.0, 4.0), (6.0, 4.0)];
        sketch.area(corners.map(DVec2::from));
        sketch.line([DVec2::new(0.5, 1.2), DVec2::new(3.5, 2.9)]);
        let size = [10, 4];
        let [mut black, mut glass] = [Canvas::new(size), Canvas::clear(size)];
        black.draw(&sketch, 1.0);
        glass.draw(&sketch, 1.0);
        let glass = glass.glass();
        let (glass, _) = glass.as_chunks::<4>();
        let before = |wall: u8| {
            let mix = move |&[red, green, blue, opacity]: &[u8; 4]| {
                let opacity = f64::from(opacity) / 255.0;
                [red, green, blue].map(|part| {
                    light_of(part) * opacity + light_of(wall) * (1.0 - opacity)
                })
            };
            glass.iter().map(mix)
        };
        for (seen, [red, green, blue, _]) in before(0).zip(&black.pixels) {
            for (seen, number) in seen.into_iter().zip([red, green, blue]) {
                assert!((seen - light_of(*number)).abs() < 0.003, "{number}: {seen}");
            }
        }
        // An area hides the wall. Light on glass does not, and it makes nothing darker.
        let gray: Vec<_> = before(90).collect();
        let shown = gray[7].map(number_of);
        assert_eq!(shown, leaf.0);
        assert_eq!(gray[5].map(number_of), [90; 3]);
        let wall = light_of(90);
        for [red, green, blue] in &gray[..6] {
            let brightest = red.max(*green).max(*blue);
            assert!(brightest > wall - 1e-9, "{brightest} before {wall}");
        }
    }
    // ANCHOR_END: test_glass

    #[test]
    fn numbers_and_light_fit_together() {
        assert!((0..=255).all(|number| number_of(light_of(number)) == number));
        assert!((light_of(128) - 0.2159).abs() < 1e-4);
    }

    #[test]
    fn nothing_outside_of_the_picture_matters() {
        let mut sketch = Sketch::new(WHITE);
        sketch.line([DVec2::new(-1e3, 5.0), DVec2::new(1e3, 7.0)]);
        sketch.write("far away", DVec2::new(500.0, -30.0), Align::End, 9.0);
        sketch.line([DVec2::splat(4.5); 2]);
        let mut canvas = Canvas::new([10, 10]);
        canvas.draw(&sketch, 1.0);
        assert_eq!(canvas.pixel(4, 4), Some(WHITE));
        assert_eq!(canvas.pixels.len(), 100);
    }
}
