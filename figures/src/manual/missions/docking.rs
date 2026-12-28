//! The figures of Chapter 23: from the orbit of Chapter 21 to the hatch of the station.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use orbiter_core::glam::{DVec2, DVec3};

use super::climb::TARGET;
use super::drawing::{Kind, Screen, digits, timeline};
use super::flight::{Shape, earth, glider};
use super::meeting::{STATION, relative_path};
use crate::canvas::{
    Anchor, Canvas, Color, Font, Text, rectangle, ring, steps, unit, v,
};
use crate::orbit::Ellipse;
use crate::plot::{Axis, Plot};
use crate::shapes;

/// By how much of a turn the station is ahead when the ship arrives in its orbit.
pub const LEAD: f64 = 80.5 / 360.0;
/// The mass of the ship after the climb, in kilograms.
pub const MASS: f64 = 19_224.0;
/// The number of loops that the chapter chooses.
pub const LOOPS: u32 = 3;

/// A way to the station: the ship makes `loops` on an ellipse that touches the circle,
/// while the station makes as many and `extra` of a turn.
pub struct Chase {
    pub loops: u32,
    pub shape: Shape,
    /// The change of speed at the beginning, and again at the end, in m/s.
    pub burn: f64,
    /// In seconds.
    pub wait: f64,
}

pub fn chase(loops: u32, extra: f64) -> Chase {
    let mu = earth().mu();
    let wait = STATION.shape().period(mu) * (f64::from(loops) + extra);
    let period = wait / f64::from(loops);
    let a = (mu * (period / TAU).powi(2)).cbrt();
    let shape = Shape {
        a,
        e: (TARGET / a - 1.0).abs(),
    };
    Chase {
        loops,
        shape,
        burn: shape.speed(mu, TARGET) - (mu / TARGET).sqrt(),
        wait,
    }
}

/// The ellipse of the chosen way, and where both are when it begins.
pub fn phasing() -> Canvas {
    let mut c = Canvas::new(v(-13.2, -7.9), v(23.4, 15.8), 24.0);
    let chase = chase(LOOPS, 1.0 - LEAD);
    let unit_length = 1e6;
    shapes::planet(&mut c, v(0.0, 0.0), earth().radius / unit_length, 0.9);
    c.curve(ring(v(0.0, 0.0), TARGET / unit_length), Color::Frame);
    let path =
        steps(0.0, TAU, 180).map(|t| unit(t) * chase.shape.radius(t) / unit_length);
    c.curve(path, Color::Orbit);
    let ship = v(TARGET / unit_length, 0.0);
    shapes::ship(&mut c, ship, FRAC_PI_2, 24.0, Color::Motion);
    c.arrow(ship + v(0.0, 0.6), ship + v(0.0, 2.4), Color::Motion);
    c.label(ship + v(0.6, 0.3), "you", Anchor::Left, Color::Motion);
    c.note(
        ship + v(0.6, -0.35),
        &format!("+{:.0} m/s", chase.burn),
        Anchor::Left,
        Color::Motion,
    );
    let station = unit(LEAD * TAU) * TARGET / unit_length;
    c.fill(
        rectangle(station - v(0.3, 0.3), station + v(0.3, 0.3)),
        Color::Frame,
        1.0,
    );
    c.label(
        station + v(0.4, 0.95),
        "the station",
        Anchor::Left,
        Color::Frame,
    );
    c.turn(v(0.0, 0.0), 4.2, [0.0, LEAD * TAU], Color::Paper);
    c.label(unit(0.7) * 2.8, "80.5° ahead", Anchor::Center, Color::Paper);
    let far = v(-chase.shape.apoapsis() / unit_length, 0.0);
    c.dot(far, Color::Orbit);
    let high = (chase.shape.apoapsis() - earth().radius) / 1e3;
    c.note(
        far + v(-0.3, 0.9),
        &format!("{high:.0} km"),
        Anchor::Right,
        Color::Orbit,
    );
    c.note(far + v(-0.3, 0.3), "high", Anchor::Right, Color::Orbit);
    c.note(
        v(-7.9, -6.6),
        &format!(
            "one loop: {:.0} min",
            chase.shape.period(earth().mu()) / 60.0
        ),
        Anchor::Center,
        Color::Orbit,
    );
    c.note(
        v(5.6, -6.9),
        "one turn: 92 min",
        Anchor::Center,
        Color::Frame,
    );
    c
}

/// What each number of loops costs.
pub fn waiting() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("time until the meeting (hours)", [0.0, 24.0], 2.0),
        Axis::linear("first burn (m/s)", [0.0, 1200.0], 200.0),
        v(560.0, 300.0),
    );
    let ways = (1..=14).map(|loops| chase(loops, 1.0 - LEAD));
    let places: Vec<_> = ways
        .map(|way| (way.wait / 3600.0, way.burn, way.loops))
        .collect();
    p.dashed(places.iter().map(|&(x, y, _)| (x, y)), Color::Orbit);
    for &(x, y, loops) in &places {
        let color = if loops == LOOPS {
            Color::Motion
        } else {
            Color::Orbit
        };
        p.dot(x, y, color);
        if loops <= 5 {
            let text = match loops {
                1 => "1 loop",
                2 => "2",
                3 => "3 loops: this chapter",
                4 => "4",
                _ => "5",
            };
            p.label([x, y], v(9.0, 4.0), text, (Anchor::Left, color));
        }
    }
    let lower = (11..=14).map(|loops| chase(loops, -LEAD));
    for way in lower {
        p.dot(way.wait / 3600.0, way.burn.abs(), Color::Frame);
    }
    p.label(
        [16.0, 45.0],
        v(0.0, 0.0),
        "the low way, just above the air",
        (Anchor::Right, Color::Frame),
    );
    p.finish()
}

/// Sync Orbit, five minutes after the first burn.
pub fn sync() -> Canvas {
    const AFTER: f64 = 300.0;
    let (mut c, screen) = Screen::alone(
        Anchor::Right,
        "Sync Orbit: ISS",
        [&["TGT", "MOD", "LEN", "R-", "R+"], &[]],
    );
    let mu = earth().mu();
    let chase = chase(LOOPS, 1.0 - LEAD);
    let [mine, theirs] = [chase.shape.period(mu), STATION.shape().period(mu)];
    let ellipse = Ellipse {
        a: chase.shape.a,
        e: chase.shape.e,
    };
    let ship = |time: f64| ellipse.at_mean(TAU * time / mine);
    let station = |time: f64| unit(TAU * (LEAD + time / theirs)) * TARGET;
    let speed = |p: &dyn Fn(f64) -> DVec2| p(AFTER + 0.5) - p(AFTER - 0.5);
    let (here, there) = (ship(AFTER), station(AFTER));
    let ahead = here.angle_to(there).to_degrees();
    let green = Color::Phosphor;
    screen.lines(
        &mut c,
        [0.0, 1.5],
        &[
            "Ref: Sh periapsis".to_owned(),
            "RAnm   0.00°".to_owned(),
            format!("DLng {ahead:6.2}°"),
            format!("Dist{}", digits(here.distance(there), 4)),
            format!(
                "RVel{}",
                digits((speed(&ship) - speed(&station)).length(), 4)
            ),
            "DTmin 0.30".to_owned(),
        ],
        green,
    );
    screen.text(&mut c, [0.0, 18.0], "RInc   0.31°", green);
    // The two columns of times to the reference axis.
    screen.text(&mut c, [22.5, 1.5], "Ob Sh-ToR Tg-ToR", green);
    let last = LOOPS - 1;
    for i in 0..5 {
        let line = 2.5 + f64::from(i);
        let to_axis =
            |period: f64, first: f64| digits(first + period * f64::from(i), 4);
        let mark = |hit: u32| if i == hit { Color::Amber } else { green };
        screen.text(&mut c, [22.5, line], &format!("{i:2}"), green);
        screen.text(
            &mut c,
            [25.0, line],
            &to_axis(mine, mine - AFTER),
            mark(last),
        );
        let first = theirs * (1.0 - LEAD) - AFTER;
        screen.text(
            &mut c,
            [32.0, line],
            &to_axis(theirs, first),
            mark(last + 1),
        );
    }
    let scale = 84.0 / chase.shape.apoapsis();
    let center = v(14.0, -34.0);
    let at = |p: DVec2| screen.middle(center + p * scale);
    let ellipse = steps(0.0, TAU, 160).map(|t| at(unit(t) * chase.shape.radius(t)));
    c.stroke(ellipse, green, 1.3, "");
    c.stroke(ring(at(DVec2::ZERO), TARGET * scale), Color::Amber, 1.3, "");
    c.stroke([at(DVec2::ZERO), at(here)], green, 1.3, "");
    c.stroke([at(DVec2::ZERO), at(there)], Color::Amber, 1.3, "");
    let axis = at(DVec2::X * TARGET * 1.25);
    c.stroke([at(DVec2::ZERO), axis], Color::Paper, 1.0, "3 3");
    let mut remark = |at: [f64; 2], y: f64, lines: &[&str]| {
        screen.remark(&mut c, at, y, lines);
    };
    remark(
        [39.0, 5.5],
        248.0,
        &["these two times agree:", "both arrive after 20,470 s"],
    );
    remark(
        [35.5, 11.4],
        180.0,
        &["the place of the meeting:", "where you made the burn"],
    );
    remark([12.6, 18.0], 72.0, &["below 1°, or this", "turns red"]);
    c
}

/// The last ten minutes as the station sees them, without braking.
pub fn arrival() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("behind the station (km)", [-200.0, 20.0], 20.0),
        Axis::linear("above it (km)", [-20.0, 100.0], 20.0),
        v(560.0, 300.0),
    );
    let speed = chase(LOOPS, 1.0 - LEAD).burn;
    // The path after the lowest point is the mirror image of the path before it.
    let path = relative_path(TARGET, DVec2::ZERO, v(speed, 0.0), 600.0);
    p.curve(path.iter().map(|r| (-r.x, r.y)), Color::Orbit);
    for (minute, r) in path.iter().step_by(12).enumerate().skip(1).take(6) {
        p.dot(-r.x, r.y, Color::Orbit);
        if minute % 2 == 0 {
            p.label(
                [-r.x, r.y],
                v(8.0, 6.0),
                &format!("{minute} min"),
                (Anchor::Left, Color::Orbit),
            );
        }
    }
    p.dot(0.0, 0.0, Color::Frame);
    p.label(
        [0.0, 0.0],
        v(4.0, -13.0),
        "ISS",
        (Anchor::Center, Color::Frame),
    );
    p.label(
        [-195.0, 0.0],
        v(0.0, -13.0),
        &format!("it arrives with {speed:.0} m/s: brake before you are there"),
        (Anchor::Left, Color::Motion),
    );
    p.finish()
}

/// The steps in which the chapter closes in: to this distance (m) with this speed (m/s).
const STAIRS: [(f64, f64); 6] = [
    (3_000.0, 40.0),
    (500.0, 10.0),
    (100.0, 2.0),
    (20.0, 0.5),
    (5.0, 0.2),
    (1.0, 0.1),
];

/// How fast to be at each distance.
pub fn closing() -> Canvas {
    let mut p = Plot::sized(
        Axis::log("distance to the dock (m)", [0, 4]),
        Axis::log("closing speed (m/s)", [-2, 3]),
        v(560.0, 330.0),
    );
    // The jets that push backward, and the retro engines.
    let mass = MASS - 253.0;
    let limit = |force: f64| move |d: f64| (2.0 * force / mass * d).sqrt();
    p.function(limit(2.0 * 2.5e3), Color::Frame);
    p.function(limit(2.0 * 3.4e4), Color::Neutral);
    let mut stairs = vec![(10_000.0, STAIRS[0].1)];
    for pair in STAIRS.windows(2) {
        stairs.extend([(pair[0].0, pair[0].1), (pair[0].0, pair[1].1)]);
    }
    stairs.push(STAIRS[5]);
    p.curve(stairs, Color::Motion);
    p.label(
        [25.0, 0.5],
        v(0.0, -14.0),
        "the steps of this chapter",
        (Anchor::Left, Color::Motion),
    );
    for (x, force, text, color) in [
        (
            12.0,
            6.8e4,
            "the retro engines can just stop you",
            Color::Neutral,
        ),
        (12.0, 5e3, "the thrusters can just stop you", Color::Frame),
    ] {
        // Along the line.
        let [from, to] = [x, x * 10.0].map(|d| p.at(d, limit(force)(d)));
        let along = (to - from).normalize();
        let style = Text {
            color,
            size: 11.5,
            turn: along.to_angle(),
            ..Text::default()
        };
        p.canvas().text(from + along.perp() * 9.0, text, style);
    }
    p.dot(1.0, 0.11, Color::Orbit);
    p.label(
        [1.0, 0.11],
        v(12.0, -14.0),
        "0.11 m/s: a docking recorded in the original",
        (Anchor::Left, Color::Orbit),
    );
    p.finish()
}

/// The view ahead with the docking HUD, 620 meters before the hatch.
pub fn view() -> Canvas {
    const WIDTH: f64 = 560.0;
    const HEIGHT: f64 = 330.0;
    /// Points per unit of the tangent: a field of view of 30 degrees.
    const FOCUS: f64 = HEIGHT / 2.0 / 0.267_949;
    let mut c = Canvas::points(WIDTH, HEIGHT).with_background(Color::Glass);
    let show =
        |p: DVec3| v(WIDTH / 2.0 + 40.0, HEIGHT / 2.0) + v(p.x, p.y) / p.z * FOCUS;
    // The axis of the dock is parallel to the line of sight, to the left and below.
    let dock = DVec3::new(-30.0, -14.0, 620.0);
    // The station: a truss with eight wings, modules, and the dock at their near end.
    let part = |c: &mut Canvas, x: [f64; 2], y: [f64; 2], color: Color| {
        let corner = |i: usize| show(dock + DVec3::new(x[i], y[i], 25.0));
        c.fill(rectangle(corner(0), corner(1)), color, 1.0);
    };
    part(&mut c, [-52.0, 52.0], [8.0, 11.0], Color::Ground);
    for x in [-52.0, -38.0, 27.0, 41.0] {
        for y in [[13.0, 44.0], [-25.0, 6.0]] {
            part(&mut c, [x, x + 11.0], y, Color::Neutral);
        }
    }
    part(&mut c, [-3.5, 3.5], [-6.0, 7.0], Color::Faint);
    part(&mut c, [-14.0, 14.0], [-2.5, 2.5], Color::Faint);
    c.disc(show(dock), 2.4, Color::Glass);
    let green = Color::Phosphor;
    for gate in 1..=10 {
        let center = dock - DVec3::Z * 50.0 * f64::from(gate);
        let corners = [
            (-7.0, 5.0),
            (7.0, 5.0),
            (7.0, -5.0),
            (-7.0, -5.0),
            (-7.0, 5.0),
        ]
        .map(|(x, y)| show(center + DVec3::new(x, y, 0.0)));
        c.stroke(corners, green, 1.3, "");
        // The second line marks the upper side.
        let bar = [-7.0, 7.0].map(|x| show(center + DVec3::new(x, 4.0, 0.0)));
        c.stroke(bar, green, 1.3, "");
    }
    let mut write = |at: DVec2, text: &str, anchor: Anchor| {
        let style = Text {
            anchor,
            color: green,
            font: Font::Mono,
            size: 11.0,
            ..Text::default()
        };
        c.text(at, text, style);
    };
    let middle = v(WIDTH / 2.0, HEIGHT - 14.0);
    write(middle, "DOCK IDS D-01 ISS", Anchor::Center);
    write(middle - v(0.0, 15.0), "NAV2 137.40MHz", Anchor::Center);
    let target = show(dock + DVec3::Z * 25.0);
    let speed = show(DVec3::new(-22.0, -9.0, 620.0)) + v(88.0, 34.0);
    write(target + v(66.0, -26.0), "D[ISS] 645.7", Anchor::Left);
    write(speed + v(16.0, 0.0), "V[ISS] 2.05", Anchor::Left);
    c.stroke(
        rectangle(target - v(60.0, 38.0), target + v(60.0, 38.0))
            .into_iter()
            .cycle()
            .take(5),
        green,
        1.0,
        "10 6",
    );
    c.stroke(ring(speed, 7.0), green, 1.4, "");
    for i in 0..4 {
        let ray = unit(f64::from(i) * FRAC_PI_2);
        c.stroke([speed + ray * 3.0, speed + ray * 12.0], green, 1.4, "");
    }
    c
}

/// Docking, sixty meters before the hatch.
pub fn instrument() -> Canvas {
    /// The radius of the outer ring, in points.
    const RING: f64 = 68.0;
    let (mut c, screen) = Screen::alone(
        Anchor::Right,
        "APPR/DOCK",
        [&["DCK", "NAV", "VIS", "TGT", "SCL", "HUD"], &[]],
    );
    let (green, white) = (Color::Phosphor, Color::Paper);
    let (distance, closing) = (60.0f64, 0.5f64);
    let (offset, drift) = (v(0.85, 0.42), v(-0.05, -0.03));
    let [yaw, pitch, bank] = [2.4f64, 3.1, 1.8];
    screen.alert(&mut c, [13.0, 0.0], " IDS ");
    screen.text(&mut c, [24.5, 0.0], "NAV2 137.40MHz", green);
    screen.text(&mut c, [0.0, 1.1], "IDS D-01 ISS", green);
    screen.lines(
        &mut c,
        [0.0, 2.3],
        &["hD   0.85  vD   0.42", "hV   0.050 vV   0.030"],
        green,
    );
    let angles = format!("Y  {yaw:.1}     P  {pitch:.1}     B  {bank:.1}");
    screen.text(&mut c, [0.0, 18.4], &angles, green);
    let center = screen.middle(v(-46.0, -20.0));
    for i in 1..=4 {
        c.stroke(
            ring(center, RING * f64::from(i) / 4.0),
            Color::Neutral,
            1.0,
            "",
        );
    }
    for ray in [v(RING, 0.0), v(0.0, RING)] {
        c.stroke([center - ray, center + ray], Color::Neutral, 1.0, "");
    }
    // Lengths on the scope are logarithms.
    let scope = |value: DVec2, first: f64| {
        value.normalize()
            * ((value.length().log10() + first) / 4.0).clamp(0.0, 1.0)
            * RING
    };
    let cone = ((0.0875 * distance + 0.3).log10() + 1.0) / 4.0 * RING;
    c.stroke(ring(center, cone), green, 1.4, "");
    let cross = center + scope(offset, 1.0);
    for arm in [v(RING / 2.0, 0.0), v(0.0, RING / 2.0)] {
        c.stroke([cross - arm, cross + arm], green, 1.6, "");
    }
    c.arrow(center, center + scope(drift, 2.0), Color::Amber);
    let tilt = center - v(yaw, pitch) / 20.0 * RING;
    for arm in [unit(PI / 4.0), unit(-PI / 4.0)] {
        let arm = arm * RING / 2.83 * 1.41;
        c.stroke([tilt - arm, tilt + arm], white, 1.6, "");
    }
    let up = unit(FRAC_PI_2 + bank.to_radians());
    let tip = center + up * RING;
    c.fill(
        [
            tip,
            tip - up * 12.0 + up.perp() * 5.0,
            tip - up * 12.0 - up.perp() * 5.0,
        ],
        white,
        1.0,
    );
    for (x, name, value, share) in [
        (
            62.0,
            "DST",
            format!("{distance:.2}"),
            (distance.log10() + 1.0) / 4.0,
        ),
        (
            102.0,
            "CVEL",
            format!("{closing:.2}"),
            (closing.log10() + 2.0) / 4.0,
        ),
    ] {
        let low = screen.middle(v(x, -92.0));
        let size = v(12.0, 144.0);
        let color = if name == "DST" { green } else { Color::Amber };
        c.fill(rectangle(low, low + size * v(1.0, share)), color, 0.75);
        c.stroke(
            rectangle(low, low + size).into_iter().cycle().take(5),
            white,
            1.0,
            "",
        );
        for i in 0..=4 {
            let y = low.y + size.y * f64::from(i) / 4.0;
            c.stroke([v(low.x - 3.0, y), v(low.x + size.x, y)], white, 0.8, "");
            let power = if name == "DST" { i - 1 } else { i - 2 };
            instruments_note(&mut c, v(low.x - 5.0, y), &power.to_string());
        }
        for (text, y) in [(name, 178.0), (value.as_str(), 164.0)] {
            let style = Text {
                color: green,
                font: Font::Mono,
                size: 10.5,
                ..Text::default()
            };
            c.text(low + v(4.0, y), text, style);
        }
    }
    let mut point = |from: DVec2, y: f64, lines: &[&str]| {
        screen.point(&mut c, from, y, lines);
    };
    point(
        cross + v(RING / 2.0, 0.0),
        216.0,
        &["green cross: the dock's axis,", "0.95 m to the upper right"],
    );
    point(
        tilt + v(15.0, -15.0),
        92.0,
        &["white ×: where the nose", "should point"],
    );
    let speed = screen.middle(v(108.0, -92.0 + 144.0 * 0.42));
    point(speed, 154.0, &["closing with 0.50 m/s"]);
    c
}

/// A small number at the scale of a bar.
fn instruments_note(c: &mut Canvas, at: DVec2, text: &str) {
    let style = Text {
        anchor: Anchor::Right,
        color: Color::Paper,
        font: Font::Mono,
        size: 8.5,
        ..Text::default()
    };
    c.text(at, text, style);
}

pub fn events() -> Canvas {
    let chase = chase(LOOPS, 1.0 - LEAD);
    let (minutes, burn) = (chase.wait / 60.0, glider::burn(MASS, chase.burn));
    let first = format!("+{:.0} m/s, {burn:.0} s", chase.burn);
    let brake = format!("−{:.0} m/s, {burn:.0} s", chase.burn);
    let meeting = format!(
        "{:.0} h {:.0} min",
        (minutes / 60.0).floor(),
        minutes % 60.0
    );
    timeline(&[
        ("0:00", &["onto the ellipse:", &first], Kind::Burn),
        (
            "3 loops",
            &["fine corrections", "at the low point"],
            Kind::Coast,
        ),
        (&meeting, &["meet and brake:", &brake], Kind::Burn),
        ("+ 5 min", &["10 km: line up", "with the dock"], Kind::Coast),
        ("+ 20 min", &["contact below", "0.1 m/s"], Kind::Contact),
    ])
}
