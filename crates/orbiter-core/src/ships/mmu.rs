//! A person in a space suit, with an armchair that can fly: NASA's Manned Maneuvering Unit.
//!
//! Port of: Src/Vessel/MMU/mmu.cpp

use glam::DVec3;

use super::v;
use crate::aerodynamics::Airframe;
use crate::engine::Engine;
use crate::exhaust::Flame;
use crate::vessel::{Design, Group, Port, TankDesign, ThrusterDesign};

// ANCHOR: jets
/// Six jets in each of four corners: ahead, back, two to the middle, and two up or down.
// DIVERGES: in the original, two jets of the last corner are 4 cm too low, and whoever
// flies to the right begins to roll.
fn jets() -> impl Iterator<Item = [DVec3; 2]> {
    let corners = [[1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];
    corners.into_iter().flat_map(|[x, y]| {
        let inward = DVec3::NEG_X * x;
        let level = DVec3::NEG_Y * y;
        [
            [v(0.37 * x, 0.64 * y, -0.22), DVec3::Z],
            [v(0.37 * x, 0.64 * y, 0.22), DVec3::NEG_Z],
            [v(0.40 * x, 0.64 * y, 0.17), inward],
            [v(0.40 * x, 0.64 * y, -0.17), inward],
            [v(0.37 * x, 0.68 * y, 0.17), level],
            [v(0.37 * x, 0.68 * y, -0.17), level],
        ]
    })
}
// ANCHOR_END: jets

// ANCHOR: mmu
/// The astronaut. C++: `SetMMU`.
pub fn mmu() -> Design {
    /// In newtons and in m/s: cold nitrogen, and little of it.
    const THRUST: f64 = 1.5;
    const EXHAUST: f64 = 45.0 * 9.81;
    let engine = |[place, direction]: [DVec3; 2]| Engine {
        place,
        direction,
        thrust: THRUST,
        exhaust_speed: EXHAUST,
        loss_in_air: 0.0,
    };
    let engines: Vec<_> = jets().map(engine).collect();
    let flame = |(thruster, engine): (usize, &Engine)| Flame {
        thruster,
        place: engine.place,
        direction: -engine.direction,
        length: 0.2,
        width: 0.01,
        flicker: 0.0,
    };
    Design {
        size: 1.25,
        empty_mass: 200.0,
        inertia: Some(v(0.35, 0.13, 0.35)),
        tanks: vec![TankDesign::new(11.8)],
        flames: engines.iter().enumerate().map(flame).collect(),
        thrusters: engines
            .into_iter()
            .map(|engine| ThrusterDesign {
                engine,
                tank: Some(0),
            })
            .collect(),
        groups: [
            (Group::Forward, [0, 6, 12, 18]),
            (Group::Back, [1, 7, 13, 19]),
            (Group::PitchDown, [0, 6, 13, 19]),
            (Group::PitchUp, [1, 7, 12, 18]),
            (Group::Left, [2, 3, 14, 15]),
            (Group::Right, [8, 9, 20, 21]),
            (Group::YawLeft, [2, 9, 14, 21]),
            (Group::YawRight, [8, 3, 20, 15]),
            (Group::Down, [4, 5, 10, 11]),
            (Group::Up, [16, 17, 22, 23]),
            (Group::BankRight, [4, 5, 22, 23]),
            (Group::BankLeft, [16, 17, 10, 11]),
        ]
        .map(|(group, members)| (group, members.into()))
        .into(),
        ports: vec![Port {
            place: DVec3::Z * 0.5,
            direction: DVec3::Z,
            up: DVec3::Y,
            channel: None,
        }],
        meshes: vec![("mmu".to_owned(), v(0.0, -0.24, 0.16))],
        airframe: Airframe {
            cross_sections: v(1.64, 0.77, 1.64),
            turning_drag: v(0.7, 0.7, 1.2),
            blunt: Some(DVec3::splat(0.3)),
            ..Airframe::default()
        },
        ..Design::default()
    }
}
// ANCHOR_END: mmu
