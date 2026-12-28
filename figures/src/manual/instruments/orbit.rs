//! Chapter 15: the Orbit MFD.

use std::f64::consts::{PI, TAU};

use orbiter_core::glam::{DVec2, DVec3};

use super::flight::{self, Elements, Plane, earth};
use super::glass::{self, CH, CW, GREEN, GREY, Glass, WHITE, YELLOW, four};
use crate::canvas::{Anchor, Canvas, Color, rectangle, ring, steps, v};
use crate::instruments::SCREEN;
use crate::orbit::{Ellipse, Projection};
use crate::shapes::{heading, planet};

const BUTTONS: [&str; 12] = [
    "REF", "AR", "TGT", "NT", "MOD", "FRM", "PRJ", "DST", "HUD", "", "", "",
];
/// The left end of the right column.
const RIGHT: f64 = SCREEN - 11.5 * CW;

/// The lines of the list, with the distances above the surface or from the center.
fn list(orbit: &Elements, above_surface: bool) -> Vec<String> {
    let (names, ground) = if above_surface {
        (["PeA", "ApA", "Alt"], earth().radius)
    } else {
        (["PeR", "ApR", "Rad"], 0.0)
    };
    let closed = |text: String| {
        if orbit.is_closed() {
            text
        } else {
            " N/A".to_owned()
        }
    };
    let angle = |name: &str, angle: f64| format!("{name} {:6.2}°", angle.to_degrees());
    let mean = if orbit.is_closed() {
        angle("MnA", orbit.mean_anomaly())
    } else {
        format!("MnA{}°", four(orbit.mean_anomaly().to_degrees()))
    };
    vec![
        format!("SMa{}", four(orbit.a)),
        format!("SMi{}", four(orbit.b())),
        format!("{}{}", names[0], four(orbit.lowest() - ground)),
        format!("{}{}", names[1], closed(four(orbit.highest() - ground))),
        format!("{}{}", names[2], four(orbit.radius() - ground)),
        format!("Ecc {:.4}", orbit.e),
        format!("T  {}", closed(four(orbit.period()))),
        format!("PeT{}", four(orbit.time_to_lowest())),
        format!("ApT{}", closed(four(orbit.time_to_highest()))),
        format!("Vel{}", four(orbit.speed())),
        angle("Inc", orbit.inclination),
        angle("LAN", orbit.node),
        angle("LPe", orbit.longitude_of_periapsis()),
        angle("AgP", orbit.periapsis),
        angle("TrA", orbit.true_anomaly),
        angle("TrL", orbit.true_longitude()),
        mean,
        if orbit.is_closed() {
            angle("MnL", orbit.mean_longitude())
        } else {
            "MnL N/A".to_owned()
        },
    ]
}

/// How a graph is drawn: around which point of the glass, on which plane, in which scale.
#[derive(Clone, Copy)]
struct Graph {
    center: DVec2,
    plane: Plane,
    /// Points per meter.
    scale: f64,
    /// The width of the lines.
    width: f64,
}

impl Graph {
    fn place(&self, point: DVec3) -> DVec2 {
        let on_plane = self.plane.place(point) * self.scale;
        self.center + v(on_plane.x, -on_plane.y)
    }

    fn surface(&self, g: &mut Glass) {
        g.circle(self.center, earth().radius * self.scale, GREY, 1.0);
    }

    /// The orbit with its marks: radius vector, apsides and nodes.
    fn orbit(&self, g: &mut Glass, orbit: &Elements, color: Color) {
        let at = |anomaly: f64| self.place(orbit.position_at(anomaly));
        g.stroke(steps(0.0, TAU, 128).map(at), color, self.width, "");
        g.stroke([self.center, at(orbit.true_anomaly)], color, self.width, "");
        let box_at = |middle: DVec2| rectangle(middle - 3.0, middle + 3.0);
        g.disc(at(0.0), 3.2, color);
        g.circle(at(PI), 3.2, color, 1.1);
        let [ascending, descending] = [0.0, PI].map(|node| at(node - orbit.periapsis));
        g.area(box_at(ascending), color, 1.0);
        g.frame(descending - 3.0, descending + 3.0, color);
        g.dashed(ascending, descending, color);
    }
}

fn header(g: &mut Glass, projection: &str) {
    g.title("Orbit: Earth");
    g.text(v(SCREEN - 15.0 * CW, 1.0), "Frm", GREY);
    g.text(v(RIGHT, 1.0), "ECL", WHITE);
    g.text(v(SCREEN - 7.0 * CW, 1.0), "Prj", GREY);
    g.text(v(SCREEN - 3.5 * CW, 1.0), projection, WHITE);
}

fn footer(g: &mut Glass, share: f64) {
    let at = v((SCREEN - 6.0 * CW) / 2.0, SCREEN - 1.5 * CH);
    g.text(at, &format!("G {share:.2}"), GREEN);
}

/// The Earth's part of the gravity near it, compared with the Sun's and the Moon's, as the
/// original counts it: its own acceleration divided by the sum of all.
fn share(radius: f64) -> f64 {
    let pull = |name: &str, distance: f64| {
        orbiter_core::bodies::find(name)
            .map_or(0.0, |body| body.mu() / distance.powi(2))
    };
    let own = pull("Earth", radius);
    own / (own
        + pull("Sun", orbiter_core::constants::ASTRONOMICAL_UNIT)
        + pull("Moon", 3.844e8))
}

/// The usual display: graph and lists.
pub fn screen() -> Canvas {
    let [ship, station] = [flight::ship(), flight::station()].map(Elements::from);
    glass::screen(BUTTONS, |g| {
        header(g, "SHP");
        let graph = Graph {
            center: DVec2::splat(SCREEN / 2.0),
            plane: Plane::of(&ship),
            scale: SCREEN * 4.0 / 9.0 / ship.highest().max(station.highest()),
            width: 0.7,
        };
        graph.surface(g);
        graph.orbit(g, &ship, GREEN);
        graph.orbit(g, &station, YELLOW);
        g.text(v(CW / 2.0, 1.5 * CH), "--OSC.EL.--", GREEN);
        g.lines(v(CW / 2.0, 2.5 * CH), list(&ship, true), GREEN);
        g.text(v(RIGHT, 1.5 * CH), "----ISS----", YELLOW);
        g.lines(v(RIGHT, 2.5 * CH), list(&station, true), YELLOW);
        footer(g, share(ship.radius()));
        marks(g);
        g.mark(1, v(14.4 * CW, 1.0 + CH / 2.0));
        g.mark(2, v(SCREEN - 16.4 * CW, 1.0 + CH / 2.0));
        g.mark(12, v(RIGHT - 1.4 * CW, 2.0 * CH));
        g.mark(13, v(SCREEN / 2.0 + 4.8 * CW, SCREEN - CH));
    })
}

/// Callouts 3 to 11, at the lines of the list they explain.
fn marks(g: &mut Glass) {
    let lines = [0.5, 3.0, 5.0, 7.0, 9.0, 10.5, 12.5, 14.5, 16.5];
    for (number, line) in (3..).zip(lines) {
        g.mark(number, v(13.0 * CW, (line + 3.0) * CH));
    }
}

/// The graph alone, of a ship in an orbit where every mark is in a place of its own.
pub fn graph() -> Canvas {
    let ship = Elements::from(flight::ship());
    let ship = Elements {
        a: 1.05e7,
        e: 0.32,
        inclination: 0.5,
        node: 2.6,
        periapsis: 1.9,
        true_anomaly: 2.1,
        ..ship
    };
    glass::screen(BUTTONS, |g| {
        header(g, "SHP");
        let graph = Graph {
            center: DVec2::splat(SCREEN / 2.0),
            plane: Plane::of(&ship),
            scale: SCREEN * 4.0 / 9.0 / ship.highest(),
            width: 1.2,
        };
        graph.surface(g);
        graph.orbit(g, &ship, GREEN);
        footer(g, share(ship.radius()));
        let at = |anomaly: f64, away: f64| {
            let point = graph.place(ship.position_at(anomaly));
            point + (point - graph.center).normalize() * away
        };
        let halfway = graph.center.lerp(at(ship.true_anomaly, 0.0), 0.55);
        g.mark(
            1,
            graph.center + v(0.0, earth().radius * graph.scale - 13.0),
        );
        g.mark(2, at(0.9, 11.0));
        g.mark(3, halfway + v(10.0, 8.0));
        g.mark(4, at(ship.true_anomaly, 11.0));
        g.mark(5, at(0.0, 13.0));
        g.mark(6, at(PI, -14.0));
        g.mark(7, at(-ship.periapsis, 13.0));
        g.mark(8, at(PI - ship.periapsis, 13.0));
        let on_nodes = at(-ship.periapsis, 0.0).lerp(graph.center, 0.5);
        g.mark(9, on_nodes + v(9.0, -9.0));
    })
}

/// The list of a ship that leaves the Earth, and what the graph shows then.
pub fn escape() -> Canvas {
    let lowest = earth().radius + 300e3;
    let excess = 2_950.0_f64;
    let ship = Elements::from(flight::ship());
    let a = -earth().mu() / excess.powi(2);
    let ship = Elements {
        a,
        e: 1.0 - lowest / a,
        inclination: 0.41,
        node: 0.2,
        periapsis: 2.9,
        true_anomaly: 1.9,
        ..ship
    };
    glass::screen(BUTTONS, |g| {
        header(g, "SHP");
        let graph = Graph {
            center: DVec2::splat(SCREEN / 2.0),
            plane: Plane::of(&ship),
            scale: SCREEN * 4.0 / 9.0 / ship.radius().max(2.0 * lowest),
            width: 1.2,
        };
        graph.surface(g);
        let at = |anomaly: f64| graph.place(ship.position_at(anomaly));
        g.stroke(steps(-1.95, 1.95, 96).map(at), GREEN, 1.2, "");
        g.line(graph.center, at(ship.true_anomaly), GREEN);
        g.disc(at(0.0), 3.2, GREEN);
        g.text(v(CW / 2.0, 1.5 * CH), "--OSC.EL.--", GREEN);
        g.lines(v(CW / 2.0, 2.5 * CH), list(&ship, true), GREEN);
        footer(g, share(ship.radius()));
    })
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
