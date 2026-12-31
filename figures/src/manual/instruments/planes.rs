//! Chapter 18: turning the orbit into the target's plane, and meeting the target in it.

use std::f64::consts::{PI, TAU};

use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::mfd::{CELL, align, sync};

use super::flight::{self, Elements, Plane, State, earth};
use super::glass::{self, cell};
use crate::canvas::{Anchor, Canvas, Color, ring, steps, v};
use crate::instruments::SCREEN;
use crate::orbit::{Ellipse, Projection};
use crate::shapes::{heading, planet};

/// The thrust of the Delta-glider's main engines, and its mass with fuel for the
/// rendezvous, in newtons and kilograms.
const THRUST: f64 = 3.2e5;
const MASS: f64 = 1.45e4;

/// The ship before it aligned the planes: the same orbit, turned by 0.62 degrees around a
/// line that it will cross in a while.
pub fn before() -> State {
    let state = flight::ship();
    let (outward, normal) = (state.position.normalize(), state.normal());
    let ahead = normal.cross(outward);
    let angle = 57.0_f64.to_radians();
    let node = outward * angle.cos() + ahead * angle.sin();
    state.turned(node, 0.62_f64.to_radians())
}

pub fn align() -> Canvas {
    let states = [before(), flight::station()];
    let [ship, target] = states.map(Elements::from);
    let facts = align::Facts {
        reference: "Earth",
        radius: earth().radius,
        mu: earth().mu(),
        time: 0.0,
        ship: states[0].into(),
        mass: MASS,
        thrust: THRUST,
        target: Some(("ISS", states[1].into())),
        phase: align::Phase::Orbit,
        is_auto: true,
        pole: DVec3::Y,
    };
    let screen = align::draw(&facts, align::Plan::new(&facts, None).as_ref());
    glass::live(&["REF", "AR", "TGT", "ELS", "MOD"], &screen, |g| {
        // The circle of `orbiter_core::mfd::align`.
        let radius = SCREEN * 0.2;
        let center = v(SCREEN - radius - 3.0 * CELL.x, SCREEN * 0.48);
        let plane = Plane::of(&ship);
        let toward = |direction: DVec3, share: f64| {
            center + plane.place(direction).normalize() * v(1.0, -1.0) * radius * share
        };
        let ascending = target.normal().cross(ship.normal()).normalize();
        for (mark, at) in [
            (1, cell(24.0, 0.5)),
            (2, cell(35.4, 2.5)),
            (3, cell(16.0, 7.0)),
            (4, toward(ship.position(), 0.6) + v(-9.0, 4.0)),
            (5, toward(-ascending, 0.6) + v(6.0, -9.0)),
            (6, cell(18.0, 15.5)),
            (7, cell(35.4, 18.5)),
        ] {
            g.mark(mark, at);
        }
    })
}

/// The two planes in space, their nodes, and the directions of the burns.
pub fn two_planes() -> Canvas {
    let view = Projection {
        azimuth: -1.2,
        elevation: 0.42,
    };
    const TILT: f64 = 0.5;
    const R: f64 = 2.15;
    let mut c = Canvas::new(v(-3.55, -2.05), v(7.1, 4.3), 62.0);
    // The target's plane is the ground plane; the ship's is turned around the x axis.
    let target = |angle: f64| DVec3::new(angle.cos(), angle.sin(), 0.0) * R;
    let ship = |angle: f64| {
        DVec3::new(
            angle.cos(),
            angle.sin() * TILT.cos(),
            angle.sin() * TILT.sin(),
        ) * R
    };
    let draw = |orbit: &dyn Fn(f64) -> DVec3, from: f64, to: f64| {
        steps(from, to, 64)
            .map(|angle| view.place(orbit(angle)))
            .collect::<Vec<_>>()
    };
    c.fill(draw(&ship, PI, TAU), Color::Orbit, 0.1);
    c.stroke(draw(&ship, PI, TAU), Color::Orbit, 1.4, "5 3");
    c.area(draw(&target, 0.0, TAU), Color::Sun);
    c.stroke(draw(&target, 0.0, TAU), Color::Sun, 2.0, "");
    planet(&mut c, DVec2::ZERO, 0.42, 0.7);
    c.fill(draw(&ship, 0.0, PI), Color::Orbit, 0.14);
    c.stroke(draw(&ship, 0.0, PI), Color::Orbit, 2.0, "");
    let [ascending, descending] = [DVec3::X, -DVec3::X].map(|d| view.place(d * R));
    c.dashed(ascending, descending, Color::Neutral);
    let normal = DVec3::new(0.0, -TILT.sin(), TILT.cos());
    let push = |node: DVec3, way: f64| view.place(node * R + normal * way);
    c.arrow(ascending, push(DVec3::X, -0.95), Color::Motion);
    c.arrow(descending, push(-DVec3::X, 0.95), Color::Motion);
    for node in [ascending, descending] {
        c.dot(node, Color::Neutral);
    }
    c.note(
        ascending + v(0.15, 0.12),
        "AN",
        Anchor::Left,
        Color::Neutral,
    );
    c.note(
        descending + v(-0.15, 0.02),
        "DN",
        Anchor::Right,
        Color::Neutral,
    );
    let below = push(DVec3::X, -0.95) + v(0.12, -0.05);
    c.note(below, "burn NML−", Anchor::Left, Color::Motion);
    let above = push(-DVec3::X, 0.95) + v(-0.12, 0.05);
    c.note(above, "burn NML+", Anchor::Right, Color::Motion);
    let top = view.place(ship(1.75));
    c.note(
        top + v(0.1, 0.2),
        "your orbit",
        Anchor::Center,
        Color::Orbit,
    );
    let near = view.place(target(-0.9));
    c.note(
        near + v(-0.2, -0.26),
        "the target's orbit",
        Anchor::Center,
        Color::Sun,
    );
    // The angle between the planes, at the far side.
    let arc = steps(0.0, TILT, 16)
        .map(|tilt| view.place(DVec3::new(0.0, tilt.cos(), tilt.sin()) * 1.55));
    c.stroke(arc, Color::Neutral, 1.6, "");
    let middle =
        view.place(DVec3::new(0.0, (TILT / 2.0).cos(), (TILT / 2.0).sin()) * 1.55);
    c.note(middle + v(0.14, 0.04), "RInc", Anchor::Left, Color::Neutral);
    c
}

pub fn sync() -> Canvas {
    let states = [flight::ship(), flight::station()];
    let [ship, target] = states.map(Elements::from);
    let settings = sync::Settings {
        axis: sync::Axis::OwnPeriapsis,
        ..sync::Settings::default()
    };
    let [own, other] = states.map(StateVector::from);
    let screen = sync::draw(&settings, earth().mu(), own, Some(("ISS", other)));
    glass::live(&["TGT", "MOD", "LEN", "R-", "R+"], &screen, |g| {
        let center = DVec2::splat(SCREEN / 2.0);
        let plane = Plane::of(&ship);
        let scale = SCREEN * 4.0 / 9.0 / ship.highest().max(target.highest());
        let toward = |point: DVec3, share: f64| {
            center + plane.place(point) * v(scale, -scale) * share
        };
        for (mark, at) in [
            (1, cell(18.4, 0.5)),
            (2, cell(13.6, 2.6)),
            (3, cell(13.6, 4.0)),
            (4, cell(13.6, 5.5)),
            (5, cell(13.6, 7.0)),
            (6, cell(28.5, 7.8)),
            (7, cell(13.8, 19.8)),
            (8, toward(ship.position_at(0.0), 0.5) + v(-12.0, 0.0)),
            (9, toward(ship.position(), 0.6) + v(12.0, 0.0)),
            (10, toward(target.position(), 0.75) + v(-1.0, 14.0)),
        ] {
            g.mark(mark, at);
        }
    })
}

/// Lower is faster: two ships after the same time on two circles.
pub fn phasing() -> Canvas {
    let mut c = Canvas::points(440.0, 226.0);
    let (own, other) = (Ellipse::between(66.0, 66.0), Ellipse::between(92.0, 92.0));
    let rate = |orbit: &Ellipse| (1.0 / orbit.a.powi(3)).sqrt();
    let quarter = PI / 2.0 / rate(&other);
    let start = [0.0, 0.75];
    for (column, elapsed) in [0.0, quarter].into_iter().enumerate() {
        let center = v([112.0, 328.0][column], 104.0);
        planet(&mut c, center, 42.0, 0.6);
        for (orbit, color, from, name) in [
            (own, Color::Orbit, start[0], "you"),
            (other, Color::Sun, start[1], "target"),
        ] {
            c.stroke(orbit.points().map(|p| p + center), color, 1.2, "");
            let angle = from + elapsed * rate(&orbit);
            let at = center + orbit.at_true(angle);
            c.dot(at, color);
            c.stroke([center, at], color, 0.9, "4 3");
            c.arrow(at, at + orbit.heading(angle) * 24.0, color);
            let (away, anchor) = match (name, column) {
                ("you", 0) => (v(5.0, -9.0), Anchor::Left),
                ("you", _) => (v(7.0, 7.0), Anchor::Left),
                (_, 0) => (v(7.0, 6.0), Anchor::Left),
                _ => (v(-7.0, 8.0), Anchor::Right),
            };
            c.note(at + away, name, anchor, Color::Neutral);
        }
        let title = ["now", "a quarter of a revolution later"][column];
        heading(&mut c, v(center.x, 214.0), title);
    }
    c
}

/// The turning Earth carries a launch site through the target's plane twice a day.
pub fn launch() -> Canvas {
    let view = Projection {
        azimuth: -0.5,
        elevation: 0.35,
    };
    const R: f64 = 1.7;
    let mut c = Canvas::new(v(-3.55, -1.95), v(7.1, 3.95), 62.0);
    c.disc(DVec2::ZERO, R, Color::Planet);
    let sphere = |east: f64, north: f64| {
        DVec3::new(
            north.cos() * east.cos(),
            north.cos() * east.sin(),
            north.sin(),
        ) * R
    };
    let latitude = 28.6_f64.to_radians();
    let inclination = 51.6_f64.to_radians();
    let circle = steps(0.0, TAU, 160).map(|east| sphere(east, latitude));
    let orbit = steps(0.0, TAU, 160).map(|angle| {
        let up = DVec3::new(0.0, inclination.cos(), inclination.sin());
        (DVec3::X * angle.cos() + up * angle.sin()) * R * 1.12
    });
    let mut visible = |points: Vec<DVec3>, color: Color, width: f64| {
        let hidden = |p: &DVec3| view.depth(*p) < 0.0 && view.place(*p).length() < R;
        for piece in points.chunk_by(|a, b| hidden(a) == hidden(b)) {
            if !hidden(&piece[0]) {
                c.stroke(piece.iter().map(|p| view.place(*p)), color, width, "");
            }
        }
    };
    visible(circle.collect(), Color::Paper, 1.6);
    visible(orbit.collect(), Color::Sun, 2.2);
    // Where the site's circle meets the plane: sin(east) = tan(latitude) / tan(i). The
    // site comes from above the plane where the orbit climbs: for the site this is the
    // descending node.
    let east = (latitude.tan() / inclination.tan()).asin();
    let site = view.place(sphere(east - 1.1, latitude));
    let [descending, ascending] =
        [east, PI - east].map(|at| view.place(sphere(at, latitude)));
    c.dot(descending, Color::Motion);
    c.note(
        descending + v(0.44, 0.1),
        "DN: launch northeast",
        Anchor::Left,
        Color::Motion,
    );
    c.stroke(ring(ascending, c.pt(3.0)), Color::Motion, 1.2, "");
    c.note(v(-1.45, 1.35), "AN (behind):", Anchor::Right, Color::Motion);
    c.note(
        v(-1.45, 1.08),
        "launch southeast",
        Anchor::Right,
        Color::Motion,
    );
    let turning =
        steps(east - 1.05, east - 0.65, 12).map(|at| view.place(sphere(at, latitude)));
    c.curve(turning, Color::Orbit);
    let end = [-0.65, -0.6].map(|at| view.place(sphere(east + at, latitude)));
    c.arrow(end[0], end[1], Color::Orbit);
    c.dot(site, Color::Orbit);
    c.note(
        site + v(0.0, -0.22),
        "launch site",
        Anchor::Center,
        Color::Paper,
    );
    c.note(
        v(1.35, 1.75),
        "the target's orbit",
        Anchor::Left,
        Color::Sun,
    );
    c
}
