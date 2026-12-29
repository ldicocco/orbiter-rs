//! The ships of the original whose descriptions are programs.
//!
//! Port of: Src/Vessel/ShuttlePB/ShuttlePB.cpp, Src/Vessel/DeltaGlider/DeltaGlider.cpp,
//!   Src/Vessel/DeltaGlider/GearSubsys.cpp, Src/Vessel/DeltaGlider/DockingSubsys.cpp,
//!   Src/Vessel/DeltaGlider/AerodynSubsys.cpp
//! Not ported: the other parts that move on the Delta-glider, its cockpit and its scramjets
//!   (Volume 4)

use glam::DVec3;

use crate::aerodynamics::{
    AirControl, Airfoil, Airframe, ControlSurface, DragElement, Lift, Profile,
};
use crate::animation::{Animation, Animations, Motion, MovingPart};
use crate::contact::{Foot, Gear};
use crate::engine::Engine;
use crate::exhaust::{Flame, Jet, Puffs, Scale};
use crate::vessel::{Design, Device, Group, Port, Switch, TankDesign, ThrusterDesign};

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
        flames: pb_flames(main, hover),
        jets: pb_jets(main, hover),
        airframe: pb_airframe(),
        gear: pb_gear(),
        camera: v(0.0, 0.8, 0.0),
        ..Design::default()
    }
}
// ANCHOR_END: pb

fn pb_flames(main: usize, hover: usize) -> Vec<Flame> {
    let flame = |thruster, place, direction| Flame {
        thruster,
        place,
        direction,
        length: 8.0,
        width: 1.0,
        flicker: 0.0,
    };
    vec![
        flame(main, v(0.0, 0.3, -4.35), -DVec3::Z),
        flame(hover, v(0.0, -1.5, 1.0), -DVec3::Y),
        flame(hover, v(0.0, -1.5, -1.0), -DVec3::Y),
    ]
}

fn pb_jets(main: usize, hover: usize) -> Vec<Jet> {
    let smoke = Puffs {
        size: 5.0,
        rate: 16.0,
        speed: 200.0,
        spread: 0.15,
        life: 1.0,
        growth: 5.0,
        slowdown: 3.0,
        ..SMOKE
    };
    let fire = Puffs {
        size: 2.0,
        rate: 20.0,
        speed: 200.0,
        spread: 0.05,
        life: 0.1,
        growth: 8.0,
        ..FIRE
    };
    let main = |z, puffs| Jet {
        thruster: main,
        place: v(0.0, 0.3, z),
        direction: -DVec3::Z,
        puffs,
    };
    let below = |y, z, puffs| Jet {
        thruster: hover,
        place: v(0.0, y, z),
        direction: -DVec3::Y,
        puffs,
    };
    let thin = Puffs { rate: 8.0, ..smoke };
    let short = Puffs {
        rate: 10.0,
        life: 0.05,
        ..fire
    };
    vec![
        main(-10.0, smoke),
        main(-5.0, fire),
        below(-3.0, 1.0, thin),
        below(-3.0, -1.0, thin),
        below(-2.0, 1.0, short),
        below(-2.0, -1.0, short),
    ]
}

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

// ANCHOR: pb_air
/// The stubby wings of the ShuttlePB. C++: `ShuttlePB::vlift`, `hlift`.
fn pb_airframe() -> Airframe {
    /// The lift every 10 degrees of attack, from −180 to 180.
    const WING: [f64; 37] = [
        -0.1, -0.5, -0.4, -0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -0.2,
        -0.6, -0.6, -0.4, 0.2, 0.5, 0.9, 0.8, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.1, 0.4, 0.5, 0.3, -0.1,
    ];
    /// The lift every 45 degrees of slip.
    const HULL: [f64; 9] = [0.0, 0.4, 0.0, -0.4, 0.0, 0.4, 0.0, -0.4, 0.0];
    let table = |lifts: &[f64], step: f64| {
        let angles = (0u32..).map(|row| -180.0 + step * f64::from(row));
        angles
            .zip(lifts)
            .map(|(angle, &lift)| [angle, lift, 0.0])
            .collect()
    };
    let aileron = |side: f64, animation| ControlSurface {
        control: AirControl::Aileron,
        area: 1.5,
        lift: 0.25,
        place: v(side, 0.0, -2.5),
        axis: v(side, 0.0, 0.0),
        animation: Some(animation),
    };
    Airframe {
        cross_sections: v(10.5, 15.0, 5.8),
        turning_drag: v(0.025, 0.025, 0.02),
        airfoils: vec![
            Airfoil {
                lift: Lift::Vertical,
                place: DVec3::ZERO,
                chord: 2.0,
                area: 2.0,
                profile: Profile {
                    table: table(&WING, 10.0),
                    least_drag: 0.03,
                    broadside_drag: 0.4,
                    aspect_ratio: 1.0,
                    efficiency: 0.5,
                },
            },
            Airfoil {
                lift: Lift::Horizontal,
                place: DVec3::ZERO,
                chord: 2.0,
                area: 1.5,
                profile: Profile {
                    table: table(&HULL, 45.0),
                    least_drag: 0.03,
                    broadside_drag: 0.0,
                    aspect_ratio: 1.5,
                    efficiency: 0.6,
                },
            },
        ],
        surfaces: vec![
            ControlSurface {
                control: AirControl::Elevator,
                area: 1.5,
                lift: 0.7,
                place: v(0.0, 0.0, -2.5),
                axis: DVec3::X,
                animation: Some(2),
            },
            aileron(1.0, 0),
            aileron(-1.0, 1),
        ],
        ..Airframe::default()
    }
}
// ANCHOR_END: pb_air

/// A foot at a place, with a spring, and its friction to the side and along its way.
const fn foot(
    [x, y, z]: [f64; 3],
    [stiffness, damping]: [f64; 2],
    [grip, roll]: [f64; 2],
) -> Foot {
    Foot {
        place: v(x, y, z),
        stiffness,
        damping,
        grip,
        roll,
    }
}

/// The three skids of the ShuttlePB, and the corners of its hull. C++: `tdvtx`.
fn pb_gear() -> Gear {
    const SPRING: [f64; 2] = [2e4, 1e3];
    let legs = [
        foot([0.0, -1.5, 2.0], SPRING, [1.6, 1.0]),
        foot([-1.0, -1.5, -1.5], SPRING, [3.0, 1.0]),
        foot([1.0, -1.5, -1.5], SPRING, [3.0, 1.0]),
    ];
    let hull = [
        [-0.5, -0.75, 3.0],
        [0.5, -0.75, 3.0],
        [-2.6, -1.1, -1.9],
        [2.6, -1.1, -1.9],
        [-1.0, 1.3, 0.0],
        [1.0, 1.3, 0.0],
        [-1.0, 1.3, -2.0],
        [1.0, 1.3, -2.0],
        [0.0, 0.3, -3.8],
    ];
    Gear::new(legs, &hull.map(|place| foot(place, SPRING, [3.0; 2])))
}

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
        animations: glider_animations(),
        switches: glider_switches(),
        flames: glider_flames(),
        jets: glider_jets(),
        airframe: glider_airframe(),
        gear: glider_gear(GLIDER_WHEELS),
        belly: Some(glider_gear(GLIDER_BELLY)),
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

// ANCHOR: dg_fire
/// White trails behind engines, which the Sun lights, as the ships of the original have
/// them. C++: `contrail`.
const SMOKE: Puffs = Puffs {
    size: 8.0,
    rate: 4.0,
    speed: 150.0,
    spread: 0.25,
    life: 3.0,
    growth: 4.0,
    slowdown: 2.0,
    glows: false,
    by_level: Scale::Root([0.0, 2.0]),
    by_air: Scale::Logarithm([1e-4, 1.0]),
};

/// Glowing gas behind the nozzle. C++: `exhaust_main`.
const FIRE: Puffs = Puffs {
    size: 2.0,
    rate: 13.0,
    speed: 150.0,
    spread: 0.1,
    life: 0.2,
    growth: 16.0,
    slowdown: 1.0,
    glows: true,
    by_level: Scale::Root([0.0, 1.0]),
    by_air: Scale::Logarithm([1e-5, 0.1]),
};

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
                },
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
                },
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
            sticks_out(NOSE, 3.0, v(0.0, 0.0, 8.0)),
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

// ANCHOR: glider_switches
/// The devices of the Delta-glider. The air brake has a place to rest in the middle.
/// C++: `GEAR_OPERATING_SPEED` and its neighbors, `Airbrake::Extend`.
fn glider_switches() -> Vec<Switch> {
    let switch = |device, animation, speed, rests: &[f64]| Switch {
        device,
        animation,
        speed,
        rests: rests.to_vec(),
    };
    vec![
        switch(Device::Gear, GEAR, 0.15, &[0.0, 1.0]),
        switch(Device::NoseCone, NOSE, 0.05, &[0.0, 1.0]),
        switch(Device::AirBrake, AIR_BRAKE, 0.3, &[0.0, 0.5, 1.0]),
    ]
}
// ANCHOR_END: glider_switches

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
        word: Some("AIRBRAKE"),
    });
    list.extend([level; 5]);
    // On each side, one flap is above the end of the wing, and one below it.
    let [left_upper, left_lower] = [[30, 58], [29, 57]];
    let [right_upper, right_lower] = [[35, 60], [36, 59]];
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

    /// The flames of a group turn or move a ship as its engines do.
    #[test]
    fn flames_belong_to_their_engines() {
        for ship in [shuttle_pb(), delta_glider(false), delta_glider(true)] {
            for (group, members) in &ship.groups {
                let engines =
                    members.iter().map(|&member| ship.thrusters[member].engine);
                let force: DVec3 = engines
                    .clone()
                    .map(|engine| engine.direction * engine.thrust)
                    .sum();
                let torque: DVec3 = engines
                    .map(|engine| engine.torque(engine.direction * engine.thrust))
                    .sum();
                let flames = ship.flames.iter();
                for flame in flames.filter(|flame| members.contains(&flame.thruster)) {
                    let turns = (-flame.direction).cross(flame.place).dot(torque);
                    let moves = -flame.direction.dot(force);
                    assert!(
                        if group.turns() {
                            turns > 0.0
                        } else {
                            moves > 0.0
                        },
                        "{group}: {flame:?}"
                    );
                }
            }
            let all = ship.thrusters.len();
            assert!(ship.jets.iter().all(|jet| jet.thruster < all));
            assert!(ship.flames.iter().all(|flame| flame.thruster < all));
        }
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
                    // Engines that balance leave a rounding error, which has no
                    // direction.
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
