//! Where a camera is that looks at a body, and which way it looks.
//!
//! Port of: Src/Orbiter/Camera.cpp, Src/Orbiter/Camera.h
//! Not ported: seats whose view is tilted; cameras that a plugin controls
//!
//! The axes of a camera are x to the right, y up and z forward. They are left-handed,
//! like all frames of the original.

use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::fmt;

use glam::{DQuat, DVec3};

use crate::config::{Config, Item, Mistake};
use crate::frames::{Place, turn};
use crate::scenario::Notes;

// ANCHOR: heading
/// The direction in which a camera looks, as two angles in a frame of reference.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heading {
    /// The angle from the z axis toward the negative x axis, in radians.
    pub azimuth: f64,
    /// The angle above the plane of x and z, in radians. Beyond a right angle the
    /// camera is upside down.
    pub elevation: f64,
}

impl Heading {
    /// The axes of the camera in the frame of reference.
    pub fn rotation(self) -> DQuat {
        turn(DVec3::Y * self.azimuth) * turn(DVec3::X * self.elevation)
    }

    /// The angles that belong to a direction.
    pub fn toward(direction: DVec3) -> Self {
        let DVec3 { x, y, z } = direction.normalize();
        Self {
            azimuth: (-x).atan2(z),
            elevation: y.clamp(-1.0, 1.0).asin(),
        }
    }

    /// The same direction, seen by a camera that stands on its head.
    fn upside_down(self) -> Self {
        Self {
            azimuth: self.azimuth + PI,
            elevation: PI - self.elevation,
        }
    }

    /// Both angles between -π and π.
    fn normalized(self) -> Self {
        let normal = |angle: f64| angle - (angle / TAU).round() * TAU;
        Self {
            azimuth: normal(self.azimuth),
            elevation: normal(self.elevation),
        }
    }
}
// ANCHOR_END: heading

// ANCHOR: view
/// A place and a direction to look in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// The place of the camera.
    pub position: DVec3,
    /// The axes of the camera: x to the right, y up, z forward.
    pub attitude: DQuat,
}

/// What the camera looks at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    /// The place of its center.
    pub position: DVec3,
    /// Its axes.
    pub attitude: DQuat,
    /// Its radius, in meters.
    pub radius: f64,
    /// Whether it is a planet or a moon. The camera is slower near its ground.
    pub ground: bool,
}
// ANCHOR_END: view

// ANCHOR: mode
// ANCHOR: modes
/// What a camera is tied to while it follows its target. C++: `ExtCamMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TrackMode {
    /// To the axes of the target. It seems to stand still, and the world turns around it.
    #[default]
    TargetRelative,
    /// To a direction among the stars, with the upright of the target.
    AbsoluteDirection,
    /// To the axes of the ecliptic.
    GlobalFrame,
    /// To the line to a second body, which is behind the target.
    TargetTo,
    /// To the line from a second body, which is behind the camera.
    TargetFrom,
}
// ANCHOR_END: modes

impl TrackMode {
    /// The three modes that need no second body, one after another.
    /// C++: `OAPI_LKEY_ToggleTrackMode`.
    pub fn next(self) -> Self {
        match self {
            Self::TargetRelative => Self::AbsoluteDirection,
            Self::AbsoluteDirection => Self::GlobalFrame,
            Self::GlobalFrame | Self::TargetTo | Self::TargetFrom => {
                Self::TargetRelative
            }
        }
    }

    /// Whether the angles are counted from the axes of the target.
    fn is_tied_to_target(self) -> bool {
        self != Self::GlobalFrame
    }
}
// ANCHOR_END: mode

// ANCHOR: tracker
/// A camera that follows its target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tracker {
    mode: TrackMode,
    /// The distance from the center of the target, in its radii. C++: `rdist`.
    pub distance: f64,
    /// The direction in the frame of the mode. C++: `ephi`, `etheta`.
    heading: Heading,
    /// The direction among the stars. A camera that has not taken a picture yet knows only
    /// its angles. C++: `gdir`.
    direction: Option<DVec3>,
    /// What was up in the last picture, among the stars.
    up: DVec3,
}

impl Default for Tracker {
    fn default() -> Self {
        Self::new(4.0, Heading::default())
    }
}

impl Tracker {
    /// A camera at a distance in radii of the target, tied to its axes.
    pub fn new(distance: f64, heading: Heading) -> Self {
        Self {
            mode: TrackMode::TargetRelative,
            distance,
            heading,
            direction: None,
            up: DVec3::ZERO,
        }
    }

    /// The same angles in another mode. Usually [`Self::set_mode`] is better, which
    /// keeps the direction instead.
    pub fn tied(self, mode: TrackMode) -> Self {
        Self { mode, ..self }
    }

    /// The mode.
    pub fn mode(&self) -> TrackMode {
        self.mode
    }

    /// Changes the mode. The camera looks in the same direction as before.
    /// C++: `Camera::SetTrackMode`.
    pub fn set_mode(&mut self, mode: TrackMode, target: &Target) {
        let direction = self.frame(target) * self.heading.rotation() * DVec3::Z;
        self.direction = Some(direction);
        let same_frame = mode.is_tied_to_target() == self.mode.is_tied_to_target();
        self.mode = mode;
        if !same_frame {
            let direction = self.frame(target).inverse() * direction;
            self.heading = Heading::toward(direction);
        }
    }

    /// The frame in which the angles are.
    fn frame(&self, target: &Target) -> DQuat {
        if self.mode.is_tied_to_target() {
            target.attitude
        } else {
            DQuat::IDENTITY
        }
    }

    // ANCHOR: following
    /// The view at this moment. `other` is the place of the second body for the modes
    /// that need one. C++: `Camera::Update`.
    pub fn follow(&mut self, target: &Target, other: Option<DVec3>) -> View {
        let to_other =
            other.and_then(|other| (other - target.position).try_normalize());
        let direction = match (self.mode, to_other) {
            (TrackMode::TargetTo, Some(direction)) => Some(direction),
            (TrackMode::TargetFrom, Some(direction)) => Some(-direction),
            (TrackMode::AbsoluteDirection, _) => self.direction,
            _ => None,
        };
        if let Some(direction) = direction {
            self.direction = Some(direction);
            let heading = Heading::toward(self.frame(target).inverse() * direction);
            // When the axis of the target turns over the line of sight, the picture
            // would jump from upright to upside down. The camera keeps the side that
            // was up.
            // DIVERGES: the original looks for a jump of the azimuth, which a turn of
            // the target by a right angle between two frames makes, too.
            let up = self.frame(target) * heading.rotation() * DVec3::Y;
            let turns_over = self.mode == TrackMode::AbsoluteDirection;
            self.heading = if turns_over && up.dot(self.up) < 0.0 {
                heading.upside_down().normalized()
            } else {
                heading
            };
        }
        let attitude = self.frame(target) * self.heading.rotation();
        self.direction.get_or_insert(attitude * DVec3::Z);
        self.up = attitude * DVec3::Y;
        View {
            position: target.position
                - attitude * DVec3::Z * self.distance * target.radius,
            attitude,
        }
    }
    // ANCHOR_END: following
}
// ANCHOR_END: tracker

// ANCHOR: move
impl Tracker {
    /// Moves the camera around its target by two angles. Near the ground of a planet it
    /// goes slower, so that the ground passes at the same pace.
    /// C++: `Camera::ShiftPhi`, `Camera::AddPhi`.
    pub fn turn(&mut self, azimuth: f64, elevation: f64, target: &Target) {
        let height = (self.distance - 1.0) / self.distance;
        let pace = if target.ground { height.max(1e-6) } else { 1.0 };
        self.heading.azimuth += 0.5 * pace * azimuth;
        self.heading.elevation += 0.5 * pace * elevation;
        self.heading = self.heading.normalized();
        let direction = self.frame(target) * self.heading.rotation() * DVec3::Z;
        self.direction = Some(direction);
    }

    /// Moves the camera away, or closer with a negative number. Again it goes slower
    /// near the target, and it never goes inside. C++: `Camera::ShiftDist`,
    /// `Camera::ChangeDist`.
    pub fn retreat(&mut self, shift: f64, target: &Target) {
        let height = (self.distance - 1.0) / self.distance;
        let shift = shift * height.max(1e-4).max(1.0 / target.radius);
        self.distance *= if shift > 0.0 {
            1.0 + shift
        } else {
            (1.0 / (1.0 - shift)).max(1.0 / self.distance)
        };
    }
}
// ANCHOR_END: move

// ANCHOR: observer
/// A camera that stands on a planet. C++: `Camera::GroundObserver`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundObserver {
    /// The longitude, in radians.
    pub longitude: f64,
    /// The latitude, in radians.
    pub latitude: f64,
    /// The height above the ground, in meters.
    pub altitude: f64,
    /// The direction, counted from the east toward the north. Without one the camera
    /// looks at its target.
    pub heading: Option<Heading>,
}

impl GroundObserver {
    // ANCHOR: standing
    /// The view from a place on `planet` to the target. The ground there is `elevation`
    /// meters above the mean radius. C++: `GroundObserver::GlobalPos`,
    /// `GroundObserver::SetDirection`.
    pub fn view(&self, planet: &Target, elevation: f64, target: DVec3) -> View {
        let place = Place {
            longitude: self.longitude,
            latitude: self.latitude,
            radius: planet.radius + elevation + self.altitude,
        };
        let position = planet.position + planet.attitude * DVec3::from(place);
        let ground = self.ground(planet.attitude);
        let heading = self
            .heading
            .unwrap_or_else(|| Heading::toward(ground.inverse() * (target - position)));
        View {
            position,
            attitude: ground * heading.rotation(),
        }
    }
    // ANCHOR_END: standing

    /// The axes from which the direction is counted, on a planet with this attitude. The
    /// original's observer has z to the east.
    fn ground(&self, planet: DQuat) -> DQuat {
        let place = Place {
            longitude: self.longitude,
            latitude: self.latitude,
            radius: 1.0,
        };
        planet * place.horizon().rotation * turn(-DVec3::Y * FRAC_PI_2)
    }

    /// The direction in which a camera with the attitude `view` looks from here.
    pub fn heading_of(&self, planet: DQuat, view: DQuat) -> Heading {
        Heading::toward(self.ground(planet).inverse() * view * DVec3::Z)
    }

    /// Walks to the right, forward and up, in meters, as seen in `view`. The ground is
    /// never closer than a meter. C++: `GroundObserver::MoveBy`.
    pub fn walk(
        &mut self,
        [right, forward, up]: [f64; 3],
        view: &View,
        planet: &Target,
    ) {
        let step = view.attitude * DVec3::new(right, 0.0, forward);
        let place = view.position + step - planet.position;
        let place = Place::from(planet.attitude.inverse() * place);
        self.longitude = place.longitude;
        self.latitude = place.latitude;
        self.altitude = (self.altitude + up).max(1.0);
    }

    /// Turns the head, unless the camera looks at its target.
    /// C++: `GroundObserver::TiltBy`.
    pub fn tilt(&mut self, azimuth: f64, elevation: f64) {
        if let Some(heading) = &mut self.heading {
            heading.azimuth += azimuth;
            heading.elevation += elevation;
        }
    }
}
// ANCHOR_END: observer

// ANCHOR: head
/// The head of a pilot in a seat.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Head {
    /// The direction in the axes of the ship. C++: `cphi`, `ctheta`.
    heading: Heading,
}

impl Head {
    /// How far a head can turn to the left and to the right, in radians.
    /// C++: `camdp_left`.
    const TURN: f64 = 0.8 * PI;
    /// How far it can look up and down.
    const NOD: f64 = 0.8 * FRAC_PI_2;

    /// Turns to the left and up, as far as a neck can. C++: `Camera::Rotate`.
    pub fn turn(&mut self, left: f64, up: f64) {
        let Heading { azimuth, elevation } = self.heading;
        self.heading = Heading {
            azimuth: (azimuth + left).clamp(-Self::TURN, Self::TURN),
            elevation: (elevation + up).clamp(-Self::NOD, Self::NOD),
        };
    }

    /// The view out of a ship, for a pilot whose eyes are at `seat` while they look
    /// ahead.
    /// C++: `Camera::SetCockpitDir`.
    pub fn view(&self, ship: &Target, seat: DVec3) -> View {
        /// The eyes, as seen from the joint of the neck, in meters.
        const EYES: DVec3 = DVec3::new(0.0, 0.1, 0.08);
        let turned = self.heading.rotation();
        let eyes = seat - EYES + turned * EYES;
        View {
            position: ship.position + ship.attitude * eyes,
            attitude: ship.attitude * turned,
        }
    }
}
// ANCHOR_END: head

// ANCHOR: lean
/// A way to lean in a seat, for instance to a window. C++: `Vessel::camfwd` and the others.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lean {
    /// How far the eyes move, in meters, in the axes of the ship.
    pub way: DVec3,
    /// Where they look then.
    pub heading: Heading,
}

/// Somebody in a seat who can turn the head and lean.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sitter {
    /// The head on its neck.
    pub head: Head,
    /// How far the eyes are from where they are at rest. C++: `Camera::rpos`.
    away: DVec3,
    /// Where they are going, and how fast in m/s. C++: `Camera::tgtp`.
    way: Option<(DVec3, f64)>,
    /// Where the head is turning by itself, and how fast in radians per second.
    /// C++: `CAMERA_RECENTER`.
    turn: Option<(Heading, f64)>,
}

impl Sitter {
    /// Begins to lean. The default brings the head back to where it was at first.
    /// C++: `Vessel::LeanCamera`.
    pub fn lean(&mut self, lean: Lean) {
        self.way = Some((lean.way, 0.0));
        self.look(lean.heading);
    }

    /// Begins to look somewhere else. C++: `Camera::ResetCockpitDir`.
    pub fn look(&mut self, heading: Heading) {
        self.turn = Some((heading, 0.0));
    }

    /// Turns the head by hand. Then it no longer turns by itself.
    pub fn turn(&mut self, left: f64, up: f64) {
        if (left, up) != (0.0, 0.0) {
            self.turn = None;
            self.head.turn(left, up);
        }
    }

    // ANCHOR: advance
    /// So many seconds pass: whoever is leaning gets on, faster at first and slower at the
    /// end. C++: `Camera::Update`.
    pub fn advance(&mut self, seconds: f64) {
        /// The largest speed and acceleration of the eyes, in meters.
        const PACE: [f64; 2] = [2.0, 1.5];
        /// Those of a turn, in radians.
        const SPIN: [f64; 2] = [2.0, 8.0];
        self.way = self.way.and_then(|(goal, speed)| {
            let rest = goal - self.away;
            let length = rest.length();
            let brake = (0.5 * PACE[1] * length).sqrt();
            let speed = (speed + PACE[1] * seconds).min(PACE[0]).min(brake);
            let is_there = length < 1e-4 || speed * seconds >= length;
            self.away = if is_there {
                goal
            } else {
                self.away + rest * (speed * seconds / length)
            };
            (!is_there).then_some((goal, speed))
        });
        self.turn = self.turn.and_then(|(goal, speed)| {
            let now = self.head.heading;
            let rest = [goal.azimuth - now.azimuth, goal.elevation - now.elevation];
            let length = rest[0].abs().max(rest[1].abs());
            let brake = 2.0 * SPIN[1] / SPIN[0] * length;
            let speed = (speed + SPIN[1] * seconds).min(SPIN[0]).min(brake);
            let is_there = length < 1e-3 || speed * seconds >= length;
            self.head.heading = if is_there {
                goal
            } else {
                let part = speed * seconds / length;
                Heading {
                    azimuth: now.azimuth + part * rest[0],
                    elevation: now.elevation + part * rest[1],
                }
            };
            (!is_there).then_some((goal, speed))
        });
    }
    // ANCHOR_END: advance

    /// The view out of a ship. While somebody does not lean and does not turn the head, the
    /// eyes are at `seat` and look `ahead`.
    pub fn view(&self, ship: &Target, seat: DVec3, ahead: Heading) -> View {
        let ahead = ahead.rotation();
        let turned = Target {
            attitude: ship.attitude * ahead,
            ..*ship
        };
        self.head
            .view(&turned, ahead.inverse() * (seat + self.away))
    }
}
// ANCHOR_END: lean

// ANCHOR: journey
/// How long the camera needs to a new target, in seconds. C++: `dragT`.
pub const JOURNEY: f64 = 3.0;

/// One end of a journey.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    /// What the camera sees there.
    pub view: View,
    /// How far away the body is that it looks at.
    pub scale: f64,
}

/// What the camera sees on the way from one body to another, after the part `time` of the
/// journey, from 0 to 1.
// DIVERGES: the original moves the camera in meters and turns it at once. Between ships
// that looks the same. Between planets the camera would arrive within one frame.
pub fn journey(from: &Stop, to: &Stop, time: f64) -> View {
    let time = time.clamp(0.0, 1.0);
    let smooth = time * time * (3.0 - 2.0 * time);
    let way = to.view.position - from.view.position;
    let length = way.length();
    // The distances from both bodies, and how one changes into the other: evenly in their
    // ratio, and not in meters.
    let [first, last] = [
        from.scale / (length + to.scale),
        (length + from.scale) / to.scale,
    ];
    let ratio = first * (last / first).powf(smooth);
    let done = (ratio * (length + to.scale) - from.scale) / (1.0 + ratio);
    let part = if length > 0.0 { done / length } else { 1.0 };
    View {
        position: from.view.position + way * part,
        attitude: from.view.attitude.slerp(to.view.attitude, smooth),
    }
}
// ANCHOR_END: journey

// ANCHOR: field
/// Half the angle from the lower to the upper edge of the picture, in radians.
/// C++: `Camera::Aperture`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aperture(f64);

impl Default for Aperture {
    fn default() -> Self {
        Self(25_f64.to_radians())
    }
}

impl Aperture {
    /// Half of a field of view. The original allows 10 to 90 degrees.
    /// C++: `Camera::SetAperture`.
    pub fn new(half_angle: f64) -> Self {
        Self(half_angle.clamp(5_f64.to_radians(), 45_f64.to_radians()))
    }

    /// The angle.
    pub fn half_angle(self) -> f64 {
        self.0
    }

    /// The next full step of ten degrees of the field of view.
    /// C++: `OAPI_LKEY_StepIncFOV`.
    pub fn step(self, wider: bool) -> Self {
        let fives = self.0.to_degrees() / 5.0;
        let next = if wider {
            (fives + 1e-6).ceil()
        } else {
            (fives - 1e-6).floor()
        };
        Self::new((next * 5.0).to_radians())
    }

    /// How many pixels a small thing covers, whose size and distance are given, in a
    /// picture with this height. C++: `Camera::Apprad`.
    pub fn pixels(self, size: f64, distance: f64, height: f64) -> f64 {
        size / distance * height / (2.0 * self.0.tan())
    }
}
// ANCHOR_END: field

// ANCHOR: picture
/// The picture that a camera makes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewfinder {
    /// From where and in which direction.
    pub view: View,
    /// How much of the world.
    pub aperture: Aperture,
    /// Its width and height, in pixels.
    pub size: [f64; 2],
}

impl Viewfinder {
    /// Where a point is in the picture, in pixels from the upper left corner, or `None`
    /// if it is behind the camera. C++: `Camera::Direction2Viewport`.
    pub fn point(&self, point: DVec3) -> Option<[f64; 2]> {
        self.direction(point - self.view.position)
    }

    /// The same for something infinitely far away.
    pub fn direction(&self, direction: DVec3) -> Option<[f64; 2]> {
        let DVec3 { x, y, z } = self.view.attitude.inverse() * direction;
        let [width, height] = self.size;
        let scale = height / (2.0 * self.aperture.half_angle().tan());
        (z > 0.0).then_some([width / 2.0 + x / z * scale, height / 2.0 - y / z * scale])
    }

    /// The direction that is seen at a place in the picture.
    pub fn through(&self, [x, y]: [f64; 2]) -> DVec3 {
        let [width, height] = self.size;
        let scale = height / (2.0 * self.aperture.half_angle().tan());
        let seen = DVec3::new(x - width / 2.0, height / 2.0 - y, scale);
        self.view.attitude * seen.normalize()
    }
}
// ANCHOR_END: picture

// ANCHOR: setting
/// The block `CAMERA` of a scenario.
#[derive(Clone, Debug, PartialEq)]
pub struct Setting {
    /// The name of the target.
    pub target: Option<String>,
    /// Whether the camera is outside.
    pub external: bool,
    /// The distance in radii and the direction.
    pub tracker: Tracker,
    /// The mode, with the name of the second body.
    pub mode: Tied,
    /// Half the field of view.
    pub aperture: Aperture,
}

/// To what the camera of a scenario is tied.
#[derive(Clone, Debug, PartialEq)]
pub enum Tied {
    /// It follows its target. Two modes have a second body.
    Track(TrackMode, Option<String>),
    /// It stands on the body with this name.
    Ground(String, GroundObserver),
}

impl Setting {
    /// Reads the block, if there is one. C++: `Camera::Read`.
    pub fn read(config: &Config) -> Result<Option<Self>, Mistake> {
        let Some(lines) = config.list("CAMERA") else {
            return Ok(None);
        };
        let mut setting = Self {
            target: None,
            external: false,
            tracker: Tracker::default(),
            mode: Tied::Track(TrackMode::TargetRelative, None),
            aperture: Aperture::default(),
        };
        for line in lines {
            let entry = line.entry();
            let degrees = |[azimuth, elevation]: [f64; 2]| Heading {
                azimuth: azimuth.to_radians(),
                elevation: elevation.to_radians(),
            };
            if entry.is("TARGET") {
                setting.target = Some(entry.value.to_owned());
            } else if entry.is("MODE") {
                setting.external = entry.entry().is("Extern");
            } else if entry.is("POS") {
                let [distance, azimuth, elevation] = entry.numbers()?;
                setting.tracker = Tracker::new(distance, degrees([azimuth, elevation]));
            } else if entry.is("FOV") {
                setting.aperture = Aperture::new(entry.number()?.to_radians() / 2.0);
            } else if entry.is("TRACKMODE") {
                setting.mode = Tied::new(entry.entry());
            } else if let Tied::Ground(_, observer) = &mut setting.mode {
                if entry.is("GROUNDLOCATION") {
                    let [longitude, latitude, altitude] = entry.numbers()?;
                    observer.longitude = longitude.to_radians();
                    observer.latitude = latitude.to_radians();
                    observer.altitude = altitude;
                } else if entry.is("GROUNDDIRECTION") {
                    observer.heading = Some(degrees(entry.numbers()?));
                }
            }
        }
        Ok(Some(setting))
    }

    /// Writes the block, and leaves other lines in it as they are. C++: `Camera::Write`.
    pub fn write(&self, notes: &mut Notes) {
        /// Longer numbers say nothing about a camera.
        struct Rounded<const N: usize>([f64; N]);

        impl<const N: usize> fmt::Display for Rounded<N> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.iter().enumerate().try_for_each(|(index, number)| {
                    let gap = if index == 0 { "" } else { " " };
                    // Without a sign in front of zero.
                    let number = (number * 1e6).round() / 1e6 + 0.0;
                    write!(f, "{gap}{number}")
                })
            }
        }
        let degrees = |heading: Heading| {
            [heading.azimuth, heading.elevation].map(f64::to_degrees)
        };
        notes.put("TARGET", self.target.as_ref());
        let mode = if self.external { "Extern" } else { "Cockpit" };
        notes.set("MODE", mode);
        let outside = self.external.then_some(&self.mode);
        let position = outside.map(|_| {
            let [azimuth, elevation] = degrees(self.tracker.heading);
            Rounded([self.tracker.distance, azimuth, elevation])
        });
        notes.put("POS", position);
        notes.put("TRACKMODE", outside);
        let observer = outside.and_then(|mode| match mode {
            Tied::Ground(_, observer) => Some(observer),
            Tied::Track(..) => None,
        });
        let location = observer.map(|observer| {
            let place = [observer.longitude, observer.latitude].map(f64::to_degrees);
            Rounded([place[0], place[1], observer.altitude])
        });
        notes.put("GROUNDLOCATION", location);
        let heading = observer.and_then(|observer| observer.heading);
        notes.put("GROUNDDIRECTION", heading.map(|it| Rounded(degrees(it))));
        let field = 2.0 * self.aperture.half_angle().to_degrees();
        notes.set("FOV", Rounded([field]));
    }
}

/// As a scenario writes it, after `TRACKMODE`.
impl fmt::Display for Tied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (mode, name) = match self {
            Self::Track(mode, name) => {
                let mode = match mode {
                    TrackMode::TargetRelative => "TargetRelative",
                    TrackMode::AbsoluteDirection => "AbsoluteDirection",
                    TrackMode::GlobalFrame => "GlobalFrame",
                    TrackMode::TargetTo => "TargetTo",
                    TrackMode::TargetFrom => "TargetFrom",
                };
                (mode, name.as_ref())
            }
            Self::Ground(name, _) => ("Ground", Some(name)),
        };
        f.write_str(mode)?;
        name.map_or(Ok(()), |name| write!(f, " {name}"))
    }
}

impl Tied {
    /// `TargetTo Moon`, `Ground Earth` and the others.
    fn new(mode: Item) -> Self {
        let name = Some(mode.value.to_owned()).filter(|name| !name.is_empty());
        match name {
            Some(name) if mode.is("TargetTo") => {
                Self::Track(TrackMode::TargetTo, Some(name))
            }
            Some(name) if mode.is("TargetFrom") => {
                Self::Track(TrackMode::TargetFrom, Some(name))
            }
            Some(name) if mode.is("Ground") => Self::Ground(
                name,
                GroundObserver {
                    longitude: 0.0,
                    latitude: 0.0,
                    altitude: 0.0,
                    heading: None,
                },
            ),
            _ if mode.is("AbsoluteDirection") => {
                Self::Track(TrackMode::AbsoluteDirection, None)
            }
            _ if mode.is("GlobalFrame") => Self::Track(TrackMode::GlobalFrame, None),
            _ => Self::Track(TrackMode::TargetRelative, None),
        }
    }
}
// ANCHOR_END: setting

// ANCHOR: preset
/// A view that somebody wants to have again. In a scenario it is one line, such as
/// `Track:GL-01:50.00:RELATIVE 25.710 0.648 -0.166`. C++: `CameraMode`.
#[derive(Clone, Debug, PartialEq)]
pub struct Preset(pub Setting);

impl Preset {
    /// The list in the block `CAMERA` of a scenario. C++: `Camera::Read`.
    pub fn all(config: &Config) -> Vec<Self> {
        let lines = config.list("PRESET").unwrap_or_default();
        lines
            .iter()
            .filter_map(|line| Self::read(line.text))
            .collect()
    }

    /// Reads a line, if it means something. C++: `CameraMode::Create`.
    pub fn read(line: &str) -> Option<Self> {
        let mut parts = line.splitn(4, ':').map(str::trim);
        let kind = parts.next()?;
        let target = parts.next().filter(|name| !name.is_empty())?;
        let field: f64 = parts.next()?.parse().ok()?;
        let is_track = kind.eq_ignore_ascii_case("Track");
        let is_ground = kind.eq_ignore_ascii_case("Ground");
        let (tracker, mode) = match parts.next() {
            Some(words) if is_track => {
                let mut words = words.splitn(5, ' ');
                let mode = words.next()?;
                let [distance, azimuth, elevation] = numbers(&mut words)?;
                let other = words.next().map(ToOwned::to_owned);
                let (_, mode) = MODES
                    .into_iter()
                    .find(|(name, _)| name.eq_ignore_ascii_case(mode))?;
                let heading = Heading { azimuth, elevation };
                (Tracker::new(distance, heading), Tied::Track(mode, other))
            }
            Some(words) if is_ground => {
                let mut words = words.split_whitespace();
                let planet = words.next()?.to_owned();
                let [longitude, latitude, altitude] = numbers(&mut words)?;
                let heading = numbers(&mut words)
                    .map(|[azimuth, elevation]| Heading { azimuth, elevation });
                let observer = GroundObserver {
                    longitude: longitude.to_radians(),
                    latitude: latitude.to_radians(),
                    altitude,
                    heading,
                };
                (Tracker::default(), Tied::Ground(planet, observer))
            }
            _ => {
                let tracker = Tracker::default();
                (tracker, Tied::Track(tracker.mode(), None))
            }
        };
        Some(Self(Setting {
            target: Some(target.to_owned()),
            external: is_track || is_ground,
            tracker,
            mode,
            aperture: Aperture::new(field.to_radians() / 2.0),
        }))
    }
}

/// The next words as numbers, if they all are some.
fn numbers<'a, const N: usize>(
    words: &mut impl Iterator<Item = &'a str>,
) -> Option<[f64; N]> {
    let numbers = words.take(N).map(|word| word.parse().ok());
    numbers.collect::<Option<Vec<_>>>()?.try_into().ok()
}

/// The names of the modes in a list of presets. C++: `CameraMode_Track::Store`.
const MODES: [(&str, TrackMode); 5] = [
    ("RELATIVE", TrackMode::TargetRelative),
    ("ABSDIR", TrackMode::AbsoluteDirection),
    ("GLOBAL", TrackMode::GlobalFrame),
    ("TARGETTOREF", TrackMode::TargetTo),
    ("TARGETFROMREF", TrackMode::TargetFrom),
];

/// The line in a scenario. C++: `CameraMode::Store`.
impl fmt::Display for Preset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(setting) = self;
        let kind = match setting.mode {
            _ if !setting.external => "Cockpit",
            Tied::Track(..) => "Track",
            Tied::Ground(..) => "Ground",
        };
        let target = setting.target.as_deref().unwrap_or("-");
        let field = 2.0 * setting.aperture.half_angle().to_degrees();
        write!(f, "{kind}:{target}:{field:.2}")?;
        match &setting.mode {
            _ if !setting.external => Ok(()),
            Tied::Track(mode, other) => {
                let Heading { azimuth, elevation } = setting.tracker.heading;
                let name = MODES.iter().find(|(_, other)| other == mode);
                let name = name.map_or("RELATIVE", |(name, _)| name);
                let distance = setting.tracker.distance;
                write!(f, ":{name} {distance:.3} {azimuth:.3} {elevation:.3}")?;
                other.iter().try_for_each(|other| write!(f, " {other}"))
            }
            Tied::Ground(planet, observer) => {
                let place = [observer.longitude, observer.latitude];
                let [longitude, latitude] = place.map(f64::to_degrees);
                write!(f, ":{planet} {longitude:.5} {latitude:.5}")?;
                write!(f, " {:.2}", observer.altitude)?;
                observer.heading.iter().try_for_each(|heading| {
                    write!(f, " {:.2} {:.2}", heading.azimuth, heading.elevation)
                })
            }
        }
    }
}
// ANCHOR_END: preset

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use orbiter_golden::{assert_close, assert_near};

    use super::*;

    const RADIUS: f64 = 6.371e6;

    /// A planet that has turned by an angle around its axis.
    fn planet(angle: f64) -> Target {
        Target {
            position: DVec3::new(1.5e11, 2e6, -3e10),
            attitude: turn(DVec3::Y * angle),
            radius: RADIUS,
            ground: true,
        }
    }

    fn heading(azimuth: f64, elevation: f64) -> Heading {
        Heading {
            azimuth: azimuth.to_radians(),
            elevation: elevation.to_radians(),
        }
    }

    /// What the camera sees: the direction to a place, in its own axes.
    fn seen(view: &View, place: DVec3) -> DVec3 {
        view.attitude.inverse() * (place - view.position)
    }

    #[test]
    fn the_axes_are_those_of_the_original() {
        let Heading { azimuth, elevation } = heading(35.0, -20.0);
        let (sin_ph, cos_ph) = azimuth.sin_cos();
        let (sin_th, cos_th) = elevation.sin_cos();
        // The columns of `rrot` in `Camera::SetRelPos`.
        let columns = [
            [cos_ph, 0.0, sin_ph],
            [sin_ph * sin_th, cos_th, -cos_ph * sin_th],
            [-sin_ph * cos_th, sin_th, cos_ph * cos_th],
        ];
        let rotation = Heading { azimuth, elevation }.rotation();
        for (axis, column) in DVec3::AXES.into_iter().zip(columns) {
            assert_near(rotation * axis, column, 1e-15);
        }
        let back = Heading::toward(rotation * DVec3::Z);
        assert_close(back.azimuth, azimuth, 1e-14);
        assert_close(back.elevation, elevation, 1e-14);
    }

    #[test]
    fn a_preset_is_one_line() {
        // From scenarios of the original.
        let text = "\
BEGIN_CAMERA
  TARGET GL-01
  BEGIN_PRESET
    Track:GL-01:20.00:TARGETTOREF 17.128 -0.063 0.122 Phobos
    Track:Sun:10.00:GLOBAL 70.700 -2.422 -0.022
    Ground:GL-01:50.00:Earth -83.13764 33.97411 642700.13 -1.94 -1.07
    Ground:STS-101:40.00:Earth -80.62339 28.61960 110.00
    Cockpit:STS-101:40.00
  END_PRESET
END_CAMERA";
        let presets = Preset::all(&Config::parse(text));
        let lines: Vec<_> = presets.iter().map(ToString::to_string).collect();
        let inside = text.lines().skip(3).take(5).map(str::trim);
        assert_eq!(lines, inside.collect::<Vec<_>>());
        let Preset(first) = &presets[0];
        assert_eq!(first.tracker.distance, 17.128);
        assert!((first.aperture.half_angle().to_degrees() - 10.0).abs() < 1e-12);
        assert!(!presets[4].0.external);
        for nonsense in ["Track:GL-01:50.00:SIDEWAYS 1 2 3", "Ground:GL-01:50:Earth"] {
            assert_eq!(Preset::read(nonsense), None);
        }
    }

    // ANCHOR: test_center
    #[test]
    fn the_target_is_always_in_the_middle() {
        let other = Some(DVec3::new(0.0, 1e9, 0.0));
        let mut tracker = Tracker::new(5.0, heading(130.0, 40.0));
        for mode in [
            TrackMode::TargetRelative,
            TrackMode::AbsoluteDirection,
            TrackMode::GlobalFrame,
            TrackMode::TargetTo,
            TrackMode::TargetFrom,
        ] {
            tracker.set_mode(mode, &planet(1.0));
            for angle in [1.0, 2.0, 4.0] {
                let target = planet(angle);
                let view = tracker.follow(&target, other);
                // Positions near a planet are exact to some hundredths of a millimeter.
                let center = seen(&view, target.position);
                assert_near(center, [0.0, 0.0, 5.0 * RADIUS], 1e-3);
            }
        }
    }
    // ANCHOR_END: test_center

    #[test]
    fn every_mode_keeps_something_else() {
        let start = heading(130.0, 40.0);
        let view = |mode, angle| {
            let mut tracker = Tracker::new(5.0, start);
            tracker.set_mode(mode, &planet(0.0));
            tracker.follow(&planet(0.0), None);
            tracker.follow(&planet(angle), None)
        };
        // The place on the ground in the middle of the picture, and the stars behind.
        let ground = |view: &View, angle| {
            planet(angle).attitude.inverse() * view.attitude * DVec3::Z
        };
        let stars = |view: &View| view.attitude * DVec3::Z;
        let before = view(TrackMode::TargetRelative, 0.0);
        let relative = view(TrackMode::TargetRelative, 1.2);
        assert_near(ground(&relative, 1.2), ground(&before, 0.0).into(), 1e-14);
        assert!(stars(&relative).distance(stars(&before)) > 0.5);
        for mode in [TrackMode::AbsoluteDirection, TrackMode::GlobalFrame] {
            let absolute = view(mode, 1.2);
            assert_near(stars(&absolute), stars(&before).into(), 1e-14);
        }
    }

    #[test]
    fn a_second_body_is_behind_the_target_or_behind_the_camera() {
        let target = planet(0.0);
        let sun = DVec3::ZERO;
        let mut tracker = Tracker::default();
        tracker.set_mode(TrackMode::TargetTo, &target);
        assert!(seen(&tracker.follow(&target, Some(sun)), sun).z > 1.5e11);
        tracker.set_mode(TrackMode::TargetFrom, &target);
        assert!(seen(&tracker.follow(&target, Some(sun)), sun).z < -1.5e11);
    }

    #[test]
    fn a_rolling_target_does_not_turn_the_picture_over() {
        // The target turns around its x axis, and its y axis passes the line of sight.
        let mut tracker = Tracker::new(3.0, Heading::default());
        let target = |degrees: f64| Target {
            attitude: turn(DVec3::X * degrees.to_radians()),
            ..planet(0.0)
        };
        tracker.set_mode(TrackMode::AbsoluteDirection, &target(0.0));
        let mut last = tracker.follow(&target(0.0), None).attitude;
        for degrees in 1..=720 {
            let view = tracker.follow(&target(f64::from(degrees)), None);
            assert_near(view.attitude * DVec3::Z, [0.0, 0.0, 1.0], 1e-14);
            assert!(view.attitude.angle_between(last).to_degrees() < 1.01);
            last = view.attitude;
        }
    }

    #[test]
    fn a_jump_in_time_does_not_turn_the_picture_over() {
        for step in [90.0, 120.0, 180.0, 270.0] {
            let mut tracker = Tracker::new(3.0, Heading::default());
            tracker.set_mode(TrackMode::AbsoluteDirection, &planet(0.0));
            let before = tracker.follow(&planet(0.0), None);
            let after = tracker.follow(&planet(f64::to_radians(step)), None);
            assert!(
                before.attitude.angle_between(after.attitude) < 1e-7,
                "{step}"
            );
        }
    }

    #[test]
    fn the_camera_is_slow_near_the_ground_and_stays_outside() {
        let target = planet(0.0);
        let turned = |distance| {
            let mut tracker = Tracker::new(distance, Heading::default());
            tracker.turn(0.1, 0.0, &target);
            tracker.heading.azimuth
        };
        assert_close(turned(2.0), 0.025, 1e-14);
        assert_close(turned(1.01) / turned(2.0), 2.0 * 0.01 / 1.01, 1e-12);

        let mut tracker = Tracker::new(4.0, Heading::default());
        for _ in 0..10_000 {
            tracker.retreat(-1.0, &target);
        }
        assert!((1.0..1.01).contains(&tracker.distance));
    }

    #[test]
    fn an_observer_stands_upright_and_looks_at_the_target() {
        let earth = planet(0.7);
        let observer = GroundObserver {
            longitude: -1.4,
            latitude: 0.5,
            altitude: 2.0,
            heading: None,
        };
        let up = |view: &View| (view.position - earth.position).normalize();
        let ship = earth.position + DVec3::new(-3e6, 7e6, 5e6);
        let locked = observer.view(&earth, 0.0, ship);
        let direction = seen(&locked, ship).normalize();
        assert_near(direction, [0.0, 0.0, 1.0], 1e-12);
        assert!((locked.attitude * DVec3::X).dot(up(&locked)).abs() < 1e-9);

        let looking = |azimuth, elevation| {
            let heading = Some(heading(azimuth, elevation));
            let view = GroundObserver {
                heading,
                ..observer
            }
            .view(&earth, 0.0, ship);
            earth.attitude.inverse() * view.attitude * DVec3::Z
        };
        let place = Place {
            longitude: observer.longitude,
            latitude: observer.latitude,
            radius: 1.0,
        };
        let horizon = place.horizon();
        assert_near(
            looking(0.0, 0.0),
            (horizon.rotation * DVec3::X).into(),
            1e-12,
        );
        assert_near(
            looking(90.0, 0.0),
            (horizon.rotation * DVec3::Z).into(),
            1e-12,
        );
        assert_near(looking(0.0, 90.0), DVec3::from(place).into(), 1e-12);
        // Whoever stops looking at the target still sees it.
        let free = GroundObserver {
            heading: Some(observer.heading_of(earth.attitude, locked.attitude)),
            ..observer
        };
        let view = free.view(&earth, 0.0, ship);
        assert!(view.attitude.angle_between(locked.attitude) < 1e-7);
    }

    #[test]
    fn an_observer_can_walk() {
        let earth = planet(0.7);
        let mut observer = GroundObserver {
            longitude: 0.3,
            latitude: 0.0,
            altitude: 2.0,
            heading: Some(Heading::default()),
        };
        // To the east, along the equator.
        let view = observer.view(&earth, 0.0, DVec3::ZERO);
        observer.walk([0.0, 1000.0, -5.0], &view, &earth);
        let walked = (observer.longitude - 0.3) * (RADIUS + 2.0);
        assert!((walked - 1000.0).abs() < 1e-3);
        assert!(observer.latitude.abs() < 1e-9);
        assert_eq!(observer.altitude, 1.0);
        // The north is to the left.
        let view = observer.view(&earth, 0.0, DVec3::ZERO);
        observer.walk([-1000.0, 0.0, 0.0], &view, &earth);
        assert!((observer.latitude * RADIUS - 1000.0).abs() < 1.0);
    }

    // ANCHOR: test_journey
    #[test]
    fn a_journey_leaves_slowly_and_arrives_slowly() {
        let stop = |x, scale| Stop {
            view: View {
                position: DVec3::X * x,
                attitude: DQuat::IDENTITY,
            },
            scale,
        };
        // From the Moon to Saturn.
        let [from, to] = [stop(0.0, 7e6), stop(1.4e12, 2.4e8)];
        let at = |time| journey(&from, &to, time).position.x;
        assert!(at(0.0).abs() < 1e-6);
        assert!((at(1.0) - 1.4e12).abs() < 0.01);
        // After a tenth of the time the Moon is still large, and one before the end so is
        // Saturn.
        assert!(at(0.1) < 5.0 * from.scale);
        assert!(1.4e12 - at(0.9) < 5.0 * to.scale);
        // Over a short way it is the original's curve.
        let to = stop(1.0, 7e6);
        for time in [0.25, 0.5, 0.8] {
            let smooth = time * time * (3.0 - 2.0 * time);
            assert!((journey(&from, &to, time).position.x - smooth).abs() < 1e-7);
        }
    }
    // ANCHOR_END: test_journey

    #[test]
    fn the_field_of_view_has_steps_and_limits() {
        let degrees = |aperture: Aperture| 2.0 * aperture.half_angle().to_degrees();
        let start = Aperture::default();
        assert_close(degrees(start), 50.0, 1e-14);
        assert_close(degrees(start.step(true)), 60.0, 1e-14);
        assert_close(degrees(start.step(false).step(false)), 30.0, 1e-14);
        let odd = Aperture::new(21_f64.to_radians());
        assert_close(degrees(odd.step(false)), 40.0, 1e-14);
        assert_close(degrees(Aperture::new(2.0)), 90.0, 1e-14);
        // The picture is as high as its field of view.
        let height = 2.0 * 25_f64.to_radians().tan();
        assert_close(start.pixels(height, 1.0, 1080.0), 1080.0, 1e-14);
    }

    #[test]
    fn the_picture_has_its_origin_in_the_upper_left_corner() {
        let finder = Viewfinder {
            view: View {
                position: DVec3::new(1e12, 0.0, 0.0),
                attitude: DQuat::IDENTITY,
            },
            aperture: Aperture::new(45_f64.to_radians()),
            size: [1600.0, 900.0],
        };
        let seen = |x, y, z| finder.point(finder.view.position + DVec3::new(x, y, z));
        assert_eq!(seen(0.0, 0.0, 5.0), Some([800.0, 450.0]));
        // With 90 degrees from the lower to the upper edge, this is the edge.
        let [x, y] = seen(0.0, 7.0, 7.0).expect("in front of the camera");
        assert_close(x, 800.0, 1e-12);
        assert!(y.abs() < 1e-9);
        let [x, _] = seen(7.0, 0.0, 7.0).expect("in front of the camera");
        assert_close(x, 1250.0, 1e-12);
        assert_eq!(seen(0.0, 0.0, -1.0), None);
    }

    #[test]
    fn a_scenario_says_where_the_camera_is() {
        let read = |text: &str| Setting::read(&Config::parse(text)).expect("a block");
        assert_eq!(read("BEGIN_SHIPS\nEND_SHIPS\n"), None);
        let setting = read(
            "BEGIN_CAMERA\n  TARGET GL-01\n  MODE Extern\n  POS 2.5 90 -45\n  \
             TRACKMODE TargetFrom Sun\n  FOV 40.00\nEND_CAMERA\n",
        )
        .expect("a camera");
        assert_eq!(setting.target.as_deref(), Some("GL-01"));
        assert!(setting.external);
        assert_eq!(setting.tracker, Tracker::new(2.5, heading(90.0, -45.0)));
        let sun = Some("Sun".to_owned());
        assert_eq!(setting.mode, Tied::Track(TrackMode::TargetFrom, sun));
        assert_close(setting.aperture.half_angle(), 20_f64.to_radians(), 1e-14);

        let ground = read(
            "BEGIN_CAMERA\nTRACKMODE Ground Earth\nGROUNDLOCATION -90 30 5\n\
             GROUNDDIRECTION 180 10\nEND_CAMERA\n",
        );
        let Some(Tied::Ground(name, observer)) = ground.map(|setting| setting.mode)
        else {
            panic!("an observer");
        };
        assert_eq!((name.as_str(), observer.altitude), ("Earth", 5.0));
        assert_close(observer.longitude, -FRAC_PI_2, 1e-14);
        assert_eq!(observer.heading, Some(heading(180.0, 10.0)));
    }

    #[test]
    fn what_was_written_can_be_read_again() {
        let read = |text: &str| {
            let text = format!("BEGIN_CAMERA\n{text}END_CAMERA\n");
            let setting = Setting::read(&Config::parse(&text)).expect("a good block");
            setting.expect("a camera")
        };
        let outside = [
            "  POS 2.5 90 -45\n  TRACKMODE TargetFrom Sun\n",
            "  POS 4 0 0\n  TRACKMODE AbsoluteDirection\n",
            "  POS 4 0 0\n  TRACKMODE Ground Cape Canaveral\n  \
             GROUNDLOCATION -80.6 28.5 12.5\n",
            "  POS 1.000001 0 0\n  TRACKMODE Ground Earth\n  \
             GROUNDLOCATION 0 0 2\n  GROUNDDIRECTION 180 10\n",
        ];
        let outside = outside
            .map(|lines| format!("  TARGET GL-01\n  MODE Extern\n{lines}  FOV 40\n"));
        let inside = "  TARGET GL-01\n  MODE Cockpit\n  FOV 40\n".to_owned();
        for text in outside.iter().chain([&inside]) {
            let mut notes = Notes::default();
            read(text).write(&mut notes);
            assert_eq!(&notes.to_string(), text);
        }
        // A camera goes into the cockpit, and its presets stay.
        let presets = "  BEGIN_PRESET\n  Cockpit:GL-01:60.00\n  END_PRESET\n";
        let text = format!("BEGIN_CAMERA\n{}{presets}END_CAMERA\n", outside[3]);
        let config = Config::parse(&text);
        let lines = config.list("CAMERA").expect("a block").iter();
        let mut notes: Notes = lines.map(|line| line.entry()).collect();
        read(&inside).write(&mut notes);
        assert_eq!(notes.to_string(), inside + presets);
    }

    #[test]
    fn a_picture_can_be_used_backward() {
        let heading = Heading {
            azimuth: 0.7,
            elevation: -0.3,
        };
        let finder = Viewfinder {
            view: View {
                position: DVec3::ZERO,
                attitude: heading.rotation(),
            },
            aperture: Aperture::default(),
            size: [1280.0, 720.0],
        };
        for place in [[640.0, 360.0], [12.0, 700.0], [1279.0, 1.0]] {
            let again = finder.direction(finder.through(place));
            let again = DVec2::from(again.expect("it is in front"));
            assert!(again.abs_diff_eq(DVec2::from(place), 1e-9));
        }
    }

    #[test]
    fn a_head_turns_on_a_neck() {
        let ship = Target {
            position: DVec3::new(10.0, 20.0, 30.0),
            attitude: DQuat::IDENTITY,
            radius: 5.0,
            ground: false,
        };
        let seat = DVec3::Y * 0.8;
        let mut head = Head::default();
        let ahead = head.view(&ship, seat);
        assert!(ahead.position.abs_diff_eq(ship.position + seat, 1e-12));
        assert!(ahead.attitude.angle_between(DQuat::IDENTITY) < 1e-7);

        // To the left is the negative x axis.
        head.turn(FRAC_PI_2, 0.0);
        let left = head.view(&ship, seat);
        assert!((left.attitude * DVec3::Z).abs_diff_eq(DVec3::NEG_X, 1e-12));
        let moved = left.position - ahead.position;
        assert!(moved.abs_diff_eq(DVec3::new(-0.08, 0.0, -0.08), 1e-12));

        // Nobody can look at the own back.
        head.turn(10.0, 10.0);
        let far = head.view(&ship, seat).attitude * DVec3::Z;
        assert!((far.y - (0.4 * PI).sin()).abs() < 1e-12 && far.z < 0.0);
    }

    #[test]
    fn a_pilot_leans_to_the_window_and_back() {
        let window = Lean {
            way: DVec3::new(-0.2, 0.0, 0.0),
            heading: Heading {
                azimuth: 60_f64.to_radians(),
                elevation: 0.0,
            },
        };
        for frames in [30, 100] {
            let mut pilot = Sitter::default();
            pilot.lean(window);
            let wait = |pilot: &mut Sitter, seconds: f64| {
                for _ in 0..(seconds * f64::from(frames)) as usize {
                    pilot.advance(1.0 / f64::from(frames));
                }
            };
            wait(&mut pilot, 0.3);
            // After a moment, nobody is there yet.
            assert!(pilot.away.x < 0.0 && pilot.away.x > -0.15, "{pilot:?}");
            wait(&mut pilot, 1.5);
            assert_eq!(
                [pilot.away, pilot.head.heading.azimuth * DVec3::X],
                [window.way, window.heading.azimuth * DVec3::X]
            );
            assert!(pilot.way.is_none() && pilot.turn.is_none());

            // A hand on the mouse turns the head, but the back stays bent.
            pilot.lean(Lean::default());
            pilot.turn(0.1, 0.0);
            wait(&mut pilot, 2.0);
            assert_eq!(pilot.away, DVec3::ZERO);
            assert!(
                (pilot.head.heading.azimuth - window.heading.azimuth - 0.1).abs()
                    < 1e-12
            );
        }
    }
}
