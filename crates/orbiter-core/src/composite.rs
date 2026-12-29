//! Ships that are docked to each other and fly as one body.
//!
//! Port of: Src/Orbiter/SuperVessel.cpp

use glam::{DMat3, DQuat, DVec3};

use crate::frames::Frame;
use crate::gravity::StateVector;
use crate::rigid::{RigidBody, Turning};

// ANCHOR: member
/// A ship as a part of a composite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    /// Its axes in those of the composite. C++: `SubVesselData::rpos`, `rrot`.
    pub frame: Frame,
    /// Its mass, in kilograms.
    pub mass: f64,
    /// How hard it is to turn.
    pub body: RigidBody,
}

/// Several ships as one rigid body. It has the axes of its first ship.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Composite {
    /// The mass of all ships together, in kilograms.
    pub mass: f64,
    /// The common center of mass, as seen from the center of the first ship.
    pub center: DVec3,
    /// The inertia about this center, per kilogram, in m².
    pub tensor: DMat3,
    /// The axes about which the composite turns without tumbling.
    pub principal: DQuat,
    /// The inertia about these axes.
    pub body: RigidBody,
}
// ANCHOR_END: member

// ANCHOR: new
impl Composite {
    /// Puts ships together. C++: `SuperVessel::ResetMassAndCG`, `CalcPMI`.
    // DIVERGES: the original keeps the three numbers on the diagonal of the tensor and turns
    // the composite about the axes of its first ship.
    pub fn new(members: &[Member]) -> Self {
        let mass: f64 = members.iter().map(|ship| ship.mass).sum();
        let mean = |value: &dyn Fn(&Member) -> DVec3| -> DVec3 {
            members
                .iter()
                .map(|ship| value(ship) * ship.mass)
                .sum::<DVec3>()
                / mass
        };
        let center = mean(&|ship| ship.frame.origin);
        let tensor = members
            .iter()
            .map(|ship| {
                let axes = DMat3::from_quat(ship.frame.rotation);
                let own =
                    axes * DMat3::from_diagonal(ship.body.inertia) * axes.transpose();
                (own + of_point(ship.frame.origin - center)) * (ship.mass / mass)
            })
            .sum();
        let damping = mean(&|ship| DVec3::X * ship.body.damping).x;
        let (inertia, principal) = principal_axes(tensor);
        Self {
            mass,
            center,
            tensor,
            principal,
            body: RigidBody { inertia, damping },
        }
    }

    /// The inertia about the axes of a ship in the composite, without what is beside the
    /// diagonal. C++: `SuperVessel::GetPMI`.
    pub fn inertia_for(&self, ship: &Frame) -> DVec3 {
        let axes = DMat3::from_quat(ship.rotation);
        let tensor = axes.transpose() * self.tensor * axes;
        DVec3::new(tensor.x_axis.x, tensor.y_axis.y, tensor.z_axis.z)
    }
}

/// The inertia of a mass of one kilogram at a place, about the origin.
fn of_point(place: DVec3) -> DMat3 {
    let along = DMat3::from_cols(place * place.x, place * place.y, place * place.z);
    DMat3::from_diagonal(DVec3::splat(place.length_squared())) - along
}
// ANCHOR_END: new

// ANCHOR: principal
/// Turns the axes until nothing is left beside the diagonal of a symmetric tensor. Returns
/// the numbers on the diagonal, and the turn that takes the old axes to the new ones.
fn principal_axes(tensor: DMat3) -> (DVec3, DQuat) {
    /// Every round squares what is left. Five are enough for all digits, and one more.
    const ROUNDS: usize = 6;
    let mut axes = DQuat::IDENTITY;
    let mut now = tensor;
    for third in [2, 0, 1].into_iter().cycle().take(3 * ROUNDS) {
        let [first, second] = [(third + 1) % 3, (third + 2) % 3];
        let beside = now.col(second)[first];
        if beside == 0.0 {
            continue;
        }
        let difference = now.col(first)[first] - now.col(second)[second];
        let angle = (2.0 * beside / difference).atan() / 2.0;
        axes *= DQuat::from_axis_angle(DVec3::AXES[third], angle);
        let turned = DMat3::from_quat(axes);
        now = turned.transpose() * tensor * turned;
    }
    let diagonal = DVec3::new(now.x_axis.x, now.y_axis.y, now.z_axis.z);
    (diagonal, axes.normalize())
}
// ANCHOR_END: principal

// ANCHOR: together
/// What a group of ships has together, whether they touch each other or not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Together {
    /// The mass, in kilograms.
    pub mass: f64,
    /// Where the common center of mass is, and how it moves.
    pub center: StateVector,
    /// The angular momentum about this center, in kg·m²/s.
    pub momentum: DVec3,
}

impl Together {
    /// Adds up ships with a mass, a body, a motion and a turn. C++: the constructor of
    /// `SuperVessel` with `mixmoments`.
    pub fn new(ships: &[(f64, RigidBody, StateVector, Turning)]) -> Self {
        let mass: f64 = ships.iter().map(|(mass, ..)| mass).sum();
        let center = ships
            .iter()
            .map(|(own, _, state, _)| *state * (own / mass))
            .fold(StateVector::default(), |sum, state| sum + state);
        let momentum = ships
            .iter()
            .map(|(mass, body, state, Turning { attitude, spin })| {
                let StateVector { position, velocity } = *state - center;
                let turn = *attitude * body.angular_momentum(*spin);
                (turn + velocity.cross(position)) * mass
            })
            .sum();
        Self {
            mass,
            center,
            momentum,
        }
    }
}

impl Composite {
    /// The turn of a composite with this attitude and this angular momentum.
    pub fn turning(&self, attitude: DQuat, momentum: DVec3) -> Turning {
        let momentum = attitude.inverse() * momentum / self.mass;
        let axes = self.principal;
        Turning {
            attitude,
            spin: axes * (axes.inverse() * momentum / self.body.inertia),
        }
    }
}
// ANCHOR_END: together

// ANCHOR: states
/// The motion and the turn of a ship or of a composite.
pub type Moving = (StateVector, Turning);

impl Composite {
    /// The motion of the common center, if the first ship moves like this. C++:
    /// `SuperVessel::SetStateFromComponent`.
    pub fn from_first(&self, first: Moving) -> Moving {
        let center = Frame {
            origin: self.center,
            ..Frame::default()
        };
        carried(first, &center)
    }

    /// The motion of a ship in the composite. C++: `SuperVessel::ComponentStateVectors`.
    pub fn ship(&self, center: Moving, ship: &Frame) -> Moving {
        let origin = ship.origin - self.center;
        carried(center, &Frame { origin, ..*ship })
    }
}

/// The motion of something that has a fixed place on a moving and turning body.
pub fn carried((state, turning): Moving, thing: &Frame) -> Moving {
    let Turning { attitude, spin } = turning;
    let state = StateVector {
        position: state.position + attitude * thing.origin,
        velocity: state.velocity + attitude * thing.origin.cross(spin),
    };
    let turning = Turning {
        attitude: attitude * thing.rotation,
        spin: thing.rotation.inverse() * spin,
    };
    (state, turning)
}
// ANCHOR_END: states

#[cfg(test)]
mod tests {
    use orbiter_golden::{
        Value, assert_close, assert_near, cases, number, numbers, section,
    };

    use super::*;
    use crate::docking::mated;
    use crate::frames::turn;
    use crate::vessel::Port;

    fn vector(value: &Value, key: &str) -> DVec3 {
        numbers(&value[key]).into()
    }

    fn port(value: &Value) -> Port {
        Port {
            place: vector(value, "place"),
            direction: vector(value, "direction"),
            up: vector(value, "up"),
            channel: None,
        }
    }

    /// The ships of a case, one docked to the next.
    fn members(case: &Value) -> Vec<Member> {
        let ships = cases(&case["ships"]);
        let next = ships.windows(2).map(|pair| {
            let [last, next] = [&pair[0]["second"], &pair[1]["first"]].map(port);
            mated(&last, &next)
        });
        let frames = std::iter::once(Frame::default()).chain(next).scan(
            Frame::default(),
            |whole, frame| {
                *whole = *whole * frame;
                Some(*whole)
            },
        );
        let ships = ships.iter().zip(frames).map(|(ship, frame)| Member {
            frame,
            mass: number(&ship["mass"]),
            body: RigidBody {
                inertia: vector(ship, "inertia"),
                damping: number(&ship["damping"]),
            },
        });
        ships.collect()
    }

    // ANCHOR: test_golden
    #[test]
    fn the_diagonal_is_that_of_the_original() {
        for case in cases(&section("docking", "composites")) {
            let members = members(case);
            let whole = Composite::new(&members);
            assert_close(whole.mass, number(&case["mass"]), 1e-14);
            assert_close(whole.body.damping, number(&case["damping"]), 1e-14);
            assert_near(whole.center, numbers(&case["center"]), 1e-12);
            let diagonal = whole.inertia_for(&Frame::default());
            assert_near(diagonal, numbers(&case["inertia"]), 1e-12);
            for (ship, member) in cases(&case["ships"]).iter().zip(&members) {
                assert_near(member.frame.origin, numbers(&ship["place"]), 1e-12);
                let nose = member.frame.rotation * DVec3::Z;
                assert_near(nose, numbers(&ship["z"]), 1e-12);
            }
        }
    }
    // ANCHOR_END: test_golden

    // ANCHOR: test_momentum
    #[test]
    fn the_momentum_is_that_of_the_original() {
        for case in cases(&section("docking", "composites")) {
            let members = members(case);
            let whole = Composite::new(&members);
            // All ships are in their places already, but each still has its own motion.
            let ships = cases(&case["ships"]).iter().zip(&members);
            let ships: Vec<_> = ships
                .map(|(ship, member)| {
                    let state = StateVector {
                        position: member.frame.origin,
                        velocity: vector(ship, "velocity"),
                    };
                    let turning = Turning {
                        attitude: member.frame.rotation,
                        spin: vector(ship, "spin"),
                    };
                    (member.mass, member.body, state, turning)
                })
                .collect();
            let together = Together::new(&ships);
            assert_near(together.center.position, whole.center.into(), 1e-12);
            // The original divides by the diagonal, and we by the whole tensor.
            let diagonal = whole.inertia_for(&Frame::default());
            let theirs = together.momentum / whole.mass / diagonal;
            assert_near(theirs, numbers(&case["spin"]), 1e-11);
            let turning = whole.turning(DQuat::IDENTITY, together.momentum);
            let back = whole.tensor * turning.spin * whole.mass;
            assert_near(back, together.momentum.into(), 1e-11);

            // From here on they move as one body, and the sums are the same as before.
            let center = (together.center, turning);
            let after: Vec<_> = members
                .iter()
                .map(|member| {
                    let (state, turning) = whole.ship(center, &member.frame);
                    (member.mass, member.body, state, turning)
                })
                .collect();
            let again = Together::new(&after);
            assert_near(again.momentum, together.momentum.into(), 1e-11);
            assert_near(
                again.center.velocity,
                together.center.velocity.into(),
                1e-12,
            );
            let first = (after[0].2, after[0].3);
            let (state, _) = whole.from_first(first);
            assert_near(state.velocity, together.center.velocity.into(), 1e-12);
        }
    }
    // ANCHOR_END: test_momentum

    #[test]
    fn ships_in_a_composite_move_as_in_the_original() {
        for case in cases(&section("docking", "composites")) {
            let members = members(case);
            let whole = Composite::new(&members);
            let mass = whole.mass;
            let ships = cases(&case["ships"]);
            let velocity = ships
                .iter()
                .map(|ship| vector(ship, "velocity") * number(&ship["mass"]) / mass)
                .sum();
            let state = StateVector {
                position: DVec3::ZERO,
                velocity,
            };
            let turning = Turning {
                attitude: DQuat::IDENTITY,
                spin: vector(case, "spin"),
            };
            for (ship, member) in ships.iter().zip(&members) {
                let (state, turning) = whole.ship((state, turning), &member.frame);
                assert_near(state.velocity, numbers(&ship["new_velocity"]), 1e-12);
                assert_near(turning.spin, numbers(&ship["new_spin"]), 1e-12);
            }
        }
    }

    // ANCHOR: test_principal
    #[test]
    fn principal_axes_leave_nothing_beside_the_diagonal() {
        let axes = turn(DVec3::new(0.3, -1.1, 0.7));
        for diagonal in [
            [1.0, 2.0, 3.0],
            [559.0, 395.0, 290.0],
            [5.0, 5.0, 2.0],
            [4.0; 3],
        ] {
            let diagonal = DVec3::from(diagonal);
            let turned = DMat3::from_quat(axes);
            let tensor = turned * DMat3::from_diagonal(diagonal) * turned.transpose();
            let (found, axes) = principal_axes(tensor);
            // The order can be another one.
            let sorted = |numbers: DVec3| {
                let mut numbers = numbers.to_array();
                numbers.sort_by(f64::total_cmp);
                numbers
            };
            assert_near(sorted(found), sorted(diagonal), 1e-14);
            for (axis, inertia) in DVec3::AXES.into_iter().zip(found.to_array()) {
                let axis = axes * axis;
                assert_near(tensor * axis, (axis * inertia).into(), 1e-13);
            }
        }
    }
    // ANCHOR_END: test_principal
}
