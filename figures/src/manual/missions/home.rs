//! The figures of Chapter 25, for the scenario `Checklists/Mission 3 - Deorbit`.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use orbiter_core::constants::DAY;

use super::drawing::{Kind, Screen, digits, timeline};
use super::entry::{Entry, INTERFACE, deorbit, entry, fall};
use super::flight::{Moment, Shape, earth, glider};
use super::meeting::{DOCKED, RUNWAY};
use crate::canvas::{
    Anchor, Canvas, Color, Font, Text, rectangle, ring, steps, unit, v,
};
use crate::plot::{Axis, Plot};
use crate::shapes;

/// The mass of the ship: 18.1 % of the main tank.
pub const MASS: f64 = glider::DRY - 86.0 + 0.181 * glider::MAIN_TANK;
/// The altitude of Mir's orbit, and that to which the burn lowers the other side.
pub const ORBIT: f64 = 306e3;
pub const TARGET: f64 = 40e3;
/// The pass of the Cape that the chapter takes, in seconds after the start.
const PASS: f64 = 7_140.0;
/// The glide slope that the instruments show, in radians.
const SLOPE: f64 = 4.0 * PI / 180.0;

/// The way from the burn to ten kilometers above the runway.
pub struct Plan {
    /// Of the burn, in m/s.
    pub burn: f64,
    /// The times and distances over the ground: from the burn to the air, and through it.
    pub fall: [f64; 2],
    pub entry: Entry,
}

impl Plan {
    /// The moment in the air when this distance over the ground is left, in meters.
    fn with_left(&self, left: f64) -> &Moment {
        self.entry
            .moments
            .iter()
            .find(|m| self.range() - m.downrange(self.entry.wind) < left)
            .expect("the ship comes that close")
    }

    pub fn new(periapsis: f64) -> Self {
        let [angle, speed, flown] = fall(ORBIT, periapsis);
        let shape = Shape::between(earth().radius + periapsis, earth().radius + ORBIT);
        // The time from the highest point to the place `flown` further.
        let anomaly = PI + flown;
        let half = ((1.0 - shape.e) / (1.0 + shape.e)).sqrt() * (anomaly / 2.0).tan();
        let eccentric = (2.0 * half.atan()).rem_euclid(TAU);
        let mean = eccentric - shape.e * eccentric.sin();
        let time = (mean - PI) / TAU * shape.period(earth().mu());
        let entry = entry(speed, angle, MASS, DOCKED.inclination(), true);
        let turned = -entry.wind * time;
        Self {
            burn: deorbit(ORBIT, periapsis),
            fall: [time, (flown - turned) * earth().radius],
            entry,
        }
    }

    pub fn end(&self) -> &Moment {
        self.entry.moments.last().expect("the entry has moments")
    }

    pub fn range(&self) -> f64 {
        self.end().downrange(self.entry.wind)
    }

    pub fn seconds(&self) -> f64 {
        self.fall[0] + self.end().time
    }
}

/// The time of the burn after the beginning of the scenario, in seconds, for a landing
/// after the pass at `pass`.
pub fn time_of_burn(plan: &Plan, pass: f64) -> f64 {
    // Along the orbit, the ship covers less in the air than Mir above it.
    let distance = plan.fall[1] + plan.range();
    let turning = -plan.entry.wind;
    let rate = TAU / DOCKED.shape().period(earth().mu()) - turning;
    pass - distance / earth().radius / rate
}

/// The whole way on a map.
pub fn track() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("longitude (degrees)", [-180.0, 180.0], 30.0),
        Axis::linear("latitude (degrees)", [-60.0, 60.0], 20.0),
        v(560.0, 236.0),
    );
    let plan = Plan::new(TARGET);
    let burn = time_of_burn(&plan, PASS);
    let over = |time: f64| {
        let [x, y] = DOCKED.at(DOCKED.date + time / DAY).ground();
        (x, y)
    };
    // Mir's track stands for the ship's: the line over the ground is almost the same.
    let line = |from: f64, to: f64| -> Vec<Vec<(f64, f64)>> {
        let points: Vec<_> = steps(from, to, 120).map(over).collect();
        points
            .chunk_by(|a, b| (a.0 - b.0).abs() < 90.0)
            .map(<[_]>::to_vec)
            .collect()
    };
    let part = plan.fall[1] / (plan.fall[1] + plan.range());
    let air = burn + (PASS - burn) * part;
    for (from, to, color) in [
        (0.0, burn, Color::Faint),
        (burn, air, Color::Orbit),
        (air, PASS, Color::Motion),
    ] {
        for piece in line(from, to) {
            p.curve(piece, color);
        }
    }
    for (time, text, offset, anchor, color) in [
        (burn, "burn", v(0.0, -13.0), Anchor::Center, Color::Orbit),
        (
            air,
            "120 km high: the air begins",
            v(8.0, -9.0),
            Anchor::Left,
            Color::Motion,
        ),
        (0.0, "start", v(0.0, -13.0), Anchor::Center, Color::Neutral),
    ] {
        let (x, y) = over(time);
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
        Axis::linear("from the burn to the runway (1,000 km)", [0.0, 24.0], 4.0),
        v(560.0, 300.0),
    );
    let ways: Vec<_> = steps(-300.0, 65.0, 73)
        .map(|altitude| {
            let plan = Plan::new(altitude * 1e3);
            let total = (plan.fall[1] + plan.range()) / 1e6;
            (altitude, total, plan.fall[1] / 1e6, plan.burn)
        })
        .collect();
    p.curve(ways.iter().map(|w| (w.0, w.1)), Color::Motion);
    p.dashed(ways.iter().map(|w| (w.0, w.2)), Color::Orbit);
    let here = Plan::new(TARGET);
    let total = (here.fall[1] + here.range()) / 1e6;
    p.dot(TARGET / 1e3, total, Color::Motion);
    p.label(
        [TARGET / 1e3, total],
        v(-8.0, 12.0),
        &format!("this chapter: 40 km, {:.0} m/s", here.burn),
        (Anchor::Right, Color::Motion),
    );
    p.label(
        [-200.0, 12.6],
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
    let (low, high) = (p.at(75.0, 0.0), p.at(100.0, 24.0));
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
    let plan = Plan::new(TARGET);
    let entry = &plan.entry;
    let fast = |m: &Moment| m.air_velocity(entry.wind).length() / 1e3;
    p.curve(
        entry.moments.iter().map(|m| (fast(m), m.altitude() / 1e3)),
        Color::Motion,
    );
    for (left, offset, anchor) in [
        (4_000e3, v(-8.0, 0.0), Anchor::Right),
        (3_000e3, v(-8.0, 6.0), Anchor::Right),
        (2_000e3, v(-8.0, 8.0), Anchor::Right),
        (1_000e3, v(-6.0, 12.0), Anchor::Right),
        (500e3, v(-6.0, 12.0), Anchor::Right),
        (200e3, v(8.0, -6.0), Anchor::Left),
    ] {
        let m = plan.with_left(left);
        let at = [fast(m), m.altitude() / 1e3];
        p.dot(at[0], at[1], Color::Motion);
        let text = format!("{:.0} km to go", left / 1e3);
        p.label(at, offset, &text, (anchor, Color::Motion));
    }
    // The average bank angle above Mach 10, once the pilot has found the right one.
    let steady: Vec<f64> = entry
        .moments
        .iter()
        .zip(&entry.banks)
        .filter(|(m, _)| m.mach(entry.wind) > 10.0)
        .map(|(_, bank)| bank.to_degrees())
        .skip_while(|&bank| bank < 70.0)
        .collect();
    let bank = steady.iter().sum::<f64>() / steady.len() as f64;
    let load = entry.greatest_load();
    for (x, y, text) in [
        (6.2, 50.0, format!("nose 40° up, bank around {bank:.0}°:")),
        (6.2, 44.0, format!("at most {load:.1} times your weight")),
        (2.6, 24.0, "below Mach 10: lower the nose,".to_owned()),
        (2.6, 18.0, "below Mach 3: glide, wings level".to_owned()),
    ] {
        p.label([x, y], v(0.0, 0.0), &text, (Anchor::Center, Color::Neutral));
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
            83.0,
            "bank 83°",
            ["almost nothing points up:", "you sink into denser air"],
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
    let mut c = Canvas::new(v(-34.0, -44.0), v(74.0, 66.0), 7.5);
    // North is up; the threshold of runway 33 is at the origin.
    let ahead = unit(FRAC_PI_2 + 30f64.to_radians());
    let gate = -ahead * 16.0;
    const TURN: f64 = 5.0;
    // A left turn onto the line, from the northeast-bound arrival.
    let from = 35f64.to_radians();
    let center = gate + ahead.perp() * TURN;
    let begin = center + unit(from - FRAC_PI_2) * TURN;
    let arrive = begin - unit(from) * 38.0;
    c.curve([arrive, begin], Color::Motion);
    let end = ahead.to_angle() - FRAC_PI_2;
    c.curve(
        steps(from - FRAC_PI_2, end, 40).map(|t| center + unit(t) * TURN),
        Color::Motion,
    );
    c.curve([gate, v(0.0, 0.0)], Color::Motion);
    let far = ahead * 5.13;
    c.stroke([v(0.0, 0.0), far], Color::Ground, 7.0, "");
    c.stroke([v(0.0, 0.0), far], Color::Neutral, 1.0, "5 4");
    c.label(far + v(1.0, 1.6), "runway 33", Anchor::Left, Color::Neutral);
    c.stroke([v(0.0, 0.0), -ahead * 30.0], Color::Faint, 1.2, "4 3");
    for (at, heading) in [
        (arrive + unit(from) * 12.0, from),
        (gate + ahead * 7.0, ahead.to_angle()),
    ] {
        shapes::ship(&mut c, at, heading, 26.0, Color::Motion);
    }
    for (at, offset, lines, anchor) in [
        (
            arrive + unit(from) * 12.0,
            v(1.0, -3.0),
            ["10 km high, 240 m/s,", "airbrakes as needed"],
            Anchor::Left,
        ),
        (
            begin,
            v(1.6, -1.0),
            ["1,500 m high, 150 m/s:", "turn, 25° of bank"],
            Anchor::Left,
        ),
        (
            gate,
            v(3.0, 1.0),
            ["16 km out, 1,119 m high:", "on the slope, gear down"],
            Anchor::Left,
        ),
        (
            v(0.0, 0.0),
            v(2.4, -0.6),
            ["threshold: 110 m/s,", "raise the nose"],
            Anchor::Left,
        ),
    ] {
        c.dot(at, Color::Orbit);
        for (text, row) in lines.iter().zip([0.0, 1.0]) {
            c.note(
                at + offset - v(0.0, row * 1.95),
                text,
                anchor,
                Color::Neutral,
            );
        }
    }
    c.dimension(v(-32.0, -37.5), v(-22.0, -37.5), "10 km", Color::Neutral);
    c.arrow(v(-30.0, 10.0), v(-30.0, 18.0), Color::Neutral);
    c.note(v(-30.0, 19.8), "north", Anchor::Center, Color::Neutral);
    c
}

/// The way down in its true proportions: how flat it is.
pub fn geometry() -> Canvas {
    let mut c = Canvas::new(v(-10.6, -7.7), v(21.2, 15.2), 26.5);
    let plan = Plan::new(TARGET);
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
    let flown = fall(ORBIT, TARGET)[2];
    c.curve(
        steps(0.0, flown, 90).map(|t| show(t, shape.radius(PI + t) - ground)),
        Color::Orbit,
    );
    let entry = &plan.entry;
    let angle = |m: &Moment| flown + m.position.x.atan2(m.position.y);
    c.curve(
        entry
            .moments
            .iter()
            .step_by(20)
            .map(|m| show(angle(m), m.altitude())),
        Color::Motion,
    );
    let at = show(0.0, ORBIT);
    c.dot(at, Color::Orbit);
    c.label(at + v(-0.4, 0.7), "burn", Anchor::Right, Color::Orbit);
    c.note(
        at + v(-0.4, 0.1),
        &format!("{:.0} m/s backward", plan.burn),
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
        &format!("after {:.0} minutes", plan.fall[0] / 60.0),
        Anchor::Left,
        Color::Neutral,
    );
    let end = plan.end();
    let at = show(angle(end), 0.0);
    c.dot(at, Color::Frame);
    c.label(at + v(-0.35, 0.55), "runway", Anchor::Right, Color::Paper);
    c.note(
        at + v(-0.35, 0.0),
        &format!("after {:.0} minutes", plan.seconds() / 60.0 + 4.0),
        Anchor::Right,
        Color::Paper,
    );
    c
}

pub fn events() -> Canvas {
    let plan = Plan::new(TARGET);
    let burn = format!(
        "{:.0} m/s, {:.1} s",
        plan.burn,
        glider::burn(MASS, plan.burn)
    );
    timeline(&[
        (
            "− 60 min",
            &["undock from Mir,", "close the nose cone"],
            Kind::Contact,
        ),
        ("0:00", &["backward:", &burn], Kind::Burn),
        ("5 min", &["nose forward,", "level, 40° up"], Kind::Coast),
        ("28 min", &["120 km high,", "6,600 km to go"], Kind::Coast),
        ("33 min", &["83 km: begin", "to bank"], Kind::Coast),
        (
            "45 min",
            &["41 km: greatest load,", "350 km to go"],
            Kind::Coast,
        ),
        ("47 min", &["35 km, Mach 3:", "glide"], Kind::Coast),
        ("53 min", &["10 km: ILS and", "HSI, airbrakes"], Kind::Coast),
        ("56 min", &["on the slope,", "gear down"], Kind::Coast),
        ("58 min", &["touchdown,", "wheel brakes"], Kind::Contact),
    ])
}

#[cfg(test)]
mod tests {
    use super::super::flight::quoted;
    use super::*;

    #[test]
    fn the_plan_of_chapter_25() {
        let plan = Plan::new(TARGET);
        quoted("burn", plan.burn, 79.0, 0.5);
        quoted("its length", glider::burn(MASS, plan.burn), 3.5, 0.05);
        quoted("minutes of falling", plan.fall[0] / 60.0, 28.0, 0.5);
        quoted("kilometers of falling", plan.fall[1] / 1e3, 11_800.0, 50.0);
        quoted("kilometers in the air", plan.range() / 1e3, 6_600.0, 50.0);
        quoted("minutes to 10 km", plan.seconds() / 60.0, 53.0, 0.5);
        for (pass, burn) in [(PASS, 4_491.0), (12_880.0, 10_231.0)] {
            quoted("time of the burn", time_of_burn(&plan, pass), burn, 5.0);
        }
    }

    #[test]
    fn the_table_of_the_entry() {
        let plan = Plan::new(TARGET);
        let entry = &plan.entry;
        for (left, altitude, speed) in [
            (6_000.0, 108.0, 7.46),
            (4_000.0, 79.0, 7.43),
            (3_000.0, 71.0, 7.20),
            (2_000.0, 62.0, 6.48),
            (1_000.0, 52.0, 4.54),
            (500.0, 44.0, 2.70),
            (300.0, 39.0, 1.53),
            (200.0, 34.0, 0.93),
            (100.0, 20.0, 0.78),
        ] {
            let m = plan.with_left(left * 1e3);
            quoted("altitude", m.altitude() / 1e3, altitude, 0.6);
            quoted(
                "speed",
                m.air_velocity(entry.wind).length() / 1e3,
                speed,
                0.01,
            );
        }
    }

    #[test]
    fn banking_to_one_side_reaches_far() {
        let Entry {
            moments,
            banks,
            wind,
        } = Plan::new(TARGET).entry;
        let (mut heading, mut aside) = (0.0f64, 0.0f64);
        for (pair, bank) in moments.windows(2).zip(&banks) {
            let (now, step) = (&pair[0], pair[1].time - pair[0].time);
            let speed = now.air_velocity(wind).length();
            let lift = glider::areas(now.attack, now.mach(wind))[0]
                * now.dynamic_pressure(wind)
                / now.mass;
            heading += lift * bank.sin() / speed * step;
            aside += speed * heading.min(FRAC_PI_2).sin() * step;
        }
        assert!(aside > 1_600e3, "{aside} m to the side");
    }

    #[test]
    fn the_wings_near_the_ground() {
        let speed = |attack: f64| {
            let lift = glider::coefficients(attack.to_radians(), 0.2)[0];
            (2.0 * MASS * 9.81 / 1.225 / 90.0 / lift).sqrt()
        };
        quoted("level at 2 degrees", speed(2.0), 124.0, 1.0);
        quoted("level at 10 degrees", speed(10.0), 71.0, 1.0);
        let glide = |attack: f64| {
            let [lift, drag] = glider::areas(attack.to_radians(), 0.3);
            lift / drag
        };
        let best = steps(2.0, 14.0, 60).map(glide).fold(0.0, f64::max);
        quoted("best glide", best, 6.0, 0.3);
    }
}
