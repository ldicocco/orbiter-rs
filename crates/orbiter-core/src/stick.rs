//! What a joystick means for the pilot: its axes, their middle, and its lever.
//!
//! Port of: Src/Orbiter/Orbiter.cpp, Src/Orbiter/Input.cpp
//! Not ported: a button that makes a rudder out of the stick
//!
//! The original asks DirectX for the axes X, Y, Rz and one more. Every system has other
//! names for them, so here people can say which axis is which.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

// ANCHOR: role
/// What an axis moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Role {
    /// Nothing at all.
    #[default]
    Nothing,
    /// Rolls the ship to the right.
    Roll,
    /// Pulls the nose up.
    Pitch,
    /// Turns the nose to the right.
    Yaw,
    /// Opens the main engines.
    Throttle,
}

/// The role of an axis, and whether it works the other way round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Assignment {
    /// What it moves.
    pub role: Role,
    /// Whether its lower end is the upper one.
    pub is_reversed: bool,
}

impl Assignment {
    /// What an axis does if nobody has said anything about it.
    pub fn usual(axis: &str) -> Self {
        let (role, is_reversed) = match axis {
            "LeftStickX" => (Role::Roll, false),
            // Whoever pushes a stick away from the body wants to go down.
            "LeftStickY" => (Role::Pitch, true),
            // The second stick of a gamepad, or a stick that can be twisted.
            "RightStickX" | "RightZ" => (Role::Yaw, false),
            // A lever that is pushed away sends its lowest number: the axis Z, or the
            // slider under its name in Linux and in macOS.
            "LeftZ" | "ABS(6)" | "GENERIC_DESKTOP(54)" => (Role::Throttle, true),
            _ => (Role::Nothing, false),
        };
        Self { role, is_reversed }
    }
}
// ANCHOR_END: role

impl Role {
    /// All roles, with their names in a file.
    pub const ALL: [(Self, &str); 5] = [
        (Self::Nothing, "nothing"),
        (Self::Roll, "roll"),
        (Self::Pitch, "pitch"),
        (Self::Yaw, "yaw"),
        (Self::Throttle, "throttle"),
    ];
}

/// The name of a role, with `-` in front of it if the axis is reversed.
impl fmt::Display for Assignment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let role = Role::ALL.iter().find(|(role, _)| *role == self.role);
        let sign = if self.is_reversed { "-" } else { "" };
        write!(f, "{sign}{}", role.map_or("", |(_, name)| name))
    }
}

/// There is no role with this name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownRole(String);

impl fmt::Display for UnknownRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is not", self.0)?;
        let mut names = Role::ALL.iter().enumerate();
        names.try_for_each(|(i, (_, name))| {
            write!(f, "{} {name}", if i == 0 { "" } else { " or" })
        })
    }
}

impl Error for UnknownRole {}

impl FromStr for Assignment {
    type Err = UnknownRole;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let name = text.strip_prefix('-');
        let role = Role::ALL
            .iter()
            .find(|(_, other)| *other == name.unwrap_or(text))
            .ok_or_else(|| UnknownRole(text.to_owned()))?;
        Ok(Self {
            role: role.0,
            is_reversed: name.is_some(),
        })
    }
}

impl TryFrom<String> for Assignment {
    type Error = UnknownRole;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Assignment> for String {
    fn from(assignment: Assignment) -> Self {
        assignment.to_string()
    }
}

// ANCHOR: dead_zone
/// The way of a stick without its middle, from -1 to 1. A stick that nobody touches is
/// never exactly in the middle, so a part of the way does nothing. Behind it the effect
/// begins at zero. C++: `DIPROP_DEADZONE`, which does the same in DirectX.
pub fn without_middle(value: f64, dead_zone: f64) -> f64 {
    // If everything is the middle, nothing is left of the way.
    let way = if dead_zone < 1.0 {
        (value.abs() - dead_zone) / (1.0 - dead_zone)
    } else {
        0.0
    };
    way.clamp(0.0, 1.0).copysign(value)
}
// ANCHOR_END: dead_zone

// ANCHOR: hands
/// Where the hands of the pilot are, whatever they hold.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hands {
    /// To the right, from -1 to 1. C++: `DIJOYSTATE2::lX`.
    pub roll: f64,
    /// Nose up. C++: `DIJOYSTATE2::lY`.
    pub pitch: f64,
    /// Nose to the right. C++: `DIJOYSTATE2::lRz`.
    pub yaw: f64,
    /// The lever for the engines, from 0 to 1, if there is one.
    pub throttle: Option<f64>,
}

impl Hands {
    /// Moves one axis, whose value is between -1 and 1. Several axes for the same thing
    /// help each other. C++: `Orbiter::UserJoyInput_OnRunning`.
    pub fn hold(&mut self, value: f64, assignment: Assignment, dead_zone: f64) {
        /// The last part of the way of a lever, which many devices never reach.
        /// C++: `ThrottleSaturation`.
        const ENDS: f64 = 0.95;
        let value = if assignment.is_reversed {
            -value
        } else {
            value
        };
        let turn = match assignment.role {
            Role::Nothing => return,
            Role::Throttle => {
                let level = 0.5 + 0.5 * (value / ENDS).clamp(-1.0, 1.0);
                self.throttle = Some(self.throttle.unwrap_or(0.0).max(level));
                return;
            }
            Role::Roll => &mut self.roll,
            Role::Pitch => &mut self.pitch,
            Role::Yaw => &mut self.yaw,
        };
        *turn = (*turn + without_middle(value, dead_zone)).clamp(-1.0, 1.0);
    }
}
// ANCHOR_END: hands

// ANCHOR: lever
/// Remembers where the lever for the engines was. It speaks only when somebody moves it, so
/// that the keys can change the engines, too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThrottleLever {
    /// Its last place. C++: `Orbiter::plZ4`.
    place: Option<f64>,
    /// Whether nobody has touched it yet. C++: `Orbiter::ignorefirst`.
    waits: bool,
}

impl ThrottleLever {
    /// A lever at the beginning of a flight. If it `waits`, the engines stay as they
    /// are until somebody has moved it.
    pub fn new(waits: bool) -> Self {
        Self { place: None, waits }
    }

    /// The new level of the engines, or none if they stay as they are.
    pub fn follow(&mut self, now: f64) -> Option<f64> {
        /// It counts as moved after so much of its way. C++: 10 of 125.
        const MOVED: f64 = 0.08;
        /// Smaller differences are noise. C++: 1 of 125.
        const NOISE: f64 = 0.008;
        let Some(place) = self.place else {
            self.place = Some(now);
            return (!self.waits).then_some(now);
        };
        let way = (now - place).abs();
        if way < if self.waits { MOVED } else { NOISE } {
            return None;
        }
        *self = Self {
            place: Some(now),
            waits: false,
        };
        Some(now)
    }
}
// ANCHOR_END: lever

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_does_nothing_and_the_end_everything() {
        let expected = [
            (0.0, 0.0),
            (0.2, 0.0),
            (-0.25, 0.0),
            (0.625, 0.5),
            (-0.625, -0.5),
            (1.0, 1.0),
            (-1.0, -1.0),
        ];
        for (value, way) in expected {
            assert_eq!(without_middle(value, 0.25), way, "{value}");
        }
        assert_eq!(without_middle(0.3, 0.0), 0.3);
        // Somebody has written percents into the file with the settings.
        for (value, dead_zone) in [(1.0, 1.0), (0.0, 25.0), (1.0, 25.0)] {
            assert_eq!(without_middle(value, dead_zone), 0.0, "{dead_zone}");
        }
    }

    #[test]
    fn a_stick_away_from_the_body_lowers_the_nose() {
        let mut hands = Hands::default();
        // Forward is up in the numbers of a gamepad.
        for (axis, value) in
            [("LeftStickX", 1.0), ("LeftStickY", 1.0), ("ABS(6)", -1.0)]
        {
            hands.hold(value, Assignment::usual(axis), 0.25);
        }
        let expected = Hands {
            roll: 1.0,
            pitch: -1.0,
            yaw: 0.0,
            throttle: Some(1.0),
        };
        assert_eq!(hands, expected);
        // An axis that nobody knows does nothing.
        hands.hold(1.0, Assignment::usual("ABS(40)"), 0.0);
        assert_eq!(hands, expected);
    }

    // ANCHOR: test_lever
    #[test]
    fn engines_do_not_start_because_a_lever_is_up() {
        let mut lever = ThrottleLever::new(true);
        let seen = [0.9, 0.9, 0.93, 0.6, 0.6, 0.605, 0.5].map(|at| lever.follow(at));
        assert_eq!(seen, [None, None, None, Some(0.6), None, None, Some(0.5)]);
        let mut eager = ThrottleLever::new(false);
        assert_eq!(eager.follow(0.9), Some(0.9));
    }
    // ANCHOR_END: test_lever

    #[test]
    fn assignments_have_names() {
        for (role, _) in Role::ALL {
            for is_reversed in [false, true] {
                let one = Assignment { role, is_reversed };
                assert_eq!(one.to_string().parse(), Ok(one));
            }
        }
        let mistake = "flaps".parse::<Assignment>().unwrap_err().to_string();
        assert_eq!(
            mistake,
            "`flaps` is not nothing or roll or pitch or yaw or throttle"
        );
    }
}
