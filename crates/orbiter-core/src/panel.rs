//! What moves on an instrument panel, and how.
//!
//! Port of: Src/Vessel/DeltaGlider/DGSwitches.cpp, Src/Vessel/DeltaGlider/Horizon.cpp,
//!   Src/Vessel/DeltaGlider/InstrHsi.cpp, Src/Vessel/DeltaGlider/InstrAoa.cpp,
//!   Src/Vessel/DeltaGlider/InstrVs.cpp, Src/Vessel/DeltaGlider/MomentInd.cpp
//!
//! A panel is a mesh, and all its instruments share a few pictures. Nothing is painted
//! anew: the corners of the mesh move, or they show another piece of their picture.

pub mod drum;
mod globe;
mod strip;

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

use glam::{DMat2, DQuat, DVec2, DVec3};

pub use self::strip::Strip;
use self::strip::{Numbers, on_tape};
use crate::ball::Ball;
use crate::mesh::Corner;

// ANCHOR: change
/// What some corners of a mesh do when a value changes.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// They show another piece of the picture. The first one is for the value `from`, the
    /// next one for a value that is larger by one, and so on. Each says how far it is away,
    /// as a part of the whole picture, from the piece in the file.
    Picture {
        /// The value of the first piece.
        from: f64,
        /// How far the pieces are away.
        pieces: Vec<DVec2>,
    },
    /// Four of them show a letter. The first one of a list is for the value 0, and
    /// each has its left and its right edge, as parts of the picture. For all other
    /// values, the place stays empty, as in the file.
    Letter(Vec<[f64; 2]>),
    /// They move straight, by `way` for a value of 1.
    Slide {
        /// How far, and where.
        way: DVec3,
        /// The value at which they are where the file has them.
        rest: f64,
    },
    /// The same for a lever that can be pushed and pulled. At zero it sits in a notch.
    Lever {
        /// The way out of the notch when somebody pushes it.
        notch: DVec3,
        /// From there on, the ways for the values 1 and −1.
        ways: [DVec3; 2],
    },
    /// They turn around a hinge, by `angle` radians for a value of 1.
    Turn {
        /// A place on the axis.
        hinge: DVec3,
        /// The direction of the axis.
        axis: DVec3,
        /// How far.
        angle: f64,
        /// The value at which they are where the file has them.
        rest: f64,
    },
    /// The same on a flat panel for something that sticks out of it, such as a lever on a
    /// drum. Its corners are where they are in space for a value of 0, and the panel shows
    /// them where an eye sees them. The axis goes to the right.
    Drum {
        /// A place on the axis.
        hinge: DVec3,
        /// How far.
        angle: f64,
        /// The eye in front of the panel, whose surface is at zero.
        eye: DVec3,
    },
}

impl Change {
    /// Changes corners that are still as the file has them.
    pub fn apply(&self, value: f64, corners: &mut [Corner]) {
        match self {
            Self::Picture { from, pieces } => {
                let place = (value - from).round().max(0.0) as usize;
                let Some(&shift) = pieces.get(place) else {
                    return;
                };
                for corner in corners {
                    corner.picture += shift;
                }
            }
            Self::Letter(letters) => {
                if let Some(edges) = letters.get(value as usize) {
                    // The corners at the left and at the right take turns.
                    for (corner, x) in corners.iter_mut().zip(edges.iter().cycle()) {
                        corner.picture.x = *x;
                    }
                }
            }
            Self::Slide { way, rest } => shift(corners, (value - rest) * *way),
            Self::Lever { notch, ways } => match value {
                0.0 => {}
                value if value > 0.0 => shift(corners, notch + value * ways[0]),
                value => shift(corners, -notch - value * ways[1]),
            },
            Self::Turn {
                hinge,
                axis,
                angle,
                rest,
            } => {
                // The original's frame is left-handed, and so are its rotations.
                let turn = DQuat::from_axis_angle(*axis, (value - rest) * angle);
                for corner in corners {
                    corner.place = hinge + turn * (corner.place - hinge);
                    corner.normal = turn * corner.normal;
                }
            }
            Self::Drum { hinge, angle, eye } => {
                let turn = DQuat::from_rotation_x(value * angle);
                for corner in corners {
                    let place = hinge + turn * (corner.place - hinge);
                    let share = eye.z / (eye.z - place.z);
                    corner.place = (eye + share * (place - eye)).with_z(0.0);
                }
            }
        }
    }
}

fn shift(corners: &mut [Corner], way: DVec3) {
    for corner in corners {
        corner.place += way;
    }
}
// ANCHOR_END: change

// ANCHOR: area
/// Where a hand points: along a line from the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// The eye.
    pub from: DVec3,
    /// The direction of the finger.
    pub way: DVec3,
}

impl Ray {
    /// Straight onto a place of a flat panel.
    pub const fn onto(place: DVec2) -> Self {
        Self {
            from: DVec3::new(place.x, place.y, -1.0),
            way: DVec3::Z,
        }
    }
}

/// A flat piece of a panel that a hand can touch, with straight sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    /// Its upper left corner.
    pub corner: DVec3,
    /// From there to the upper right corner.
    pub right: DVec3,
    /// From there to the lower left one.
    pub down: DVec3,
}

impl Area {
    /// On a flat panel, between its left, upper, right and lower edges.
    pub const fn flat([left, top, right, bottom]: [f64; 4]) -> Self {
        Self {
            corner: DVec3::new(left, top, 0.0),
            right: DVec3::new(right - left, 0.0, 0.0),
            down: DVec3::new(0.0, bottom - top, 0.0),
        }
    }

    /// Somewhere in a room, between its upper left, upper right and lower left corners.
    pub fn between([corner, right, down]: [DVec3; 3]) -> Self {
        Self {
            corner,
            right: right - corner,
            down: down - corner,
        }
    }

    /// A square around a button that is pressed along an axis.
    // DIVERGES: the original has balls around round buttons.
    pub fn around(center: DVec3, axis: DVec3, radius: f64) -> Self {
        let right = axis.any_orthonormal_vector() * radius;
        let down = axis.normalize().cross(right);
        Self {
            corner: center - right - down,
            right: 2.0 * right,
            down: 2.0 * down,
        }
    }

    /// A part of it, between edges that are parts of its width and height.
    pub fn part(&self, [left, top, right, bottom]: [f64; 4]) -> Self {
        Self {
            corner: self.corner + left * self.right + top * self.down,
            right: (right - left) * self.right,
            down: (bottom - top) * self.down,
        }
    }

    /// Its upper and its lower half.
    pub fn halves(&self) -> [Self; 2] {
        [[0.0, 0.0, 1.0, 0.5], [0.0, 0.5, 1.0, 1.0]].map(|part| self.part(part))
    }

    /// Its left and its right half.
    pub fn sides(&self) -> [Self; 2] {
        [[0.0, 0.0, 0.5, 1.0], [0.5, 0.0, 1.0, 1.0]].map(|part| self.part(part))
    }

    /// Where a ray meets the plane of the area: how far away, and at which part of the
    /// width and of the height. A ray along the plane does not meet it.
    pub fn meet(&self, ray: Ray) -> Option<(f64, DVec2)> {
        let normal = self.right.cross(self.down);
        let slant = normal.dot(ray.way);
        let away = normal.dot(self.corner - ray.from) / slant;
        if slant == 0.0 || away < 0.0 {
            return None;
        }
        let place = ray.from + away * ray.way - self.corner;
        let across = place.cross(self.down).dot(normal);
        let along = self.right.cross(place).dot(normal);
        Some((away, DVec2::new(across, along) / normal.length_squared()))
    }

    /// The same, if the ray meets the area itself.
    pub fn hit(&self, ray: Ray) -> Option<(f64, DVec2)> {
        let inside = 0.0..1.0;
        self.meet(ray)
            .filter(|(_, place)| inside.contains(&place.x) && inside.contains(&place.y))
    }
}
// ANCHOR_END: area

// ANCHOR: on_picture
impl Area {
    /// The part of a mesh that shows a piece of its picture. The piece lies between its
    /// left, upper, right and lower edges. Three corners that show different places of
    /// the picture are enough to find it.
    pub fn on_picture(
        corners: &[Corner],
        [left, top, right, bottom]: [f64; 4],
    ) -> Option<Self> {
        let [first, second, third, ..] = corners else {
            return None;
        };
        let across = DMat2::from_cols(
            second.picture - first.picture,
            third.picture - first.picture,
        );
        if across.determinant().abs() < 1e-12 {
            return None;
        }
        let sides = [second, third].map(|corner| corner.place - first.place);
        let to_sides = across.inverse();
        let place = |picture: DVec2| {
            let parts = to_sides * (picture - first.picture);
            first.place + parts.x * sides[0] + parts.y * sides[1]
        };
        let picture = [[left, top], [right, top], [left, bottom]];
        Some(Self::between(picture.map(|corner| place(corner.into()))))
    }

    /// The same area a little closer to the eye, or behind if the number is negative.
    pub fn raised(self, height: f64) -> Self {
        let toward = self.right.cross(self.down).normalize_or_zero();
        Self {
            corner: self.corner + height * toward,
            ..self
        }
    }
}
// ANCHOR_END: on_picture

// ANCHOR: cut
/// The pieces of a line that lie within the square from 0 to 1. The line goes from place to
/// place; where it has none, it is broken.
pub fn cut(line: impl IntoIterator<Item = Option<DVec2>>) -> Vec<Vec<DVec2>> {
    let mut pieces: Vec<Vec<DVec2>> = Vec::new();
    let mut last = None;
    for place in line {
        if let (Some(from), Some(to)) = (last, place)
            && let Some([begin, end]) = within(from, to)
        {
            match pieces.last_mut() {
                // The line goes on where it was.
                Some(piece) if piece.last() == Some(&begin) => piece.push(end),
                _ => pieces.push(vec![begin, end]),
            }
        }
        last = place;
    }
    pieces
}

/// The part of the way between two places that lies within the square.
fn within(from: DVec2, to: DVec2) -> Option<[DVec2; 2]> {
    let way = to - from;
    let mut part = [0.0_f64, 1.0];
    for (start, step) in [(from.x, way.x), (from.y, way.y)] {
        if step == 0.0 {
            if !(0.0..=1.0).contains(&start) {
                return None;
            }
            continue;
        }
        let [one, other] = [-start / step, (1.0 - start) / step];
        part = [part[0].max(one.min(other)), part[1].min(one.max(other))];
    }
    let [begin, end] = part;
    let place = |part: f64| match part {
        0.0 => from,
        1.0 => to,
        part => from + part * way,
    };
    (begin <= end).then(|| [place(begin), place(end)])
}
// ANCHOR_END: cut

// ANCHOR: placement
/// At which edge of the window a flat panel hangs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    /// At the upper one.
    Top,
    /// At the lower one. So many units of the panel are below it at first.
    Bottom(f64),
}

/// A flat panel and the window in which it hangs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hanging {
    /// The width and the height of the panel.
    pub size: DVec2,
    /// Its edge.
    pub edge: Edge,
    /// The width and the height of the window.
    pub window: DVec2,
}

/// Where the panel is. C++: `Panel2D::x0`, `y0`, `panelscale`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Its upper left corner in the window.
    pub origin: DVec2,
    /// How large one of its units is there.
    pub scale: f64,
}

/// How much larger a panel becomes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zoom {
    /// The factor.
    pub factor: f64,
    /// What is at this place of the window stays there.
    pub around: DVec2,
}

impl Default for Zoom {
    fn default() -> Self {
        Self {
            factor: 1.0,
            around: DVec2::ZERO,
        }
    }
}

impl Hanging {
    /// At first, the panel is as wide as the window. C++: `Panel2D::SetBackground`.
    pub fn first(&self) -> Placement {
        let scale = self.window.x / self.size.x;
        let top = match self.edge {
            Edge::Top => 0.0,
            Edge::Bottom(below) => self.window.y + (below - self.size.y) * scale,
        };
        self.kept(Placement {
            origin: DVec2::new(0.0, top),
            scale,
        })
    }

    /// The panel shifted, and then larger or smaller. C++: `Panel2D::Move`,
    /// `SetActiveScale`.
    pub fn moved(&self, now: Placement, way: DVec2, zoom: Zoom) -> Placement {
        /// How much larger than the window the panel can become.
        const LARGEST: f64 = 3.0;
        let fits = self.window.x / self.size.x;
        let scale = (now.scale * zoom.factor).clamp(fits, LARGEST * fits);
        let origin = now.origin + way;
        self.kept(Placement {
            origin: zoom.around - (zoom.around - origin) * (scale / now.scale),
            scale,
        })
    }

    /// The panel can leave the window through its own edge, but there is never a gap
    /// between the two.
    fn kept(&self, Placement { origin, scale }: Placement) -> Placement {
        let size = self.size * scale;
        let across = [(self.window.x - size.x).min(0.0), 0.0];
        let [highest, lowest] = match self.edge {
            Edge::Top => [-size.y, 0.0],
            Edge::Bottom(_) => [self.window.y - size.y, self.window.y],
        };
        Placement {
            origin: DVec2::new(
                origin.x.clamp(across[0], across[1]),
                origin.y.clamp(highest, lowest),
            ),
            scale,
        }
    }
}

impl Placement {
    /// The place on the panel that is at a place of the window.
    pub fn on_panel(&self, place: DVec2) -> DVec2 {
        (place - self.origin) / self.scale
    }
}
// ANCHOR_END: placement

// ANCHOR: dials
/// What the drawn instruments show. All angles are in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dials {
    /// Where the nose points: up, and clockwise from north.
    pub pitch: f64,
    /// Clockwise from north.
    pub heading: f64,
    /// How far the ship leans, as in the original: positive if the left wing is lower.
    pub bank: f64,
    /// Above the ground, in meters.
    pub altitude: f64,
    /// Through the air, in m/s.
    pub speed: f64,
    /// The angle of attack.
    pub attack: f64,
    /// The lift divided by the area of the wings, in pascals.
    pub load: f64,
    /// The largest load that the wings bear.
    pub most_load: f64,
    /// Up, in m/s.
    pub climb: f64,
    /// Over the ground, in m/s.
    pub ground_speed: f64,
    /// The lowest and the highest place of the orbit, in meters above the mean radius.
    pub apsides: Option<[f64; 2]>,
    /// The fastest climb in the orbit, in m/s.
    pub most_climb: Option<f64>,
    /// The ball, as it is turned at the moment.
    pub ball: Ball,
    /// How fast the ship turns around its three axes, in radians per second.
    pub spin: DVec3,
    /// How fast this becomes more.
    pub acceleration: DVec3,
    /// What makes it so, in newton meters.
    pub torque: DVec3,
    /// The way to a beacon or a runway, if a receiver hears one.
    pub guidance: Option<Guidance>,
    /// The course that the pilot has chosen.
    pub course: f64,
}

/// The way to a beacon or a runway.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guidance {
    /// Its direction, clockwise from north.
    pub bearing: f64,
    /// How far the course line is off, from −π/2 to π/2.
    pub deviation: f64,
    /// How far the ship is above the path to a runway.
    pub slope: Option<f64>,
}
// ANCHOR_END: dials

// ANCHOR: plane
/// Where an instrument is: a flat piece of a mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    /// The middle of the instrument.
    pub center: DVec3,
    /// One unit of the instrument to the right.
    pub right: DVec3,
    /// One unit up.
    pub up: DVec3,
    /// How far a second layer lies in front of the first one.
    pub front: DVec3,
}

impl Plane {
    /// On a flat panel, whose places are measured from its upper left corner.
    pub const fn flat(x: f64, y: f64) -> Self {
        Self {
            center: DVec3::new(x, y, 0.0),
            right: DVec3::X,
            up: DVec3::NEG_Y,
            front: DVec3::ZERO,
        }
    }

    /// A place to the right and up from the middle.
    pub fn at(&self, x: f64, y: f64) -> DVec3 {
        self.center + x * self.right + y * self.up
    }
}
// ANCHOR_END: plane

/// An instrument that is more than a moving part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Face {
    /// The horizon, the heading below it, and three numbers.
    Horizon(Plane),
    /// The rose of the compass, with a course and the way to a beacon.
    Compass(Plane),
    /// The angle of attack on a tape.
    Attack,
    /// The same as a number.
    AttackNumber(First),
    /// The load on the wings, on a bar.
    Load,
    /// The rate of climb on a tape.
    Climb(First),
    /// Three times three scales for turns.
    Turns,
    /// A tape with wheels for its thousands.
    Strip(Strip),
    /// The ball that shows how the ship lies. A unit of the plane is its radius.
    Globe(Plane),
}

/// Which corners of a small picture come first in the file of the mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// The upper ones, as on the flat panels.
    Upper,
    /// The lower ones, as in the room.
    Lower,
}

/// The size of the picture that the drawn instruments share, in pixels.
const PICTURE: DVec2 = DVec2::new(512.0, 1024.0);

/// The places of a number on the picture for the instruments: digits beside each other, for
/// the flight display, and below each other, for the tapes.
#[derive(Clone, Copy)]
enum Digits {
    Row,
    Column(First),
}

impl Digits {
    /// Where a sign begins on the picture, in pixels.
    fn sign(self, sign: char) -> DVec2 {
        let digit = sign.to_digit(10).map(f64::from);
        match self {
            // Only the place to the right counts.
            Self::Row => {
                let x = match (digit, sign) {
                    (Some(digit), _) => 201.0 + 10.0 * digit,
                    (None, ' ') => 307.5,
                    (None, '.') => 301.0,
                    (None, 'k') => 316.0,
                    (None, 'M') => 327.0,
                    (None, 'G') => 337.0,
                    _ => 200.0,
                };
                DVec2::new(x, 0.0)
            }
            Self::Column(_) => {
                let row = match (digit, sign) {
                    (Some(digit), _) => return DVec2::new(335.0, 600.5 + 17.0 * digit),
                    (None, '.') => 0.0,
                    (None, '-') => 2.0,
                    (None, '+') => 3.0,
                    (None, 'k') => 4.0,
                    _ => 1.0,
                };
                DVec2::new(345.0, 600.5 + 17.0 * row)
            }
        }
    }

    /// Lets groups of four corners show the signs of a text, and blanks after its end.
    fn write(self, text: &str, corners: &mut [Corner]) {
        let signs = text.chars().chain(std::iter::repeat(' '));
        for (sign, corners) in signs.zip(corners.as_chunks_mut::<4>().0) {
            let sign = self.sign(sign);
            for (number, corner) in corners.iter_mut().enumerate() {
                let right = if number % 2 == 1 { 10.0 } else { 0.0 };
                corner.picture.x = (sign.x + right) / PICTURE.x;
                if let Self::Column(first) = self {
                    let is_upper = (number < 2) == (first == First::Upper);
                    let down = if is_upper { 0.0 } else { 19.0 };
                    corner.picture.y = (sign.y + down) / PICTURE.y;
                }
            }
        }
    }
}

/// A number with four digits that count, and a letter for thousands and millions.
/// C++: `PanelElement::DispStr`.
pub fn short(number: f64) -> String {
    let size = number.abs();
    let (unit, letter) = match size {
        _ if size < 1e3 => return format!("{number:6.1} "),
        _ if size < 1e6 => (1e3, 'k'),
        _ if size < 1e9 => (1e6, 'M'),
        _ if size < 1e12 => (1e9, 'G'),
        _ => return "--.--".into(),
    };
    let part = size / unit;
    let decimals = match part {
        _ if part < 10.0 => 3,
        _ if part < 100.0 => 2,
        _ => 1,
    };
    let sign = if number < 0.0 { '-' } else { ' ' };
    format!("{sign}{part:.decimals$}{letter}")
}

/// A number with its sign, three digits that count, and a letter for thousands and
/// millions. C++: `AngRateIndicator::ValStr`.
pub fn signed(number: f64) -> String {
    let size = number.abs();
    let units = [(1.0, " "), (1e3, "k"), (1e6, "M"), (1e9, "G")];
    // 0.995 of the next unit is written as 1.00 of it.
    let unit = units.into_iter().rfind(|(unit, _)| size > 0.995 * unit);
    let (unit, letter) = unit.unwrap_or(units[0]);
    let part = size / unit;
    let decimals = match part {
        _ if part > 9995.0 => return "----".into(),
        _ if part < 9.995 => 2,
        _ if part < 99.95 => 1,
        _ => 0,
    };
    let sign = if number < 0.0 { '-' } else { '+' };
    format!("{sign}{part:.decimals$}{letter}")
}

impl Dials {
    /// The nine numbers about turns: the turn and its change in degrees, and the torque in
    /// newton meters. Each of them comes for the yaw, the bank and the pitch.
    pub fn turns(&self) -> [f64; 9] {
        let [spin, change] =
            [self.spin, self.acceleration].map(|turn| turn.map(f64::to_degrees));
        let rows = [spin, change, self.torque].map(|row| [-row.y, row.z, row.x]);
        std::array::from_fn(|number| rows[number / 3][number % 3])
    }
}

impl Face {
    /// Changes the corners of the instrument, which are still as the file has them, and
    /// those that it adds to them.
    pub fn show(&self, dials: &Dials, corners: &mut [Corner], added: &mut [Corner]) {
        match self {
            Self::Horizon(plane) => horizon(dials, plane, corners),
            Self::Compass(plane) => compass(dials, plane, corners),
            Self::Attack => attack(dials, corners),
            Self::AttackNumber(first) => {
                let degrees = dials.attack.to_degrees();
                let decimals = usize::from(degrees.abs() < 10.0);
                Digits::Column(*first)
                    .write(&format!("{degrees:+.decimals$}"), corners);
            }
            Self::Load => load(dials, corners),
            Self::Climb(first) => {
                climb(dials, *first, corners);
                climb_digits(dials, corners, added);
            }
            Self::Turns => turns(dials, corners),
            Self::Strip(strip) => strip.show(dials, corners, added),
            Self::Globe(plane) => globe::show(&dials.ball, plane, added),
        }
    }

    /// How many corners it has.
    pub fn corners(&self) -> usize {
        match self {
            Self::Horizon(_) => 76,
            Self::Compass(_) => 44,
            Self::Attack | Self::Load => 8,
            Self::AttackNumber(_) => 16,
            Self::Climb(_) => 24,
            Self::Turns => 63,
            Self::Strip(strip) => strip.corners(),
            Self::Globe(_) => 0,
        }
    }

    /// How many corners it adds, four for each small picture.
    pub fn added(&self) -> usize {
        match self {
            Self::Climb(_) => Numbers::corners(CLIMB_DIGITS),
            Self::Strip(strip) => strip.added(),
            Self::Globe(_) => globe::CORNERS,
            _ => 0,
        }
    }
}

// ANCHOR: horizon
/// The horizon turns with the ship, and the picture on it slides. C++: `InstrAtt::Redraw`.
fn horizon(dials: &Dials, plane: &Plane, corners: &mut [Corner]) {
    /// Eight corners of the disk, and four of the mark for the bank at its upper edge,
    /// which lies on a second layer.
    const PLACES: [[f64; 2]; 12] = [
        [-108.0, 54.0],
        [-54.0, 108.0],
        [54.0, 108.0],
        [108.0, 54.0],
        [-108.0, -54.0],
        [-54.0, -108.0],
        [54.0, -108.0],
        [108.0, -54.0],
        [-6.0, 49.0],
        [6.0, 49.0],
        [-6.0, 37.0],
        [6.0, 37.0],
    ];
    /// The height of a right angle on the picture, and of its middle, in pixels.
    const RIGHT_ANGLE: f64 = 315.0;
    const MIDDLE: f64 = 1024.0 - 450.0;
    let (sine, cosine) = dials.bank.sin_cos();
    for (number, (corner, [x, y])) in corners.iter_mut().zip(PLACES).enumerate() {
        corner.place = plane.at(cosine * x + sine * y, cosine * y - sine * x);
        if number < 8 {
            // A disk with a radius of 108 shows 45 degrees up and down.
            let angle = y / 108.0 * FRAC_PI_4 + dials.pitch;
            let shift = angle / FRAC_PI_2 * RIGHT_ANGLE;
            corner.picture.y = (MIDDLE - shift) / PICTURE.y;
        } else {
            corner.place += plane.front;
        }
    }
    // The ribbon with the heading: 121 of 864 pixels.
    let ribbon = dials.heading.rem_euclid(TAU) / TAU * 864.0;
    for (corner, start) in corners[12..16].iter_mut().zip([1024.0, 903.0].repeat(2)) {
        corner.picture.y = (start - ribbon) / PICTURE.y;
    }
    // DIVERGES: just before north, the original writes 360 here, but 000 below the compass.
    let degrees = dials.heading.rem_euclid(TAU).to_degrees().round() % 360.0;
    let numbers = [
        (16..40, short(dials.altitude)[1..].to_owned()),
        (40..64, short(dials.speed)[1..].to_owned()),
        (64..76, format!("{degrees:03.0}")),
    ];
    for (place, number) in numbers {
        Digits::Row.write(&number, &mut corners[place]);
    }
}
// ANCHOR_END: horizon

/// The rose, the course, the bearing and the path to a runway. C++: `InstrHSI::Redraw`.
fn compass(dials: &Dials, plane: &Plane, corners: &mut [Corner]) {
    let turned = |angle: f64, x: f64, y: f64| {
        let (sine, cosine) = angle.sin_cos();
        plane.at(cosine * x - sine * y, sine * x + cosine * y)
    };
    let quad = |x: f64, top: f64, bottom: f64| {
        [[-x, top], [x, top], [-x, bottom], [x, bottom]]
    };
    let mut set = |first: usize, angle: f64, places: [[f64; 2]; 4]| {
        // The rose is behind the needles, and these are behind the marks.
        let layer = match first {
            0 => 0.0,
            12 | 16 => 1.0,
            _ => 2.0,
        };
        for (corner, [x, y]) in corners[first..first + 4].iter_mut().zip(places) {
            corner.place = turned(angle, x, y) + layer * plane.front;
        }
    };
    let Dials {
        heading,
        course,
        guidance,
        ..
    } = *dials;
    set(0, heading, quad(60.5, 60.5, -60.5));
    match guidance {
        Some(guidance) => set(12, heading - guidance.bearing, quad(6.2, 61.0, 45.0)),
        // Without a beacon the needle hides behind the edge.
        None => set(12, 0.0, [[-65.0, 0.0]; 4]),
    }
    set(16, heading - course, quad(32.2, 4.7, -4.7));
    set(20, heading - course, quad(6.2, 60.5, -60.5));
    // The middle of the course moves aside by a dot for every two degrees.
    let off = guidance.map_or(0.0, |guidance| guidance.deviation.to_degrees());
    let aside = off.clamp(-8.0, 8.0) * 5.175;
    let bar = quad(3.65, 26.82, -26.82).map(|[x, y]| [x + aside, y]);
    set(24, heading - course, bar);
    let slope = guidance.and_then(|guidance| guidance.slope);
    let above = slope.map_or(0.0, |slope| slope.to_degrees());
    let down = (above * 20.0).clamp(-45.0, 45.0);
    let mark = [[64.0, 4.0], [76.5, 4.0], [64.0, -4.0], [76.5, -4.0]];
    set(28, 0.0, mark.map(|[x, y]| [x, y - down]));

    // The scale for the path to a runway, and its mark.
    let is_runway = slope.is_some();
    for corner in &mut corners[10..12] {
        corner.picture.x = if is_runway { 355.5 } else { 200.5 } / PICTURE.x;
    }
    for (corner, x) in corners[28..32].iter_mut().zip([294.5, 307.5].repeat(2)) {
        corner.picture.x = if is_runway { x } else { 196.5 } / PICTURE.x;
    }
    let degrees = course.to_degrees().round().rem_euclid(360.0);
    Digits::Row.write(&format!("{degrees:03.0}"), &mut corners[32..44]);
}

// ANCHOR: tape
/// A piece of a tape that slides behind a window. Beyond its ends there is nothing.
struct Tape {
    /// The first and the last pixel of the tape on the picture.
    ends: [f64; 2],
    /// Half of what the window shows.
    half: f64,
}

impl Tape {
    /// The window has four pairs of corners, from above to below. Those in the middle have
    /// to find the ends of the tape if these come into the window.
    fn show(&self, middle: f64, corners: &mut [Corner]) {
        let [top, bottom] = [corners[0].place, corners[6].place];
        let [right_top, right_bottom] = [corners[1].place, corners[7].place];
        let shown = [middle - self.half, middle + self.half];
        let cut = shown.map(|pixel| pixel.clamp(self.ends[0], self.ends[1]));
        for (pair, pixel) in [1, 2].into_iter().zip(cut) {
            let share = (pixel - shown[0]) / (2.0 * self.half);
            corners[2 * pair].place = top.lerp(bottom, share);
            corners[2 * pair + 1].place = right_top.lerp(right_bottom, share);
            for corner in &mut corners[2 * pair..2 * pair + 2] {
                corner.picture.y = pixel / PICTURE.y;
            }
        }
    }
}
// ANCHOR_END: tape

/// C++: `InstrAOA::Redraw2D`.
// DIVERGES: the tape follows the angle at once. In the original it needs a second for 20
// degrees.
fn attack(dials: &Dials, corners: &mut [Corner]) {
    let degrees = dials.attack.to_degrees();
    let shown = degrees.clamp(-45.0, 45.0);
    // The scale has 12 pixels for a degree near zero, and 5 for one beyond 5 degrees.
    let size = shown.abs();
    let way = if size <= 5.0 {
        12.0 * size
    } else {
        60.0 + 5.0 * (size - 5.0)
    };
    let tape = Tape {
        ends: [259.0, 771.0],
        half: 50.0,
    };
    tape.show(516.0 - way.copysign(shown), corners);
}

/// Two dark covers over a colored bar let us see how large the load is.
/// C++: `InstrAOA::Redraw2D`.
fn load(dials: &Dials, corners: &mut [Corner]) {
    // The bar has a length of 60.5 pixels, of which the largest load takes 51.
    let share = (dials.load / dials.most_load * 51.0).clamp(-60.0, 60.0) / 60.5;
    let [upper, lower] = [share.max(0.0), (-share).max(0.0)];
    for side in 0..2 {
        let ends = [0, 6].map(|corner| corners[corner + side].place);
        let middle = corners[2 + side].place;
        corners[2 + side].place = middle.lerp(ends[0], upper);
        corners[4 + side].place = middle.lerp(ends[1], lower);
    }
}

/// C++: `InstrVS::Redraw2D`.
fn climb(dials: &Dials, first: First, corners: &mut [Corner]) {
    // A mark on the tape stands for ten meters per second, and is 15 pixels high.
    let middle = 412.0 - 15.0 * on_tape(dials.climb / 10.0);
    for (corner, side) in corners.iter_mut().zip([-50.0, -50.0, 50.0, 50.0]) {
        corner.picture.y = (middle + side) / PICTURE.y;
    }
    let text = match dials.climb.abs() {
        speed if speed < 100.0 => format!("{:+.1}", dials.climb),
        speed if speed < 1e4 => format!("{:+.0}", dials.climb),
        speed if speed < 1e7 => format!("{:+3.0}k", (dials.climb / 1e3).trunc()),
        _ => "----".into(),
    };
    Digits::Column(first).write(&text, &mut corners[4..24]);
}

/// The numbers beside the marks of the tape: hundreds of meters per second need three
/// digits, thousands four.
fn climb_digits(dials: &Dials, tape: &[Corner], added: &mut [Corner]) {
    let numbers = Numbers {
        picture: PICTURE,
        width: 41.0,
        left: 12.5,
        digits: 328.0,
        zeros: [596.0, 684.0],
        text: |mark| format!("{:.0}", mark % 1000.0 * 10.0),
    };
    numbers.write::<{ 4 * CLIMB_DIGITS }>(dials.climb / 10.0, tape, added);
}

/// How many digits a number beside the tape for the climb can have.
const CLIMB_DIGITS: usize = 4;

/// Uncovers the scales for the turn, its change, and what causes it.
/// C++: `AngRateIndicator::Redraw2D`.
fn turns(dials: &Dials, corners: &mut [Corner]) {
    let scales = corners.as_chunks_mut::<7>().0;
    for (number, (value, scale)) in dials.turns().into_iter().zip(scales).enumerate() {
        // The torque in kN·m.
        let value = if number < 6 { value } else { value / 1e3 };
        // The scale is logarithmic, from 0.1 to a little more than 200.
        let angle = (value.abs().log10() + 1.0) * 40f64.to_radians();
        if angle > 0.0 {
            // The two halves of the scale for the pitch are in the other order.
            let is_first = (value < 0.0) != (number % 3 == 2);
            uncover(angle.min(3.0 * FRAC_PI_4), usize::from(!is_first), scale);
        }
    }
}

// ANCHOR: uncover
/// Half of a round scale lies below a cover that has two triangles. Two of its corners move
/// along the edge of a square, and so the edge of the cover turns like a needle.
/// C++: `AngRateIndicator::UncoverScale`.
fn uncover(angle: f64, half: usize, scale: &mut [Corner]) {
    let center = scale[6].place;
    let [end, corner] = [3 * half, 3 * half + 1];
    let ahead = scale[end].place - center;
    let aside = scale[corner].place - scale[end].place;
    if angle <= FRAC_PI_4 {
        scale[end].place = center + ahead + aside * angle.tan();
    } else {
        let place = center + aside + ahead * (FRAC_PI_2 - angle).tan();
        scale[end].place = place;
        scale[corner].place = place;
    }
}
// ANCHOR_END: uncover

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use orbiter_golden::{Value, cases, number, numbers, section};

    use super::*;
    use crate::ball::{Angles, Layout};

    /// The corners in a golden file: a place and a place on the picture.
    fn corners(value: &Value) -> Vec<Corner> {
        let corner = |value| {
            let [x, y, right, down] = numbers(value);
            Corner {
                place: DVec3::new(x, y, 0.0),
                picture: DVec2::new(right, down),
                ..Corner::default()
            }
        };
        cases(value).iter().map(corner).collect()
    }

    /// The original computes with numbers of 32 bits. For a pixel in a thousand, that
    /// leaves four digits after the point.
    #[track_caller]
    fn assert_like(expected: &Value, corners: &[Corner], what: &Value) {
        for (number, (wanted, corner)) in
            self::corners(expected).iter().zip(corners).enumerate()
        {
            let place = (wanted.place - corner.place).truncate();
            let picture = (wanted.picture - corner.picture) * PICTURE;
            assert!(
                place.length() < 2e-4 && picture.length() < 2e-4,
                "corner {number} for {what}: {place} {picture}"
            );
        }
    }

    #[test]
    fn the_horizon_is_that_of_the_original() {
        let face = Face::Horizon(Plane::flat(641.0, 150.0));
        for case in cases(&section("panel", "horizon")) {
            let [bank, pitch, heading, altitude, speed] = numbers(&case["in"]);
            let dials = Dials {
                pitch,
                heading,
                bank,
                altitude,
                speed,
                ..Dials::default()
            };
            let mut corners = vec![Corner::default(); face.corners()];
            face.show(&dials, &mut corners, &mut []);
            assert_like(&case["out"], &corners, &case["in"]);
        }
    }

    #[test]
    fn the_compass_is_that_of_the_original() {
        let face = Face::Compass(Plane::flat(641.0, 473.0));
        for case in cases(&section("panel", "compass")) {
            let [heading, course, bearing, distance, altitude] = numbers(&case["in"]);
            let kind = number(&case["kind"]);
            let guidance = (kind > 0.0).then(|| {
                let deviation = (bearing - course + PI).rem_euclid(TAU) - PI;
                let along = distance * (course - bearing).cos();
                Guidance {
                    bearing,
                    deviation: match deviation {
                        off if off < -FRAC_PI_2 => -PI - off,
                        off if off > FRAC_PI_2 => PI - off,
                        off => off,
                    },
                    slope: (kind == 3.0)
                        .then(|| altitude.atan2(along) - 4f64.to_radians()),
                }
            });
            let dials = Dials {
                heading,
                course,
                guidance,
                ..Dials::default()
            };
            let mut corners = vec![Corner::default(); face.corners()];
            face.show(&dials, &mut corners, &mut []);
            assert_like(&case["out"], &corners, &case["in"]);
        }
    }

    #[test]
    fn the_tapes_are_those_of_the_original() {
        for case in cases(&section("panel", "attack")) {
            let [attack, load] = numbers(&case["in"]);
            let dials = Dials {
                attack,
                load,
                most_load: 16e3,
                ..Dials::default()
            };
            let mut corners = corners(&case["from"]);
            for (face, first) in [
                (Face::Attack, 0),
                (Face::Load, 16),
                (Face::AttackNumber(First::Upper), 24),
            ] {
                let own = first..first + face.corners();
                face.show(&dials, &mut corners[own], &mut []);
            }
            assert_like(&case["out"], &corners, &case["in"]);
        }
        for case in cases(&section("panel", "climb")) {
            let dials = Dials {
                climb: number(&case["in"]),
                ..Dials::default()
            };
            let mut corners = corners(&case["from"]);
            let mut added = vec![Corner::default(); Face::Climb(First::Upper).added()];
            Face::Climb(First::Upper).show(&dials, &mut corners, &mut added);
            assert_like(&case["out"], &corners, &case["in"]);
            assert_same_digits(&case["digits"], &corners, &added);
        }
    }

    /// The ball, the tapes with wheels, and the levers of the Shuttle-A.
    #[test]
    fn the_shuttle_a_has_the_gauges_of_the_original() {
        let plane = Plane {
            right: 68.0 * DVec3::X,
            up: -68.0 * DVec3::Y,
            ..Plane::flat(817.0, 113.0)
        };
        for case in cases(&section("gauges", "ball")) {
            let [roll, pitch, yaw] = numbers(&case["angles"]);
            let layout = match number(&case["layout"]) {
                0.0 => Layout::Upright,
                _ => Layout::Lying,
            };
            let ball = Ball {
                angles: Angles { roll, pitch, yaw },
                layout,
            };
            let mut corners = vec![Corner::default(); Face::Globe(plane).added()];
            let dials = Dials {
                ball,
                ..Dials::default()
            };
            Face::Globe(plane).show(&dials, &mut [], &mut corners);
            // In the original, 13 circles from pole to pole have 25 corners each.
            let pieces = corners.as_chunks::<4>().0;
            let mut seen = 0;
            for place in cases(&case["places"]) {
                let [number, x, y, right, down] = numbers(place);
                let number = number as usize;
                let [circle, on] = [number / 25, number % 25];
                if circle == 12 || on == 24 {
                    continue;
                }
                let corner = &pieces[24 * circle + on][0];
                if *corner == Corner::default() {
                    continue;
                }
                seen += 1;
                let place = corner.place.truncate() - DVec2::new(x, y);
                let picture = (corner.picture - DVec2::new(right, down)) * 512.0;
                assert!(
                    place.length() < 2e-4 && picture.length() < 2e-4,
                    "{number}: {place} {picture}"
                );
            }
            assert!(seen > 12, "{seen}");
        }
        for case in cases(&section("gauges", "strips")) {
            let value = number(&case["in"]);
            let mut dials = Dials {
                apsides: Some(numbers(&case["apsides"])),
                most_climb: Some(number(&case["most"])),
                ..Dials::default()
            };
            let strip = match case["shows"].as_str() {
                Some("speed") => {
                    dials.ground_speed = value;
                    Strip::Speed
                }
                Some("altitude") => {
                    dials.altitude = value;
                    Strip::Altitude
                }
                _ => {
                    dials.climb = value;
                    Strip::Climb
                }
            };
            let mut corners = corners(&case["from"]);
            assert_eq!(corners.len(), strip.corners());
            let mut added = vec![Corner::default(); strip.added()];
            Face::Strip(strip).show(&dials, &mut corners, &mut added);
            // The marks for the speed have never moved.
            let count = if strip == Strip::Speed {
                16
            } else {
                corners.len()
            };
            for (corner, wanted) in
                corners[..count].iter().zip(self::corners(&case["out"]))
            {
                let place = (wanted.place - corner.place).truncate();
                let picture = (wanted.picture - corner.picture) * 512.0;
                assert!(
                    place.length() < 2e-4 && picture.length() < 2e-3,
                    "{strip:?} {value}: {place} {picture}"
                );
            }
            let digits = added.as_chunks::<4>().0;
            let whole = digits.iter().filter(|corners| {
                (corners[2].picture.y - corners[0].picture.y) * 512.0 > 7.999
            });
            let top = 512.0 * corners[0].picture.y;
            let on_picture = |copy: &Value| {
                let [_, y, _, from]: [f64; 4] = numbers(copy);
                (y - top > -1e-3 && y - top + 8.0 < 100.001).then_some(from)
            };
            let expected: Vec<_> = cases(&case["digits"])
                .iter()
                .filter_map(on_picture)
                .collect();
            let shown: Vec<_> = whole.map(|digit| digit[0].picture.y * 512.0).collect();
            assert_eq!(expected.len(), shown.len(), "{strip:?} {value}");
            for (expected, shown) in expected.iter().zip(&shown) {
                assert!((expected - shown).abs() < 1e-6, "{strip:?} {value}");
            }
        }
        for case in cases(&section("gauges", "levers")) {
            let center = number(&case["center"]);
            let levels: [f64; 2] = numbers(&case["in"]);
            let expected = self::corners(&case["out"]);
            for (side, level) in levels.into_iter().enumerate() {
                let middle = center + 25.0 * (side as f64 - 0.5);
                let mut corners = drum::corners(DVec3::new(middle, 363.0, 0.0));
                let eye = DVec3::new(625.0, 218.0, -2000.0);
                drum::turn(DVec3::new(middle, 363.0, 0.0), eye)
                    .apply(level, &mut corners);
                for (corner, wanted) in corners.iter().zip(&expected[8 * side..]) {
                    let place = (wanted.place - corner.place).truncate();
                    assert!(place.length() < 2e-4, "{level}: {place}");
                }
            }
        }
    }

    /// The original copies its digits onto the tape. Those that the window shows as a whole
    /// must be the same on the same places.
    #[track_caller]
    fn assert_same_digits(copies: &Value, tape: &[Corner], added: &[Corner]) {
        let top = tape[0].picture.y * PICTURE.y;
        let expected: Vec<[f64; 4]> = cases(copies)
            .iter()
            .map(|copy| {
                let [x, y, from_x, from_y]: [f64; 4] = numbers(copy);
                [x, y - top, from_x, from_y]
            })
            .filter(|[_, y, _, from_y]| {
                let is_blank = [676.0, 764.0].contains(from_y);
                !is_blank && *y > -1e-3 && y + 8.0 < 100.001
            })
            .collect();
        let shown = added.as_chunks::<4>().0.iter().filter_map(|corners| {
            let from = corners[0].picture * PICTURE;
            let height = (corners[2].picture - corners[0].picture).y * PICTURE.y;
            let place = corners[0].place - tape[0].place;
            (height > 7.999).then_some([
                314.5 + place.x / 44.0 * 41.0,
                place.y / 118.0 * 100.0,
                from.x,
                from.y,
            ])
        });
        let shown: Vec<_> = shown.collect();
        assert_eq!(expected.len(), shown.len());
        for (expected, shown) in expected
            .into_iter()
            .flatten()
            .zip(shown.into_iter().flatten())
        {
            assert!((expected - shown).abs() < 0.6, "{expected} {shown}");
        }
    }

    #[test]
    fn the_scales_for_turns_are_those_of_the_original() {
        for case in cases(&section("panel", "turns")) {
            let [spin, acceleration, torque]: [DVec3; 3] = {
                let all: [f64; 9] = numbers(&case["in"]);
                std::array::from_fn(|row| DVec3::from_slice(&all[3 * row..]))
            };
            let dials = Dials {
                spin,
                acceleration,
                torque,
                ..Dials::default()
            };
            let mut corners = corners(&case["from"]);
            Face::Turns.show(&dials, &mut corners, &mut []);
            assert_like(&case["out"], &corners, &case["in"]);
        }
    }

    #[test]
    fn numbers_are_written_as_in_the_original() {
        for case in cases(&section("panel", "short")) {
            let value = number(&case[0]);
            assert_eq!(case[1], short(value), "{value}");
        }
        for case in cases(&section("panel", "signed")) {
            let value = number(&case[0]);
            assert_eq!(case[1], signed(value), "{value}");
        }
    }

    #[test]
    fn a_panel_stays_at_its_edge() {
        let hanging = Hanging {
            size: DVec2::new(1280.0, 572.0),
            edge: Edge::Bottom(190.0),
            window: DVec2::new(1600.0, 900.0),
        };
        let still = Zoom::default();
        let first = hanging.first();
        assert_eq!(first.scale, 1.25);
        assert_eq!(first.origin, DVec2::new(0.0, 900.0 - 382.0 * 1.25));
        // Up until its lower edge is at that of the window, and down until it is gone.
        let up = hanging.moved(first, DVec2::new(50.0, -1000.0), still);
        assert_eq!(up.origin, DVec2::new(0.0, 900.0 - 572.0 * 1.25));
        let down = hanging.moved(first, DVec2::new(0.0, 1000.0), still);
        assert_eq!(down.origin.y, 900.0);
        // What is under the pointer stays there.
        let pointer = DVec2::new(400.0, 700.0);
        let zoom = Zoom {
            factor: 1.5,
            around: pointer,
        };
        let near = hanging.moved(first, DVec2::ZERO, zoom);
        let [before, after] = [first, near].map(|place| place.on_panel(pointer));
        assert!(before.distance(after) < 1e-9 && near.scale == 1.875);
    }

    /// C++: `rotm`.
    #[test]
    fn a_switch_turns_as_in_the_original() {
        let (axis, angle) = (DVec3::new(0.0, -0.58280, 0.81262), 0.49);
        let (sin, cos) = f64::sin_cos(angle);
        let DVec3 { x, y, z } = axis;
        let t = 1.0 - cos;
        let rows = [
            DVec3::new(t * x * x + cos, t * x * y - z * sin, t * x * z + y * sin),
            DVec3::new(t * x * y + z * sin, t * y * y + cos, t * y * z - x * sin),
            DVec3::new(t * x * z - y * sin, t * y * z + x * sin, t * z * z + cos),
        ];
        let hinge = DVec3::new(-0.163, 1.013, 7.202);
        let arm = DVec3::new(0.003, 0.012, -0.007);
        let mut corners = [Corner {
            place: hinge + arm,
            ..Corner::default()
        }];
        let turn = Change::Turn {
            hinge,
            axis,
            angle,
            rest: -0.5,
        };
        turn.apply(0.5, &mut corners);
        let expected = hinge + DVec3::from(rows.map(|row| row.dot(arm)));
        assert!(corners[0].place.distance(expected) < 1e-7);
    }

    #[test]
    fn a_finger_finds_a_button_in_a_room() {
        let eye = DVec3::new(0.0, 1.467, 6.782);
        let center = DVec3::new(-0.07638, 1.02668, 7.21179);
        let axis = DVec3::new(0.0, -0.58280, 0.81262);
        let button = Area::around(center, axis, 0.0158);
        let hit = |aim: DVec3| {
            let way = aim - eye;
            button.hit(Ray { from: eye, way })
        };
        let (_, place) = hit(center).expect("the middle of the button");
        assert!(place.distance(DVec2::splat(0.5)) < 1e-9);
        assert!(hit(center + DVec3::X * 0.0157).is_some());
        assert!(hit(center + DVec3::X * 0.0230).is_none());
    }

    #[test]
    fn a_picture_leads_to_its_place_on_the_mesh() {
        let corner = |x: f64, y: f64, picture: [f64; 2]| Corner {
            place: DVec3::new(x, 0.8 * y, 0.6 * y),
            picture: picture.into(),
            ..Corner::default()
        };
        // A sheet of two by one meters, with the picture upside down as in most meshes.
        let corners = [
            corner(0.0, 0.0, [0.1, 0.9]),
            corner(2.0, 0.0, [0.5, 0.9]),
            corner(0.0, 1.0, [0.1, 0.4]),
        ];
        let area = Area::on_picture(&corners, [0.2, 0.4, 0.3, 0.65]).expect("an area");
        let expected = Area::between([
            DVec3::new(0.5, 0.8, 0.6),
            DVec3::new(1.0, 0.8, 0.6),
            DVec3::new(0.5, 0.4, 0.3),
        ]);
        let pairs = [
            (area.corner, expected.corner),
            (area.right, expected.right),
            (area.down, expected.down),
        ];
        assert!(
            pairs
                .iter()
                .all(|(one, other)| one.distance(*other) < 1e-12)
        );
        // Somebody who stands where z is smaller sees it from the front.
        let raised = area.raised(0.1).corner - area.corner;
        assert!(raised.distance(DVec3::new(0.0, 0.06, -0.08)) < 1e-12);
        // Corners that all show the same place lead nowhere.
        assert_eq!(Area::on_picture(&[corners[0]; 3], [0.0; 4]), None);
    }

    #[test]
    fn a_line_ends_at_the_edge_of_the_glass() {
        let line = |places: &[[f64; 2]]| cut(places.iter().map(|&p| Some(p.into())));
        let v = |x, y| DVec2::new(x, y);
        // Through the glass, along a bend within it, and past a corner.
        assert_eq!(
            line(&[[-1.0, 0.5], [3.0, 0.5]]),
            [[v(0.0, 0.5), v(1.0, 0.5)]]
        );
        let bend = [[0.5, 0.5], [0.75, 0.5], [0.75, 1.5]];
        let expected = [[v(0.5, 0.5), v(0.75, 0.5), v(0.75, 1.0)]];
        assert_eq!(line(&bend), expected);
        assert!(line(&[[-0.5, 0.75], [0.75, 2.0]]).is_empty());
        // Out and in again: two pieces.
        let twice = [[0.5, 0.5], [0.5, -0.5], [0.75, -0.5], [0.75, 0.5]];
        assert_eq!(line(&twice).len(), 2);
        // A place behind the eye breaks a line.
        let broken = cut([Some(v(0.2, 0.2)), None, Some(v(0.4, 0.4))]);
        assert!(broken.is_empty());
    }

    #[test]
    fn a_finger_finds_its_area() {
        let area = Area::flat([100.0, 50.0, 140.0, 70.0]);
        let place = |x, y| area.hit(Ray::onto(DVec2::new(x, y)));
        assert_eq!(place(110.0, 65.0), Some((1.0, DVec2::new(0.25, 0.75))));
        assert_eq!(place(99.0, 65.0), None);
        // The right half of the same area, seen from the side.
        let half = area.part([0.5, 0.0, 1.0, 1.0]);
        let from = DVec3::new(120.0, 60.0, -10.0);
        let ray = Ray {
            from,
            way: DVec3::new(1.0, 0.0, 1.0),
        };
        assert_eq!(half.hit(ray), Some((10.0, DVec2::new(0.5, 0.5))));
        let way = DVec3::X;
        assert_eq!(half.meet(Ray { from, way }), None);
    }

    #[test]
    fn a_lever_sits_in_a_notch() {
        let lever = Change::Lever {
            notch: DVec3::NEG_Y * 8.0,
            ways: [DVec3::NEG_Y * 108.0, DVec3::Y * 30.0],
        };
        let moved = |value| {
            let mut corner = [Corner::default()];
            lever.apply(value, &mut corner);
            corner[0].place.y
        };
        assert_eq!([0.0, -116.0, 38.0], [0.0, 1.0, -1.0].map(moved));
    }
}
