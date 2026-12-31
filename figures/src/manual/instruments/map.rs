//! Chapter 16: the Map MFD.

use orbiter_core::atlas::{Atlas, Outlines};
use orbiter_core::constants::MJD_J2000;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::ground_track::Track;
use orbiter_core::mfd::map::{self, Facts, Mark, Show, Target, Traveler, View};

use super::coast::COAST;
use super::flight::{self, DATE, Elements, below, earth};
use super::glass::{self};
use crate::canvas::{Canvas, Color, rectangle, steps, unit, v};
use crate::instruments::SCREEN;

/// Longitude and latitude of the bases that the original puts on the Earth, in degrees.
const BASES: [(f64, f64); 14] = [
    (-80.651_65, 28.584_38),
    (-82.4, 23.0),
    (-117.89, 34.92),
    (-52.73, 5.2),
    (-120.62, 34.58),
    (-75.48, 37.83),
    (-106.42, 32.94),
    (63.33, 45.92),
    (40.35, 62.0),
    (80.3, 13.8),
    (102.3, 28.1),
    (131.0, 30.4),
    (136.8, -31.1),
    (20.32, -34.58),
];

/// The map at zoom 1: the whole Earth across the glass, with the equator in the middle.
fn place(degrees: DVec2) -> DVec2 {
    let scale = SCREEN / 360.0;
    v(
        SCREEN / 2.0 + degrees.x * scale,
        SCREEN / 2.0 - degrees.y * scale,
    )
}

/// The ground track over a time span in seconds from now, in degrees.
fn track(orbit: Elements, [from, to]: [f64; 2]) -> impl Iterator<Item = DVec2> {
    steps(from, to, 180).map(move |seconds| {
        below(orbit.later(seconds).position(), seconds) * 1f64.to_degrees()
    })
}

/// The point below the Sun, from the Earth's mean motion and its largest correction.
fn sun() -> DVec2 {
    let days = DATE - MJD_J2000;
    let anomaly = (357.528 + 0.985_600_3 * days).to_radians();
    let longitude = 280.460 + 0.985_647_4 * days + 1.915 * anomaly.sin();
    let toward = unit(longitude.to_radians());
    below(DVec3::new(toward.x, toward.y, 0.0), 0.0) * 1f64.to_degrees()
}

fn now(orbit: &Elements) -> DVec2 {
    below(orbit.position(), 0.0) * 1f64.to_degrees()
}

/// The direction of flight over the ground, in degrees from north.
fn course(orbit: Elements) -> f64 {
    let [a, b] = [0.0, 1.0].map(|seconds| {
        below(orbit.later(seconds).position(), seconds) * 1f64.to_degrees()
    });
    super::air::way(a, b)[1]
}

const BUTTONS: [&str; 10] = [
    "REF", "TGT", "ZM-", "ZM+", "TRK", "DSP", "UP", "DN", "<", ">",
];

/// The ship of the pilot and the space station, in the scenario of the flight.
fn traveler<'a>(name: &'a str, orbit: Elements) -> Traveler<'a> {
    let period = orbit.period();
    let places = |span| track(orbit, span).map(on_globe).collect();
    let mut at = on_globe(now(&orbit));
    at.radius = orbit.radius();
    Traveler {
        at: Mark { name, place: at },
        course: Some(course(orbit).to_radians()),
        past: places([-0.9 * period, 0.0]),
        track: Track {
            places: places([0.0, 0.9 * period]),
            ends_in_ground: false,
        },
        pole: None,
    }
}

/// A place on the ground, from degrees.
fn on_globe(degrees: DVec2) -> Place {
    Place {
        longitude: degrees.x.to_radians(),
        latitude: degrees.y.to_radians(),
        radius: earth().radius,
    }
}

pub fn screen() -> Canvas {
    let [ship, station] = [flight::ship(), flight::station()].map(Elements::from);
    // So far behind the ship that the two names do not cover each other.
    let station = station.later(-900.0);
    let coasts = COAST.iter().map(|coast| {
        let points = coast.iter();
        let points = points.map(|&(x, y)| [f64::from(x) / 10.0, f64::from(y) / 10.0]);
        points.collect()
    });
    let atlas = Atlas {
        coasts: Outlines(coasts.collect()),
        ..Atlas::default()
    };
    let bases = BASES.map(|(x, y)| Mark {
        name: "",
        place: on_globe(v(x, y)),
    });
    let facts = Facts {
        name: "Earth",
        radius: earth().radius,
        atlas: Some(&atlas),
        sun: on_globe(sun()),
        bases: bases.to_vec(),
        beacons: Vec::new(),
        moons: Vec::new(),
        ships: Vec::new(),
        own: Some(traveler("GL-02", ship)),
        // The program writes the course of the pilot's own ship only.
        target: Some(Target::Traveler(Traveler {
            course: None,
            ..traveler("ISS", station)
        })),
    };
    let sketch = map::draw(&facts, &View::default(), Show::default(), false);
    glass::live(&BUTTONS, &sketch, |g| {
        for (number, at) in [
            (1, place(now(&ship)) + v(6.0, 17.0)),
            (2, place(now(&station)) + v(-10.0, -12.0)),
            (3, place(v(-105.0, -62.0))),
            (4, place(v(5.0, 23.0))),
            (5, place(v(152.0, 60.0))),
            (6, place(v(-83.0, -10.0))),
            (7, place(v(-64.0, 25.0))),
        ] {
            g.mark(number, at);
        }
    })
}

/// Two revolutions: the plane stays, the Earth turns below it.
pub fn ground_track() -> Canvas {
    let station = Elements::from(flight::station());
    let mut c = Canvas::points(440.0, 238.0);
    let on_paper =
        |p: DVec2| v(220.0 + p.x * 420.0 / 360.0, 122.0 + p.y * 420.0 / 360.0);
    let [low, high] = [v(-180.0, -90.0), v(180.0, 90.0)].map(on_paper);
    c.area(rectangle(low, high), Color::Faint);
    let mut draw = |points: Vec<DVec2>, color: Color, width: f64| {
        for piece in points.chunk_by(|a, b| (a.x - b.x).abs() < 180.0) {
            c.stroke(piece.iter().copied().map(on_paper), color, width, "");
        }
    };
    for coast in COAST {
        let points = coast.iter().map(|&(x, y)| v(x.into(), y.into()) / 10.0);
        draw(points.collect(), Color::Ground, 0.8);
    }
    // Start where the station crosses the equator to the north.
    let period = station.period();
    let height = |seconds: f64| below(station.later(seconds).position(), 0.0).y;
    let start = steps(0.0, period, 5_500)
        .collect::<Vec<_>>()
        .windows(2)
        .find(|pair| height(pair[0]) < 0.0 && height(pair[1]) >= 0.0)
        .map_or(0.0, |pair| pair[0]);
    let colors = [Color::Orbit, Color::Motion];
    for (turn, color) in (0..).map(f64::from).zip(colors) {
        let from = start + turn * period;
        draw(track(station, [from, from + period]).collect(), color, 1.8);
    }
    let crossing = |turn: f64| {
        let seconds = start + turn * period;
        below(station.later(seconds).position(), seconds)
            .x
            .to_degrees()
    };
    let [first, second] = [crossing(0.0), crossing(1.0)];
    for (x, color) in [first, second].into_iter().zip(colors) {
        c.dot(on_paper(v(x, 0.0)), color);
    }
    let shift = (first - second).rem_euclid(360.0);
    c.dimension(
        on_paper(v(second, -4.0)),
        on_paper(v(second + shift, -4.0)),
        &format!("{shift:.0}°"),
        Color::Neutral,
    );
    c
}

/// The page with the display parameters, as it is when the simulator starts.
pub fn parameters() -> Canvas {
    let page = map::settings(Show::default(), 0);
    glass::live(&["UP", "DN", "MOD", "OK"], &page, |_| ())
}
