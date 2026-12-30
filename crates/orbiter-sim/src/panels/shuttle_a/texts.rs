//! What is written and drawn on the panels of the Shuttle-A.
//!
//! Port of: Src/Vessel/ShuttleA/ShuttleA.cpp, Src/Vessel/ShuttleA/adictrl.cpp,
//!   Src/Vessel/ShuttleA/needlepair.cpp

use std::f64::consts::PI;

use orbiter_core::autopilot::Direction;
use orbiter_core::ball::{Aim, Yardstick};
use orbiter_core::glam::{DVec2, dvec2};
use orbiter_core::sketch::{Align, Ink, Sketch};
use orbiter_core::stations::Kind;
use orbiter_core::vessel::Group;

use super::PROGRAMS;
use super::room::{STRETCH, WINDOW, hold_places};
use crate::air::Nearby;
use crate::autopilots::Program;
use crate::displays::Cockpit;
use crate::panels::Reading;
use crate::panels::texts::corners;
use crate::pilot::Lever;
use crate::radio::Sender;
use crate::vessels::Tank;

/// The dark green of its numbers.
const LEAF: Ink = Ink([17, 153, 17]);
/// The pale green and the yellow of the needles in its virtual cockpit.
const NEEDLE: Ink = Ink([120, 220, 120]);
const WISH: Ink = Ink([220, 220, 120]);
/// The green of a button that shines, and that of one that waits.
const BRIGHT: Ink = Ink([84, 230, 84]);
const DIM: Ink = Ink([24, 120, 24]);
/// The color of a button.
const BUTTON: Ink = Ink([42, 45, 47]);

// ANCHOR: truck
impl Cockpit<'_> {
    /// C++: `Throttle_NeedlePair::Redraw2D`.
    pub(in crate::panels) fn thrust_of(self, group: Group) -> Sketch {
        let pressure = self.part::<Nearby>().map_or(0.0, Nearby::pressure);
        let forces = self
            .engines(group)
            .map(|(engine, level)| engine.force(level, pressure).length());
        let force: f64 = forces.sum();
        let mass = self.mass(self.ship).unwrap_or(f64::INFINITY);
        two_rows([
            format!("{:04.0}", force / 1e3),
            format!("{:.2}", force / mass),
        ])
    }

    /// C++: `Propellant_NeedlePair::Redraw2D`.
    // DIVERGES: the original multiplies the share of the propellant with the speed of the
    // exhaust, and says beside it "fix this". Here it is the rocket equation.
    pub(in crate::panels) fn stock(self, number: usize) -> Sketch {
        let Some((tank, &Tank { contents, .. })) = self.tanks().nth(number) else {
            return Sketch::new(LEAF);
        };
        let change = self.gain(tank, contents);
        two_rows([contents, change].map(|number| format!("{number:04.0}")))
    }

    /// C++: `ADICtrl::UpdateDisplay`.
    pub(in crate::panels) fn attitude_text(self) -> Sketch {
        let mut sketch = Sketch::new(LEAF);
        let settings = self.ball_settings();
        let view = self.ball();
        let mut row = |x: f64, y: f64, text: String| {
            sketch.write(text, DVec2::new(x, y + 3.5), Align::Begin, 5.0);
        };
        row(22.0, 1.0, self.frame_name(settings.yardstick));
        let aim = match settings.aim {
            _ if view.aim.is_none() => "NONE",
            Aim::Nothing => "NONE",
            Aim::Fixed => "FIXED",
            Aim::Station => "NAV BRG",
            Aim::Velocity => "NAV VEL",
        };
        row(22.0, 25.0, aim.into());
        let degrees = |angle: f64| format!("{:03.0}", angle.to_degrees());
        for (y, angles) in [(8.0, settings.offsets[0]), (15.0, view.angles)] {
            for (x, angle) in [
                (30.0, angles.roll),
                (58.0, angles.pitch),
                (86.0, angles.yaw),
            ] {
                row(x, y, degrees(angle));
            }
        }
        let aim = view.aim.unwrap_or_default().positive();
        for (y, angles) in [(32.0, settings.offsets[1]), (39.0, aim)] {
            for (x, angle) in [(58.0, angles.pitch), (86.0, angles.yaw)] {
                row(x, y, degrees(angle));
            }
        }
        sketch
    }

    /// The frame, and what it belongs to.
    fn frame_name(self, yardstick: Yardstick) -> String {
        let body = self.center(self.ship).map_or("", |body| self.name(body));
        let of_body = |frame| format!("{frame} {}", body.to_uppercase());
        match yardstick {
            Yardstick::Ecliptic => "ECL".into(),
            Yardstick::Equator => of_body("EQU"),
            Yardstick::Orbit => of_body("OV/OM"),
            Yardstick::Horizon => of_body("LH/LN"),
            Yardstick::Receiver(number) => {
                let channel = self.receivers().get(number);
                let sender = channel.and_then(|channel| self.signal(*channel));
                let sender = match sender.map(|signal| signal.sender) {
                    None => "NONE",
                    Some(Sender::Transponder(_)) => "XPDR",
                    Some(Sender::Port { .. }) => "IDS APPR",
                    Some(sender) => {
                        match sender.station(self).map(|station| &station.kind) {
                            Some(Kind::Beacon(_)) => "VOR",
                            Some(Kind::Pad { .. }) => "VTOL",
                            Some(Kind::Runway { .. }) => "ILS APPR",
                            None => "NONE",
                        }
                    }
                };
                format!("NAV {} {sender}", number + 1)
            }
        }
    }

    /// The propellant on its way from the tanks to the engines. All of it is in one tank of
    /// the simulation. On the picture, the first four fifths of it are in two tanks
    /// outside, and the rest is in one inside. C++: `ShuttleA::RedrawPanel_Fuelstatus`.
    pub(in crate::panels) fn pipes(self) -> Sketch {
        /// The part that is in the tank inside.
        const INSIDE: f64 = 0.2;
        const GRAY: Ink = Ink([224; 3]);
        let mut sketch = Sketch::new(GRAY);
        let rows = [58.0, 88.0, 116.0, 146.0, 173.0, 203.0];
        let flow = |group, engine| self.read(Reading::Flow(group, engine), 0);
        let flows = [
            flow(Group::Hover, 0),
            flow(Group::Hover, 1),
            flow(Group::Pods, 1),
            flow(Group::Pods, 0),
            flow(Group::Main, 0),
            flow(Group::Main, 1),
        ];
        for (y, flow) in rows.into_iter().zip(flows) {
            let at = DVec2::new(30.0, y + 6.5);
            sketch.write(format!("{flow:.1}"), at, Align::End, 6.0);
        }
        let mut stocks = self.tanks().map(|(_, tank)| (tank.contents, tank.capacity));
        let [(main, whole), (small, most)] =
            [stocks.next(), stocks.next()].map(|tank| tank.unwrap_or((0.0, 1.0)));
        let inside = main.min(INSIDE * whole);
        let outside = (main - inside) / 2.0;
        let drain = |tank| self.read(Reading::Drain(tank), 0);
        // As long as there is something outside, the inner tank stays full.
        let [from_outside, from_inside] = if outside > 0.0 {
            [drain(0) / 2.0, 0.0]
        } else {
            [0.0, drain(0)]
        };
        let outer = |x| ([x, 0.0], 50.0, outside, 0.4 * whole, [x + 42.0, 61.5]);
        for (tank, ([x, top], height, contents, capacity, [right, y]), flow) in [
            (0, outer(53.0), from_outside),
            (0, outer(93.0), from_outside),
            (
                0,
                ([88.0, 186.0], 38.0, inside, INSIDE * whole, [130.0, 173.5]),
                from_inside,
            ),
            (1, ([0.0, 0.0], 25.0, small, most, [42.0, 34.5]), drain(1)),
        ] {
            let bottom = top + height;
            let level = bottom - height * contents / capacity;
            sketch.ink = Ink([0, 96, 0]);
            if contents > 0.0 {
                let corners = [
                    [x, level],
                    [x + 32.0, level],
                    [x + 32.0, bottom],
                    [x, bottom],
                ];
                sketch.area(corners.map(DVec2::from));
            }
            sketch.ink = GRAY;
            let middle = DVec2::new(x + 16.0, top + height / 2.0 + 1.5);
            sketch.write(format!("{contents:.0}"), middle, Align::Middle, 6.0);
            let digits = 1 + tank;
            let flow = format!("{flow:.digits$}");
            sketch.write(flow, DVec2::new(right, y), Align::End, 6.0);
        }
        sketch
    }
}

/// Two numbers in one of the small windows.
fn two_rows(numbers: [String; 2]) -> Sketch {
    let mut sketch = Sketch::new(LEAF);
    for (number, y) in numbers.into_iter().zip([4.0, 11.0]) {
        sketch.write(number, DVec2::new(24.0, y), Align::End, 5.0);
    }
    sketch
}
// ANCHOR_END: truck

// ANCHOR: gauges
/// What the virtual cockpit has in addition.
impl Cockpit<'_> {
    /// Six round instruments for the thrust, with a needle, the kilonewtons, and what they
    /// do to the ship in m/s². C++: `ShuttleA::RedrawPanel_EngineIndicator`.
    pub(in crate::panels) fn gauges(self) -> Sketch {
        let mut sketch = Sketch::new(NEEDLE);
        let pressure = self.part::<Nearby>().map_or(0.0, Nearby::pressure);
        let mass = self.mass(self.ship).unwrap_or(f64::INFINITY);
        let groups = [Group::Main, Group::Hover, Group::Pods];
        for (group, row) in groups.into_iter().zip((0..).map(f64::from)) {
            let engines = self.engines(group).zip((0..).map(f64::from));
            for ((engine, level), column) in engines {
                let middle = dvec2(33.0 + 66.0 * column, 33.0 + 67.0 * row);
                // From the left, clockwise over three quarters of a circle.
                let way = DVec2::from_angle(PI * (1.0 + 1.5 * level));
                sketch.line([middle, middle + 25.0 * way]);
                let force = engine.force(level, pressure).length();
                for (text, y) in [
                    (format!("{:.0}", force / 1e3), 10.5),
                    (format!("{:.1}", force / mass), 22.5),
                ] {
                    let at = middle + dvec2(-12.0, y);
                    sketch.write(text, at, Align::End, 5.0);
                }
            }
        }
        sketch
    }

    /// The angles of the pods. C++: `ShuttleA::RedrawPanel_PodangleIndicator`.
    pub(in crate::panels) fn tilts(self) -> Sketch {
        let mut sketch = Sketch::new(NEEDLE);
        // Backward is to the left, up is down, and ahead is to the right.
        let way = |angle: f64| dvec2(-angle.cos(), angle.sin());
        let words = |angle: f64| match angle.to_degrees().round() {
            degrees if degrees < 90.0 => format!("{degrees:02.0}R"),
            degrees if degrees > 90.0 => format!("{:02.0}F", 180.0 - degrees),
            _ => "90".into(),
        };
        for (pod, x) in [(0, 36.0), (1, 110.0)] {
            let middle = dvec2(x, 14.0);
            let wish = PI * self.read(Reading::Wish(pod), 0);
            let now = PI * self.read(Reading::Engine(Lever::Tilt(None), pod), 0);
            sketch.ink = WISH;
            sketch.outline([
                middle + 29.0 * way(wish),
                middle + 36.0 * way(wish - 0.1),
                middle + 36.0 * way(wish + 0.1),
            ]);
            let at = |shift| dvec2(x + shift, 6.0);
            sketch.write(words(wish), at(-18.0), Align::Begin, 5.0);
            sketch.ink = NEEDLE;
            sketch.line([middle, middle + 24.0 * way(now)]);
            sketch.write(words(now), at(9.0), Align::Begin, 5.0);
        }
        sketch
    }

    /// The buttons of the autopilots that are on. The others show the picture of the mesh.
    /// C++: `ShuttleA::RedrawPanel_Navmode`.
    pub(in crate::panels) fn programs(self) -> Sketch {
        let mut sketch = Sketch::new(BRIGHT);
        for (program, number) in PROGRAMS.into_iter().zip((0..).map(f64::from)) {
            if self.read(Reading::Program(program), 0) == 0.0 {
                continue;
            }
            let corner = dvec2(44.0 * number, 0.0);
            button(&mut sketch, corner, dvec2(41.0, 30.0 * STRETCH), BRIGHT);
            let words: &[_] = match program {
                Program::Toward(Direction::Prograde) => &["PRO", "GRADE"],
                Program::Toward(Direction::Retrograde) => &["RETRO", "GRADE"],
                Program::Toward(Direction::Normal) => &["ORBIT", "NORMAL"],
                Program::Toward(Direction::Antinormal) => &["ORBIT", "ANTINML"],
                Program::HoldLevel => &["HLEVEL"],
                _ => &["KILLROT"],
            };
            let above = 15.0 * STRETCH - 4.5 * (words.len() - 1) as f64;
            for (word, row) in words.iter().zip((0..).map(f64::from)) {
                let at = corner + dvec2(20.5, above + 9.0 * row);
                sketch.write(*word, at, Align::Middle, 5.0);
            }
        }
        sketch
    }

    /// Frames around the buttons for the holds: bright for an open one, dim for one that a
    /// hand can open now. C++: `ShuttleA::RedrawPanel_CargoOpen`.
    pub(in crate::panels) fn frames(self) -> Sketch {
        let mut sketch = Sketch::new(BRIGHT);
        for (hold, corner) in hold_places().into_iter().enumerate() {
            let ink = match self.read(Reading::Hold(hold), 0) {
                2.0 => BRIGHT,
                1.0 => DIM,
                _ => continue,
            };
            button(&mut sketch, corner.into(), dvec2(37.0, 41.0), ink);
        }
        sketch
    }

    /// One of three words, on the brown of a small window.
    pub(in crate::panels) fn state(
        self,
        reading: Reading,
        words: [&'static str; 3],
    ) -> Sketch {
        let mut sketch = Sketch::new(Ink([66, 60, 34]));
        sketch.area(corners(DVec2::ZERO, WINDOW));
        let number = self.read(reading, 0).max(0.0) as usize;
        sketch.ink = if number == 2 { WISH } else { BRIGHT };
        if let Some(word) = words.get(number) {
            sketch.write(*word, WINDOW / 2.0, Align::Middle, 5.5);
        }
        sketch
    }
}

/// A dark button with a frame that shines.
fn button(sketch: &mut Sketch, corner: DVec2, size: DVec2, ink: Ink) {
    sketch.ink = BUTTON;
    sketch.area(corners(corner, size));
    sketch.ink = ink;
    for inset in [0.5, 1.5] {
        let inset = DVec2::splat(inset);
        sketch.outline(corners(corner + inset, size - 2.0 * inset));
    }
}
// ANCHOR_END: gauges
