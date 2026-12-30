//! The Shuttle-A: a truck with room for six containers, and the containers.
//!
//! Port of: Src/Vessel/ShuttleA/ShuttleA.cpp, Src/Vessel/ShuttleA/ShuttleA.h,
//!   Src/Vessel/ShuttleA/ShuttleA_PL/ShuttleA_pl.cpp
//! Not ported: the name on the hull

use std::f64::consts::PI;

use glam::DVec3;

use super::{FIRE, SMOKE, foot, v};
use crate::aerodynamics::{Airfoil, Airframe, Lift, Profile};
use crate::animation::{Animation, Animations, Motion, MovingPart, Word};
use crate::contact::{Foot, Gear};
use crate::engine::Engine;
use crate::exhaust::{Flame, Jet, Puffs, Scale};
use crate::parachute::{Bag, Parachute};
use crate::vessel::{
    Attachment, Design, Device, Grapple, Group, Pod, Port, Switch, TankDesign,
    ThrusterDesign,
};

// ANCHOR: truck
/// The Shuttle-A. C++: `ShuttleA::clbkSetClassCaps`.
pub fn shuttle_a() -> Design {
    /// The speed of the exhaust in a vacuum, in m/s. C++: `ISP_P0`.
    const VACUUM: f64 = 3.3e4;
    /// The same at sea level, and that of the small thrusters. C++: `ISP`.
    const SEA_LEVEL: f64 = 3e4;
    /// The pressure at sea level, in pascals.
    const PRESSURE: f64 = 101.4e3;
    const MAIN_TANK: usize = 0;
    const SMALL_TANK: usize = 1;
    let large = |place, direction, thrust| ThrusterDesign {
        engine: Engine {
            place,
            direction,
            thrust,
            exhaust_speed: VACUUM,
            loss_in_air: (1.0 - SEA_LEVEL / VACUUM) / PRESSURE,
        },
        tank: Some(MAIN_TANK),
    };
    let small = |place, direction, thrust| ThrusterDesign {
        engine: Engine {
            place,
            direction,
            thrust,
            exhaust_speed: SEA_LEVEL,
            loss_in_air: 0.0,
        },
        tank: Some(SMALL_TANK),
    };
    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    // Two thrusters in front and two behind, or two on each side.
    let four = |arm: DVec3, one: DVec3| {
        [(arm, one), (-arm, -one), (arm, -one), (-arm, one)]
            .map(|(place, direction)| small(place, direction, 4500.0))
    };
    // The thrusters on the sides are above and below their arms.
    let side = |x: f64, up: f64| small(v(x, -up * 0.615_54, 0.0), y * up, 4500.0);

    let mut thrusters = vec![
        large(v(-1.7598, 0.0, -13.8705), z, 2_128_720.0 / 2.0),
        large(v(1.7598, 0.0, -13.8705), z, 2_128_720.0 / 2.0),
        large(v(0.0, -1.490_16, 13.0), y, 1_489_950.0 / 2.0),
        large(v(0.0, -1.490_16, -13.0), y, 1_489_950.0 / 2.0),
        // The pods brake if nobody turns them.
        large(v(-POD, 0.0, 0.0), -z, 770_000.0 / 2.0),
        large(v(POD, 0.0, 0.0), -z, 770_000.0 / 2.0),
        side(-ARM, -1.0),
        side(ARM, 1.0),
        side(-ARM, 1.0),
        side(ARM, -1.0),
    ];
    thrusters.extend(four(z * 15.0, y));
    thrusters.extend(four(z * 15.0, x));
    thrusters.extend([z, -z].map(|ahead| small(DVec3::ZERO, ahead, 9000.0)));
    Design {
        size: 17.0,
        empty_mass: 13_000.0,
        inertia: Some(v(86.6, 89.8, 5.5)),
        damping: 20.0,
        tanks: vec![TankDesign::new(71_500.0), TankDesign::new(2700.0)],
        thrusters,
        groups: vec![
            (Group::Main, vec![0, 1]),
            (Group::Hover, vec![2, 3]),
            (Group::Pods, vec![4, 5]),
            (Group::BankLeft, vec![6, 7]),
            (Group::BankRight, vec![8, 9]),
            (Group::PitchUp, vec![10, 11]),
            (Group::PitchDown, vec![12, 13]),
            (Group::Up, vec![10, 13]),
            (Group::Down, vec![11, 12]),
            (Group::YawRight, vec![14, 15]),
            (Group::YawLeft, vec![16, 17]),
            (Group::Right, vec![14, 17]),
            (Group::Left, vec![15, 16]),
            (Group::Forward, vec![18]),
            (Group::Back, vec![19]),
        ],
        // ANCHOR: mounts
        // Which engine sits on which moving part, and how the pilot turns these parts.
        mounts: vec![(4, LEFT_POD), (5, RIGHT_POD)],
        pods: [LEFT_POD, RIGHT_POD]
            .map(|animation| Pod {
                animation,
                angle: PI,
                speed: 0.2,
                hand: 0.4,
            })
            .into(),
        // ANCHOR_END: mounts
        ports: vec![Port {
            place: v(0.0, 0.0, 18.677),
            direction: z,
            up: y,
            channel: None,
        }],
        attachments: holds(),
        feels_loads: true,
        grapple: Some(Grapple {
            reach: 0.6,
            alignment: 0.9,
        }),
        meshes: vec![("ShuttleA/ShuttleA".to_owned(), DVec3::ZERO)],
        animations: animations(),
        switches: switches(),
        flames: flames(),
        jets: jets(),
        airframe: airframe(),
        gear: skids(0.0),
        belly: Some(skids(0.555)),
        camera: v(-0.575, 2.4, 15.9),
        transponder: Some(0),
        ..Design::default()
    }
}

/// How far the pods and the small thrusters on the sides are from the middle, in meters.
const POD: f64 = 6.972_15;
const ARM: f64 = 6.011_39;
// ANCHOR_END: truck

// ANCHOR: holds
/// Six places for containers, three on each side. C++: `payload_attachment`.
#[expect(clippy::approx_constant, reason = "it is a place, and not a circle")]
fn holds() -> Vec<Attachment> {
    let hold = |[x, z]: [f64; 2]| Attachment {
        to_parent: false,
        place: v(x, 0.0, z),
        direction: -DVec3::Z,
        up: DVec3::Y,
        name: "SH".to_owned(),
        is_loose: false,
        part: None,
    };
    let sides = [1.76, -1.76].into_iter();
    sides
        .flat_map(|x| [6.28, -1.28, -6.6].map(|z| hold([x, z])))
        .collect()
}
// ANCHOR_END: holds

// ANCHOR: skids
/// The four ends of its skids, raised by some meters, and the corners of its hull.
/// C++: `tdvtx`.
// DIVERGES: the original gives one coefficient of friction to each of them. For the first
// three it counts to the side only, and these skids slide ahead as if on ice.
fn skids(raised: f64) -> Gear {
    let skid = |[x, z]: [f64; 2], stiffness: f64| {
        let spring = [stiffness, stiffness / 10.0];
        foot([x, -3.05 + raised, z], spring, [3.0; 2])
    };
    let legs = [
        skid([-3.0, 12.5], 3.5e6),
        skid([-3.0, -13.5], 3e6),
        skid([3.0, -13.5], 3e6),
        skid([3.0, 12.5], 3.5e6),
    ];
    let hull = [
        [7.7, 0.0, -0.4],
        [1.5, 3.0, 13.5],
        [1.3, 2.8, 17.0],
        [1.8, 0.0, 18.3],
        [1.9, 2.2, -13.8],
        [3.3, 0.0, -14.9],
    ];
    let hull = hull.map(|[x, y, z]| [-x, x].map(|x| foot([x, y, z], HULL, [3.0; 2])));
    Gear::on_legs(&legs, hull.as_flattened())
}

/// The spring of a hull that is not made for this.
const HULL: [f64; 2] = [3e7, 3e6];
// ANCHOR_END: skids

/// A hull with some lift and much drag. C++: `Shuttle_MomentCoeff`.
fn airframe() -> Airframe {
    Airframe {
        cross_sections: v(132.2, 237.9, 42.4),
        turning_drag: v(0.7, 0.7, 0.3),
        airfoils: vec![Airfoil {
            lift: Lift::Vertical,
            place: DVec3::ZERO,
            chord: 8.0,
            area: 140.0,
            profile: Profile {
                table: vec![
                    [-180.0, 0.0, 0.0],
                    [-90.0, 0.0, 0.0],
                    [-30.0, -0.004, 0.0014],
                    [0.0, 0.0, 0.0],
                    [60.0, 0.008, -0.0012],
                    [90.0, 0.0, 0.0],
                    [180.0, 0.0, 0.0],
                ],
                least_drag: 0.045,
                broadside_drag: 0.4,
                aspect_ratio: 0.1,
                efficiency: 0.7,
                has_waves: true,
            }
            .into(),
        }],
        ..Airframe::default()
    }
}

/// The animations of the Shuttle-A, as indices. The pods are the first two of its moving
/// parts as well.
const LEFT_POD: usize = 0;
const RIGHT_POD: usize = 1;
const HATCH: usize = 2;
const OUTER_LOCK: usize = 3;
const INNER_LOCK: usize = 4;
const GEAR: usize = 5;

/// How fast the devices move, as parts of their way per second.
const HATCH_SPEED: f64 = 0.05;
const LOCK_SPEED: f64 = 0.1;
const GEAR_SPEED: f64 = 0.25;

/// What the pilot can open. C++: `DOCK_OPERATING_SPEED` and its neighbors.
fn switches() -> Vec<Switch> {
    [
        (Device::Gear, GEAR, GEAR_SPEED),
        (Device::NoseCone, HATCH, HATCH_SPEED),
        (Device::OuterLock, OUTER_LOCK, LOCK_SPEED),
        (Device::InnerLock, INNER_LOCK, LOCK_SPEED),
    ]
    .map(|(device, animation, speed)| Switch::new(device, animation, speed))
    .into()
}

// ANCHOR: pods
/// Everything that moves on the Shuttle-A. C++: `ShuttleA::DefineAnimations`.
fn animations() -> Animations {
    let pod = |place| Animation {
        drawn: 0.0,
        start: 0.0,
        word: Some(Word::Angle {
            word: "PODANGLE".into(),
            place,
            whole: PI,
        }),
    };
    let door = |word: &'static str, speed| Animation {
        drawn: 0.0,
        start: 0.0,
        word: Some(Word::Door {
            word: word.into(),
            speed,
            is_reversed: false,
        }),
    };
    let part = |animation, during, groups: &[usize], motion| MovingPart {
        animation,
        during,
        mesh: 0,
        groups: groups.to_vec(),
        motion,
        parent: None,
    };
    let turn = |hinge, axis, angle| Motion::Turn { hinge, axis, angle };
    let half_turn = turn(DVec3::ZERO, DVec3::X, PI);
    let whole = [0.0, 1.0];
    let mut parts = vec![
        part(LEFT_POD, whole, &[4, 5, 7, 9], half_turn),
        part(RIGHT_POD, whole, &[6, 8, 10, 11], half_turn),
        // ANCHOR_END: pods
        part(
            HATCH,
            whole,
            &[19],
            turn(v(0.0, 0.554, 18.677_401), -DVec3::X, PI),
        ),
        part(
            HATCH,
            [0.2, 1.0],
            &[18],
            turn(v(0.0, -0.554, 18.677_401), DVec3::X, PI),
        ),
        part(
            OUTER_LOCK,
            whole,
            &[20],
            turn(v(0.498_895, 0.0, 18.6131), -DVec3::Y, 0.51 * PI),
        ),
        part(
            INNER_LOCK,
            whole,
            &[3],
            turn(v(-0.4102, 0.0, 16.5474), -DVec3::Y, 0.55 * PI),
        ),
    ];
    parts.extend(legs());
    Animations {
        list: vec![
            pod(0),
            pod(1),
            door("DOCKSTATE", HATCH_SPEED),
            door("AIRLOCK", LOCK_SPEED),
            door("IAIRLOCK", LOCK_SPEED),
            // The mesh has the legs out.
            Animation {
                drawn: 1.0,
                start: 1.0,
                word: Some(Word::Door {
                    word: "GEAR".into(),
                    speed: GEAR_SPEED,
                    is_reversed: true,
                }),
            },
        ],
        parts,
    }
}

/// The skids come down on two bars at each of six places. The original describes how they
/// go up.
fn legs() -> Vec<MovingPart> {
    let part = |during, groups: &[usize], motion| MovingPart {
        animation: GEAR,
        during,
        mesh: 0,
        groups: groups.to_vec(),
        motion,
        parent: None,
    };
    [(-1.0, [30, 32, 34], 0), (1.0, [31, 33, 35], 1)]
        .into_iter()
        .flat_map(|(side, skid, next)| {
            let bar = |group: usize, x: f64, y, degrees: f64| {
                let motion = Motion::Turn {
                    hinge: v(side * x, y, 0.0),
                    axis: DVec3::Z,
                    angle: -side * degrees.to_radians(),
                };
                part([0.0, 1.0], &[group + next], motion)
            };
            [
                part(
                    [0.5, 1.0],
                    &skid,
                    Motion::Shift(v(-side * 0.194, -0.224, 0.0)),
                ),
                part(
                    [0.0, 0.5],
                    &skid,
                    Motion::Shift(v(-side * 0.091, -0.331, 0.0)),
                ),
                bar(38, 1.655, -1.942, 57.0),
                bar(25, 1.112, -1.718, 30.0),
                bar(40, 3.007, -1.942, 57.0),
                bar(27, 2.464, -1.718, 30.0),
                bar(36, 2.49, -1.942, 57.0),
                bar(23, 1.947, -1.718, 30.0),
            ]
        })
        .collect()
}

/// The flames, in the order of the engines. Those of the pods are drawn as the pods are at
/// rest.
// DIVERGES: in the original, the flames of the thrusters that bank the ship go to where
// these push it.
fn flames() -> Vec<Flame> {
    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    let flame = |thruster, place, direction, [length, width]: [f64; 2]| Flame {
        thruster,
        place,
        direction,
        length,
        width,
        flicker: 0.0,
    };
    let mut flames = vec![
        flame(0, v(-1.7598, 0.0, -16.0705), -z, [12.0, 2.0]),
        flame(1, v(1.7598, 0.0, -16.0705), -z, [12.0, 2.0]),
        flame(2, v(0.0, -2.265_335, 13.608_049), -y, [10.0, 1.0]),
        flame(3, v(0.0, -2.265_335, -12.881_75), -y, [10.0, 1.0]),
        flame(4, v(-POD, 0.0, 1.334_22), z, [6.0, 1.0]),
        flame(5, v(POD, 0.0, 1.334_22), z, [6.0, 1.0]),
    ];
    let above = |side: f64| [-0.1, 0.1].map(|z| v(side * ARM, 0.615_54, z));
    let below = |side: f64| [-0.1, 0.1].map(|z| v(side * ARM, -0.615_54, z));
    let nose = |y, z| [-0.13, 0.13].map(|x| v(x, y, z));
    let cheek = |x| [0.13, -0.13].map(|y| v(x, y, 17.87));
    let tail = |x| [-14.24, -14.03].map(|z| v(x, 0.0, z));
    const NOZZLE: [f64; 2] = [0.7, 0.08];
    const LARGER: [f64; 2] = [0.7, 0.15];
    let small = [
        (6, above(-1.0), y, NOZZLE),
        (7, below(1.0), -y, NOZZLE),
        (8, below(-1.0), -y, NOZZLE),
        (9, above(1.0), y, NOZZLE),
        (10, nose(-0.9, 17.95), -y, NOZZLE),
        (11, [-14.0, -14.23].map(|z| v(0.0, 2.25, z)), y, NOZZLE),
        (12, nose(2.03, 17.9), y, NOZZLE),
        (13, nose(-1.76, -14.1), -y, NOZZLE),
        (14, cheek(-2.18), -x, NOZZLE),
        (15, tail(3.347), x, NOZZLE),
        (16, cheek(2.18), x, NOZZLE),
        (17, tail(-3.347), -x, NOZZLE),
        (18, [ARM, -ARM].map(|x| v(x, 0.0, -1.161_02)), -z, LARGER),
        (19, [ARM, -ARM].map(|x| v(x, 0.0, 1.161_02)), z, LARGER),
    ];
    flames.extend(small.into_iter().flat_map(|(thruster, places, way, size)| {
        places.map(|place| flame(thruster, place, way, size))
    }));
    flames
}

/// The puffs of the main and the hover engines and of the pods.
fn jets() -> Vec<Jet> {
    let smoke = Puffs {
        rate: 5.0,
        spread: 0.3,
        life: 4.0,
        by_level: Scale::Root([0.0, 1.0]),
        ..SMOKE
    };
    let below = Puffs {
        size: 6.0,
        rate: 3.0,
        ..smoke
    };
    let beside = Puffs {
        size: 4.0,
        rate: 3.0,
        life: 3.0,
        ..smoke
    };
    let fire = Puffs {
        rate: 20.0,
        slowdown: 2.0,
        ..FIRE
    };
    let (y, z) = (DVec3::Y, DVec3::Z);
    [
        (0, v(0.0, 0.0, -21.0), -z, smoke),
        (0, v(-1.7598, 0.0, -16.0), -z, fire),
        (1, v(1.7598, 0.0, -16.0), -z, fire),
        (2, v(0.0, -6.0, 13.608_049), -y, below),
        (3, v(0.0, -6.0, -12.881_75), -y, below),
        (2, v(0.0, -4.0, 13.608_049), -y, fire),
        (3, v(0.0, -4.0, -12.881_75), -y, fire),
        (4, v(-POD, 0.0, 0.0), z, beside),
        (5, v(POD, 0.0, 0.0), z, beside),
    ]
    .map(|(thruster, place, direction, puffs)| Jet {
        thruster,
        place,
        direction,
        puffs,
    })
    .into()
}

// ANCHOR: container
/// A container with 20 tonnes of something, and its parachutes.
/// C++: `ShuttleA_PL::clbkSetClassCaps`.
pub fn container() -> Design {
    let hook = |place, direction, up, name: &str| Attachment {
        to_parent: true,
        place,
        direction,
        up,
        name: name.to_owned(),
        is_loose: false,
        part: None,
    };
    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    Design {
        size: 5.0,
        empty_mass: 20_000.0,
        inertia: Some(v(2.56, 2.39, 2.02)),
        ports: vec![Port {
            place: x * 2.0,
            direction: x,
            up: y,
            channel: None,
        }],
        attachments: vec![
            hook(v(-0.319, 0.0, 2.5), z, y, "SH"),
            hook(v(-0.319, 0.0, -2.5), -z, y, "SH"),
            hook(v(-0.319, 2.0, 0.0), y, x, "GS"),
        ],
        meshes: vec![("ShuttleA/ShuttleA_pl".to_owned(), DVec3::ZERO)],
        airframe: Airframe {
            cross_sections: v(17.61, 17.44, 13.09),
            turning_drag: v(0.7, 0.7, 0.3),
            // In its bag, a parachute has no drag, and the original forgets the box.
            airfoils: vec![canopy(DVec3::ZERO, [0.0, 0.0], false)],
            ..Airframe::default()
        },
        gear: corners(),
        transponder: Some(0),
        parachutes: Some(Bag {
            small: Parachute {
                airfoil: canopy(v(0.0, -2.0, 0.0), [0.005, 0.2], true),
                mesh: ("ShuttleA/ShuttleA_chpr".to_owned(), DVec3::ZERO),
            },
            large: Parachute {
                airfoil: canopy(v(0.0, -2.0, 2.0), [0.025, 0.2], false),
                mesh: ("ShuttleA/ShuttleA_chmain".to_owned(), DVec3::ZERO),
            },
        }),
        ..Design::default()
    }
}

/// A parachute as a wing: a drag coefficient, which belongs to an area of 2500 m², and the
/// largest moment. It holds the load with its lower side against the wind: −90 degrees of
/// attack. C++: `Drogue_MomentCoeff`, `Parachute_MomentCoeff`.
fn canopy(place: DVec3, [drag, moment]: [f64; 2], has_waves: bool) -> Airfoil {
    let row = |angle, part: f64| [angle, 0.0, part * moment];
    Airfoil {
        lift: Lift::Vertical,
        place,
        chord: 4.0,
        area: 2500.0,
        profile: Profile {
            table: vec![
                row(-180.0, 0.9),
                row(-90.0, 0.0),
                row(-85.0, -0.05),
                row(-75.0, -0.5),
                row(0.0, -1.0),
                row(90.0, 0.0),
                row(180.0, 1.0),
            ],
            least_drag: drag,
            broadside_drag: 0.0,
            aspect_ratio: 0.5,
            efficiency: 1.0,
            has_waves,
        }
        .into(),
    }
}
// ANCHOR_END: container

/// The eight corners of a container. It stands on the lower four.
fn corners() -> Gear {
    let corner = |[x, y, z]: [f64; 3]| foot([x, y, z], [2e5, 3e4], [5.0; 2]);
    let [below, above]: [[Foot; 4]; 2] = [-2.0, 2.0].map(|y| {
        [
            [-2.0, y, 2.5],
            [-2.0, y, -2.5],
            [2.0, y, -2.5],
            [2.0, y, 2.5],
        ]
        .map(corner)
    });
    Gear::on_legs(&below, &above)
}

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, assert_near, cases, numbers, section};

    use super::*;

    // ANCHOR: test_wings
    #[test]
    fn hull_and_parachutes_meet_the_air_as_in_the_original() {
        let hull = &shuttle_a().airframe.airfoils[0];
        let Some(Bag { small, large }) = container().parachutes else {
            panic!("a container has parachutes");
        };
        for case in cases(&section("ships", "wings")) {
            let [degrees, mach] = numbers::<2>(&case["in"]);
            let wing = match case["wing"].as_str() {
                Some("hull") => hull,
                Some("small") => &small.airfoil,
                _ => &large.airfoil,
            };
            let ours = wing.profile.at(degrees.to_radians(), mach);
            let [lift, moment, drag] = numbers(&case["out"]);
            for (ours, theirs) in
                [(ours.lift, lift), (ours.moment, moment), (ours.drag, drag)]
            {
                assert!((ours - theirs).abs() < 1e-15, "{case}: {ours}");
            }
        }
    }
    // ANCHOR_END: test_wings

    // ANCHOR: test_pods
    #[test]
    fn the_pods_push_to_where_they_point() {
        let ship = shuttle_a();
        for case in cases(&section("ships", "pods")) {
            let angles = numbers::<2>(&case["angles"]);
            let mut states = vec![0.0; ship.animations.list.len()];
            for (pod, angle) in ship.pods.iter().zip(angles) {
                states[pod.animation] = angle / pod.angle;
            }
            let changes = ship.animations.changes(&states);
            let directions = cases(&case["directions"]);
            for (&(thruster, part), direction) in ship.mounts.iter().zip(directions) {
                let at_rest = ship.thrusters[thruster].engine;
                let engine = at_rest.moved(&changes[part]);
                assert_near(engine.direction, numbers(direction), 1e-15);
                // They turn about their own place.
                assert_eq!(engine.place, at_rest.place);
            }
        }
    }
    // ANCHOR_END: test_pods

    /// The lowest point of some legs is where the ship stands.
    #[test]
    fn four_legs_share_the_weight() {
        let ship = shuttle_a();
        let weight = 87_200.0 * 9.81;
        let stance = ship.gear.stance(weight);
        // The two in front have harder springs, and they are nearer to the center.
        let sunk: Vec<_> = ship.gear.feet()[..4]
            .iter()
            .map(|foot| foot.stiffness * (-stance.up.dot(foot.place) - stance.height))
            .collect();
        let carried: f64 = sunk.iter().sum();
        // The slope makes the way of a spring a little shorter.
        assert_close(carried, weight, 1e-7);
        assert!((sunk[0] - sunk[3]).abs() < 1e-6, "{sunk:?}");
        assert!(sunk[0] > sunk[1] && sunk[1] > 0.0, "{sunk:?}");
        assert!(stance.up.distance(DVec3::Y) < 2e-3);
    }

    #[test]
    fn the_skids_come_up() {
        let animations = shuttle_a().animations;
        let mut states: Vec<_> = animations.list.iter().map(|one| one.start).collect();
        let lowest = |states: &[f64]| {
            let changes = animations.changes(states);
            animations
                .of_group(&changes, [0, 30])
                .transform_point3(v(-3.0, -3.05, 0.0))
        };
        assert_eq!(lowest(&states), v(-3.0, -3.05, 0.0));
        states[GEAR] = 0.0;
        let raised = lowest(&states);
        assert_near(raised, [-3.285, -2.495, 0.0], 1e-12);
        let belly = shuttle_a().belly.expect("other feet");
        assert_eq!(belly.feet()[0].place.y, raised.y);
    }
}
