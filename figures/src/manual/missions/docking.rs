//! The figures of Chapter 23: from the orbit of Chapter 21 to the hatch of the station.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use orbiter_core::camera::{Aperture, View};
use orbiter_core::docking::Approach;
use orbiter_core::frames::Frame;
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::hud;
use orbiter_core::mfd::{docking, sync};
use orbiter_core::radio::Channel;

use super::super::instruments::approach::DOCKING_BUTTONS;
use super::climb::TARGET;
use super::drawing::{Kind, Screen, timeline};
use super::flight::{Shape, earth, glider};
use super::meeting::{STATION, State, relative_path};
use crate::canvas::{Anchor, Canvas, Color, Text, rectangle, ring, steps, unit, v};
use crate::instruments::{WINDOW, glass, show_glass};
use crate::orbit::Ellipse;
use crate::plot::{Axis, Plot};
use crate::shapes;

/// By how much of a turn the station is ahead when the ship arrives in its orbit.
pub const LEAD: f64 = 58.2 / 360.0;
/// The mass of the ship after the climb, in kilograms.
pub const MASS: f64 = 18_676.0;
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
    c.label(unit(0.7) * 2.8, "58.2° ahead", Anchor::Center, Color::Paper);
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
        Axis::linear("first burn (m/s)", [0.0, 1400.0], 200.0),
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
    /// The planes do not fit perfectly.
    const TILT: f64 = 0.31;
    let mu = earth().mu();
    let chase = chase(LOOPS, 1.0 - LEAD);
    let mine = chase.shape.period(mu);
    let ellipse = Ellipse {
        a: chase.shape.a,
        e: chase.shape.e,
    };
    let circle = Ellipse {
        a: STATION.shape().a,
        e: 0.0,
    };
    let theirs = STATION.shape().period(mu);
    // The burn was on the x axis of this plane.
    let normal = STATION.normal();
    let x = normal.any_orthonormal_vector();
    let lift = |p: DVec2| x * p.x + normal.cross(x) * p.y;
    let state = |place: &dyn Fn(f64) -> DVec2| State {
        date: STATION.date,
        position: lift(place(AFTER)),
        velocity: lift(place(AFTER + 0.5) - place(AFTER - 0.5)),
    };
    let ship = state(&|time| ellipse.at_mean(TAU * time / mine));
    let station = state(&|time| circle.at_mean(TAU * (LEAD + time / theirs)));
    let turn = DQuat::from_axis_angle(ship.position.normalize(), TILT.to_radians());
    let ship = State {
        velocity: turn * ship.velocity,
        ..ship
    };
    let settings = sync::Settings {
        axis: sync::Axis::OwnPeriapsis,
        ..sync::Settings::default()
    };
    let target = Some(("ISS", station.into()));
    let sketch = sync::draw(&settings, mu, ship.into(), target);
    let labels = ["TGT", "MOD", "LEN", "R-", "R+"];
    let (mut c, screen) = Screen::live(Anchor::Right, &labels, &sketch);
    let mut remark = |at: [f64; 2], y: f64, lines: &[&str]| {
        screen.remark(&mut c, at, y, lines);
    };
    remark(
        [36.0, 5.5],
        248.0,
        &["these two times agree:", "both arrive after 20,810 s"],
    );
    remark(
        [18.6, 8.6],
        180.0,
        &["the place of the meeting:", "where you made the burn"],
    );
    remark([13.2, 19.9], 72.0, &["below 1°, or this", "turns red"]);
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
    let mut c = Canvas::points(WINDOW.x, WINDOW.y).with_background(Color::Glass);
    let mut glass = glass(View {
        position: DVec3::ZERO,
        attitude: DQuat::IDENTITY,
    });
    // The pilot has zoomed in.
    glass.finder.aperture = Aperture::new(15_f64.to_radians());
    let show = |p: DVec3| {
        let [x, y] = glass.finder.direction(p).unwrap_or_default();
        v(x, glass.finder.size[1] - y) * WINDOW.y / glass.finder.size[1]
    };
    // The axis of the dock is parallel to the line of sight, to the left and below.
    let dock = DVec3::new(-34.0, -20.0, 620.0);
    // The station: a truss with eight wings, modules, and the dock at their near end.
    let part = |c: &mut Canvas, x: [f64; 2], y: [f64; 2], opacity: f64| {
        let corner = |i: usize| show(dock + DVec3::new(x[i], y[i], 25.0));
        c.fill(rectangle(corner(0), corner(1)), Color::Neutral, opacity);
    };
    for x in [-52.0, -38.0, 27.0, 41.0] {
        for y in [[13.0, 44.0], [-25.0, 6.0]] {
            part(&mut c, [x, x + 11.0], y, 0.3);
        }
    }
    part(&mut c, [-52.0, 52.0], [8.0, 11.0], 0.5);
    part(&mut c, [-3.5, 3.5], [-6.0, 7.0], 0.8);
    part(&mut c, [-14.0, 14.0], [-2.5, 2.5], 0.8);
    let port = Frame {
        origin: dock,
        rotation: DQuat::from_rotation_y(PI),
    };
    let target = hud::Target {
        name: "ISS",
        signal: "IDS D-01 ISS",
        way: dock + DVec3::Z * 25.0,
        velocity: DVec3::new(0.35, 0.18, 2.0),
        port: Some(port),
    };
    let receiver = Channel::new(588).map(|channel| (2, channel));
    show_glass(&mut c, &hud::docking(&glass, receiver, Some(target)));
    c
}

/// Docking, sixty meters before the hatch.
pub fn instrument() -> Canvas {
    let approach = Approach {
        way: DVec3::new(0.85, 0.42, 60.0),
        offset: v(0.85, 0.42),
        velocity: DVec3::new(-0.05, -0.03, 0.5),
        aim: v(-1.3, -1.7) * PI / 180.0,
        roll: 1.8_f64.to_radians(),
        spin: DVec3::ZERO,
    };
    let sketch = docking::draw(&docking::Facts {
        port: Some((1, 1)),
        receiver: Channel::new(588).map(|channel| (2, channel)),
        target: Some((
            "IDS D-01 ISS",
            docking::Source::Beam,
            docking::View::Port(approach),
        )),
        is_docked: false,
        is_fine: false,
    });
    let (mut c, screen) = Screen::live(Anchor::Right, &DOCKING_BUTTONS, &sketch);
    let mut remark = |at: [f64; 2], y: f64, lines: &[&str]| {
        screen.remark(&mut c, at, y, lines);
    };
    remark([35.6, 3.1], 248.0, &["closing with 0.50 m/s"]);
    remark(
        [20.6, 11.1],
        180.0,
        &["green cross: the dock's axis,", "0.95 m to the upper right"],
    );
    remark(
        [14.6, 14.5],
        92.0,
        &["white ×: where the nose", "should point"],
    );
    c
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

#[cfg(test)]
mod tests {
    use super::super::flight::quoted;
    use super::*;

    #[test]
    fn the_table_of_chapter_23() {
        for (loops, burn, highest, minutes) in [
            (1, 1_193.0, 7_111.0, 169.0),
            (2, 765.0, 3_908.0, 260.0),
            (3, 564.0, 2_772.0, 352.0),
            (4, 447.0, 2_189.0, 444.0),
            (5, 371.0, 1_834.0, 535.0),
        ] {
            let way = chase(loops, 1.0 - LEAD);
            let high = (way.shape.apoapsis() - earth().radius) / 1e3;
            quoted("first burn", way.burn, burn, 0.5);
            quoted("highest point", high, highest, 0.5);
            quoted("until the meeting", way.wait / 60.0, minutes, 0.5);
        }
        let way = chase(LOOPS, 1.0 - LEAD);
        quoted(
            "length of the burn",
            glider::burn(MASS, way.burn),
            33.0,
            0.5,
        );
        quoted("fuel", 2.0 * glider::fuel(MASS, way.burn), 520.0, 5.0);
        let slowing = glider::THRUST / MASS;
        let brake = way.burn * way.burn / 2.0 / slowing;
        quoted("way of the brakes", brake / 1e3, 9.3, 0.1);
        quoted("along the orbit", LEAD * TAU * TARGET / 1e6, 6.8, 0.05);
    }
}
