//! Two docking ports: how two ships fit together, how far a pilot is away from that,
//! and when one port catches the other.
//!
//! Port of: Src/Orbiter/Vessel.cpp, Src/Orbiter/MfdDocking.cpp

use glam::{DMat3, DQuat, DVec2, DVec3};

use crate::frames::Frame;
use crate::gravity::StateVector;
use crate::rigid::Turning;
use crate::vessel::Port;

// ANCHOR: mated
impl Port {
    /// The axes of the port in those of its ship: x to the right, y up, z away from the
    /// ship.
    pub fn frame(&self) -> Frame {
        let axes =
            DMat3::from_cols(self.up.cross(self.direction), self.up, self.direction);
        Frame {
            origin: self.place,
            rotation: DQuat::from_mat3(&axes),
        }
    }
}

/// The axes of another ship in those of the own one, when its port `other` is docked to the
/// port `own`. C++: `Vessel::RelDockingPos`.
pub fn mated(own: &Port, other: &Port) -> Frame {
    // The ports have one place and one "up", and they look at each other.
    let half_a_turn = Frame {
        origin: DVec3::ZERO,
        rotation: DQuat::from_xyzw(0.0, 1.0, 0.0, 0.0),
    };
    own.frame() * half_a_turn * other.frame().inverse()
}
// ANCHOR_END: mated

// ANCHOR: site
/// A port somewhere in space, on a ship that moves and turns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// The axes of the port in the global frame.
    pub frame: Frame,
    /// The velocity of the port.
    pub velocity: DVec3,
    /// The spin of its ship, in the global frame.
    pub spin: DVec3,
}

impl Site {
    /// A port of a ship with this motion and this turn.
    pub fn new(port: &Port, ship: StateVector, turning: Turning) -> Self {
        let Turning { attitude, spin } = turning;
        let hull = Frame {
            origin: ship.position,
            rotation: attitude,
        };
        Self {
            frame: hull * port.frame(),
            // The turn carries the port with it.
            velocity: ship.velocity + attitude * port.place.cross(spin),
            spin: attitude * spin,
        }
    }

    /// The velocity of whatever is at a place and turns with this port, as if both were one
    /// solid body.
    fn velocity_at(&self, place: DVec3) -> DVec3 {
        self.velocity + (place - self.frame.origin).cross(self.spin)
    }
}
// ANCHOR_END: site

// ANCHOR: approach
/// How a port stands to the port that it shall meet: in its own axes, x to the right, y up
/// and z forward. When everything is zero, the ships are docked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach {
    /// The way to the other port, in meters.
    pub way: DVec3,
    /// Where the approach path is, beside and above the own port, in meters.
    pub offset: DVec2,
    /// The own velocity as seen from the other port, in m/s.
    pub velocity: DVec3,
    /// How far to turn to the right and up to look along the path, in radians.
    pub aim: DVec2,
    /// How far to roll to the right after that, in radians.
    pub roll: f64,
    /// The own spin as seen from the other port, in rad/s.
    pub spin: DVec3,
}

impl Approach {
    /// Compares two ports. C++: the first half of `Instrument_Docking::UpdateDraw`.
    // DIVERGES: the original takes the difference of two places half a second apart for
    // the velocity. A ship that turns seems to move there. And its second angle does
    // not know the first one, which matters only if both are large.
    pub fn new(own: &Site, other: &Site) -> Self {
        let into = |direction| own.frame.direction_from_parent(direction);
        let way = own.frame.point_from_parent(other.frame.origin);
        // Along the path, one flies against the direction of the other port.
        let path = into(other.frame.rotation * DVec3::NEG_Z);
        let up = into(other.frame.rotation * DVec3::Y);
        let velocity = own.velocity - other.velocity_at(own.frame.origin);
        Self {
            way,
            // The place where the path goes through the plane of the own port.
            offset: (way - path * (way.z / path.z)).truncate(),
            velocity: into(velocity),
            aim: DVec2::new(path.x.atan2(path.z), path.y.clamp(-1.0, 1.0).asin()),
            roll: up.x.atan2(up.y),
            spin: into(own.spin - other.spin),
        }
    }

    /// The distance between the ports, in meters.
    pub fn distance(&self) -> f64 {
        self.way.length()
    }

    /// How fast this distance becomes shorter, in m/s.
    pub fn closing(&self) -> f64 {
        self.velocity.dot(self.way.normalize_or_zero())
    }

    /// The angle between the port and the path, in radians.
    pub fn tilt(&self) -> f64 {
        (self.aim.x.cos() * self.aim.y.cos())
            .clamp(-1.0, 1.0)
            .acos()
    }
}
// ANCHOR_END: approach

// ANCHOR: capture
/// What a port accepts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Capture {
    /// Everything that comes close enough, as in the original.
    #[default]
    Forgiving,
    /// Only what a real port could catch.
    Strict,
}

impl Capture {
    /// The distance at which a port takes hold, in meters. C++: `MIN_DOCK_DIST`.
    pub const REACH: f64 = 0.5;

    /// Whether the ports have met during the last `step` seconds.
    // DIVERGES: the original compares the places at the end of every step, and looks at one
    // other ship in each. At a high time warp a ship flies through the port and nothing
    // happens.
    pub fn holds(self, approach: &Approach, step: f64) -> bool {
        let Approach { way, velocity, .. } = *approach;
        // When they were closest, as seconds before now.
        let since = -way.dot(velocity) / velocity.length_squared();
        if !(0.0..step).contains(&since) {
            return false;
        }
        let closest = way + velocity * since;
        closest.length() < Self::REACH
            && match self {
                Self::Forgiving => true,
                Self::Strict => approach.is_gentle(closest),
            }
    }
}
// ANCHOR_END: capture

// ANCHOR: gentle
impl Approach {
    /// Whether a real docking system could catch this, when the other port is
    /// `closest`. The limits are those of the International Docking System Standard,
    /// revision F, table 3.3.1.1-2. New: the original has no limits.
    // A ship may also be slower than the standard likes. It has to push then, and it can.
    fn is_gentle(&self, closest: DVec3) -> bool {
        const OFFSET: f64 = 0.10;
        const CLOSING: f64 = 0.10;
        const SIDEWAYS: f64 = 0.04;
        const ANGLE: f64 = 4.0_f64.to_radians();
        const SPIN: f64 = 0.20_f64.to_radians();
        closest.length() <= OFFSET
            && self.velocity.z.abs() <= CLOSING
            && self.velocity.truncate().length() <= SIDEWAYS
            && self.tilt() <= ANGLE
            && self.roll.abs() <= ANGLE
            && self.spin.truncate().length() <= SPIN
            && self.spin.z.abs() <= SPIN
    }
}
// ANCHOR_END: gentle

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use orbiter_golden::{Value, assert_near, cases, numbers, section};

    use super::*;
    use crate::frames::turn;
    use crate::ships::{delta_glider, shuttle_pb};

    fn port(value: &Value) -> Port {
        let vector = |key: &str| DVec3::from(numbers(&value[key]));
        Port {
            place: vector("place"),
            direction: vector("direction"),
            up: vector("up"),
            channel: None,
        }
    }

    // ANCHOR: test_golden
    #[test]
    fn ships_fit_together_as_in_the_original() {
        for case in cases(&section("docking", "mated")) {
            let [own, other] = ["own", "other"].map(|key| port(&case[key]));
            let frame = mated(&own, &other);
            assert_near(frame.origin, numbers(&case["place"]), 1e-13);
            for (axis, name) in [(DVec3::X, "x"), (DVec3::Y, "y"), (DVec3::Z, "z")] {
                assert_near(frame.rotation * axis, numbers(&case[name]), 1e-13);
            }
        }
    }
    // ANCHOR_END: test_golden

    #[test]
    fn a_docked_ship_sees_only_zeros() {
        let [own, other] =
            [shuttle_pb(), delta_glider(false)].map(|ship| ship.ports[0]);
        let state = StateVector {
            position: DVec3::new(7e6, 1e5, -3e4),
            velocity: DVec3::new(10.0, -7000.0, 200.0),
        };
        let turning = Turning {
            attitude: turn(DVec3::new(0.3, -2.0, 0.8)),
            spin: DVec3::new(0.01, 0.02, -0.03),
        };
        let frame = mated(&own, &other);
        let partner = StateVector {
            position: state.position + turning.attitude * frame.origin,
            velocity: state.velocity
                + turning.attitude * frame.origin.cross(turning.spin),
        };
        let partner_turns = Turning {
            attitude: turning.attitude * frame.rotation,
            spin: frame.rotation.inverse() * turning.spin,
        };
        let approach = Approach::new(
            &Site::new(&own, state, turning),
            &Site::new(&other, partner, partner_turns),
        );
        let Approach {
            way,
            offset,
            velocity,
            aim,
            roll,
            spin,
        } = approach;
        assert!(way.length() < 1e-8 && offset.length() < 1e-8, "{way}");
        assert!(velocity.length() < 1e-11, "{velocity}");
        assert!(aim.length() < 1e-14 && roll.abs() < 1e-14, "{aim} {roll}");
        assert!(spin.length() < 1e-15, "{spin}");
    }

    /// The approach of a port that looks along z, from a place before a port at the origin
    /// that looks against it.
    fn approach(place: DVec3, velocity: DVec3, turned: DVec3) -> Approach {
        let forward = Port {
            place: DVec3::ZERO,
            direction: DVec3::Z,
            up: DVec3::Y,
            channel: None,
        };
        let backward = Port {
            direction: DVec3::NEG_Z,
            ..forward
        };
        let turning = Turning {
            attitude: turn(turned),
            spin: DVec3::ZERO,
        };
        let ship = StateVector {
            position: place,
            velocity,
        };
        Approach::new(
            &Site::new(&forward, ship, turning),
            &Site::new(&backward, StateVector::default(), Turning::default()),
        )
    }

    // ANCHOR: test_errors
    #[test]
    fn six_numbers_say_what_is_wrong() {
        // 50 meters before the port, too far left and too high.
        let place = DVec3::new(-2.0, 1.0, -50.0);
        let velocity = DVec3::new(0.1, 0.0, 0.5);
        let straight = approach(place, velocity, DVec3::ZERO);
        assert_eq!(straight.offset, DVec2::new(2.0, -1.0));
        assert_eq!(straight.way.z, 50.0);
        assert_eq!((straight.aim, straight.roll), (DVec2::ZERO, 0.0));
        assert!((straight.closing() - 0.503_4).abs() < 1e-4);

        // The nose three degrees too far to the left. In this left-handed world that is a
        // positive turn about y.
        let angle = 3_f64.to_radians();
        let yawed = approach(place, velocity, DVec3::Y * angle);
        assert!((yawed.aim.x - angle).abs() < 1e-12, "{}", yawed.aim);
        assert!((yawed.tilt() - angle).abs() < 1e-12);
        // The path is still one meter below, but it looks nearer to the side.
        assert!((yawed.offset.y + 1.0).abs() < 1e-12);

        // With the nose too high it has to go down.
        let nose_up = approach(place, velocity, DVec3::X * angle);
        assert!((nose_up.aim.y + angle).abs() < 1e-12, "{}", nose_up.aim);
        // With the right wing down it has to roll to the left.
        let rolled = approach(place, velocity, DVec3::Z * angle);
        assert!((rolled.roll + angle).abs() < 1e-12, "{}", rolled.roll);
        // Whoever looks away sees the path behind.
        let away = approach(place, velocity, DVec3::Y * PI);
        assert!((away.aim.x.abs() - PI).abs() < 1e-12);
    }
    // ANCHOR_END: test_errors

    // ANCHOR: test_capture
    #[test]
    fn a_port_catches_what_passes_through_it() {
        let caught = |place, velocity, step| {
            let now = approach(place, velocity, DVec3::ZERO);
            Capture::Forgiving.holds(&now, step)
        };
        let fast = DVec3::Z * 10.0;
        // Still 10 centimeters to go, and then 10 centimeters too far.
        assert!(!caught(DVec3::Z * -0.1, fast, 0.02));
        assert!(caught(DVec3::Z * 0.1, fast, 0.02));
        // Once is enough: in the next step the ship is away already.
        assert!(!caught(DVec3::Z * 0.3, fast, 0.02));
        // In a long step it comes from far away and goes far away.
        assert!(caught(DVec3::new(0.3, 0.3, 60.0), fast, 10.0));
        assert!(!caught(DVec3::new(0.4, 0.4, 60.0), fast, 10.0));
        // Nobody moves.
        assert!(!caught(DVec3::ZERO, DVec3::ZERO, 0.02));
    }

    #[test]
    fn a_real_port_is_picky() {
        let caught = |offset: f64, velocity: DVec3, turned: DVec3| {
            let now = approach(DVec3::new(offset, 0.0, 1e-4), velocity, turned);
            assert!(Capture::Forgiving.holds(&now, 0.02));
            Capture::Strict.holds(&now, 0.02)
        };
        let slow = DVec3::Z * 0.08;
        let degree = 1_f64.to_radians();
        assert!(caught(0.08, slow, DVec3::ZERO));
        assert!(!caught(0.12, slow, DVec3::ZERO));
        assert!(!caught(0.08, DVec3::Z * 0.2, DVec3::ZERO));
        assert!(!caught(0.0, DVec3::new(0.05, 0.0, 0.08), DVec3::ZERO));
        assert!(caught(0.0, slow, DVec3::X * 3.0 * degree));
        assert!(!caught(0.0, slow, DVec3::new(3.0, 3.0, 0.0) * degree));
        assert!(!caught(0.0, slow, DVec3::Z * 5.0 * degree));
    }
    // ANCHOR_END: test_capture
}
