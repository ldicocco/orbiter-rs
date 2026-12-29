//! Chapter 17: the last hundred meters to a docking port, and the way down to a pad.

use std::f64::consts::PI;

use orbiter_core::docking::Approach;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::mfd::{docking, vtol};
use orbiter_core::radio::Channel;
use orbiter_core::stations::Fix;

use super::glass::{self, CH, GREEN, GREY, WHITE, YELLOW, callout, cell};
use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, unit, v};
use crate::instruments::SCREEN;
use crate::shapes::{heading, ship_side};

/// Where a ship is before a docking port, measured in the ship's own directions: to the
/// right and up.
struct Docking {
    distance: f64,
    closing: f64,
    /// From the port of the ship to the approach path, in meters.
    path: DVec2,
    /// The sideways motion of the ship, in meters per second.
    drift: DVec2,
    /// How far to turn right, up, and clockwise, in degrees.
    turn: DVec2,
    roll: f64,
}

const DOCKING: Docking = Docking {
    distance: 62.4,
    closing: 0.42,
    path: v(1.85, -0.62),
    drift: v(0.11, -0.05),
    turn: v(1.6, -0.9),
    roll: 6.0,
};

/// Where the dial of the Docking MFD and the two bars next to it are.
struct Dials {
    center: DVec2,
    bottom: f64,
    /// The left edges of the bars.
    bars: [f64; 2],
}

impl Dials {
    fn new(below: f64) -> Self {
        let radius = SCREEN / 3.0 - SCREEN / 40.0;
        let width = radius / 8.0;
        let center = v(SCREEN / 3.0, SCREEN - SCREEN / 3.0 - below);
        Self {
            center,
            bottom: center.y + radius,
            bars: [
                SCREEN * 9.0 / 12.0 - width * 1.5,
                SCREEN * 11.0 / 12.0 - width,
            ],
        }
    }
}

pub const DOCKING_BUTTONS: [&str; 6] = ["DCK", "NAV", "VIS", "TGT", "SCL", "HUD"];

pub fn docking() -> Canvas {
    let d = &DOCKING;
    let approach = Approach {
        way: d
            .path
            .extend((d.distance.powi(2) - d.path.length_squared()).sqrt()),
        offset: d.path,
        velocity: d.drift.extend(d.closing),
        aim: d.turn * PI / 180.0,
        roll: d.roll.to_radians(),
        spin: DVec3::ZERO,
    };
    let screen = docking::draw(&docking::Facts {
        port: Some((1, 1)),
        receiver: Channel::new(2).map(|channel| (1, channel)),
        target: Some((
            "IDS D-02 ISS",
            docking::Source::Beam,
            docking::View::Port(approach),
        )),
        is_docked: false,
        is_fine: false,
    });
    glass::live(&DOCKING_BUTTONS, &screen, |g| {
        let dials = Dials::new(2.0 * CH);
        let [distance, closing] = dials.bars;
        for (mark, at) in [
            (1, cell(20.5, 1.0)),
            (2, cell(1.4, 4.4)),
            (3, dials.center + v(65.0, 20.0)),
            (4, dials.center + v(34.0, -22.0)),
            (5, dials.center + v(17.0, 16.0)),
            (6, dials.center + v(-33.0, 33.0)),
            (7, dials.center + v(17.0, -63.0)),
            (8, v(distance + 18.0, dials.bottom - 60.0)),
            (9, v(closing + 18.0, dials.bottom - 60.0)),
            (10, cell(31.8, 19.3)),
        ] {
            g.mark(mark, at);
        }
    })
}

/// The approach path and its cone from the side, with what the dial measures.
pub fn corridor() -> Canvas {
    let mut c = Canvas::points(440.0, 214.0);
    let port = v(372.0, 110.0);
    c.fill(
        rectangle(v(376.0, 30.0), v(412.0, 190.0)),
        Color::Ground,
        0.5,
    );
    c.fill(
        rectangle(v(372.0, 101.0), v(384.0, 119.0)),
        Color::Neutral,
        1.0,
    );
    let mouth = 3.0;
    let far = v(12.0, 110.0);
    let half = mouth + (port.x - far.x) * 0.0875 * 2.6;
    c.area(
        [
            port + v(0.0, mouth),
            far + v(0.0, half),
            far - v(0.0, half),
            port - v(0.0, mouth),
        ],
        Color::Frame,
    );
    c.dashed(far, port, Color::Frame);
    c.note(v(20.0, 122.0), "approach path", Anchor::Left, Color::Frame);
    c.note(v(96.0, 196.0), "approach cone", Anchor::Left, Color::Frame);
    let nose = v(166.0, 78.0);
    let turn = 0.12;
    ship_side(&mut c, nose - unit(turn) * 30.0, turn, 56.0, Color::Orbit);
    c.dashed(nose, nose + unit(turn) * 90.0, Color::Orbit);
    c.dashed(nose, v(262.0, nose.y), Color::Faint);
    c.arc(nose, 74.0, [0.0, turn], Color::Other);
    c.note(v(250.0, 96.0), "P", Anchor::Left, Color::Other);
    c.dimension(nose, v(nose.x, 110.0), "vD", Color::Frame);
    c.dimension(v(nose.x, 40.0), v(port.x, 40.0), "DST", Color::Neutral);
    c.dashed(nose, v(nose.x, 36.0), Color::Faint);
    c.dashed(port - v(0.0, 9.0), v(port.x, 36.0), Color::Faint);
    let drift = v(52.0, -20.0);
    c.arrow(nose, nose + v(drift.x, 0.0), Color::Motion);
    c.arrow(nose, nose + v(0.0, drift.y), Color::Motion);
    c.note(nose + v(56.0, -11.0), "CVEL", Anchor::Left, Color::Motion);
    c.note(nose + v(-6.0, -14.0), "vV", Anchor::Right, Color::Motion);
    c.note(v(394.0, 200.0), "station", Anchor::Center, Color::Neutral);
    c.note(v(362.0, 128.0), "port", Anchor::Right, Color::Neutral);
    c
}

/// What the three symbols of the dial ask you to do, with the keys of the original.
pub fn corrections() -> Canvas {
    let mut c = Canvas::points(440.0, 190.0);
    let cases: [(&str, [&str; 2], u32); 3] = [
        (
            "the cross",
            ["move right and down", "until it is centered"],
            3,
        ),
        (
            "the arrow",
            ["you drift to the right:", "thrust to the left"],
            5,
        ),
        ("the ×", ["turn right and down", "until it is centered"], 6),
    ];
    for ((name, text, mark), column) in cases.into_iter().zip((0..).map(f64::from)) {
        let center = v(75.0 + 145.0 * column, 108.0);
        c.disc(center, 56.0, Color::Glass);
        for ring in [18.0, 36.0, 54.0] {
            c.stroke(crate::canvas::ring(center, ring), GREY, 0.6, "");
        }
        let at = center + v(22.0, -16.0);
        match mark {
            3 => {
                c.stroke([at - v(26.0, 0.0), at + v(26.0, 0.0)], GREEN, 1.6, "");
                c.stroke([at - v(0.0, 26.0), at + v(0.0, 26.0)], GREEN, 1.6, "");
            }
            5 => {
                let tip = center + v(38.0, 0.0);
                let back = tip - v(11.0, 0.0);
                let side = v(0.0, 3.6);
                let arrow = [center, tip, back + side, back - side, tip];
                c.stroke(arrow, YELLOW, 1.6, "");
            }
            _ => {
                let arm = v(18.0, 18.0);
                c.stroke([at - arm, at + arm], WHITE, 1.6, "");
                let arm = v(18.0, -18.0);
                c.stroke([at - arm, at + arm], WHITE, 1.6, "");
            }
        }
        heading(&mut c, center + v(0.0, 70.0), name);
        callout(&mut c, center + v(-52.0, 70.0), mark);
        for (line, y) in text.into_iter().zip([-68.0, -83.0]) {
            c.note(center + v(0.0, y), line, Anchor::Center, Color::Neutral);
        }
    }
    c
}

/// A ship above a pad of Brighton Beach.
struct Descent {
    altitude: f64,
    sinking: f64,
    distance: f64,
    /// Where the transmitter is and where the ship moves, clockwise from the nose.
    direction: f64,
    drift: f64,
    speed: f64,
}

const DESCENT: Descent = Descent {
    altitude: 312.0,
    sinking: 8.6,
    distance: 184.0,
    direction: 24.0,
    drift: 47.0,
    speed: 12.4,
};

/// The radius of the cone above a pad in which the original wants you to come down.
fn funnel(altitude: f64) -> f64 {
    20.0 + 0.2 * altitude
}

pub fn vtol() -> Canvas {
    let d = &DESCENT;
    let (east, north) = d.drift.to_radians().sin_cos();
    let facts = vtol::Facts {
        receiver: Some((1, Channel::nearest(132.2))),
        goal: Some(vtol::Goal {
            name: "VTOL Pad-01 Brighton Beach",
            fix: Fix {
                distance: d.distance,
                bearing: d.direction.to_radians(),
            },
            is_pad: true,
        }),
        height: d.altitude,
        heading: 0.0,
        velocity: DVec3::new(d.speed * east, -d.sinking, d.speed * north),
    };
    glass::live(&["NAV"], &vtol::draw(&facts), |g| {
        for (number, at) in [
            (1, cell(27.8, 1.0)),
            (2, cell(21.8, 2.0)),
            (3, v(118.0, 105.0)),
            (4, v(128.0, 137.0)),
            (5, v(50.0, 192.0)),
            (6, v(183.0, 180.0)),
            (7, v(217.0, 180.0)),
        ] {
            g.mark(number, at);
        }
    })
}

/// The cone above a pad, and how fast you may sink at which height.
pub fn cone() -> Canvas {
    let mut c = Canvas::new(v(-165.0, -40.0), v(550.0, 370.0), 0.8);
    let top = 300.0;
    let side = steps(0.0, top, 2).map(|h| v(funnel(h), h));
    let other = [v(-funnel(top), top), v(-funnel(0.0), 0.0)];
    c.area(side.chain(other), Color::Frame);
    c.fill(
        rectangle(v(-165.0, -40.0), v(385.0, 0.0)),
        Color::Ground,
        0.6,
    );
    c.fill(rectangle(v(-20.0, -4.0), v(20.0, 0.0)), Color::Neutral, 1.0);
    c.note(v(0.0, -20.0), "pad", Anchor::Center, Color::Neutral);
    for altitude in [100.0, 200.0, 300.0] {
        let edge = funnel(altitude);
        c.dashed(v(-edge, altitude), v(150.0, altitude), Color::Faint);
        c.note(
            v(-edge - 8.0, altitude),
            &format!("{altitude:.0} m"),
            Anchor::Right,
            Color::Neutral,
        );
        let x = 150.0;
        let speed = altitude / 10.0;
        c.arrow(v(x, altitude), v(x, altitude - speed * 2.0), Color::Motion);
        let text = format!("sink no faster than {speed:.0} m/s");
        c.note(
            v(x + 12.0, altitude - 10.0),
            &text,
            Anchor::Left,
            Color::Motion,
        );
    }
    let ship = v(34.0, 236.0);
    ship_side(&mut c, ship, 0.0, 46.0, Color::Orbit);
    c.note(v(0.0, 150.0), "stay inside", Anchor::Center, Color::Frame);
    c
}
