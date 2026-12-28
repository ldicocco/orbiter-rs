//! Chapter 18: turning the orbit into the target's plane, and meeting the target in it.

use std::f64::consts::{PI, TAU};

use orbiter_core::glam::{DVec2, DVec3};

use super::flight::{self, Elements, Plane, State};
use super::glass::{self, CH, CW, GREEN, GREY, YELLOW, four, number};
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

/// One of the two lines about a node.
struct Node {
    name: &'static str,
    /// The direction of the burn.
    burn: &'static str,
    angle: f64,
    time: f64,
    delta_v: f64,
}

/// The nodes of the ship's orbit with the target's plane, the next one first.
fn nodes(ship: &Elements, target: &Elements) -> [Node; 2] {
    let (own, other) = (ship.normal(), target.normal());
    let relative = own.dot(other).clamp(-1.0, 1.0).acos();
    let ascending = other.cross(own).normalize();
    let outward = ship.position().normalize();
    let to_node = outward
        .cross(ascending)
        .dot(own)
        .atan2(outward.dot(ascending))
        .rem_euclid(TAU);
    let node = |name, burn, angle: f64| {
        let anomaly = ship.true_anomaly + angle;
        Node {
            name,
            burn,
            angle: angle.to_degrees(),
            time: ship.time_to(anomaly),
            delta_v: ship.speed_at(anomaly) * relative,
        }
    };
    let both = [
        node("AN", "NML-", to_node),
        node("DN", "NML+", (to_node + PI).rem_euclid(TAU)),
    ];
    if both[0].time < both[1].time {
        both
    } else {
        let [first, second] = both;
        [second, first]
    }
}

pub fn align() -> Canvas {
    let labels = ["REF", "AR", "TGT", "ELS", "MOD", "", "", "", "", "", "", ""];
    let [ship, target] = [before(), flight::station()].map(Elements::from);
    glass::screen(labels, |g| {
        let x = CW / 2.0;
        g.title("Align plane");
        for (text, column, row, color) in [
            ("Ref", 13.5, 0.0, GREY),
            ("Earth", 17.0, 0.0, GREEN),
            ("Auto", 0.5, 1.0, GREY),
            ("Orbit", 5.0, 1.0, GREEN),
            ("Tgt", 13.5, 1.0, GREY),
            ("ISS", 17.0, 1.0, GREEN),
        ] {
            g.text(v(column * CW, 1.0 + row * CH), text, color);
        }
        let mut y = 1.0 + 2.5 * CH;
        g.text(v(x, y), "Current     Target      Relative", GREEN);
        y += CH + 1.0;
        for (from, to) in [(0.0, 11.0), (12.0, 23.0), (24.0, 36.0)] {
            g.thin(v(x + from * CW, y), v(x + to * CW, y), Color::Frame);
        }
        y += 1.0;
        let relative = ship.normal().angle_between(target.normal()).to_degrees();
        let angles = |name: &str, own: f64, other: f64| {
            let [own, other] = [own, other].map(f64::to_degrees);
            format!("{name} {own:6.2}° {name} {other:6.2}°")
        };
        let first = angles("Inc", ship.inclination, target.inclination);
        let second = angles("LAN", ship.node, target.node);
        g.text(v(x, y), &format!("{first} RInc {relative:6.2}°"), GREEN);
        g.text(v(x, y + CH), &format!("{second} R  +0.000°/s"), GREEN);
        y += 3.0 * CH;
        g.text(v(x, y), "Node encounter", GREEN);
        g.text(v(x + 3.0 * CW, y + CH), "dA[°] TtN[s]", GREEN);
        y += 2.0 * CH + 1.0;
        for (from, to) in [(3.0, 8.0), (9.0, 15.0)] {
            g.thin(v(x + from * CW, y), v(x + to * CW, y), Color::Frame);
        }
        y += 1.0;
        let nodes = nodes(&ship, &target);
        let lines = nodes
            .iter()
            .map(|n| format!("{}{:6.1}{}", n.name, n.angle, number(n.time, 3)));
        g.lines(v(x, y), lines, GREEN);

        y = SCREEN - 4.5 * CH;
        let thrust = four(THRUST);
        g.text(v(x, y), &format!("Thrust [{}N]", thrust.trim()), GREEN);
        g.text(
            v(x + 4.0 * CW, y + CH),
            "Dir   dV[m/s]  BT[s]   TtB[s]",
            GREEN,
        );
        y += 2.0 * CH + 1.0;
        for (from, to) in [(4.0, 8.0), (10.0, 17.0), (19.0, 25.0), (27.0, 33.0)] {
            g.thin(v(x + from * CW, y), v(x + to * CW, y), Color::Frame);
        }
        y += 1.0;
        for (node, row) in nodes.iter().zip([0.0, 1.0]) {
            let burn = node.delta_v / (THRUST / MASS);
            let columns = [
                (
                    0.0,
                    format!("{}  {} {}", node.name, node.burn, four(node.delta_v)),
                ),
                (18.0, number(burn, 3)),
                (26.0, number(node.time - burn / 2.0, 3)),
            ];
            for (column, text) in columns {
                g.text(v(x + column * CW, y + row * CH), &text, GREEN);
            }
        }

        let radius = SCREEN * 0.25;
        let center = v(SCREEN - radius - 2.0 * CW, SCREEN * 0.55);
        let plane = Plane::of(&ship);
        let on_screen = |direction: DVec3, r: f64| {
            let p = plane.place(direction).normalize() * r;
            center + v(p.x, -p.y)
        };
        g.circle(center, radius, GREEN, 1.1);
        let ascending = target.normal().cross(ship.normal()).normalize();
        g.line(
            on_screen(ascending, radius),
            on_screen(-ascending, radius),
            YELLOW,
        );
        let mut letter = |direction: DVec3, text: &str, color: Color| {
            let at = on_screen(direction, radius * 1.13);
            g.small(at, text, Anchor::Center, color);
        };
        letter(ascending, "AN", YELLOW);
        letter(-ascending, "DN", YELLOW);
        letter(ship.position(), "P", GREEN);
        g.line(center, on_screen(ship.position(), radius), GREEN);
        for (mark, at) in [
            (1, v(23.5 * CW, 7.0)),
            (2, v(11.6 * CW, 1.6 * CH)),
            (3, v(38.4 * CW, 4.3 * CH)),
            (4, v(17.0 * CW, 9.0 * CH)),
            (5, on_screen(ship.position(), radius * 0.6) + v(-9.0, 4.0)),
            (6, on_screen(-ascending, radius * 0.6) + v(6.0, -9.0)),
            (7, v(17.8 * CW, SCREEN - 4.0 * CH)),
            (8, v(36.5 * CW, SCREEN - 1.4 * CH)),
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

/// A window of the ship and the target at the reference axis.
struct Visits {
    ship: [f64; 2],
    target: [f64; 2],
}

impl Visits {
    /// Times until the first visit and between visits, at an angle from the ship's
    /// periapsis.
    fn at(axis: f64, ship: &Elements, target: &Elements) -> Self {
        let shift = target.longitude_of_periapsis() - ship.longitude_of_periapsis();
        Self {
            ship: [ship.time_to(axis), ship.period()],
            target: [target.time_to(axis - shift), target.period()],
        }
    }

    fn time([first, period]: [f64; 2], visit: i32) -> f64 {
        first + f64::from(visit) * period
    }

    /// The pair of visits that are closest in time, and the difference.
    fn best(&self, rows: i32) -> (i32, i32, f64) {
        (0..rows)
            .flat_map(|own| (0..rows).map(move |other| (own, other)))
            .map(|(own, other)| {
                let gap = Self::time(self.ship, own) - Self::time(self.target, other);
                (own, other, gap.abs())
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .expect("there are visits")
    }
}

const ROWS: i32 = 5;

pub fn sync() -> Canvas {
    let labels = ["TGT", "MOD", "LEN", "R-", "R+", "", "", "", "", "", "", ""];
    let states = [flight::ship(), flight::station()];
    let [ship, target] = states.map(Elements::from);
    glass::screen(labels, |g| {
        let center = DVec2::splat(SCREEN / 2.0);
        let size = SCREEN * 4.0 / 9.0;
        let plane = Plane::of(&ship);
        let scale = size / ship.highest().max(target.highest());
        let place = |point: DVec3| {
            let p = plane.place(point) * scale;
            center + v(p.x, -p.y)
        };
        for (orbit, color) in [(&ship, Color::Frame), (&target, Color::Sun)] {
            let curve = steps(0.0, TAU, 128).map(|a| place(orbit.position_at(a)));
            g.stroke(curve, color, 0.8, "");
            g.stroke([center, place(orbit.position())], color, 0.9, "");
        }
        let axis = place(ship.position_at(0.0)) - center;
        g.line(center, center + axis.normalize() * size, GREEN);

        g.title("Sync Orbit: ISS");
        let visits = Visits::at(0.0, &ship, &target);
        let (own, other, gap) = visits.best(ROWS);
        let ahead = target.true_longitude() - ship.true_longitude();
        let ahead = (ahead + PI).rem_euclid(TAU) - PI;
        let apart = states[0].position.distance(states[1].position);
        let speed = states[0].velocity.distance(states[1].velocity);
        let x = CW / 2.0;
        let rows = [
            (0.0, "Ref: Sh periapsis".to_owned()),
            (1.0, format!("RAnm{:7.2}°", 0.0)),
            (2.5, format!("DLng{:7.2}°", ahead.to_degrees())),
            (3.5, format!("Dist{}", four(apart))),
            (4.5, format!("RVel{}", four(speed))),
            (5.5, format!("DTmin{}", four(gap))),
        ];
        for (row, text) in rows {
            g.text(v(x, 1.0 + (1.5 + row) * CH), &text, GREEN);
        }
        let relative = ship.normal().angle_between(target.normal()).to_degrees();
        let bottom = v(x, SCREEN - 1.5 * CH);
        g.text(bottom, &format!("RInc{relative:7.2}°"), GREEN);

        let left = SCREEN - 16.5 * CW;
        g.text(v(left, 1.0 + 1.5 * CH), "Ob Sh-ToR Tg-ToR", GREEN);
        for visit in 0..ROWS {
            let y = 1.0 + (2.5 + f64::from(visit)) * CH;
            let color = |best: i32| if visit == best { YELLOW } else { GREEN };
            g.text(v(left, y), &format!("{visit:2}"), GREEN);
            let times = [
                (2.0, Visits::time(visits.ship, visit), color(own)),
                (9.0, Visits::time(visits.target, visit), color(other)),
            ];
            for (column, time, color) in times {
                g.text(v(left + column * CW, y), &four(time), color);
            }
        }
        for (mark, at) in [
            (1, v(20.0 * CW, 2.0 * CH)),
            (2, v(14.3 * CW, 3.1 * CH)),
            (3, v(14.3 * CW, 4.6 * CH)),
            (4, v(14.3 * CW, 6.1 * CH)),
            (5, v(14.3 * CW, 7.6 * CH)),
            (6, v(31.5 * CW, 8.4 * CH)),
            (7, v(14.3 * CW, SCREEN - CH)),
            (8, center + axis * 0.5 + v(-12.0, 0.0)),
            (
                9,
                center + (place(ship.position()) - center) * 0.6 + v(12.0, 0.0),
            ),
            (
                10,
                center + (place(target.position()) - center) * 0.75 + v(-1.0, 14.0),
            ),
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
    // Where the site's circle meets the plane: sin(east) = tan(latitude) / tan(i).
    let east = (latitude.tan() / inclination.tan()).asin();
    let site = view.place(sphere(east - 1.1, latitude));
    let [ascending, descending] =
        [east, PI - east].map(|at| view.place(sphere(at, latitude)));
    c.dot(ascending, Color::Motion);
    c.note(
        ascending + v(0.34, 0.1),
        "AN: first launch window",
        Anchor::Left,
        Color::Motion,
    );
    c.stroke(ring(descending, c.pt(3.0)), Color::Motion, 1.2, "");
    c.note(v(-1.45, 1.35), "DN (behind):", Anchor::Right, Color::Motion);
    c.note(
        v(-1.45, 1.08),
        "second window",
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
