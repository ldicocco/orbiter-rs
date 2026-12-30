//! The virtual cockpit of the Shuttle-A.
//!
//! Port of: Src/Vessel/ShuttleA/ShuttleA.cpp
//!
//! All places are in meters in the axes of the ship: x to the right, y up, z forward.
//! Pieces of a picture are in pixels.

use orbiter_core::camera::{Heading, Lean};
use orbiter_core::glam::{DVec2, DVec3, dvec2, dvec3};
use orbiter_core::mfd::Knob;
use orbiter_core::panel::{Area, Change};
use orbiter_core::vessel::Device;

use super::{PROGRAMS, turns_of_door};
use crate::displays::Side;
use crate::orders::{Dial, Order, Toggle};
use crate::panels::cockpit::{ALL, turn};
use crate::panels::{
    Act, Chair, Console, Element, Form, Grip, Reading, Room, Sheet, Spot, Text, pair,
};
use crate::pilot::{Control, Lever};

/// The numbers of the mesh groups.
const SCREENS: [usize; 2] = [23, 24];
/// Thrust, angles of the pods, autopilots, propellant, cargo.
const GAUGES: usize = 25;
const TILTS: usize = 26;
const LIT: usize = 36;
const PIPES: usize = 40;
const HOLDS: usize = 51;
/// The buttons to the left and to the right of both displays.
const KNOBS: [[usize; 2]; 2] = [[45, 46], [47, 48]];
/// A square before the pilot on which other renderers draw the head-up display.
const HEAD_UP: usize = 52;

/// How much higher than wide the pixels are on the buttons of the autopilots.
pub(super) const STRETCH: f64 = 1.2;
/// The size of a window with a word, in units that are as high as wide.
pub(super) const WINDOW: DVec2 = dvec2(34.0, 11.7);

// ANCHOR: plate
/// A flat piece of the mesh with a picture on it.
struct Plate {
    area: Area,
    /// How much of the picture it shows.
    size: DVec2,
}

impl Plate {
    /// From its upper left, upper right and lower left corners.
    fn new(corners: [[f64; 3]; 3], width: f64, height: f64) -> Self {
        Self {
            area: Area::between(corners.map(DVec3::from)),
            size: dvec2(width, height),
        }
    }

    /// What lies between the left, upper, right and lower edges.
    fn piece(&self, [left, top, right, bottom]: [f64; 4]) -> Area {
        let Self { area, size } = self;
        area.part([left / size.x, top / size.y, right / size.x, bottom / size.y])
    }
}
// ANCHOR_END: plate

/// The cockpit. C++: `ShuttleA::clbkLoadVC`.
pub(in crate::panels) fn room() -> Room {
    let mut elements = levers();
    elements.extend(switches());
    elements.extend(doors());
    elements.push(programs());
    elements.push(holds());
    elements.extend(Side::BOTH.map(knobs));
    Room {
        console: Console {
            mesh: Form::File("ShuttleA/ShuttleA_vc"),
            screens: Side::BOTH.into_iter().zip(SCREENS).collect(),
            hidden: vec![HEAD_UP],
            elements,
            sheets: sheets(),
        },
        chairs: vec![Chair {
            eyes: dvec3(-0.575, 2.4, 15.9),
            ahead: Heading::default(),
            glass: Some(Area::between([
                dvec3(-0.75008, 2.61699, 16.5381),
                dvec3(-0.39992, 2.61699, 16.5381),
                dvec3(-0.75008, 2.26684, 16.5381),
            ])),
            // The seat is narrow: nobody can lean anywhere.
            leans: [Lean::default(); 3],
            neighbors: [None; 4],
            passenger: None,
            body: Vec::new(),
        }],
        lights: None,
        outside: Vec::new(),
    }
}

// ANCHOR: levers
/// The six levers of the engines. A hand between two levers takes both.
/// C++: `ShuttleA::RedrawVC_ThMain`, `RedrawVC_ThHover`, `RedrawVC_ThPOD`.
fn levers() -> Vec<Element> {
    let long = dvec3(0.0, 0.085, 0.037);
    let pairs = [
        (
            Lever::Main,
            [27, 28],
            long,
            [
                [-0.66216, 2.11197, 16.34129],
                [-0.63738, 2.11288, 16.33932],
                [-0.66216, 2.01535, 16.29624],
            ],
        ),
        (
            Lever::Hover,
            [31, 32],
            long,
            [
                [-0.61024, 2.11389, 16.33717],
                [-0.58487, 2.11482, 16.33516],
                [-0.61024, 2.01727, 16.29212],
            ],
        ),
        (
            Lever::Pods,
            [22, 30],
            dvec3(0.0, 0.05, 0.023),
            [
                [-0.66275, 2.00083, 16.28953],
                [-0.63797, 2.00175, 16.28756],
                [-0.66275, 1.95198, 16.26675],
            ],
        ),
    ];
    let pair = |(lever, groups, way, corners): (_, [usize; 2], _, [[f64; 3]; 3])| {
        let area = Area::between(corners.map(DVec3::from));
        let sides = [[0.0, 0.0, 0.8, 1.0], [0.2, 0.0, 1.0, 1.0]];
        let touch = [0, 1].map(|engine| {
            let grip = Grip {
                lever,
                engine: Some(engine),
                marks: [1.0 / 12.0, 11.0 / 12.0, 1.0, 2.0],
            };
            (area.part(sides[engine]), Act::Pull(grip))
        });
        let levers = groups.into_iter().enumerate();
        levers.fold(Element::touched(touch), |pair, (engine, group)| {
            let reading = Reading::Engine(lever, engine);
            pair.showing(group, ALL, reading, Change::Slide { way, rest: 0.0 })
        })
    };
    pairs.map(pair).into()
}
// ANCHOR_END: levers

/// From left to right on the front, for everything that turns there.
const ACROSS: DVec3 = dvec3(0.996194179, 0.036831321, -0.078997542);
/// The same for the switches above the pilot. They lie on their side: their upper half
/// is on the left.
const ABOVE: DVec3 = dvec3(0.0, 0.061554834, -0.998103703);

/// What turns the pods and what chooses between the small thrusters.
fn switches() -> [Element; 3] {
    let both = Lever::Tilt(None);
    let tilt = Area::between([
        dvec3(-0.60257, 2.00037, 16.28350),
        dvec3(-0.57307, 2.00146, 16.28117),
        dvec3(-0.60257, 1.97675, 16.27249),
    ]);
    let holds = [Control::Raise(both), Control::Lower(both)].map(Act::Hold);
    let hinge = [dvec3(-0.59667, 1.98932, 16.28778), ACROSS];
    let tilt = [34, 35].into_iter().fold(
        Element::touched(pair(tilt.halves(), holds)),
        |tilt, group| {
            tilt.showing(group, ALL, Reading::Push(both), turn(hinge, 45.0, 0.0))
        },
    );

    let presets = Plate::new(
        [
            [-0.55300, 2.00757, 16.28208],
            [-0.52822, 2.00849, 16.28011],
            [-0.55300, 1.98073, 16.26956],
        ],
        1.0,
        50.0,
    );
    let presets = [(0.0, 180), (18.0, 90), (36.0, 0)].map(|(top, degrees)| {
        let order = Order::Tilt(None, degrees);
        (
            presets.piece([0.0, top, 1.0, top + 14.0]),
            Act::Order(order),
        )
    });

    let mode = Area::between([
        dvec3(-0.48574, 2.11258, 16.32454),
        dvec3(-0.47394, 2.11302, 16.32361),
        dvec3(-0.48574, 2.08897, 16.31353),
    ]);
    let turns = [Order::Next, Order::Previous].map(|turn| turn(Dial::Thrusters));
    let hinge = [dvec3(-0.47984, 2.10099, 16.32857), ACROSS];
    let mode = Element::touched(pair(mode.halves(), turns.map(Act::Order)));
    [
        tilt,
        Element::touched(presets),
        mode.showing(33, ALL, Reading::Thrusters, turn(hinge, 45.0, 1.0)),
    ]
}

// ANCHOR: above
/// The switches above the pilot: four for doors and legs, and the safety of the clamps.
// DIVERGES: the original has the switch for the inner door of the airlock in its mesh, but
// has forgotten to connect it.
fn doors() -> [Element; 5] {
    let switch = |group, [x, y, z]: [f64; 3], acts: [Order; 2], reading, degrees| {
        let hinge = dvec3(x, y, z);
        let corner = hinge + dvec3(-0.014225, -0.000367, 0.005284);
        let area = Area {
            corner,
            right: dvec3(0.0, 0.000712, -0.011540),
            down: dvec3(0.017181, -0.016852, -0.001033),
        };
        Element::touched(pair(area.halves(), acts.map(Act::Order))).showing(
            group,
            ALL,
            reading,
            turn([hinge, ABOVE], degrees, 0.0),
        )
    };
    let door = |group, hinge, device| {
        let [close, open] = turns_of_door(device);
        switch(group, hinge, [close, open], Reading::Put(device), -22.5)
    };
    let [up, down] = turns_of_door(Device::Gear);
    let safe = [false, true].map(|is_on| Order::Put(Toggle::Clamps, is_on));
    let is_armed = Reading::On(Toggle::Clamps);
    [
        door(41, [-0.24382, 2.63911, 16.09778], Device::OuterLock),
        door(42, [-0.24382, 2.64063, 16.07326], Device::InnerLock),
        door(39, [-0.21289, 2.60884, 16.09496], Device::NoseCone),
        switch(
            49,
            [-0.21289, 2.61035, 16.07044],
            [down, up],
            Reading::Put(Device::Gear),
            22.5,
        ),
        switch(54, [-0.21289, 2.61608, 15.97764], safe, is_armed, -22.5),
    ]
}
// ANCHOR_END: above

/// The buttons of the autopilots. C++: `ShuttleA::RedrawPanel_Navmode`.
fn programs() -> Element {
    let plate = Plate::new(
        [
            [-0.84735, 2.12803, 16.3601],
            [-0.68687, 2.13396, 16.3474],
            [-0.84735, 2.10656, 16.3501],
        ],
        261.6,
        32.0,
    );
    let buttons = PROGRAMS.into_iter().zip((0..).map(f64::from));
    let buttons = buttons.map(|(program, number)| {
        let left = 44.0 * number;
        let area = plate.piece([left, 0.0, left + 42.0, 31.0]);
        (area, Act::Order(Order::Autopilot(program)))
    });
    Element::touched(buttons.collect::<Vec<_>>())
}

/// The upper left corners of the buttons for the six holds. The first three are on the
/// right side.
pub(super) fn hold_places() -> [[f64; 2]; 6] {
    std::array::from_fn(|hold| {
        let [column, row] = [1 - hold / 3, hold % 3].map(|part| part as f64);
        [45.0 * column, 25.0 + 44.0 * row]
    })
}

fn holds() -> Element {
    let plate = Plate::new(
        [
            [-0.25942, 2.64418, 16.0367],
            [-0.25942, 2.64667, 15.9964],
            [-0.20615, 2.59194, 16.0335],
        ],
        84.0,
        154.9,
    );
    let buttons = hold_places().into_iter().enumerate();
    let buttons = buttons.map(|(hold, [left, top])| {
        let area = plate.piece([left, top, left + 38.0, top + 42.0]);
        (area, Act::Order(Order::Clamp(hold)))
    });
    Element::touched(buttons.collect::<Vec<_>>())
}

/// The buttons around a display. C++: `ShuttleA::RedrawPanel_MFDButton`.
// DIVERGES: the original divides the columns in rows that are a little too high. Whoever
// presses the lower half of the sixth button there misses it. And the row below the right
// display covers a third of its picture.
fn knobs(display: Side) -> Element {
    // The lower row of the left display, and the way to that of the right one.
    let below = [
        dvec3(-0.83385, 1.94566, 16.28032),
        dvec3(-0.75538, 1.94856, 16.27410),
        dvec3(-0.83385, 1.93546, 16.27557),
    ];
    let (columns, way) = match display {
        Side::Left | Side::Number(_) => (
            [
                [
                    [-0.89817, 2.07693, 16.3477],
                    [-0.87397, 2.07783, 16.3458],
                    [-0.89817, 1.95616, 16.2914],
                ],
                [
                    [-0.71526, 2.08370, 16.3332],
                    [-0.69107, 2.08459, 16.3313],
                    [-0.71526, 1.96292, 16.2769],
                ],
            ],
            DVec3::ZERO,
        ),
        Side::Right => (
            [
                [
                    [-0.44857, 2.09356, 16.3120],
                    [-0.42438, 2.09445, 16.3101],
                    [-0.44857, 1.97278, 16.2557],
                ],
                [
                    [-0.26566, 2.10032, 16.2975],
                    [-0.24147, 2.10121, 16.2956],
                    [-0.26566, 1.97954, 16.2412],
                ],
            ],
            dvec3(0.44960, 0.01662, -0.03565),
        ),
    };
    let columns = columns
        .into_iter()
        .zip([0, 6])
        .flat_map(|(corners, first)| {
            let plate = Plate::new(corners, 41.0, 225.0);
            (0..6).map(move |row| {
                let top = 4.0 + 38.0 * row as f64;
                let area = plate.piece([2.0, top, 39.0, top + 27.0]);
                (area, Knob::Function(first + row))
            })
        });
    let below = below.map(|corner| (corner + way).into());
    let below = Plate::new(below, 133.0, 1.0);
    let below = [
        (0.0, Knob::Power),
        (50.0, Knob::Select),
        (100.0, Knob::Menu),
    ]
    .map(|(left, knob)| (below.piece([left, 0.0, left + 32.0, 1.0]), knob));
    let touch = columns.chain(below);
    let touch = touch.map(|(area, knob)| (area, Act::Press(display, knob)));
    Element::touched(touch.collect::<Vec<_>>())
}

// ANCHOR: sheets
/// Everything that the original paints on pictures of the mesh.
fn sheets() -> Vec<Sheet> {
    // A sheet with the unit of a picture, which is so large.
    let sheet = |group, picture: [f64; 2], piece: [f64; 4], text| {
        let [left, top, width, height] = piece;
        let edges = [left, top, left + width, top + height];
        let sides = [picture, picture].as_flattened().to_vec();
        Sheet {
            spot: Spot::On {
                group,
                first: 0,
                piece: std::array::from_fn(|edge| edges[edge] / sides[edge]),
            },
            size: dvec2(width, height),
            text,
        }
    };
    const LARGE: [f64; 2] = [256.0; 2];
    let labels = Side::BOTH.into_iter().zip(KNOBS).zip([0.0, 82.0]);
    let labels = labels.flat_map(|((display, groups), left)| {
        (0..12).map(move |button| {
            let [side, row] = [button / 6, button % 6];
            let corner = [left + 41.0 * side as f64 + 8.0, 8.5 + 38.0 * row as f64];
            let piece = [corner[0], corner[1], 25.0, 18.0];
            sheet(groups[side], LARGE, piece, Text::Label(display, button))
        })
    });
    const DOOR: [&str; 3] = ["CLOSED", "OPEN", "ACTIVE"];
    // DIVERGES: in the original, legs that are down are "closed".
    const LEGS: [&str; 3] = ["UP", "DOWN", "ACTIVE"];
    let words = [
        (37, Reading::Stage(Device::NoseCone), DOOR),
        (38, Reading::Stage(Device::OuterLock), DOOR),
        (50, Reading::Stage(Device::Gear), LEGS),
        (55, Reading::On(Toggle::Clamps), DOOR),
    ];
    let words = words.into_iter().zip((0..).map(f64::from));
    // The pixels of two pictures are higher than wide.
    let words = words.map(|((group, reading, words), row)| {
        let piece = [0.0, 8.0 * row, 34.0, 8.0];
        let text = Text::State(reading, words);
        Sheet {
            size: WINDOW,
            ..sheet(group, [64.0, 32.0], piece, text)
        }
    });
    let lit = [0.0, 0.0, 262.0, 32.0];
    let lit = Sheet {
        size: dvec2(262.0, 32.0 * STRETCH),
        ..sheet(LIT, [512.0, 32.0], lit, Text::Programs)
    };
    let others = [
        sheet(GAUGES, LARGE, [0.0, 0.0, 131.0, 199.0], Text::Gauges),
        sheet(TILTS, [256.0, 64.0], [0.0, 0.0, 150.0, 51.0], Text::Tilts),
        lit,
        sheet(PIPES, LARGE, [118.0, 19.0, 136.0, 224.0], Text::Propellant),
        sheet(HOLDS, [128.0, 256.0], [0.0, 0.0, 84.0, 155.0], Text::Holds),
    ];
    labels.chain(words).chain(others).collect()
}
// ANCHOR_END: sheets
