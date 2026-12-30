//! The head-up display: the numbers and marks in front of the view.
//!
//! Port of: Src/Orbiter/hud.cpp, Src/Orbiter/hud.h, Src/Vessel/Atlantis/Atlantis/Atlantis.cpp
//!
//! A mode is a function from what a ship does to a [`Sketch`]. Nothing here draws.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use glam::{DMat3, DQuat, DVec2, DVec3};

use crate::autopilot::Direction;
use crate::camera::Viewfinder;
use crate::frames::{Frame, Place};
use crate::gravity::StateVector;
use crate::mfd::surface::THINNEST;
use crate::radio::Channel;
use crate::sketch::{Align, Ink, Sketch};
use crate::surroundings::Surroundings;
use crate::system::Spin;
use crate::units::Distance;

// ANCHOR: mode
/// What the display is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Everything relative to the plane of the orbit. C++: `HUD_Orbit`.
    #[default]
    Orbit,
    /// Everything relative to the horizon. C++: `HUD_Surface`.
    Surface,
    /// Everything relative to a docking port. C++: `HUD_Docking`.
    Docking,
}

impl Mode {
    /// The next one. C++: `Pane::SwitchHUDMode`.
    pub fn next(self) -> Self {
        match self {
            Self::Orbit => Self::Surface,
            Self::Surface => Self::Docking,
            Self::Docking => Self::Orbit,
        }
    }
}

/// The name in a scenario.
impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Orbit => "Orbit",
            Self::Surface => "Surface",
            Self::Docking => "Docking",
        })
    }
}

impl FromStr for Mode {
    type Err = NoSuchMode;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        [Self::Orbit, Self::Surface, Self::Docking]
            .into_iter()
            .find(|mode| mode.to_string().eq_ignore_ascii_case(name))
            .ok_or(NoSuchMode)
    }
}

/// The display has no mode with this name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoSuchMode;

impl fmt::Display for NoSuchMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the modes are `orbit`, `surface` and `docking`")
    }
}

impl Error for NoSuchMode {}

/// The four colors of the original. C++: `Pane::SetHUDColour`.
pub const INKS: [Ink; 4] = [
    Ink([0x00, 0xff, 0x00]),
    Ink([0xcc, 0x44, 0x00]),
    Ink([0xff, 0xff, 0x80]),
    Ink([0x00, 0xa3, 0xcc]),
];
// ANCHOR_END: mode

// ANCHOR: plane
/// A plane that counts as level, and a direction in it that counts as ahead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level(DQuat);

impl Level {
    /// The plane of the orbit, with prograde ahead, and up where the normal is.
    pub fn of_orbit(motion: StateVector) -> Self {
        let up = Direction::Normal.of(motion);
        let ahead = Direction::Prograde.of(motion);
        Self(DQuat::from_mat3(&DMat3::from_cols(
            up.cross(ahead),
            up,
            ahead,
        )))
    }

    /// The horizon at a place on a body with this attitude, with north ahead.
    pub fn of_horizon(place: Place, body: DQuat) -> Self {
        Self(body * place.horizon().rotation)
    }

    /// The direction at an angle to the right of ahead, and at an angle above the plane.
    pub fn direction(self, [azimuth, elevation]: [f64; 2]) -> DVec3 {
        let level = DVec3::new(azimuth.sin(), 0.0, azimuth.cos());
        self.0 * (level * elevation.cos() + DVec3::Y * elevation.sin())
    }

    /// Both angles of a direction, in radians.
    pub fn angles(self, direction: DVec3) -> [f64; 2] {
        let DVec3 { x, y, z } = self.0.inverse() * direction.normalize();
        [x.atan2(z), y.clamp(-1.0, 1.0).asin()]
    }
}
// ANCHOR_END: plane

// ANCHOR: glass
/// The glass between the pilot and the world.
#[derive(Clone, Copy, Debug)]
pub struct Glass {
    /// What the pilot sees.
    pub finder: Viewfinder,
    /// Where the nose of the ship points.
    pub nose: DVec3,
    /// The color of the marks.
    pub ink: Ink,
}

impl Glass {
    /// Where a direction is on the glass, if it is on it. C++: `HUD::GlobalToHUD`.
    fn place(&self, direction: DVec3) -> Option<DVec2> {
        let place = self.finder.direction(direction).map(DVec2::from)?;
        let inside = place.cmpge(DVec2::ZERO) & place.cmple(self.size());
        inside.all().then_some(place)
    }

    fn size(&self) -> DVec2 {
        self.finder.size.into()
    }

    fn center(&self) -> DVec2 {
        self.size() / 2.0
    }

    /// The distance of the eye from the glass, in pixels. C++: `Camera::Scale`.
    fn depth(&self) -> f64 {
        self.center().y / self.finder.aperture.half_angle().tan()
    }

    /// The height of a letter.
    fn letter(&self) -> f64 {
        (self.size().y / 72.0).max(9.0)
    }

    /// The radius of a marker. C++: `HUDPAINTSPEC::Markersize`.
    fn marker(&self) -> f64 {
        (self.size().y / 45.0).max(12.0)
    }
}
// ANCHOR_END: glass

// ANCHOR: marks
/// The shapes that mark a direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Marker {
    /// A circle with a cross: the ship flies there.
    Ahead,
    /// A circle with a dot: the ship comes from there.
    Behind,
}

impl Glass {
    // ANCHOR: mark
    /// Marks a direction, if it is on the glass. C++: `HUD::GlobalDrawMarker`.
    fn mark(&self, sketch: &mut Sketch, direction: DVec3, marker: Marker) -> bool {
        let Some(place) = self.place(direction) else {
            return false;
        };
        let radius = self.marker();
        sketch.circle(place, radius);
        match marker {
            Marker::Ahead => {
                for arm in [DVec2::X, DVec2::Y].map(|axis| axis * radius) {
                    sketch.line([place - arm, place + arm]);
                }
            }
            Marker::Behind => sketch.circle(place, 0.15 * radius),
        }
        true
    }

    /// An arrow around the center that says to which side one has to turn for a
    /// direction.
    /// C++: `HUD::OffscreenDirMarker`.
    fn point_to(&self, sketch: &mut Sketch, direction: DVec3, name: &str) {
        let seen = self.finder.view.attitude.inverse() * direction;
        // On the glass, y goes down.
        let toward = DVec2::new(seen.x, -seen.y).normalize_or(DVec2::X);
        let size = self.marker();
        let base = self.center() + toward * 7.0 * size;
        let side = toward.perp() * size;
        sketch.outline([base + toward * 3.0 * size, base + side, base - side]);
        let name_at = base - toward * 2.0 * size;
        sketch.write(name, name_at, Align::Middle, self.letter());
    }
    // ANCHOR_END: mark

    /// Where the nose points: two lines, and the top of an arrow between them.
    /// C++: `HUD::DrawCenterMarker`.
    fn mark_nose(&self, sketch: &mut Sketch) {
        let Some(nose) = self.place(self.nose) else {
            return;
        };
        let size = 1.4 * self.marker();
        let at = |x, y| nose + size * DVec2::new(x, y);
        sketch.line([at(-2.0, 0.0), at(-1.0, 0.0)]);
        sketch.line([at(1.0, 0.0), at(2.0, 0.0)]);
        sketch.line([at(-1.0, 1.0), at(0.0, 0.0), at(1.0, 1.0)]);
    }

    /// A number in a box, with its name beside it.
    fn show(&self, sketch: &mut Sketch, side: Side, name: &str, value: f64) {
        let letter = self.letter();
        let half = letter * DVec2::new(3.2, 1.0);
        let away = 0.4 * self.size().y;
        let (sign, align) = match side {
            Side::Left => (-1.0, Align::End),
            Side::Right => (1.0, Align::Begin),
        };
        let middle = DVec2::new(self.center().x + sign * away, 4.0 * letter);
        let corner = |x: f64, y: f64| middle + half * DVec2::new(x, y);
        sketch.outline([
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ]);
        sketch.write(Distance(value).to_string(), middle, Align::Middle, letter);
        let beside = middle + DVec2::X * sign * (half.x + 0.5 * letter);
        sketch.write(name, beside, align, 0.8 * letter);
    }
}

/// The left or the right box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}
// ANCHOR_END: marks

// ANCHOR: ladder
/// The step from bar to bar.
const BAR: f64 = 10.0;

impl Glass {
    /// The half of the glass, up and down from the nose, on which the ladder stands.
    /// C++: `ladder_range`.
    fn reach(&self) -> f64 {
        0.43 * self.size().y
    }

    // ANCHOR: bars
    /// Bars every ten degrees above and below a plane. C++: `HUD::DrawLadderBar`.
    // DIVERGES: the bars of the original have equal distances, and here every bar is
    // where its direction is.
    fn ladder(&self, sketch: &mut Sketch, level: Level) {
        let [azimuth, pitch] = level.angles(self.nose);
        let reach = (self.reach() / self.depth()).atan();
        // From far away the bars would be a spot of ink.
        if self.depth() * BAR.to_radians().tan() < 0.1 * self.reach() {
            return;
        }
        let number = |angle: f64| (angle.to_degrees() / BAR).floor() as i32;
        for bar in number(pitch - reach) + 1..=number(pitch + reach) {
            let elevation = f64::from(bar) * BAR;
            self.bar(sketch, level, [azimuth, elevation.to_radians()], bar);
        }
    }
    // ANCHOR_END: bars

    /// One bar with its number.
    fn bar(&self, sketch: &mut Sketch, level: Level, angles: [f64; 2], bar: i32) {
        let [azimuth, elevation] = angles;
        let middle = level.direction(angles);
        let right = level.direction([azimuth + 90_f64.to_radians(), 0.0]);
        let up = level.direction([azimuth, elevation + 90_f64.to_radians()]);
        // ANCHOR: bar
        // The lengths are those of the original in the middle of the glass, where the
        // directions one unit away are as far from each other as the depth of the glass.
        let half = 0.12 * self.size().x / self.depth();
        let place = |x: f64, y: f64| {
            let direction = middle + half * (x * right + y * up);
            self.finder.direction(direction).map(DVec2::from)
        };
        // ANCHOR_END: bar
        let mut line = |points: &[[f64; 2]]| {
            let points = points.iter().map(|&[x, y]| place(x, y));
            if let Some(points) = points.collect::<Option<Vec<_>>>() {
                sketch.line(points);
            }
        };
        // Behind the pole the numbers go down again.
        let number = match bar {
            10.. => 18 - bar,
            ..=-10 => -18 - bar,
            _ => bar,
        };
        // The ends of a bar point to the plane.
        let end = match (number, bar == number) {
            (0, _) => 0.0,
            (1.., true) | (..0, false) => -0.1,
            (..0, true) | (1.., false) => 0.1,
        };
        for side in [-1.0, 1.0] {
            match number {
                0 => line(&[[0.25 * side, 0.0], [1.4 * side, 0.0]]),
                9 | -9 => {
                    line(&[[0.25 * side, 0.0], [0.5 * side, 0.0]]);
                    line(&[[0.0, 0.25 * side], [0.0, 0.5 * side]]);
                }
                1.. => line(&[[0.25 * side, 0.0], [side, 0.0], [side, end]]),
                // Below the plane a bar has a gap.
                ..0 => {
                    line(&[[0.25 * side, 0.0], [0.5 * side, 0.0]]);
                    line(&[[0.75 * side, 0.0], [side, 0.0], [side, end]]);
                }
            }
        }
        // The plane itself has no number, only a longer bar.
        if let Some(at) = self.place(middle).filter(|_| number != 0) {
            let text = format!("{:+}", 10 * number);
            sketch.write(text, at, Align::Middle, 0.8 * self.letter());
        }
    }
}
// ANCHOR_END: ladder

// ANCHOR: tape
/// The step from mark to mark on a tape.
const TICK: f64 = 2.0;

impl Glass {
    /// Marks for the angle to the right of ahead, along a line that is parallel to the
    /// plane and goes through the nose. C++: `HUD::DrawTiltedRibbon`.
    // DIVERGES: the original draws equal steps. But near the pole a step to the side is
    // small, and here the marks move together as the directions do.
    fn tape(&self, sketch: &mut Sketch, level: Level) {
        let [azimuth, pitch] = level.angles(self.nose);
        let step = self.depth() * TICK.to_radians().tan() * pitch.cos();
        let letter = 0.8 * self.letter();
        // Two numbers must not touch each other.
        if 5.0 * step < 4.0 * letter {
            return;
        }
        let ticks = 0.7 * self.reach() / step;
        let now = azimuth.to_degrees() / TICK;
        let first = (now - ticks).ceil() as i32;
        let last = (now + ticks).floor() as i32;
        let long = 0.0113 * self.size().x / self.depth();
        for tick in first..=last {
            let azimuth = (f64::from(tick) * TICK).to_radians();
            let middle = level.direction([azimuth, pitch]);
            let up = level.direction([azimuth, pitch + 90_f64.to_radians()]);
            let place = |y: f64| self.place(middle + long * y * up);
            let has_number = tick % 5 == 0;
            let half = if has_number { 1.0 } else { 0.5 };
            if let [Some(low), Some(high)] = [place(-half), place(half)] {
                sketch.line([low, high]);
            }
            if has_number && let Some(at) = place(2.0) {
                let degrees = (2 * tick).rem_euclid(360);
                sketch.write(degrees.to_string(), at, Align::Middle, letter);
            }
        }
    }

    // ANCHOR: compass
    /// The compass at the upper edge of the glass, with a mark for a base.
    /// C++: `HUD::DrawTopRibbon`.
    fn compass(&self, sketch: &mut Sketch, heading: f64, base: Option<f64>) {
        /// How far it reaches to each side, in degrees.
        const HALF: f64 = 30.0;
        let letter = 0.8 * self.letter();
        let top = DVec2::new(self.center().x, 4.5 * letter);
        // The width of a degree.
        let step = 0.72 * letter;
        let now = heading.to_degrees();
        let at = |x: f64, y: f64| top + DVec2::new(x, y * letter);
        sketch.line([
            at(-0.6 * letter, -0.6),
            at(0.0, 0.0),
            at(0.6 * letter, -0.6),
        ]);
        for degree in (now - HALF).ceil() as i32..=(now + HALF).floor() as i32 {
            let x = (f64::from(degree) - now) * step;
            let is_ten = degree % 10 == 0;
            let length = if is_ten { 1.2 } else { 0.6 };
            sketch.line([at(x, 0.0), at(x, length)]);
            if is_ten {
                let number = format!("{:03}", degree.rem_euclid(360));
                sketch.write(number, at(x, 2.2), Align::Middle, letter);
            }
        }
        if let Some(base) = base {
            // To the left it is negative.
            let away = (base.to_degrees() - now + 180.0).rem_euclid(360.0) - 180.0;
            let size = 0.6 * letter;
            if away.abs() <= HALF {
                // Below the number, a triangle points at the direction.
                let tip = at(away * step, 3.0);
                let side = DVec2::new(size, 1.5 * size);
                sketch.outline([tip, tip + side, tip + side * DVec2::new(-1.0, 1.0)]);
            } else {
                // At the end of the tape, an arrow says to which side one has to turn.
                let side = away.signum();
                let tip = at(side * ((HALF + 1.5) * step + 1.5 * size), 0.6);
                let back = tip - DVec2::X * side * 1.5 * size;
                sketch.outline([tip, back + DVec2::Y * size, back - DVec2::Y * size]);
            }
        }
    }
    // ANCHOR_END: compass
}
// ANCHOR_END: tape

// ANCHOR: orbit
/// The display in an orbit around a body with this name. C++: `HUD_Orbit::Display`.
pub fn orbit(glass: &Glass, motion: StateVector, center: &str) -> Sketch {
    let mut sketch = Sketch::new(glass.ink);
    glass.title(&mut sketch, "ORBIT", center);
    glass.mark_nose(&mut sketch);
    glass.show(&mut sketch, Side::Left, "OS", motion.velocity.length());
    glass.show(&mut sketch, Side::Right, "RAD", motion.position.length());

    let level = Level::of_orbit(motion);
    glass.ladder(&mut sketch, level);
    glass.tape(&mut sketch, level);

    let ahead = motion.velocity;
    let is_marked = glass.mark(&mut sketch, ahead, Marker::Ahead)
        || glass.mark(&mut sketch, -ahead, Marker::Behind);
    if !is_marked {
        glass.point_to(&mut sketch, ahead, "PG");
    }
    sketch
}
// ANCHOR_END: orbit

// ANCHOR: surface
/// What a ship does as seen from the ground below it. C++: `SurfParam`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverGround {
    /// The horizon.
    pub level: Level,
    /// The height above the mean radius of the body, in meters. C++: `alt0`.
    pub altitude: f64,
    /// The velocity over the ground, which turns with the body. C++: `groundvel_glob`.
    pub velocity: DVec3,
    /// The height above the ground below, in meters. C++: `alt`.
    pub height: f64,
    /// Whether there is enough air to measure a speed in it.
    pub has_air: bool,
    /// The direction to the base to which the pilot wants to fly: 0 is north, and π/2
    /// east.
    pub base: Option<f64>,
}

impl OverGround {
    /// For a ship with this place and velocity as seen from the center of a body.
    pub fn new(motion: StateVector, spin: &Spin, radius: f64, date: f64) -> Self {
        let body = spin.attitude_at(date);
        let place = body.inverse() * motion.position;
        Self {
            level: Level::of_horizon(place.into(), body),
            altitude: motion.position.length() - radius,
            velocity: motion.velocity - body * spin.velocity_of_ground(place),
            height: motion.position.length() - radius,
            has_air: false,
            base: None,
        }
    }

    /// The same with hills and air.
    pub fn near(self, around: &Surroundings) -> Self {
        Self {
            height: around.height(),
            has_air: around.pressure() > THINNEST,
            ..self
        }
    }
}

/// The display near the ground of a body with this name. C++: `HUD_Surface::Display`.
pub fn surface(glass: &Glass, ship: OverGround, center: &str) -> Sketch {
    let mut sketch = Sketch::new(glass.ink);
    glass.title(&mut sketch, "SRFCE", center);
    glass.mark_nose(&mut sketch);
    let speed = ship.velocity.length();
    let name = if ship.has_air { "TAS" } else { "GS" };
    glass.show(&mut sketch, Side::Left, name, speed);
    // Near the ground, a radar measures the height above it.
    if ship.height < 1e4 {
        glass.show(&mut sketch, Side::Right, "ALT R", ship.height);
    } else {
        glass.show(&mut sketch, Side::Right, "ALT", ship.altitude);
    }

    let [heading, _] = ship.level.angles(glass.nose);
    glass.compass(&mut sketch, heading, ship.base);
    glass.ladder(&mut sketch, ship.level);
    if speed > 1.0 {
        glass.mark(&mut sketch, ship.velocity, Marker::Ahead);
    }
    sketch
}

impl Glass {
    // ANCHOR: wheels
    /// Three squares around the mark of the nose say that the wheels are down.
    /// C++: `GearControl::clbkDrawHUD`.
    pub fn wheels(&self, sketch: &mut Sketch) {
        let Some(nose) = self.place(self.nose) else {
            return;
        };
        let side = self.marker() / 2.0;
        for corner in [[-0.5, -5.0], [-3.0, -2.0], [2.0, -2.0]] {
            let at = |x, y| nose + side * (DVec2::from(corner) + DVec2::new(x, y));
            sketch.outline([at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)]);
        }
    }
    // ANCHOR_END: wheels

    // ANCHOR: engines
    /// A flat cross where other engines push than those along the nose. On a shuttle
    /// without its tank, these are the engines for the orbit.
    /// C++: `Atlantis::clbkDrawHUD`.
    // DIVERGES: the original draws it 15 times as far below the middle as an angle of 1° is
    // there. In a picture on a plane, 15° are a little more.
    pub fn engines(&self, sketch: &mut Sketch, direction: DVec3) {
        let Some(place) = self.place(direction) else {
            return;
        };
        let degree = self.depth() * 1.0_f64.to_radians();
        for way in [DVec2::X * 2.0, DVec2::Y].map(|way| way * degree) {
            sketch.line([place - way, place + way]);
        }
    }
    // ANCHOR_END: engines

    /// Something about the ship, below the middle.
    // DIVERGES: the original writes it in the lower left corner. In the cockpit of the
    // shuttle, this corner of the glass is behind a box with switches.
    pub fn note(&self, sketch: &mut Sketch, text: &str) {
        let at = DVec2::new(self.center().x, 0.7 * self.size().y);
        sketch.write(text, at, Align::Middle, 0.8 * self.letter());
    }

    /// The mode and the name of the body, at the upper edge.
    fn title(&self, sketch: &mut Sketch, mode: &str, center: &str) {
        let letter = self.letter();
        let at = DVec2::new(self.center().x, 1.5 * letter);
        let text = format!("{mode} {}", center.to_uppercase());
        sketch.write(text, at, Align::Middle, letter);
    }
}
// ANCHOR_END: surface

// ANCHOR: docking
/// The ship to which the display shows the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target<'a> {
    /// Its name.
    pub name: &'a str,
    /// What leads to it, such as "IDS D-01 ISS".
    pub signal: &'a str,
    /// The way from the own ship to it, in meters.
    pub way: DVec3,
    /// The velocity of the own ship relative to it, in m/s.
    pub velocity: DVec3,
    /// The axes of its port, seen from the eye of the pilot, if the ship knows the port.
    pub port: Option<Frame>,
}

/// The display on the way to a port. The receiver, with its number, is the one that has
/// found the port. C++: `HUD_Docking::Display`.
pub fn docking(
    glass: &Glass,
    receiver: Option<(usize, Channel)>,
    target: Option<Target>,
) -> Sketch {
    let mut sketch = Sketch::new(glass.ink);
    glass.title(
        &mut sketch,
        "DOCK",
        target.map_or("", |target| target.signal),
    );
    if let Some((number, channel)) = receiver {
        let letter = 0.8 * glass.letter();
        let at = DVec2::new(glass.center().x, 3.6 * letter);
        let text = format!("NAV{number} {channel}MHz");
        sketch.write(text, at, Align::Middle, letter);
    }
    glass.mark_nose(&mut sketch);
    let Some(target) = target else {
        return sketch;
    };

    glass.mark_velocity(&mut sketch, target);
    if let Some(place) = glass.place(target.way) {
        let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        let radius = glass.marker();
        sketch.outline(corners.map(|corner| place + radius * DVec2::from(corner)));
        glass.label(&mut sketch, target.way, target.name, target.way.length());
    } else {
        glass.point_to(&mut sketch, target.way, target.name);
    }

    if let Some(port) = target.port {
        glass.gates(&mut sketch, port);
    }
    sketch
}

impl Glass {
    /// Where the ship flies, as seen from the target, and how fast.
    fn mark_velocity(&self, sketch: &mut Sketch, target: Target) {
        let velocity = target.velocity;
        let speed = velocity.length();
        // DIVERGES: a ship that stands still flies nowhere, and has no marker.
        if speed < 0.005 {
            return;
        }
        let ahead = format!("V[{}]", target.name);
        if self.mark(sketch, velocity, Marker::Ahead) {
            self.label(sketch, velocity, &ahead, speed);
        } else if self.mark(sketch, -velocity, Marker::Behind) {
            self.label(sketch, -velocity, &format!("-{ahead}"), speed);
        } else {
            self.point_to(sketch, velocity, &ahead);
        }
    }

    /// The name of a marker above it, and a number below it.
    fn label(&self, sketch: &mut Sketch, direction: DVec3, name: &str, value: f64) {
        let Some(place) = self.place(direction) else {
            return;
        };
        let letter = 0.8 * self.letter();
        let away = DVec2::Y * (self.marker() + letter);
        sketch.write(name, place - away, Align::Middle, letter);
        let number = Distance(value).to_string();
        sketch.write(number, place + away, Align::Middle, letter);
    }

    // ANCHOR: gates
    /// Ten gates in front of a port, through which the ship has to fly. A second line
    /// under the upper edge says where the top is. C++: `BoxCoord`.
    // DIVERGES: the original draws only those gates that are on the glass with all
    // corners.
    fn gates(&self, sketch: &mut Sketch, port: Frame) {
        /// The distance from gate to gate, in meters.
        const STEP: f64 = 50.0;
        let place = |[x, y]: [f64; 2], away: f64| {
            let corner = port.point_to_parent(DVec3::new(x, y, away));
            self.finder.direction(corner).map(DVec2::from)
        };
        for number in 1..=10 {
            let away = f64::from(number) * STEP;
            let corners = [[-7.0, 5.0], [7.0, 5.0], [7.0, -5.0], [-7.0, -5.0]];
            let top = [[-7.0, 4.0], [7.0, 4.0]];
            if let [Some(a), Some(b), Some(c), Some(d)] =
                corners.map(|at| place(at, away))
                && let [Some(left), Some(right)] = top.map(|at| place(at, away))
            {
                sketch.outline([a, b, c, d]);
                sketch.line([left, right]);
            }
        }
    }
    // ANCHOR_END: gates
}
// ANCHOR_END: docking

#[cfg(test)]
mod tests {
    use std::f64::consts::{FRAC_PI_2, PI};

    use super::*;
    use crate::camera::{Aperture, View};
    use crate::frames::turn;
    use crate::sketch::{Mark, Words};

    const SIZE: [f64; 2] = [1280.0, 720.0];

    /// A circular orbit around the ecliptic's pole: outward is x, and prograde is z.
    fn circle() -> StateVector {
        StateVector {
            position: DVec3::X * 6.771e6,
            velocity: DVec3::Z * 7_672.6,
        }
    }

    /// A glass in a ship that is turned out of the direction of flight by these angles in
    /// degrees: to the right, up, and with the right wing down.
    fn glass([right, up, bank]: [f64; 3]) -> Glass {
        let attitude = turn(DVec3::Y * -right.to_radians())
            * turn(DVec3::X * up.to_radians())
            * turn(DVec3::Z * bank.to_radians());
        Glass {
            finder: Viewfinder {
                view: View {
                    position: DVec3::ZERO,
                    attitude,
                },
                aperture: Aperture::new(25_f64.to_radians()),
                size: SIZE,
            },
            nose: attitude * DVec3::Z,
            ink: INKS[0],
        }
    }

    fn words(sketch: &Sketch) -> Vec<&Words> {
        let words = sketch.marks().filter_map(|(_, mark)| match mark {
            Mark::Words(words) => Some(words),
            Mark::Line(_) | Mark::Area(_) => None,
        });
        words.collect()
    }

    fn place_of(sketch: &Sketch, text: &str) -> Option<DVec2> {
        let words = words(sketch);
        words
            .iter()
            .find(|words| words.text == text)
            .map(|words| words.at)
    }

    // ANCHOR: test_prograde
    #[test]
    fn prograde_is_where_the_ship_flies() {
        // The nose is 7 degrees too far to the right and 6 degrees too high: so the
        // marker is on the left and low.
        let glass = glass([7.0, 6.0, 0.0]);
        let place = glass.place(circle().velocity).expect("it is in front");
        let depth = 360.0 / 25_f64.to_radians().tan();
        let seen = (place - DVec2::new(640.0, 360.0)) / depth;
        // Toward the marker from the nose, by the rule for right-angled triangles on a
        // ball.
        let away = 7_f64.to_radians().cos() * 6_f64.to_radians().cos();
        assert!((seen.length().atan() - away.acos()).abs() < 1e-12);
        assert!(seen.x < 0.0 && seen.y > 0.0, "{seen}");
    }
    // ANCHOR_END: test_prograde

    // ANCHOR: test_ladder
    #[test]
    fn the_ladder_counts_from_the_orbit() {
        let sketch = orbit(&glass([0.0, 6.0, 0.0]), circle(), "Earth");
        let depth = 360.0 / 25_f64.to_radians().tan();
        for (bar, degrees) in [("-10", -16.0_f64), ("+10", 4.0), ("+20", 14.0)] {
            let place = place_of(&sketch, bar).expect("it is on the glass");
            let height = 360.0 - depth * degrees.to_radians().tan();
            assert!((place - DVec2::new(640.0, height)).length() < 1e-9, "{bar}");
        }
        // The normal is up. Whoever looks there from the plane sees the ladder's end.
        let sketch = orbit(&glass([0.0, 88.0, 0.0]), circle(), "Earth");
        let bars = ["+70", "+80", "+90"].map(|bar| place_of(&sketch, bar).is_some());
        assert_eq!(bars, [true; 3]);
        assert_eq!(
            words(&sketch)
                .iter()
                .filter(|words| words.text == "+80")
                .count(),
            2
        );
    }
    // ANCHOR_END: test_ladder

    #[test]
    fn the_tape_counts_from_prograde_away_from_the_planet() {
        for (right, number) in [(90.0, "90"), (-90.0, "270"), (180.0, "180")] {
            let sketch = orbit(&glass([right, 0.0, 0.0]), circle(), "Earth");
            let place = place_of(&sketch, number).expect("it is above the nose");
            assert!((place.x - 640.0).abs() < 1e-9, "{number}");
        }
    }

    #[test]
    fn something_always_shows_the_way() {
        for right in (0..36).map(|step| 10.0 * f64::from(step)) {
            let sketch = orbit(&glass([right, 20.0, 30.0]), circle(), "Earth");
            // Within 20 degrees one of the crosses is certainly on the glass.
            let is_far = place_of(&sketch, "PG").is_some();
            let near = [0.0, 10.0, 170.0, 180.0, 190.0, 350.0].contains(&right);
            assert!(!(is_far && near), "{right}");
            let between = (50.0..=130.0).contains(&right);
            assert!(is_far || !between, "{right}");
        }
        // Not even exactly at a right angle is there a direction without a place.
        let behind = orbit(&glass([90.0, 0.0, 0.0]), circle(), "Earth");
        assert!(place_of(&behind, "PG").is_some_and(|at| at.x < 640.0));
    }

    #[test]
    fn a_ship_on_the_ground_does_not_move() {
        let spin = Spin {
            period: 86_164.1,
            offset: 0.3,
            epoch: 51_544.5,
            obliquity: 0.409,
            node: 0.0,
            node_date: 51_544.5,
            precession_period: 0.0,
            precession_obliquity: 0.0,
            precession_node: 0.0,
        };
        let date = 60_000.3;
        let radius = 6.371e6;
        let place = Place {
            longitude: 0.4,
            latitude: 0.8,
            radius: radius + 2.0,
        };
        let body = spin.attitude_at(date);
        let motion = StateVector {
            position: body * DVec3::from(place),
            velocity: body * spin.velocity_of_ground(place.into()),
        };
        let ship = OverGround::new(motion, &spin, radius, date);
        assert!(ship.velocity.length() < 1e-9);
        assert!((ship.altitude - 2.0).abs() < 1e-8);
        let up = ship.level.direction([0.0, FRAC_PI_2]);
        assert!(up.angle_between(motion.position) < 1e-7);
        // East is where the ground goes, and it is to the right of north.
        let east = ship.level.direction([FRAC_PI_2, 0.0]);
        assert!(east.angle_between(motion.velocity) < 1e-7);
    }

    // ANCHOR: test_gates
    #[test]
    fn the_gates_lead_straight_to_the_port() {
        // The port is 300 meters ahead and looks at the pilot. Its top is up.
        let glass = glass([0.0; 3]);
        let port = Frame {
            origin: glass.nose * 300.0,
            rotation: glass.finder.view.attitude * turn(DVec3::Y * PI),
        };
        let target = Target {
            name: "ISS",
            signal: "IDS D-01 ISS",
            way: port.origin,
            velocity: glass.nose,
            port: Some(port),
        };
        let gates = |port| {
            let target = Target { port, ..target };
            let sketch = docking(&glass, None, Some(target));
            let lines = sketch.marks().filter_map(|(_, mark)| match mark {
                Mark::Line(points) => Some(points.clone()),
                Mark::Area(_) | Mark::Words(_) => None,
            });
            lines.collect::<Vec<_>>()
        };
        // The gate at 300 meters is in the eye of the pilot, and the others are behind.
        let (without, with) = (gates(None), gates(Some(port)));
        let gates = &with[without.len()..];
        assert_eq!(gates.len(), 2 * 5);
        let depth = 360.0 / 25_f64.to_radians().tan();
        for (number, pair) in (1..).zip(gates.chunks(2)) {
            let away = 300.0 - 50.0 * f64::from(number);
            let [gate, top] = pair else {
                panic!("a gate has a second line");
            };
            let half = depth / away * DVec2::new(7.0, 5.0);
            for corner in gate {
                let place = *corner - DVec2::new(640.0, 360.0);
                assert!((place.abs() - half).length() < 1e-9, "{place} {half}");
            }
            // On the glass, y goes down.
            let height = 360.0 - depth / away * 4.0;
            assert!(top.iter().all(|end| (end.y - height).abs() < 1e-9));
        }
    }
    // ANCHOR_END: test_gates

    #[test]
    fn a_mode_has_the_name_of_the_scenarios() {
        for mode in [Mode::Orbit, Mode::Surface, Mode::Docking] {
            assert_eq!(mode.to_string().to_uppercase().parse(), Ok(mode));
        }
        assert_eq!("Teapot".parse::<Mode>(), Err(NoSuchMode));
    }
}
