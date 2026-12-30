//! How a ship lies against a frame that the pilot has chosen, and the ball that shows it.
//!
//! Port of: Src/Vessel/ShuttleA/attref.cpp, Src/Vessel/ShuttleA/adiball.cpp

use std::f64::consts::{PI, TAU};

use glam::{DMat3, DVec2, DVec3};

// ANCHOR: yardstick
/// The frame against which an attitude is measured. C++: `AttitudeReference::mode`,
/// `navid`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Yardstick {
    /// The plane in which the Earth goes around the Sun.
    #[default]
    Ecliptic,
    /// The equator of the planet.
    Equator,
    /// The velocity of the ship around the planet, and the plane of its orbit.
    Orbit,
    /// North, and the ground below the ship.
    Horizon,
    /// The station that this receiver hears.
    Receiver(usize),
}

/// The direction to which two needles lead the pilot. C++: `AttitudeReference::tgtmode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aim {
    /// None.
    #[default]
    Nothing,
    /// The zero of the frame, or what the pilot has set.
    Fixed,
    /// Where the station is.
    Station,
    /// The velocity of the ship as somebody at the station sees it.
    Velocity,
}

// ANCHOR_END: yardstick

impl Yardstick {
    /// All of them, in the order of the dial.
    pub const ALL: [Self; 6] = [
        Self::Ecliptic,
        Self::Equator,
        Self::Orbit,
        Self::Horizon,
        Self::Receiver(0),
        Self::Receiver(1),
    ];
}

impl Aim {
    /// All of them, in the order of the dial.
    pub const ALL: [Self; 4] =
        [Self::Nothing, Self::Fixed, Self::Station, Self::Velocity];
}

// ANCHOR: axes
/// The axes of a frame in space, for the direction that counts as ahead and for the one
/// that counts as up. The columns are right, up and ahead, like those of a ship.
/// C++: `AttitudeReference::GetFrameRotMatrix`.
pub fn axes(ahead: DVec3, up: DVec3) -> DMat3 {
    DMat3::from_cols(up.cross(ahead), up, ahead)
}

/// Ahead is where the ship flies, and up is away from the planet, as far as it goes.
pub fn along_the_orbit(position: DVec3, velocity: DVec3) -> DMat3 {
    let ahead = velocity.normalize_or(DVec3::X);
    let normal = ahead.cross(position);
    axes(ahead, normal.cross(ahead).normalize_or(DVec3::Y))
}

/// Up is away from the planet, and ahead is another direction, as far as it is level. For
/// north, this is the axis of the planet.
pub fn level(position: DVec3, toward: DVec3) -> DMat3 {
    let up = position.normalize_or(DVec3::Y);
    let ahead = up.cross(toward).cross(up).normalize_or(DVec3::X);
    axes(ahead, up)
}
// ANCHOR_END: axes

// ANCHOR: angles
/// Three angles that say how a ship lies, in radians. What each of them means depends
/// on the [`Layout`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Angles {
    /// Around the long axis of the ship.
    pub roll: f64,
    /// Up.
    pub pitch: f64,
    /// To the side.
    pub yaw: f64,
}

/// Where the poles of the ball are. There, one of the three angles means nothing.
/// C++: `AttitudeReference::projmode`, `ADIBall::layout`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    /// Above and below. The yaw goes all the way around, as the heading of an airplane, and
    /// the pitch from −90° to 90°.
    #[default]
    Upright,
    /// To the sides. The pitch goes all the way around, for a ship that turns over its
    /// nose.
    Lying,
}

impl Layout {
    /// How a ship lies in a frame. The columns of both matrices are right, up and ahead.
    /// C++: `AttitudeReference::GetEulerAngles`.
    pub fn angles(self, frame: DMat3, ship: DMat3) -> Angles {
        let DMat3 {
            x_axis: right,
            y_axis: up,
            z_axis: ahead,
        } = frame.transpose() * ship;
        let Angles { pitch, yaw, .. } = self.toward(ahead);
        let roll = match self {
            Self::Upright => right.y.atan2(up.y),
            Self::Lying => -up.x.atan2(right.x),
        };
        Angles { roll, pitch, yaw }.positive()
    }

    /// The angles of a direction in the frame, without a roll.
    pub fn toward(self, direction: DVec3) -> Angles {
        let DVec3 { x, y, z } = direction;
        let [pitch, yaw] = match self {
            Self::Upright => [y.clamp(-1.0, 1.0).asin(), x.atan2(z)],
            Self::Lying => [y.atan2(z), x.clamp(-1.0, 1.0).asin()],
        };
        Angles {
            roll: 0.0,
            pitch,
            yaw,
        }
    }
}

impl Angles {
    /// The same angles between 0° and 360°. C++: `posangle`.
    pub fn positive(self) -> Self {
        self.map(|angle| angle.rem_euclid(TAU))
    }

    fn map(self, change: impl Fn(f64) -> f64) -> Self {
        Self {
            roll: change(self.roll),
            pitch: change(self.pitch),
            yaw: change(self.yaw),
        }
    }

    fn with(self, other: Self, both: impl Fn(f64, f64) -> f64) -> Self {
        Self {
            roll: both(self.roll, other.roll),
            pitch: both(self.pitch, other.pitch),
            yaw: both(self.yaw, other.yaw),
        }
    }

    /// The sum with other angles.
    pub fn plus(self, other: Self) -> Self {
        self.with(other, |one, other| one + other).positive()
    }

    /// The shortest way to other angles: each part lies between −180° and 180°.
    pub fn way_to(self, goal: Self) -> Self {
        goal.with(self, |goal, now| (goal - now + PI).rem_euclid(TAU) - PI)
    }

    /// These angles on their way to others, if none of them may change by more than `most`.
    pub fn follow(self, goal: Self, most: f64) -> Self {
        let way = self.way_to(goal);
        let longest = [way.roll, way.pitch, way.yaw]
            .into_iter()
            .fold(0.0, |longest: f64, way| longest.max(way.abs()));
        if longest <= most {
            return goal;
        }
        self.plus(way.map(|way| way * most / longest))
    }
}
// ANCHOR_END: angles

// ANCHOR: ball
/// A ball with a picture of all directions. It floats in the panel, and does not turn with
/// the ship: the ship turns around it. C++: `ADIBall`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ball {
    /// How the ship lies.
    pub angles: Angles,
    /// Where the poles are.
    pub layout: Layout,
}

impl Ball {
    /// Where the places of the ball are, seen by the pilot: to the right, up, and toward
    /// the pilot. In its own axes, the upright ball has its poles on the second axis.
    pub fn turned(&self) -> DMat3 {
        let Angles { roll, pitch, yaw } = self.angles;
        let [(sr, cr), (sp, cp), (sy, cy)] = [roll, pitch, yaw].map(f64::sin_cos);
        let rows = match self.layout {
            Layout::Upright => [
                [cr * cy - sr * sp * sy, sr * cp, -cr * sy - sr * sp * cy],
                [-sr * cy - cr * sp * sy, cr * cp, sr * sy - cr * sp * cy],
                [cp * sy, sp, cp * cy],
            ],
            Layout::Lying => [
                [-sr * cp + cr * sy * sp, cr * cy, -sr * sp - cr * sy * cp],
                [-cr * cp - sr * sy * sp, -sr * cy, -cr * sp + sr * sy * cp],
                [-cy * sp, sy, cy * cp],
            ],
        };
        DMat3::from_cols_array_2d(&rows).transpose()
    }

    /// The place of a direction on the ball, in its own axes.
    pub fn place(layout: Layout, Angles { pitch, yaw, .. }: Angles) -> DVec3 {
        let [(sp, cp), (sy, cy)] = [pitch, yaw].map(f64::sin_cos);
        match layout {
            Layout::Upright => DVec3::new(sy * cp, sp, cy * cp),
            Layout::Lying => DVec3::new(-sp * cy, sy, cp * cy),
        }
    }

    /// Where on the ball the pilot sees a direction, as parts of its radius to the right
    /// and up, and whether it is on the side that can be seen.
    pub fn sees(&self, aim: Angles) -> (DVec2, bool) {
        let place = self.turned() * Self::place(self.layout, aim);
        (place.truncate(), place.z >= 0.0)
    }
}
// ANCHOR_END: ball

#[cfg(test)]
mod tests {
    use glam::DQuat;
    use orbiter_golden::{cases, number, numbers, section};

    use super::*;

    /// Some ship, turned in all directions.
    fn ships() -> impl Iterator<Item = DMat3> {
        (0..40).map(|number| {
            let number = f64::from(number);
            let axis =
                DVec3::new(number.sin(), (1.7 * number).cos(), (0.3 * number).sin());
            DMat3::from_quat(DQuat::from_axis_angle(axis.normalize(), 0.37 * number))
        })
    }

    // ANCHOR: test_ball
    /// Wherever the ship points, that place of the ball is in front of the pilot.
    #[test]
    fn the_ball_shows_where_the_nose_points() {
        let frame = axes(DVec3::X, DVec3::Y);
        for ship in ships() {
            for layout in [Layout::Upright, Layout::Lying] {
                let angles = layout.angles(frame, ship);
                let ball = Ball { angles, layout };
                let (place, is_seen) = ball.sees(angles);
                assert!(place.length() < 1e-9 && is_seen, "{layout:?} {place}");
                // The ball is only turned, and not deformed or mirrored.
                let turned = ball.turned();
                assert!((turned.determinant() - 1.0).abs() < 1e-12);
            }
        }
    }

    /// A direction that is above and to the right of the nose appears there on the ball.
    #[test]
    fn the_needles_lead_to_the_goal() {
        for ship in ships() {
            let goal = ship * DVec3::new(0.2, 0.1, 0.9).normalize();
            for layout in [Layout::Upright, Layout::Lying] {
                let angles = layout.angles(DMat3::IDENTITY, ship);
                let ball = Ball { angles, layout };
                let (place, is_seen) = ball.sees(layout.toward(goal));
                let expected = DVec3::new(0.2, 0.1, 0.9).normalize().truncate();
                assert!(is_seen);
                assert!((place - expected).length() < 1e-9, "{layout:?} {place}");
            }
        }
    }
    // ANCHOR_END: test_ball

    // ANCHOR: test_golden
    /// The frames, the angles and the marks on the glass are those of the original.
    #[test]
    fn the_original_measures_the_same_attitude() {
        for case in cases(&section("gauges", "ball")) {
            let vector = |name: &str| DVec3::from_array(numbers(&case[name]));
            // The files have rows, and glam has columns.
            let matrix =
                |name: &str| DMat3::from_cols_array(&numbers(&case[name])).transpose();
            let layout = match number(&case["layout"]) {
                0.0 => Layout::Upright,
                _ => Layout::Lying,
            };
            let [position, velocity] = ["position", "velocity"].map(vector);
            let frame = match number(&case["mode"]) {
                0.0 => axes(DVec3::X, DVec3::Y),
                1.0 => {
                    let equator = matrix("tilt");
                    axes(equator.x_axis, equator.y_axis)
                }
                2.0 => along_the_orbit(position, velocity),
                _ => level(position, matrix("turned").y_axis),
            };
            let angles = |name| {
                let [roll, pitch, yaw] = vector(name).into();
                Angles { roll, pitch, yaw }
            };
            let expected = angles("angles");
            let found = layout.angles(frame, matrix("ship")).plus(angles("offset"));
            let way = expected.way_to(found);
            let error = way.roll.abs().max(way.pitch.abs()).max(way.yaw.abs());
            assert!(error < 1e-12, "{expected:?} {found:?}");

            // On the glass, the radius of the ball is 68 pixels.
            let marks: Vec<[f64; 4]> =
                cases(&case["marks"]).iter().map(numbers).collect();
            let has_aim = number(&case["aims"]) > 0.0;
            let ball = Ball {
                angles: found,
                layout,
            };
            let (place, is_ahead) = ball.sees(angles("aim"));
            let needles = (68.0 * place).clamp(DVec2::splat(-42.0), DVec2::splat(42.0));
            let [across, down] = if has_aim {
                [needles.x, -needles.y]
            } else {
                [0.0; 2]
            };
            let shown = [marks[8][0] - 813.0, marks[4][1] - 117.0];
            assert!((shown[0] - across).abs() < 1e-4, "{shown:?} {across}");
            assert!((shown[1] - down).abs() < 1e-4, "{shown:?} {down}");
            let flag = (marks[12][2] * 512.0 - 40.5) / 20.0;
            let expected = match (has_aim, is_ahead) {
                (false, _) => 0.0,
                (true, true) => 1.0,
                (true, false) => 2.0,
            };
            assert!((flag - expected).abs() < 1e-6, "{flag} {expected}");
        }
    }
    // ANCHOR_END: test_golden

    #[test]
    fn angles_take_the_short_way() {
        let [old, new] = [350f64, 20.0].map(|degrees| Angles {
            yaw: degrees.to_radians(),
            ..Angles::default()
        });
        let way = old.way_to(new).yaw.to_degrees();
        assert!((way - 30.0).abs() < 1e-9, "{way}");
        let next = old.follow(new, 15f64.to_radians());
        assert!((next.yaw.to_degrees() - 5.0).abs() < 1e-9);
        assert_eq!(old.follow(new, 1.0), new);
    }
}
