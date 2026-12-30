//! A drawing that is a list of lines and words, for everything that a ship shows its
//! pilot.
//!
//! New: the original draws with `oapi::Sketchpad`. Its functions go to the graphics
//!   client at once, and nobody can ask afterwards what is in the picture.

use std::f64::consts::TAU;

use glam::DVec2;

// ANCHOR: sketch
/// The color of a line: red, green and blue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ink(pub [u8; 3]);

// ANCHOR: mark
/// A drawing. Its places are in pixels from the upper left corner, to the right and down.
#[derive(Clone, Debug, PartialEq)]
pub struct Sketch {
    /// The color for the next marks.
    pub ink: Ink,
    marks: Vec<(Ink, Mark)>,
}

/// Something in a drawing.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// A line from point to point.
    Line(Vec<DVec2>),
    /// An area with these corners, filled with color.
    Area(Vec<DVec2>),
    /// A few words.
    Words(Words),
}

/// Words at a place in a drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    /// The words themselves, in one row.
    pub text: String,
    /// The left end of the row, its middle or its right end, at half the height of a
    /// capital.
    pub at: DVec2,
    /// Which of the three.
    pub align: Align,
    /// The height of a capital letter.
    pub size: f64,
}

/// Where words are, seen from their place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Align {
    /// To the right of it: they begin there.
    #[default]
    Begin,
    /// On both sides of it.
    Middle,
    /// To the left of it: they end there.
    End,
}
// ANCHOR_END: mark

impl Sketch {
    /// An empty drawing.
    pub fn new(ink: Ink) -> Self {
        Self {
            ink,
            marks: Vec::new(),
        }
    }

    /// A line from point to point.
    pub fn line(&mut self, points: impl IntoIterator<Item = DVec2>) {
        let line = Mark::Line(points.into_iter().collect());
        self.marks.push((self.ink, line));
    }

    /// A line that comes back to its first point.
    pub fn outline<const N: usize>(&mut self, corners: [DVec2; N]) {
        self.line(corners.into_iter().chain(corners.first().copied()));
    }

    /// A circle, as a polygon that nobody can tell from it.
    pub fn circle(&mut self, center: DVec2, radius: f64) {
        // So many corners that a side is never farther than 0.08 from the circle.
        let corners = (8.0 * radius.sqrt()).ceil() as i32;
        let angle = |corner| TAU * f64::from(corner) / f64::from(corners);
        let corner = |corner| center + radius * DVec2::from_angle(angle(corner));
        self.line((0..=corners).map(corner));
    }

    /// A line of dashes. A dash and the gap after it have the same length.
    pub fn dashes(&mut self, from: DVec2, to: DVec2, length: f64) {
        let way = to - from;
        let number = (way.length() / (2.0 * length)).round().max(1.0);
        // The line begins and ends with half a dash.
        let ends = (0..).map(f64::from).take_while(|dash| *dash <= number);
        for middle in ends {
            let [begin, end] = [-0.25, 0.25]
                .map(|half| ((middle + half) / number).clamp(0.0, 1.0))
                .map(|part| from + part * way);
            self.line([begin, end]);
        }
    }

    /// A line from point to point, cut into dashes. A dash and the gap after it have
    /// the same length along the line.
    pub fn dashed(&mut self, points: impl IntoIterator<Item = DVec2>, length: f64) {
        let mut points = points.into_iter();
        let Some(mut at) = points.next() else { return };
        let (mut dash, mut rest, mut is_gap) = (vec![at], length, false);
        for point in points {
            while at.distance(point) > rest {
                at = at.move_towards(point, rest);
                dash.push(at);
                let finished = std::mem::replace(&mut dash, vec![at]);
                if !is_gap {
                    self.line(finished);
                }
                (rest, is_gap) = (length, !is_gap);
            }
            rest -= at.distance(point);
            at = point;
            dash.push(at);
        }
        if !is_gap {
            self.line(dash);
        }
    }

    /// A filled area with these corners.
    pub fn area(&mut self, corners: impl IntoIterator<Item = DVec2>) {
        let area = Mark::Area(corners.into_iter().collect());
        self.marks.push((self.ink, area));
    }

    /// A few words in one row.
    pub fn write(
        &mut self,
        text: impl Into<String>,
        at: DVec2,
        align: Align,
        size: f64,
    ) {
        let words = Words {
            text: text.into(),
            at,
            align,
            size,
        };
        self.marks.push((self.ink, Mark::Words(words)));
    }

    /// Everything of another drawing, shifted.
    pub fn put(&mut self, other: Self, shift: DVec2) {
        let marks = other.marks.into_iter().map(|(ink, mark)| {
            let shifted = |points: Vec<DVec2>| {
                points.into_iter().map(|point| point + shift).collect()
            };
            let mark = match mark {
                Mark::Line(points) => Mark::Line(shifted(points)),
                Mark::Area(corners) => Mark::Area(shifted(corners)),
                Mark::Words(words) => Mark::Words(Words {
                    at: words.at + shift,
                    ..words
                }),
            };
            (ink, mark)
        });
        self.marks.extend(marks);
    }

    /// Everything in the drawing, with its color.
    pub fn marks(&self) -> impl Iterator<Item = (Ink, &Mark)> {
        self.marks.iter().map(|(ink, mark)| (*ink, mark))
    }
}
// ANCHOR_END: sketch

// ANCHOR: strokes
impl Sketch {
    /// The whole drawing as lines. The words become lines, too, and of an area its
    /// outline.
    pub fn strokes(&self) -> impl Iterator<Item = (Ink, Vec<DVec2>)> {
        self.marks().flat_map(|(ink, mark)| {
            let strokes = match mark {
                Mark::Line(points) => vec![points.clone()],
                Mark::Area(corners) => {
                    vec![corners.iter().chain(corners.first()).copied().collect()]
                }
                Mark::Words(words) => words.strokes().collect(),
            };
            strokes.into_iter().map(move |stroke| (ink, stroke))
        })
    }
}

impl Words {
    /// The way from a letter to the next one, for capitals of height 1.
    pub const ADVANCE: f64 = 0.9;

    /// The width of the row.
    pub fn width(&self) -> f64 {
        self.text.chars().map(|_| Self::ADVANCE * self.size).sum()
    }

    /// The left end of the row.
    pub fn left(&self) -> f64 {
        let part = match self.align {
            Align::Begin => 0.0,
            Align::Middle => 0.5,
            Align::End => 1.0,
        };
        self.at.x - part * self.width()
    }

    /// The lines of all letters.
    pub fn strokes(&self) -> impl Iterator<Item = Vec<DVec2>> {
        /// The height of a capital on the grid of the letters.
        const HEIGHT: f64 = 6.0;
        let scale = self.size / HEIGHT;
        // The point of the grid at half the height, a little to the right of the left
        // end.
        let origin = DVec2::new(self.left() + 0.7 * scale, self.at.y);
        let advance = DVec2::X * Self::ADVANCE * self.size;
        let places = (0..).map(move |place| origin + f64::from(place) * advance);
        let letters = self.text.chars().zip(places);
        letters.flat_map(move |(letter, place)| {
            let strokes = strokes_of(letter).split_whitespace();
            strokes.map(move |stroke| {
                let (points, _) = stroke.as_bytes().as_chunks::<2>();
                let point = |&[x, y]: &[u8; 2]| {
                    let [x, y] = [x, y].map(|digit| f64::from(digit - b'0'));
                    place + scale * DVec2::new(x, 5.0 - y)
                };
                points.iter().map(point).collect()
            })
        })
    }
}
// ANCHOR_END: strokes

// ANCHOR: letters
/// The strokes of a letter. Of a space there are none.
fn strokes_of(letter: char) -> &'static str {
    let found = LETTERS.iter().find(|(other, _)| *other == letter);
    match found {
        Some((_, strokes)) => strokes,
        None if letter == ' ' => "",
        // An empty box says that something is missing.
        None => "0208484202",
    }
}

/// The strokes of all letters. Two digits are a point: so many units to the right, and
/// so many up. A capital is four units wide, and it stands between the heights 2 and 8.
/// Below it there is room for the foot of a `g`.
const LETTERS: [(char, &str); 97] = [
    ('!', "2824 2322"),
    ('"', "1816 3836"),
    ('#', "1317 3337 0646 0444"),
    ('$', "473818070615354443321203 2921"),
    ('%', "0248 0708181707 3233434232"),
    ('&', "42060718282726040312223244"),
    ('\'', "2826"),
    ('(', "38262432"),
    (')', "18262412"),
    ('*', "2327 1436 1634"),
    ('+', "2327 0545"),
    (',', "232211"),
    ('-', "0545"),
    ('.', "2322"),
    ('/', "0248"),
    ('0', "120307183847433212"),
    ('1', "172822 1232"),
    ('2', "07183847460242"),
    // ANCHOR: digits
    ('3', "0718384746354443321203 1535"),
    ('4', "32380444"),
    ('5', "480805354443321203"),
    // ANCHOR_END: digits
    ('6', "473818070312324344453505"),
    ('7', "084822"),
    ('8', "15060718384746351504031232434435"),
    ('9', "45150607183847433212"),
    (':', "2322 2625"),
    (';', "2625 232211"),
    ('<', "380532"),
    ('=', "0444 0646"),
    ('>', "184512"),
    ('?', "071838474625 2322"),
    ('@', "4212030718384744242646"),
    ('A', "0206284642 0444"),
    ('B', "02083847463544433202 0535"),
    ('C', "4738180703123243"),
    ('D', "02082846442202"),
    ('E', "48080242 0535"),
    ('F', "480802 0535"),
    ('G', "47381807031232434525"),
    ('H', "0208 4248 0545"),
    ('I', "1232 1838 2228"),
    ('J', "4843321203"),
    ('K', "0208 480542"),
    ('L', "080242"),
    ('M', "0208254842"),
    ('N', "02084248"),
    ('O', "120307183847433212"),
    ('P', "02083847463505"),
    ('Q', "120307183847433212 2442"),
    ('R', "02083847463505 2542"),
    ('S', "473818070615354443321203"),
    ('T', "0848 2822"),
    ('U', "080312324348"),
    ('V', "082248"),
    ('W', "0812253248"),
    ('X', "0248 0842"),
    ('Y', "082548 2522"),
    ('Z', "08480242"),
    ('[', "38181232"),
    ('\\', "0842"),
    (']', "18383212"),
    ('^', "062846"),
    ('_', "0141"),
    ('`', "1827"),
    ('a', "16364542 441403123243"),
    ('b', "0802 0516364543321203"),
    ('c', "4536160503123243"),
    ('d', "4842 4536160503123243"),
    ('e', "044445361605031242"),
    ('f', "48382722 1636"),
    ('g', "4641301001 4536160503123243"),
    ('h', "0802 0516364542"),
    ('i', "162622 1232 2728"),
    ('j', "2636312010 3738"),
    ('k', "0802 0446 2542"),
    ('l', "182822 1232"),
    ('m', "0206 05162522 25364542"),
    ('n', "0206 0516364542"),
    ('o', "160503123243453616"),
    ('p', "0006 0516364543321203"),
    ('q', "4046 4536160503123243"),
    ('r', "0206 05163645"),
    ('s', "45361605143443321203"),
    ('t', "1813223243 0636"),
    ('u', "0603123243 4642"),
    ('v', "062246"),
    ('w', "0612253246"),
    ('x', "0246 0642"),
    ('y', "0603123243 4641301001"),
    ('z', "06460242"),
    ('{', "38272615242332"),
    ('|', "2921"),
    ('}', "18272635242312"),
    ('~', "04153445"),
    ('°', "1728372617"),
    ('²', "1728371535"),
    ('µ', "0006 03123243 4642"),
];
// ANCHOR_END: letters

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_of_the_keyboard_can_be_drawn() {
        for letter in ('!'..='~').chain(['°', '²', 'µ']) {
            assert_ne!(strokes_of(letter), "0208484202", "{letter}");
            for stroke in strokes_of(letter).split(' ') {
                assert!(stroke.len() >= 4 && stroke.len() % 2 == 0, "{letter}");
                assert!(stroke.bytes().all(|digit| digit.is_ascii_digit()));
            }
        }
        assert_eq!(strokes_of(' '), "");
        assert_eq!(strokes_of('é'), "0208484202");
    }

    #[test]
    fn words_stand_where_they_should() {
        let mut sketch = Sketch::new(Ink([255; 3]));
        for align in [Align::Begin, Align::Middle, Align::End] {
            sketch.write("HH", DVec2::new(100.0, 50.0), align, 12.0);
        }
        let strokes: Vec<_> = sketch.strokes().map(|(_, stroke)| stroke).collect();
        // Two letters of three lines, three times.
        assert_eq!(strokes.len(), 18);
        let range = |strokes: &[Vec<DVec2>]| {
            let xs = strokes.iter().flatten().map(|point| point.x);
            [
                xs.clone().fold(f64::MAX, f64::min),
                xs.fold(f64::MIN, f64::max),
            ]
        };
        let ranges: Vec<_> = strokes.chunks(6).map(range).collect();
        assert!(ranges[0][0] >= 100.0 && ranges[2][1] <= 100.0);
        let [left, right] = ranges[1];
        assert!((left + right - 200.0).abs() < 1e-9);
        // Capitals reach from half their height above the place to half of it below.
        let ys = strokes.iter().flatten().map(|point| point.y);
        assert_eq!(ys.clone().fold(f64::MAX, f64::min), 44.0);
        assert_eq!(ys.fold(f64::MIN, f64::max), 56.0);
    }
}
