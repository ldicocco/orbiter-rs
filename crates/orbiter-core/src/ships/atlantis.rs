//! The Space Shuttle: the orbiter Atlantis, its tank and its boosters.
//!
//! Port of: Src/Vessel/Atlantis/Atlantis/Atlantis.cpp, Src/Vessel/Atlantis/Atlantis/Atlantis.h,
//!   Src/Vessel/Atlantis/Atlantis_SRB/Atlantis_SRB.cpp,
//!   Src/Vessel/Atlantis/Atlantis_Tank/Atlantis_Tank.cpp
//! Not ported: the glow of the air around it when it comes back
//!
//! How it flies is in `ascent.rs` and `gimbal.rs`. The numbers of the smoke behind the
//! boosters are new.

use std::f64::consts::PI;

use glam::DVec3;

use super::{FIRE, SMOKE, foot, v};
use crate::aerodynamics::{
    AirControl, Airfoil, Airframe, ControlSurface, DragElement, Exposure, Lift, Profile,
};
use crate::animation::{Animation, Animations, Motion, MovingPart, Word};
use crate::contact::Gear;
use crate::engine::Engine;
use crate::exhaust::{Flame, Jet, Puffs, Scale};
use crate::vessel::{
    Attachment, Design, Device, Group, Need, Port, Role, Switch, TankDesign,
    ThrusterDesign,
};

/// The acceleration that turns a specific impulse in seconds into a speed, in m/s².
const G: f64 = 9.806_65;

/// The pressure at sea level that the original assumes for its engines, in pascals.
const PRESSURE: f64 = 101.4e3;

/// An engine whose exhaust is slower at sea level.
fn engine(
    place: DVec3,
    direction: DVec3,
    thrust: f64,
    [vacuum, sea_level]: [f64; 2],
) -> Engine {
    Engine {
        place,
        direction,
        thrust,
        exhaust_speed: vacuum,
        loss_in_air: (1.0 - sea_level / vacuum) / PRESSURE,
    }
}

// ANCHOR: orbiter
/// The orbiter, the part with wings and a crew. C++: `Atlantis::clbkSetClassCaps`.
pub fn orbiter() -> Design {
    /// The speeds of the exhaust in a vacuum and at sea level, in m/s.
    /// C++: `ORBITER_MAIN_ISP0`, `ORBITER_OMS_ISP0` and their neighbors.
    const MAIN: [f64; 2] = [453.0 * G, 363.0 * G];
    const SMALL: [f64; 2] = [316.0 * G, 316.0 * G * 0.75];
    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    // The orbiter has no propellant for its main engines. It comes from the tank below.
    let main = |place| ThrusterDesign {
        engine: engine(place, z, 2_170_732.15, MAIN),
        tank: None,
    };
    let small = |place, direction, thrust| ThrusterDesign {
        engine: engine(place, direction, thrust, SMALL),
        tank: Some(0),
    };
    let orbital = |side: f64| {
        let way = v(-side * 0.192_995_42, -0.244_955_72, 0.950_131_29);
        small(v(side * 2.6, 3.3, -12.8), way.normalize(), 26_700.0)
    };
    let mut thrusters: Vec<_> = MAIN_ENGINES.map(main).into();
    thrusters.extend([-1.0, 1.0].map(orbital));
    thrusters.extend(
        [
            (z * 15.5, y),
            (z * -15.5, -y),
            (z * 15.5, -y),
            (z * -15.5, y),
            (z * 15.5, -x),
            (z * -15.5, x),
            (z * 15.5, x),
            (z * -15.5, -x),
            (x * 2.7, y),
            (x * -2.7, -y),
            (x * -2.7, y),
            (x * 2.7, -y),
            (z * -16.0, z),
            (z * 16.0, -z),
        ]
        .map(|(place, direction)| small(place, direction, 7740.0)),
    );
    let animations = animations();
    Design {
        size: 19.6,
        empty_mass: 77_564.3,
        inertia: Some(v(78.2, 82.1, 10.7)),
        damping: 20.0,
        tanks: vec![TankDesign::new(11_284.23 + 2162.622)],
        thrusters,
        groups: vec![
            (Group::Main, vec![0, 1, 2]),
            (Group::PitchUp, vec![5, 6]),
            (Group::PitchDown, vec![7, 8]),
            (Group::Up, vec![5, 8]),
            (Group::Down, vec![7, 6]),
            (Group::YawLeft, vec![9, 10]),
            (Group::YawRight, vec![11, 12]),
            (Group::Left, vec![9, 12]),
            (Group::Right, vec![11, 10]),
            (Group::BankLeft, vec![13, 14]),
            (Group::BankRight, vec![15, 16]),
            (Group::Forward, vec![17]),
            (Group::Back, vec![18]),
        ],
        ports: vec![
            port(v(0.0, 2.4, 10.15), y, -z),
            port(v(0.0, -2.48, 8.615), -y, z),
        ],
        attachments: holds(&animations),
        feels_loads: true,
        meshes: ["Atlantis/AtlantisCockpit", "Atlantis/Atlantis"]
            .map(|mesh| (mesh.to_owned(), DVec3::ZERO))
            .into(),
        animations,
        switches: switches(),
        flames: flames(),
        airframe: airframe(),
        gear: wheels(true),
        belly: Some(wheels(false)),
        camera: v(-0.67, 2.55, 14.4),
        role: Some(Role::Orbiter),
        ..Design::default()
    }
}

/// Where the main engines are: left, right, and above. C++: `THRUSTREF_SSME0` and the two
/// after it.
const MAIN_ENGINES: [DVec3; 3] = [
    v(-1.55, -0.37, -12.5),
    v(1.55, -0.37, -12.5),
    v(0.0, 2.7, -12.5),
];

/// Which thrusters the main group has before and after the tank has left.
pub const ENGINES_OF_THE_STACK: [usize; 3] = [0, 1, 2];
/// C++: `Atlantis::th_oms`.
pub const ENGINES_IN_ORBIT: [usize; 2] = [3, 4];
/// The ports for visitors and for the tank, as indices.
pub const PORT_ABOVE: usize = 0;
/// C++: `Atlantis::hDockET`.
pub const PORT_BELOW: usize = 1;
// ANCHOR_END: orbiter

fn port(place: DVec3, direction: DVec3, up: DVec3) -> Port {
    Port {
        place,
        direction,
        up,
        channel: None,
    }
}

// ANCHOR: holds
/// The clamp in the payload bay and the hand of the arm. C++: `sat_attach`, `rms_attach`.
fn holds(animations: &Animations) -> Vec<Attachment> {
    let hand = animations.parts.iter();
    let hand = hand
        .into_iter()
        .position(|part| part.animation == WRIST_ROLL);
    let hold = |place, direction, up, name: &str, is_loose, part| Attachment {
        to_parent: false,
        place,
        direction,
        up,
        name: name.to_owned(),
        is_loose,
        part,
    };
    let (y, z) = (DVec3::Y, DVec3::Z);
    vec![
        hold(DVec3::ZERO, y, z, "X", false, None),
        hold(v(-2.26, 1.71, -6.5), -z, y, "G", true, hand),
    ]
}
/// The holds, as indices.
pub const CLAMP: usize = 0;
/// C++: `Atlantis::rms_attach`.
pub const HAND: usize = 1;
// ANCHOR_END: holds

/// The wheels while they are out, or the belly in their place, and the corners of the hull.
/// C++: `Atlantis::SetGearParameters`.
// DIVERGES: for most of these points the original gives one coefficient of friction
// only. It counts to the side, and a shuttle on its belly slides ahead as if on ice.
fn wheels(are_out: bool) -> Gear {
    const SPRING: [f64; 2] = [1e8, 1e6];
    let legs = if are_out {
        [
            foot([0.0, -3.95, 17.5], SPRING, [1.6, 0.1]),
            foot([-3.96, -5.5, -3.2], SPRING, [3.0, 0.2]),
            foot([3.96, -5.5, -3.2], SPRING, [3.0, 0.2]),
        ]
    } else {
        [[0.0, -2.2, 16.75], [-3.96, -2.7, -3.2], [3.96, -2.7, -3.2]]
            .map(|place| foot(place, SPRING, [3.0; 2]))
    };
    let hull = [
        [-11.9, -2.1, -10.0],
        [11.9, -2.1, -10.0],
        [-11.3, -2.1, -6.0],
        [11.3, -2.1, -6.0],
        [-2.95, -2.0, -14.35],
        [2.95, -2.0, -14.35],
        [-1.9, -1.0, -14.8],
        [1.9, -1.0, -14.8],
        [0.0, 11.2, -16.4],
        [0.0, 11.3, -14.0],
        [0.0, -0.9, 20.6],
    ];
    Gear::new(legs, &hull.map(|place| foot(place, SPRING, [3.0; 2])))
}

// ANCHOR: air
/// A glider with a glide ratio of four and a half. C++: `Atlantis::CreateAirfoils`.
fn airframe() -> Airframe {
    /// The lift every 15 degrees of attack, from −180 to 180. C++: `VLiftCoeff`.
    const WING: [f64; 25] = [
        0.1, 0.17, 0.2, 0.2, 0.17, 0.1, 0.0, -0.11, -0.24, -0.38, -0.5, -0.5, -0.02,
        0.6355, 0.63, 0.46, 0.28, 0.13, 0.0, -0.16, -0.26, -0.29, -0.24, -0.1, 0.1,
    ];
    /// The moment at the same angles.
    const MOMENT: [f64; 25] = [
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.002, 0.004, 0.0025, 0.0012, 0.0,
        -0.0012, -0.0007, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ];
    /// The push to the side every 22.5 degrees of slip. C++: `HLiftCoeff`.
    const FIN: [f64; 17] = [
        0.0, 0.2, 0.3, 0.2, 0.0, -0.2, -0.3, -0.2, 0.0, 0.2, 0.3, 0.2, 0.0, -0.2, -0.3,
        -0.2, 0.0,
    ];
    let table = |step: f64, lifts: &[f64], moments: &[f64]| {
        let angles = (0u32..).map(|row| -180.0 + step * f64::from(row));
        let rows = angles.zip(lifts).zip(moments);
        rows.map(|((angle, &lift), &moment)| [angle, lift, moment])
            .collect()
    };
    let airfoil = |lift, z, area, table, least_drag, aspect_ratio| Airfoil {
        lift,
        place: DVec3::Z * z,
        chord: 20.0,
        area,
        profile: Profile {
            table,
            least_drag,
            broadside_drag: 0.0,
            aspect_ratio,
            efficiency: 0.6,
            has_waves: false,
        }
        .into(),
    };
    let surface = |control, area, place, axis, animation| ControlSurface {
        control,
        area,
        lift: 1.5,
        place,
        axis,
        animation: Some(animation),
    };
    let brake = |animation, drag_area, place, exposure| DragElement {
        animation,
        drag_area,
        place,
        exposure,
    };
    // The right door opens first.
    let door = |side: f64, from| {
        let place = v(side * 2.9, 0.0, 10.0);
        brake(DOORS, 7.0, place, Exposure::Quick { from })
    };
    let (x, y) = (DVec3::X, DVec3::Y);
    Airframe {
        cross_sections: v(234.8, 389.1, 68.2),
        turning_drag: v(0.43, 0.43, 0.29),
        airfoils: vec![
            airfoil(
                Lift::Vertical,
                -0.5,
                270.0,
                table(15.0, &WING, &MOMENT),
                0.055,
                2.266,
            ),
            airfoil(
                Lift::Horizontal,
                -4.0,
                50.0,
                table(22.5, &FIN, &[0.0; 17]),
                0.02,
                1.5,
            ),
        ],
        surfaces: vec![
            surface(AirControl::Elevator, 5.0, v(0.0, 0.0, -15.0), x, ELEVATOR),
            surface(AirControl::Rudder, 2.0, v(0.0, 3.0, -16.0), y, RUDDER),
            surface(AirControl::Aileron, 3.0, v(7.0, -0.5, -15.0), x, RIGHT),
            surface(AirControl::Aileron, 3.0, v(-7.0, -0.5, -15.0), -x, LEFT),
        ],
        drag_elements: vec![
            brake(BRAKE, 5.0, v(0.0, 7.5, -14.0), Exposure::Even),
            brake(GEAR, 2.0, v(0.0, -3.0, 0.0), Exposure::Even),
            door(1.0, 0.0),
            door(-1.0, 0.3656),
        ],
        ..Airframe::default()
    }
}
// ANCHOR_END: air

/// The animations of the orbiter, as indices.
const DOORS: usize = 0;
const RADIATORS: usize = 1;
const LATCHES: usize = 2;
const GEAR: usize = 3;
const ANTENNA: usize = 4;
const ELEVATOR: usize = 5;
const LEFT: usize = 6;
const RIGHT: usize = 7;
const RUDDER: usize = 8;
const BRAKE: usize = 9;
/// The six joints of the arm, from the shoulder to the hand. C++: `anim_arm_sy` and the
/// five after it.
pub const ARM: [usize; 6] = [10, 11, 12, 13, 14, WRIST_ROLL];
const WRIST_ROLL: usize = 15;
/// How far the main engines point down. C++: `anim_ssme`.
pub const NOZZLES: usize = 16;
/// The angle of the nozzles at the state 1. C++: `pitch_gimbal_max`.
pub const NOZZLES_DOWN: f64 = -0.2 * PI;

/// How fast the devices move, as parts of their way per second.
/// C++: `DOOR_OPERATING_SPEED` and its neighbors.
const DOORS_SPEED: f64 = 0.007_353;
const RADIATORS_SPEED: f64 = 0.025;
const LATCHES_SPEED: f64 = 0.2;
const ANTENNA_SPEED: f64 = 0.0435;
const GEAR_SPEED: f64 = 0.3;
const BRAKE_SPEED: f64 = 0.202_84;

// ANCHOR: switches
/// What the crew can open, and what must be true before. The conditions keep the radiators
/// and the antenna from hitting the doors.
/// C++: `PayloadBayOp::SetDoorAction` and its neighbors.
fn switches() -> Vec<Switch> {
    use Device::*;
    let doors_are_open = Need::Open(CargoDoors);
    let switch = |device, animation, speed, needs: &[Need]| Switch {
        needs: needs.to_vec(),
        ..Switch::new(device, animation, speed)
    };
    vec![
        switch(Gear, GEAR, GEAR_SPEED, &[]),
        switch(Speedbrake, BRAKE, BRAKE_SPEED, &[]),
        switch(
            CargoDoors,
            DOORS,
            DOORS_SPEED,
            &[Need::Closed(Antenna), Need::Closed(Radiator)],
        ),
        switch(RadiatorLatches, LATCHES, LATCHES_SPEED, &[]),
        switch(
            Radiator,
            RADIATORS,
            RADIATORS_SPEED,
            &[doors_are_open, Need::OpenToLeave(RadiatorLatches)],
        ),
        switch(Antenna, ANTENNA, ANTENNA_SPEED, &[doors_are_open]),
    ]
}
// ANCHOR_END: switches

/// Everything that moves on the orbiter. C++: `Atlantis::DefineAnimations`.
fn animations() -> Animations {
    let animation = |state, word| Animation {
        drawn: state,
        start: state,
        word,
    };
    let door = |word: &'static str, speed| {
        let word = Word::Door {
            word: word.into(),
            speed,
            is_reversed: false,
        };
        animation(0.0, Some(word))
    };
    let level = animation(0.5, None);
    let mut list = vec![
        door("CARGODOOR", DOORS_SPEED),
        door("RADIATOR", RADIATORS_SPEED),
        door("RADLATCH", LATCHES_SPEED),
        door("GEAR", GEAR_SPEED),
        door("KUBAND", ANTENNA_SPEED),
    ];
    list.extend(vec![level; 4]);
    list.push(door("SPEEDBRAKE", BRAKE_SPEED));
    // ANCHOR: arm_states
    // In the mesh file, two joints of the arm are bent a little.
    let joints = [0.5, 0.0136, 0.0123, 0.5, 0.5, 0.5].into_iter().enumerate();
    list.extend(joints.map(|(place, drawn)| Animation {
        drawn,
        start: if drawn == 0.5 { 0.5 } else { 0.0 },
        word: Some(Word::Angle {
            word: "ARM_STATUS".into(),
            place,
            whole: 1.0,
        }),
    }));
    // ANCHOR_END: arm_states
    list.push(animation(-10f64.to_radians() / NOZZLES_DOWN, None));

    let mut parts = bay();
    parts.extend(landing_gear());
    parts.extend(rudders());
    parts.extend(nozzles());
    let first = parts.len();
    parts.extend(arm(first));
    Animations { list, parts }
}

/// A part of the second mesh that turns during a part of an animation, by an angle in
/// degrees.
fn turning(
    animation: usize,
    during: [f64; 2],
    groups: &[usize],
    [hinge, axis]: [[f64; 3]; 2],
    degrees: f64,
) -> MovingPart {
    MovingPart {
        animation,
        during,
        mesh: 1,
        groups: groups.to_vec(),
        motion: Motion::Turn {
            hinge: hinge.into(),
            axis: DVec3::from(axis).normalize(),
            angle: degrees.to_radians(),
        },
        parent: None,
    }
}

const WHOLE: [f64; 2] = [0.0, 1.0];

/// The doors of the payload bay, the radiators on them, and the antenna.
fn bay() -> Vec<MovingPart> {
    const ALONG: [f64; 3] = [0.0, 0.0, 1.0];
    let right = [[2.88, 1.3, 0.0], ALONG];
    let left = [[-2.88, 1.3, 0.0], ALONG];
    vec![
        turning(DOORS, [0.0, 0.4632], &[2, 31, 51, 52], right, -175.5),
        turning(DOORS, [0.5368, 1.0], &[3, 32, 50, 53], left, 175.5),
        turning(RADIATORS, WHOLE, &[51], right, 35.5),
        turning(RADIATORS, WHOLE, &[50], left, -35.5),
        turning(
            ANTENNA,
            [0.0, 0.333],
            &[25, 33, 34],
            [[2.85, 0.85, 0.0], ALONG],
            -18.0,
        ),
        turning(
            ANTENNA,
            [0.333, 0.667],
            &[34],
            [[2.78, 1.7, 0.0], ALONG],
            -90.0,
        ),
        turning(
            ANTENNA,
            [0.667, 0.999],
            &[33, 34],
            [[2.75, 2.05, 11.47], [0.0, 1.0, 0.0]],
            -113.0,
        ),
    ]
}

/// First the doors, then the wheels.
fn landing_gear() -> Vec<MovingPart> {
    const DOOR: [f64; 2] = [0.0, 0.5];
    const WHEEL: [f64; 2] = [0.4, 1.0];
    const ACROSS: [f64; 3] = [1.0, 0.0, 0.0];
    let nose = |side: f64| [[side * 0.78, -2.15, 17.0], [0.0, 0.195, 0.981]];
    let wing = |side: f64| [[side * 4.35, -2.64, -1.69], [0.0, 0.02, 0.9]];
    let turning = |during, groups: &[usize], axis, degrees| {
        turning(GEAR, during, groups, axis, degrees)
    };
    vec![
        turning(DOOR, &[15], nose(-1.0), -60.0),
        turning(DOOR, &[18], nose(1.0), 60.0),
        turning(WHEEL, &[19, 20], [[0.0, -1.95, 17.45], ACROSS], 109.0),
        turning(DOOR, &[17], wing(1.0), 96.2),
        turning(DOOR, &[16], wing(-1.0), -96.2),
        turning(
            WHEEL,
            &[21, 22, 23, 24],
            [[0.0, -2.66, -3.68], ACROSS],
            94.5,
        ),
    ]
}

/// The flaps at the wings are elevators and ailerons at the same time, and the rudder is an
/// air brake as well: its two halves open like a book.
fn rudders() -> Vec<MovingPart> {
    let flaps = |x| [[0.0, -2.173, -8.84], [x, 0.0, 0.0]];
    let fin = |side: f64, x| [[side * 0.32, 5.77, -12.17], [x, 0.833, -0.552]];
    vec![
        turning(ELEVATOR, WHOLE, &[4, 5, 6, 7], flaps(1.0), 30.0),
        turning(LEFT, WHOLE, &[5, 7], flaps(-1.0), 10.0),
        turning(RIGHT, WHOLE, &[4, 6], flaps(1.0), 10.0),
        turning(RUDDER, WHOLE, &[26, 27], fin(0.0, -0.037), -54.2),
        turning(BRAKE, WHOLE, &[26], fin(1.0, -0.037), -49.3),
        turning(BRAKE, WHOLE, &[27], fin(-1.0, 0.037), 49.3),
    ]
}

/// The nozzles of the main engines.
fn nozzles() -> impl Iterator<Item = MovingPart> {
    let groups = [13, 12, 14].into_iter();
    groups.zip(MAIN_ENGINES).map(|(group, place)| {
        let axis = [place.into(), [-1.0, 0.0, 0.0]];
        turning(NOZZLES, WHOLE, &[group], axis, NOZZLES_DOWN.to_degrees())
    })
}

// ANCHOR: arm
/// The robot arm. Each part hangs on the one before it. The last one is only a turn around
/// the axis of the hand, and nothing is drawn for it. `first` is the index of the first.
fn arm(first: usize) -> impl Iterator<Item = MovingPart> {
    const X: [f64; 3] = [1.0, 0.0, 0.0];
    const Y: [f64; 3] = [0.0, 1.0, 0.0];
    const Z: [f64; 3] = [0.0, 0.0, 1.0];
    const SHOULDER: [f64; 3] = [-2.26, 1.7, 9.65];
    /// The groups of the mesh, a point and a direction, and an angle in degrees.
    type Joint = (&'static [usize], [[f64; 3]; 2], f64);
    let joints: [Joint; 6] = [
        (&[35], [SHOULDER, Y], -360.0),
        (&[36], [SHOULDER, X], 147.0),
        (&[37, 40, 41], [[-2.26, 1.55, 3.1], X], -162.0),
        (&[38], [[-2.26, 1.7, -3.55], X], 240.0),
        (&[39], [[-2.26, 1.7, -4.9], Y], -240.0),
        (&[], [[-2.26, 1.7, -6.5], Z], 894.0),
    ];
    let parts = ARM.into_iter().zip(joints).enumerate();
    parts.map(
        move |(number, (animation, (groups, axis, degrees)))| MovingPart {
            parent: number.checked_sub(1).map(|before| first + before),
            ..turning(animation, WHOLE, groups, axis, degrees)
        },
    )
}
// ANCHOR_END: arm

/// The flames, in the order of the engines. The small thrusters are drawn where the 44 real
/// ones are. C++: `Atlantis::CreateSSME`, `CreateOMS`, `CreateRCS`.
fn flames() -> Vec<Flame> {
    let flame = |thruster, place, direction: DVec3, [length, width]: [f64; 2]| Flame {
        thruster,
        place,
        direction: direction.normalize(),
        length,
        width,
        flicker: 0.0,
    };
    let large = MAIN_ENGINES.into_iter().enumerate();
    let mut flames: Vec<_> = large
        .map(|(thruster, place)| flame(thruster, place, -DVec3::Z, [30.0, 2.0]))
        .collect();
    flames.extend([(3, -1.0), (4, 1.0)].map(|(thruster, side)| {
        let way = v(side * 0.192_995_42, 0.244_955_72, -0.950_131_29);
        flame(thruster, v(side * 2.6, 3.3, -12.8), way, [4.0, 0.5])
    }));

    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    // Under the nose, on each side.
    let chin = |side: f64| {
        let first = if side > 0.0 { 1.60 } else { 1.55 };
        let way = v(side * 0.4339, -0.8830, -0.1793);
        [(first, -0.20, 18.78), (first + 0.08, -0.18, 18.40)]
            .map(|(x, y, z)| (v(side * x, y, z), way))
    };
    // On top of the bumps beside the fin, and below them.
    let above = |side: f64| {
        let x = if side > 0.0 { 3.43 } else { -3.46 };
        [-12.3, -12.7, -13.1].map(|z| (v(x, 3.2, z), y))
    };
    let below = |side: f64| {
        let x = if side > 0.0 { 3.15 } else { -3.1 };
        let way = v(side * 0.2844, -0.9481, -0.1422);
        [(1.55, -12.45), (1.6, -12.8), (1.65, -13.15)].map(|(y, z)| (v(x, y, z), way))
    };
    let beside = |side: f64| {
        [-12.35, -12.6, -13.0, -13.35].map(|z| (v(side * 4.0, 2.35, z), x * side))
    };
    let forehead = [(-0.4, 1.1), (0.0, 1.15), (0.4, 1.1)];
    let snout = [(0.0, 0.75), (-0.4, 0.7), (0.4, 0.7)];
    const THIN: [f64; 2] = [6.0, 0.4];
    const WIDE: [f64; 2] = [6.0, 0.8];
    /// The number of a thruster, the size of its flames, and where they are.
    type Flames = (usize, [f64; 2], Vec<(DVec3, DVec3)>);
    let small: [Flames; 14] = [
        (5, THIN, [chin(1.0), chin(-1.0)].concat()),
        (6, THIN, [above(-1.0), above(1.0)].concat()),
        (7, THIN, forehead.map(|(x, up)| (v(x, up, 18.3), y)).into()),
        (8, THIN, [below(-1.0), below(1.0)].concat()),
        (
            9,
            WIDE,
            vec![(v(1.8, -0.3, 18.0), x), (v(1.75, 0.1, 18.05), x)],
        ),
        (10, WIDE, beside(-1.0).into()),
        (
            11,
            WIDE,
            vec![(v(-1.7, -0.3, 18.0), -x), (v(-1.65, -0.1, 18.05), -x)],
        ),
        (12, WIDE, beside(1.0).into()),
        (13, THIN, [&chin(1.0)[..], &below(1.0)].concat()),
        (14, THIN, above(-1.0).into()),
        (15, THIN, [&chin(-1.0)[..], &below(-1.0)].concat()),
        (16, THIN, above(1.0).into()),
        (
            17,
            THIN,
            [-3.59, -3.27, 3.64, 3.27]
                .map(|x| (v(x, 2.8, -13.6), -z))
                .into(),
        ),
        (
            18,
            THIN,
            snout
                .map(|(x, up)| (v(x, up, 19.2), v(0.0, 0.0499, 0.9988)))
                .into(),
        ),
    ];
    flames.extend(small.into_iter().flat_map(|(thruster, size, places)| {
        places
            .into_iter()
            .map(move |(place, way)| flame(thruster, place, way, size))
    }));
    flames
}

// ANCHOR: tank
/// The large tank. It has no engines and no pilot; the orbiter drinks from it.
/// C++: `Atlantis_Tank::clbkSetClassCaps`.
pub fn tank() -> Design {
    const OXYGEN: f64 = 624_252.0;
    const HYDROGEN: f64 = 104_463.23;
    let (x, y, z) = (DVec3::X, DVec3::Y, DVec3::Z);
    Design {
        size: 24.0,
        empty_mass: 29_937.0,
        inertia: Some(v(145.6, 145.6, 10.5)),
        tanks: vec![TankDesign::new(OXYGEN + HYDROGEN)],
        ports: vec![
            port(v(0.0, 5.5, -5.0), y, z),
            port(v(-4.25, 0.0, -6.4), -x, z),
            port(v(4.25, 0.0, -6.4), x, z),
        ],
        meshes: vec![("Atlantis/Atlantis_tank".to_owned(), DVec3::ZERO)],
        airframe: Airframe {
            cross_sections: v(412.1, 411.8, 72.7),
            turning_drag: v(0.5, 0.5, 0.1),
            blunt: Some(v(1.2, 1.2, 0.2)),
            ..Airframe::default()
        },
        gear: rigid(
            [[0.0, 5.85, 3.1], [2.4, 5.1, -21.3], [-2.4, 5.1, -21.3]],
            &[
                [4.2, 0.0, -21.0],
                [2.1, -3.637, -21.0],
                [-2.1, -3.637, -21.0],
                [-4.2, 0.0, -21.0],
                [4.2, 0.0, 15.0],
                [2.1, -3.637, 15.0],
                [-2.1, -3.637, 15.0],
                [-4.2, 0.0, 15.0],
                [-2.1, 3.637, 15.0],
                [2.1, 3.637, 15.0],
                [0.0, 0.0, -23.57],
                [0.0, 0.0, 23.57],
            ],
        ),
        has_pilot: false,
        role: Some(Role::Tank),
        ..Design::default()
    }
}

/// The ports of the tank: for the orbiter, and for the left and the right booster.
pub const PORT_FOR_ORBITER: usize = 0;
/// C++: `Atlantis_Tank::pSRB`.
pub const PORTS_FOR_BOOSTERS: [usize; 2] = [1, 2];
// ANCHOR_END: tank

/// Hard points with little friction, for things that nobody wants to land.
fn rigid(legs: [[f64; 3]; 3], hull: &[[f64; 3]]) -> Gear {
    let foot = |place| foot(place, [1e9, 1e7], [0.3; 2]);
    let hull: Vec<_> = hull.iter().copied().map(foot).collect();
    Gear::new(legs.map(foot), &hull)
}

// ANCHOR: booster
/// A solid rocket. C++: `Atlantis_SRB::clbkSetClassCaps`.
pub fn booster() -> Design {
    let x = DVec3::X;
    Design {
        size: 23.0,
        empty_mass: 87_603.65,
        inertia: Some(v(154.3, 154.3, 1.83)),
        tanks: vec![TankDesign::new(501_673.161)],
        thrusters: vec![
            ThrusterDesign {
                engine: engine(DVec3::Z * -21.0, DVec3::Z, 1.41e7, [2638.89, 2368.79]),
                tank: Some(0),
            },
            // The charge that pushes it away from the tank burns for half a second. The
            // speed of its gas is not real, and the booster loses almost no propellant.
            ThrusterDesign {
                engine: engine(DVec3::Z * 3.0, -x, 3e6, [1e7; 2]),
                tank: Some(0),
            },
        ],
        groups: vec![(Group::Main, vec![0])],
        ports: vec![port(v(1.95, 0.0, 5.0), x, DVec3::Z)],
        meshes: vec![("Atlantis/Atlantis_srb".to_owned(), DVec3::ZERO)],
        flames: vec![
            Flame {
                thruster: MOTOR,
                place: DVec3::Z * -21.0,
                direction: -DVec3::Z,
                length: 16.0,
                width: 2.0,
                flicker: 0.0,
            },
            charge(-8.0),
            charge(11.0),
        ],
        jets: smoke(),
        airframe: Airframe {
            cross_sections: v(162.1, 162.1, 26.6),
            turning_drag: v(0.7, 0.7, 0.1),
            blunt: Some(v(1.4, 1.4, 0.1)),
            ..Airframe::default()
        },
        gear: ends(),
        has_pilot: false,
        role: Some(Role::Booster),
        ..Design::default()
    }
}

/// The engines of a booster: the one behind it, and the charge that pushes it to the side.
pub const MOTOR: usize = 0;
/// C++: `Atlantis_SRB::th_bolt`.
pub const CHARGE: usize = 1;
// ANCHOR_END: booster

fn charge(z: f64) -> Flame {
    Flame {
        thruster: CHARGE,
        place: v(2.1, 0.0, z),
        direction: DVec3::X,
        length: 0.7,
        width: 0.1,
        flicker: 0.0,
    }
}

/// The rims at both ends, and the tip. C++: `tdvtx`.
fn ends() -> Gear {
    let below = [
        [0.0, 2.5, -21.18],
        [2.1651, -1.25, -21.18],
        [-2.1651, -1.25, -21.18],
    ];
    let hull = [
        [2.1651, 1.25, -21.18],
        [0.0, -2.5, -21.18],
        [-2.1651, 1.25, -21.18],
        [0.0, 1.85, 18.95],
        [1.6021, -0.925, 18.95],
        [-1.6021, -0.925, 18.95],
        [1.6021, 0.925, 18.95],
        [0.0, -1.85, 18.95],
        [-1.6021, 0.925, 18.95],
        [0.0, 0.0, 23.78],
    ];
    rigid(below, &hull)
}

// ANCHOR: smoke
/// The trail of a booster, the glowing gas in it, and the gas of the charge.
///
/// The original has its numbers for the first two in a file whose author allows no copies.
/// These here are chosen by eye: puffs as wide as four boosters, which grow for eight
/// seconds.
fn smoke() -> Vec<Jet> {
    let trail = Puffs {
        size: 14.0,
        rate: 9.0,
        speed: 180.0,
        spread: 0.12,
        life: 8.0,
        growth: 12.0,
        slowdown: 2.5,
        by_level: Scale::Root([0.0, 0.5]),
        by_air: Scale::Logarithm([1e-6, 0.1]),
        ..SMOKE
    };
    let glow = Puffs {
        size: 5.0,
        rate: 30.0,
        speed: 180.0,
        spread: 0.05,
        life: 0.35,
        growth: 14.0,
        ..FIRE
    };
    let flash = Puffs {
        size: 8.0,
        rate: 20.0,
        speed: 0.0,
        spread: 0.1,
        life: 0.3,
        growth: 16.0,
        slowdown: 3.0,
        by_level: Scale::Linear([0.0, 1.0]),
        by_air: Scale::Flat,
        ..FIRE
    };
    let jet = |thruster, place, direction, puffs| Jet {
        thruster,
        place,
        direction,
        puffs,
    };
    vec![
        jet(MOTOR, DVec3::Z * -32.0, -DVec3::Z, trail),
        jet(MOTOR, DVec3::Z * -24.0, -DVec3::Z, glow),
        jet(CHARGE, DVec3::X * 2.1, DVec3::X, flash),
    ]
}
// ANCHOR_END: smoke

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_near, cases, number, numbers, section};

    use super::*;
    use crate::gimbal::Gimbal;

    #[test]
    fn the_wings_answer_as_in_the_original() {
        let [wing, fin] = <[Airfoil; 2]>::try_from(airframe().airfoils).expect("two");
        for case in cases(&section("shuttle", "wings")) {
            let angle = number(&case["angle"]).to_radians();
            for (foil, key) in [(&wing, "wing"), (&fin, "fin")] {
                let answer = foil.profile.at(angle, 0.5);
                let answer = [answer.lift, answer.moment, answer.drag];
                assert_near(answer, numbers(&case[key]), 1e-13);
            }
        }
    }

    /// The center of mass of the stack at liftoff, in the axes of the orbiter, and its
    /// mass.
    fn stack() -> (DVec3, f64) {
        let [orbiter, tank, booster] = [orbiter(), tank(), booster()];
        let full = |ship: &Design| {
            let fuel: f64 = ship.tanks.iter().map(|tank| tank.capacity).sum();
            ship.empty_mass + fuel
        };
        // The tank hangs below the orbiter, port on port, and both noses point up.
        let below = orbiter.ports[PORT_BELOW].place - tank.ports[0].place;
        let mut parts = vec![(DVec3::ZERO, full(&orbiter)), (below, full(&tank))];
        for port in PORTS_FOR_BOOSTERS {
            // The right booster hangs there the other way round.
            let side = tank.ports[port].direction.x;
            let port_of_booster = booster.ports[0].place * v(-side, 1.0, 1.0);
            let place = below + tank.ports[port].place - port_of_booster;
            parts.push((place, full(&booster)));
        }
        let mass: f64 = parts.iter().map(|(_, mass)| mass).sum();
        let center: DVec3 = parts.iter().map(|(place, mass)| *place * *mass).sum();
        (center / mass, mass)
    }

    // ANCHOR: test_balance
    #[test]
    fn at_liftoff_all_engines_push_through_the_center() {
        let (center, mass) = stack();
        // 2000 tonnes. The center is in the tank, far below the orbiter.
        assert!((2.0e6..2.1e6).contains(&mass), "{mass}");
        assert!(center.x.abs() < 1e-9 && center.y < -6.0, "{center}");
        let angle = -Gimbal::default().0.x.to_degrees();
        // The line through a booster and the center: the boosters hang beside the tank.
        let motor = orbiter().ports[PORT_BELOW].place - tank().ports[0].place;
        let below = booster().thrusters[MOTOR].engine.place.z;
        let z = motor.z + PORTS_Z - booster().ports[0].place.z + below;
        let to_center = center - v(0.0, motor.y, z);
        let wanted = to_center.y.atan2(to_center.z).to_degrees();
        assert!((-1.0..5.0).contains(&(angle + wanted)), "{angle} {wanted}");
    }
    // ANCHOR_END: test_balance

    /// Where the ports for the boosters are along the tank.
    const PORTS_Z: f64 = -6.4;

    #[test]
    fn the_engines_for_the_orbit_push_through_the_center() {
        let ship = orbiter();
        let push = |&engine: &usize| {
            let engine = ship.thrusters[engine].engine;
            engine.torque(engine.force(1.0, 0.0))
        };
        let torque: DVec3 = ENGINES_IN_ORBIT.iter().map(push).sum();
        let one = push(&ENGINES_IN_ORBIT[0]);
        assert!(torque.length() < 0.01 * 26_700.0 * 12.8, "{torque}");
        assert!(one.length() < 0.02 * 26_700.0 * 12.8, "{one}");
    }
}
