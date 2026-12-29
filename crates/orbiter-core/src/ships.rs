//! The ships of the original whose descriptions are programs.
//!
//! Port of: Src/Vessel/ShuttlePB/ShuttlePB.cpp, Src/Vessel/DeltaGlider/DeltaGlider.cpp,
//!   Src/Vessel/DeltaGlider/GearSubsys.cpp, Src/Vessel/DeltaGlider/DockingSubsys.cpp
//! Not ported: wings and rudders (Volume 3); the other parts that move on the Delta-glider,
//!   its cockpit and its scramjets (Volume 4)

use glam::DVec3;

use crate::animation::{Animation, Animations, Motion, MovingPart};
use crate::engine::Engine;
use crate::vessel::{Design, Group, Port, TankDesign, ThrusterDesign};

const fn v(x: f64, y: f64, z: f64) -> DVec3 {
    DVec3::new(x, y, z)
}

// ANCHOR: pb
/// The smallest ship. C++: `ShuttlePB::clbkSetClassCaps`.
pub fn shuttle_pb() -> Design {
    /// The speed of the exhaust, in m/s, for all engines.
    const EXHAUST: f64 = 5e4;
    let engine = |place, direction, thrust| ThrusterDesign {
        engine: Engine {
            place,
            direction,
            thrust,
            exhaust_speed: EXHAUST,
            loss_in_air: 0.0,
        },
        tank: Some(0),
    };
    let small = |place, direction| engine(place, direction, 200.0);
    let (up, down) = (DVec3::Y, -DVec3::Y);
    let (left, right) = (-DVec3::X, DVec3::X);
    let [main, hover] = [14, 15];
    Design {
        size: 3.5,
        empty_mass: 500.0,
        inertia: Some(v(2.28, 2.31, 0.79)),
        tanks: vec![TankDesign::new(750.0)],
        thrusters: vec![
            small(v(1.0, 0.0, 3.0), up),
            small(v(1.0, 0.0, 3.0), down),
            small(v(-1.0, 0.0, 3.0), up),
            small(v(-1.0, 0.0, 3.0), down),
            small(v(1.0, 0.0, -3.0), up),
            small(v(1.0, 0.0, -3.0), down),
            small(v(-1.0, 0.0, -3.0), up),
            small(v(-1.0, 0.0, -3.0), down),
            small(v(1.0, 0.0, 3.0), left),
            small(v(-1.0, 0.0, 3.0), right),
            small(v(1.0, 0.0, -3.0), left),
            small(v(-1.0, 0.0, -3.0), right),
            small(v(0.0, 0.0, -3.0), DVec3::Z),
            small(v(0.0, 0.0, 3.0), -DVec3::Z),
            engine(v(0.0, 0.0, -4.35), DVec3::Z, 3e4),
            engine(v(0.0, -1.5, 0.0), up, 1.5e4),
        ],
        groups: vec![
            (Group::Main, vec![main]),
            (Group::Hover, vec![hover]),
            (Group::PitchUp, vec![0, 2, 5, 7]),
            (Group::PitchDown, vec![1, 3, 4, 6]),
            (Group::BankLeft, vec![0, 4, 3, 7]),
            (Group::BankRight, vec![1, 5, 2, 6]),
            (Group::Up, vec![0, 4, 2, 6]),
            (Group::Down, vec![1, 5, 3, 7]),
            (Group::YawLeft, vec![8, 11]),
            (Group::YawRight, vec![9, 10]),
            (Group::Left, vec![8, 10]),
            (Group::Right, vec![9, 11]),
            (Group::Forward, vec![12]),
            (Group::Back, vec![13]),
        ],
        ports: vec![Port {
            place: v(0.0, 1.3, -1.0),
            direction: up,
            up: -DVec3::Z,
            channel: None,
        }],
        meshes: vec![("ShuttlePB".to_owned(), DVec3::ZERO)],
        animations: flaps(),
        camera: v(0.0, 0.8, 0.0),
        ..Design::default()
    }
}
// ANCHOR_END: pb

// ANCHOR: flaps
/// The two flaps of the ShuttlePB. As ailerons they move against each other, as elevators
/// together. C++: `trans_Laileron` and the three after it.
fn flaps() -> Animations {
    const LEFT: usize = 2;
    const RIGHT: usize = 3;
    let flap = |animation, group, degrees: f64| {
        let side = if group == LEFT { -1.0 } else { 1.0 };
        MovingPart {
            animation,
            during: [0.0, 1.0],
            mesh: 0,
            groups: vec![group],
            motion: Motion::Turn {
                hinge: v(side * 1.3, -0.725, -1.5),
                axis: v(side * 0.9619, -0.2735, 0.0).normalize(),
                angle: degrees.to_radians(),
            },
            parent: None,
        }
    };
    // Left aileron, right aileron, elevator: all are level in the middle.
    let level = Animation {
        drawn: 0.5,
        start: 0.5,
        word: None,
    };
    Animations {
        list: vec![level; 3],
        parts: vec![
            flap(0, LEFT, 20.0),
            flap(1, RIGHT, 20.0),
            flap(2, LEFT, -30.0),
            flap(2, RIGHT, 30.0),
        ],
    }
}
// ANCHOR_END: flaps

// ANCHOR: dg
/// The Delta-glider with the thrust of its complex flight model, or, with `scramjet`, the
/// DG-S, whose second tank belongs to engines that work only in air.
/// C++: `DeltaGlider::clbkSetClassCaps`.
pub fn delta_glider(scramjet: bool) -> Design {
    const EXHAUST: f64 = 4e4;
    const SEA_LEVEL: f64 = 101.4e3;
    const MAIN_TANK: usize = 0;
    const SMALL_TANK: usize = 1;
    // At sea level the large engines have only four fifths of their thrust.
    let engine = |place, direction, thrust, loss_in_air| Engine {
        place,
        direction,
        thrust,
        exhaust_speed: EXHAUST,
        loss_in_air,
    };
    let large = |place, direction, thrust| ThrusterDesign {
        engine: engine(place, direction, thrust, 0.2 / SEA_LEVEL),
        tank: Some(MAIN_TANK),
    };
    let small = |place, direction, thrust| ThrusterDesign {
        engine: engine(place, direction, thrust, 0.0),
        tank: Some(SMALL_TANK),
    };
    let braking = v(0.0, 0.042_105_48, -0.999_113_17);
    let behind = 3.0 / 4.55 * 0.5 * 1.1e5;

    let mut design = Design {
        size: 10.0,
        empty_mass: if scramjet { 13_000.0 } else { 11_000.0 },
        inertia: Some(v(15.5, 22.1, 7.7)),
        damping: 20.0,
        tanks: vec![
            TankDesign::new(if scramjet { 10_400.0 } else { 12_900.0 }),
            TankDesign::new(600.0),
        ],
        ports: vec![Port {
            place: v(0.0, -0.49, 10.076),
            direction: DVec3::Z,
            up: DVec3::Y,
            channel: None,
        }],
        meshes: vec![(
            String::from(if scramjet {
                "DG/deltaglider"
            } else {
                "DG/deltaglider_ns"
            }),
            DVec3::ZERO,
        )],
        animations: gear_and_nose(),
        transponder: Some(0),
        receivers: 4,
        ..Design::default()
    };
    let mut add = |groups: &[(Group, &[usize])], engines: &[ThrusterDesign]| {
        let first = design.thrusters.len();
        design.thrusters.extend(engines);
        design.groups.extend(groups.iter().map(|(group, members)| {
            let members = members.iter().map(|member| first + member).collect();
            (*group, members)
        }));
    };
    add(
        &[(Group::Main, &[0, 1])],
        &[-1.0, 1.0].map(|x| large(v(x, 0.0, -7.7), DVec3::Z, 1.6e5)),
    );
    add(
        &[(Group::Retro, &[0, 1])],
        &[-3.0, 3.0].map(|x| large(v(x, -0.236, 5.6), braking, 3.4e4)),
    );
    add(
        &[(Group::Hover, &[0, 1, 2])],
        &[
            large(v(0.0, 0.0, 3.0), DVec3::Y, 1.1e5),
            large(v(-3.0, 0.0, -4.55), DVec3::Y, behind),
            large(v(3.0, 0.0, -4.55), DVec3::Y, behind),
        ],
    );
    // Four thrusters, two in front and two behind. In opposite directions they turn the
    // ship, and in the same direction they move it.
    let four = |arm: DVec3, one: DVec3| {
        [(arm, one), (-arm, -one), (arm, -one), (-arm, one)]
            .map(|(place, direction)| small(place, direction, 2500.0))
    };
    add(
        &[
            (Group::PitchUp, &[0, 1]),
            (Group::PitchDown, &[2, 3]),
            (Group::Up, &[0, 3]),
            (Group::Down, &[2, 1]),
        ],
        &four(DVec3::Z * 8.0, DVec3::Y),
    );
    add(
        &[
            (Group::YawLeft, &[0, 1]),
            (Group::YawRight, &[2, 3]),
            (Group::Left, &[0, 3]),
            (Group::Right, &[2, 1]),
        ],
        &four(DVec3::Z * 6.0, -DVec3::X),
    );
    add(
        &[(Group::BankLeft, &[0, 1]), (Group::BankRight, &[3, 2])],
        &four(DVec3::X * 6.0, DVec3::Y),
    );
    add(
        &[(Group::Forward, &[0]), (Group::Back, &[1])],
        &[
            small(v(0.0, 0.0, -7.0), DVec3::Z, 5000.0),
            small(v(0.0, 0.0, 7.0), -DVec3::Z, 5000.0),
        ],
    );
    design
}
// ANCHOR_END: dg

// ANCHOR: gear
/// The landing gear and the nose cone of the Delta-glider. The numbers of the groups are
/// those that the original's tool `meshc` finds for their labels in the mesh file.
/// C++: `GearControl::GearControl`, `NoseconeCtrl::NoseconeCtrl`.
fn gear_and_nose() -> Animations {
    const GEAR: usize = 0;
    const NOSE: usize = 1;
    let turn =
        |animation, during, groups: &[usize], hinge, axis: DVec3, degrees: f64| {
            MovingPart {
                animation,
                during,
                mesh: 0,
                groups: groups.to_vec(),
                motion: Motion::Turn {
                    hinge,
                    axis: axis.normalize(),
                    angle: degrees.to_radians(),
                },
                parent: None,
            }
        };
    let gear = |during, groups, hinge, axis, degrees| {
        turn(GEAR, during, groups, hinge, axis, degrees)
    };
    let nose =
        |during, groups, hinge, axis| turn(NOSE, during, groups, hinge, axis, 150.0);
    let (x, z) = (DVec3::X, DVec3::Z);
    let along_the_nose = v(0.0, 0.052, 0.999);
    // The doors beside a wheel open first, let it out, and close again behind it.
    let [first, last] = [[0.0, 0.3], [0.7, 1.0]];
    let [left_door, right_door] = [-0.3, 0.3].map(|x| v(x, -1.222, 7.029));
    let [left_inner, right_inner] = [-2.175, 2.175].map(|x| v(x, -1.178, -3.438));
    let parts = vec![
        gear([0.3, 1.0], &[97, 101], v(0.0, -1.048, 8.561), x, -95.0),
        gear([0.3, 0.9], &[67, 86], v(0.0, -1.145, 8.65), x, -90.0),
        gear(first, &[68, 87], left_door, along_the_nose, -90.0),
        gear(last, &[68, 87], left_door, along_the_nose, 90.0),
        gear(first, &[69, 88], right_door, along_the_nose, 90.0),
        gear(last, &[69, 88], right_door, along_the_nose, -90.0),
        gear([0.0, 1.0], &[96, 100], v(-3.607, -1.137, -3.08), z, -90.0),
        gear([0.0, 1.0], &[95, 99], v(3.607, -1.137, -3.08), z, 90.0),
        gear(
            [0.0, 1.0],
            &[65, 66, 84, 85],
            v(-3.658, -1.239, -3.038),
            z,
            -110.0,
        ),
        gear(first, &[64, 83], left_inner, z, 90.0),
        gear(last, &[64, 83], left_inner, z, -90.0),
        gear(
            [0.0, 1.0],
            &[61, 62, 80, 81],
            v(3.658, -1.239, -3.038),
            z,
            110.0,
        ),
        gear(first, &[63, 82], right_inner, z, -90.0),
        gear(last, &[63, 82], right_inner, z, 90.0),
        nose(
            [0.01, 0.92],
            &[74, 89],
            v(-0.424, -0.066, 9.838),
            v(-1.0, -1.0, 0.0),
        ),
        nose(
            [0.02, 0.925],
            &[75, 90],
            v(0.424, -0.066, 9.838),
            v(-1.0, 1.0, 0.0),
        ),
        nose(
            [0.0, 0.91],
            &[76, 91],
            v(-0.424, -0.914, 9.838),
            v(1.0, -1.0, 0.0),
        ),
        nose(
            [0.015, 0.915],
            &[77, 92],
            v(0.424, -0.914, 9.838),
            v(1.0, 1.0, 0.0),
        ),
        MovingPart {
            animation: NOSE,
            during: [0.8, 1.0],
            mesh: 0,
            groups: vec![51],
            motion: Motion::Shift(v(0.0, 0.0, 0.06)),
            parent: None,
        },
    ];
    let state = |drawn, word| Animation {
        drawn,
        start: 0.0,
        word: Some(word),
    };
    Animations {
        // The mesh has the wheels out and the nose closed.
        list: vec![state(1.0, "GEAR"), state(0.0, "NOSECONE")],
        parts,
    }
}
// ANCHOR_END: gear

// ANCHOR: strangers
/// The meshes of ships whose modules are not ported yet. They cannot do what they should,
/// but they can be seen.
pub fn stranger(module: &str) -> Design {
    let (mesh, place) = match module.to_ascii_lowercase().as_str() {
        "atlantis" => ("Atlantis/Atlantis", DVec3::ZERO),
        "atlantis_srb" => ("Atlantis/Atlantis_SRB", DVec3::ZERO),
        "atlantis_tank" => ("Atlantis/Atlantis_tank", DVec3::ZERO),
        "dragonfly" => ("Dragonfly/Dragonfly", DVec3::ZERO),
        "mmu" => ("mmu", v(0.0, -0.24, 0.16)),
        "quadcopter" => ("Quadcopter/quadcopter", DVec3::ZERO),
        "shuttlea" => ("ShuttleA/ShuttleA", DVec3::ZERO),
        "shuttlea_pl" => ("ShuttleA/ShuttleA_pl", DVec3::ZERO),
        "solarsail" => ("SolarSail", DVec3::ZERO),
        "sphere" => ("Sphere3", DVec3::ZERO),
        _ => return Design::default(),
    };
    Design {
        meshes: vec![(mesh.to_owned(), place)],
        ..Design::default()
    }
}
// ANCHOR_END: strangers

#[cfg(test)]
mod tests {
    use super::*;

    /// Force and torque of a group with full thrust.
    fn push(design: &Design, group: Group) -> (DVec3, DVec3) {
        let (_, members) = design
            .groups
            .iter()
            .find(|(other, _)| *other == group)
            .expect("a group");
        let engines = members
            .iter()
            .map(|&member| design.thrusters[member].engine);
        engines.fold((DVec3::ZERO, DVec3::ZERO), |(force, torque), engine| {
            let push = engine.force(1.0, 0.0);
            (force + push, torque + engine.torque(push))
        })
    }

    // ANCHOR: test_groups
    #[test]
    fn every_group_does_what_its_name_says() {
        for design in [shuttle_pb(), delta_glider(false), delta_glider(true)] {
            for (group, force, torque) in [
                (Group::Main, DVec3::Z, DVec3::ZERO),
                (Group::Hover, DVec3::Y, DVec3::ZERO),
                (Group::PitchUp, DVec3::ZERO, DVec3::X),
                (Group::PitchDown, DVec3::ZERO, -DVec3::X),
                (Group::YawLeft, DVec3::ZERO, DVec3::Y),
                (Group::YawRight, DVec3::ZERO, -DVec3::Y),
                (Group::BankLeft, DVec3::ZERO, -DVec3::Z),
                (Group::BankRight, DVec3::ZERO, DVec3::Z),
                (Group::Right, DVec3::X, DVec3::ZERO),
                (Group::Left, -DVec3::X, DVec3::ZERO),
                (Group::Up, DVec3::Y, DVec3::ZERO),
                (Group::Down, -DVec3::Y, DVec3::ZERO),
                (Group::Forward, DVec3::Z, DVec3::ZERO),
                (Group::Back, -DVec3::Z, DVec3::ZERO),
            ] {
                let (pushed, turned) = push(&design, group);
                for (is, wanted) in [(pushed, force), (turned, torque)] {
                    // Engines that balance leave a rounding error, which has no direction.
                    let balanced = is.length() < 1e-9 * 1e5;
                    let is = if balanced {
                        DVec3::ZERO
                    } else {
                        is.normalize()
                    };
                    assert!(is.distance(wanted) < 1e-9, "{group:?}: {is}");
                }
            }
        }
    }
    // ANCHOR_END: test_groups

    #[test]
    fn the_retro_engines_push_through_the_center() {
        // They are below the center of mass, and therefore a little tilted.
        let (force, torque) = push(&delta_glider(false), Group::Retro);
        assert!(force.z < -6.7e4 && force.y > 0.0);
        assert!(torque.length() < 1.0, "{torque}");
    }
}
