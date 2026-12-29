//! Chapter 16: the Surface MFD and the HSI, on one approach to the Cape's long runway.

use std::f64::consts::FRAC_PI_2;

use orbiter_core::aerodynamics::Stream;
use orbiter_core::atmosphere::{Atmosphere, EARTH_2006, Model};
use orbiter_core::attitude::Leveled;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::mfd::hsi;
use orbiter_core::mfd::surface::{self, Facts, Speed};
use orbiter_core::radio::Channel;
use orbiter_core::stations::Fix;
use orbiter_core::surroundings::{Ground, Surroundings};

use super::flight::earth;
use super::glass::{self, WHITE, YELLOW};
use crate::canvas::{Anchor, Canvas, Color, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes::ship;

/// A ship on its way to runway 33 of Cape Canaveral, a little left of the course and above
/// the glide slope. The runway, the beacon and the formulas are the original's.
pub struct Approach {
    /// Longitude and latitude, in radians.
    pub place: DVec2,
    pub altitude: f64,
    pub true_airspeed: f64,
    pub vertical_speed: f64,
    pub heading: f64,
    pub pitch: f64,
    /// Positive with the left wing down.
    pub bank: f64,
    pub angle_of_attack: f64,
}

/// The threshold of runway 33, whose ILS transmitter stands there, and its direction.
pub const THRESHOLD: DVec2 = v(-80.681_15, 28.594_72);
pub const COURSE: f64 = 330.14;
/// The beacon KSCX.
const BEACON: DVec2 = v(-80.538_35, 28.433_52);

pub const APPROACH: Approach = Approach {
    place: v(-80.623_6, 28.502_4),
    altitude: 982.0,
    true_airspeed: 152.0,
    vertical_speed: -10.4,
    heading: 336.0,
    pitch: 0.7,
    bank: -10.0,
    angle_of_attack: 4.6,
};

/// Distance in meters and bearing in degrees from one place to another.
pub fn way(from: DVec2, to: DVec2) -> [f64; 2] {
    let [a, b] = [from, to].map(|place| v(place.x.to_radians(), place.y.to_radians()));
    let east = b.x - a.x;
    let (y, x) = (
        east.sin() * b.y.cos(),
        a.y.cos() * b.y.sin() - a.y.sin() * b.y.cos() * east.cos(),
    );
    let cosine = a.y.sin() * b.y.sin() + a.y.cos() * b.y.cos() * east.cos();
    [
        v(x, y).length().atan2(cosine) * earth().radius,
        y.atan2(x).to_degrees().rem_euclid(360.0),
    ]
}

const EARTH_AIR: Atmosphere = Atmosphere {
    gas_constant: 286.91,
    gamma: 1.4,
    limit: 200e3,
    model: Model::Layered(EARTH_2006),
};

/// Temperature, pressure and density of the standard atmosphere up to 20 km.
fn air(altitude: f64) -> [f64; 3] {
    const GAS: f64 = 287.05;
    const LAPSE: f64 = 6.5e-3;
    let temperature = 288.15 - LAPSE * altitude.min(11e3);
    let lower = (temperature / 288.15_f64).powf(9.806_65 / (GAS * LAPSE));
    let upper = (-9.806_65 * (altitude - 11e3).max(0.0) / (GAS * temperature)).exp();
    let pressure = 101_325.0 * lower * upper;
    [temperature, pressure, pressure / (GAS * temperature)]
}

/// Mach number and indicated airspeed for a true airspeed at an altitude.
fn on_the_dials(airspeed: f64, altitude: f64) -> [f64; 2] {
    let [temperature, pressure, _] = air(altitude);
    let sound = |temperature: f64| (1.4 * 287.05 * temperature).sqrt();
    let mach = airspeed / sound(temperature);
    let rise = pressure * ((mach * mach / 5.0 + 1.0).powf(3.5) - 1.0) / 101_325.0;
    let indicated = sound(288.15) * (5.0 * ((rise + 1.0).powf(1.0 / 3.5) - 1.0)).sqrt();
    [mach, indicated]
}

/// What the Surface MFD knows on this approach.
fn facts() -> Facts<'static> {
    let a = &APPROACH;
    let atmosphere = &EARTH_AIR;
    let air = EARTH_2006.at(a.altitude);
    let heading = a.heading.to_radians();
    let level = v(a.true_airspeed, a.vertical_speed);
    let level = (level.x.powi(2) - level.y.powi(2)).sqrt();
    let attack = a.angle_of_attack.to_radians();
    Facts {
        center: "Earth",
        around: Surroundings {
            place: Place {
                longitude: a.place.x.to_radians(),
                latitude: a.place.y.to_radians(),
                radius: earth().radius + a.altitude,
            },
            altitude: a.altitude,
            ground: Ground::default(),
            angles: Leveled {
                heading,
                pitch: a.pitch.to_radians(),
                bank: a.bank.to_radians(),
            },
            velocity: DVec3::new(
                heading.sin() * level,
                a.vertical_speed,
                heading.cos() * level,
            ),
            air: Some(air),
            stream: Stream {
                velocity: DVec3::new(0.0, -attack.sin(), attack.cos())
                    * a.true_airspeed,
                density: air.density,
                mach: a.true_airspeed / atmosphere.speed_of_sound(&air),
            },
        },
        atmosphere: Some(atmosphere),
        orbital_speed: a.true_airspeed,
        turning_points: [-6.35e6, a.altitude],
        accelerations: [-0.35, 0.12],
    }
}

const SURFACE_BUTTONS: [&str; 12] =
    ["IAS", "TAS", "GS", "OS", "HUD", "", "", "", "", "", "", ""];

pub fn surface() -> Canvas {
    let sketch = surface::draw(Speed::True, &facts());
    glass::live(&SURFACE_BUTTONS, &sketch, |g| {
        for (number, at) in [
            (1, v(132.0, 20.0)),
            (2, v(66.0, 110.0)),
            (3, v(143.0, 54.0)),
            (4, v(85.0, 46.0)),
            (5, v(172.0, 156.0)),
        ] {
            g.mark(number, at);
        }
    })
}

/// The HSI at the same moment: the left dial hears a beacon, the right one the runway.
pub fn hsi() -> Canvas {
    let dial = |receiver, frequency, course: f64, to: DVec2, name, has_glide_slope| {
        let place = |at: DVec2| Place {
            longitude: at.x.to_radians(),
            latitude: at.y.to_radians(),
            radius: earth().radius,
        };
        hsi::Dial {
            receiver: Some((receiver, Channel::nearest(frequency))),
            course: course.to_radians(),
            station: Some(hsi::Station {
                name,
                fix: Fix::new(place(APPROACH.place), place(to)),
                has_glide_slope,
            }),
        }
    };
    let facts = hsi::Facts {
        heading: APPROACH.heading.to_radians(),
        height: APPROACH.altitude,
        dials: [
            dial(1, 112.7, 140.0, BEACON, "VOR KSCX", false),
            dial(
                2,
                134.2,
                COURSE,
                THRESHOLD,
                "ILS Rwy 33 Cape Canaveral",
                true,
            ),
        ],
        focus: 1,
    };
    glass::live(&["L/R", "NAV", "OB-", "OB+"], &hsi::draw(&facts), |g| {
        for (number, at) in [
            (1, v(117.0, 48.0)),
            (2, v(247.0, 184.0)),
            (3, v(82.0, 71.0)),
            (4, v(42.0, 109.0)),
            (5, v(67.0, 97.0)),
            (6, v(208.0, 113.0)),
            (7, v(47.0, 147.0)),
            (8, v(181.0, 151.0)),
            (9, v(160.0, 183.0)),
            (10, v(157.0, 227.0)),
            (11, v(222.0, 227.0)),
        ] {
            g.mark(number, at);
        }
    })
}

/// Where the needle is on both sides of the course, seen from above.
pub fn needle() -> Canvas {
    let mut c = Canvas::points(440.0, 250.0);
    let station = v(220.0, 226.0);
    let cone = [-10.0, 10.0].map(|angle: f64| {
        station + unit(-FRAC_PI_2 + angle.to_radians() * 1.8) * 215.0
    });
    c.area([station, cone[0], cone[1]], Color::Frame);
    c.dashed(station, v(220.0, 12.0), Color::Frame);
    c.dot(station, Color::Frame);
    c.note(
        station + v(12.0, 4.0),
        "transmitter",
        Anchor::Left,
        Color::Frame,
    );
    c.note(v(226.0, 140.0), "the course", Anchor::Left, Color::Frame);
    for (x, needle, text) in [(176.0, 12.0, "fly right"), (264.0, -12.0, "fly left")] {
        ship(&mut c, v(x, 70.0), FRAC_PI_2, 26.0, Color::Orbit);
        let dial = v(if x < 220.0 { 70.0 } else { 370.0 }, 118.0);
        c.disc(dial, 44.0, Color::Glass);
        c.circle(dial, 44.0, Color::Neutral);
        for mark in -5..=5 {
            let at = dial + v(f64::from(mark) * 5.4, 0.0);
            c.stroke([at - v(0.0, 3.0), at + v(0.0, 3.0)], WHITE, 0.7, "");
        }
        let mut bar = |from: DVec2, to: DVec2| c.stroke([from, to], YELLOW, 3.4, "");
        bar(dial + v(0.0, -36.0), dial + v(0.0, -20.0));
        bar(dial + v(0.0, 20.0), dial + v(0.0, 28.0));
        bar(dial + v(needle, -16.0), dial + v(needle, 16.0));
        c.fill(
            [v(0.0, 38.0), v(-6.0, 27.0), v(6.0, 27.0)].map(|p| dial + p),
            YELLOW,
            1.0,
        );
        c.note(dial - v(0.0, 58.0), text, Anchor::Center, Color::Neutral);
    }
    c
}

/// The true airspeed at which the indicator shows a speed, by bisection.
fn true_airspeed(indicated: f64, altitude: f64) -> f64 {
    let halve = |(slow, fast): (f64, f64), _| {
        let middle = f64::midpoint(slow, fast);
        let [_, shown] = on_the_dials(middle, altitude);
        if shown < indicated {
            (middle, fast)
        } else {
            (slow, middle)
        }
    };
    (0..50).fold((0.0, 2_000.0), halve).0
}

/// Indicated and true airspeed in a climb.
pub fn speeds() -> Canvas {
    let mut plot = Plot::sized(
        Axis::linear("altitude [km]", [0.0, 20.0], 5.0),
        Axis::linear("speed [m/s]", [0.0, 600.0], 200.0),
        v(440.0, 230.0),
    );
    plot.function(|km| true_airspeed(150.0, km * 1e3), Color::Orbit);
    plot.function(|_| 150.0, Color::Motion);
    let below = v(8.0, -12.0);
    let above = v(-10.0, 12.0);
    let tas = [15.0, true_airspeed(150.0, 15e3)];
    plot.label(
        tas,
        above,
        "TAS: how fast you move through the air",
        (Anchor::Right, Color::Orbit),
    );
    plot.label(
        [5.0, 150.0],
        below,
        "IAS: how strongly the air pushes",
        (Anchor::Left, Color::Motion),
    );
    plot.finish()
}
