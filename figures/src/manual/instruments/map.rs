//! Chapter 16: the Map MFD.

use std::f64::consts::TAU;

use orbiter_core::constants::MJD_J2000;
use orbiter_core::glam::{DVec2, DVec3};

use super::coast::COAST;
use super::flight::{self, DATE, Elements, below, earth};
use super::glass::{self, CH, CW, GREEN, GREY, Glass, WHITE, YELLOW, four};
use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, unit, v};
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

/// A line on the map, cut where it leaves on one side and comes back on the other.
fn line(
    g: &mut Glass,
    points: impl IntoIterator<Item = DVec2>,
    color: Color,
    width: f64,
) {
    let points: Vec<_> = points.into_iter().collect();
    for piece in points.chunk_by(|a, b| (a.x - b.x).abs() < 180.0) {
        g.stroke(piece.iter().copied().map(place), color, width, "");
    }
}

/// The ground track over a time span in seconds from now, in degrees.
fn track(orbit: Elements, [from, to]: [f64; 2]) -> impl Iterator<Item = DVec2> {
    steps(from, to, 180).map(move |seconds| {
        below(orbit.later(seconds).position(), seconds) * 1f64.to_degrees()
    })
}

/// Points at an angular distance around a place, as seen from the center of the Earth.
fn circle_around(center: DVec2, radius: f64) -> impl Iterator<Item = DVec2> {
    let (east, north) = (center.x.to_radians(), center.y.to_radians());
    let up = DVec3::new(
        north.cos() * east.cos(),
        north.cos() * east.sin(),
        north.sin(),
    );
    let right = DVec3::Z.cross(up).normalize();
    let ahead = up.cross(right);
    steps(0.0, TAU, 180).map(move |angle| {
        let side = unit(angle) * radius.sin();
        let point = up * radius.cos() + right * side.x + ahead * side.y;
        v(point.y.atan2(point.x), point.z.asin()) * 1f64.to_degrees()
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

/// The line about a ship at the bottom of the map.
fn readout(name: &str, orbit: &Elements) -> String {
    let at = now(orbit);
    let side = |value: f64, names: [char; 2]| names[usize::from(value < 0.0)];
    format!(
        "{name} [{:6.2}°{} {:6.2}°{}, Alt {}",
        at.x.abs(),
        side(at.x, ['E', 'W']),
        at.y.abs(),
        side(at.y, ['N', 'S']),
        four(orbit.radius() - earth().radius),
    )
}

/// The direction of flight over the ground, in degrees from north.
fn course(orbit: Elements) -> f64 {
    let [a, b] = [0.0, 1.0].map(|seconds| {
        below(orbit.later(seconds).position(), seconds) * 1f64.to_degrees()
    });
    super::air::way(a, b)[1]
}

const BUTTONS: [&str; 12] = [
    "REF", "TGT", "ZM-", "ZM+", "TRK", "DSP", "UP", "DN", "<", ">", "", "",
];

pub fn screen() -> Canvas {
    let [ship, station] = [flight::ship(), flight::station()].map(Elements::from);
    glass::screen(BUTTONS, |g| {
        let edge = SCREEN / 4.0;
        // Day and night first, then the lines.
        let sun = sun();
        let night = |x: f64| {
            let angle = (x - sun.x).to_radians().cos();
            (-angle / sun.y.to_radians().tan()).atan().to_degrees()
        };
        let terminator = steps(-180.0, 180.0, 120).map(|x| place(v(x, night(x))));
        // The day is a little lighter; it is the side of the pole that has sunlight.
        let pole = if sun.y > 0.0 { edge } else { 3.0 * edge };
        let day = terminator.clone().chain([v(SCREEN, pole), v(0.0, pole)]);
        g.area(day, GREY, 0.2);
        g.stroke(terminator, GREY, 0.8, "");
        for tens in (-150..=150).step_by(30).map(f64::from) {
            g.stroke(
                [v(tens, 90.0), v(tens, -90.0)].map(place),
                Color::Neutral,
                0.5,
                "",
            );
        }
        for tens in (-60..=60).step_by(30).map(f64::from) {
            g.stroke(
                [v(-180.0, tens), v(180.0, tens)].map(place),
                Color::Neutral,
                0.5,
                "",
            );
        }
        for coast in COAST {
            let points = coast.iter().map(|&(x, y)| v(x.into(), y.into()) / 10.0);
            line(g, points, Color::Planet, 0.6);
        }
        for (x, y) in BASES {
            let at = place(v(x, y));
            g.stroke(
                rectangle(at - 1.6, at + 1.6).into_iter().chain([at - 1.6]),
                WHITE,
                0.6,
                "",
            );
        }
        let period = station.period();
        for (orbit, color) in [(station, YELLOW), (ship, GREEN)] {
            let dim = if color == GREEN {
                Color::Frame
            } else {
                Color::Sun
            };
            line(g, track(orbit, [-0.9 * period, 0.0]), dim, 0.6);
            line(g, track(orbit, [0.0, 0.9 * period]), color, 1.1);
            let horizon = (earth().radius / orbit.radius()).acos();
            line(g, circle_around(now(&orbit), horizon), dim, 0.8);
        }
        for (orbit, color, name, side) in [
            (station, YELLOW, "ISS", Anchor::Right),
            (ship, GREEN, "GL-02", Anchor::Left),
        ] {
            let at = place(now(&orbit));
            g.stroke([at - v(5.0, 0.0), at + v(5.0, 0.0)], color, 2.0, "");
            g.stroke([at - v(0.0, 5.0), at + v(0.0, 5.0)], color, 2.0, "");
            let away = if matches!(side, Anchor::Left) {
                6.0
            } else {
                -6.0
            };
            g.small(at + v(away, 7.0), name, side, color);
        }
        g.title("Map: Earth");
        for (number, at) in [
            (1, place(now(&ship)) + v(8.0, -11.0)),
            (2, place(now(&station)) + v(-10.0, -12.0)),
            (3, place(v(-105.0, -62.0))),
            (4, place(v(5.0, 23.0))),
            (5, place(v(148.0, 62.0))),
            (6, place(v(-83.0, -10.0))),
            (7, place(v(-64.0, 25.0))),
        ] {
            g.mark(number, at);
        }
        let bottom = SCREEN - CH / 2.0;
        for (label, text, color, y) in [
            ("SHP:", ship_line(ship), GREEN, bottom - CH),
            ("TGT:", readout("ISS", &station) + "]", YELLOW, bottom),
        ] {
            g.small(v(CW / 2.0, y), label, Anchor::Left, color);
            g.small(v(4.0 * CW, y), &text, Anchor::Left, color);
        }
    })
}

fn ship_line(ship: Elements) -> String {
    format!("{}, Crs {:05.1}°]", readout("GL-02", &ship), course(ship))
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
    let labels = ["UP", "DN", "MOD", "OK", "", "", "", "", "", "", "", ""];
    glass::screen(labels, |g| {
        g.title("Map: Display parameters");
        let items = [
            ("Orbit lines", "Groundtrack"),
            ("Horizon lines", "ON"),
            ("Terminator", "Line+shading"),
            ("Grid lines", "ON"),
            ("Coastlines", "ON"),
            ("Contour lines", "ON"),
            ("Base markers", "ON"),
            ("Navaid markers", "OFF"),
            ("Natural satellites", "OFF"),
        ];
        for ((name, value), row) in items.into_iter().zip((0..).map(f64::from)) {
            let y = (3.5 + row) * CH;
            g.small(v(2.5 * CW, y), name, Anchor::Left, WHITE);
            g.small(v(25.0 * CW, y), value, Anchor::Left, WHITE);
        }
        g.frame(v(2.0 * CW, 3.0 * CH), v(SCREEN - 2.0 * CW, 4.0 * CH), WHITE);
    })
}
