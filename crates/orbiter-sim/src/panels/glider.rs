//! The two panels of the Delta-glider: what is where.
//!
//! Port of: Src/Vessel/DeltaGlider/DeltaGlider.cpp, Src/Vessel/DeltaGlider/AerodynSubsys.cpp,
//!   Src/Vessel/DeltaGlider/AAPSubsys.cpp, Src/Vessel/DeltaGlider/AirlockSwitch.cpp,
//!   Src/Vessel/DeltaGlider/DockingSubsys.cpp, Src/Vessel/DeltaGlider/FailureSubsys.cpp,
//!   Src/Vessel/DeltaGlider/FuelMfd.cpp, Src/Vessel/DeltaGlider/GearSubsys.cpp,
//!   Src/Vessel/DeltaGlider/HoverSubsys.cpp, Src/Vessel/DeltaGlider/HudCtrl.cpp,
//!   Src/Vessel/DeltaGlider/LightSubsys.cpp, Src/Vessel/DeltaGlider/MainRetroSubsys.cpp,
//!   Src/Vessel/DeltaGlider/MfdSubsys.cpp, Src/Vessel/DeltaGlider/PressureSubsys.cpp,
//!   Src/Vessel/DeltaGlider/RcsSubsys.cpp, Src/Vessel/DeltaGlider/ScramSubsys.cpp
//! Not ported: the dials and displays for the gimbals of the main engines and for the
//!   balance of the hover engines; the cooling loop; the brightness of the head-up display
//!
//! All numbers are pixels of the panel or of its picture.

use orbiter_core::autopilot::Direction;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::hud::Mode;
use orbiter_core::lamps::Lamp;
use orbiter_core::mfd::Knob;
use orbiter_core::panel::{Area, Change, Edge, Face, First, Plane};
use orbiter_core::vessel::Device;

use super::{
    Act, Console, Element, Form, Grip, Panel, Reading, Sheet, Spot, Text, pair,
    pieces_of,
};
use crate::air_pilot::Goal;
use crate::animations::Turn;
use crate::autopilots::Program;
use crate::displays::Side;
use crate::orders::{Dial, Order, Toggle};
use crate::pilot::{Control, Lever, Wheel};

/// The width of both panels.
const WIDTH: f64 = 1280.0;
/// The size of their common picture.
const PICTURE: DVec2 = DVec2::new(2048.0, 1024.0);

// ANCHOR: helpers
/// Other pieces of the picture for the values `from`, `from` + 1, and so on.
fn pieces<const N: usize>(from: f64, shifts: [[f64; 2]; N]) -> Change {
    pieces_of(PICTURE, from, shifts)
}

/// A way down for a value of 1. In the file, the value is `rest`.
pub(super) fn slide(down: f64, rest: f64) -> Change {
    Change::Slide {
        way: DVec3::Y * down,
        rest,
    }
}

/// Two things to do: above and below, or left and right.
pub(super) fn halves(area: [f64; 4], acts: [Act; 2]) -> [(Area, Act); 2] {
    pair(Area::flat(area).halves(), acts)
}

pub(super) fn sides(area: [f64; 4], acts: [Act; 2]) -> [(Area, Act); 2] {
    pair(Area::flat(area).sides(), acts)
}

/// The pictures of a switch: down, in the middle, up. C++: `DGSwitch1::Redraw2D`.
fn flips() -> Change {
    pieces(-1.0, [[26.0, 0.0], [0.0, 0.0], [52.0, 0.0]])
}
// ANCHOR_END: helpers

/// Both panels, for a glider with or without ramjets.
/// C++: `DeltaGlider::DefinePanelMain`, `DefinePanelOverhead`.
pub fn panels(has_ramjets: bool) -> Vec<Panel> {
    vec![main(has_ramjets), overhead()]
}

/// The names of the mesh groups on the main panel. C++: `GRP_INSTRUMENTS_ABOVE_P0` and the
/// others.
const BELOW: usize = 0;
const FUEL: [usize; 2] = [2, 3];
const ABOVE: usize = 4;
const TURNS: usize = 5;
const AIR_PILOT: usize = 6;
const RAMJETS: usize = 7;
const OLD: usize = 9;
const SCREENS: [usize; 2] = [10, 11];

/// The left edges of the frames of both displays.
const FRAMES: [(Side, f64); 2] = [(Side::Left, 173.0), (Side::Right, 736.0)];

fn main(has_ramjets: bool) -> Panel {
    let [with, without] = FUEL;
    let mut elements = vec![
        Element::face(BELOW, 0, Face::Horizon(Plane::flat(641.0, 150.0))),
        Element::face(BELOW, 76, Face::Compass(Plane::flat(641.0, 473.0))),
        Element::face(BELOW, 120, Face::Attack),
        Element::face(BELOW, 136, Face::Load),
        Element::face(BELOW, 144, Face::AttackNumber(First::Upper)),
        Element::face(BELOW, 160, Face::Climb(First::Upper)),
        Element::face(TURNS, 0, Face::Turns),
    ];
    elements.extend(controls());
    elements.extend(levers(has_ramjets));
    elements.extend(doors());
    elements.extend(head_up());
    elements.extend(programs());
    elements.extend(air_pilot());
    elements.extend(FRAMES.map(|(side, left)| knobs(side, left)));
    elements.push(tanks(has_ramjets));
    let mut hidden = vec![OLD, if has_ramjets { without } else { with }];
    if !has_ramjets {
        hidden.push(RAMJETS);
    }
    Panel {
        console: Console {
            mesh: Form::File("DG/dg_2dpanel0"),
            screens: Side::BOTH.into_iter().zip(SCREENS).collect(),
            hidden,
            elements,
            sheets: sheets(has_ramjets),
        },
        size: DVec2::new(WIDTH, 572.0),
        edge: Edge::Bottom(190.0),
        neighbors: [None, None, Some(1), None],
    }
}

// ANCHOR: controls
/// Dials, wheels and pedals: what a pilot needs to steer.
fn controls() -> [Element; 5] {
    let dial = |left: f64, dial, reading, first: usize| {
        let turns = [Order::Previous(dial), Order::Next(dial)].map(Act::Order);
        Element::touched(sides([left, 69.0, left + 40.0, 113.0], turns)).showing(
            ABOVE,
            first..first + 4,
            reading,
            pieces(0.0, [[0.0, 0.0], [40.0, 0.0], [80.0, 0.0]]),
        )
    };
    let trim = [Control::Lower(Lever::Trim), Control::Raise(Lever::Trim)];
    let brake =
        [Turn::Close, Turn::Open].map(|turn| Order::Operate(Device::AirBrake, turn));
    // The middle belongs to both pedals.
    let pedals = Area::flat([1221.0, 494.0, 1273.0, 557.0]);
    let pedals = [
        (pedals.part([0.0, 0.0, 38.0 / 52.0, 1.0]), Wheel::Left),
        (pedals.part([15.0 / 52.0, 0.0, 1.0, 1.0]), Wheel::Right),
    ];
    let pedal = || pieces(0.0, [[0.0, 0.0], [0.0, 77.0]]);
    [
        dial(100.0, Dial::Thrusters, Reading::Thrusters, 0),
        dial(23.0, Dial::Rudders, Reading::Rudders, 4),
        Element::touched(halves([87.0, 299.0, 107.0, 359.0], trim.map(Act::Hold)))
            .showing(ABOVE, 60..64, Reading::Trim, slide(24.0, 0.0)),
        Element::touched(halves([138.0, 299.0, 158.0, 359.0], brake.map(Act::Order)))
            .showing(
                ABOVE,
                64..68,
                Reading::Goal(Device::AirBrake),
                slide(48.0, 0.5),
            ),
        Element::touched(
            pedals.map(|(area, wheel)| (area, Act::Hold(Control::Brake(wheel)))),
        )
        .showing(ABOVE, 106..108, Reading::Brake(Wheel::Left), pedal())
        .showing(ABOVE, 110..112, Reading::Brake(Wheel::Right), pedal()),
    ]
}
// ANCHOR_END: controls

// ANCHOR: levers
/// The levers of the engines. The main engines and the ramjets have two each, and a hand
/// between them takes both. C++: `MainRetroThrottleLevers`, `HoverThrottle`,
/// `ScramThrottleLever`.
fn levers(has_ramjets: bool) -> Vec<Element> {
    let pair = |area: [f64; 4], lever, marks| {
        let area = Area::flat(area);
        [[0.0, 0.0, 0.7, 1.0], [0.23, 0.0, 1.0, 1.0]].map(|part| {
            let engine = Some(usize::from(part[0] > 0.0));
            let grip = Grip {
                lever,
                engine,
                marks,
            };
            (area.part(part), Act::Pull(grip))
        })
    };
    let main = pair(
        [4.0, 122.0, 57.0, 297.0],
        Lever::Main,
        [9.0, 117.0, 134.0, 166.0].map(|pixel| pixel / 175.0),
    );
    let travel = || Change::Lever {
        notch: DVec3::Y * -8.0,
        ways: [DVec3::Y * -108.0, DVec3::Y * 30.0],
    };
    let hover = Grip {
        lever: Lever::Hover,
        engine: None,
        marks: [9.0 / 140.0, 125.0 / 140.0, 1.0, 2.0],
    };
    let hover = [(Area::flat([4.0, 304.0, 57.0, 444.0]), Act::Pull(hover))];
    let mut levers = vec![
        Element::touched(main)
            .showing(ABOVE, 48..52, Reading::Engine(Lever::Main, 0), travel())
            .showing(ABOVE, 52..56, Reading::Engine(Lever::Main, 1), travel()),
        Element::touched(hover).showing(
            ABOVE,
            56..60,
            Reading::Engine(Lever::Hover, 0),
            slide(-116.0, 0.0),
        ),
    ];
    if has_ramjets {
        let marks = [0.0, 84.0 / 102.0, 1.0, 2.0];
        let area = [4.0, 456.0, 57.0, 558.0];
        let [left, right] = [0, 1].map(|engine| Reading::Engine(Lever::Ramjet, engine));
        levers.push(
            Element::touched(pair(area, Lever::Ramjet, marks))
                .showing(RAMJETS, 0..4, left, slide(-84.0, 0.0))
                .showing(RAMJETS, 4..8, right, slide(-84.0, 0.0)),
        );
    }
    levers
}
// ANCHOR_END: levers

// ANCHOR: doors
/// Everything that opens and closes, with its lamps.
fn doors() -> [Element; 7] {
    let other = |device| Act::Order(Order::Operate(device, Turn::Other));
    let spring = |left: f64, device| {
        let turns = [Turn::Close, Turn::Open].map(|turn| Order::Operate(device, turn));
        halves([left, 496.0, left + 26.0, 548.0], turns.map(Act::Order))
    };
    // A lamp that blinks while the door is moving, and stays on when it is open.
    let lamp = || pieces(0.0, [[0.0, 0.0], [0.0, 8.0], [0.0, 8.0]]);
    let lights = |step: f64, closed: f64| {
        let place = |number: f64| [closed + number * step, 0.0];
        pieces(0.0, [0.0, 1.0, 2.0].map(place))
    };
    // DIVERGES: in the original a hand has to take the lever where it is at the moment.
    // Here the whole slot listens.
    let gear = (Area::flat([93.0, 373.0, 125.0, 598.0]), other(Device::Gear));
    let cone = (
        Area::flat([1221.0, 359.0, 1260.0, 473.0]),
        other(Device::NoseCone),
    );
    let undock = (
        Area::flat([1151.0, 369.0, 1193.0, 450.0]),
        Act::Order(Order::Undock),
    );
    let silence = (
        Area::flat([1071.0, 6.0, 1098.0, 32.0]),
        Act::Order(Order::Silence),
    );
    let picture = |down| pieces(0.0, [[0.0, 0.0], [0.0, down]]);
    [
        Element::touched([gear])
            .showing(
                ABOVE,
                70..72,
                Reading::Goal(Device::Gear),
                slide(176.0, 1.0),
            )
            .showing(
                ABOVE,
                72..84,
                Reading::Blink(Device::Gear, 1.0),
                lights(12.0, 0.0),
            ),
        Element::touched([cone])
            .showing(
                ABOVE,
                84..86,
                Reading::Goal(Device::NoseCone),
                slide(74.0, 0.0),
            )
            .showing(
                ABOVE,
                86..88,
                Reading::Goal(Device::NoseCone),
                slide(76.0, 0.0),
            )
            .showing(
                ABOVE,
                84..86,
                Reading::Goal(Device::NoseCone),
                picture(19.0),
            )
            .showing(
                ABOVE,
                86..88,
                Reading::Goal(Device::NoseCone),
                picture(21.0),
            )
            .showing(
                ABOVE,
                88..100,
                Reading::Blink(Device::NoseCone, 1.0),
                lights(13.0, -13.0),
            ),
        Element::touched([undock])
            .showing(ABOVE, 102..104, Reading::Hand, slide(103.0, 1.0))
            .showing(
                ABOVE,
                102..104,
                Reading::Hand,
                pieces(0.0, [[0.0, -103.0], [0.0, 0.0]]),
            )
            .showing(ABOVE, 196..200, Reading::Docked, picture(8.0)),
        Element::touched(spring(1171.0, Device::Ladder))
            .showing(ABOVE, 44..48, Reading::Hand, flips())
            .showing(ABOVE, 192..196, Reading::Blink(Device::Ladder, 1.7), lamp()),
        Element::touched(spring(1129.0, Device::RetroDoors))
            .showing(ABOVE, 180..184, Reading::Hand, flips())
            .showing(
                ABOVE,
                188..192,
                Reading::Blink(Device::RetroDoors, 1.7),
                lamp(),
            ),
        Element::touched([silence]).showing(
            ABOVE,
            186..188,
            Reading::Warning,
            picture(30.0),
        ),
        hold_altitude(),
    ]
}
// ANCHOR_END: doors

/// The button of the autopilot for the altitude. C++: `HoverAltBtn`.
fn hold_altitude() -> Element {
    let program = Program::HoldAltitude;
    let area = Area::flat([491.0, 415.0, 533.0, 445.0]);
    Element::touched([(area, Act::Order(Order::Autopilot(program)))]).showing(
        ABOVE,
        172..176,
        Reading::Program(program),
        pieces(0.0, [[0.0, 0.0], [0.0, 30.0]]),
    )
}

/// The buttons for the head-up display. The first one of the original, for its brightness,
/// does nothing here. C++: `HUDModeButtons`.
fn head_up() -> [Element; 3] {
    let buttons = [
        (Mode::Orbit, 44.0, 8),
        (Mode::Surface, 73.0, 12),
        (Mode::Docking, 102.0, 16),
    ];
    buttons.map(|(mode, left, first)| {
        let area = Area::flat([left, 18.0, left + 20.0, 33.0]);
        Element::touched([(area, Act::Order(Order::HeadUp(mode)))]).showing(
            ABOVE,
            first + 2..first + 4,
            Reading::HeadUp(mode),
            slide(4.0, 1.0),
        )
    })
}

// ANCHOR: programs
/// The buttons of the autopilots, in two rows. C++: `RcsProgButtons`.
fn programs() -> [Element; 6] {
    let places = [
        (Program::KillRotation, 0.0, 1.0),
        (Program::HoldLevel, 3.0, 1.0),
        (Program::Toward(Direction::Prograde), 1.0, 0.0),
        (Program::Toward(Direction::Retrograde), 1.0, 1.0),
        (Program::Toward(Direction::Normal), 2.0, 0.0),
        (Program::Toward(Direction::Antinormal), 2.0, 1.0),
    ];
    let mut first = 16;
    places.map(|(program, column, row)| {
        first += 4;
        let [left, top] = [1124.0 + 37.0 * column, 62.0 + 24.0 * row];
        let area = Area::flat([left, top, left + 37.0, top + 24.0]);
        // The picture in the file is that of a button that shines.
        let idle = |down| pieces(0.0, [[0.0, down], [0.0, 0.0]]);
        let is_on = Reading::Program(program);
        Element::touched([(area, Act::Order(Order::Autopilot(program)))])
            .showing(ABOVE, first..first + 2, is_on, idle(24.5))
            .showing(ABOVE, first + 2..first + 4, is_on, idle(0.5))
    })
}
// ANCHOR_END: programs

// ANCHOR: air_pilot
/// The autopilot for the atmosphere: three numbers, and for each of them a button that turns
/// it on, and a switch that springs back. C++: `AAP`.
fn air_pilot() -> impl Iterator<Item = Element> {
    /// The most letters in each number.
    const LETTERS: [usize; 3] = [6, 6, 3];
    // On the picture, the digits stand beside each other, and behind them `.`, `k`, `M`
    // and `G`.
    let digits = (0..10).map(|digit| 1126.0 + 9.0 * f64::from(digit));
    let letters = digits.chain([1215.5, 1229.5, 1238.5, 1248.5]);
    let letters = letters.map(|left| [left, left + 9.0].map(|x| x / PICTURE.x));
    let letters = Change::Letter(letters.collect());
    let rows = Goal::ALL.into_iter().zip(LETTERS).enumerate();
    rows.flat_map(move |(row, (goal, count))| {
        let top = 149.0 + 46.0 * row as f64;
        let button = Area::flat([90.0, top, 104.0, top + 14.0]);
        let first = 72 + 4 * row;
        let button = Element::touched([(button, Act::Order(Order::Follow(goal)))])
            .showing(
                AIR_PILOT,
                first..first + 4,
                Reading::Follows(goal),
                pieces(0.0, [[0.0, 0.0], [0.0, 14.0]]),
            );
        let switch = [111.0, top + 19.0, 155.0, top + 32.0];
        let first = 84 + 4 * row;
        let switch = sides(switch, [-1.0, 1.0].map(|way| Act::Wish(goal, way)));
        let switch = Element::touched(switch).showing(
            AIR_PILOT,
            first..first + 4,
            Reading::Hand,
            pieces(-1.0, [[32.0, 0.0], [0.0, 0.0], [16.0, 0.0]]),
        );
        let number = (0..count).fold(Element::default(), |number, place| {
            let first = 24 * row + 4 * place;
            let letter = Reading::Letter(goal, place);
            number.showing(AIR_PILOT, first..first + 4, letter, letters.clone())
        });
        [button, switch, number]
    })
}
// ANCHOR_END: air_pilot

/// The numbers of the twelve buttons beside a display, and their upper left corners.
fn buttons() -> impl Iterator<Item = (usize, [f64; 2])> {
    (0..12).map(|number| {
        let [column, row] = [number / 6, number % 6].map(|part| part as f64);
        (number, [348.0 * column, 100.0 + 41.0 * row])
    })
}

/// The buttons around a display. C++: `MfdButtonRow`, `MfdButtonCol`.
fn knobs(side: Side, left: f64) -> Element {
    let columns = buttons().map(|(number, [x, top])| {
        let area = [x, top, x + 25.0, top + 18.0];
        (area, Knob::Function(number))
    });
    let row = [
        ([51.0, 359.0, 77.0, 377.0], Knob::Power),
        ([265.0, 359.0, 291.0, 377.0], Knob::Select),
        ([295.0, 359.0, 321.0, 377.0], Knob::Menu),
    ];
    let touch = columns.chain(row).map(|([from, top, to, bottom], knob)| {
        let area = Area::flat([left + from, top, left + to, bottom]);
        (area, Act::Press(side, knob))
    });
    Element::touched(touch.collect::<Vec<_>>())
}

// ANCHOR: tanks
/// The tanks in the order of the display: for the main engines, for the small thrusters
/// and, if there are any, for the ramjets.
pub(super) fn tanks_shown(has_ramjets: bool) -> &'static [usize] {
    if has_ramjets { &[1, 2, 0] } else { &[0, 1] }
}

/// The bars for the propellant. C++: `FuelMFD::Redraw`.
fn tanks(has_ramjets: bool) -> Element {
    let group = FUEL[usize::from(!has_ramjets)];
    let shown = tanks_shown(has_ramjets).iter().enumerate();
    shown.fold(Element::default(), |bars, (row, &tank)| {
        let upper = 10 + 4 * row;
        bars.showing(
            group,
            upper..upper + 2,
            Reading::Tank(tank),
            slide(-86.0, 1.0),
        )
    })
}

fn sheets(has_ramjets: bool) -> Vec<Sheet> {
    let labels = FRAMES.into_iter().flat_map(|(display, left)| {
        buttons().map(move |(number, [x, top])| {
            sheet([left + x, top, 25.0, 18.0], Text::Label(display, number))
        })
    });
    let left = if has_ramjets { 869.0 } else { 915.0 };
    let shown = tanks_shown(has_ramjets);
    let fuel = sheet([left, 453.0, 222.0, 90.0], Text::Fuel(shown));
    let altitude = sheet([491.0, 452.0, 57.0, 20.0], Text::Altitude);
    labels.chain([fuel, altitude]).collect()
}

/// A place for a text, with its left and its upper edge, its width and its height.
pub(super) fn sheet([left, top, width, height]: [f64; 4], text: Text) -> Sheet {
    let area = Area::flat([left, top, left + width, top + height]);
    Sheet {
        spot: Spot::At(area),
        size: DVec2::new(width, height),
        text,
    }
}
// ANCHOR_END: tanks

/// The switches above the head of the pilot.
fn overhead() -> Panel {
    /// The groups of its mesh.
    const SWITCHES: usize = 1;
    let up_and_down = |[left, top]: [f64; 2], acts: [Order; 2]| {
        let area = [left, top, left + 26.0, top + 52.0];
        Element::touched(halves(area, acts.map(Act::Order)))
    };
    let mut elements = Vec::new();
    let mut put = |first: usize, element: Element, reading| {
        elements.push(element.showing(SWITCHES, first..first + 4, reading, flips()));
    };
    for (first, left, device) in [
        (0, 434.0, Device::Hatch),
        (4, 480.0, Device::InnerLock),
        (8, 526.0, Device::OuterLock),
        (44, 846.0, Device::Radiator),
    ] {
        let turns = [Turn::Open, Turn::Close].map(|turn| Order::Operate(device, turn));
        put(
            first,
            up_and_down([left, 192.0], turns),
            Reading::Put(device),
        );
    }
    for (first, left, lamp) in
        [(16, 754.0, Lamp::Strobe), (20, 800.0, Lamp::Navigation)]
    {
        let turns = [true, false].map(|is_on| Order::Put(Toggle::Lamp(lamp), is_on));
        put(
            first,
            up_and_down([left, 192.0], turns),
            Reading::On(Toggle::Lamp(lamp)),
        );
    }
    let search = [Order::Next, Order::Previous].map(|turn| turn(Dial::SearchLight));
    put(
        12,
        up_and_down([708.0, 192.0], search),
        Reading::SearchLight,
    );
    for (valve, column) in (0..5).zip((0..).map(f64::from)) {
        let turns = [true, false].map(|is_on| Order::Put(Toggle::Valve(valve), is_on));
        let place = [388.0 + 46.0 * column, 42.0];
        put(
            24 + 4 * valve,
            up_and_down(place, turns),
            Reading::On(Toggle::Valve(valve)),
        );
    }
    Panel {
        console: Console {
            mesh: Form::File("DG/dg_2dpanel1"),
            elements,
            // The original draws this text into a picture that is wider than its place on
            // the panel. The units of the drawing are those of the picture.
            sheets: vec![Sheet {
                size: DVec2::new(246.0, 246.0 * 32.0 / 184.0),
                ..sheet([401.0, 127.0, 184.0, 32.0], Text::Pressures)
            }],
            ..Console::default()
        },
        size: DVec2::new(WIDTH, 283.0),
        edge: Edge::Top,
        neighbors: [None, None, None, Some(0)],
    }
}
