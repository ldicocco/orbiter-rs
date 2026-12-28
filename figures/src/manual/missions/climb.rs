//! The figures of Chapter 21.

use orbiter_core::constants::DAY;
use orbiter_core::glam::DVec3;

use super::drawing::{Kind, Screen, timeline};
use super::flight::{Ascent, ascent, earth};
use super::meeting::{Frame, RUNWAY, Readout, STATION, State, in_plane, windows};
use crate::canvas::{Anchor, Canvas, Color, Text, steps, v};
use crate::plot::{Axis, Plot};
use crate::shapes;

/// The distance from the center of the Earth at which the checklist ends the climb.
pub const TARGET: f64 = 6.731e6;

/// The climb into the plane of the station.
pub fn flight() -> Ascent {
    ascent(STATION.inclination(), TARGET)
}

/// The original's own flight (`Flights/DG to the moon`), seconds after the engines start
/// and kilometers.
const RECORDED: [(f64, f64); 8] = [
    (79.0, 7.3),
    (139.0, 18.1),
    (199.0, 29.1),
    (259.0, 32.7),
    (359.0, 45.0),
    (459.0, 49.5),
    (559.0, 57.1),
    (659.0, 62.4),
];

/// The plane of the station's orbit as a line on the map, at three moments.
pub fn window() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("longitude (degrees)", [-110.0, -40.0], 10.0),
        Axis::linear("latitude (degrees)", [0.0, 55.0], 10.0),
        v(560.0, 420.0),
    );
    let crossing = windows(&STATION, RUNWAY, STATION.date)[0];
    let normal = STATION.normal();
    let across = normal.cross(DVec3::Z).normalize();
    let ahead = normal.cross(across);
    let trace = |date: f64| -> Vec<(f64, f64)> {
        steps(0.0, std::f64::consts::TAU, 720)
            .map(|angle| {
                let position = across * angle.cos() + ahead * angle.sin();
                let velocity = DVec3::ZERO;
                let [longitude, latitude] = State {
                    date,
                    position,
                    velocity,
                }
                .ground();
                (longitude, latitude)
            })
            .collect()
    };
    for (minutes, text, latitude, color) in [
        (-90.0, "90 minutes before", 46.0, Color::Neutral),
        (-45.0, "45 minutes before", 28.0, Color::Other),
        (0.0, "in the window", 20.0, Color::Orbit),
    ] {
        let line = trace(crossing + minutes / 1440.0);
        // Only the half on which the ships fly to the southeast.
        let south = |pair: &[(f64, f64)]| {
            pair[1].1 < pair[0].1 && (pair[1].0 - pair[0].0).abs() < 10.0
        };
        let half: Vec<_> = line
            .windows(2)
            .filter(|pair| south(pair))
            .map(|pair| pair[0])
            .filter(|&(x, y)| {
                (-110.0..=-40.0).contains(&x) && (0.0..=55.0).contains(&y)
            })
            .collect();
        // The name, along the line.
        if let Some(pair) = half.windows(9).find(|pair| pair[0].1 < latitude) {
            let [from, to] = [pair[0], pair[8]].map(|(x, y)| p.at(x, y));
            let along = (to - from).normalize();
            let style = Text {
                color,
                size: 11.5,
                turn: along.to_angle(),
                ..Text::default()
            };
            p.canvas().text(from + along.perp() * 9.0, text, style);
        }
        if minutes == 0.0 {
            p.curve(half, color);
        } else {
            p.dashed(half, color);
        }
    }
    for ([x, y], name, offset, anchor) in [
        (RUNWAY, "Cape Canaveral", v(-8.0, -8.0), Anchor::Right),
        ([-82.4, 23.0], "Habana", v(-8.0, 0.0), Anchor::Right),
        ([-75.48, 37.83], "Wallops Island", v(8.0, 0.0), Anchor::Left),
    ] {
        p.dot(x, y, Color::Motion);
        p.label([x, y], offset, name, (anchor, Color::Neutral));
    }
    let from = p.at(-52.0, 47.0);
    let c = p.canvas();
    c.arrow(from + v(40.0, 0.0), from - v(22.0, 0.0), Color::Neutral);
    c.note(
        from + v(9.0, 13.0),
        "the plane moves west",
        Anchor::Center,
        Color::Neutral,
    );
    p.finish()
}

/// The first 170 kilometers from the side, true to scale.
pub fn climb() -> Canvas {
    const SCALE: f64 = 2.9e-3;
    let mut c = Canvas::points(560.0, 262.0);
    let origin = v(56.0, 36.0);
    let flight = flight();
    let place = |range: f64, altitude: f64| origin + v(range, altitude) * SCALE;
    c.fill(
        [v(0.0, 0.0), v(560.0, 0.0), v(560.0, 36.0), v(0.0, 36.0)],
        Color::Ground,
        0.4,
    );
    for altitude in [10.0, 20.0, 30.0, 40.0, 50.0] {
        let y = place(0.0, altitude * 1e3).y;
        c.stroke([v(56.0, y), v(520.0, y)], Color::Faint, 0.7, "");
        c.note(
            v(526.0, y),
            &format!("{altitude:.0} km"),
            Anchor::Left,
            Color::Neutral,
        );
    }
    let path = flight.moments.iter().map(|m| (m, m.downrange(flight.wind)));
    c.curve(
        path.clone()
            .take_while(|(_, range)| *range < 158e3)
            .map(|(m, range)| place(range, m.altitude())),
        Color::Orbit,
    );
    for range in [0.0, 50.0, 100.0, 150.0] {
        let at = place(range * 1e3, 0.0);
        c.line(at, at - v(0.0, 5.0), Color::Neutral);
        c.note(
            at - v(0.0, 14.0),
            &format!("{range:.0} km"),
            Anchor::Center,
            Color::Neutral,
        );
    }
    for (seconds, lines, offset, anchor) in [
        (
            84.0,
            ["nose 70° up: out", "of the thick air"],
            v(22.0, 4.0),
            Anchor::Left,
        ),
        (
            190.0,
            ["nose 20° up at 30 km:", "now speed counts"],
            v(-10.0, 30.0),
            Anchor::Right,
        ),
        (
            246.0,
            ["nose near the horizon", "above 50 km"],
            v(0.0, 44.0),
            Anchor::Center,
        ),
    ] {
        let (m, range) = path
            .clone()
            .find(|(m, _)| m.time >= seconds)
            .expect("the flight lasts longer");
        let at = place(range, m.altitude());
        shapes::ship_side(&mut c, at, m.pitch, 34.0, Color::Motion);
        for (text, row) in lines.iter().zip([0.0, 1.0]) {
            c.note(
                at + offset - v(0.0, 14.0 * row),
                text,
                anchor,
                Color::Neutral,
            );
        }
    }
    c.note(
        place(62e3, 5e3),
        "150 m/s: rotate, 10° up, gear up, turn to the heading",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

/// Altitude and speed until the engines stop, next to a flight in the original.
pub fn profile() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("time after the engines start (s)", [0.0, 720.0], 60.0),
        Axis::linear("altitude (km)", [0.0, 100.0], 20.0),
        v(560.0, 330.0),
    );
    let flight = flight();
    let altitudes = flight.moments.iter().map(|m| (m.time, m.altitude() / 1e3));
    let speeds = flight
        .moments
        .iter()
        .map(|m| (m.time, m.air_velocity(flight.wind).length() / 1e2));
    let end = flight.event("cut-off").time;
    p.curve(altitudes.filter(|(t, _)| *t <= end), Color::Orbit);
    p.dashed(speeds.filter(|(t, _)| *t <= end), Color::Motion);
    for (time, altitude) in RECORDED {
        p.dot(time, altitude, Color::Frame);
    }
    p.label(
        [250.0, 50.0],
        v(-2.0, 14.0),
        "altitude",
        (Anchor::Right, Color::Orbit),
    );
    p.label(
        [430.0, 36.0],
        v(8.0, -4.0),
        "speed in the air, in units of 100 m/s",
        (Anchor::Left, Color::Motion),
    );
    p.label(
        [160.0, 20.0],
        v(6.0, -8.0),
        "a flight recorded in the original",
        (Anchor::Left, Color::Frame),
    );
    p.finish()
}

/// The Orbit MFD in the second in which the engines stop.
pub fn cut_off() -> Canvas {
    let (mut c, screen) = Screen::alone(
        Anchor::Left,
        "Orbit: Earth",
        [
            &["REF", "AR", "TGT", "NT", "MOD", "FRM"],
            &["PRJ", "DST", "HUD"],
        ],
    );
    let flight = flight();
    // The original's checklist starts half of the climb before the crossing.
    let launch = windows(&STATION, RUNWAY, STATION.date)[0] - 354.0 / DAY;
    let ship = in_plane(&STATION, RUNWAY, launch, flight.event("cut-off"));
    let readout = Readout::new(&ship, Frame::Equator);
    let station = Readout::new(&STATION.at(ship.date), Frame::Equator);
    screen.text(&mut c, [24.5, 0.0], "Frm EQU Prj SHP", Color::Amber);
    c.stroke(
        crate::canvas::ring(
            screen.middle(v(0.0, 0.0)),
            106.0 * earth().radius / 6.76e6,
        ),
        Color::Ground,
        1.0,
        "",
    );
    for (r, color) in [(&station, Color::Amber), (&readout, Color::Phosphor)] {
        let turn = r.argument - r.anomaly;
        screen.orbit(&mut c, r.shape, [turn, r.anomaly], 106.0 / 6.76e6, color);
    }
    screen.text(&mut c, [0.0, 1.0], "--OSC.EL.--", Color::Phosphor);
    screen.lines(&mut c, [0.0, 2.0], &readout.lines(false), Color::Phosphor);
    screen.text(&mut c, [28.0, 1.0], "ISS", Color::Amber);
    screen.lines(&mut c, [28.0, 2.0], &station.lines(false), Color::Amber);
    screen.text(&mut c, [17.0, 18.5], "G 1.00", Color::Phosphor);
    let mut remark = |line: f64, y: f64, lines: &[&str]| {
        screen.remark(&mut c, [-0.3, line], y, lines);
    };
    remark(4.0, 246.0, &["PeR is still low: 16 km", "above the ground"]);
    remark(5.0, 198.0, &["ApR has reached 6.731M:", "engines off, now"]);
    remark(
        10.0,
        136.0,
        &["time to the highest point:", "30 minutes to wait"],
    );
    remark(
        12.0,
        82.0,
        &["the same as the station's:", "you hit the plane"],
    );
    c
}

/// The path to the highest point, and what the second burn does.
pub fn insertion() -> Canvas {
    let mut c = Canvas::new(v(-10.6, -7.6), v(21.2, 15.2), 26.5);
    let flight = flight();
    // Altitudes are drawn ten times too large.
    let lift = |p: orbiter_core::glam::DVec2| {
        let altitude = p.length() - earth().radius;
        p.normalize() * (5.0 + altitude * 5e-6)
    };
    c.disc(v(0.0, 0.0), 5.0, Color::Planet);
    let index = |name: &str| {
        let event = flight.events.iter().find(|event| event.0 == name);
        event.expect("the event has happened").1
    };
    let (cut, top) = (index("cut-off"), index("insertion"));
    let path = |range: &[super::flight::Moment]| -> Vec<_> {
        range.iter().step_by(4).map(|m| lift(m.position)).collect()
    };
    c.curve(path(&flight.moments[..cut]), Color::Motion);
    c.curve(path(&flight.moments[cut..]), Color::Orbit);
    // Without the second burn the ship falls back on the other side.
    let end = flight.moments[top];
    let mirror = |p: orbiter_core::glam::DVec2| {
        let axis = end.position.normalize();
        axis * (2.0 * p.dot(axis)) - p
    };
    let back: Vec<_> = flight.moments[cut..top]
        .iter()
        .rev()
        .step_by(4)
        .map(|m| lift(mirror(m.position)))
        .collect();
    c.stroke(back, Color::Neutral, 1.0, "4 3");
    let circle = lift(end.position).length();
    c.stroke(
        crate::canvas::ring(v(0.0, 0.0), circle),
        Color::Frame,
        1.2,
        "",
    );
    let start = lift(flight.moments[0].position);
    c.dot(start, Color::Neutral);
    c.label(
        start + v(-0.3, 2.2),
        "launch",
        Anchor::Right,
        Color::Neutral,
    );
    c.stroke([start, start + v(-0.2, 2.0)], Color::Faint, 1.0, "");
    let at = lift(flight.moments[cut].position);
    c.dot(at, Color::Motion);
    c.label(at + v(1.7, 1.1), "engines off", Anchor::Left, Color::Motion);
    c.note(
        at + v(1.7, 0.45),
        "92 km up, after 12 minutes",
        Anchor::Left,
        Color::Neutral,
    );
    c.stroke([at, at + v(1.6, 0.9)], Color::Faint, 1.0, "");
    let at = lift(end.position);
    let along = at.normalize().perp() * -1.0;
    shapes::ship(&mut c, at, along.to_angle(), 24.0, Color::Motion);
    c.arrow(at + along * 0.6, at + along * 2.0, Color::Motion);
    c.label(at + v(0.9, 0.0), "second burn", Anchor::Left, Color::Motion);
    c.note(
        at + v(0.9, -0.65),
        "360 km up, 101 m/s",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(
        v(-7.2, 6.2),
        "without it, the dashed",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        v(-7.2, 5.7),
        "way back into the air",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(v(0.0, 0.0), "Earth", Anchor::Center, Color::Paper);
    c
}

pub fn events() -> Canvas {
    timeline(&[
        (
            "T − 1 h 40 min",
            &["map and target", "warp to the window"],
            Kind::Coast,
        ),
        ("0:00", &["full thrust"], Kind::Burn),
        ("0:16", &["152 m/s: rotate", "gear up, turn"], Kind::Contact),
        ("0:43", &["1 km: nose to 70°"], Kind::Burn),
        ("2:29", &["30 km: nose to 20°", "thrusters on"], Kind::Burn),
        ("3:40", &["50 km: hold the", "marker level"], Kind::Burn),
        ("11:36", &["ApR 6.731M:", "engines off"], Kind::Burn),
        ("12 to 42 min", &["coast up,", "turn prograde"], Kind::Coast),
        ("42:08", &["101 m/s, 6 s:", "circular orbit"], Kind::Burn),
        (
            "one orbit later",
            &["trim the plane", "at a node"],
            Kind::Coast,
        ),
    ])
}
