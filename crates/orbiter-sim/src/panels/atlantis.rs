//! The cockpit of the Space Shuttle: seats for the commander and the pilot, and a place at
//! the window to the payload bay.
//!
//! Port of: Src/Vessel/Atlantis/Atlantis/Atlantis.cpp, Src/Vessel/Atlantis/Atlantis/PlBayOp.cpp
//! Not ported: the brightness of the displays
//!
//! All places are in meters in the axes of the ship: x to the right, y up, z forward.

use orbiter_core::camera::{Heading, Lean};
use orbiter_core::glam::{DVec3, dvec2, dvec3};
use orbiter_core::mfd::Knob;
use orbiter_core::panel::Area;
use orbiter_core::vessel::Device;

use super::cockpit::{ALL, turn};
use super::{
    Act, Chair, Console, Element, Form, Reading, Room, Sheet, Spot, Text, pair,
};
use crate::bay::BaySwitch;
use crate::displays::{FEW, Side};
use crate::orders::Order;

/// The numbers of the mesh groups. The displays follow each other, and so do the strips
/// with their labels, the switches, and the windows with a word.
const FIRST_SCREEN: usize = 33;
const FIRST_STRIP: usize = 44;
const FIRST_SWITCH: usize = 60;
const FIRST_WORD: usize = 226;
/// Two squares before the seats for renderers that draw the head-up display on them.
const HEAD_UP: usize = 59;

/// The cockpit. C++: `Atlantis::clbkLoadVC`.
pub(super) fn room() -> Room {
    let screens = DISPLAYS.iter().zip(FIRST_SCREEN..);
    let mut elements: Vec<_> = DISPLAYS.iter().map(knobs).collect();
    elements.extend(switches());
    Room {
        console: Console {
            mesh: Form::File("Atlantis/AtlantisVC"),
            screens: screens
                .map(|(display, group)| (display.side, group))
                .collect(),
            hidden: vec![HEAD_UP],
            elements,
            sheets: sheets(),
        },
        chairs: chairs(),
        lights: None,
        // Through the windows in the back one sees the payload bay.
        outside: vec![1],
    }
}

// ANCHOR: seats
/// The commander on the left, the pilot on the right, and whoever works with the payload.
/// This one stands behind them and looks back.
fn chairs() -> Vec<Chair> {
    let heading = |[azimuth, elevation]: [f64; 2]| Heading {
        azimuth: azimuth.to_radians(),
        elevation: elevation.to_radians(),
    };
    let lean = |way: [f64; 3], angles| Lean {
        way: way.into(),
        heading: heading(angles),
    };
    let glass = |x: f64| {
        const SIZE: f64 = 0.176_558;
        let [right, down] = [DVec3::X * SIZE, DVec3::NEG_Y * SIZE];
        Some(Area {
            corner: dvec3(x, 2.523_535, 14.969) - 0.5 * (right + down),
            right,
            down,
        })
    };
    let forward = lean([0.0, 0.0, 0.3], [0.0, 0.0]);
    let [left, right] = [[-0.3, 0.0, 0.0], [0.3, 0.0, 0.0]];
    let chair = |eyes: [f64; 3], leans, neighbors| Chair {
        eyes: eyes.into(),
        ahead: Heading::default(),
        glass: None,
        leans,
        neighbors,
        passenger: None,
        body: Vec::new(),
    };
    vec![
        Chair {
            glass: glass(-0.671_257),
            ..chair(
                [-0.67, 2.55, 14.4],
                [
                    forward,
                    lean(left, [75.0, -5.0]),
                    lean(right, [-20.0, -27.0]),
                ],
                [None, Some(1), None, Some(2)],
            )
        },
        Chair {
            glass: glass(0.671_257),
            ..chair(
                [0.67, 2.55, 14.4],
                [
                    forward,
                    lean(left, [20.0, -27.0]),
                    lean(right, [-75.0, -5.0]),
                ],
                [Some(0), None, None, Some(2)],
            )
        },
        // To the window above, to the panel R13L, and to the other window.
        Chair {
            ahead: heading([180.0, 0.0]),
            ..chair(
                [0.4, 3.15, 13.0],
                [
                    lean([0.0, -0.1, -0.1], [0.0, 80.0]),
                    lean([0.3, -0.3, 0.15], [60.0, -50.0]),
                    lean([-0.8, 0.0, 0.0], [0.0, 0.0]),
                ],
                [Some(1), Some(0), None, Some(0)],
            )
        },
    ]
}
// ANCHOR_END: seats

// ANCHOR: displays
/// A display with its button for power and a row of six buttons below it.
struct Display {
    side: Side,
    /// The upper left, the upper right and the lower left corner of the row.
    row: [[f64; 3]; 3],
    power: [f64; 3],
}

impl Display {
    /// On the front, between these edges, at this height and depth of the upper edge.
    const fn ahead(
        side: Side,
        [left, right]: [f64; 2],
        [y, z]: [f64; 2],
        power: [f64; 3],
    ) -> Self {
        Self {
            side,
            row: [[left, y, z], [right, y, z], [left, y - 0.021, z]],
            power,
        }
    }
}

/// Two for the commander, two for the pilot, five between them, and one at the back.
/// C++: `Atlantis::RegisterVC_CdrMFD` and its neighbors.
const DISPLAYS: [Display; 10] = {
    use Side::{Left, Number, Right};
    let ahead = Display::ahead;
    [
        ahead(
            Left,
            [-0.9239, -0.7448],
            [2.0490, 15.0595],
            [-0.950, 2.060, 15.060],
        ),
        ahead(
            Right,
            [-0.6546, -0.4736],
            [2.0490, 15.0595],
            [-0.680, 2.060, 15.060],
        ),
        ahead(
            Number(3),
            [0.4759, 0.6568],
            [2.0490, 15.0595],
            [0.450, 2.060, 15.060],
        ),
        ahead(
            Number(4),
            [0.7461, 0.9271],
            [2.0490, 15.0595],
            [0.720, 2.060, 15.060],
        ),
        ahead(
            Number(5),
            [-0.3579, -0.1770],
            [2.1451, 15.0863],
            [-0.383, 2.153, 15.090],
        ),
        ahead(
            Number(6),
            [-0.3579, -0.1770],
            [1.9143, 15.0217],
            [-0.383, 1.922, 15.023],
        ),
        ahead(
            Number(7),
            [-0.0888, 0.0922],
            [2.0288, 15.0538],
            [-0.114, 2.037, 15.058],
        ),
        ahead(
            Number(8),
            [0.1795, 0.3604],
            [2.1451, 15.0863],
            [0.155, 2.153, 15.090],
        ),
        ahead(
            Number(9),
            [0.1795, 0.3604],
            [1.9143, 15.0217],
            [0.155, 1.922, 15.023],
        ),
        Display {
            side: Number(10),
            row: [
                [1.3862, 2.2570, 13.8686],
                [1.3862, 2.2570, 13.6894],
                [1.3678, 2.2452, 13.8686],
            ],
            power: [1.3929, 2.2632, 13.8947],
        },
    ]
};

/// The buttons of a display. The last one of the row shows the next functions.
/// C++: `Atlantis::clbkVCMouseEvent`.
// DIVERGES: in the original, each crew member reaches only the displays in front of the own
// seat. Here, everybody reaches what is in sight.
fn knobs(display: &Display) -> Element {
    /// The size of the buttons for power.
    const RADIUS: f64 = 0.0075;
    let row = Area::between(display.row.map(DVec3::from));
    let count = FEW + 1;
    let buttons = (0..count).map(|button| {
        let [left, right] = [button, button + 1].map(|edge| edge as f64 / count as f64);
        let act = if button < FEW {
            Act::PressBelow(display.side, button)
        } else {
            Act::Page(display.side)
        };
        (row.part([left, 0.0, right, 1.0]), act)
    });
    let front = row.right.cross(row.down);
    let power = Area::around(display.power.into(), front, RADIUS);
    let power = (power, Act::Press(display.side, Knob::Power));
    Element::touched(buttons.chain([power]).collect::<Vec<_>>())
}
// ANCHOR_END: displays

// ANCHOR: switches
/// The switches of the panel R13L. A hand moves them from their upper or their lower half.
/// C++: `PayloadBayOp::RegisterVC`, `VCMouseEvent`, `DefineAnimations`.
fn switches() -> impl Iterator<Item = Element> {
    let panel = Area::between([
        dvec3(1.3543, 2.23023, 12.8581),
        dvec3(1.3543, 2.23023, 12.5486),
        dvec3(1.0868, 2.0547, 12.8581),
    ]);
    // The upper and the lower edge of each row, and its hinge.
    let rows = [
        ([0.1113, 0.2461], dvec3(1.3068, 2.1991, 12.7983)),
        ([0.4590, 0.6016], dvec3(1.2132, 2.1377, 12.7983)),
        ([0.7891, 0.9219], dvec3(1.1244, 2.0794, 12.7983)),
    ];
    let places = [
        (0, [0.1387, 0.2617]),
        (0, [0.2910, 0.4180]),
        (0, [0.4395, 0.5625]),
        (0, [0.5996, 0.7188]),
        (1, [0.1250, 0.2539]),
        (1, [0.2832, 0.4082]),
        (1, [0.4414, 0.5645]),
        (1, [0.5996, 0.7227]),
        (1, [0.7559, 0.8789]),
        (2, [0.1328, 0.2559]),
        (2, [0.2871, 0.4082]),
    ];
    let switches = BaySwitch::ALL.into_iter().zip(places).zip(FIRST_SWITCH..);
    switches.map(move |((switch, (row, [left, right])), group)| {
        let ([top, bottom], hinge) = rows[row];
        let area = panel.part([left, top, right, bottom]);
        let acts = [true, false].map(|is_up| Act::Order(Order::Bay(switch, is_up)));
        Element::touched(pair(area.halves(), acts)).showing(
            group,
            ALL,
            Reading::Bay(switch),
            turn([hinge, DVec3::Z], 90.0, 0.5),
        )
    })
}
// ANCHOR_END: switches

// ANCHOR: sheets
/// What the original writes into two pictures of the mesh.
fn sheets() -> Vec<Sheet> {
    /// The side of both pictures, in pixels.
    const SIDE: f64 = 256.0;
    let sheet = |group, [left, top, width, height]: [f64; 4], text| Sheet {
        spot: Spot::On {
            group,
            first: 0,
            piece: [left, top, left + width, top + height].map(|edge| edge / SIDE),
        },
        size: dvec2(width, height),
        text,
    };
    let labels = DISPLAYS.iter().zip(FIRST_STRIP..).zip((0..).map(f64::from));
    let labels = labels.map(|((display, group), number)| {
        let strip = [0.0, 0.5 + 14.0 * number, SIDE, 14.0];
        sheet(group, strip, Text::Row(display.side))
    });
    // What it says when it is closed. In between, the stripes of the mesh are in sight.
    let words = [
        (Device::CargoDoors, "CLO"),
        (Device::RadiatorLatches, "LAT"),
        (Device::RadiatorLatches, "LAT"),
        (Device::Radiator, "STO"),
        (Device::Radiator, "STO"),
        (Device::Antenna, "STO"),
    ];
    let words = words
        .into_iter()
        .zip(FIRST_WORD..)
        .zip((0..).map(f64::from));
    let words = words.map(|(((device, closed), group), number)| {
        let window = [32.0 * number, 0.0, 32.0, 18.0];
        sheet(group, window, Text::Talkback(device, [closed, "OP"]))
    });
    labels.chain(words).collect()
}
// ANCHOR_END: sheets

#[cfg(test)]
mod tests {
    use bevy::prelude::*;
    use orbiter_core::panel::Ray;

    use super::*;
    use crate::ascent::AscentPilot;
    use crate::displays::{Displays, refresh};
    use crate::panels::{hold, release, touch};
    use crate::pilot::Focus;
    use crate::stack::Stage;
    use crate::stack::tests::shuttle;

    /// The middle of an area, seen from here.
    fn toward(eyes: DVec3, area: &Area) -> Ray {
        let place = area.corner + 0.5 * (area.right + area.down);
        Ray {
            from: eyes,
            way: place - eyes,
        }
    }

    // ANCHOR: test_reach
    #[test]
    fn somebody_reaches_every_button() {
        /// The length of an arm, in meters.
        const ARM: f64 = 1.1;
        let Room {
            console, chairs, ..
        } = room();
        // Everybody can also lean forward and to the sides.
        let places: Vec<_> = chairs
            .iter()
            .flat_map(|chair| {
                let leans = chair.leans.iter().map(|lean| lean.way);
                let ways = leans.chain([DVec3::ZERO]);
                ways.map(|way| chair.eyes + way)
            })
            .collect();
        for (number, element) in console.elements.iter().enumerate() {
            for (area, act) in &element.touch {
                let is_near = places.iter().any(|&eyes| {
                    let ray = toward(eyes, area);
                    let found = console.nearest(ray).map(|(found, _)| found);
                    found == Some(number) && ray.way.length() < ARM
                });
                assert!(is_near, "nobody reaches {act:?}");
            }
        }
    }
    // ANCHOR_END: test_reach

    // ANCHOR: test_few
    /// Five buttons are enough for a mode with eight functions, and for a list of eleven
    /// modes.
    #[test]
    fn a_button_leads_to_the_next_functions() {
        let (mut app, [ship, ..]) = shuttle(Stage::Pad);
        app.world_mut().insert_resource(Focus(Some(ship)));
        let room = room();
        let side = Side::Number(5);
        let push = |app: &mut App, act, seconds: f64| {
            let touches = room.console.elements.iter().flat_map(|one| &one.touch);
            let mut touches = touches.filter(|(_, other)| *other == act);
            let (area, _) = touches.next().expect("a button");
            let ray = toward(room.chairs[0].eyes, area);
            let world = app.world_mut();
            assert!(touch(world, ship, &room.console, ray), "{act:?}");
            for _ in 0..(seconds * 10.0) as usize {
                hold(world, ship, ray, 0.1);
            }
            release(world, ship);
            refresh(world, 1.0);
        };
        let labels = |app: &App| {
            let mfd = app.world().resource::<Displays>().at(side);
            let labels = (0..FEW).filter_map(|button| Some(mfd.below(button)?.1));
            labels.collect::<Vec<_>>().join(" ")
        };
        assert_eq!(labels(&app), "");
        push(&mut app, Act::Press(side, Knob::Power), 0.0);
        assert_eq!(labels(&app), "REF AR TGT NT MOD");

        // Whoever holds the last button gets the list of modes. The display for the ascent
        // is the last one.
        push(&mut app, Act::Page(side), 1.5);
        let mut pages = vec![labels(&app)];
        for _ in 0..2 {
            push(&mut app, Act::Page(side), 0.0);
            pages.push(labels(&app));
        }
        assert_eq!(pages[2], "B");
        push(&mut app, Act::PressBelow(side, 0), 0.0);
        assert_eq!(labels(&app), "L PG- PG+ AZ- AZ+");
        push(&mut app, Act::Page(side), 0.0);
        assert_eq!(labels(&app), "AL- AL+ OM2");
        push(&mut app, Act::PressBelow(side, 1), 0.0);
        push(&mut app, Act::PressBelow(side, 2), 0.0);
        let pilot = app.world().get::<AscentPilot>(ship).expect("an autopilot");
        assert!((pilot.altitude - 350.1e3).abs() < 1e-6 && pilot.makes_round);
        // After the last functions come the first ones again.
        push(&mut app, Act::Page(side), 0.0);
        assert_eq!(labels(&app), "L PG- PG+ AZ- AZ+");
    }
    // ANCHOR_END: test_few
}
