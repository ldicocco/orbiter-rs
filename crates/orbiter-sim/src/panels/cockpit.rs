//! The virtual cockpit of the Delta-glider: what is where.
//!
//! Port of: Src/Vessel/DeltaGlider/DeltaGlider.cpp, Src/Vessel/DeltaGlider/dg_vc_anim.h,
//!   Src/Vessel/DeltaGlider/DGSwitches.cpp,
//!   Src/Vessel/DeltaGlider/AerodynSubsys.cpp, Src/Vessel/DeltaGlider/DockingSubsys.cpp,
//!   Src/Vessel/DeltaGlider/FailureSubsys.cpp, Src/Vessel/DeltaGlider/FuelMfd.cpp,
//!   Src/Vessel/DeltaGlider/GearSubsys.cpp, Src/Vessel/DeltaGlider/HoverSubsys.cpp,
//!   Src/Vessel/DeltaGlider/HudCtrl.cpp, Src/Vessel/DeltaGlider/LightSubsys.cpp,
//!   Src/Vessel/DeltaGlider/MainRetroSubsys.cpp, Src/Vessel/DeltaGlider/MfdSubsys.cpp,
//!   Src/Vessel/DeltaGlider/PressureSubsys.cpp, Src/Vessel/DeltaGlider/RcsSubsys.cpp,
//!   Src/Vessel/DeltaGlider/ScramSubsys.cpp
//! Not ported: the dials and displays for the gimbals of the main engines and for the
//!   balance of the hover engines; the ways to hold an altitude; the cooling loop; the
//!   brightness of the head-up display, and the switch that folds it away
//!
//! All places are in meters in the axes of the ship: x to the right, y up, z forward. The
//! pilot looks along z.

use std::f64::consts::PI;

use orbiter_core::autopilot::Direction;
use orbiter_core::camera::{Heading, Lean};
use orbiter_core::glam::{DVec2, DVec3, dvec3};
use orbiter_core::hud::Mode;
use orbiter_core::lamps::Lamp;
use orbiter_core::mfd::Knob;
use orbiter_core::panel::{Area, Change, Face, First, Plane};
use orbiter_core::vessel::Device;

use super::glider::tanks_shown;
use super::{
    Act, Chair, Console, Element, Form, Grip, Lights, Reading, Room, Sheet, Spot, Text,
    pair,
};
use crate::animations::Turn;
use crate::autopilots::Program;
use crate::cockpit_light::Dimmer;
use crate::displays::Side;
use crate::orders::{Dial, Order, Toggle};
use crate::pilot::{Control, Lever};

// ANCHOR: wall
/// A flat part of the cockpit on which switches sit, by the direction that goes up on it.
#[derive(Clone, Copy)]
struct Wall(DVec3);

/// Upright, for the buttons below the glass.
const PANE: Wall = Wall(DVec3::Y);
/// Around the displays, tilted by 20°.
const FRONT: Wall = Wall(dvec3(0.0, 0.93969, 0.34202));
/// Below the displays.
const LOWER: Wall = Wall(dvec3(0.0, 0.81262, 0.58280));
/// Above the head of the pilot. There, up is toward the pilot.
const OVERHEAD: Wall = Wall(dvec3(0.0, 0.25882, -0.96593));

impl Wall {
    /// The direction toward the pilot.
    fn out(self) -> DVec3 {
        let Self(up) = self;
        dvec3(0.0, up.z, -up.y)
    }

    /// An area around a place, so far in front of it.
    fn area(self, middle: DVec3, [width, height]: [f64; 2], front: f64) -> Area {
        let [right, down] = [DVec3::X * width, -self.0 * height];
        Area {
            corner: middle + self.out() * front - 0.5 * (right + down),
            right,
            down,
        }
    }
}
// ANCHOR_END: wall

/// All corners of a group.
pub(super) const ALL: std::ops::Range<usize> = 0..usize::MAX;

/// Something that turns around an axis from left to right, by so many degrees for a
/// value of
/// 1. In the file, the value is `rest`.
fn tilt(hinge: DVec3, degrees: f64, rest: f64) -> Change {
    turn([hinge, DVec3::X], degrees, rest)
}

/// The same around another axis.
pub(super) fn turn([hinge, axis]: [DVec3; 2], degrees: f64, rest: f64) -> Change {
    Change::Turn {
        hinge,
        axis,
        angle: degrees.to_radians(),
        rest,
    }
}

/// Shows another place of the picture for a lamp that is on. The way there is a part of the
/// whole picture.
fn lit(way: [f64; 2]) -> Change {
    let [off, on] = [DVec2::ZERO, way.into()];
    Change::Picture {
        from: 0.0,
        pieces: vec![off, on, on],
    }
}

/// The numbers of the mesh groups. C++: `meshres_vc.h`, which is made from the mesh.
const MAIN_LEVERS: [[usize; 2]; 2] = [[23, 34], [28, 35]];
const HOVER_LEVER: [usize; 2] = [29, 39];
const RAMJET_LEVERS: [[usize; 2]; 2] = [[30, 40], [31, 41]];
const WARNING: usize = 70;
const HORIZON: usize = 86;
const SCREENS: [usize; 2] = [88, 89];
/// The buttons to the left, to the right and below, of both displays.
const KNOBS: [[usize; 3]; 2] = [[90, 91, 92], [93, 94, 95]];
const DIALS: usize = 102;
const SMALL_BUTTONS: usize = 103;
const BUTTONS: usize = 104;
const SWITCHES: usize = 105;
const CONE_LEVER: usize = 107;
const GEAR_LEVER: usize = 108;
const UNDOCK_LEVER: usize = 109;
const BRAKE_LEVER: usize = 110;
const TRIM_WHEEL: usize = 111;
const LABEL_KNOB: usize = 113;
const LAMP_KNOB: usize = 114;
const TURNS: usize = 118;
/// The display for the propellant, with and without that for the ramjets.
const FUEL: [usize; 2] = [119, 120];
const PAPER: usize = 121;
const LAMPS: usize = 122;
const TAPES: usize = 123;
const COMPASS: usize = 124;
const BUTTON_LABELS: usize = 129;
/// A square before the pilot for renderers that draw the head-up display on it.
const HEAD_UP: usize = 132;
/// What nobody shall see: parts that the makers of the mesh have left there.
const LEFTOVERS: [usize; 17] = [
    32, 43, 44, 45, 46, 47, 48, 49, 57, 58, 59, 60, 61, 66, 67, 68, 69,
];

/// The cockpit of a glider with or without ramjets. C++: `DeltaGlider::clbkLoadVC`.
pub fn room(has_ramjets: bool) -> Room {
    let [with, without] = FUEL;
    let mut elements = instruments();
    elements.extend(controls());
    elements.extend(levers(has_ramjets));
    elements.extend(handles());
    elements.extend(flips());
    elements.extend(lights());
    elements.extend(buttons());
    elements.extend(Side::BOTH.map(knobs));
    elements.push(tanks(has_ramjets));
    elements.push(doors());
    let mut hidden = vec![HEAD_UP, if has_ramjets { without } else { with }];
    hidden.extend(LEFTOVERS);
    if !has_ramjets {
        hidden.extend(RAMJET_LEVERS.as_flattened());
    }
    Room {
        console: Console {
            mesh: Form::File("DG/deltaglider_vc"),
            screens: Side::BOTH.into_iter().zip(SCREENS).collect(),
            hidden,
            elements,
            sheets: sheets(has_ramjets),
        },
        chairs: chairs(),
        lights: Some(Lights {
            shining: [0, 11],
            lamp: dvec3(0.0, 1.65, 6.68),
        }),
        outside: Vec::new(),
    }
}

/// What nobody touches. C++: `InstrAtt`, `InstrHSI`, `InstrAOA`, `InstrVS`,
/// `AngRateIndicator`.
fn instruments() -> Vec<Element> {
    /// The distance of the layers of an instrument.
    const LAYER: f64 = 0.0005;
    let plane = |wall: Wall, center: DVec3, radius: f64| {
        let scale = radius / 108.0;
        Plane {
            center,
            right: DVec3::X * scale,
            up: wall.0 * scale,
            front: wall.out() * LAYER,
        }
    };
    let horizon = dvec3(0.0, 1.189, 7.285) + FRONT.out() * LAYER;
    let compass = dvec3(0.0, 1.00610, 7.20195);
    vec![
        Element::face(HORIZON, 0, Face::Horizon(plane(FRONT, horizon, 0.055))),
        Element::face(COMPASS, 0, Face::Compass(plane(LOWER, compass, 0.060))),
        Element::face(TAPES, 0, Face::Attack),
        Element::face(TAPES, 8, Face::AttackNumber(First::Lower)),
        Element::face(TAPES, 24, Face::Climb(First::Lower)),
        Element::face(TURNS, 0, Face::Turns),
    ]
}

/// Dials and the wheel for the trim. C++: `DGDial1`, `ElevatorTrimWheel`.
fn controls() -> [Element; 3] {
    let dial = |wall: Wall, place, dial, reading, first: usize| {
        let turns = [Order::Previous(dial), Order::Next(dial)].map(Act::Order);
        let area = wall.area(place, [0.03; 2], 0.0);
        let axis = [place, -wall.out()];
        Element::touched(pair(area.sides(), turns)).showing(
            DIALS,
            first..first + 76,
            reading,
            turn(axis, -50.0, 1.0),
        )
    };
    let hinge = dvec3(-0.331, 0.89659, 7.17448);
    let trim = [Control::Lower(Lever::Trim), Control::Raise(Lever::Trim)];
    let area = LOWER.area(hinge, [0.03, 0.11], 0.0455);
    let wheel = Element::touched(pair(area.halves(), trim.map(Act::Hold)))
        .showing(
            TRIM_WHEEL,
            ALL,
            Reading::Tooth,
            tilt(hinge, 0.06 * 180.0, 0.5),
        )
        // The mark on the scale beside it.
        .showing(
            LAMPS,
            12..15,
            Reading::Trim,
            Change::Slide {
                way: LOWER.0 * -0.032,
                rest: 0.0,
            },
        );
    [
        dial(
            FRONT,
            dvec3(-0.308, 1.09196, 7.24186),
            Dial::RudderDial,
            Reading::RudderDial,
            0,
        ),
        dial(
            PANE,
            dvec3(0.065, 1.277, 7.268),
            Dial::Thrusters,
            Reading::Thrusters,
            228,
        ),
        wheel,
    ]
}

// ANCHOR: levers
/// The levers of the engines, on a console to the left of the pilot. The first corners of
/// their areas are those near the pilot. C++: `MainRetroThrottleLevers`,
/// `HoverThrottleLever`, `ScramThrottleLever`.
fn levers(has_ramjets: bool) -> Vec<Element> {
    // From three corners of the original: near left, near right, far left.
    let area = |[left, right, far]: [DVec3; 3]| Area {
        corner: far,
        right: right - left,
        down: left - far,
    };
    let sides = |area: Area, lever, marks| {
        [[0.0, 0.0, 0.7, 1.0], [0.3, 0.0, 1.0, 1.0]].map(|part| {
            let grip = Grip {
                lever,
                engine: Some(usize::from(part[0] > 0.0)),
                marks,
            };
            (area.part(part), Act::Pull(grip))
        })
    };
    // DIVERGES: in the original a lever moves as far as the mouse. Here it goes to the
    // hand.
    let main = area([
        dvec3(-0.372, 0.918, 6.905),
        dvec3(-0.279, 0.918, 6.905),
        dvec3(-0.372, 0.885, 7.11),
    ]);
    let hover = area([
        dvec3(-0.44, 0.87, 6.81),
        dvec3(-0.35, 0.87, 6.81),
        dvec3(-0.44, 0.95, 6.91),
    ]);
    let grip = Grip {
        lever: Lever::Hover,
        engine: None,
        marks: [0.02, 0.72, 1.0, 2.0],
    };
    let show = |element: Element, groups: [usize; 2], reading, change: Change| {
        groups.into_iter().fold(element, |element, group| {
            element.showing(group, ALL, reading, change.clone())
        })
    };
    let turned = || tilt(dvec3(0.0, 0.72, 6.9856), 50.0, 0.4);
    let main = Element::touched(sides(main, Lever::Main, [0.09, 0.63, 0.68, 0.92]));
    let main = (0..).zip(MAIN_LEVERS).fold(main, |main, (engine, groups)| {
        show(main, groups, Reading::Handle(engine), turned())
    });
    let hover = show(
        Element::touched([(hover, Act::Pull(grip))]),
        HOVER_LEVER,
        Reading::Engine(Lever::Hover, 0),
        tilt(dvec3(-0.41, 0.85, 6.9226), 50.0, 0.0),
    );
    if !has_ramjets {
        return vec![main, hover];
    }
    let ramjets = area([
        dvec3(-0.45, 0.98, 6.94),
        dvec3(-0.39, 0.98, 6.94),
        dvec3(-0.45, 0.95, 7.07),
    ]);
    let ramjets = sides(ramjets, Lever::Ramjet, [0.11, 0.82, 1.0, 2.0]);
    let ramjets = Element::touched(ramjets);
    let ramjets =
        (0..)
            .zip(RAMJET_LEVERS)
            .fold(ramjets, |ramjets, (engine, groups)| {
                let reading = Reading::Engine(Lever::Ramjet, engine);
                let change = tilt(dvec3(0.0, 0.7849, 6.96), 30.0, 0.0);
                show(ramjets, groups, reading, change)
            });
    vec![main, hover, ramjets]
}
// ANCHOR_END: levers

/// The four levers on the lower panel, with their lamps. C++: `GearLever`, `NoseconeLever`,
/// `UndockLever`, `AirbrakeLever`.
fn handles() -> [Element; 4] {
    let up_and_down = |area: Area, device, [up, down]: [Turn; 2]| {
        let acts = [up, down].map(|turn| Act::Order(Order::Operate(device, turn)));
        Element::touched(pair(area.halves(), acts))
    };
    let gear = dvec3(-0.374, 0.92634, 7.20505);
    let cone = dvec3(0.374, 0.92634, 7.20505);
    let handle = |hinge, device| {
        let area = LOWER.area(hinge, [0.03, 0.1122], 0.05);
        up_and_down(area, device, [Turn::Close, Turn::Open])
    };
    let brake = dvec3(-0.315, 0.94718, 7.25322);
    let undock = dvec3(0.322, 0.9211, 7.15145);
    let above = |hinge: DVec3, height: f64| hinge + LOWER.0 * height;
    let undock_area = LOWER.area(above(undock, 0.0455), [0.035, 0.12], 0.0125);
    [
        handle(gear, Device::Gear)
            .showing(
                GEAR_LEVER,
                ALL,
                Reading::Goal(Device::Gear),
                tilt(gear, -70.0, 0.5),
            )
            .showing(
                LAMPS,
                8..10,
                Reading::Blink(Device::Gear, 1.0),
                lit([0.0, 63.0 / 1024.0]),
            ),
        handle(cone, Device::NoseCone)
            .showing(
                CONE_LEVER,
                ALL,
                Reading::Goal(Device::NoseCone),
                tilt(cone, -70.0, 0.5),
            )
            .showing(
                LAMPS,
                19..21,
                Reading::Blink(Device::NoseCone, 1.0),
                lit([0.0, 59.0 / 1024.0]),
            ),
        Element::touched([(undock_area, Act::Order(Order::Undock))])
            .showing(UNDOCK_LEVER, ALL, Reading::Hand, tilt(undock, -90.0, 0.0))
            .showing(LAMPS, 31..35, Reading::Docked, lit(SMALL_LAMP)),
        up_and_down(
            LOWER.area(above(brake, 0.02), [0.044, 0.08], 0.0803),
            Device::AirBrake,
            [Turn::Close, Turn::Open],
        )
        .showing(
            BRAKE_LEVER,
            ALL,
            Reading::Goal(Device::AirBrake),
            tilt(brake, -40.0, 0.8),
        ),
    ]
}

/// The way to the green place of the picture for small lamps.
const SMALL_LAMP: [f64; 2] = [13.0 / 1024.0, 0.0];

// ANCHOR: switches
// ANCHOR: flip
/// The switches that flip up and down. C++: `DGSwitch1`.
fn flips() -> Vec<Element> {
    let flip = |wall: Wall, place, first, orders: [Order; 2], reading| {
        let area = wall.area(place, [0.02, 0.04], 0.003);
        Element::touched(pair(area.halves(), orders.map(Act::Order))).showing(
            SWITCHES,
            first..first + 33,
            reading,
            tilt(place, 28.0, 0.0),
        )
    };
    let above = |x, row: [f64; 2], first, orders, reading| {
        flip(OVERHEAD, dvec3(x, row[0], row[1]), first, orders, reading)
    };
    // Three rows above the pilot: air, doors, lights.
    let rows = [[1.6953, 6.78479], [1.67389, 6.86471], [1.66028, 6.9155]];
    let put = |toggle| [true, false].map(|is_on| Order::Put(toggle, is_on));
    let positions = |dial| [Order::Next(dial), Order::Previous(dial)];
    let open =
        |device| [Turn::Open, Turn::Close].map(|turn| Order::Operate(device, turn));
    let close =
        |device| [Turn::Close, Turn::Open].map(|turn| Order::Operate(device, turn));

    let valves = [-0.1756, -0.14855, -0.1215, -0.09445, -0.0674].into_iter();
    let valves = valves.enumerate().map(|(valve, x)| {
        let first = 396 + 33 * valve;
        let orders = put(Toggle::Valve(valve));
        above(x, rows[0], first, orders, Reading::On(Toggle::Valve(valve)))
    });
    // ANCHOR_END: flip
    let doors = [
        (-0.14855, 297, Device::Hatch),
        (-0.1215, 330, Device::InnerLock),
        (-0.09445, 363, Device::OuterLock),
    ]
    .map(|(x, first, device)| {
        above(x, rows[1], first, open(device), Reading::Put(device))
    });
    let radiator = Device::Radiator;
    let lamp = |x, first, lamp| {
        let orders = put(Toggle::Lamp(lamp));
        above(x, rows[2], first, orders, Reading::On(Toggle::Lamp(lamp)))
    };
    let lights = [
        above(
            -0.1351,
            rows[2],
            66,
            put(Toggle::Labels),
            Reading::On(Toggle::Labels),
        ),
        above(
            -0.11031,
            rows[2],
            99,
            positions(Dial::Flood),
            Reading::Flood,
        ),
        above(
            0.10011,
            rows[2],
            165,
            positions(Dial::SearchLight),
            Reading::SearchLight,
        ),
        lamp(0.12265, 198, Lamp::Strobe),
        lamp(0.14519, 231, Lamp::Navigation),
        above(
            0.17945,
            rows[2],
            264,
            open(radiator),
            Reading::Put(radiator),
        ),
    ];
    // Two switches below come back when the hand leaves them.
    let springs = [
        (0.317, 0, 23, Device::RetroDoors),
        (0.352, 33, 27, Device::Ladder),
    ]
    .map(|(x, first, lamp, device)| {
        let place = dvec3(x, 0.87783, 7.10626);
        flip(LOWER, place, first, close(device), Reading::Hand).showing(
            LAMPS,
            lamp..lamp + 4,
            Reading::Blink(device, 1.7),
            lit(SMALL_LAMP),
        )
    });
    valves.chain(doors).chain(lights).chain(springs).collect()
}
// ANCHOR_END: switches

/// The two knobs for the light in the cockpit, and the lamp that warns.
/// C++: `InstrumentBrightnessDial`, `CockpitBrightnessDial`, `MwsButton`.
fn lights() -> [Element; 3] {
    let knob = |x, group, dimmer| {
        let place = dvec3(x, 1.65738, 6.91473);
        let area = OVERHEAD.area(place, [0.0196; 2], 0.0);
        let turns = [-0.3, 0.3].map(|pace| Act::Dim(dimmer, pace));
        Element::touched(pair(area.sides(), turns)).showing(
            group,
            ALL,
            Reading::Dimmer(dimmer),
            turn([place, -OVERHEAD.out()], -280.0, 0.5),
        )
    };
    let warning = Area {
        corner: dvec3(0.0640, 1.2297, 7.3618),
        right: DVec3::X * 0.023,
        down: dvec3(0.0, -0.0224, -0.0084),
    };
    [
        knob(-0.16396, LABEL_KNOB, Dimmer::Labels),
        knob(-0.08101, LAMP_KNOB, Dimmer::Lamp),
        // DIVERGES: in the original this lamp has never been finished, and it stays dark.
        Element::touched([(warning, Act::Order(Order::Silence))]).showing(
            WARNING,
            0..4,
            Reading::Warning,
            lit([0.12891, 0.0]),
        ),
    ]
}

// ANCHOR: buttons
/// The buttons below the glass, each with a label that shines while it is on.
/// C++: `HUDModeButtons`, `RcsProgButtons`, `DGButton3`.
fn buttons() -> Vec<Element> {
    let button = |[x, y]: [f64; 2], first: usize, label: usize, order, reading| {
        // DIVERGES: the original has one area for all buttons, with gaps between them.
        let area = PANE.area(dvec3(x, y, 7.268), [0.018, 0.014], 0.0);
        let deeper = |way| Change::Slide {
            way: -PANE.out() * way,
            rest: 0.0,
        };
        let parts = [
            (BUTTONS, first..first + 20),
            (BUTTON_LABELS, label..label + 8),
        ];
        let button = Element::touched([(area, Act::Order(order))]);
        parts
            .into_iter()
            .fold(button, |button, (group, corners)| {
                button
                    .showing(group, corners.clone(), reading, deeper(0.005))
                    // A finger presses it a little deeper than it stays.
                    .showing(group, corners, Reading::Hand, deeper(0.0015))
            })
            .showing(
                BUTTON_LABELS,
                label + 6..label + 8,
                reading,
                lit([0.0, -9.0 / 1024.0]),
            )
    };
    let modes = [Mode::Orbit, Mode::Surface, Mode::Docking];
    let modes = (0..).zip(modes).map(|(number, mode)| {
        let place = [0.01938 * (number as f64 - 1.0), 1.29371];
        let [first, label] = [60 + 20 * number, 32 + 8 * number];
        button(
            place,
            first,
            label,
            Order::HeadUp(mode),
            Reading::HeadUp(mode),
        )
    });
    let [below, above] = [1.26476, 1.27964];
    let programs = [
        ([0.11092, below], Program::KillRotation),
        ([0.13031, below], Program::Toward(Direction::Retrograde)),
        ([0.13031, above], Program::Toward(Direction::Prograde)),
        ([0.14969, below], Program::Toward(Direction::Antinormal)),
        ([0.14969, above], Program::Toward(Direction::Normal)),
        ([0.16908, below], Program::HoldLevel),
    ];
    let programs = (0..).zip(programs).map(|(number, (place, program))| {
        let [first, label] = [120 + 20 * number, 56 + 8 * number];
        button(
            place,
            first,
            label,
            Order::Autopilot(program),
            Reading::Program(program),
        )
    });
    let color = dvec3(0.0165, 1.27171, 7.268);
    let color = Element::touched([(
        PANE.area(color, [0.018; 2], 0.0),
        Act::Order(Order::HeadUpColor),
    )])
    .showing(
        SMALL_BUTTONS,
        20..40,
        Reading::Hand,
        Change::Slide {
            way: -PANE.out() * 0.004,
            rest: 0.0,
        },
    );
    modes.chain(programs).chain([color]).collect()
}
// ANCHOR_END: buttons

/// The upper left corner of a button beside or below a display.
fn knob_place(display: Side, [x, y, z]: [f64; 3]) -> DVec3 {
    let left = match display {
        Side::Left | Side::Number(_) => -0.2684,
        Side::Right => 0.0616,
    };
    dvec3(left + x, y, z)
}

/// The buttons around a display: two columns with six, and a row with two.
/// C++: `MfdButtonCol`, `MfdButtonRow`.
fn knobs(display: Side) -> Element {
    /// The width and the height of a button, and the distance from one to the next.
    const SIZE: [f64; 2] = [0.0168, 0.0168];
    const STEPS: [f64; 2] = [0.0220, 0.0220];
    let knob = |corner: DVec3, knob| {
        let right = DVec3::X * SIZE[0];
        let down = -FRONT.0 * SIZE[1];
        let area = Area {
            corner,
            right,
            down,
        };
        (area, Act::Press(display, knob))
    };
    let columns = [(0, 0.0), (6, 0.19)].into_iter().flat_map(|(first, x)| {
        let above = knob_place(display, [x, 1.2155, 7.2751]);
        (0..6).map(move |row| {
            let corner = above - FRONT.0 * STEPS[1] * row as f64;
            knob(corner, Knob::Function(first + row))
        })
    });
    let below = [(0.0, Knob::Select), (STEPS[0], Knob::Menu)];
    let below = below.map(|(x, function)| {
        let corner = knob_place(display, [0.0840 + x, 1.0745, 7.2238]);
        knob(corner, function)
    });
    Element::touched(columns.chain(below).collect::<Vec<_>>())
}

/// The bars for the propellant. C++: `FuelMFD::ResetVC`.
fn tanks(has_ramjets: bool) -> Element {
    let group = FUEL[usize::from(!has_ramjets)];
    let way = LOWER.0 * 0.04517;
    let shown = tanks_shown(has_ramjets).iter().enumerate();
    shown.fold(Element::default(), |bars, (row, &tank)| {
        let upper = 10 + 4 * row;
        let full = Change::Slide { way, rest: 1.0 };
        bars.showing(group, upper..upper + 2, Reading::Tank(tank), full)
    })
}

// ANCHOR: doors
/// What can be seen through the windows and through the door behind the seats: the nose
/// cone, three doors and a ladder. They move with those outside.
fn doors() -> Element {
    let cone = |side: f64| {
        [
            dvec3(side * 0.424, -0.066, 9.838),
            dvec3(-0.707, side * 0.707, 0.0),
        ]
    };
    let whole = |device| Reading::Way(device, [0.0, 1.0]);
    let parts = [
        (
            &[63][..],
            Reading::Way(Device::NoseCone, [0.01, 0.92]),
            turn(cone(-1.0), 150.0, 0.0),
        ),
        (
            &[64],
            Reading::Way(Device::NoseCone, [0.02, 0.925]),
            turn(cone(1.0), 150.0, 0.0),
        ),
        (
            &[13],
            whole(Device::OuterLock),
            tilt(dvec3(0.0, -0.080, 9.851), 110.0, 0.0),
        ),
        (
            &[10, 11, 19, 76],
            whole(Device::InnerLock),
            tilt(dvec3(0.0, -0.573, 7.800), 85.0, 0.0),
        ),
        (
            &[14],
            whole(Device::Hatch),
            tilt(dvec3(0.0, 2.069, 5.038), 110.0, 0.0),
        ),
        // The ladder below the hatch unfolds first, and then it comes down.
        (
            &[21],
            Reading::Way(Device::Hatch, [0.25, 0.8]),
            tilt(dvec3(0.0, 1.1173, 4.1894), 180.0, 0.0),
        ),
        (
            &[20, 21],
            Reading::Way(Device::Hatch, [0.0, 0.25]),
            tilt(dvec3(0.0, 1.7621, 4.0959), -20.0, 0.0),
        ),
    ];
    parts
        .into_iter()
        .fold(Element::default(), |doors, (groups, reading, change)| {
            groups.iter().fold(doors, |doors, &group| {
                doors.showing(group, ALL, reading, change.clone())
            })
        })
}
// ANCHOR_END: doors

// ANCHOR: sheets
/// The places for texts. In the original they are pieces of a picture that is painted
/// anew.
fn sheets(has_ramjets: bool) -> Vec<Sheet> {
    /// The sizes of three pictures, in pixels.
    const KNOB_PICTURE: DVec2 = DVec2::splat(1024.0);
    const PAPER_PICTURE: DVec2 = DVec2::splat(512.0);
    const DRAWN: DVec2 = DVec2::new(512.0, 1024.0);
    let sheet =
        |[group, first]: [usize; 2], picture: DVec2, piece: [f64; 4], size, text| {
            let [left, top, width, height] = piece;
            let edges = [left, top, left + width, top + height];
            let sides = [picture.x, picture.y, picture.x, picture.y];
            let spot = Spot::On {
                group,
                first,
                piece: std::array::from_fn(|edge| edges[edge] / sides[edge]),
            };
            let size = DVec2::from(size);
            Sheet { spot, size, text }
        };
    let labels = (0..2).zip(Side::BOTH).flat_map(|(number, display)| {
        (0..12).map(move |button| {
            let [side, row] = [button / 6, button % 6];
            // One picture has all 24 buttons, with 40 times 41 pixels for each of them.
            let left = 128.0 + 40.0 * row as f64;
            let top = 82.0 * number as f64 + 41.0 * side as f64;
            let piece = [left + 1.25, top + 6.5, 37.5, 27.0];
            let place = [KNOBS[number][side], 12 * row];
            let text = Text::Label(display, button);
            sheet(place, KNOB_PICTURE, piece, [25.0, 18.0], text)
        })
    });
    let turns = (0..9).map(|number| {
        let piece = [0.5, 0.5 + 16.0 * number as f64, 53.0, 16.0];
        let place = [PAPER, 4 * number];
        sheet(
            place,
            PAPER_PICTURE,
            piece,
            [53.0, 16.0],
            Text::Turn(number),
        )
    });
    let fuel = Text::Fuel(tanks_shown(has_ramjets));
    let place = [FUEL[usize::from(!has_ramjets)], 3];
    let fuel = sheet(
        place,
        DRAWN,
        [129.0, 77.0, 222.0, 90.0],
        [222.0, 90.0],
        fuel,
    );
    let others = [
        (36, [306.5, 0.5, 79.0, 25.0], [63.2, 20.0], Text::Altitude),
        (40, [53.5, 0.5, 246.0, 45.0], [246.0, 45.0], Text::Pressures),
    ];
    let others = others.map(|(first, piece, size, text)| {
        sheet([PAPER, first], PAPER_PICTURE, piece, size, text)
    });
    labels.chain(turns).chain([fuel]).chain(others).collect()
}
// ANCHOR_END: sheets

// ANCHOR: chairs
/// The pilot and four passengers. C++: `DeltaGlider::clbkLoadVC`.
fn chairs() -> Vec<Chair> {
    let lean = |way: [f64; 3], [azimuth, elevation]: [f64; 2]| Lean {
        way: way.into(),
        heading: Heading {
            azimuth: azimuth * PI / 180.0,
            elevation: elevation * PI / 180.0,
        },
    };
    let glass = PANE.area(dvec3(0.0, 1.462, 7.09), [0.15; 2], 0.0);
    let chair = |eyes: [f64; 3], leans, neighbors, passenger, body: [usize; 2]| Chair {
        eyes: eyes.into(),
        ahead: Heading::default(),
        glass: Some(glass),
        leans,
        neighbors,
        passenger,
        body: body.into(),
    };
    vec![
        chair(
            [0.0, 1.467, 6.782],
            [
                lean([0.0, 0.0, 0.1], [0.0, 0.0]),
                lean([-0.2, 0.0, 0.0], [60.0, 0.0]),
                lean([0.2, 0.0, 0.0], [-60.0, 0.0]),
            ],
            [Some(1), Some(2), None, None],
            None,
            [83, 84],
        ),
        chair(
            [-0.7, 1.15, 5.55],
            [
                lean([0.2, -0.05, 0.3], [-10.0, 10.0]),
                lean([-0.3, 0.0, 0.0], [80.0, 0.0]),
                lean([0.4, 0.0, 0.0], [-90.0, 0.0]),
            ],
            [None, Some(2), Some(0), Some(3)],
            Some(0),
            [72, 79],
        ),
        chair(
            [0.7, 1.15, 5.55],
            [
                lean([-0.2, -0.05, 0.3], [10.0, 10.0]),
                lean([-0.4, 0.0, 0.0], [90.0, 0.0]),
                lean([0.3, 0.0, 0.0], [-80.0, 0.0]),
            ],
            [Some(1), None, Some(0), Some(4)],
            Some(2),
            [74, 81],
        ),
        chair(
            [-0.8, 1.2, 4.4],
            [
                lean([0.4, 0.0, 0.0], [0.0, 0.0]),
                lean([-0.3, 0.0, 0.0], [70.0, 0.0]),
                lean([0.4, 0.0, 0.0], [-90.0, 0.0]),
            ],
            [None, Some(4), Some(1), None],
            Some(1),
            [73, 80],
        ),
        chair(
            [0.8, 1.2, 4.4],
            [
                lean([-0.4, 0.0, 0.0], [0.0, 0.0]),
                lean([-0.4, 0.0, 0.0], [90.0, 0.0]),
                lean([0.3, 0.0, 0.0], [-70.0, 0.0]),
            ],
            [Some(3), None, Some(2), None],
            Some(3),
            [75, 82],
        ),
    ]
}
// ANCHOR_END: chairs
