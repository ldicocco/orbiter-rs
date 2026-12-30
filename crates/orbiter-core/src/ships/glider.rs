//! The Delta-glider: Orbiter's ship for everything.
//!
//! Port of: Src/Vessel/DeltaGlider/DeltaGlider.cpp, Src/Vessel/DeltaGlider/DeltaGlider.h,
//!   Src/Vessel/DeltaGlider/GearSubsys.cpp, Src/Vessel/DeltaGlider/DockingSubsys.cpp,
//!   Src/Vessel/DeltaGlider/AerodynSubsys.cpp, Src/Vessel/DeltaGlider/ScramSubsys.cpp,
//!   Src/Vessel/DeltaGlider/MainRetroSubsys.cpp, Src/Vessel/DeltaGlider/PressureSubsys.cpp,
//!   Src/Vessel/DeltaGlider/LightSubsys.cpp, Src/Vessel/DeltaGlider/ThermalSubsys.cpp
//! Not ported: the temperatures of 13 parts of the ship, for which the radiator would be
//!   there; main engines that tilt; hover engines that balance the ship

use glam::DVec3;

use super::{FIRE, SMOKE, foot, v};
use crate::aerodynamics::{
    AirControl, Airfoil, Airframe, ControlSurface, DragElement, Exposure, Lift, Profile,
};
use crate::animation::{Animation, Animations, Motion, MovingPart, Word};
use crate::cabin::{CabinDesign, Passage, Space};
use crate::contact::{Foot, Gear};
use crate::damage::Strength;
use crate::engine::Engine;
use crate::exhaust::{Flame, Jet, Puffs};
use crate::lamps::{Beacon, Flash, Lamp, Light, Source};
use crate::ramjet::Ramjet;
use crate::vessel::{
    Design, Device, FlightModel, Group, Need, Port, Seat, Switch, TankDesign,
    ThrusterDesign,
};

// ANCHOR: dg
/// The Delta-glider with the thrust of its complex flight model, or, with `scramjet`, the
/// DG-S, which has another tank for engines that work only in air.
pub fn delta_glider(scramjet: bool) -> Design {
    design(scramjet, FlightModel::Complex)
}

/// The same for both flight models. C++: `DeltaGlider::clbkSetClassCaps`.
pub fn design(scramjet: bool, model: FlightModel) -> Design {
    const EXHAUST: f64 = 4e4;
    const SEA_LEVEL: f64 = 101.4e3;
    const MAIN_TANK: usize = 0;
    const SMALL_TANK: usize = 1;
    // The main engines and the three below, and how much of their thrust the air at sea
    // level takes away.
    let ([main, hover], loss) = match model {
        FlightModel::Easy => ([2.0e5, 1.4e5], 0.0),
        FlightModel::Complex => ([1.6e5, 1.1e5], 0.2),
    };
    let engine = |place, direction, thrust, loss_in_air| Engine {
        place,
        direction,
        thrust,
        exhaust_speed: EXHAUST,
        loss_in_air,
    };
    let large = |place, direction, thrust| ThrusterDesign {
        engine: engine(place, direction, thrust, loss / SEA_LEVEL),
        tank: Some(MAIN_TANK),
    };
    let small = |place, direction, thrust| ThrusterDesign {
        engine: engine(place, direction, thrust, 0.0),
        tank: Some(SMALL_TANK),
    };
    let braking = v(0.0, 0.042_105_48, -0.999_113_17);
    let behind = 3.0 / 4.55 * 0.5 * hover;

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
        animations: glider_animations(),
        switches: glider_switches(),
        flames: glider_flames(),
        jets: glider_jets(),
        airframe: glider_airframe(),
        gear: glider_gear(GLIDER_WHEELS),
        belly: Some(glider_gear(GLIDER_BELLY)),
        transponder: Some(0),
        receivers: 4,
        doors: vec![(2, RETRO_DOORS), (3, RETRO_DOORS)],
        strength: Some(Strength {
            area: 190.0,
            most: 16e3,
            least: -10e3,
            pressure: 300e3,
            ailerons: AILERONS.map(|flaps| {
                flaps.concat().into_iter().map(|group| [0, group]).collect()
            }),
        }),
        cabin: Some(glider_cabin()),
        seats: glider_seats(),
        beacons: glider_beacons(scramjet),
        lights: glider_lights(),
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
        &[-1.0, 1.0].map(|x| large(v(x, 0.0, -7.7), DVec3::Z, main)),
    );
    add(
        &[(Group::Retro, &[0, 1])],
        &[-3.0, 3.0].map(|x| large(v(x, -0.236, 5.6), braking, 3.4e4)),
    );
    add(
        &[(Group::Hover, &[0, 1, 2])],
        &[
            large(v(0.0, 0.0, 3.0), DVec3::Y, hover),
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
    if scramjet {
        add_ramjets(&mut design, ramjet(model));
    }
    design
}
// ANCHOR_END: dg

// ANCHOR: ramjets
/// The engine of the DG-S that breathes. C++: `SCRAM_TEMAX` and its neighbors.
pub fn ramjet(model: FlightModel) -> Ramjet {
    let (hottest, heat, most_fuel, main) = match model {
        FlightModel::Easy => (3500.0, 3.5e8, 2.0, 2.0e5),
        FlightModel::Complex => (3200.0, 2.0e8, 3.0, 1.6e5),
    };
    Ramjet {
        intake: 1.0,
        heat,
        hottest,
        most_fuel,
        bright: 2.5 * main,
    }
}

/// Two ramjets below the tail, which push a little upward, and a tank for them. Their
/// thrust depends on the air and is computed anew for every step. In the files, they and
/// their tank come before all others.
/// C++: `ScramSubsystem::ScramSubsystem`.
fn add_ramjets(design: &mut Design, ramjet: Ramjet) {
    let (up, ahead) = 9f64.to_radians().sin_cos();
    let direction = v(0.0, up, ahead);
    design.make_room(2, 1);
    design.tanks.insert(0, TankDesign::new(2500.0));
    let engine = |x| ThrusterDesign {
        engine: Engine {
            place: v(x, -0.8, -5.6),
            direction,
            thrust: 0.0,
            exhaust_speed: 1.0,
            loss_in_air: 0.0,
        },
        tank: Some(0),
    };
    design.thrusters.splice(0..0, [-0.9, 0.9].map(engine));
    design.groups.push((Group::Ramjet, vec![0, 1]));
    // DIVERGES: in the original both jets belong to the engine on the left.
    for (thruster, x) in [(0, -1.0), (1, 1.0)] {
        design.ramjets.push((thruster, ramjet));
        design.jets.push(Jet {
            thruster,
            place: v(x, -1.1, -5.4),
            direction: -direction,
            puffs: Puffs { rate: 10.0, ..FIRE },
        });
    }
}
// ANCHOR_END: ramjets

// ANCHOR: glider_cabin
/// A cabin and an airlock, and five valves. C++: `PressureSubsystem::v_cabin`.
fn glider_cabin() -> CabinDesign {
    use Space::{Bottles, Outside, Room, Tunnel};
    let (cabin, lock) = (Room(0), Room(1));
    let supply = |room| Passage {
        ends: [Bottles, room],
        valve: 0.05,
        door: None,
    };
    let way = |ends, door, width| Passage {
        ends,
        valve: 0.2,
        door: Some((door, width)),
    };
    CabinDesign {
        rooms: vec![24.0, 4.0],
        passages: vec![
            supply(cabin),
            way([cabin, Outside], Device::Hatch, 100.0),
            way([cabin, lock], Device::InnerLock, 1000.0),
            way([lock, Tunnel], Device::OuterLock, 1000.0),
            supply(lock),
        ],
        tunnel: 2.0,
        target: 100e3,
    }
}

/// Four seats behind the pilot, and the helmets of those who sit there. C++: `PSNGR_MASS`.
fn glider_seats() -> Vec<Seat> {
    let seats = PASSENGERS.map(|[body, visor]| Seat {
        mass: 85.0,
        groups: vec![[0, body], [0, visor]],
    });
    seats.into()
}
// ANCHOR_END: glider_cabin

// ANCHOR: glider_lights
/// The lights at the ends of the wings and on the hull. C++: `beaconpos`.
fn glider_beacons(scramjet: bool) -> Vec<Beacon> {
    let red = [1.0, 0.5, 0.5];
    let green = [0.5, 1.0, 0.5];
    let white = [1.0; 3];
    let steady = |place, color| Beacon {
        lamp: Lamp::Navigation,
        place,
        color,
        size: 0.3,
        falloff: 0.4,
        flash: None,
    };
    let flashing = |lamp, place, color, [period, duration, offset]: [f64; 3]| Beacon {
        lamp,
        place,
        color,
        size: 0.55,
        falloff: 0.6,
        flash: Some(Flash {
            period,
            duration,
            offset,
        }),
    };
    let pink = [1.0, 0.6, 0.6];
    let below = if scramjet { -1.8 } else { -1.4 };
    vec![
        steady(v(-8.6, 0.0, -3.3), red),
        steady(v(8.6, 0.0, -3.3), green),
        steady(v(0.0, 0.5, -7.5), white),
        flashing(Lamp::Collision, v(0.0, 2.2, 2.0), pink, [2.0, 0.1, 0.6]),
        flashing(Lamp::Collision, v(0.0, below, 2.0), pink, [2.0, 0.1, 0.4]),
        flashing(Lamp::Strobe, v(-8.9, 2.5, -5.4), white, [1.13, 0.05, 0.2]),
        flashing(Lamp::Strobe, v(8.9, 2.5, -5.4), white, [1.13, 0.05, 0.0]),
        Beacon {
            lamp: Lamp::Port,
            size: 0.3,
            falloff: 0.6,
            ..steady(v(2.5, -0.5, 6.5), white)
        },
    ]
}

/// Two search lights, and the light of the main engines. C++: `LandDockLight::SetLight`.
fn glider_lights() -> Vec<Light> {
    let (down, ahead) = (-10f64).to_radians().sin_cos();
    let cone = |bright: f64, whole: f64| [bright.to_radians(), whole.to_radians()];
    let fire = |engine| Light {
        source: Source::Engine(engine),
        place: v(0.0, 0.0, -10.0),
        color: [0.9, 0.8, 1.0],
        range: 200.0,
        attenuation: [1e-3, 0.0, 2e-3],
        cone: None,
    };
    vec![
        Light {
            source: Source::Lamp(Lamp::Docking),
            place: v(0.3, 0.3, 8.5),
            color: [1.0; 3],
            range: 150.0,
            attenuation: [1e-3, 0.0, 1e-3],
            cone: Some((DVec3::Z, cone(30.0, 60.0))),
        },
        Light {
            source: Source::Lamp(Lamp::Landing),
            place: v(0.1, -0.3, 7.5),
            color: [1.0; 3],
            range: 5000.0,
            attenuation: [1e-3, 1e-5, 2e-7],
            cone: Some((v(0.0, down, ahead), cone(25.0, 40.0))),
        },
        fire(0),
    ]
}
// ANCHOR_END: glider_lights

// ANCHOR: dg_fire
/// The puffs of the Delta-glider: two main engines, and three below.
fn glider_jets() -> Vec<Jet> {
    let below = Puffs {
        size: 1.5,
        rate: 30.0,
        life: 0.1,
        growth: 12.0,
        ..FIRE
    };
    let back = -DVec3::Z;
    let down = -DVec3::Y;
    [
        (0, v(-1.0, 0.0, -15.0), back, SMOKE),
        (1, v(1.0, 0.0, -15.0), back, SMOKE),
        (0, v(-1.0, 0.0, -10.0), back, FIRE),
        (1, v(1.0, 0.0, -10.0), back, FIRE),
        (4, v(0.0, -4.0, 0.0), down, SMOKE),
        (4, v(0.0, -2.0, 3.0), down, below),
        (5, v(-3.0, -2.0, -4.55), down, below),
        (6, v(3.0, -2.0, -4.55), down, below),
    ]
    .map(|(thruster, place, direction, puffs)| Jet {
        thruster,
        place,
        direction,
        puffs,
    })
    .into()
}
// ANCHOR_END: dg_fire

/// The flames of the Delta-glider, in the order of its engines.
fn glider_flames() -> Vec<Flame> {
    let large = |thruster, place, direction, [length, width]: [f64; 2]| Flame {
        thruster,
        place,
        direction,
        length,
        width,
        flicker: 0.1,
    };
    let ahead = v(0.0, -0.042_105_48, 0.999_113_17);
    let mut flames = vec![
        large(0, v(-1.0, 0.0, -7.7), -DVec3::Z, [12.0, 1.0]),
        large(1, v(1.0, 0.0, -7.7), -DVec3::Z, [12.0, 1.0]),
        large(2, v(-3.0, -0.236, 5.6), ahead, [3.0, 0.4]),
        large(3, v(3.0, -0.236, 5.6), ahead, [3.0, 0.4]),
        large(4, v(0.0, -1.5, 3.0), -DVec3::Y, [6.0, 0.5]),
        large(5, v(-3.0, -1.3, -4.55), -DVec3::Y, [6.0, 0.5]),
        large(6, v(3.0, -1.3, -4.55), -DVec3::Y, [6.0, 0.5]),
    ];
    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    // Small engines: a pair of nozzles for each of them in the nose and in the tail, and
    // single ones on the sides.
    let nose = [0.6, 0.078];
    let tail = [0.79, 0.103];
    let side = [0.94, 0.122];
    let wing = [1.03, 0.134];
    let pair = |[x, y, z]: [f64; 3]| [v(-x, y, z), v(x, y, z)];
    let pairs = [
        (7, pair([0.816_081, -0.616_431, 9.594_813]), -y, nose),
        (8, pair([0.120_063, 0.409_999, -7.357_354]), y, tail),
        (9, pair([0.816_081, -0.358_57, 9.594_813]), y, nose),
        (10, pair([0.120_063, -0.409_999, -7.357_354]), -y, tail),
        (20, pair([0.817_096, -0.488_177, 9.729_635]), z, nose),
    ]
    .into_iter()
    .flat_map(|(thruster, places, direction, size)| {
        places.map(|place| (thruster, place, direction, size))
    });
    let singles = [
        (11, v(0.888_971, -0.488_177, 9.3408), x, nose),
        (12, v(-2.029_295, 0.182_903, -6.043_046), -x, side),
        (13, v(-0.888_971, -0.488_177, 9.3408), -x, nose),
        (14, v(2.029_295, 0.182_903, -6.043_046), x, side),
        (15, v(-5.121_185, -0.073_903, 0.375_386), y, wing),
        (16, v(5.121_185, -0.654_322, 0.375_386), -y, wing),
        (17, v(-5.121_185, -0.654_322, 0.375_386), -y, wing),
        (18, v(5.121_185, -0.073_903, 0.375_386), y, wing),
        (19, v(0.0, -0.228_914, -7.462_329), -z, nose),
        (19, v(0.0, 0.229, -7.462_329), -z, nose),
    ];
    let small = pairs.chain(singles);
    flames.extend(
        small.map(|(thruster, place, direction, [length, width])| Flame {
            thruster,
            place,
            direction,
            length,
            width,
            flicker: 0.0,
        }),
    );
    flames
}

// ANCHOR: dg_air
/// The wing, the fins and the rudders of the Delta-glider. C++: `VLiftCoeff`,
/// `HLiftCoeff`.
fn glider_airframe() -> Airframe {
    let surface = |control, area, place, axis, animation| ControlSurface {
        control,
        area,
        lift: 1.7,
        place,
        axis,
        animation: Some(animation),
    };
    let tail = v(0.0, 0.0, -7.2);
    let sticks_out = |animation, drag_area, place| DragElement {
        animation,
        drag_area,
        place,
        exposure: Exposure::Even,
    };
    Airframe {
        cross_sections: v(53.0, 186.9, 25.9),
        turning_drag: v(0.10, 0.13, 0.04),
        airfoils: vec![
            Airfoil {
                lift: Lift::Vertical,
                place: v(0.0, 0.0, -0.3),
                chord: 5.0,
                area: 90.0,
                profile: Profile {
                    table: vec![
                        [-180.0, 0.0, 0.0],
                        [-60.0, 0.0, 0.0],
                        [-30.0, -0.4, 0.014],
                        [-2.0, 0.0, 0.0039],
                        [15.0, 0.7, -0.006],
                        [20.0, 1.0, -0.008],
                        [25.0, 0.8, -0.010],
                        [60.0, 0.0, 0.0],
                        [180.0, 0.0, 0.0],
                    ],
                    least_drag: 0.015,
                    broadside_drag: 0.4,
                    aspect_ratio: 1.5,
                    efficiency: 0.7,
                    has_waves: true,
                }
                .into(),
            },
            Airfoil {
                lift: Lift::Horizontal,
                place: v(0.0, 0.0, -4.0),
                chord: 5.0,
                area: 15.0,
                profile: Profile {
                    table: vec![
                        [-180.0, 0.0, 0.0],
                        [-135.0, 0.3, 0.0],
                        [-90.0, 0.0, 0.0],
                        [-45.0, -0.3, 0.0],
                        [45.0, 0.3, 0.0],
                        [90.0, 0.0, 0.0],
                        [135.0, -0.3, 0.0],
                        [180.0, 0.0, 0.0],
                    ],
                    least_drag: 0.015,
                    broadside_drag: 0.0,
                    aspect_ratio: 1.5,
                    efficiency: 0.6,
                    has_waves: true,
                }
                .into(),
            },
        ],
        surfaces: vec![
            surface(AirControl::Elevator, 1.4, tail, DVec3::X, ELEVATOR),
            surface(AirControl::Rudder, 0.8, tail, DVec3::Y, RUDDER),
            surface(
                AirControl::Aileron,
                0.3,
                v(7.5, 0.0, -7.2),
                DVec3::X,
                RIGHT_AILERON,
            ),
            surface(
                AirControl::Aileron,
                0.3,
                v(-7.5, 0.0, -7.2),
                -DVec3::X,
                LEFT_AILERON,
            ),
            surface(AirControl::ElevatorTrim, 0.3, tail, DVec3::X, TRIM),
        ],
        drag_elements: vec![
            sticks_out(GEAR, 0.8, v(0.0, -1.0, 0.0)),
            sticks_out(RETRO_DOORS, 0.2, v(0.0, -0.5, 6.5)),
            sticks_out(NOSE, 3.0, v(0.0, 0.0, 8.0)),
            sticks_out(RADIATOR, 1.0, v(0.0, 1.5, -4.0)),
            sticks_out(AIR_BRAKE, 4.0, v(0.0, 0.0, -8.0)),
        ],
        ..Airframe::default()
    }
}
// ANCHOR_END: dg_air

// ANCHOR: glider_gear
/// The spring of a wheel, and that of a hull that is not made for this.
const WHEEL: [f64; 2] = [1e6, 1e5];
const HULL: [f64; 2] = [1e7, 1e5];

/// Where the Delta-glider stands with its gear down. The wheels roll easily.
/// C++: `tdvtx_geardown`.
const GLIDER_WHEELS: [Foot; 3] = [
    foot([0.0, -2.57, 10.0], WHEEL, [1.6, 0.1]),
    foot([-3.5, -2.57, -1.0], WHEEL, [3.0, 0.2]),
    foot([3.5, -2.57, -1.0], WHEEL, [3.0, 0.2]),
];

/// Where it lies without its gear, a little to one side. C++: `tdvtx_gearup`.
const GLIDER_BELLY: [Foot; 3] = [
    foot([0.0, -1.5, 9.0], HULL, [3.0; 2]),
    foot([-6.0, -0.8, -5.0], HULL, [3.0; 2]),
    foot([3.0, -1.2, -5.0], HULL, [3.0; 2]),
];

/// The same three with the ends of the wings and fins, the cabin and the nose.
fn glider_gear(legs: [Foot; 3]) -> Gear {
    let hull = [
        [-8.5, -0.3, -7.05],
        [8.5, -0.3, -7.05],
        [-8.5, -0.4, -3.0],
        [8.5, -0.4, -3.0],
        [-8.85, 2.3, -5.05],
        [8.85, 2.3, -5.05],
        [-8.85, 2.3, -7.05],
        [8.85, 2.3, -7.05],
        [0.0, 2.0, 6.2],
        [0.0, -0.6, 10.65],
    ];
    Gear::new(legs, &hull.map(|place| foot(place, HULL, [3.0; 2])))
}
// ANCHOR_END: glider_gear

/// The animations of the Delta-glider, as indices.
const GEAR: usize = 0;
const NOSE: usize = 1;
const AIR_BRAKE: usize = 2;
const ELEVATOR: usize = 3;
const RUDDER: usize = 4;
const LEFT_AILERON: usize = 5;
const RIGHT_AILERON: usize = 6;
const TRIM: usize = 7;
const RETRO_DOORS: usize = 8;
const OUTER_LOCK: usize = 9;
const INNER_LOCK: usize = 10;
const HATCH: usize = 11;
const RADIATOR: usize = 12;
const LADDER: usize = 13;

// ANCHOR: glider_switches
/// The devices of the Delta-glider. The air brake has a place to rest in the middle.
/// C++: `GEAR_OPERATING_SPEED` and its neighbors, `Airbrake::Extend`.
fn glider_switches() -> Vec<Switch> {
    let switch = Switch::new;
    vec![
        switch(Device::Gear, GEAR, 0.15),
        switch(Device::NoseCone, NOSE, 0.05),
        Switch {
            rests: vec![0.0, 0.5, 1.0],
            ..switch(Device::AirBrake, AIR_BRAKE, 0.3)
        },
        switch(Device::RetroDoors, RETRO_DOORS, 0.3),
        switch(Device::OuterLock, OUTER_LOCK, 0.1),
        switch(Device::InnerLock, INNER_LOCK, 0.1),
        switch(Device::Hatch, HATCH, 0.15),
        switch(Device::Radiator, RADIATOR, 0.02),
        Switch {
            needs: vec![Need::Follow(Device::NoseCone)],
            ..switch(Device::Ladder, LADDER, 0.1)
        },
    ]
}
// ANCHOR_END: glider_switches

/// The groups of the upper and the lower aileron on the left, and those on the right.
/// C++: `GRP_LUAileron1` and its neighbors.
const AILERONS: [[[usize; 2]; 2]; 2] = [[[30, 58], [29, 57]], [[35, 60], [36, 59]]];

/// The groups of the four passengers, and of their visors.
const PASSENGERS: [[usize; 2]; 4] = [[111, 116], [112, 117], [113, 118], [114, 119]];

// ANCHOR: glider_flaps
/// Everything that moves on the Delta-glider.
fn glider_animations() -> Animations {
    let Animations {
        mut list,
        mut parts,
    } = gear_and_nose();
    let level = Animation {
        drawn: 0.5,
        start: 0.5,
        word: None,
    };
    list.push(Animation {
        drawn: 0.0,
        start: 0.0,
        word: Some(Word::Speed("AIRBRAKE".into())),
    });
    list.extend(vec![level; 5]);
    let (doors, more) = glider_doors();
    list.extend(doors);
    parts.extend(more);
    // On each side, one flap is above the end of the wing, and one below it.
    let [[left_upper, left_lower], [right_upper, right_lower]] = AILERONS;
    let mut flap = |animation, groups: &[[usize; 2]], degrees: f64| {
        parts.push(MovingPart {
            animation,
            during: [0.0, 1.0],
            mesh: 0,
            groups: groups.concat(),
            motion: Motion::Turn {
                hinge: v(0.0, -0.4, -6.0),
                axis: DVec3::X,
                angle: degrees.to_radians(),
            },
            parent: None,
        });
    };
    flap(AIR_BRAKE, &[left_upper, right_upper], 50.0);
    flap(AIR_BRAKE, &[left_lower, right_lower], -50.0);
    let all = [left_upper, left_lower, right_upper, right_lower];
    flap(ELEVATOR, &all, 40.0);
    flap(TRIM, &all, 10.0);
    flap(LEFT_AILERON, &[left_upper, left_lower], -20.0);
    flap(RIGHT_AILERON, &[right_upper, right_lower], 20.0);
    for (groups, side) in [([31, 32], -1.0), ([33, 34], 1.0)] {
        for (animation, degrees) in [(AIR_BRAKE, side * 25.0), (RUDDER, -60.0)] {
            parts.push(MovingPart {
                animation,
                during: [0.0, 1.0],
                mesh: 0,
                groups: groups.to_vec(),
                motion: Motion::Turn {
                    hinge: v(side * 8.668, 0.958, -6.204),
                    axis: v(side * 0.143, 0.975, -0.172).normalize(),
                    angle: f64::to_radians(degrees),
                },
                parent: None,
            });
        }
    }
    Animations { list, parts }
}
// ANCHOR_END: glider_flaps

// ANCHOR: glider_doors
/// The doors, the hatch, the ladders and the radiator, all closed.
/// C++: `RetroCoverControl::RetroCoverControl` and its neighbors.
fn glider_doors() -> ([Animation; 6], Vec<MovingPart>) {
    let state = |word: &'static str| Animation {
        drawn: 0.0,
        start: 0.0,
        word: Some(Word::Speed(word.into())),
    };
    let list = [
        "RCOVER", "AIRLOCK", "IAIRLOCK", "HATCH", "RADIATOR", "LADDER",
    ]
    .map(state);

    let part = |animation, during, groups: &[usize], motion| MovingPart {
        animation,
        during,
        mesh: 0,
        groups: groups.to_vec(),
        motion,
        parent: None,
    };
    let turn = |hinge, axis: DVec3, degrees: f64| Motion::Turn {
        hinge,
        axis: axis.normalize(),
        angle: degrees.to_radians(),
    };
    let whole = [0.0, 1.0];
    let x = DVec3::X;
    let mut parts = vec![
        part(
            OUTER_LOCK,
            whole,
            &[11, 41],
            turn(v(0.0, -0.08, 9.851), x, 110.0),
        ),
        part(
            INNER_LOCK,
            whole,
            &[9, 10],
            turn(v(0.0, -0.573, 7.8), x, 85.0),
        ),
        part(
            HATCH,
            whole,
            &[12, 93],
            turn(v(0.0, 2.069, 5.038), x, 110.0),
        ),
        // The ladder to the hatch unfolds behind the seats.
        part(
            HATCH,
            [0.0, 0.25],
            &[14, 15],
            turn(v(0.0, 1.7621, 4.0959), x, -20.0),
        ),
        part(
            HATCH,
            [0.25, 0.8],
            &[15],
            turn(v(0.0, 1.1173, 4.1894), x, 180.0),
        ),
        part(
            LADDER,
            [0.0, 0.5],
            &[52, 53],
            Motion::Shift(v(0.0, 0.0, 1.1)),
        ),
        part(
            LADDER,
            [0.5, 1.0],
            &[52, 53],
            turn(v(0.0, -1.05, 9.85), x, 80.0),
        ),
    ];
    // Two doors in front of each of the two engines, one above the other.
    for (side, upper, lower) in [(-1.0, [38, 71], [37, 70]), (1.0, [40, 73], [39, 72])]
    {
        let hinge = v(side * 2.156, -0.49, 6.886);
        let above = v(side * 0.423, 0.23, -0.877);
        let below = v(side * 0.434, -0.037, -0.9);
        let mut door = |groups: &[usize], axis, degrees| {
            let motion = turn(hinge, axis, degrees);
            parts.push(part(RETRO_DOORS, whole, groups, motion));
        };
        door(&upper, above, side * -70.0);
        door(&lower, below, side * 70.0);
    }
    parts.extend(
        radiator()
            .map(|(during, groups, motion)| part(RADIATOR, during, groups, motion)),
    );
    (list, parts)
}

/// The radiator below the skin of the back: a door opens, and four panels come out and
/// unfold. Every hinge is where the movements before it have brought it.
/// C++: `RadiatorControl::RadiatorControl`.
fn radiator() -> [([f64; 2], &'static [usize], Motion); 9] {
    let turn = |hinge, axis, degrees: f64| Motion::Turn {
        hinge,
        axis,
        angle: degrees.to_radians(),
    };
    let x = DVec3::X;
    let along_the_back = v(0.0, 0.26, 0.966).normalize();
    // The axis of the outer panels has turned with the inner ones by then.
    let outer = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let slope = 0.262_92_f64;
        v(cos, sin * slope.cos(), sin * (-slope).sin())
    };
    let (left, right) = (outer(145.0), outer(-145.0));
    const UP: DVec3 = v(0.0, 0.584, -0.157);
    [
        (
            [0.0, 0.25],
            &[49, 79, 50],
            turn(v(0.0, 1.481, -3.986), x, 175.0),
        ),
        ([0.28, 0.53], &[50], turn(v(0.0, 1.91, -2.965), x, 185.0)),
        ([0.2, 0.4], &[43, 44, 45, 46, 47, 48, 55], Motion::Shift(UP)),
        (
            [0.4, 0.6],
            &[46, 47, 48],
            turn(v(0.93, 1.91, -4.211), along_the_back, -145.0),
        ),
        (
            [0.6, 0.8],
            &[43, 44, 45],
            turn(v(-0.88, 1.94, -4.211), along_the_back, 145.0),
        ),
        (
            [0.8, 0.9],
            &[45],
            turn(v(-0.91, 2.075, -4.315), left, -180.0),
        ),
        ([0.9, 1.0], &[44], turn(v(-0.91, 1.86, -5.055), left, 180.0)),
        ([0.8, 0.9], &[48], turn(v(0.91, 1.89, -4.27), right, -180.0)),
        ([0.9, 1.0], &[47], turn(v(0.91, 1.675, -5.01), right, 180.0)),
    ]
}
// ANCHOR_END: glider_doors

// ANCHOR: gear
/// The landing gear and the nose cone of the Delta-glider. The numbers of the groups are
/// those that the original's tool `meshc` finds for their labels in the mesh file.
/// C++: `GearControl::GearControl`, `NoseconeCtrl::NoseconeCtrl`.
fn gear_and_nose() -> Animations {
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
    let state = |drawn, word: &'static str| Animation {
        drawn,
        start: 0.0,
        word: Some(Word::Speed(word.into())),
    };
    Animations {
        // The mesh has the wheels out and the nose closed.
        list: vec![state(1.0, "GEAR"), state(0.0, "NOSECONE")],
        parts,
    }
}
// ANCHOR_END: gear
