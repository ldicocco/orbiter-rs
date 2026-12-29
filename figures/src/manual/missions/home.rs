//! The figures of Chapter 25, for the scenario `Checklists/Mission 3 - Deorbit`.

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::constants::DAY;

use super::drawing::{Kind, Screen, digits, timeline};
use super::entry::{Fall, INTERFACE, Moment, choices, descent, fall};
use super::flight::{Shape, earth, wind};
use super::meeting::{DOCKED, RUNWAY};
use crate::canvas::{
    Anchor, Canvas, Color, Font, Text, rectangle, ring, steps, unit, v,
};
use crate::plot::{Axis, Plot};
use crate::shapes;

/// The mass of the ship: 18.1 % of the main tank, and nearly all of the small one.
#[cfg(test)]
const MASS: f64 = 13_849.0;
/// The altitude of Mir's orbit, and that to which the burn lowers the other side.
pub const ORBIT: f64 = 306e3;
pub const TARGET: f64 = 40e3;
/// The burn, in seconds after the start of the scenario.
const BURN: f64 = 3_660.0;
/// From the speed of 750 m/s to the runway, in kilometers.
const GLIDE: f64 = 166.0;
/// The glide slope that the instruments show, in radians.
const SLOPE: f64 = 4.0 * PI / 180.0;

/// The way from the burn to the air.
fn fall_to(lowest: f64) -> Fall {
    fall(ORBIT, lowest, DOCKED.inclination())
}

/// The whole way on a map.
pub fn track() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("longitude (degrees)", [-180.0, 180.0], 30.0),
        Axis::linear("latitude (degrees)", [-60.0, 60.0], 20.0),
        v(560.0, 236.0),
    );
    let flight = descent();
    // Before the burn, the ship flies with Mir.
    let before = steps(0.0, BURN, 60).map(|time| {
        let [longitude, latitude] = DOCKED.at(DOCKED.date + time / DAY).ground();
        (longitude, latitude)
    });
    let place = |moment: &Moment| (moment.longitude, moment.latitude);
    let [falls, flies] = [true, false].map(|is_above| {
        let moments = flight.iter();
        let part = moments.filter(|m| (m.altitude * 1e3 > INTERFACE) == is_above);
        part.map(place).collect::<Vec<_>>()
    });
    let parts = [
        (before.collect::<Vec<_>>(), Color::Faint),
        (falls, Color::Orbit),
        (flies, Color::Motion),
    ];
    for (part, color) in &parts {
        for piece in part.chunk_by(|a, b| (a.0 - b.0).abs() < 90.0) {
            p.curve(piece.iter().copied(), *color);
        }
    }
    let [start, burn, air] = parts.map(|(part, _)| part[0]);
    for ((x, y), text, offset, anchor, color) in [
        (burn, "burn", v(0.0, -13.0), Anchor::Center, Color::Orbit),
        (
            air,
            "120 km high: the air begins",
            v(-2.0, 13.0),
            Anchor::Right,
            Color::Motion,
        ),
        (
            start,
            "start",
            v(0.0, -13.0),
            Anchor::Center,
            Color::Neutral,
        ),
    ] {
        p.dot(x, y, color);
        p.label([x, y], offset, text, (anchor, color));
    }
    p.dot(RUNWAY[0], RUNWAY[1], Color::Frame);
    p.label(
        RUNWAY,
        v(0.0, 12.0),
        "Cape Canaveral",
        (Anchor::Center, Color::Frame),
    );
    p.finish()
}

/// How far the ship flies, for every choice of the lowest point.
pub fn choice() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("PeA after the burn (km)", [-300.0, 100.0], 50.0),
        Axis::linear("from the burn to the runway (1,000 km)", [0.0, 28.0], 4.0),
        v(560.0, 300.0),
    );
    let ways = choices();
    p.curve(
        ways.iter().map(|way| (way[0], (way[2] + GLIDE) / 1e3)),
        Color::Motion,
    );
    p.dashed(
        steps(-300.0, 65.0, 73).map(|low| (low, fall_to(low * 1e3).distance / 1e6)),
        Color::Orbit,
    );
    let here = ways.iter().find(|way| way[0] * 1e3 == TARGET);
    let [low, burn, range] = *here.expect("the choice of the chapter");
    let total = (range + GLIDE) / 1e3;
    p.dot(low, total, Color::Motion);
    p.label(
        [low, total],
        v(-8.0, 12.0),
        &format!("this chapter: 40 km, {burn:.0} m/s"),
        (Anchor::Right, Color::Motion),
    );
    p.label(
        [-200.0, 15.6],
        v(0.0, 13.0),
        "to the runway",
        (Anchor::Right, Color::Motion),
    );
    p.label(
        [-200.0, 7.0],
        v(0.0, -12.0),
        "to the air, 120 km high",
        (Anchor::Left, Color::Orbit),
    );
    let (low, high) = (p.at(70.0, 0.0), p.at(100.0, 28.0));
    let c = p.canvas();
    c.area(rectangle(low, high), Color::Sun);
    let style = Text {
        size: 11.5,
        turn: FRAC_PI_2,
        ..Text::default()
    };
    c.text(low.midpoint(high), "the ship skips off the air", style);
    p.finish()
}

/// Altitude against speed on the way through the air, with the distance still to go.
pub fn profile() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("speed in the air (km/s)", [0.0, 8.0], 1.0),
        Axis::linear("altitude (km)", [0.0, 120.0], 20.0),
        v(560.0, 340.0),
    );
    let flight = descent();
    let at = |moment: &Moment| (moment.speed / 1e3, moment.altitude);
    p.curve(
        flight
            .iter()
            .filter(|m| m.altitude * 1e3 < INTERFACE)
            .map(at),
        Color::Motion,
    );
    for (left, text, offset, anchor) in [
        (8_000.0, "8,000", v(-8.0, 9.0), Anchor::Right),
        (6_000.0, "6,000", v(8.0, -8.0), Anchor::Left),
        (4_000.0, "4,000", v(-2.0, 13.0), Anchor::Right),
        (3_000.0, "3,000", v(6.0, -12.0), Anchor::Left),
        (2_000.0, "2,000", v(-2.0, 13.0), Anchor::Right),
        (1_000.0, "1,000", v(6.0, -12.0), Anchor::Left),
        (500.0, "500", v(-6.0, 12.0), Anchor::Right),
        (300.0, "300", v(8.0, -10.0), Anchor::Left),
        (67.0, "67", v(8.0, -6.0), Anchor::Left),
    ] {
        let (x, y) = at(with_left(&flight, left));
        p.dot(x, y, Color::Motion);
        p.label(
            [x, y],
            offset,
            &format!("{text} km to go"),
            (anchor, Color::Motion),
        );
    }
    for (x, y, text) in [
        (6.2, 98.0, "nose 40° up, bank 65° to 80°"),
        (3.2, 88.0, "below 5.8 km/s: nose 11° up,"),
        (3.2, 82.0, "bank 65° to 30°"),
        (2.6, 25.0, "below 750 m/s: glide, wings level"),
    ] {
        p.label([x, y], v(0.0, 0.0), text, (Anchor::Center, Color::Neutral));
    }
    p.finish()
}

/// A ship from behind, at three bank angles, with its lift.
pub fn bank() -> Canvas {
    const LIFT: f64 = 84.0;
    let mut c = Canvas::points(560.0, 214.0);
    for (x, bank, title, lines) in [
        (
            95.0,
            0.0f64,
            "wings level",
            ["all lift points up:", "you climb and skip"],
        ),
        (
            280.0,
            60.0,
            "bank 60°",
            ["half of it points up:", "the sink rate stays"],
        ),
        (
            465.0,
            80.0,
            "bank 80°",
            ["a sixth of it points up:", "you do not climb again"],
        ),
    ] {
        let center = v(x, 94.0);
        shapes::heading(&mut c, v(x, 202.0), title);
        let up = unit(FRAC_PI_2 - bank.to_radians());
        let side = -up.perp();
        c.stroke(
            [center - side * 44.0, center + side * 44.0],
            Color::Neutral,
            3.4,
            "",
        );
        c.disc(center, 8.5, Color::Neutral);
        for wing in [-13.0, 13.0] {
            c.stroke(
                [
                    center + side * wing,
                    center + side * wing * 1.25 + up * 17.0,
                ],
                Color::Neutral,
                2.4,
                "",
            );
        }
        let tip = center + up * LIFT;
        c.arrow(center, tip, Color::Orbit);
        c.dashed(tip, v(center.x, tip.y), Color::Faint);
        if bank > 0.0 {
            c.arrow(
                center,
                v(center.x, tip.y.max(center.y + 11.0)),
                Color::Motion,
            );
        }
        for (text, y) in lines.iter().zip([34.0, 19.0]) {
            c.note(v(x, y), text, Anchor::Center, Color::Neutral);
        }
    }
    c.label(v(107.0, 160.0), "lift", Anchor::Left, Color::Orbit);
    c.note(
        v(286.0, 148.0),
        "what holds you up",
        Anchor::Right,
        Color::Motion,
    );
    c
}

/// The runway from the side: the slope of the instruments and that of the lights.
pub fn slope() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("distance to the threshold (km)", [0.0, 20.0], 2.0),
        Axis::linear("height (m)", [0.0, 2_000.0], 200.0),
        v(560.0, 320.0),
    );
    let height = |angle: f64, from: f64| move |x: f64| (x * 1e3 - from) * angle.tan();
    p.function(height(SLOPE, 0.0), Color::Orbit);
    p.function(height(6f64.to_radians(), 0.0), Color::Faint);
    p.function(height(2f64.to_radians(), 0.0), Color::Faint);
    p.function(height(20f64.to_radians(), 2_000.0), Color::Other);
    for (x, y, offset, text, color, anchor) in [
        (
            12.6,
            880.0,
            v(8.0, -12.0),
            "4°: the bar in the HSI is centered",
            Color::Orbit,
            Anchor::Left,
        ),
        (
            15.0,
            1_576.0,
            v(8.0, -9.0),
            "the bar is at its end",
            Color::Neutral,
            Anchor::Left,
        ),
        (
            15.6,
            545.0,
            v(8.0, -10.0),
            "the bar is at its end",
            Color::Neutral,
            Anchor::Left,
        ),
        (
            6.6,
            1_700.0,
            v(8.0, 0.0),
            "20°: the PAPI,",
            Color::Other,
            Anchor::Left,
        ),
        (
            6.3,
            1_570.0,
            v(8.0, 0.0),
            "for a glide without engines",
            Color::Other,
            Anchor::Left,
        ),
    ] {
        p.label([x, y], offset, text, (anchor, color));
    }
    for km in [2.0, 4.0, 8.0, 16.0] {
        let y = km * 1e3 * SLOPE.tan();
        p.dot(km, y, Color::Orbit);
        p.label(
            [km, y],
            v(if km < 3.0 { 13.0 } else { 4.0 }, -11.0),
            &format!("{y:.0} m"),
            (Anchor::Left, Color::Orbit),
        );
    }
    p.finish()
}

/// The lights beside the runway, and what they say.
pub fn lights() -> Canvas {
    let mut c = Canvas::points(560.0, 226.0);
    shapes::heading(&mut c, v(150.0, 212.0), "PAPI: four lights in a row");
    for (row, whites, text) in [
        (0.0, 4, "too high"),
        (1.0, 3, "a little high"),
        (2.0, 2, "on the slope"),
        (3.0, 1, "a little low"),
        (4.0, 0, "too low"),
    ] {
        let y = 182.0 - row * 38.0;
        c.panel(
            v(24.0, y - 14.0),
            v(168.0, y + 14.0),
            Color::Glass,
            Color::Glass,
        );
        for i in 0..4 {
            let color = if i < whites { Color::Paper } else { Color::Red };
            c.disc(v(48.0 + f64::from(i) * 32.0, y), 6.5, color);
        }
        c.note(v(180.0, y), text, Anchor::Left, Color::Neutral);
    }
    shapes::heading(&mut c, v(420.0, 212.0), "VASI: a white bar and a red one");
    for (row, shift, text) in [
        (0.0, 13.0, "white above red: too high"),
        (1.0, 0.0, "in line: on the slope of 1.5°"),
        (2.0, -13.0, "white below red: too low"),
    ] {
        let y = 172.0 - row * 60.0;
        c.panel(
            v(310.0, y - 23.0),
            v(384.0, y + 23.0),
            Color::Glass,
            Color::Glass,
        );
        for i in 0..3 {
            let x = f64::from(i) * 10.0;
            c.disc(v(318.0 + x, y), 3.4, Color::Red);
            c.disc(v(356.0 + x, y), 3.4, Color::Red);
        }
        for x in [343.0, 351.0] {
            c.disc(v(x, y + shift), 3.4, Color::Paper);
        }
        c.note(v(394.0, y), text, Anchor::Left, Color::Neutral);
    }
    c
}

/// The HSI twelve kilometers before the runway: a little left of the line, and low.
pub fn hsi() -> Canvas {
    const RADIUS: f64 = 62.0;
    let (mut c, screen) =
        Screen::alone(Anchor::Right, "HSI", [&["L/R", "NAV", "OB-", "OB+"], &[]]);
    let (green, white) = (Color::Phosphor, Color::Paper);
    let place = |x: f64, y: f64| screen.middle(v(x, y));
    // The needle shows the angle between the line of the runway and the bearing.
    let (heading, course, bearing) = (334.0f64, 330.0f64, 331.6f64);
    let (distance, altitude) = (12_000.0f64, 720.0f64);
    let slope = altitude.atan2(distance).to_degrees();
    for (x, source) in [(-64.0, 0), (64.0, 1)] {
        let center = place(x, 0.0);
        let small = Text {
            anchor: Anchor::Left,
            color: green,
            font: Font::Mono,
            size: 9.0,
            ..Text::default()
        };
        let (name, station, obs) = [
            ("NAV1 112.70MHz", "VOR KSCX", course),
            ("NAV2 134.20MHz", "ILS Rwy 33 Cape Can", course),
        ][source];
        let (toward, away) = [(332.4, 13_900.0), (bearing, distance)][source];
        c.text(center + v(-RADIUS, 88.0), name, small);
        c.text(center + v(-RADIUS, 76.0), station, small);
        let miss: f64 = toward - obs;
        for (y, left, right) in [
            (
                -78.0,
                format!("CRS {obs:03.0}°"),
                format!("BRG {toward:03.0}°"),
            ),
            (
                -90.0,
                format!("DEV {:02.0}°", miss.abs()),
                format!("DST{}", digits(away, 4)),
            ),
        ] {
            c.text(center + v(-RADIUS, y), &left, small);
            let right_side = Text {
                anchor: Anchor::Right,
                ..small
            };
            c.text(center + v(RADIUS, y), &right, right_side);
        }
        // The card, turned so that the heading is at the top.
        let angle = |degrees: f64| FRAC_PI_2 - (degrees - heading).to_radians();
        for tick in 0..36 {
            let ray = unit(angle(f64::from(tick) * 10.0));
            let inner = if tick % 3 == 0 { 0.85 } else { 0.9 };
            c.stroke(
                [center + ray * RADIUS * inner, center + ray * RADIUS],
                white,
                1.0,
                "",
            );
        }
        let names = [
            "N", "3", "6", "E", "12", "15", "S", "21", "24", "W", "30", "33",
        ];
        for (name, i) in names.iter().zip((0..).map(f64::from)) {
            let at = center + unit(angle(i * 30.0)) * RADIUS * 0.74;
            c.text(
                at,
                name,
                Text {
                    anchor: Anchor::Center,
                    color: white,
                    ..small
                },
            );
        }
        if source == 1 {
            let y = -(slope - 4.0).clamp(-2.0, 2.0) * 0.3 * RADIUS;
            c.stroke(
                [center + v(-RADIUS / 2.0, y), center + v(RADIUS / 2.0, y)],
                Color::Amber,
                2.4,
                "",
            );
        }
        // The arrow of the course; its middle part moves sideways.
        let along = unit(angle(obs));
        let aside = -along.perp();
        let shift = aside * miss.clamp(-10.0, 10.0) * 0.06 * RADIUS;
        c.stroke(
            [
                center + along * RADIUS * 0.42,
                center + along * RADIUS * 0.66,
            ],
            green,
            2.4,
            "",
        );
        c.stroke(
            [
                center - along * RADIUS * 0.66,
                center - along * RADIUS * 0.42,
            ],
            green,
            2.4,
            "",
        );
        let tip = center + along * RADIUS * 0.7;
        c.fill(
            [
                tip,
                tip - along * 9.0 + aside * 5.0,
                tip - along * 9.0 - aside * 5.0,
            ],
            green,
            1.0,
        );
        c.stroke(
            [
                center + shift - along * RADIUS * 0.38,
                center + shift + along * RADIUS * 0.38,
            ],
            green,
            2.4,
            "",
        );
        for i in -5..=5 {
            let at = center + aside * f64::from(i) * 0.12 * RADIUS;
            c.stroke([at - along * 2.0, at + along * 2.0], white, 0.9, "");
        }
        c.stroke(
            [
                v(0.0, 7.0),
                v(0.0, -7.0),
                v(0.0, 2.0),
                v(-6.0, -2.0),
                v(0.0, 2.0),
                v(6.0, -2.0),
            ]
            .map(|p| center + p),
            Color::Red,
            1.4,
            "",
        );
        c.text(center + v(-RADIUS, -62.0), "TO", small);
    }
    let center = place(64.0, 0.0);
    screen.point(
        &mut c,
        center + v(8.0, RADIUS * 0.3),
        226.0,
        &["needle to the right:", "steer right"],
    );
    let y = -(slope - 4.0) * 0.3 * RADIUS;
    screen.point(
        &mut c,
        center + v(RADIUS / 2.0, y),
        166.0,
        &["bar above the middle:", "you are too low"],
    );
    screen.point(
        &mut c,
        center + v(RADIUS, -90.0),
        92.0,
        &["12 km to the threshold:", "839 m would be right"],
    );
    c
}

/// The last sixty kilometers from above.
pub fn pattern() -> Canvas {
    let mut c = Canvas::new(v(-57.0, -30.0), v(92.0, 41.0), 6.1);
    // North is up; the threshold of runway 33 is at the origin.
    let ahead = unit(FRAC_PI_2 + 30f64.to_radians());
    let place = |moment: &Moment| {
        let [x, y] = [
            (moment.longitude - RUNWAY[0]) * RUNWAY[1].to_radians().cos(),
            moment.latitude - RUNWAY[1],
        ];
        v(x, y) * PI / 180.0 * earth().radius / 1e3
    };
    let flight = descent();
    let path: Vec<_> = flight
        .iter()
        .map(|moment| (moment, place(moment)))
        .skip_while(|(moment, at)| moment.left > 200.0 || at.x < -56.0)
        .collect();
    c.curve(path.iter().map(|(_, at)| *at), Color::Motion);
    let far = ahead * 5.13;
    c.stroke([v(0.0, 0.0), far], Color::Ground, 7.0, "");
    c.stroke([v(0.0, 0.0), far], Color::Neutral, 1.0, "5 4");
    c.label(
        far + v(-1.0, 1.4),
        "runway 33",
        Anchor::Right,
        Color::Neutral,
    );
    c.stroke([v(0.0, 0.0), -ahead * 30.0], Color::Faint, 1.2, "4 3");
    for (time, offset, lines) in [
        (
            4_325.0,
            v(-1.0, 4.4),
            ["17 km high, 420 m/s,", "airbrakes out"],
        ),
        (4_430.0, v(-8.0, 3.6), ["10 km high, 224 m/s", ""]),
        (4_550.0, v(-10.0, -2.2), ["6 km high, 167 m/s", ""]),
        (
            4_610.0,
            v(2.4, -1.6),
            ["3.5 km high, 149 m/s:", "turn, 20° of bank"],
        ),
        (
            4_685.0,
            v(2.0, 1.4),
            ["16 km out, 1.3 km high:", "on the axis, gear down"],
        ),
        (4_825.0, v(2.4, 0.6), ["threshold: 100 m/s,", "nose up"]),
    ] {
        let near = path.windows(2).find(|pair| pair[1].0.time > time);
        let Some([(_, at), (_, next)]) = near else {
            continue;
        };
        shapes::ship(&mut c, *at, (*next - *at).to_angle(), 20.0, Color::Motion);
        for (text, row) in lines.iter().zip([0.0, 1.0]) {
            c.note(
                *at + offset - v(0.0, row * 2.1),
                text,
                Anchor::Left,
                Color::Neutral,
            );
        }
    }
    c.dimension(v(-54.0, -27.0), v(-44.0, -27.0), "10 km", Color::Neutral);
    c.arrow(v(-54.0, -10.0), v(-54.0, -2.0), Color::Neutral);
    c.note(v(-54.0, -0.2), "north", Anchor::Center, Color::Neutral);
    c
}

/// The way down in its true proportions: how flat it is.
pub fn geometry() -> Canvas {
    let mut c = Canvas::new(v(-10.6, -7.7), v(21.2, 15.2), 26.5);
    let ground = earth().radius;
    let show = |angle: f64, altitude: f64| {
        unit(FRAC_PI_2 + 0.6 - angle) * (5.4 + altitude * 5e-6)
    };
    shapes::planet(&mut c, v(0.0, 0.0), 5.4, 0.9);
    c.stroke(
        ring(v(0.0, 0.0), 5.4 + INTERFACE * 5e-6),
        Color::Sun,
        1.0,
        "3 4",
    );
    c.stroke(
        ring(v(0.0, 0.0), 5.4 + ORBIT * 5e-6),
        Color::Neutral,
        1.1,
        "",
    );
    let shape = Shape::between(ground + TARGET, ground + ORBIT);
    let Fall {
        angle: flown, time, ..
    } = fall_to(TARGET);
    c.curve(
        steps(0.0, flown, 90).map(|t| show(t, shape.radius(PI + t) - ground)),
        Color::Orbit,
    );
    // The ground turns below the ship.
    let turning = wind(DOCKED.inclination()).abs();
    let flight = descent();
    let mut air = flight.iter().filter(|m| m.altitude * 1e3 < INTERFACE);
    let first = air.next().expect("the ship comes into the air");
    let angle = |m: &Moment| {
        flown + (first.left - m.left) * 1e3 / ground + turning * (m.time - first.time)
    };
    // The last curve would be a tangle here.
    let far = air.filter(|m| m.left > 60.0 && m.time < 4_400.0);
    c.curve(far.map(|m| show(angle(m), m.altitude * 1e3)), Color::Motion);
    let at = show(0.0, ORBIT);
    c.dot(at, Color::Orbit);
    c.label(at + v(-0.4, 0.7), "burn", Anchor::Right, Color::Orbit);
    c.note(
        at + v(-0.4, 0.1),
        "78 m/s backward",
        Anchor::Right,
        Color::Neutral,
    );
    let at = show(flown, INTERFACE);
    c.dot(at, Color::Motion);
    c.label(
        at + v(1.35, -0.5),
        "the air begins",
        Anchor::Left,
        Color::Motion,
    );
    c.note(
        at + v(1.35, -1.1),
        &format!("after {:.0} minutes", time / 60.0),
        Anchor::Left,
        Color::Neutral,
    );
    let end = flight.last().expect("the flight has moments");
    let at = show(angle(end), 0.0);
    c.dot(at, Color::Frame);
    c.label(at + v(0.1, 1.0), "runway", Anchor::Left, Color::Paper);
    c.note(
        at + v(0.1, 0.45),
        &format!("after {:.0} minutes", end.time / 60.0),
        Anchor::Left,
        Color::Paper,
    );
    c
}

/// The first moment at which only so many kilometers are left.
fn with_left(flight: &[Moment], left: f64) -> &Moment {
    let mut air = flight.iter().filter(|m| m.altitude * 1e3 < INTERFACE);
    air.find(|m| m.left < left)
        .expect("the ship comes that close")
}

pub fn events() -> Canvas {
    timeline(&[
        (
            "− 61 min",
            &["undock from Mir,", "close the nose cone"],
            Kind::Contact,
        ),
        ("0:00", &["backward:", "78 m/s, 3.4 s"], Kind::Burn),
        ("5 min", &["nose forward,", "level, 40° up"], Kind::Coast),
        ("28 min", &["120 km high,", "12,400 km to go"], Kind::Coast),
        ("33 min", &["81 km: bank", "to the left"], Kind::Coast),
        ("46 min", &["5.8 km/s: nose", "down to 11°"], Kind::Coast),
        ("70 min", &["750 m/s, 34 km:", "glide"], Kind::Coast),
        ("74 min", &["10 km: ILS and", "HSI"], Kind::Coast),
        ("78 min", &["on the axis,", "gear down"], Kind::Coast),
        ("80 min", &["touchdown,", "wheel brakes"], Kind::Contact),
    ])
}

#[cfg(test)]
mod tests {
    use super::super::entry::{deorbit, event};
    use super::super::flight::{glider, quoted};
    use super::*;

    #[test]
    fn the_fall_agrees_with_the_simulator() {
        let [time, _, _, _, left] = event("the air begins");
        let fall = fall_to(TARGET);
        quoted("time of the fall", fall.time, time, 20.0);
        // The Cape is first behind the ship, and then ahead of it.
        let [.., behind] = event("  burn");
        let around = 2.0 * PI * earth().radius / 1e3 - behind - left;
        quoted("distance of the fall", fall.distance / 1e3, around, 100.0);
        quoted("the burn", deorbit(ORBIT, TARGET), 78.5, 0.7);
        quoted("its length", glider::burn(MASS, 78.5), 3.4, 0.05);
    }

    #[test]
    fn the_table_of_the_entry() {
        let flight = descent();
        for (left, altitude, speed) in [
            (8_000.0, 78.0, 7.2),
            (6_000.0, 71.0, 6.6),
            (5_000.0, 67.0, 6.0),
            (4_000.0, 64.0, 5.4),
            (3_000.0, 61.0, 4.7),
            (2_000.0, 56.0, 3.9),
            (1_500.0, 54.0, 3.3),
            (1_000.0, 50.0, 2.6),
            (500.0, 43.0, 1.7),
            (300.0, 39.0, 1.2),
        ] {
            let m = with_left(&flight, left);
            quoted("altitude", m.altitude, altitude, 0.6);
            quoted("speed", m.speed / 1e3, speed, 0.06);
        }
    }

    // `VLiftCoeff` in `DeltaGlider.cpp`.

    /// The area of the vertical fins, in m².
    const FINS: f64 = 15.0;
    /// The area of the wing, in m².
    const WING: f64 = 90.0;
    /// The coefficients of lift and drag at an angle of attack (radians) and Mach number.
    fn coefficients(attack: f64, mach: f64) -> [f64; 2] {
        const TABLE: [(f64, f64); 7] = [
            (-60.0, 0.0),
            (-30.0, -0.4),
            (-2.0, 0.0),
            (15.0, 0.7),
            (20.0, 1.0),
            (25.0, 0.8),
            (60.0, 0.0),
        ];
        let degrees = attack.to_degrees();
        let lift = TABLE
            .windows(2)
            .find(|pair| (pair[0].0..=pair[1].0).contains(&degrees))
            .map_or(0.0, |pair| {
                let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
                y0 + (y1 - y0) * (degrees - x0) / (x1 - x0)
            });
        let wave = match mach {
            m if m < 0.75 => 0.0,
            m if m < 1.0 => 0.04 * (m - 0.75) / 0.25,
            m if m < 1.1 => 0.04,
            m => 0.04 * (0.21 / (m * m - 1.0)).sqrt(),
        };
        let induced = lift * lift / (PI * 1.5 * 0.7);
        [lift, 0.015 + 0.4 * attack.sin().powi(2) + induced + wave]
    }

    /// Lift and drag per dynamic pressure, in m².
    fn areas(attack: f64, mach: f64) -> [f64; 2] {
        let [lift, drag] = coefficients(attack, mach);
        [lift * WING, drag * WING + 0.03 * FINS]
    }

    #[test]
    fn the_wings_near_the_ground() {
        let speed = |attack: f64| {
            let lift = coefficients(attack.to_radians(), 0.2)[0];
            (2.0 * MASS * 9.81 / 1.225 / 90.0 / lift).sqrt()
        };
        quoted("level at 2 degrees", speed(2.0), 122.0, 1.0);
        quoted("level at 10 degrees", speed(10.0), 71.0, 1.0);
        let glide = |attack: f64| {
            let [lift, drag] = areas(attack.to_radians(), 0.3);
            lift / drag
        };
        let best = steps(2.0, 14.0, 60).map(glide).fold(0.0, f64::max);
        quoted("best glide", best, 6.0, 0.3);
    }
}
