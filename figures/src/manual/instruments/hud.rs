//! Chapter 13: the head-up display in its three modes, over the view that it belongs to.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use orbiter_core::camera;
use orbiter_core::frames::{self, Frame};
use orbiter_core::glam::{DMat3, DQuat, DVec2, DVec3, Vec3Swizzles};
use orbiter_core::hud::{self, Level, OverGround};
use orbiter_core::radio::Channel;

use super::air::{APPROACH, COURSE, way};
use super::flight::{self, State, earth};
use super::glass::{GREEN, callout};
use crate::canvas::{
    Anchor, Canvas, Color, Font, Text, rectangle, ring, steps, unit, v,
};
use crate::instruments::{self, show_glass};
use crate::shapes::{heading, ship};

const SIZE: DVec2 = instruments::WINDOW;
/// Half of the original's angle of view from the top to the bottom of the window.
const APERTURE: f64 = 25.0;
/// The size of a marker: the smallest one that the original uses.
const MARKER: f64 = 20.0;

/// Where the pilot looks: three directions of unit length.
#[derive(Clone, Copy)]
struct View {
    forward: DVec3,
    right: DVec3,
    up: DVec3,
}

impl View {
    /// A view turned by angles in degrees from three axes: first to the right, then up, then
    /// rolled with the right wing down.
    fn turned(axes: [DVec3; 3], [right, up, roll]: [f64; 3]) -> Self {
        let [forward, side, above] = axes;
        let (sin_r, cos_r) = right.to_radians().sin_cos();
        let (sin_u, cos_u) = up.to_radians().sin_cos();
        let (sin, cos) = roll.to_radians().sin_cos();
        let level = forward * cos_r + side * sin_r;
        let across = side * cos_r - forward * sin_r;
        let ahead = level * cos_u + above * sin_u;
        let top = above * cos_u - level * sin_u;
        Self {
            forward: ahead,
            right: across * cos - top * sin,
            up: top * cos + across * sin,
        }
    }

    /// The place of a direction in the window, in points from its middle.
    fn place(&self, direction: DVec3) -> Option<DVec2> {
        let depth = direction.dot(self.forward);
        let scale = SIZE.y / 2.0 / APERTURE.to_radians().tan();
        (depth > 1e-9).then(|| {
            v(direction.dot(self.right), direction.dot(self.up)) * scale / depth
        })
    }

    /// The same view from a position, in the axes of the simulator, where y is up.
    fn camera(&self, position: DVec3, axes: impl Fn(DVec3) -> DVec3) -> camera::View {
        let position = axes(position);
        let axes = [self.right, self.up, self.forward].map(axes);
        camera::View {
            position,
            attitude: DQuat::from_mat3(&DMat3::from_cols_array_2d(
                &axes.map(DVec3::into),
            )),
        }
    }

    /// The direction of a point of the window.
    fn direction(&self, at: DVec2) -> DVec3 {
        let scale = SIZE.y / 2.0 / APERTURE.to_radians().tan();
        (self.forward + self.right * at.x / scale + self.up * at.y / scale).normalize()
    }
}

#[derive(Clone, Copy)]
enum Marker {
    /// Where the velocity points to.
    Along,
    /// Where the velocity comes from.
    Against,
    Target,
}

/// The drawing of a HUD. Positions are points from the middle of the window, y upward.
struct Hud<'a> {
    canvas: &'a mut Canvas,
    middle: DVec2,
}

impl Hud<'_> {
    fn stroke(&mut self, points: impl IntoIterator<Item = DVec2>, width: f64) {
        let middle = self.middle;
        let points = points.into_iter().map(|p| middle + p);
        self.canvas.stroke(points, GREEN, width, "");
    }

    fn text(&mut self, at: DVec2, text: &str, size: f64, anchor: Anchor) {
        let style = Text {
            anchor,
            color: GREEN,
            font: Font::Sans,
            size,
            bold: true,
            ..Text::default()
        };
        self.canvas.text(self.middle + at, text, style);
    }

    fn mark(&mut self, number: u32, at: DVec2) {
        callout(self.canvas, self.middle + at, number);
    }

    fn marker(&mut self, at: DVec2, marker: Marker) {
        let r = MARKER * 0.66;
        match marker {
            Marker::Along => {
                self.stroke(ring(at, r), 1.3);
                self.stroke([at - v(r, 0.0), at + v(r, 0.0)], 1.3);
                self.stroke([at - v(0.0, r), at + v(0.0, r)], 1.3);
            }
            Marker::Against => {
                self.stroke(ring(at, r), 1.3);
                self.canvas.disc(self.middle + at, r * 0.18, GREEN);
            }
            Marker::Target => {
                let [a, b, c, d] = rectangle(at - v(r, r), at + v(r, r));
                self.stroke([a, b, c, d, a], 1.3);
            }
        }
    }

    /// The triangle that shows the way to a marker outside of the window.
    fn arrow(&mut self, at: DVec2, toward: DVec2, text: &str) {
        let (long, wide) = (toward * MARKER * 0.9, toward.perp() * MARKER * 0.3);
        self.stroke([at + long, at + wide, at - wide, at + long], 1.3);
        self.text(at - long * 0.6, text, 7.5, Anchor::Center);
    }

    /// The nose of the ship.
    fn center(&mut self) {
        for side in [-1.0, 1.0] {
            let bar = [v(side * MARKER, 0.0), v(side * MARKER * 0.35, 0.0)];
            self.stroke(bar, 1.5);
        }
        let low = -MARKER * 0.46;
        let half = MARKER * 0.42;
        self.stroke([v(-half, low), v(0.0, 0.0), v(half, low)], 1.5);
    }
}

/// The part of the window in which something is, column by column or row by row: from the
/// lower or left edge to where `inside` ends.
fn covered(size: DVec2, rows: bool, inside: impl Fn(DVec2) -> bool) -> Vec<DVec2> {
    let (along, across) = if rows {
        (size.y / 2.0, size.x / 2.0)
    } else {
        (size.x / 2.0, size.y / 2.0)
    };
    let point = |a: f64, b: f64| if rows { v(b, a) } else { v(a, b) };
    let edge = |a: f64| {
        let (mut low, mut high) = (-across, across);
        for _ in 0..40 {
            let middle = f64::midpoint(low, high);
            if inside(point(a, middle)) {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    };
    steps(-along, along, 60)
        .map(|a| point(a, edge(a)))
        .collect()
}

/// The planet or the ground with its edge.
fn land(c: &mut Canvas, middle: DVec2, size: DVec2, edge: &[DVec2], rows: bool) {
    let half = size / 2.0;
    let corners = if rows {
        [v(-half.x, half.y), -half]
    } else {
        [v(half.x, -half.y), -half]
    };
    let area = edge.iter().copied().chain(corners).map(|p| middle + p);
    c.fill(area, Color::Planet, 0.32);
    c.stroke(edge.iter().map(|p| middle + p), Color::Planet, 1.4, "");
}

fn window() -> Canvas {
    let mut c = Canvas::points(SIZE.x, SIZE.y);
    c.panel(DVec2::ZERO, SIZE, Color::Glass, Color::Glass);
    c
}

/// Forward, right and up of a ship that points along its velocity with the orbit's normal
/// above it, as the prograde autopilot turns it.
fn prograde(state: State) -> [DVec3; 3] {
    let forward = state.velocity.normalize();
    let up = state.normal();
    [forward, forward.cross(up), up]
}

/// Whether a direction hits the Earth.
fn on_earth(state: State, direction: DVec3) -> bool {
    let down = -state.position.normalize();
    direction.angle_between(down) < (earth().radius / state.position.length()).asin()
}

pub fn orbit() -> Canvas {
    let state = flight::ship();
    let axes = prograde(state);
    let view = View::turned(axes, [-6.0, 5.0, 8.0]);
    let [along, ..] = axes;
    let mut c = window();
    let middle = SIZE / 2.0;
    let edge = covered(SIZE, true, |at| on_earth(state, view.direction(at)));
    land(&mut c, middle, SIZE, &edge, true);

    let glass = instruments::glass(view.camera(state.position, Vec3Swizzles::xzy));
    show_glass(&mut c, &hud::orbit(&glass, state.into(), "Earth"));
    let mut hud = Hud {
        canvas: &mut c,
        middle,
    };
    let ahead = view.place(along).expect("the marker is in the window");
    for (number, at) in [
        (1, v(48.0, 140.0)),
        (2, v(-146.0, 116.0)),
        (3, v(146.0, 116.0)),
        (4, ahead + v(0.0, -22.0)),
        (5, v(-14.0, -22.0)),
        (6, v(-100.0, -12.0)),
        (7, v(88.0, -14.0)),
        (8, v(55.0, 91.0)),
        (9, v(-168.0, -100.0)),
    ] {
        hud.mark(number, at);
    }
    c
}

pub fn surface() -> Canvas {
    let a = &APPROACH;
    let radius = earth().radius;
    // North, east and up at the ship.
    let level = |bearing: f64, up: f64| {
        let (bearing, up) = (bearing.to_radians(), up.to_radians());
        DVec3::new(up.cos() * bearing.cos(), up.cos() * bearing.sin(), up.sin())
    };
    let axes = [
        level(a.heading, 0.0),
        level(a.heading + 90.0, 0.0),
        DVec3::Z,
    ];
    let view = View::turned(axes, [0.0, a.pitch, -a.bank]);
    let mut c = window();
    let middle = SIZE / 2.0;
    let dip = (radius / (radius + a.altitude)).acos();
    let edge = covered(SIZE, false, |at| view.direction(at).z < -dip.sin());
    land(&mut c, middle, SIZE, &edge, false);

    // The runway, a flat rectangle that begins at the threshold.
    let [distance, bearing] = way(a.place, super::air::THRESHOLD);
    let start = level(bearing, 0.0) * distance - DVec3::Z * a.altitude;
    let (ahead, side) = (level(COURSE, 0.0), level(COURSE + 90.0, 0.0));
    let corners = [(0.0, -46.0), (0.0, 46.0), (5_131.0, 46.0), (5_131.0, -46.0)]
        .map(|(far, wide)| view.place(start + ahead * far + side * wide));
    let corners = corners.into_iter().flatten().map(|p| middle + p);
    c.fill(corners.collect::<Vec<_>>(), Color::Paper, 0.9);

    // In the simulator, x is east, y is up and z is north here.
    let climb = (a.vertical_speed / a.true_airspeed).asin().to_degrees();
    let flight = level(a.heading, climb);
    let horizon = frames::Place {
        longitude: 0.0,
        latitude: 0.0,
        radius,
    };
    let ship = OverGround {
        level: Level::of_horizon(horizon, horizon.horizon().rotation.inverse()),
        altitude: a.altitude,
        velocity: a.true_airspeed * flight.yzx(),
        height: a.altitude,
        has_air: true,
        base: Some(bearing.to_radians()),
    };
    let glass = instruments::glass(view.camera(DVec3::ZERO, Vec3Swizzles::yzx));
    show_glass(&mut c, &hud::surface(&glass, ship, "Earth"));

    let mut hud = Hud {
        canvas: &mut c,
        middle,
    };
    let velocity = view.place(flight).expect("the marker is in the window");
    let runway = view.place(start).expect("the runway is ahead");
    for (number, at) in [
        (1, v(-46.0, 140.0)),
        (2, v(-146.0, 116.0)),
        (3, v(128.0, 116.0)),
        (4, v(-102.0, 114.0)),
        (5, v(64.0, 22.0)),
        (6, v(57.0, 62.0)),
        (7, velocity + v(20.0, -14.0)),
        (8, runway + v(-15.0, 8.0)),
        (9, v(-34.0, 10.0)),
    ] {
        hud.mark(number, at);
    }
    c
}

pub fn docking() -> Canvas {
    // The port is at the origin, the approach path goes along -y, "up" is z.
    let nose = DVec3::new(16.0, -232.0, -13.0);
    let velocity = DVec3::new(-0.2, 1.1, 0.4);
    let view = View::turned([DVec3::Y, DVec3::X, DVec3::Z], [-8.0, 12.0, -5.0]);
    let mut c = window();
    let middle = SIZE / 2.0;
    let place = |point: DVec3| view.place(point - nose);
    // The station: modules, a truss and its solar panels, as flat shapes.
    let mut plate = |[west, east]: [f64; 2], y: f64, [low, high]: [f64; 2], opacity| {
        let corners = [(west, low), (east, low), (east, high), (west, high)]
            .map(|(x, z)| place(DVec3::new(x, y, z)));
        let corners: Vec<_> =
            corners.into_iter().flatten().map(|p| middle + p).collect();
        c.fill(corners, Color::Neutral, opacity);
    };
    for x in [-48.0, -33.0, 23.0, 38.0] {
        plate([x, x + 10.0], 26.0, [-31.0, 3.0], 0.3);
        plate([x, x + 10.0], 26.0, [7.0, 41.0], 0.3);
    }
    plate([-46.0, 46.0], 24.0, [3.0, 7.0], 0.5);
    plate([-15.0, 15.0], 20.0, [-2.2, 2.2], 0.5);
    plate([-2.2, 2.2], 1.0, [-2.2, 2.2], 0.8);

    // The same in the axes of the simulator, where y is up. The port looks at the ship.
    let port = Frame {
        origin: -nose.xzy(),
        rotation: DQuat::from_rotation_y(PI),
    };
    let station = DVec3::new(0.0, 22.0, 0.0) - nose;
    let target = hud::Target {
        name: "ISS",
        signal: "IDS D-02 ISS",
        way: station.xzy(),
        velocity: velocity.xzy(),
        port: Some(port),
    };
    let receiver = Channel::new(2).map(|channel| (1, channel));
    let glass = instruments::glass(view.camera(DVec3::ZERO, Vec3Swizzles::xzy));
    show_glass(&mut c, &hud::docking(&glass, receiver, Some(target)));

    let target = view.place(station).expect("the station is ahead");
    let ahead = view.place(velocity).expect("the marker is in the window");
    let mut hud = Hud {
        canvas: &mut c,
        middle,
    };
    for (number, at) in [
        (1, v(70.0, 140.0)),
        (2, v(62.0, 130.0)),
        (3, target + v(20.0, 8.0)),
        (4, target + v(23.0, -13.0)),
        (5, ahead + v(-17.0, 0.0)),
        (6, ahead + v(17.0, -12.0)),
        (7, v(-172.0, 40.0)),
        (8, v(0.0, -20.0)),
    ] {
        hud.mark(number, at);
    }
    c
}

/// All symbols with their names.
pub fn symbols() -> Canvas {
    let mut c = Canvas::points(440.0, 236.0);
    let names = [
        ["flight direction:", "prograde"],
        ["opposite direction:", "retrograde"],
        ["target", "(docking mode)"],
        ["prograde is", "over there"],
        ["the target ISS", "is over there"],
        ["the ship's nose", ""],
        ["10° above", "the plane"],
        ["10° below", "the plane"],
    ];
    for (name, n) in names.into_iter().zip(0..8) {
        let column = f64::from(n % 4);
        let row = f64::from(n / 4);
        let middle = v(56.0 + 109.5 * column, 194.0 - 118.0 * row);
        c.panel(
            middle - v(48.0, 30.0),
            middle + v(48.0, 30.0),
            Color::Glass,
            Color::Glass,
        );
        let mut hud = Hud {
            canvas: &mut c,
            middle,
        };
        match n {
            0 => hud.marker(DVec2::ZERO, Marker::Along),
            1 => hud.marker(DVec2::ZERO, Marker::Against),
            2 => hud.marker(DVec2::ZERO, Marker::Target),
            3 => hud.arrow(DVec2::ZERO, unit(0.6), "PG"),
            4 => hud.arrow(DVec2::ZERO, unit(0.6), "ISS"),
            5 => hud.center(),
            _ => {
                let up = if n == 6 { 1.0 } else { -1.0 };
                let label = if n == 6 { "+10" } else { "−10" };
                hud.text(DVec2::ZERO, label, 7.5, Anchor::Center);
                for side in [-1.0, 1.0] {
                    let end = v(side * 40.0, 0.0);
                    hud.stroke([end - v(0.0, up * 4.0), end], 1.3);
                    let parts: &[[f64; 2]] = if n == 6 {
                        &[[1.0, 0.25]]
                    } else {
                        &[[1.0, 0.75], [0.5, 0.25]]
                    };
                    for part in parts {
                        hud.stroke(part.map(|share| end * share), 1.3);
                    }
                }
            }
        }
        for (line, below) in name.into_iter().zip([41.0, 55.0]) {
            if !line.is_empty() {
                let at = middle - v(0.0, below);
                c.note(at, line, Anchor::Center, Color::Neutral);
            }
        }
    }
    c
}

/// The angles of the ribbon in space, seen from the side of the orbit's normal.
pub fn azimuth() -> Canvas {
    let mut c = Canvas::points(440.0, 226.0);
    let center = v(-90.0, 113.0);
    c.disc(center, 142.0, Color::Planet);
    let at = v(232.0, 113.0);
    let radius = at.x - center.x;
    let orbit = steps(-0.33, 0.33, 64).map(|a| center + unit(a) * radius);
    c.stroke(orbit, Color::Orbit, 1.6, "");
    c.stroke(ring(at, 62.0), Color::Faint, 1.0, "");
    for tick in (0..36).map(|n| f64::from(n) * TAU / 36.0) {
        c.stroke(
            [at + unit(tick) * 58.0, at + unit(tick) * 62.0],
            Color::Neutral,
            1.0,
            "",
        );
    }
    for (angle, text, anchor) in [
        (FRAC_PI_2, "0 prograde", Anchor::Left),
        (0.0, "90 away from the planet", Anchor::Left),
        (-FRAC_PI_2, "180 retrograde", Anchor::Left),
        (PI, "270 toward the planet", Anchor::Right),
    ] {
        let way = unit(angle);
        c.arrow(at + way * 20.0, at + way * 56.0, Color::Motion);
        let aside = v(6.0 * way.y.abs(), 0.0);
        c.note(at + way * 70.0 + aside, text, anchor, Color::Neutral);
    }
    ship(&mut c, at, FRAC_PI_2, 26.0, Color::Orbit);
    c.note(v(8.0, 150.0), "planet", Anchor::Left, Color::Neutral);
    c
}

/// The view ahead under the prograde and the retrograde autopilot.
pub fn attitudes() -> Canvas {
    let state = flight::ship();
    let [along, away, normal] = prograde(state);
    let mut c = Canvas::points(440.0, 180.0);
    let size = v(206.0, 140.0);
    for (name, axes, marker, x) in [
        ("prograde", [along, away, normal], Marker::Along, 107.0),
        (
            "retrograde",
            [-along, -away, normal],
            Marker::Against,
            333.0,
        ),
    ] {
        let view = View::turned(axes, [0.0; 3]);
        let middle = v(x, 74.0);
        c.panel(
            middle - size / 2.0,
            middle + size / 2.0,
            Color::Glass,
            Color::Glass,
        );
        // The same view on a smaller window.
        let zoom = SIZE.y / size.y;
        let left = view.forward.dot(along) > 0.0;
        let mirror = if left { v(1.0, 1.0) } else { v(-1.0, 1.0) };
        let edge = covered(size, true, |at| {
            on_earth(state, view.direction(at * mirror * zoom))
        });
        let half = size / 2.0;
        let corners = [v(-half.x, half.y), -half];
        let area = edge.iter().copied().chain(corners);
        c.fill(area.map(|p| middle + p * mirror), Color::Planet, 0.4);
        c.stroke(
            edge.iter().map(|p| middle + *p * mirror),
            Color::Planet,
            1.4,
            "",
        );
        let mut hud = Hud {
            canvas: &mut c,
            middle,
        };
        hud.marker(DVec2::ZERO, marker);
        hud.stroke([v(-70.0, 0.0), v(-16.0, 0.0)], 1.2);
        hud.stroke([v(16.0, 0.0), v(70.0, 0.0)], 1.2);
        heading(&mut c, v(x, 164.0), name);
    }
    c
}
