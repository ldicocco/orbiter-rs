//! Frames and turns.

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::bodies::find;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DVec2, DVec3, Vec3Swizzles};

use crate::canvas::{Anchor, Canvas, Color, ring, steps, unit, v};
use crate::orbit::Projection;
use crate::shapes::{heading, planet, ship_side, sun};

/// Three axes from a point, each with its name.
fn axes(c: &mut Canvas, at: DVec2, ends: [DVec2; 3], names: [&str; 3], color: Color) {
    for (end, name) in ends.into_iter().zip(names) {
        c.arrow(at, at + end, color);
        let beyond = at + end + end.normalize() * c.pt(12.0);
        c.label(beyond, name, Anchor::Center, color);
    }
}

pub fn hands() -> Canvas {
    let mut c = Canvas::new(v(-1.6, -1.55), v(7.2, 3.6), 84.0);
    let [right, left] = [DVec2::ZERO, v(4.0, 0.0)];
    let names = ["𝑥", "𝑦", "𝑧"];
    let toward = v(-0.62, -0.62);
    axes(
        &mut c,
        right,
        [v(1.3, 0.0), v(0.0, 1.3), toward],
        names,
        Color::Frame,
    );
    axes(
        &mut c,
        left,
        [v(1.3, 0.0), v(0.0, 1.3), -toward],
        names,
        Color::Motion,
    );
    for (at, color) in [(right, Color::Frame), (left, Color::Motion)] {
        c.turn(at, 0.42, [0.12, FRAC_PI_2 - 0.12], color);
        c.dot(at, color);
    }
    heading(&mut c, right + v(0.1, 1.8), "right-handed");
    heading(&mut c, left + v(0.1, 1.8), "left-handed");
    c.note(
        right + v(0.1, -1.05),
        "𝑧 comes out of the page",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        left + v(0.1, -1.05),
        "𝑧 goes into the page",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        right + v(0.1, -1.3),
        "Bevy, textbooks",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        left + v(0.1, -1.3),
        "Orbiter, Direct3D",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn frames() -> Canvas {
    let mut c = Canvas::new(v(-1.2, -1.5), v(7.6, 4.7), 78.0);
    let global = v(-0.4, -0.5);
    sun(&mut c, global, 0.22);
    axes(
        &mut c,
        global,
        [v(0.95, 0.0), v(0.0, 0.95), v(0.0, 0.0)],
        ["𝑥", "𝑧", ""],
        Color::Neutral,
    );
    c.note(
        global + v(0.1, -0.62),
        "global (ecliptic)",
        Anchor::Center,
        Color::Neutral,
    );
    let center = v(3.5, 0.0);
    planet(&mut c, center, 1.15, 2.9);
    let turned = unit(0.35);
    axes(
        &mut c,
        center,
        [turned * 0.85, turned.perp() * 0.85, DVec2::ZERO],
        ["", "", ""],
        Color::Frame,
    );
    c.note(
        center + v(0.0, -1.35),
        "planet: turns with the ground",
        Anchor::Center,
        Color::Frame,
    );
    let up = unit(0.95);
    let at = center + up * 2.0;
    let on_ground = center + up * 1.15;
    axes(
        &mut c,
        on_ground,
        [up * 0.6, -up.perp() * 0.6, DVec2::ZERO],
        ["up", "", ""],
        Color::Orbit,
    );
    c.note(
        on_ground + v(0.65, -0.18),
        "horizon",
        Anchor::Left,
        Color::Orbit,
    );
    let nose = up.to_angle() + 0.75;
    ship_side(&mut c, at + v(-0.3, 0.45), nose, 62.0, Color::Neutral);
    let forward = unit(nose);
    let ship_at = at + v(-0.3, 0.45);
    axes(
        &mut c,
        ship_at,
        [forward * 0.75, -forward.perp() * 0.6, DVec2::ZERO],
        ["𝑧", "𝑦", ""],
        Color::Motion,
    );
    c.note(
        ship_at + v(-0.55, 0.1),
        "ship",
        Anchor::Right,
        Color::Motion,
    );
    c
}

pub fn rotation_sign() -> Canvas {
    let mut c = Canvas::new(v(-1.45, -1.7), v(9.3, 3.2), 62.0);
    // In a left-handed frame with z toward the reader, x and y are drawn so that the
    // formula, which turns x toward y, goes clockwise.
    for (at, [from, to], names, color) in [
        (0.0, [0.0, 1.22], ["𝑥", "𝑦"], Color::Frame),
        (
            3.2,
            [FRAC_PI_2, FRAC_PI_2 - 1.22],
            ["𝑦", "𝑥"],
            Color::Motion,
        ),
        (6.4, [0.35, 0.35 + 1.22], ["𝑦", "𝑥"], Color::Orbit),
    ] {
        let at = v(at, 0.0);
        c.circle(at, 0.95, Color::Faint);
        for (axis, name) in [v(1.12, 0.0), v(0.0, 1.12)].into_iter().zip(names) {
            c.line(at, at + axis, Color::Faint);
            c.label(at + axis * 1.14, name, Anchor::Center, Color::Neutral);
        }
        c.arrow(at, at + unit(from) * 0.95, Color::Neutral);
        c.arrow(at, at + unit(to) * 0.95, color);
        c.turn(at, 0.55, [from, to], color);
        // An axis that comes out of the page is a point in a circle.
        c.disc(at, 0.1, Color::Neutral);
        c.disc(at, 0.07, Color::Paper);
        c.dot(at, Color::Neutral);
    }
    for (x, lines, color) in [
        (
            0.0,
            ["right-handed axes,", "textbook formula"],
            Color::Frame,
        ),
        (
            3.2,
            ["left-handed axes,", "textbook formula"],
            Color::Motion,
        ),
        (
            6.4,
            ["left-handed axes,", "Orbiter's formula"],
            Color::Orbit,
        ),
    ] {
        for (line, y) in lines.into_iter().zip([-1.24, -1.48]) {
            c.note(v(x, y), line, Anchor::Center, color);
        }
    }
    c
}

/// A point in the coordinates of a turned and shifted frame, and in those of its parent.
pub fn columns() -> Canvas {
    let mut c = Canvas::new(v(-0.6, -0.65), v(6.6, 4.1), 80.0);
    axes(
        &mut c,
        DVec2::ZERO,
        [v(5.4, 0.0), v(0.0, 3.0), DVec2::ZERO],
        ["𝑥", "𝑦", ""],
        Color::Neutral,
    );
    let origin = v(2.0, 0.7);
    let first = unit(0.5);
    let [x, y] = [2.1, 1.2];
    let corner = origin + first * x;
    let point = corner + first.perp() * y;
    c.arrow(DVec2::ZERO, origin, Color::Neutral);
    c.label(v(0.95, 0.62), "𝐨", Anchor::Center, Color::Neutral);
    c.dashed(origin, origin + first * 3.0, Color::Frame);
    c.dashed(origin, origin + first.perp() * 2.0, Color::Frame);
    c.arrow(origin, origin + first, Color::Frame);
    c.arrow(origin, origin + first.perp(), Color::Frame);
    c.label(
        origin + first * 0.75 - first.perp() * 0.22,
        "𝐜_{1}",
        Anchor::Center,
        Color::Frame,
    );
    c.label(
        origin + first.perp() * 1.02 - first * 0.24,
        "𝐜_{2}",
        Anchor::Center,
        Color::Frame,
    );
    c.stroke([origin, corner], Color::Motion, 3.4, "");
    c.stroke([corner, point], Color::Motion, 3.4, "");
    c.arrow(origin, origin + first, Color::Frame);
    c.label(
        origin + first * 1.55 - first.perp() * 0.22,
        "𝑥′ = 2.1",
        Anchor::Left,
        Color::Motion,
    );
    c.label(
        corner + first.perp() * 0.6 + first * 0.12,
        "𝑦′ = 1.2",
        Anchor::Left,
        Color::Motion,
    );
    c.arrow(DVec2::ZERO, point, Color::Orbit);
    c.dot(point, Color::Orbit);
    c.label(
        point + v(-0.12, 0.2),
        "𝐩 = 𝐨 + 𝑥′ 𝐜_{1} + 𝑦′ 𝐜_{2}",
        Anchor::Center,
        Color::Orbit,
    );
    c.dashed(point, v(point.x, 0.0), Color::Orbit);
    c.dashed(point, v(0.0, point.y), Color::Orbit);
    for (at, value) in [(v(point.x, -0.2), point.x), (v(-0.32, point.y), point.y)] {
        c.note(at, &format!("{value:.2}"), Anchor::Center, Color::Orbit);
    }
    c
}

/// A view of a globe in the frame of a planet: y is up, and z is where a textbook has y.
struct Globe {
    view: Projection,
    center: DVec2,
}

impl Globe {
    fn place(&self, point: DVec3) -> DVec2 {
        self.center + self.view.place(point.xzy())
    }

    /// Draws a line on or above the ground, faint where the globe hides it.
    fn line(
        &self,
        c: &mut Canvas,
        points: impl IntoIterator<Item = DVec3>,
        color: Color,
    ) {
        let points: Vec<_> = points.into_iter().collect();
        let hidden = |p: &DVec3| self.view.depth(p.xzy()) < 0.0;
        for run in points.chunk_by(|a, b| hidden(a) == hidden(b)) {
            let drawn = run.iter().map(|&p| self.place(p));
            if hidden(&run[0]) {
                c.stroke(drawn, Color::Faint, 1.0, "3 3");
            } else {
                c.stroke(drawn, color, 1.4, "");
            }
        }
    }

    fn arrow(&self, c: &mut Canvas, from: DVec3, to: DVec3, name: &str, color: Color) {
        let [a, b] = [self.place(from), self.place(to)];
        c.arrow(a, b, color);
        let beyond = b + (b - a).normalize() * c.pt(11.0);
        c.label(beyond, name, Anchor::Center, color);
    }
}

fn on_globe(longitude: f64, latitude: f64) -> Place {
    Place {
        longitude,
        latitude,
        radius: 1.0,
    }
}

pub fn place() -> Canvas {
    let mut c = Canvas::new(v(-1.95, -1.45), v(6.3, 3.05), 88.0);
    let globe = &Globe {
        view: Projection {
            azimuth: 0.62,
            elevation: 0.42,
        },
        center: DVec2::ZERO,
    };
    let [longitude, latitude] = [1.45, 0.72];
    c.fill(ring(DVec2::ZERO, 1.0), Color::Planet, 0.22);
    c.curve(ring(DVec2::ZERO, 1.0), Color::Neutral);
    let along = |latitude| {
        steps(-PI, PI, 96).map(move |angle| on_globe(angle, latitude).into())
    };
    let meridian = |longitude| {
        steps(-FRAC_PI_2, FRAC_PI_2, 48)
            .map(move |angle| on_globe(longitude, angle).into())
    };
    globe.line(&mut c, along(0.0), Color::Neutral);
    globe.line(&mut c, meridian(0.0), Color::Neutral);
    globe.line(&mut c, meridian(longitude), Color::Neutral);
    for (axis, name) in [(DVec3::X, "𝑥"), (DVec3::Y, "𝑦"), (DVec3::Z, "𝑧")] {
        globe.arrow(&mut c, DVec3::ZERO, axis * 1.45, name, Color::Frame);
    }
    let point = DVec3::from(on_globe(longitude, latitude));
    let foot = point * DVec3::new(1.0, 0.0, 1.0);
    c.dashed(globe.place(point), globe.place(foot), Color::Motion);
    c.dashed(DVec2::ZERO, globe.place(foot), Color::Motion);
    c.arrow(DVec2::ZERO, globe.place(point), Color::Orbit);
    c.dot(globe.place(point), Color::Orbit);
    let arc = |from: Place, to: Place| {
        steps(0.0, 1.0, 24).map(move |t| {
            let between = |a: f64, b: f64| a + (b - a) * t;
            let angles = on_globe(
                between(from.longitude, to.longitude),
                between(from.latitude, to.latitude),
            );
            globe.place(DVec3::from(angles) * 0.42)
        })
    };
    let equator = on_globe(longitude, 0.0);
    c.stroke(arc(on_globe(0.0, 0.0), equator), Color::Motion, 1.6, "");
    c.stroke(
        arc(equator, on_globe(longitude, latitude)),
        Color::Orbit,
        1.6,
        "",
    );
    let beside = |longitude, latitude| {
        globe.place(DVec3::from(on_globe(longitude, latitude)) * 0.56)
    };
    c.label(beside(0.5, 0.0), "λ", Anchor::Center, Color::Motion);
    c.label(beside(longitude, 0.3), "φ", Anchor::Center, Color::Orbit);
    let x = 1.75;
    for (y, text, color) in [
        (0.95, "𝑥: longitude 0", Color::Frame),
        (0.7, "𝑦: north pole", Color::Frame),
        (0.45, "𝑧: longitude 90° east", Color::Frame),
        (0.05, "𝑥 = 𝑟 cos φ cos λ", Color::Neutral),
        (-0.22, "𝑦 = 𝑟 sin φ", Color::Neutral),
        (-0.49, "𝑧 = 𝑟 cos φ sin λ", Color::Neutral),
    ] {
        c.label(v(x, y), text, Anchor::Left, color);
    }
    c
}

pub fn course() -> Canvas {
    let mut c = Canvas::new(v(-1.6, -1.3), v(5.4, 2.9), 100.0);
    let globe = &Globe {
        view: Projection {
            azimuth: -0.75,
            elevation: 0.6,
        },
        center: DVec2::ZERO,
    };
    let [cape, baikonur] = [[-80.651_65, 28.584_38], [63.330_002, 45.919_998]].map(
        |[longitude, latitude]: [f64; 2]| {
            on_globe(longitude.to_radians(), latitude.to_radians())
        },
    );
    c.fill(ring(DVec2::ZERO, 1.0), Color::Planet, 0.22);
    c.curve(ring(DVec2::ZERO, 1.0), Color::Neutral);
    for latitude in [-30.0, 0.0, 30.0, 60.0] {
        let parallel = steps(-PI, PI, 96)
            .map(|longitude| on_globe(longitude, f64::to_radians(latitude)).into());
        globe.line(&mut c, parallel, Color::Faint);
    }
    let horizon = cape.horizon();
    let way = cape.course_to(baikonur);
    let (east, north) = way.bearing.sin_cos();
    let begin = DVec3::new(east, 0.0, north);
    let path = steps(0.0, way.angle, 60).map(|angle| {
        horizon.direction_to_parent(DVec3::Y * angle.cos() + begin * angle.sin())
    });
    globe.line(&mut c, path, Color::Orbit);
    for (axis, name) in [(DVec3::X, "east"), (DVec3::Y, "up"), (DVec3::Z, "north")] {
        let tip = horizon.point_to_parent(axis * 0.42);
        globe.arrow(&mut c, horizon.origin, tip, name, Color::Frame);
    }
    let tip = horizon.point_to_parent(begin * 0.5);
    c.arrow(globe.place(horizon.origin), globe.place(tip), Color::Motion);
    c.dot(globe.place(horizon.origin), Color::Neutral);
    c.dot(globe.place(baikonur.into()), Color::Orbit);
    let bearing = format!("bearing: {:.0}° east of north", way.bearing.to_degrees());
    let kilometers = way.angle * find("Earth").expect("a body").radius / 1e3;
    let length = format!("{kilometers:.0} km");
    let x = 1.55;
    for (y, text, color) in [
        (0.75, "the horizon at Cape Canaveral", Color::Frame),
        (0.45, &bearing, Color::Motion),
        (0.15, "shortest way to Baikonur:", Color::Orbit),
        (-0.05, &length, Color::Orbit),
    ] {
        c.note(v(x, y), text, Anchor::Left, color);
    }
    c
}
