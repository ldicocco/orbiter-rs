//! The display of the autopilot that flies the Space Shuttle into orbit.
//!
//! Port of: Src/Vessel/Atlantis/Atlantis/AscentAP.cpp
//! Not ported: the third and the fourth page, which are empty

use std::fmt;

use glam::{DVec2, DVec3};

use super::{CELL, GREEN, SIDE, WHITE, page, write};
use crate::sketch::{Align, Ink, Sketch};

// ANCHOR: facts
/// What the display has to know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts {
    /// Seconds since liftoff.
    pub time: MissionTime,
    /// Whether the autopilot flies.
    pub is_on: bool,
    /// The page, and what is on it.
    pub page: Page,
}

/// The two pages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Page {
    /// On the pad: what the pilot can choose.
    Plan(Plan),
    /// In flight: how well it goes.
    Flight(Flight),
    /// To where the engines push, each in its own axes: the three main engines, and the
    /// boosters.
    Engines([DVec3; 3], Option<[DVec3; 2]>),
}

/// The flight that shall be. All angles are in radians, all distances in meters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// The direction in which the flight begins.
    pub azimuth: f64,
    /// The inclination of the orbit to which it leads.
    pub inclination: f64,
    /// The altitude of this orbit.
    pub altitude: f64,
    /// Whether the autopilot makes it round.
    pub makes_round: bool,
}

/// The flight as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    /// The heading: what it is, and what it shall be.
    pub azimuth: [f64; 2],
    /// The angle of the nose above the horizon, in the same way.
    pub pitch: [f64; 2],
    /// The altitudes of the highest and of the lowest point of the orbit.
    pub heights: [f64; 2],
    /// Which altitude both of them shall have.
    pub goal: f64,
    /// What the small engines do.
    pub burn: Option<Burn>,
}

/// A burn in space. C++: `OMS-1`, `OMS-2`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Burn {
    /// It raises the highest point.
    Raise,
    /// It will make the orbit round, so many seconds after liftoff.
    Later(f64),
    /// It makes the orbit round.
    Round,
}
// ANCHOR_END: facts

/// Seconds since liftoff, which are negative during the countdown. C++: `MetStr`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MissionTime(pub f64);

// DIVERGES: the original rounds the seconds alone, and shows `00:00:60.0` for a moment.
impl fmt::Display for MissionTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tenths = (self.0.abs() * 10.0).round();
        let sign = if self.0 < 0.0 && tenths > 0.0 {
            '-'
        } else {
            ' '
        };
        let [hours, rest] = [(tenths / 36_000.0).floor(), tenths % 36_000.0];
        let [minutes, rest] = [(rest / 600.0).floor(), rest % 600.0];
        let hours = hours.min(999.0);
        write!(f, "{sign}{hours:02}:{minutes:02}:{:04.1}", rest / 10.0)
    }
}

// ANCHOR: draw
/// Draws the screen. C++: `AscentApMfd::Update`.
pub fn draw(facts: &Facts) -> Sketch {
    let number = match facts.page {
        Page::Plan(_) | Page::Flight(_) => 1,
        Page::Engines(..) => 2,
    };
    let mut sketch = page(&format!("Ascent P{number}/2       MET:{}", facts.time));
    if facts.is_on {
        let [left, right] = [13.2, 16.8].map(|column| column * CELL.x);
        // DIVERGES: the original writes in black on white. Our screens can only shine.
        sketch.ink = WHITE[0];
        sketch.outline([
            DVec2::new(left, 0.5),
            DVec2::new(right, 0.5),
            DVec2::new(right, CELL.y),
            DVec2::new(left, CELL.y),
        ]);
        write(&mut sketch, [15.0, 0.0], Align::Middle, "ACT");
        sketch.ink = GREEN[0];
    }
    match facts.page {
        Page::Plan(plan) => plan.draw(&mut sketch),
        Page::Flight(flight) => flight.draw(&mut sketch),
        Page::Engines(main, boosters) => draw_engines(&mut sketch, main, boosters),
    }
    sketch
}
// ANCHOR_END: draw

impl Plan {
    /// C++: `AscentApMfd::UpdatePg_Prm`.
    fn draw(&self, sketch: &mut Sketch) {
        let rows = [
            format!("Launch azimuth: {:.1}°", self.azimuth.to_degrees()),
            format!("Orbit inc:      {:.1}°", self.inclination.to_degrees()),
            format!("Orbit altitude: {:.1}km", self.altitude / 1e3),
            format!(
                "OMS2 scheduled: {}",
                if self.makes_round { "yes" } else { "no" }
            ),
        ];
        for (text, row) in rows.iter().zip([1.5, 2.5, 3.5, 4.5]) {
            write(sketch, [0.5, row], Align::Begin, text);
        }
    }
}

impl Flight {
    /// C++: `AscentApMfd::UpdatePg_Prm`.
    // DIVERGES: before the burn that makes the orbit round, the original writes how many
    // seconds are left, but after the word `MET`. Here it is the time after liftoff.
    fn draw(&self, sketch: &mut Sketch) {
        const COLUMNS: [f64; 3] = [19.0, 25.5, 34.3];
        for (head, column) in ["Cur", "Tgt", "D"].into_iter().zip(COLUMNS) {
            write(sketch, [column, 2.0], Align::End, head);
        }
        let [highest, lowest] = self.heights.map(|height| [height, self.goal]);
        let degrees = |pair: [f64; 2]| pair.map(f64::to_degrees);
        let kilometers = |pair: [f64; 2]| pair.map(|meters| meters / 1e3);
        let azimuth = degrees(self.azimuth).map(|angle| angle.rem_euclid(360.0));
        let turn = (azimuth[0] - azimuth[1] + 180.0).rem_euclid(360.0) - 180.0;
        let pitch = degrees(self.pitch);
        let [highest, lowest] = [highest, lowest].map(kilometers);
        let error = |[now, goal]: [f64; 2]| now - goal;
        let rows = [
            ("Azimuth [°]", azimuth, turn),
            ("Pitch [°]", pitch, error(pitch)),
            ("Ap.Alt [km]", highest, error(highest)),
            ("Pe.Alt [km]", lowest, error(lowest)),
        ];
        for ((name, [now, goal], error), row) in
            rows.into_iter().zip([3.0, 4.0, 5.0, 6.0])
        {
            write(sketch, [0.5, row], Align::Begin, name);
            let texts = [
                format!("{now:.1}"),
                format!("{goal:.1}"),
                format!("{error:+.2}"),
            ];
            for (text, column) in texts.iter().zip(COLUMNS) {
                write(sketch, [column, row], Align::End, text);
            }
        }
        let burn = self.burn.map(|burn| match burn {
            Burn::Raise => "OMS-1".to_owned(),
            Burn::Later(time) => format!("OMS-2: MET{time:+.0}"),
            Burn::Round => "OMS-2".to_owned(),
        });
        if let Some(burn) = burn {
            write(sketch, [0.5, 8.0], Align::Begin, &burn);
        }
    }
}

// ANCHOR: engines
/// The angle at the edge of a square, in degrees. The main engines rest at one edge.
const RANGE: f64 = 10.5;
/// Half the side of the squares.
const HALF: f64 = SIDE / 8.0;

/// C++: `AscentApMfd::UpdatePg_Gbl`.
fn draw_engines(sketch: &mut Sketch, main: [DVec3; 3], boosters: Option<[DVec3; 2]>) {
    let title = |sketch: &mut Sketch, middle: f64, text: &str| {
        let row = (middle - HALF) / CELL.y - 1.5;
        write(sketch, [SIDE / CELL.x / 2.0, row], Align::Middle, text);
    };
    let top = 3.0 * CELL.y + HALF;
    title(sketch, top, "Gimbal SSME");
    let places = [(0.2, 1.5), (0.8, 1.5), (0.5, 0.0)];
    for (engine, (x, down)) in main.into_iter().zip(places) {
        let [across, up] = angles(engine);
        let middle = DVec2::new(x * SIDE, top + down * HALF);
        draw_angles(sketch, middle, [across, up + RANGE]);
    }
    let Some([left, right]) = boosters else {
        return;
    };
    let bottom = SIDE - HALF - CELL.y;
    let line = bottom - HALF - 2.0 * CELL.y;
    sketch.line([DVec2::new(0.0, line), DVec2::new(SIDE, line)]);
    title(sketch, bottom, "Gimbal SRB");
    draw_angles(sketch, DVec2::new(0.2 * SIDE, bottom), angles(left));
    // DIVERGES: the right booster hangs on the tank the other way round. The original turns
    // back only one of its angles.
    let right = angles(right).map(|angle| -angle);
    draw_angles(sketch, DVec2::new(0.8 * SIDE, bottom), right);
}

/// To the right and up, in degrees. C++: `Atlantis::GetSSMEGimbalPos`, `GetSRBGimbalPos`.
fn angles(way: DVec3) -> [f64; 2] {
    [(way.x / way.z).atan(), way.y.asin()].map(f64::to_degrees)
}

/// Two squares with a cross that moves in them. C++: `AscentApMfd::DrawGimbal`.
fn draw_angles(sketch: &mut Sketch, middle: DVec2, angles: [f64; 2]) {
    /// Half the size of the cross.
    const CROSS: f64 = HALF / 4.0;
    sketch.ink = Ink([96; 3]);
    for half in [HALF, HALF / 2.0] {
        let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        sketch.outline(corners.map(|corner| middle + half * DVec2::from(corner)));
    }
    let cross = |sketch: &mut Sketch, at: DVec2, half: f64| {
        for axis in [DVec2::X, DVec2::Y] {
            sketch.line([at - half * axis, at + half * axis]);
        }
    };
    cross(sketch, middle, HALF);
    sketch.ink = GREEN[0];
    cross(sketch, middle + DVec2::from(angles) * (HALF / RANGE), CROSS);
}
// ANCHOR_END: engines

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gimbal::Gimbal;
    use crate::sketch::Mark;

    fn words(sketch: &Sketch) -> Vec<&str> {
        let texts = sketch.marks().filter_map(|(_, mark)| match mark {
            Mark::Words(words) => Some(&*words.text),
            _ => None,
        });
        texts.collect()
    }

    #[test]
    fn a_countdown_goes_through_zero() {
        for (time, text) in [
            (-4.0, "-00:00:04.0"),
            (-0.04, " 00:00:00.0"),
            (59.96, " 00:01:00.0"),
            (531.25, " 00:08:51.3"),
            (400_000.0, " 111:06:40.0"),
        ] {
            assert_eq!(MissionTime(time).to_string(), text);
        }
    }

    #[test]
    fn a_heading_goes_the_short_way_round() {
        let flight = Flight {
            azimuth: [359.0, 1.5].map(f64::to_radians),
            pitch: [30.25, 30.0].map(f64::to_radians),
            heights: [351e3, -5200e3],
            goal: 350e3,
            burn: Some(Burn::Later(1700.0)),
        };
        let facts = Facts {
            time: MissionTime(480.0),
            is_on: true,
            page: Page::Flight(flight),
        };
        let sketch = draw(&facts);
        let words = words(&sketch);
        for text in ["ACT", "359.0", "-2.50", "+0.25", "+1.00", "OMS-2: MET+1700"] {
            assert!(words.contains(&text), "{text} in {words:?}");
        }
    }

    #[test]
    fn both_boosters_turn_to_the_same_side_for_the_pitch() {
        let gimbal = Gimbal(DVec3::new(-0.05, 0.02, 0.0));
        let [left, right] = gimbal.boosters().map(angles);
        let right = right.map(|angle| -angle);
        for (one, other) in left.into_iter().zip(right) {
            assert!((one - other).abs() < 1e-9, "{left:?} {right:?}");
        }
    }
}
