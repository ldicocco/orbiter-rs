//! Chapter 15: the Orbit MFD.

use std::f64::consts::{PI, TAU};

use orbiter_core::bodies::find;
use orbiter_core::constants::ASTRONOMICAL_UNIT;
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::mfd::orbit::{Facts, Frame, From, Settings, Share, Show, View, draw};

use super::flight::{self, Elements, Plane, earth};
use super::glass::{self, GREEN, GREY, YELLOW, cell};
use crate::canvas::{Anchor, Canvas, Color, ring, steps, v};
use crate::instruments::SCREEN;
use crate::orbit::{Ellipse, Projection};
use crate::shapes::{heading, planet};

pub const BUTTONS: [&str; 9] =
    ["REF", "AR", "TGT", "NT", "MOD", "FRM", "PRJ", "DST", "HUD"];

/// What the instrument sees from a ship near the Earth.
pub fn facts(ship: StateVector, target: Option<StateVector>) -> Facts<'static> {
    let pull = |name: &str, distance: f64| {
        find(name).map_or(0.0, |body| body.mu() / distance.powi(2))
    };
    let pulls = [
        pull("Earth", ship.position.length()),
        pull("Sun", ASTRONOMICAL_UNIT),
        pull("Moon", 3.844e8),
    ];
    Facts {
        reference: "Earth",
        radius: earth().radius,
        mu: earth().mu(),
        // All these screens show angles against the ecliptic.
        equator: DQuat::IDENTITY,
        share: Share::new(pulls[0], pulls),
        ship,
        target: target.map(|target| ("ISS", target)),
    }
}

pub const SETTINGS: Settings = Settings {
    show: Show::Both,
    frame: Frame::Ecliptic,
    view: View::Ship,
    from: From::Surface,
};

/// The usual display: graph and lists.
pub fn screen() -> Canvas {
    let facts = facts(flight::ship().into(), Some(flight::station().into()));
    glass::live(&BUTTONS, &draw(&SETTINGS, &facts), |g| {
        g.mark(1, cell(14.3, 0.0));
        g.mark(2, cell(19.8, 0.0));
        // At the lines of the list that they explain.
        let lines = [0.5, 3.0, 5.0, 7.0, 9.0, 10.5, 12.5, 14.5, 16.5];
        for (number, line) in (3..).zip(lines) {
            g.mark(number, cell(12.7, line + 2.0));
        }
        g.mark(12, cell(23.0, 1.5));
        g.mark(13, cell(22.6, 19.2));
    })
}

/// The graph alone, of a ship in an orbit where every mark is in a place of its own.
pub fn graph() -> Canvas {
    let ship = Elements {
        a: 1.05e7,
        e: 0.32,
        inclination: 0.5,
        node: 2.6,
        periapsis: 1.9,
        true_anomaly: 2.1,
        ..Elements::from(flight::ship())
    };
    let settings = Settings {
        show: Show::Drawing,
        ..SETTINGS
    };
    let facts = facts(ship.state().into(), None);
    glass::live(&BUTTONS, &draw(&settings, &facts), |g| {
        let center = DVec2::splat(SCREEN / 2.0);
        let plane = Plane::of(&ship);
        let scale = SCREEN * 4.0 / 9.0 / ship.highest();
        let at = |anomaly: f64, away: f64| {
            let point = plane.place(ship.position_at(anomaly)) * v(scale, -scale);
            center + point + point.normalize() * away
        };
        let halfway = center.lerp(at(ship.true_anomaly, 0.0), 0.55);
        g.mark(1, center + v(0.0, earth().radius * scale - 13.0));
        g.mark(2, at(0.9, 11.0));
        g.mark(3, halfway + v(10.0, 8.0));
        g.mark(4, at(ship.true_anomaly, 11.0));
        g.mark(5, at(0.0, 13.0));
        g.mark(6, at(PI, -14.0));
        g.mark(7, at(-ship.periapsis, 13.0));
        g.mark(8, at(PI - ship.periapsis, 13.0));
        let on_nodes = at(-ship.periapsis, 0.0).lerp(center, 0.5);
        g.mark(9, on_nodes + v(9.0, -9.0));
    })
}

/// The list of a ship that leaves the Earth, and what the graph shows then.
pub fn escape() -> Canvas {
    let lowest = earth().radius + 300e3;
    let excess = 2_950.0_f64;
    let a = -earth().mu() / excess.powi(2);
    let ship = Elements {
        a,
        e: 1.0 - lowest / a,
        inclination: 0.41,
        node: 0.2,
        periapsis: 2.9,
        true_anomaly: 1.9,
        ..Elements::from(flight::ship())
    };
    let facts = facts(ship.state().into(), None);
    glass::live(&BUTTONS, &draw(&SETTINGS, &facts), |_| ())
}

/// The lengths of an ellipse, and the difference between radius and altitude.
pub fn ellipse() -> Canvas {
    let orbit = Ellipse::between(1.55, 4.2);
    let mut c = Canvas::new(v(-4.75, -3.45), v(7.0, 6.75), 62.0);
    planet(&mut c, DVec2::ZERO, 1.0, 0.6);
    c.curve(orbit.points(), Color::Orbit);
    let middle = v(-orbit.a * orbit.e, 0.0);
    let ship = orbit.at_true(1.95);
    c.dashed(v(-4.2, 0.0), v(1.55, 0.0), Color::Neutral);
    c.dimension(middle, middle + v(0.0, orbit.b()), "SMi", Color::Frame);
    let below = |x: f64, y: f64| v(x, -y);
    c.dimension(
        below(middle.x, 2.95),
        below(orbit.at_true(0.0).x, 2.95),
        "SMa",
        Color::Frame,
    );
    c.dashed(middle, below(middle.x, 2.95), Color::Faint);
    c.dashed(v(1.55, 0.0), below(1.55, 2.95), Color::Faint);
    c.dimension(below(-4.2, 0.85), below(0.0, 0.85), "ApR", Color::Other);
    c.dimension(below(-4.2, 0.35), below(-1.0, 0.35), "ApA", Color::Motion);
    c.dimension(below(0.0, 1.3), below(1.55, 1.3), "PeR", Color::Other);
    c.dimension(v(1.0, 0.22), v(1.55, 0.22), "PeA", Color::Motion);
    let toward = ship.normalize();
    c.stroke([DVec2::ZERO, ship], Color::Other, 1.4, "");
    c.note(
        toward * 1.35 + v(0.14, 0.02),
        "Rad",
        Anchor::Left,
        Color::Other,
    );
    c.arrow(ship, ship + orbit.heading(1.95) * 0.85, Color::Motion);
    c.note(ship + v(-0.6, 0.27), "Vel", Anchor::Right, Color::Motion);
    c.dot(ship, Color::Orbit);
    c.note(ship + v(0.12, 0.2), "the ship", Anchor::Left, Color::Orbit);
    c.dot(orbit.at_true(0.0), Color::Orbit);
    c.dot(orbit.at_true(PI), Color::Orbit);
    c.note(v(1.65, -0.18), "Pe", Anchor::Left, Color::Orbit);
    c.note(v(-4.3, 0.2), "Ap", Anchor::Right, Color::Orbit);
    c
}

/// Inclination, node, periapsis and true anomaly in space.
pub fn angles() -> Canvas {
    const SIZE: f64 = 2.2;
    let view = Projection {
        azimuth: -0.95,
        elevation: 0.42,
    };
    let orbit = Elements {
        a: SIZE,
        e: 0.18,
        inclination: 0.72,
        node: 0.95,
        periapsis: 1.05,
        true_anomaly: 0.95,
        ..Elements::from(flight::ship())
    };
    let mut c = Canvas::new(v(-3.2, -2.35), v(7.1, 4.75), 62.0);
    let flat =
        |angle: f64, r: f64| view.place(DVec3::new(angle.cos(), angle.sin(), 0.0) * r);
    c.area(steps(0.0, TAU, 96).map(|a| flat(a, 3.0)), Color::Faint);
    let at = |anomaly: f64| view.place(orbit.position_at(anomaly));
    let from_node = |angle: f64| at(angle - orbit.periapsis);
    c.area(steps(0.0, PI, 64).map(from_node), Color::Orbit);
    c.stroke(steps(PI, TAU, 64).map(from_node), Color::Orbit, 1.4, "5 3");
    c.stroke(steps(0.0, PI, 64).map(from_node), Color::Orbit, 2.0, "");
    planet(&mut c, DVec2::ZERO, 0.36, 0.7);

    let equinox = flat(0.0, 3.0);
    c.stroke([DVec2::ZERO, equinox], Color::Neutral, 1.2, "");
    c.note(
        equinox + v(-0.1, -0.22),
        "spring equinox ♈",
        Anchor::Right,
        Color::Neutral,
    );
    let node = from_node(0.0);
    c.dashed(from_node(PI), node * 1.2, Color::Frame);
    c.stroke(
        steps(0.0, orbit.node, 32).map(|a| flat(a, 1.25)),
        Color::Frame,
        1.8,
        "",
    );
    c.note(
        flat(orbit.node * 0.45, 1.62),
        "LAN",
        Anchor::Center,
        Color::Frame,
    );
    let arc = |from: f64, to: f64, r: f64| {
        steps(from, to, 32).map(move |a| view.place(orbit.direction(a) * r))
    };
    let on_orbit = |a: f64, r: f64| view.place(orbit.direction(a) * r);
    let ship = orbit.periapsis + orbit.true_anomaly;
    c.stroke(arc(0.0, orbit.periapsis, 0.95), Color::Other, 1.8, "");
    c.note(
        on_orbit(orbit.periapsis * 0.5, 1.25),
        "AgP",
        Anchor::Center,
        Color::Other,
    );
    c.stroke(arc(orbit.periapsis, ship, 1.1), Color::Motion, 1.8, "");
    c.note(
        on_orbit(orbit.periapsis + orbit.true_anomaly * 0.5, 1.4),
        "TrA",
        Anchor::Center,
        Color::Motion,
    );
    c.dashed(DVec2::ZERO, at(0.0), Color::Other);
    c.stroke(
        [DVec2::ZERO, at(orbit.true_anomaly)],
        Color::Motion,
        1.4,
        "",
    );
    c.dot(at(0.0), Color::Orbit);
    c.note(
        at(0.0) + v(0.15, 0.12),
        "periapsis",
        Anchor::Left,
        Color::Orbit,
    );
    c.dot(at(orbit.true_anomaly), Color::Orbit);
    c.note(
        at(orbit.true_anomaly) + v(0.0, 0.2),
        "ship",
        Anchor::Center,
        Color::Orbit,
    );
    c.dot(node, Color::Frame);
    c.note(
        node * 1.2 + v(0.05, 0.2),
        "ascending node",
        Anchor::Left,
        Color::Frame,
    );

    // The inclination, between the two planes at the node.
    let along = DVec3::new(orbit.node.cos(), orbit.node.sin(), 0.0);
    let ahead = DVec3::Z.cross(along);
    let base = along * orbit.radius_at(-orbit.periapsis);
    let tilted = |angle: f64| {
        view.place(base + (ahead * angle.cos() + DVec3::Z * angle.sin()) * 0.62)
    };
    c.line(node, tilted(0.0), Color::Neutral);
    c.stroke(
        steps(0.0, orbit.inclination, 16).map(tilted),
        Color::Neutral,
        1.6,
        "",
    );
    let middle = tilted(orbit.inclination / 2.0);
    c.note(middle + v(0.1, 0.03), "Inc", Anchor::Left, Color::Neutral);
    c.note(
        v(-2.2, 1.25),
        "reference plane",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// Two orbits on the three planes of projection.
pub fn projections() -> Canvas {
    let own = Elements {
        a: 1.0,
        e: 0.05,
        inclination: 0.9,
        node: 0.5,
        periapsis: 0.4,
        true_anomaly: 0.9,
        ..Elements::from(flight::ship())
    };
    let target = Elements {
        a: 1.35,
        e: 0.1,
        inclination: 0.75,
        node: 2.4,
        periapsis: 1.0,
        true_anomaly: 0.6,
        ..own
    };
    let mut c = Canvas::points(440.0, 176.0);
    let kinds = [
        ("Prj ECL", Plane::FRAME),
        ("Prj SHP", Plane::of(&own)),
        ("Prj TGT", Plane::of(&target)),
    ];
    for ((name, plane), column) in kinds.into_iter().zip((0..).map(f64::from)) {
        let center = v(74.0 + 146.0 * column, 88.0);
        c.panel(center - 68.0, center + 68.0, Color::Glass, Color::Neutral);
        let place = |point: DVec3| center + plane.place(point) * 40.0;
        c.stroke(ring(center, 22.0), GREY, 1.0, "");
        for (orbit, color) in [(own, GREEN), (target, YELLOW)] {
            let at = |anomaly: f64| place(orbit.position_at(anomaly));
            c.stroke(steps(0.0, TAU, 96).map(at), color, 1.2, "");
            c.stroke([center, at(orbit.true_anomaly)], color, 1.0, "");
        }
        heading(&mut c, center + v(0.0, 79.0), name);
    }
    let texts = ["on the ecliptic", "on your orbit", "on the target's orbit"];
    for (text, column) in texts.into_iter().zip((0..).map(f64::from)) {
        c.note(
            v(74.0 + 146.0 * column, 9.0),
            text,
            Anchor::Center,
            Color::Neutral,
        );
    }
    c
}

/// What a short burn does to the orbit: the opposite side moves.
pub fn burns() -> Canvas {
    let low = Ellipse::between(0.8, 0.8);
    let transfer = Ellipse::between(0.8, 1.35);
    let high = Ellipse::between(1.35, 1.35);
    let mut c = Canvas::new(v(-2.35, -1.5), v(7.6, 3.0), 58.0);
    for (x, before, after, side) in
        [(0.0, low, transfer, 0.0), (3.1, transfer, high, PI)]
    {
        let shift = v(x, 0.0);
        planet(&mut c, shift, 0.55, 0.6);
        c.stroke(before.points().map(|p| p + shift), Color::Faint, 2.4, "");
        c.stroke(after.points().map(|p| p + shift), Color::Orbit, 1.8, "");
        let here = shift + before.at_true(side);
        c.arrow(here, here + before.heading(side) * 0.75, Color::Motion);
        c.dot(here, Color::Motion);
    }
    c.note(v(0.8, 1.0), "burn at Pe", Anchor::Center, Color::Motion);
    c.note(v(-1.45, 0.0), "Ap rises", Anchor::Right, Color::Orbit);
    c.note(v(1.98, -1.0), "burn at Ap", Anchor::Right, Color::Motion);
    c.note(v(4.55, 0.0), "Pe rises", Anchor::Left, Color::Orbit);
    c
}
