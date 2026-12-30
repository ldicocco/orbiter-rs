//! The two panels of the Shuttle-A, and its cockpit: what is where.
//!
//! Port of: Src/Vessel/ShuttleA/ShuttleA.cpp, Src/Vessel/ShuttleA/InstrVs.cpp,
//!   Src/Vessel/ShuttleA/adiball.cpp, Src/Vessel/ShuttleA/adictrl.cpp,
//!   Src/Vessel/ShuttleA/airlockswitch.cpp, Src/Vessel/ShuttleA/auxpodctrl.cpp,
//!   Src/Vessel/ShuttleA/dockcvrswitch.cpp, Src/Vessel/ShuttleA/gearswitch.cpp,
//!   Src/Vessel/ShuttleA/hudbutton.cpp, Src/Vessel/ShuttleA/mfdbutton.cpp,
//!   Src/Vessel/ShuttleA/navbutton.cpp, Src/Vessel/ShuttleA/needlepair.cpp,
//!   Src/Vessel/ShuttleA/payloadctrl.cpp, Src/Vessel/ShuttleA/rcsswitch.cpp,
//!   Src/Vessel/ShuttleA/sliderpair.cpp, Src/Vessel/ShuttleA/switches.cpp
//!
//! There is no file with the mesh of the main panel. It is made here, piece by piece. All
//! numbers are pixels of the panel or of one of its pictures.

mod room;
#[cfg(test)]
mod tests;
mod texts;

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use orbiter_core::autopilot::Direction;
use orbiter_core::glam::{DVec2, DVec3, dvec2, dvec3};
use orbiter_core::hud::Mode;
use orbiter_core::mfd::Knob;
use orbiter_core::panel::{Area, Change, Edge, Face, Plane, Strip, drum};
use orbiter_core::vessel::{Device, Group};

use super::glider::{halves, sheet, sides, slide};
use super::workbench::{Picture, Workbench};
use super::{
    Act, Axis, Console, Element, Form, Grip, Panel, Reading, Sheet, Spot, Text,
    pieces_of,
};
use crate::animations::Turn;
use crate::autopilots::Program;
use crate::displays::Side;
use crate::orders::{Dial, Order, Toggle};
use crate::pilot::{Control, Lever};

pub(in crate::panels) use self::room::room;

/// Both panels. C++: `ShuttleA::clbkLoadPanel2D`.
pub(super) fn panels() -> Vec<Panel> {
    vec![main(), overhead()]
}

// ANCHOR: groups
/// The size of the picture of the panel.
const BOARD: DVec2 = dvec2(2048.0, 1024.0);
/// The size of the picture with switches, needles and digits, and of that of the ball.
const SMALL: DVec2 = Strip::PICTURE;

/// The pictures of the main panel.
const PICTURES: [Picture; 3] = [
    ("ShuttleA/panel2d.dds", BOARD),
    ("ShuttleA/panel_el.dds", SMALL),
    ("Common/adiball_grey.dds", SMALL),
];

/// Its groups, from back to front: tapes and the ball behind the windows of the panel, the
/// panel itself, what is in front of it, and the displays.
const TAPES: usize = 0;
const BALL: usize = 1;
const FRONT: usize = 2;
const DIALS: usize = 3;
const NEEDLES: usize = 4;
const MARKS: usize = 5;
const SCREENS: [usize; 2] = [6, 7];
/// The number of the picture for each group.
const PICTURE_OF: [usize; 8] = [1, 2, 0, 0, 1, 2, 0, 0];

/// The size of the main panel.
const SIZE: DVec2 = dvec2(1280.0, 382.0);
/// The left edges of both displays.
const DISPLAYS: [(Side, f64); 2] = [(Side::Left, 56.0), (Side::Right, 966.0)];
// ANCHOR_END: groups

// ANCHOR: main
/// The main panel. C++: `ShuttleA::DefineMainPanel`.
fn main() -> Panel {
    let mut bench = Workbench::new(PICTURES);
    for picture in PICTURE_OF {
        bench.begin(picture);
    }
    let whole = Area::flat([0.0, 0.0, SIZE.x, SIZE.y]);
    bench.square(FRONT, whole, [0.0, BOARD.y - SIZE.y, SIZE.x, BOARD.y]);
    for (group, (_, left)) in SCREENS.into_iter().zip(DISPLAYS) {
        let area = Area::flat([left, 84.0, left + 260.0, 344.0]);
        bench.square(group, area, [0.0, 0.0, BOARD.x, BOARD.y]);
    }
    let mut elements = ball(&mut bench);
    elements.extend(tapes(&mut bench));
    elements.extend(gauges(&mut bench));
    elements.extend(levers(&mut bench));
    elements.extend(programs(&mut bench));
    elements.extend(head_up(&mut bench));
    elements.extend(ball_dials(&mut bench));
    elements.extend(pods(&mut bench));
    elements.push(thrusters(&mut bench));
    elements.extend(DISPLAYS.map(|(side, left)| knobs(side, left)));
    let labels = DISPLAYS.into_iter().flat_map(|(side, left)| {
        buttons().map(move |(number, [x, y])| {
            // The letters are in the middle of the buttons.
            let label = Text::Label(side, number);
            sheet([left + x + 4.5, y, 25.0, 18.0], label)
        })
    });
    let engines = [
        (565.0, Group::Pods),
        (628.0, Group::Main),
        (691.0, Group::Hover),
    ];
    let thrust = engines.map(|(x, group)| (x, Text::Thrust(group)));
    let stocks = [(482.0, 0), (419.0, 1)].map(|(x, tank)| (x, Text::Stock(tank)));
    let readouts = thrust.into_iter().chain(stocks);
    let readouts = readouts.map(|(x, text)| sheet([x - 14.0, 146.0, 25.0, 15.0], text));
    let attitude = sheet([743.5, 214.5, 147.0, 47.0], Text::Attitude);
    Panel {
        console: Console {
            mesh: bench.finish(),
            screens: Side::BOTH.into_iter().zip(SCREENS).collect(),
            hidden: Vec::new(),
            elements,
            sheets: labels.chain(readouts).chain([attitude]).collect(),
        },
        size: SIZE,
        edge: Edge::Bottom(0.0),
        neighbors: [None, None, Some(1), None],
    }
}
// ANCHOR_END: main

/// Other pieces of one of the small pictures.
fn small<const N: usize>(from: f64, shifts: [[f64; 2]; N]) -> Change {
    pieces_of(SMALL, from, shifts)
}

/// Other pieces of the large picture.
fn large<const N: usize>(from: f64, shifts: [[f64; 2]; N]) -> Change {
    pieces_of(BOARD, from, shifts)
}

/// A square around a place.
fn around(center: DVec2, half: DVec2) -> Area {
    let [from, to] = [center - half, center + half];
    Area::flat([from.x, from.y, to.x, to.y])
}

/// A strip that leads away from a center in a direction, which is clockwise from the right.
/// It begins and ends at the two distances.
fn strip(center: DVec2, angle: f64, [near, far]: [f64; 2], half: f64) -> Area {
    let ahead = DVec2::from_angle(angle).extend(0.0);
    let aside = DVec2::from_angle(angle + FRAC_PI_2).extend(0.0);
    Area {
        corner: center.extend(0.0) + near * ahead - half * aside,
        right: (far - near) * ahead,
        down: 2.0 * half * aside,
    }
}

/// The same area for a picture that lies on its side.
fn on_its_side(
    Area {
        corner,
        right,
        down,
    }: Area,
) -> Area {
    Area {
        corner,
        right: down,
        down: right,
    }
}

/// A turn around a place, by an angle for a value of 1.
fn turn(center: DVec2, angle: f64, rest: f64) -> Change {
    Change::Turn {
        hinge: center.extend(0.0),
        axis: DVec3::Z,
        angle,
        rest,
    }
}

/// A way to the right for a value of 1.
fn aside(right: f64) -> Change {
    Change::Slide {
        way: DVec3::X * right,
        rest: 0.0,
    }
}

// ANCHOR: ball
/// The ball for the attitude, and the marks around it. C++: `ADIBall::AddMeshData2D`.
fn ball(bench: &mut Workbench) -> Vec<Element> {
    const MIDDLE: DVec2 = dvec2(817.0, 113.0);
    const RADIUS: f64 = 68.0;
    /// How far a mark goes to each side.
    const REACH: f64 = 41.0;
    let plane = Plane {
        right: DVec3::X * RADIUS,
        up: DVec3::NEG_Y * RADIUS,
        ..Plane::flat(MIDDLE.x, MIDDLE.y)
    };
    let mut mark = |area, piece, reading, change| {
        let corners = bench.square(MARKS, area, piece);
        Element::default().showing(MARKS, corners, reading, change)
    };
    let leaning = Area::flat([
        MIDDLE.x - 5.0,
        MIDDLE.y - 59.0,
        MIDDLE.x + 5.0,
        MIDDLE.y - 47.0,
    ]);
    // The needles reach from one side beyond the middle to the edge on the other one.
    let needle = |angle| strip(MIDDLE, angle, [-40.0, 67.0], 4.0);
    let left = 140.0 - 99.5 * 40.0 / 67.0;
    let edge = |angle| on_its_side(strip(MIDDLE, angle, [73.0, 83.0], 4.0));
    let rate = [36.5, 491.5, 23.5, 510.5];
    let flag = Area::flat([
        MIDDLE.x - 77.5,
        MIDDLE.y - 59.5,
        MIDDLE.x - 57.5,
        MIDDLE.y - 51.5,
    ]);
    vec![
        Element::face(BALL, 0, Face::Globe(plane)),
        mark(
            leaning,
            [1.0, 488.0, 19.0, 511.0],
            Reading::Roll,
            turn(MIDDLE, 1.0, 0.0),
        ),
        mark(
            needle(0.0),
            [left, 511.5, 239.5, 500.5],
            Reading::Needle(1),
            slide(-RADIUS, 0.0),
        ),
        mark(
            needle(FRAC_PI_2),
            [left, 500.5, 239.5, 511.5],
            Reading::Needle(0),
            aside(RADIUS),
        ),
        mark(
            flag,
            [40.5, 492.5, 60.5, 500.5],
            Reading::Flag,
            small(0.0, [[0.0, 0.0], [20.0, 0.0], [40.0, 0.0]]),
        ),
        mark(edge(0.0), rate, Reading::Rate(0), slide(-REACH, 0.0)),
        mark(edge(FRAC_PI_2), rate, Reading::Rate(1), aside(-REACH)),
        mark(edge(-FRAC_PI_2), rate, Reading::Rate(2), aside(REACH)),
    ]
}
// ANCHOR_END: ball

// ANCHOR: tapes
/// The speed, the altitude and the rate of climb, and how the last one changes.
/// C++: `InstrSpd::AddMeshData2D`, `InstrAlt`, `InstrVS`, `InstrVAcc`.
fn tapes(bench: &mut Workbench) -> Vec<Element> {
    let tapes = [
        (Strip::Speed, 550.0, 68.0),
        (Strip::Altitude, 626.0, 34.0),
        (Strip::Climb, 694.0, 0.0),
    ];
    let mut elements: Vec<_> = tapes
        .into_iter()
        .map(|(face, x, left)| {
            let middle = dvec2(x, 76.0);
            // The upper and the lower edges on the picture change all the time.
            let tape = [left, 0.0, left + 32.0, 0.0];
            let tape = bench.square(TAPES, around(middle, dvec2(16.0, 48.0)), tape);
            for wheel in (0..face.wheels()).rev() {
                let at = middle - dvec2(19.0 + 8.0 * wheel as f64, 0.0);
                let digit = [111.0, 0.0, 121.0, 0.0];
                bench.square(TAPES, around(at, dvec2(4.0, 7.0)), digit);
            }
            // Two small triangles beside the tape, for a high and a low value.
            for (way, edge, end) in [(-11.0, 498.5, 486.0), (11.0, 499.5, 512.0)] {
                let corners = [
                    ([16.0, 0.0], [77.5, edge]),
                    ([5.0, 0.0], [65.0, edge]),
                    ([16.0, way], [77.5, end]),
                ];
                triangle(bench, TAPES, middle, corners);
            }
            Element::face(TAPES, tape.start, Face::Strip(face))
        })
        .collect();
    let corners = [
        ([24.0, 0.0], [66.5, 505.5]),
        ([31.0, -6.0], [71.5, 511.0]),
        ([31.0, 6.0], [61.5, 511.0]),
    ];
    let lift = triangle(bench, NEEDLES, dvec2(694.0, 76.0), corners);
    // The scale beside the needle is that of a root.
    let up = slide(-6.2455, 0.0);
    elements.push(Element::default().showing(NEEDLES, lift, Reading::Lift, up));
    elements
}

/// Three corners, by their ways from a place and by their places on the picture.
fn triangle(
    bench: &mut Workbench,
    group: usize,
    place: DVec2,
    corners: [([f64; 2], [f64; 2]); 3],
) -> std::ops::Range<usize> {
    let corners = corners
        .map(|(way, piece)| ((place + DVec2::from(way)).extend(0.0), piece.into()));
    bench.add(group, corners, &[[0, 1, 2]])
}
// ANCHOR_END: tapes

// ANCHOR: gauges
/// Five windows with two needles each: what the engines burn, and what is in the tanks.
/// C++: `NeedlePair::AddMeshData2D`.
fn gauges(bench: &mut Workbench) -> Vec<Element> {
    /// The height of a scale.
    const SCALE: f64 = 73.0;
    let engine =
        |group| [0, 1].map(|engine| (Reading::Flow(group, engine), 1.0 / 40.0));
    // The scales for the tanks end at 75 and at 3 tons, and at 120 and at 1 kilogram per
    // second.
    let tank = |tank, full: f64, most: f64| {
        [
            (Reading::Tank(tank), full),
            (Reading::Drain(tank), most.recip()),
        ]
    };
    let gauges = [
        (565.0, engine(Group::Pods)),
        (628.0, engine(Group::Main)),
        (691.0, engine(Group::Hover)),
        (482.0, tank(0, 71.5 / 75.0, 120.0)),
        (419.0, tank(1, 2.7 / 3.0, 1.0)),
    ];
    let gauge = |(x, needles): (f64, [(Reading, f64); 2])| {
        let needles = [-1.0, 1.0].into_iter().zip(needles);
        needles.fold(Element::default(), |gauge, (side, (reading, scale))| {
            let corners = [
                ([20.0 * side, -5.0], [61.5, 468.0]),
                ([5.0 * side, 0.0], [78.5, 477.0]),
                ([20.0 * side, 5.0], [61.5, 486.0]),
            ];
            let needle = triangle(bench, NEEDLES, dvec2(x, 242.5), corners);
            gauge.showing(NEEDLES, needle, reading, slide(-SCALE * scale, 0.0))
        })
    };
    gauges.map(gauge).into()
}
// ANCHOR_END: gauges

// ANCHOR: levers
/// Three pairs of levers on drums. A hand between two levers takes both.
/// C++: `SliderPair::AddMeshData2D`, `ProcessMouse2D`.
fn levers(bench: &mut Workbench) -> Vec<Element> {
    /// The eye in front of the panel.
    const EYE: DVec3 = dvec3(625.0, 218.0, -2000.0);
    /// The four sides of a handle and its front.
    const SIDES: [[u16; 3]; 10] = [
        [0, 1, 2],
        [3, 2, 1],
        [4, 5, 0],
        [1, 0, 5],
        [5, 7, 1],
        [3, 1, 7],
        [7, 6, 3],
        [2, 3, 6],
        [6, 4, 2],
        [0, 2, 4],
    ];
    let pairs = [
        (Lever::Main, 625.5, 0.0, [599.0, 652.0]),
        (Lever::Hover, 697.5, 1.0, [671.0, 729.0]),
        (Lever::Pods, 553.5, 2.0, [527.0, 580.0]),
    ];
    let mut pair = |(lever, x, color, [left, right]): (_, f64, f64, [f64; 2])| {
        let grip = |engine| {
            Act::Pull(Grip {
                lever,
                engine: Some(engine),
                marks: [9.0, 122.0, 139.0, 278.0].map(|pixel| pixel / 139.0),
            })
        };
        let area = |left, right| Area::flat([left, 241.0, right, 380.0]);
        let touch = [
            (area(left, left + 41.0), grip(0)),
            (area(left + 12.0, right), grip(1)),
        ];
        [0, 1]
            .into_iter()
            .fold(Element::touched(touch), |pair, engine| {
                let side = f64::from(u8::from(engine == 1));
                let hinge = dvec3(x - 12.5 + 25.0 * side, 363.0, 0.0);
                // On the picture, the handles are beside each other, and the left ones
                // above the right ones.
                let place = dvec2(31.0 * color, 22.0 * (side - 1.0));
                let front = [[6.0, 451.0], [26.0, 451.0], [6.0, 461.0], [26.0, 461.0]];
                let foot = [[1.0, 446.0], [31.0, 446.0], [1.0, 466.0], [31.0, 466.0]];
                let pieces = front.into_iter().chain(foot);
                let corners = drum::corners(hinge)
                    .into_iter()
                    .zip(pieces)
                    .map(|(corner, piece)| (corner.place, place + DVec2::from(piece)));
                let handle = bench.add(NEEDLES, corners, &SIDES);
                let reading = Reading::Engine(lever, engine);
                pair.showing(NEEDLES, handle, reading, drum::turn(hinge, EYE))
            })
    };
    pairs.map(&mut pair).into()
}
// ANCHOR_END: levers

/// Buttons in a row, each 42 by 32 pixels large. A button that shines shows its
/// picture; the others show the panel behind it.
struct Row {
    /// The left edge of the first one.
    left: f64,
    /// Where the picture of the first one begins.
    piece: DVec2,
}

impl Row {
    /// The distance of two buttons.
    const STEP: f64 = 44.0;

    fn area(&self, number: usize) -> Area {
        let left = self.left + Self::STEP * number as f64;
        Area::flat([left, 17.0, left + 42.0, 48.0])
    }

    /// A button that shines when a reading says 1.
    fn button(
        &self,
        bench: &mut Workbench,
        number: usize,
        order: Order,
        reading: Reading,
    ) -> Element {
        let left = self.left + Self::STEP * number as f64;
        let area = Area::flat([left, 16.5, left + 42.0, 48.5]);
        let from = self.piece + dvec2(42.0 * number as f64, 0.0);
        // Its picture is as high as nothing until its lower edge comes down.
        let piece = [from.x, from.y, from.x + 42.0, from.y];
        let corners = bench.square(DIALS, area, piece);
        Element::touched([(self.area(number), Act::Order(order))]).showing(
            DIALS,
            corners.start + 2..corners.end,
            reading,
            large(0.0, [[0.0, 0.0], [0.0, 32.0]]),
        )
    }
}

/// The programs with a button of their own, from left to right.
const PROGRAMS: [Program; 6] = [
    Program::Toward(Direction::Antinormal),
    Program::Toward(Direction::Normal),
    Program::Toward(Direction::Retrograde),
    Program::Toward(Direction::Prograde),
    Program::HoldLevel,
    Program::KillRotation,
];

/// The buttons of the autopilots. C++: `NavButton`.
fn programs(bench: &mut Workbench) -> [Element; 6] {
    let row = Row {
        left: 105.0,
        piece: BOARD - dvec2(297.0, 32.5),
    };
    let mut place = 0..;
    PROGRAMS.map(|program| {
        let number = place.next().unwrap_or_default();
        let order = Order::Autopilot(program);
        row.button(bench, number, order, Reading::Program(program))
    })
}

/// The buttons for the head-up display. C++: `HUDButton`.
fn head_up(bench: &mut Workbench) -> Vec<Element> {
    let row = Row {
        left: 956.0,
        piece: BOARD - dvec2(297.0, 64.5),
    };
    let off = Area::flat([912.0, 17.0, 954.0, 48.0]);
    let off = Element::touched([(off, Act::Order(Order::HeadUpOff))]);
    let modes = [Mode::Orbit, Mode::Surface, Mode::Docking];
    let modes = modes.into_iter().enumerate().map(|(number, mode)| {
        let order = Order::HeadUp(mode);
        row.button(bench, number, order, Reading::HeadUp(mode))
    });
    std::iter::once(off).chain(modes).collect()
}

/// Where on the picture a small switch is down, in the middle, and up.
const FLIPS: [f64; 3] = [42.0, 0.0, 21.0];
/// The same for one that is on when it is down.
const TURNED: [f64; 3] = [21.0, 0.0, 42.0];

/// Gives an element a small switch, whose upper left corner is at a place.
/// C++: `ADICtrl::AddMeshData2D`.
fn flip(
    bench: &mut Workbench,
    element: Element,
    [left, top]: [f64; 2],
    (reading, pieces): (Reading, [f64; 3]),
) -> Element {
    let area = Area::flat([left, top, left + 21.0, top + 32.0]);
    let corners = bench.square(DIALS, area, [1968.0, 941.0, 1989.0, 973.0]);
    let pieces = large(-1.0, pieces.map(|right| [right, 0.0]));
    element.showing(DIALS, corners, reading, pieces)
}

// ANCHOR: ball_dials
/// The two dials and the switches of the ball. C++: `ADICtrl`.
// DIVERGES: in the original, the left mouse button turns a dial back, and the right one
// turns it on. Here a dial has two sides, like those of the Delta-glider.
fn ball_dials(bench: &mut Workbench) -> Vec<Element> {
    let dials = [
        (Dial::Yardstick, Reading::Yardstick, 776.0, 2.0),
        (Dial::Aim, Reading::Aim, 858.0, 1.0),
    ];
    let mut elements = Vec::from(dials.map(|(dial, reading, x, rest)| {
        let turns = [Order::Previous(dial), Order::Next(dial)].map(Act::Order);
        let middle = dvec2(x, 301.0);
        let piece = [2035.5, 940.5, 2046.5, 973.5];
        let needle = bench.square(DIALS, around(middle, dvec2(5.5, 16.5)), piece);
        Element::touched(sides([x - 18.0, 283.0, x + 18.0, 319.0], turns)).showing(
            DIALS,
            needle,
            reading,
            turn(middle, FRAC_PI_4, rest),
        )
    }));
    for (axis, x) in [
        (Axis::Roll, 786.0),
        (Axis::Pitch, 806.0),
        (Axis::Yaw, 826.0),
    ] {
        let shifts = [1, -1].map(|degree| Act::Repeat(Order::Shift(axis, degree)));
        let touch = halves([x + 2.0, 340.0, x + 19.0, 372.0], shifts);
        let looks = (Reading::Hand, FLIPS);
        elements.push(flip(bench, Element::touched(touch), [x, 340.0], looks));
    }
    // The first of these switches is up for the ship, and down for the aim.
    for (toggle, x, upper, pieces) in [
        (Toggle::AimOffset, 740.0, false, TURNED),
        (Toggle::AngleRates, 866.0, true, FLIPS),
    ] {
        let puts = [upper, !upper].map(|is_on| Act::Order(Order::Put(toggle, is_on)));
        let touch = halves([x + 2.0, 340.0, x + 19.0, 372.0], puts);
        let looks = (Reading::On(toggle), pieces);
        elements.push(flip(bench, Element::touched(touch), [x, 340.0], looks));
    }
    let zero = Area::flat([765.0, 340.0, 782.0, 372.0]);
    elements.push(Element::touched([(zero, Act::Order(Order::NoOffset))]));
    elements
}
// ANCHOR_END: ball_dials

// ANCHOR: pods
/// The angles of the engines that turn: two needles, three buttons, two switches.
/// C++: `AuxPodCtrl`.
fn pods(bench: &mut Workbench) -> Vec<Element> {
    let mut elements = Vec::new();
    // To the left is retro, down is hover, to the right is ahead.
    for (pod, x) in [(0, 417.0), (1, 481.0)] {
        let middle = dvec2(x, 282.0);
        let needle = on_its_side(strip(middle, PI, [4.0, 28.0], 1.7));
        let needle = bench.square(DIALS, needle, [2007.5, 939.5, 2012.5, 909.5]);
        let wish = on_its_side(strip(middle, PI, [26.0, 32.0], 5.0));
        let wish = bench.square(DIALS, wish, [2006.5, 932.5, 1992.5, 939.5]);
        let tilt = Reading::Engine(Lever::Tilt(None), pod);
        let element = Element::default()
            .showing(DIALS, needle, tilt, turn(middle, -PI, 0.0))
            .showing(DIALS, wish, Reading::Wish(pod), turn(middle, -PI, 0.0));
        elements.push(element);
    }
    for (degrees, x) in [(0, 390.0), (90, 413.0), (180, 436.0)] {
        let area = Area::flat([x, 348.0, x + 17.0, 364.0]);
        let order = Act::Order(Order::Tilt(None, degrees));
        // The lamp below shows a transparent pixel of the picture until it is lit.
        let lamp = Area::flat([x + 4.0, 369.0, x + 13.0, 371.0]);
        let lamp = bench.square(DIALS, lamp, [2002.0, 976.0, 2002.0, 976.0]);
        let light = large(0.0, [[-1452.0, -258.0], [0.0, 0.0]]);
        let button = Element::touched([(area, order)]);
        elements.push(button.showing(DIALS, lamp, Reading::Turning(degrees), light));
    }
    // A hand between the two switches takes both.
    let levers = [0, 1].map(|pod| Lever::Tilt(Some(pod)));
    let areas = [[467.0, 342.0, 497.0, 370.0], [476.0, 342.0, 506.0, 370.0]];
    let touch = areas.into_iter().zip(levers).flat_map(|(area, lever)| {
        let holds = [Control::Raise(lever), Control::Lower(lever)];
        halves(area, holds.map(Act::Hold))
    });
    let mut switches = Element::touched(touch.collect::<Vec<_>>());
    for (x, lever) in [466.0, 486.0].into_iter().zip(levers) {
        switches = flip(bench, switches, [x, 341.0], (Reading::Push(lever), FLIPS));
    }
    elements.push(switches);
    elements
}
// ANCHOR_END: pods

/// The switch for the small thrusters, and the word beside it. C++: `RCSSwitch`,
/// `RCSIndicator`.
fn thrusters(bench: &mut Workbench) -> Element {
    let switch = Area::flat([390.5, 52.5, 409.5, 95.5]);
    let switch = bench.square(NEEDLES, switch, [0.5, 468.5, 19.5, 511.5]);
    let word = Area::flat([388.0, 102.0, 428.0, 113.0]);
    let word = bench.square(NEEDLES, word, [122.5, 468.5, 162.5, 479.5]);
    let turns = [Order::Next, Order::Previous].map(|turn| turn(Dial::Thrusters));
    Element::touched(halves([389.0, 52.0, 411.0, 94.0], turns.map(Act::Order)))
        .showing(
            NEEDLES,
            switch,
            Reading::Thrusters,
            small(0.0, [[0.0, 0.0], [20.0, 0.0], [40.0, 0.0]]),
        )
        .showing(
            NEEDLES,
            word,
            Reading::Thrusters,
            small(0.0, [[0.0, -70.0], [0.0, -80.0], [0.0, -90.0]]),
        )
}

/// The numbers of the twelve buttons beside a display, and their upper left corners, seen
/// from the left edge of the display.
fn buttons() -> impl Iterator<Item = (usize, [f64; 2])> {
    (0..12).map(|number| {
        let [column, row] = [number / 6, number % 6].map(|part| part as f64);
        (number, [310.0 * column - 38.0, 109.0 + 38.0 * row])
    })
}

/// The buttons around a display. C++: `MFDButtonCol`, `MFDButtonRow`.
// DIVERGES: beside the right display, the buttons of the original can only be pressed at
// their left edge.
fn knobs(side: Side, left: f64) -> Element {
    let columns = buttons().map(|(number, [x, top])| {
        let area = [left + x, top, left + x + 34.0, top + 27.0];
        (area, Knob::Function(number))
    });
    let row = [
        (63.0, Knob::Power),
        (113.0, Knob::Select),
        (163.0, Knob::Menu),
    ];
    let row = row.map(|(x, knob)| ([left + x, 349.0, left + x + 37.0, 368.0], knob));
    let touch = columns.chain(row);
    let touch = touch.map(|(area, knob)| (Area::flat(area), Act::Press(side, knob)));
    Element::touched(touch.collect::<Vec<_>>())
}

/// What closes a door, and what opens it.
fn turns_of_door(device: Device) -> [Order; 2] {
    [Turn::Close, Turn::Open].map(|turn| Order::Operate(device, turn))
}

// ANCHOR: overhead
/// The panel above, with its switches for doors and for cargo.
/// C++: `ShuttleA::DefineOverheadPanel`.
fn overhead() -> Panel {
    /// The group with everything that moves.
    const SWITCHES: usize = 2;
    // Down is open, and up is closed.
    let pieces = || small(-1.0, [[40.0, 0.0], [20.0, 0.0], [0.0, 0.0]]);
    let words = |closed: f64, open: f64| {
        small(
            0.0,
            [[0.0, -10.0 * closed], [0.0, -10.0 * open], [0.0, 0.0]],
        )
    };
    let door = |place: [f64; 2], first: usize, word: usize, device| {
        let [left, top] = place;
        let area = [left, top, left + 22.0, top + 42.0];
        Element::touched(halves(area, turns_of_door(device).map(Act::Order)))
            .showing(SWITCHES, first..first + 4, Reading::Put(device), pieces())
            .showing(
                SWITCHES,
                word..word + 4,
                Reading::Stage(device),
                words(6.0, 5.0),
            )
    };
    let mut elements = vec![
        door([530.0, 39.0], 0, 52, Device::OuterLock),
        door([582.0, 39.0], 4, 56, Device::InnerLock),
        door([530.0, 133.0], 8, 48, Device::NoseCone),
    ];
    // Up are the legs that are stretched out, and the ship stands high.
    let legs = [Turn::Open, Turn::Close].map(|turn| Order::Operate(Device::Gear, turn));
    let legs = halves([582.0, 133.0, 604.0, 175.0], legs.map(Act::Order));
    let up = small(-1.0, [[0.0, 0.0], [20.0, 0.0], [40.0, 0.0]]);
    elements.push(
        Element::touched(legs)
            .showing(SWITCHES, 12..16, Reading::Put(Device::Gear), up)
            .showing(
                SWITCHES,
                44..48,
                Reading::Stage(Device::Gear),
                words(4.0, 3.0),
            ),
    );
    // The first three holds are on the right side.
    elements.extend((0..6).map(|hold| {
        let [column, row] = [1 - hold / 3, hold % 3].map(|part| part as f64);
        let [left, top] = [723.0 + 53.0 * column, 50.0 + 46.0 * row];
        let area = Area::flat([left, top, left + 42.0, top + 31.0]);
        let first = 16 + 4 * hold;
        Element::touched([(area, Act::Order(Order::Clamp(hold)))]).showing(
            SWITCHES,
            first..first + 4,
            Reading::Hold(hold),
            small(0.0, [[0.0, 0.0], [42.0, 0.0], [84.0, 0.0]]),
        )
    }));
    let arm = [false, true].map(|is_on| Order::Put(Toggle::Clamps, is_on));
    let arm = halves([850.0, 90.0, 872.0, 132.0], arm.map(Act::Order));
    let is_armed = Reading::On(Toggle::Clamps);
    elements.push(
        Element::touched(arm)
            .showing(SWITCHES, 40..44, is_armed, pieces())
            .showing(
                SWITCHES,
                60..64,
                is_armed,
                small(-1.0, [[0.0, -20.0], [0.0, 0.0], [0.0, -10.0]]),
            ),
    );
    // The piece of the picture with the tanks and the pipes.
    let pipes = Spot::On {
        group: 1,
        first: 0,
        piece: [118.0, 19.0, 254.0, 243.0].map(|edge| edge / 256.0),
    };
    let pipes = Sheet {
        spot: pipes,
        size: dvec2(136.0, 224.0),
        text: Text::Propellant,
    };
    Panel {
        console: Console {
            mesh: Form::File("ShuttleA/ShuttleA_2dpanel1"),
            elements,
            sheets: vec![pipes],
            ..Console::default()
        },
        size: dvec2(1280.0, 299.0),
        edge: Edge::Top,
        neighbors: [None, None, None, Some(0)],
    }
}
// ANCHOR_END: overhead
