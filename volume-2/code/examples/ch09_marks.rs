// harness: run
//! Chapter 9: where the marks of the head-up display are, and the whole glass as text.

use orbiter_core::camera::{Aperture, View, Viewfinder};
use orbiter_core::frames::turn;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::hud::{Glass, INKS, orbit};
use orbiter_core::sketch::{Mark, Sketch, Words};

const SIZE: [f64; 2] = [1280.0, 720.0];

// ANCHOR: glass
/// A pilot who looks ahead, in a ship that is turned out of the direction of flight: to the
/// right, up, and with the right wing down, in degrees.
fn glass([right, up, bank]: [f64; 3]) -> Glass {
    // Prograde is z, the normal is y, and away from the planet is x.
    let attitude = turn(DVec3::Y * -right.to_radians())
        * turn(DVec3::X * up.to_radians())
        * turn(DVec3::Z * bank.to_radians());
    let view = View {
        position: DVec3::ZERO,
        attitude,
    };
    Glass {
        finder: Viewfinder {
            view,
            aperture: Aperture::new(25_f64.to_radians()),
            size: SIZE,
        },
        nose: attitude * DVec3::Z,
        ink: INKS[0],
    }
}
// ANCHOR_END: glass

// ANCHOR: print
/// A page of letters, with the middle of the glass on it.
struct Page {
    rows: Vec<Vec<char>>,
}

impl Page {
    /// The part of the glass behind a letter, in pixels.
    const CELL: DVec2 = DVec2::new(9.0, 20.0);
    const COLUMNS: u16 = 98;

    fn new() -> Self {
        Self {
            rows: vec![vec![' '; Self::COLUMNS.into()]; 36],
        }
    }

    /// Puts a letter at a place of the glass, so many columns to the right of it.
    fn put(&mut self, place: DVec2, columns: usize, letter: char) {
        let left = (SIZE[0] - Self::CELL.x * f64::from(Self::COLUMNS)) / 2.0;
        let place = ((place - DVec2::X * left) / Self::CELL).floor();
        if place.min_element() >= 0.0 {
            let row = self.rows.get_mut(place.y as usize);
            if let Some(spot) =
                row.and_then(|row| row.get_mut(place.x as usize + columns))
            {
                *spot = letter;
            }
        }
    }

    /// A line, as a letter every few pixels.
    fn line(&mut self, [from, to]: [DVec2; 2]) {
        let letter = match (to - from).abs() {
            way if way.y < 0.3 * way.x => '-',
            way if way.x < 0.3 * way.y => '|',
            _ => '*',
        };
        let steps = (from.distance(to) / 4.0).ceil().max(1.0) as i32;
        for step in 0..=steps {
            let part = f64::from(step) / f64::from(steps);
            self.put(from.lerp(to, part), 0, letter);
        }
    }

    /// Words in a row, with their middle where it is on the glass.
    fn words(&mut self, words: &Words) {
        let middle = words.left() + words.width() / 2.0;
        let half = words.text.chars().map(|_| Self::CELL.x / 2.0).sum::<f64>();
        let begin = DVec2::new(middle - half + 0.1, words.at.y);
        for (column, letter) in words.text.chars().enumerate() {
            self.put(begin, column, letter);
        }
    }
}

/// A drawing as text.
fn print(sketch: &Sketch) {
    let mut page = Page::new();
    for (_, mark) in sketch.marks() {
        if let Mark::Line(points) = mark {
            points
                .windows(2)
                .for_each(|ends| page.line([ends[0], ends[1]]));
        }
    }
    // The words come last, so that no line covers them.
    for (_, mark) in sketch.marks() {
        if let Mark::Words(words) = mark {
            page.words(words);
        }
    }
    for row in page.rows {
        println!("{}", row.into_iter().collect::<String>().trim_end());
    }
}
// ANCHOR_END: print

fn main() {
    // A circular orbit, 400 kilometers above the Earth.
    let motion = StateVector {
        position: DVec3::X * 6.771e6,
        velocity: DVec3::Z * 7_672.6,
    };

    println!("the nose: right, up    prograde is at");
    for [right, up] in [
        [0.0, 0.0],
        [7.0, 6.0],
        [-20.0, 0.0],
        [45.0, 0.0],
        [120.0, 0.0],
    ] {
        let glass = glass([right, up, 0.0]);
        let place = glass.finder.direction(motion.velocity);
        let place = place.map_or("behind".to_owned(), |[x, y]| {
            let inside = (0.0..=SIZE[0]).contains(&x) && (0.0..=SIZE[1]).contains(&y);
            let note = if inside { "" } else { "  outside" };
            format!("{x:6.0} {y:4.0}{note}")
        });
        println!("       {right:4.0}°  {up:3.0}°    {place}");
    }

    // ANCHOR: steps
    let depth = SIZE[1] / 2.0 / 25_f64.to_radians().tan();
    println!("\nbar    true    equal steps    points to");
    for bar in 1..=4 {
        let angle = 10.0 * f64::from(bar);
        let place = depth * angle.to_radians().tan();
        let step = f64::from(bar) * depth * 10_f64.to_radians().tan();
        let points_to = (step / depth).atan().to_degrees();
        println!("{angle:2.0}°  {place:6.1}  {step:13.1}  {points_to:10.1}°");
    }
    // ANCHOR_END: steps

    let sketch = orbit(&glass([7.0, 6.0, 9.0]), motion, "Earth");
    let count = |is_line: bool| {
        let marks = sketch.marks();
        marks
            .filter(|(_, mark)| matches!(mark, Mark::Line(_)) == is_line)
            .count()
    };
    println!("\n{} lines and {} words", count(true), count(false));
    print(&sketch);
}
