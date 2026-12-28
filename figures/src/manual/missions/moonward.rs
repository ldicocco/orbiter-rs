//! The figures of Chapter 24: to the Moon and back.

use std::f64::consts::TAU;

use orbiter_core::constants::DAY;
use orbiter_core::glam::DVec2;

use super::drawing::{Kind, Screen, digits, timeline};
use super::flight::{Shape, earth, glider, moon, moon_distance};
use super::lunar::{
    PARKING, Point, aim, closest, free_return, injection, landing, round_trip,
};
use crate::canvas::{
    Anchor, Canvas, Color, Font, Text, rectangle, ring, steps, unit, v,
};
use crate::plot::{Axis, Plot};
use crate::shapes;

/// The burn that leaves the Earth, in m/s, and the altitude above the Moon.
pub const BURN: f64 = 3_130.0;
pub const PERILUNE: f64 = 120e3;
/// The masses of the ship before that burn and before the landing, in kilograms.
pub const MASS: f64 = 19_220.0;
pub const LANDING_MASS: f64 = 17_370.0;

/// The way out, up to the point closest to the Moon, and back.
fn way() -> Vec<Point> {
    let lead = aim(PARKING, BURN, PERILUNE);
    round_trip(injection(PARKING, BURN, lead))
}

/// The end of the way out in a path that also comes back.
fn arrival(path: &[Point]) -> usize {
    let near = closest(path).time;
    path.partition_point(|p| p.time < near)
}

/// A point on the line through two, for a mark at an exact time.
fn at_time(path: &[Point], time: f64) -> &Point {
    &path[path.partition_point(|p| p.time < time).min(path.len() - 1)]
}

/// The way to the Moon with its true distances.
pub fn transfer() -> Canvas {
    // Megameters; the Moon waits on the right.
    let mut c = Canvas::new(v(-62.0, -286.0), v(500.0, 350.0), 1.12);
    let path = way();
    let end = arrival(&path);
    let turn = unit(-path[end].moon.to_angle());
    let show = |p: DVec2| turn.rotate(p) / 1e6;
    let away = moon_distance() / 1e6;
    let start = show(path[0].moon).to_angle();
    c.stroke(
        steps(start - 0.12, 0.06, 90).map(|t| unit(t) * away),
        Color::Faint,
        1.2,
        "",
    );
    c.curve(path[..=end].iter().map(|p| show(p.ship)), Color::Motion);
    for hours in [12.0, 24.0, 36.0, 48.0, 60.0, 72.0] {
        let p = at_time(&path, hours * 3600.0);
        let at = show(p.ship);
        c.dot(at, Color::Motion);
        let text = if hours == 12.0 {
            "12 h".to_owned()
        } else {
            format!("{hours:.0}")
        };
        c.note(at + v(0.0, 11.0), &text, Anchor::Center, Color::Motion);
        // Where the Moon is at the same time.
        let moon = show(p.moon);
        c.disc(moon, 1.7, Color::Ground);
    }
    shapes::planet(&mut c, v(0.0, 0.0), earth().radius / 1e6, 0.5);
    c.label(v(0.0, -17.0), "Earth", Anchor::Center, Color::Neutral);
    let moon_now = show(path[0].moon);
    c.disc(moon_now, moon().radius / 1e6 * 1.3, Color::Neutral);
    c.note(
        moon_now + v(-8.0, -2.0),
        "the Moon at the burn,",
        Anchor::Right,
        Color::Neutral,
    );
    c.note(
        moon_now + v(-8.0, -15.0),
        "129° ahead of you",
        Anchor::Right,
        Color::Neutral,
    );
    let there = show(path[end].moon);
    c.disc(there, moon().radius / 1e6 * 1.3, Color::Neutral);
    c.label(there + v(7.0, 10.0), "Moon", Anchor::Left, Color::Neutral);
    c.note(there + v(7.0, -3.0), "79 h", Anchor::Left, Color::Neutral);
    c.dimension(v(0.0, 32.0), v(away, 32.0), "384,400 km", Color::Neutral);
    c
}

/// The arrival, as the Moon sees it.
pub fn capture() -> Canvas {
    let mut c = Canvas::new(v(-6.2, -4.9), v(12.4, 9.2), 45.0);
    let path = way();
    let end = arrival(&path);
    let near = &path[end];
    // The lowest point is on the right.
    let turn = unit(-(near.ship - near.moon).to_angle());
    let show = |p: &Point| turn.rotate(p.ship - p.moon) / 1e6;
    let inside = |p: &&Point| {
        let at = show(p);
        (-6.2..6.2).contains(&at.x) && (-4.9..4.3).contains(&at.y)
    };
    let (before, after) = path.split_at(end);
    let line = |points: &[Point]| -> Vec<_> {
        points.iter().filter(inside).map(show).collect()
    };
    c.curve(line(before), Color::Motion);
    c.stroke(line(after), Color::Neutral, 1.3, "5 4");
    let radius = moon().radius / 1e6;
    c.disc(v(0.0, 0.0), radius, Color::Ground);
    let orbit = radius + PERILUNE / 1e6;
    c.curve(ring(v(0.0, 0.0), orbit), Color::Orbit);
    c.label(v(0.0, 0.0), "Moon", Anchor::Center, Color::Neutral);
    let at = v(orbit, 0.0);
    let way = show(&path[end + 1]) - show(&path[end - 1]);
    shapes::ship(&mut c, at, way.to_angle(), 24.0, Color::Motion);
    let speed = (near.velocity - near.moon_velocity()).length();
    let circle = moon().circular_speed(PERILUNE);
    c.label(at + v(0.5, 0.3), "brake here", Anchor::Left, Color::Motion);
    c.note(
        at + v(0.5, -0.1),
        &format!("from {speed:.0} to {circle:.0} m/s,"),
        Anchor::Left,
        Color::Neutral,
    );
    c.note(
        at + v(0.5, -0.45),
        "120 km high, 47 seconds",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(v(1.4, 3.6), "from the Earth", Anchor::Left, Color::Motion);
    c.note(
        v(1.4, -4.2),
        "without the burn: back to the Earth",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(
        v(-2.2, 2.0),
        "the orbit around the Moon,",
        Anchor::Right,
        Color::Orbit,
    );
    c.note(
        v(-2.2, 1.65),
        "against its rotation",
        Anchor::Right,
        Color::Orbit,
    );
    c
}

/// The figure eight, in a frame that turns with the Moon.
pub fn eight() -> Canvas {
    let mut c = Canvas::new(v(-62.0, -92.0), v(500.0, 184.0), 1.12);
    let turned = |p: &Point| unit(-p.moon.to_angle()).rotate(p.ship) / 1e6;
    let free = free_return(PARKING, PERILUNE);
    let path = round_trip(injection(PARKING, free, aim(PARKING, free, PERILUNE)));
    let end = arrival(&path);
    c.curve(path[..=end].iter().map(turned), Color::Motion);
    c.curve(path[end..].iter().map(turned), Color::Orbit);
    shapes::planet(&mut c, v(0.0, 0.0), earth().radius / 1e6, 0.5);
    let there = v(moon_distance() / 1e6, 0.0);
    c.disc(there, moon().radius / 1e6 * 1.3, Color::Neutral);
    c.label(v(-14.0, 0.0), "Earth", Anchor::Right, Color::Neutral);
    c.label(there + v(12.0, 0.0), "Moon", Anchor::Left, Color::Neutral);
    let hours = path[end].time / 3600.0;
    let days = path.last().expect("the path has points").time / DAY;
    let mark = |time: f64| turned(at_time(&path, time));
    c.note(
        mark(30.0 * 3600.0)
            + v(
                0.0,
                if mark(30.0 * 3600.0).y > 0.0 {
                    13.0
                } else {
                    -13.0
                },
            ),
        &format!("out: {hours:.0} hours, after {free:.0} m/s"),
        Anchor::Center,
        Color::Motion,
    );
    let back = mark((days - 1.25) * DAY);
    c.note(
        back + v(0.0, if back.y > 0.0 { 13.0 } else { -13.0 }),
        &format!("back without a burn, in the air after {days:.1} days"),
        Anchor::Center,
        Color::Orbit,
    );
    c
}

/// Transfer, ten minutes before the burn.
pub fn transfer_mfd() -> Canvas {
    const LEFT: f64 = 600.0;
    let (mut c, screen) = Screen::alone(
        Anchor::Left,
        "Transfer",
        [
            &["REF", "SRC", "TGT", "NT", "HTO", "NUM"],
            &["UPD", "STP", "EJ-", "EJ+", "DV-", "DV+"],
        ],
    );
    let green = Color::Phosphor;
    let r = earth().radius + PARKING;
    let mu = earth().mu();
    let start = injection(PARKING, BURN, 0.0);
    let shape = Shape::of(mu, start.ship, start.velocity);
    // Where the ellipse crosses the Moon's orbit, and when.
    let away = moon_distance();
    let anomaly = ((shape.a * (1.0 - shape.e * shape.e) / away - 1.0) / shape.e).acos();
    let eccentric = 2.0
        * (((1.0 - shape.e) / (1.0 + shape.e)).sqrt() * (anomaly / 2.0).tan()).atan();
    let time = (eccentric - shape.e * eccentric.sin()) / TAU * shape.period(mu);
    let month = TAU * (away.powi(3) / (mu + moon().mu())).sqrt();
    // The place of the burn among the stars is an example.
    let eject = 11f64.to_radians();
    let ship = eject - LEFT / earth().circular_period(PARKING) * TAU;
    let meet = eject + anomaly;
    let moon_now = meet - (time + LEFT) / month * TAU;
    let angle = |name: &str, value: f64| {
        format!("{name} {:6.2}°", value.rem_euclid(TAU).to_degrees())
    };
    screen.text(&mut c, [9.5, 0.0], "[Ref: Earth]", Color::Paper);
    screen.lines(
        &mut c,
        [0.0, 1.5],
        &["Src [self]".to_owned(), angle("TrL", ship)],
        green,
    );
    screen.lines(
        &mut c,
        [0.0, 5.5],
        &[
            "HTO".to_owned(),
            format!("SMa{}", digits(shape.a, 4)),
            angle("TLe", eject),
            format!("DTe{}", digits(LEFT, 4)),
            format!("Dv {}", digits(BURN, 4)),
            angle("TLi", meet),
            format!("DTi{}", digits(time + LEFT, 4)),
        ],
        green,
    );
    screen.lines(
        &mut c,
        [27.0, 1.5],
        &[
            "Tgt Moon".to_owned(),
            angle("TrL", moon_now),
            angle("TLi", meet),
        ],
        Color::Amber,
    );
    screen.text(&mut c, [0.0, 18.3], "RInc   0.42°", green);
    let scale = 92.0 / shape.apoapsis();
    let place = |p: DVec2| screen.middle(v(24.0, -22.0) + p * scale);
    let ray = |c: &mut Canvas, angle: f64, r: f64, color: Color, dashes: &str| {
        c.stroke(
            [place(DVec2::ZERO), place(unit(angle) * r)],
            color,
            1.2,
            dashes,
        );
    };
    c.stroke(
        ring(place(DVec2::ZERO), away * scale),
        Color::Amber,
        1.3,
        "",
    );
    c.stroke(
        ring(place(DVec2::ZERO), (r * scale).max(2.5)),
        green,
        1.2,
        "",
    );
    let half = steps(0.0, TAU, 160).map(|t| place(unit(eject + t) * shape.radius(t)));
    c.stroke(half, green, 1.2, "4 3");
    ray(&mut c, moon_now, away, Color::Amber, "");
    ray(&mut c, meet, away, green, "4 3");
    ray(&mut c, ship, r * 2.5, green, "");
    let mut remark = |line: f64, y: f64, lines: &[&str]| {
        screen.remark(&mut c, [-0.3, line], y, lines);
    };
    remark(7.5, 232.0, &["place of the burn", "(EJ− and EJ+)"]);
    remark(8.5, 186.0, &["time until the burn"]);
    remark(9.5, 154.0, &["size of the burn", "(DV− and DV+)"]);
    remark(
        10.5,
        104.0,
        &["bring this to the same", "value as the Moon's TLi"],
    );
    remark(18.3, 46.0, &["below 1°, or align the", "planes first"]);
    c
}

/// The last eighty kilometers, down to the pad.
pub fn touchdown() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("distance to the base (km)", [0.0, 80.0], 10.0),
        Axis::linear("height above the base (km)", [0.0, 20.0], 5.0),
        v(560.0, 300.0),
    );
    let low = Shape::between(moon().radius + 15e3, moon().radius + PERILUNE);
    let speed = low.speed(moon().mu(), moon().radius + 15e3);
    let path = landing(15e3, speed, LANDING_MASS);
    p.curve(
        path.iter().map(|d| (d.distance / 1e3, d.altitude / 1e3)),
        Color::Orbit,
    );
    p.dashed(
        path.iter().map(|d| (d.distance / 1e3, d.speed / 1e2)),
        Color::Motion,
    );
    let marks = [
        (0.0, "full thrust", v(-4.0, -13.0), Anchor::Right),
        (30.0, "30 s", v(0.0, 13.0), Anchor::Center),
        (60.0, "60 s", v(0.0, 13.0), Anchor::Center),
        (
            85.0,
            "85 s: engines off, nose level",
            v(14.0, -14.0),
            Anchor::Left,
        ),
        (
            160.0,
            "160 s: straight down with 85 m/s",
            v(108.0, 0.0),
            Anchor::Left,
        ),
        (240.0, "touchdown after 276 s", v(46.0, 6.0), Anchor::Left),
    ];
    for (time, text, offset, anchor) in marks {
        let d = path[(time / 0.1) as usize];
        let at = [d.distance / 1e3, d.altitude / 1e3];
        p.dot(at[0], at[1], Color::Orbit);
        if offset.x > 40.0 {
            // A thin line leads to a label that is far away.
            let (from, to) = (p.at(at[0], at[1]), offset - v(5.0, 0.0));
            p.canvas().stroke([from, from + to], Color::Faint, 0.8, "");
        }
        p.label(at, offset, text, (anchor, Color::Orbit));
    }
    p.label(
        [36.0, 11.2],
        v(16.0, -16.0),
        "speed over the ground, in units of 100 m/s",
        (Anchor::Left, Color::Motion),
    );
    p.finish()
}

/// Every burn of the round trip: name, change of speed in m/s, fuel in kilograms.
pub fn budget() -> Vec<(&'static str, f64, f64)> {
    let mut mass = glider::FULL;
    [
        ("climb to orbit", 10_160.0),
        ("circle", 100.0),
        ("to the Moon", BURN),
        ("corrections", 50.0),
        ("into orbit there", 863.0),
        ("landing", 24.0 + 2_092.0),
        ("start from the Moon", 1_850.0),
        ("homeward", 870.0),
        ("into orbit here", BURN),
        ("out of orbit", 94.0),
    ]
    .into_iter()
    .map(|(name, change)| {
        let fuel = glider::fuel(mass, change);
        mass -= fuel;
        (name, change, fuel)
    })
    .collect()
}

/// The fuel of the round trip, burn by burn.
pub fn fuel() -> Canvas {
    const ROW: f64 = 21.0;
    const LEFT: f64 = 140.0;
    /// Points per kilogram.
    const SCALE: f64 = 0.0306;
    let burns = budget();
    let height = ROW * (burns.len() + 1) as f64 + 44.0;
    let mut c = Canvas::points(560.0, height);
    let numbers = |anchor: Anchor, color: Color| Text {
        anchor,
        color,
        font: Font::Sans,
        size: 11.0,
        ..Text::default()
    };
    for (tons, x) in
        [0.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0].map(|t| (t, LEFT + t * 1e3 * SCALE))
    {
        c.stroke([v(x, 28.0), v(x, height - 6.0)], Color::Faint, 0.6, "");
        let text = if tons == 0.0 {
            "0 t".to_owned()
        } else {
            format!("{tons:.0}")
        };
        c.text(v(x, 16.0), &text, numbers(Anchor::Center, Color::Neutral));
    }
    let mut used = 0.0;
    for ((name, _, fuel), row) in burns.iter().zip((0..).map(f64::from)) {
        let y = height - 18.0 - row * ROW;
        c.text(
            v(LEFT - 8.0, y),
            name,
            numbers(Anchor::Right, Color::Neutral),
        );
        let (from, to) = (LEFT + used * SCALE, LEFT + (used + fuel) * SCALE);
        c.fill(
            rectangle(v(from, y - 7.0), v(to, y + 7.0)),
            Color::Motion,
            1.0,
        );
        let text = format!("{fuel:.0} kg");
        let (at, anchor) = if used > 9_000.0 {
            (from - 6.0, Anchor::Right)
        } else {
            (to + 6.0, Anchor::Left)
        };
        c.text(v(at, y), &text, numbers(anchor, Color::Neutral));
        used += fuel;
    }
    let y = height - 18.0 - burns.len() as f64 * ROW;
    let (from, to) = (LEFT + used * SCALE, LEFT + glider::MAIN_TANK * SCALE);
    c.text(
        v(LEFT - 8.0, y),
        "left over",
        numbers(Anchor::Right, Color::Frame),
    );
    c.fill(
        rectangle(v(from, y - 7.0), v(to, y + 7.0)),
        Color::Frame,
        1.0,
    );
    let left = format!("{:.0} kg", glider::MAIN_TANK - used);
    c.text(
        v(from - 6.0, y),
        &left,
        numbers(Anchor::Right, Color::Frame),
    );
    c
}

pub fn events() -> Canvas {
    let to_moon = glider::burn(MASS, BURN);
    let first = format!("3,130 m/s, {to_moon:.0} s");
    timeline(&[
        ("0:00", &["leave the Earth:", &first], Kind::Burn),
        (
            "1 day",
            &["200,000 km away:", "correct the path"],
            Kind::Burn,
        ),
        (
            "66 h",
            &["the Moon's pull", "takes over: aim again"],
            Kind::Burn,
        ),
        ("79 h", &["brake at 120 km:", "863 m/s, 47 s"], Kind::Burn),
        (
            "+ 1 orbit",
            &["plane over the base,", "then 24 m/s down"],
            Kind::Burn,
        ),
        ("+ 57 min", &["brake 79 km before", "the base"], Kind::Burn),
        ("+ 5 min", &["touchdown on", "the pad"], Kind::Contact),
        ("departure", &["1,850 m/s back", "to 120 km"], Kind::Burn),
        ("+ 1 orbit", &["homeward:", "870 m/s, 42 s"], Kind::Burn),
        (
            "3 days later",
            &["back at the Earth", "with 11 km/s"],
            Kind::Coast,
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::super::flight::quoted;
    use super::super::lunar::coast;
    use super::*;

    #[test]
    fn the_fuel_of_the_round_trip() {
        let burns = budget();
        let used: f64 = burns.iter().map(|(.., fuel)| fuel).sum();
        quoted("left over", glider::MAIN_TANK - used, 2_262.0, 2.0);
        let of = |name: &str| {
            burns
                .iter()
                .find(|burn| burn.0 == name)
                .expect("the burn is in the list")
                .2
        };
        quoted("to the Moon", of("to the Moon"), 1_447.0, 1.0);
        quoted("landing", of("landing"), 895.0, 1.0);
        assert!(
            of("climb to orbit") > used / 2.0,
            "the climb needs the greater part"
        );
        // The landing in the budget is the computed one and the burn out of the orbit.
        let path = landing(15e3, 1_697.0, LANDING_MASS);
        let burned = LANDING_MASS - path.last().expect("the landing has moments").mass;
        quoted(
            "landing, flown",
            glider::delta_v(LANDING_MASS, burned),
            2_092.0,
            3.0,
        );
    }

    #[test]
    fn the_table_of_distances() {
        let path = way();
        for (hours, from_earth, from_moon) in [
            (12.0, 133.0, 267.0),
            (24.0, 205.0, 210.0),
            (48.0, 303.0, 119.0),
            (66.0, 355.0, 54.0),
        ] {
            let p = at_time(&path, hours * 3_600.0);
            quoted("from the Earth", p.ship.length() / 1e6, from_earth, 0.6);
            quoted(
                "from the Moon",
                (p.ship - p.moon).length() / 1e6,
                from_moon,
                0.6,
            );
        }
    }

    #[test]
    fn a_small_mistake_at_the_burn_is_a_large_one_at_the_moon() {
        let lead = aim(PARKING, BURN, PERILUNE);
        let miss = |change: f64| {
            let start = injection(PARKING, BURN + change, lead);
            let path = coast(start, 6.0, |p| {
                p.time > DAY
                    && (p.ship - p.moon).dot(p.velocity - p.moon_velocity()) > 0.0
            });
            path.last().expect("the path has points").above_moon() / 1e3
                - PERILUNE / 1e3
        };
        for change in [-1.0, 1.0] {
            quoted("kilometers per m/s", miss(change) * change, 930.0, 100.0);
        }
    }
}
