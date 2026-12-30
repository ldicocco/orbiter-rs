//! Kernels: NASA's files with the paths of planets, moons and spacecraft.
//!
//! New: the original reads them with CSPICE, NASA's own library. The format is described in
//!   "DAF Required Reading" and "SPK Required Reading", which NAIF publishes with it

use std::io::{self, Read, Seek, SeekFrom};
use std::sync::{Mutex, PoisonError};
use std::{array, fmt};

use glam::DVec3;

use crate::chebyshev::sum;
use crate::gravity::StateVector;

// ANCHOR: segment
/// The path of one body, as seen from another, for some time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    /// The number that JPL gave the body, such as 301 for the Moon.
    pub body: i32,
    /// The number of the body or the barycenter from which it is measured.
    pub center: i32,
    /// The first and the last second for which it holds, counted from J2000.
    pub span: [f64; 2],
    /// How many pieces the path has.
    pub count: usize,
    /// The duration of a piece, in seconds.
    pub length: f64,
    /// When the first piece begins. This can be before `span`: a path that was cut out of a
    /// longer one consists of whole pieces.
    pub begin: f64,
    /// The word of the file where the first piece is. A word has eight bytes, and the first
    /// one has the number 1.
    place: u64,
    /// How many words a piece has.
    size: usize,
    /// Whether the velocity has coefficients of its own.
    has_rates: bool,
}
// ANCHOR_END: segment

impl Segment {
    /// The number of coefficients for each of the three coordinates.
    pub fn terms(&self) -> usize {
        (self.size - 2) / if self.has_rates { 6 } else { 3 }
    }

    /// Whether it knows where the body is at this time.
    pub fn covers(&self, seconds: f64) -> bool {
        (self.span[0]..=self.span[1]).contains(&seconds)
    }
}

// ANCHOR: spk
/// An open kernel. Only its table of contents is in memory, and of every segment the piece
/// that was asked for last.
pub struct Spk {
    segments: Vec<Segment>,
    /// Only one thread can read at a time.
    pages: Mutex<Pages>,
}

struct Pages {
    file: File,
    /// For every segment the number of the piece, and what is in it.
    last: Vec<Option<(usize, Vec<f64>)>>,
}

/// Something with bytes in it, and the order of the bytes in a number.
struct File {
    source: Box<dyn Source>,
    order: Order,
}

/// What a kernel can be read from.
trait Source: Read + Seek + Send {}

impl<S: Read + Seek + Send> Source for S {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Order {
    LowestFirst,
    HighestFirst,
}
// ANCHOR_END: spk

// ANCHOR: problem
/// Why a file is no kernel for us.
#[derive(Debug)]
#[non_exhaustive]
pub enum SpkError {
    /// The system does not let us read it.
    Unreadable(io::Error),
    /// It is another kind of file.
    NotAKernel,
    /// It was a kernel once.
    Damaged(&'static str),
}

impl From<io::Error> for SpkError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::UnexpectedEof => Self::Damaged("it ends too early"),
            _ => Self::Unreadable(error),
        }
    }
}

impl fmt::Display for SpkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(error) => error.fmt(f),
            Self::NotAKernel => f.write_str("not a kernel with the paths of bodies"),
            Self::Damaged(how) => write!(f, "a damaged kernel: {how}"),
        }
    }
}

impl std::error::Error for SpkError {}
// ANCHOR_END: problem

/// The parts of the file have so many bytes.
const RECORD: u64 = 1024;
/// A number has so many bytes.
const WORD: u64 = 8;

// ANCHOR: numbers
impl Order {
    fn whole(self, bytes: [u8; 4]) -> i32 {
        match self {
            Self::LowestFirst => i32::from_le_bytes(bytes),
            Self::HighestFirst => i32::from_be_bytes(bytes),
        }
    }

    fn real(self, bytes: [u8; 8]) -> f64 {
        match self {
            Self::LowestFirst => f64::from_le_bytes(bytes),
            Self::HighestFirst => f64::from_be_bytes(bytes),
        }
    }

    /// The first `N` whole numbers in there. Two of them have the size of one real one.
    fn wholes<const N: usize>(self, bytes: &[u8]) -> [i32; N] {
        let numbers = bytes.as_chunks().0;
        array::from_fn(|index| self.whole(numbers[index]))
    }

    /// The first `N` real numbers in there.
    fn reals<const N: usize>(self, bytes: &[u8]) -> [f64; N] {
        let numbers = bytes.as_chunks().0;
        array::from_fn(|index| self.real(numbers[index]))
    }
}

impl File {
    /// So many words, beginning with the one that has this number.
    fn bytes(&mut self, place: u64, count: usize) -> io::Result<Vec<u8>> {
        self.source.seek(SeekFrom::Start((place - 1) * WORD))?;
        let mut bytes = vec![0; count * WORD as usize];
        self.source.read_exact(&mut bytes)?;
        Ok(bytes)
    }

    /// The same as real numbers.
    fn numbers(&mut self, place: u64, count: usize) -> io::Result<Vec<f64>> {
        let bytes = self.bytes(place, count)?;
        let words = bytes.as_chunks().0.iter();
        Ok(words.map(|word| self.order.real(*word)).collect())
    }
}
// ANCHOR_END: numbers

impl Spk {
    // ANCHOR: open
    /// Reads the table of contents. Segments of a kind that we do not know are left out.
    pub fn new(
        mut source: impl Read + Seek + Send + 'static,
    ) -> Result<Self, SpkError> {
        let records = source.seek(SeekFrom::End(0))? / RECORD;
        source.rewind()?;
        let mut head = [0; RECORD as usize];
        source.read_exact(&mut head)?;
        if !head.starts_with(b"DAF/SPK") {
            return Err(SpkError::NotAKernel);
        }
        let order = match &head[88..96] {
            b"LTL-IEEE" => Order::LowestFirst,
            b"BIG-IEEE" => Order::HighestFirst,
            // Computers of the 1980s had other numbers.
            _ => return Err(SpkError::NotAKernel),
        };
        // A copy as a text changes the ends of lines, and there are some in this mark.
        const MARK: &[u8] = b"FTPSTR:\r:\n:\r\n:\r\0:\x81:\x10\xce:ENDFTP";
        if head[699..].starts_with(b"FTPSTR") && !head[699..].starts_with(MARK) {
            return Err(SpkError::Damaged("somebody copied it as a text"));
        }
        // An entry has two real numbers and six whole ones.
        if order.wholes(&head[8..16]) != [2, 6] {
            return Err(SpkError::NotAKernel);
        }
        let source = Box::new(source);
        let mut file = File { source, order };
        let mut segments = Vec::new();
        let [first] = order.wholes(&head[76..80]);
        let mut next = f64::from(first);
        // No list is longer than the file, unless it bites its own tail.
        for _ in 0..records {
            if next == 0.0 {
                break;
            }
            if !(1.0..=records as f64).contains(&next) {
                return Err(SpkError::Damaged("its table of contents leads nowhere"));
            }
            next = file.contents(next as u64, &mut segments)?;
        }
        if next != 0.0 {
            return Err(SpkError::Damaged("its table of contents has no end"));
        }
        Ok(Self {
            pages: Mutex::new(Pages {
                file,
                last: vec![None; segments.len()],
            }),
            segments,
        })
    }
    // ANCHOR_END: open

    /// All paths in the file.
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    // ANCHOR: state
    /// Where a body is, seen from the center that the file has chosen for it: the number of
    /// this center, and the state in kilometers, in the axes of the Earth's equator of
    /// J2000. `None` if the file does not know.
    pub fn state_at(&self, body: i32, seconds: f64) -> Option<(i32, StateVector)> {
        // Among several segments for the same time, the last one counts.
        let mut segments = self.segments.iter().enumerate().rev();
        let (index, segment) = segments
            .find(|(_, segment)| segment.body == body && segment.covers(seconds))?;
        // The last second would begin another piece, which is not there.
        let number = ((seconds - segment.begin) / segment.length) as usize;
        let number = number.min(segment.count - 1);
        let mut pages = self.pages.lock().unwrap_or_else(PoisonError::into_inner);
        let state = segment.state(pages.piece(segment, index, number)?, seconds)?;
        Some((segment.center, state))
    }
    // ANCHOR_END: state
}

impl Pages {
    // ANCHOR: piece
    /// The numbers of a piece. `None` if the disk is gone in the middle of the flight.
    fn piece(
        &mut self,
        segment: &Segment,
        index: usize,
        number: usize,
    ) -> Option<&[f64]> {
        let last = &mut self.last[index];
        if last.as_ref().is_none_or(|(old, _)| *old != number) {
            let place = segment.place + (number * segment.size) as u64;
            *last = Some((number, self.file.numbers(place, segment.size).ok()?));
        }
        last.as_ref().map(|(_, piece)| piece.as_slice())
    }
    // ANCHOR_END: piece
}

impl File {
    // ANCHOR: contents
    /// Adds the segments of one record of the table, and returns the number of the next.
    fn contents(
        &mut self,
        record: u64,
        segments: &mut Vec<Segment>,
    ) -> Result<f64, SpkError> {
        /// The bytes of an entry, and how many entries have room in a record.
        const ENTRY: usize = 40;
        const MOST: f64 = 25.0;
        let order = self.order;
        let bytes = self.bytes((record - 1) * RECORD / WORD + 1, 128)?;
        let (head, entries) = bytes.split_at(3 * WORD as usize);
        let [next, _, count] = order.reals(head);
        if !(0.0..=MOST).contains(&count) {
            return Err(SpkError::Damaged("its table of contents makes no sense"));
        }
        let entries = entries.as_chunks::<ENTRY>().0.iter();
        for entry in entries.take(count as usize) {
            let (span, numbers) = entry.split_at(2 * WORD as usize);
            segments.extend(self.segment(order.reals(span), order.wholes(numbers))?);
        }
        Ok(next)
    }
    // ANCHOR_END: contents

    // ANCHOR: check
    /// Reads the last four words of a segment, which describe its pieces, and compares
    /// them with everything else. `None` for a path of another kind.
    fn segment(
        &mut self,
        span: [f64; 2],
        [body, center, axes, kind, first, last]: [i32; 6],
    ) -> Result<Option<Segment>, SpkError> {
        /// The number of the axes of the Earth's equator of J2000.
        const J2000: i32 = 1;
        let (2 | 3, J2000) = (kind, axes) else {
            return Ok(None);
        };
        let has_rates = kind == 3;
        let damaged = || SpkError::Damaged("a path does not fit its description");
        let [place, last] = [first, last].map(|place| u64::try_from(place).ok());
        let (Some(place @ 1..), Some(last)) = (place, last) else {
            return Err(damaged());
        };
        if last < place + 3 {
            return Err(damaged());
        }
        let trailer = self.bytes(last - 3, 4)?;
        let [begin, length, size, count] = self.order.reals(&trailer);
        let series = if has_rates { 6 } else { 3 };
        let (size, count) = (size as usize, count as usize);
        let is_whole = size > 2 && (size - 2).is_multiple_of(series);
        let words = (last + 1 - place - 4) as usize;
        let fits = size.checked_mul(count) == Some(words);
        let is_real = begin.is_finite() && length.is_finite() && length > 0.0;
        if !(is_whole && fits && is_real && count > 0) {
            return Err(damaged());
        }
        Ok(Some(Segment {
            body,
            center,
            span,
            count,
            length,
            begin,
            place,
            size,
            has_rates,
        }))
    }
    // ANCHOR_END: check
}

impl Segment {
    // ANCHOR: evaluate
    /// The state from the numbers of the right piece: the middle of its time, half its
    /// duration, and the coefficients for x, y and z.
    fn state(&self, piece: &[f64], seconds: f64) -> Option<StateVector> {
        /// The ends of neighbors do not meet in the last digit.
        const EDGE: f64 = 1e-6;
        let &[middle, half, ref coefficients @ ..] = piece else {
            return None;
        };
        let x = (seconds - middle) / half;
        // This also refuses a file whose piece belongs to another time.
        if x.is_nan() || x.abs() > 1.0 + EDGE {
            return None;
        }
        let series: Vec<_> = coefficients
            .chunks_exact(self.terms())
            .map(|coefficients| sum(coefficients, x))
            .collect();
        match series[..] {
            [x, y, z] => Some(StateVector {
                position: DVec3::new(x[0], y[0], z[0]),
                velocity: DVec3::new(x[1], y[1], z[1]) / half,
            }),
            [x, y, z, vx, vy, vz] => Some(StateVector {
                position: DVec3::new(x[0], y[0], z[0]),
                velocity: DVec3::new(vx[0], vy[0], vz[0]),
            }),
            _ => None,
        }
    }
    // ANCHOR_END: evaluate
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    /// A path for the kernels of the tests: its numbers in the table, the seconds for
    /// which it holds, the length of a piece, and the pieces without their times.
    struct Draft {
        numbers: [i32; 4],
        span: [f64; 2],
        length: f64,
        pieces: Vec<Vec<f64>>,
    }

    /// The Moon walks along x, one kilometer per second, in three pieces of ten seconds.
    fn moon() -> Draft {
        let piece = |middle: f64| vec![middle, 5.0, 0.0, 0.0, 7.0, 0.0];
        Draft {
            numbers: [301, 3, 1, 2],
            span: [0.0, 30.0],
            length: 10.0,
            pieces: [5.0, 15.0, 25.0].map(piece).into(),
        }
    }

    // ANCHOR: write
    /// Writes a kernel, the whole table in one record.
    fn write(order: Order, drafts: &[Draft]) -> Vec<u8> {
        let real = |number: f64| match order {
            Order::LowestFirst => number.to_le_bytes(),
            Order::HighestFirst => number.to_be_bytes(),
        };
        let whole = |number: i32| match order {
            Order::LowestFirst => number.to_le_bytes(),
            Order::HighestFirst => number.to_be_bytes(),
        };
        let mut head = b"DAF/SPK ".to_vec();
        head.extend([2, 6].map(whole).as_flattened());
        head.resize(76, b' ');
        head.extend([2, 2, 0].map(whole).as_flattened());
        head.extend(match order {
            Order::LowestFirst => b"LTL-IEEE",
            Order::HighestFirst => b"BIG-IEEE",
        });
        head.resize(1024, 0);
        let mut table: Vec<_> = [0.0, 0.0, drafts.len() as f64]
            .into_iter()
            .flat_map(real)
            .collect();
        let mut numbers: Vec<f64> = Vec::new();
        for draft in drafts {
            let first = 3 * 128 + numbers.len() as i32 + 1;
            let size = 2 + draft.pieces[0].len();
            for (piece, number) in draft.pieces.iter().zip(0..) {
                let half = draft.length / 2.0;
                numbers.extend([half + draft.length * f64::from(number), half]);
                numbers.extend(piece);
            }
            let count = draft.pieces.len();
            numbers.extend([0.0, draft.length, size as f64, count as f64]);
            table.extend(draft.span.into_iter().flat_map(real));
            table.extend(draft.numbers.into_iter().flat_map(whole));
            let last = 3 * 128 + numbers.len() as i32;
            table.extend([first, last].map(whole).as_flattened());
        }
        table.resize(1024, 0);
        // The names of the paths, which nobody needs.
        let names = [b' '; 1024];
        let numbers = numbers.into_iter().flat_map(real);
        [head, table, names.into(), numbers.collect()].concat()
    }
    // ANCHOR_END: write

    fn open(bytes: Vec<u8>) -> Result<Spk, SpkError> {
        Spk::new(Cursor::new(bytes))
    }

    #[test]
    fn a_path_is_read_in_both_orders_of_bytes() {
        for order in [Order::LowestFirst, Order::HighestFirst] {
            let kernel = open(write(order, &[moon()])).expect("a good kernel");
            let [segment] = kernel.segments() else {
                panic!("one path");
            };
            assert_eq!((segment.body, segment.center), (301, 3));
            assert_eq!((segment.count, segment.terms()), (3, 2));
            for seconds in [0.0, 3.0, 10.0, 19.5, 30.0] {
                let (center, state) = kernel.state_at(301, seconds).expect("a state");
                assert_eq!(center, 3);
                assert_eq!(state.position, DVec3::new(seconds, 0.0, 7.0));
                assert_eq!(state.velocity, DVec3::X);
            }
            assert!(kernel.state_at(301, 30.1).is_none());
            assert!(kernel.state_at(301, -0.1).is_none());
            assert!(kernel.state_at(399, 3.0).is_none());
        }
    }

    #[test]
    fn velocities_can_have_coefficients_of_their_own() {
        let draft = Draft {
            numbers: [401, 4, 1, 3],
            span: [0.0, 4.0],
            length: 4.0,
            pieces: vec![vec![1.0, 2.0, 3.0, -1.0, -2.0, -3.0]],
        };
        let kernel = open(write(Order::LowestFirst, &[draft])).expect("a good kernel");
        assert_eq!(kernel.segments()[0].terms(), 1);
        let (_, state) = kernel.state_at(401, 1.0).expect("a state");
        assert_eq!(state.position, DVec3::new(1.0, 2.0, 3.0));
        assert_eq!(state.velocity, DVec3::new(-1.0, -2.0, -3.0));
    }

    #[test]
    fn the_last_path_counts_and_unknown_kinds_are_left_out() {
        let mut corrected = moon();
        corrected.span = [10.0, 20.0];
        for piece in &mut corrected.pieces {
            piece[4] = 8.0;
        }
        let mut unknown = moon();
        unknown.numbers[3] = 21;
        let bytes = write(Order::LowestFirst, &[moon(), corrected, unknown]);
        let kernel = open(bytes).expect("a good kernel");
        assert_eq!(kernel.segments().len(), 2);
        let height = |seconds| kernel.state_at(301, seconds).unwrap().1.position.z;
        assert_eq!([5.0, 15.0, 25.0].map(height), [7.0, 8.0, 7.0]);
    }

    // ANCHOR: test_damage
    /// Whatever happens to a byte of the head or of the table, nothing panics, and no path
    /// leads out of the file.
    #[test]
    fn a_damaged_kernel_is_refused_or_harmless() {
        let good = write(Order::LowestFirst, &[moon()]);
        for place in 0..2048 {
            for value in [0, 1, 0x7f, 0xff] {
                let mut bytes = good.clone();
                bytes[place] = value;
                if let Ok(kernel) = open(bytes) {
                    for seconds in [-1.0, 0.0, 15.0, 30.0, 1e9] {
                        kernel.state_at(301, seconds);
                    }
                }
            }
        }
        for length in 0..good.len() {
            assert!(open(good[..length].to_vec()).is_err(), "{length} bytes");
        }
    }
    // ANCHOR_END: test_damage

    #[test]
    fn a_kernel_that_was_copied_as_a_text_is_refused() {
        let mut bytes = write(Order::LowestFirst, &[moon()]);
        let mark = b"FTPSTR:\r:\n:\r\n:\r\0:\x81:\x10\xce:ENDFTP";
        bytes[699..699 + mark.len()].copy_from_slice(mark);
        assert!(open(bytes.clone()).is_ok());
        bytes[706] = b'\n';
        assert!(matches!(open(bytes), Err(SpkError::Damaged(_))));
        assert!(matches!(open(vec![b'x'; 4096]), Err(SpkError::NotAKernel)));
    }

    #[test]
    fn a_table_that_bites_its_tail_is_refused() {
        let mut bytes = write(Order::LowestFirst, &[moon()]);
        bytes[1024..1032].copy_from_slice(&2.0f64.to_le_bytes());
        assert!(matches!(open(bytes), Err(SpkError::Damaged(_))));
    }
}
