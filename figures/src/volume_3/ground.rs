//! Chapters 7 to 13 and Appendix C: tiles, contact, bases and the way to the runway.

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::glam::{DVec2, DVec3};

use super::motion::{GRAVITY, RADIUS, runge_kutta};
use super::tiles::Tile;
use crate::canvas::{
    Anchor, Canvas, Color, Font, Text, rectangle, ring, steps, unit, v,
};
use crate::orbit::Projection;
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, ship, ship_side};

const LEFT: fn(Color) -> (Anchor, Color) = |color| (Anchor::Left, color);
const RIGHT: fn(Color) -> (Anchor, Color) = |color| (Anchor::Right, color);

/// Longitude and latitude in degrees.
const CANAVERAL: DVec2 = v(-80.651_65, 28.584_38);
const BAIKONUR: DVec2 = v(63.31, 45.96);

/// The tile of a level that contains a place in degrees.
fn tile_at(place: DVec2, level: u32) -> Tile {
    Tile::at(place.x, place.y, level)
}

/// The southwest and the northeast corner of a tile, in degrees.
fn corners(tile: Tile) -> [DVec2; 2] {
    let low = DVec2::from(tile.southwest());
    [low, low + Tile::size(tile.level)]
}

/// The point of a sphere of radius 1 at a longitude and latitude in degrees.
fn on_sphere(place: DVec2) -> DVec3 {
    let (sin_lng, cos_lng) = place.x.to_radians().sin_cos();
    let (sin_lat, cos_lat) = place.y.to_radians().sin_cos();
    DVec3::new(cos_lat * cos_lng, cos_lat * sin_lng, sin_lat)
}

pub fn levels() -> Canvas {
    let mut c = Canvas::points(470.0, 118.0);
    for (level, left) in (4..=6).zip([8.0, 163.0, 318.0]) {
        let [low, size] = [v(left, 34.0), v(144.0, 72.0)];
        let place = |p: DVec2| low + (p + v(180.0, 90.0)) / v(360.0, 180.0) * size;
        c.fill(rectangle(low, low + size), Color::Planet, 0.18);
        let [from, to] = corners(tile_at(CANAVERAL, level)).map(place);
        c.fill(rectangle(from, to), Color::Orbit, 0.35);
        let step = Tile::size(level);
        for i in 1..(1 << (level - 3)) {
            let x = f64::from(i) * step - 180.0;
            c.stroke(
                [v(x, -90.0), v(x, 90.0)].map(place),
                Color::Neutral,
                0.8,
                "",
            );
        }
        for i in 1..(1 << (level - 4)) {
            let y = f64::from(i) * step - 90.0;
            c.stroke(
                [v(-180.0, y), v(180.0, y)].map(place),
                Color::Neutral,
                0.8,
                "",
            );
        }
        c.dot(place(CANAVERAL), Color::Motion);
        let Tile { row, column, .. } = tile_at(CANAVERAL, level);
        let text = format!("level {level}: row {row}, column {column}");
        c.note(v(left + 72.0, 18.0), &text, Anchor::Center, Color::Neutral);
    }
    c
}

pub fn refinement() -> Canvas {
    let mut c = Canvas::new(v(-182.0, -108.0), v(364.0, 200.0), 1.3);
    let altitude = 400e3;
    // The distance from the eye to the nearest point of a tile, in meters.
    let distance = |tile: Tile| {
        let [low, high] = corners(tile);
        let nearest = CANAVERAL.clamp(low, high);
        let ground = on_sphere(nearest).angle_between(on_sphere(CANAVERAL)) * RADIUS;
        ground.hypot(altitude)
    };
    let mut waiting: Vec<_> = (0..2)
        .map(|column| Tile {
            level: 4,
            row: 0,
            column,
        })
        .collect();
    let mut leaves = Vec::new();
    while let Some(tile) = waiting.pop() {
        let size = Tile::size(tile.level).to_radians() * RADIUS;
        if size > 0.8 * distance(tile) && tile.level < 12 {
            waiting.extend(tile.children());
        } else {
            leaves.push(tile);
        }
    }
    let finest = leaves.iter().map(|tile| tile.level).max().unwrap_or(4);
    for tile in &leaves {
        let [low, high] = corners(*tile);
        let near = f64::from(tile.level - 4) / f64::from(finest - 4);
        c.fill(rectangle(low, high), Color::Orbit, 0.04 + 0.4 * near * near);
    }
    c.dot(CANAVERAL, Color::Motion);
    let text = format!(
        "{} tiles of levels 5 to {finest}, instead of {} of level {finest}",
        leaves.len(),
        1u32 << (2 * (finest - 4) + 1)
    );
    c.note(v(0.0, -100.0), &text, Anchor::Center, Color::Neutral);
    c
}

pub fn sphere() -> Canvas {
    let mut c = Canvas::new(v(-1.15, -1.12), v(4.5, 2.24), 104.0);
    let view = Projection {
        azimuth: (-60f64).to_radians(),
        elevation: 25f64.to_radians(),
    };
    c.fill(ring(DVec2::ZERO, 1.0), Color::Planet, 0.25);
    let size = Tile::size(7);
    let tile = tile_at(v(-60.0, 34.0), 7);
    let [low, high] = corners(tile);
    let west = |t: f64| v(low.x, low.y + (high.y - low.y) * t);
    let south = |t: f64| v(low.x + (high.x - low.x) * t, low.y);
    let edge = |t: f64| match t {
        t if t < 1.0 => south(t),
        t if t < 2.0 => west(t - 1.0) + v(size, 0.0),
        t if t < 3.0 => south(3.0 - t) + v(0.0, size),
        t => west(4.0 - t),
    };
    let outline = steps(0.0, 4.0, 64).map(|t| view.place(on_sphere(edge(t))));
    c.fill(outline, Color::Orbit, 0.45);
    // Lines of the grid, only where they are on the near side.
    let mut draw = |line: Vec<DVec2>| {
        let points: Vec<_> = line.into_iter().map(on_sphere).collect();
        for piece in points.split(|p| view.depth(*p) < 0.0) {
            let piece = piece.iter().map(|p| view.place(*p));
            c.stroke(piece, Color::Neutral, 0.7, "");
        }
    };
    for i in 0..16 {
        let lng = f64::from(i) * size - 180.0;
        draw(steps(-90.0, 90.0, 60).map(|lat| v(lng, lat)).collect());
    }
    for i in 1..8 {
        let lat = f64::from(i) * size - 90.0;
        draw(steps(-180.0, 180.0, 120).map(|lng| v(lng, lat)).collect());
    }
    // The same tile, enlarged and seen from above its own center, with its mesh.
    let center = v(low.x + size / 2.0, low.y + size / 2.0);
    let above = Projection {
        azimuth: center.x.to_radians(),
        elevation: center.y.to_radians(),
    };
    let enlarged = |p: DVec2| v(2.35, 0.0) + above.place(on_sphere(p)) * 4.4;
    let cells = 16;
    for i in 0..=cells {
        let t = f64::from(i) / f64::from(cells);
        let [a, b] = [low.x + size * t, low.y + size * t];
        let width = if i % cells == 0 { 1.8 } else { 0.6 };
        let up = steps(low.y, high.y, 24).map(|lat| enlarged(v(a, lat)));
        c.stroke(up, Color::Orbit, width, "");
        let across = steps(low.x, high.x, 24).map(|lng| enlarged(v(lng, b)));
        c.stroke(across, Color::Orbit, width, "");
    }
    let from = view.place(on_sphere(center));
    c.arrow(from, v(1.4, 0.0), Color::Orbit);
    c.note(
        v(2.35, -1.03),
        "one tile and its mesh",
        Anchor::Center,
        Color::Orbit,
    );
    c
}

/// Hills for the figures: the height at a distance, in units of the figure.
fn hills(x: f64) -> f64 {
    0.9 * (0.55 * x + 0.4).sin()
        + 0.45 * (1.35 * x + 1.0).sin()
        + 0.22 * (3.1 * x).sin()
        + 0.1 * (6.3 * x + 2.0).sin()
}

pub fn grid() -> Canvas {
    let mut c = Canvas::points(460.0, 232.0);
    let step = 17.0;
    let cells = 8;
    let tile = |c: &mut Canvas, corner: DVec2, color: Color, name: &str| {
        let size = f64::from(cells) * step;
        c.fill(rectangle(corner, corner + size), color, 0.14);
        for i in -1..=cells + 1 {
            for j in -1..=cells + 1 {
                let inside = (0..=cells).contains(&i) && (0..=cells).contains(&j);
                let at = corner + v(f64::from(i), f64::from(j)) * step;
                if inside {
                    c.disc(at, 2.6, color);
                } else {
                    c.circle(at, 2.2, color);
                }
            }
        }
        let style = Text {
            font: Font::Sans,
            size: 12.0,
            color,
            ..Text::default()
        };
        c.text(corner + v(size / 2.0, size + 34.0), name, style);
    };
    let left = v(60.0, 46.0);
    let right = v(276.0, 46.0);
    tile(&mut c, left, Color::Orbit, "a tile");
    tile(&mut c, right, Color::Frame, "its neighbor in the east");
    let size = f64::from(cells) * step;
    for x in [left.x + size, right.x] {
        c.stroke(
            [v(x, left.y - 26.0), v(x, left.y + size + 22.0)],
            Color::Motion,
            1.0,
            "4 3",
        );
    }
    c.dimension(
        v(left.x + size, left.y - 26.0),
        v(right.x, left.y - 26.0),
        "",
        Color::Motion,
    );
    c.note(
        v(f64::midpoint(left.x + size, right.x), 8.0),
        "the same meridian: the same numbers",
        Anchor::Center,
        Color::Motion,
    );
    c
}

pub fn interpolation() -> Canvas {
    let mut plot = Plot::sized(
        Axis::linear("distance, in cells", [0.0, 7.0], 1.0),
        Axis::linear("height, in m", [0.0, 50.0], 10.0),
        v(560.0, 260.0),
    );
    let samples = [12.0, 18.0, 10.0, 34.0, 41.0, 22.0, 24.0, 16.0];
    let around = |x: f64| {
        let i = (x.floor() as usize).min(samples.len() - 2);
        let at = |k: usize| samples[k.min(samples.len() - 1)];
        (
            [at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2)],
            x - i as f64,
        )
    };
    let linear = |x: f64| {
        let ([_, a, b, _], t) = around(x);
        a + (b - a) * t
    };
    let cubic = |x: f64| {
        let ([before, a, b, after], t) = around(x);
        let [slope_a, slope_b] = [(b - before) / 2.0, (after - a) / 2.0];
        let [t2, t3] = [t * t, t * t * t];
        a * (2.0 * t3 - 3.0 * t2 + 1.0)
            + slope_a * (t3 - 2.0 * t2 + t)
            + b * (3.0 * t2 - 2.0 * t3)
            + slope_b * (t3 - t2)
    };
    plot.function(linear, Color::Motion);
    plot.function(cubic, Color::Orbit);
    for (x, height) in (0..).map(f64::from).zip(samples) {
        plot.dot(x, height, Color::Neutral);
    }
    plot.label(
        [4.4, 40.5],
        v(4.0, 12.0),
        "cubic (Catmull–Rom)",
        LEFT(Color::Orbit),
    );
    plot.label([2.3, 17.0], v(10.0, -14.0), "linear", LEFT(Color::Motion));
    plot.finish()
}

pub fn level_for_altitude() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("altitude, in m", [1, 5]),
        Axis::linear("level of the elevation file", [10.0, 20.0], 2.0),
    );
    // elevmgr.cpp: the level of the picture, seven levels coarser, at most 14; the names
    // of the files count from 4.
    let level = |altitude: f64| {
        let picture = (32.0 - altitude.max(100.0).log2()).floor();
        (picture - 7.0).min(14.0) + 4.0
    };
    plot.function(level, Color::Orbit);
    for (altitude, offset) in [(20.0, 14.0), (3000.0, 14.0), (12_000.0, 14.0)] {
        let level = level(altitude);
        let cell = PI * RADIUS / 2f64.powf(level - 4.0) / 256.0;
        let text = format!("a height every {cell:.0} m");
        plot.label(
            [altitude, level],
            v(8.0, offset),
            &text,
            LEFT(Color::Neutral),
        );
        plot.dot(altitude, level, Color::Orbit);
    }
    plot.finish()
}

pub fn mismatch() -> Canvas {
    let mut c = Canvas::new(v(-0.2, -2.3), v(11.6, 5.1), 39.0);
    let line = |spacing: f64| {
        let count = (11.2 / spacing) as u32;
        (0..=count)
            .map(move |i| f64::from(i) * spacing)
            .map(|x| v(x, hills(x)))
    };
    let below = [v(11.2, -2.3), v(0.0, -2.3)];
    c.fill(line(0.1).chain(below), Color::Ground, 0.45);
    c.curve(line(0.1), Color::Ground);
    c.curve(line(1.6), Color::Orbit);
    c.stroke(line(0.4), Color::Motion, 1.5, "5 3");
    let at = |spacing: f64, x: f64| {
        let i = (x / spacing).floor();
        let [a, b] = [i, i + 1.0].map(|i| hills(i * spacing));
        a + (b - a) * (x / spacing - i)
    };
    let x = 9.5;
    let felt = at(0.4, x);
    let direction = (at(0.4, x + 0.3) - at(0.4, x - 0.3)).atan2(0.6);
    ship_side(&mut c, v(x, felt + 0.13), direction, 52.0, Color::Neutral);
    let texts = [
        ("gray: the ground of the finest file", Color::Neutral),
        ("the ground of the physics", Color::Motion),
        ("the ground of the picture", Color::Orbit),
    ];
    for ((text, color), y) in texts.into_iter().zip([2.5, 2.1, 1.7]) {
        c.label(v(5.4, y), text, Anchor::Left, color);
    }
    c
}

pub fn horizon() -> Canvas {
    let mut c = Canvas::new(v(-3.0, 1.35), v(6.2, 2.75), 76.0);
    let radius = 2.8;
    let ground = |angle: f64| unit(FRAC_PI_2 - angle) * radius;
    c.fill(
        steps(-1.25, 1.25, 60)
            .map(ground)
            .chain([v(3.4, 1.0), v(-3.4, 1.0)]),
        Color::Planet,
        0.35,
    );
    let tilt = -0.72;
    let eye = ground(tilt).normalize() * (radius + 0.55);
    let reach = (radius / (radius + 0.55)).acos();
    let edge = ground(tilt + reach);
    let sight = (edge - eye).normalize();
    // A mountain whose top is just on the line of sight.
    let foot = tilt + reach + 0.47;
    let height = radius / 0.47f64.cos() - radius;
    let peak = ground(foot).normalize() * (radius + height);
    c.fill(
        [ground(foot - 0.1), peak, ground(foot + 0.1)],
        Color::Ground,
        1.0,
    );
    c.dashed(eye, peak + sight * 0.5, Color::Motion);
    c.dimension(eye, ground(tilt), "ℎ", Color::Orbit);
    c.dot(eye, Color::Orbit);
    c.dot(edge, Color::Motion);
    c.label(eye + v(-0.1, 0.15), "eye", Anchor::Center, Color::Orbit);
    c.label(
        edge + v(0.35, -0.42),
        "horizon, √(2𝑅ℎ) away",
        Anchor::Center,
        Color::Motion,
    );
    c.label(
        peak + v(0.0, 0.22),
        "still in sight",
        Anchor::Center,
        Color::Neutral,
    );
    c.dimension(peak, peak.normalize() * radius, "𝐻", Color::Neutral);
    c
}

pub fn errors() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("level of the tile", [4.0, 20.0], 2.0),
        Axis::log("length, in m", [-7, 6]),
    );
    let width = |level: f64| PI * RADIUS / 2f64.powf(level - 4.0);
    // The mesh of a tile has 32 cells along each side.
    let sagitta = |level: f64| {
        let angle = width(level) / RADIUS / 32.0;
        // 1 - cos x = 2 sin² (x/2) keeps its digits.
        2.0 * RADIUS * (angle / 4.0).sin().powi(2)
    };
    let spacing = |size: f64| 2f64.powf(size.log2().floor() - 23.0);
    let all = || (4..=20).map(f64::from);
    plot.curve(all().map(|level| (level, sagitta(level))), Color::Orbit);
    plot.curve(
        all().map(|level| (level, spacing(width(level) / 2.0))),
        Color::Frame,
    );
    let whole = spacing(RADIUS);
    plot.dashed([(4.0, whole), (20.0, whole)], Color::Motion);
    plot.label(
        [6.6, sagitta(6.6)],
        v(10.0, 8.0),
        "how far a flat cell cuts below the sphere",
        LEFT(Color::Orbit),
    );
    plot.label(
        [20.0, whole],
        v(-6.0, 11.0),
        "steps of an f32 measured from the planet's center",
        RIGHT(Color::Motion),
    );
    plot.label(
        [12.0, spacing(width(12.0) / 2.0)],
        v(-10.0, -16.0),
        "steps of an f32 from the tile's center",
        RIGHT(Color::Frame),
    );
    plot.finish()
}

pub fn skirts() -> Canvas {
    let mut c = Canvas::points(470.0, 196.0);
    let height = |x: f64| 108.0 + 26.0 * hills(x / 22.0 + 1.1);
    let line = |left: f64, count: u32| {
        steps(0.0, 200.0, count).map(move |x| v(left + x, height(x)))
    };
    for (left, name) in [(20.0, "a crack"), (250.0, "with skirts")] {
        // The coarse tile is behind the fine one; both end at the same edge.
        let fine: Vec<_> = line(left, 16).collect();
        let coarse: Vec<_> = line(left, 4).collect();
        let bottom = [v(left + 200.0, 44.0), v(left, 44.0)];
        if left < 100.0 {
            c.fill(fine.iter().copied().chain(bottom), Color::Ground, 0.35);
            let gap = fine.iter().chain(coarse.iter().rev()).copied();
            c.fill(gap, Color::Sun, 0.75);
        } else {
            let skirt = coarse
                .iter()
                .copied()
                .chain(coarse.iter().rev().map(|p| *p - v(0.0, 24.0)));
            c.fill(fine.iter().copied().chain(bottom), Color::Ground, 0.35);
            c.fill(skirt, Color::Orbit, 0.3);
            let skirt = fine
                .iter()
                .copied()
                .chain(fine.iter().rev().map(|p| *p - v(0.0, 24.0)));
            c.fill(skirt, Color::Motion, 0.16);
        }
        c.curve(fine, Color::Motion);
        c.curve(coarse, Color::Orbit);
        heading(&mut c, v(left + 100.0, 24.0), name);
    }
    c.note(
        v(20.0, 184.0),
        "edge of the fine tile",
        Anchor::Left,
        Color::Motion,
    );
    c.note(
        v(150.0, 184.0),
        "edge of the coarse tile",
        Anchor::Left,
        Color::Orbit,
    );
    c
}

/// A spring between two points, drawn as a zigzag.
fn spring(c: &mut Canvas, from: DVec2, to: DVec2, color: Color) {
    let along = to - from;
    let side = along.normalize().perp() * c.pt(5.0);
    let coils = (1..12).map(|i| {
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        from + along * (0.15 + 0.7 * f64::from(i) / 12.0) + side * sign
    });
    let points = [from, from + along * 0.15]
        .into_iter()
        .chain(coils)
        .chain([from + along * 0.65, to]);
    c.stroke(points, color, 1.4, "");
}

pub fn gear() -> Canvas {
    let mut c = Canvas::points(450.0, 226.0);
    let ground = 52.0;
    c.fill(rectangle(v(0.0, 0.0), v(450.0, ground)), Color::Ground, 0.7);
    let at = v(240.0, 136.0);
    ship_side(&mut c, at, 0.0, 250.0, Color::Faint);
    // One wheel in front, two in the back; both sink a little.
    for (x, load, text) in [(318.0, 40.0, "front wheel"), (196.0, 62.0, "main wheels")]
    {
        let foot = v(x, ground - 7.0);
        spring(&mut c, v(x, 120.0), foot, Color::Neutral);
        c.disc(foot, 4.5, Color::Neutral);
        c.arrow(foot + v(14.0, 0.0), foot + v(14.0, load), Color::Orbit);
        c.arrow(foot, foot - v(load * 0.6, 0.0), Color::Motion);
        c.note(v(x, 22.0), text, Anchor::Center, Color::Neutral);
    }
    c.arrow(at, at - v(0.0, 74.0), Color::Frame);
    c.dot(at, Color::Neutral);
    c.label(at + v(8.0, -58.0), "𝑚𝑔", Anchor::Left, Color::Frame);
    c.arrow(at + v(136.0, 30.0), at + v(192.0, 30.0), Color::Orbit);
    c.note(
        at + v(164.0, 44.0),
        "rolls forward",
        Anchor::Center,
        Color::Orbit,
    );
    c.label(v(340.0, 88.0), "normal force", Anchor::Left, Color::Orbit);
    c.label(v(140.0, 64.0), "friction", Anchor::Right, Color::Motion);
    c
}

pub fn bounce() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, in s", [0.0, 1.2], 0.2),
        Axis::linear("height of the wheels, in cm", [-25.0, 15.0], 10.0),
    );
    // Three legs of the Delta-glider under 20 tonnes.
    let [mass, stiffness, damping] = [20e3, 3e6, 3e5];
    let rate = |[height, speed]: [f64; 2]| {
        let push = if height < 0.0 {
            (-stiffness * height - damping * speed).max(0.0)
        } else {
            0.0
        };
        [speed, push / mass - GRAVITY]
    };
    let rest = -mass * GRAVITY / stiffness * 100.0;
    plot.dashed([(0.0, 0.0), (1.2, 0.0)], Color::Neutral);
    plot.dashed([(0.0, rest), (1.2, rest)], Color::Neutral);
    let step = 1e-3;
    for (speed, color, row) in [
        (0.5, Color::Frame, 11.0),
        (1.5, Color::Orbit, 8.0),
        (3.0, Color::Motion, 5.0),
    ] {
        let path: Vec<_> = std::iter::successors(Some([0.0, -speed]), |state| {
            Some(runge_kutta(*state, step, rate))
        })
        .zip((0..=1200).map(|i| f64::from(i) * step))
        .map(|([height, _], time)| (time, height * 100.0))
        .collect();
        if let Some((time, lowest)) =
            path.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1))
        {
            plot.dot(time, lowest, color);
            let text = format!("touches down with {speed} m/s: {:.0} cm deep", -lowest);
            plot.label([0.5, row], v(0.0, 6.0), &text, LEFT(color));
        }
        plot.curve(path, color);
    }
    plot.label(
        [1.19, rest],
        v(0.0, -10.0),
        "at rest: 𝑚𝑔/𝑘",
        RIGHT(Color::Neutral),
    );
    plot.label([1.19, 0.0], v(0.0, 10.0), "ground", RIGHT(Color::Neutral));
    plot.finish()
}

pub fn friction() -> Canvas {
    let mut plot = Plot::sized(
        Axis::linear("speed over the ground, in m/s", [0.0, 20.0], 5.0),
        Axis::linear("friction over normal force", [0.0, 2.0], 0.5),
        v(560.0, 250.0),
    );
    let part = |speed: f64| (0.1 * speed).sqrt().min(1.0);
    for (limit, color, text) in [
        (1.6, Color::Motion, "sideways, or with brakes"),
        (0.1, Color::Orbit, "rolling"),
    ] {
        plot.dashed([(0.0, limit), (20.0, limit)], Color::Neutral);
        plot.function(|speed| limit * part(speed), color);
        plot.label([12.0, limit], v(0.0, 11.0), text, LEFT(color));
    }
    plot.label(
        [0.3, 1.6],
        v(0.0, 11.0),
        "Coulomb's law, at any speed",
        LEFT(Color::Neutral),
    );
    plot.finish()
}

/// The convex hull of points, counterclockwise (Andrew's monotone chain).
fn hull(mut points: Vec<DVec2>) -> Vec<DVec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |points: &mut dyn Iterator<Item = DVec2>| {
        let mut chain: Vec<DVec2> = Vec::new();
        for point in points {
            while let [.., a, b] = chain[..]
                && (b - a).perp_dot(point - b) <= 0.0
            {
                chain.pop();
            }
            chain.push(point);
        }
        chain.pop();
        chain
    };
    let mut corners = half(&mut points.iter().copied());
    corners.extend(half(&mut points.iter().rev().copied()));
    corners
}

/// The point of a closed polygon nearest to the origin.
fn nearest_to_origin(corners: &[DVec2]) -> Option<DVec2> {
    corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .map(|(a, b)| {
            let along = b - a;
            let part = (-a.dot(along) / along.length_squared()).clamp(0.0, 1.0);
            a + along * part
        })
        .min_by(|a, b| a.length().total_cmp(&b.length()))
}

pub fn minkowski() -> Canvas {
    let mut c = Canvas::new(v(0.0, -0.45), v(15.2, 9.4), 30.0);
    let a = [v(-1.2, -0.8), v(1.1, -1.0), v(1.4, 0.6), v(-0.4, 1.2)];
    let b = [v(-1.1, -0.9), v(1.2, -0.2), v(-0.4, 1.1)];
    let cases = [
        (6.7, v(3.1, 0.6), "apart: the origin is outside"),
        (2.2, v(1.35, 0.35), "overlapping: the origin is inside"),
    ];
    for (y, shift, text) in cases {
        let place = v(2.2, y);
        c.area(a.map(|p| p + place), Color::Orbit);
        c.area(b.map(|p| p + place + shift), Color::Frame);
        c.label(place + v(-0.3, -0.1), "𝐴", Anchor::Center, Color::Orbit);
        c.label(
            place + shift + v(0.1, 0.0),
            "𝐵",
            Anchor::Center,
            Color::Frame,
        );
        let origin = v(11.0, y);
        let differences = b
            .iter()
            .flat_map(|b| a.iter().map(move |a| *b + shift - *a));
        let corners = hull(differences.collect());
        c.area(corners.iter().map(|p| *p * 0.6 + origin), Color::Other);
        c.dashed(origin - v(2.6, 0.0), origin + v(3.4, 0.0), Color::Faint);
        c.dashed(origin - v(0.0, 1.8), origin + v(0.0, 2.2), Color::Faint);
        if let Some(nearest) = nearest_to_origin(&corners) {
            c.arrow(origin, origin + nearest * 0.6, Color::Motion);
        }
        c.dot(origin, Color::Neutral);
        let middle = corners.iter().sum::<DVec2>() / corners.len() as f64 * 0.8;
        c.label(
            origin + middle + v(0.15, 0.1),
            "𝐵 − 𝐴",
            Anchor::Center,
            Color::Other,
        );
        c.note(v(7.6, y - 2.2), text, Anchor::Center, Color::Neutral);
    }
    c
}

pub fn tunnel() -> Canvas {
    let mut c = Canvas::points(460.0, 206.0);
    let wall = |c: &mut Canvas, y: f64| {
        c.fill(
            rectangle(v(262.0, y - 40.0), v(272.0, y + 40.0)),
            Color::Ground,
            1.0,
        );
    };
    let xs = [70.0, 196.0, 322.0];
    let y = 148.0;
    wall(&mut c, y);
    for (i, x) in (1..).zip(xs) {
        ship(&mut c, v(x, y), 0.0, 52.0, Color::Orbit);
        let text = format!("step {i}");
        c.note(v(x, y - 32.0), &text, Anchor::Center, Color::Neutral);
    }
    c.label(v(362.0, y), "nothing was hit", Anchor::Left, Color::Motion);
    let y = 48.0;
    wall(&mut c, y);
    c.fill(
        rectangle(v(xs[1] - 24.0, y - 23.0), v(xs[2] + 30.0, y + 23.0)),
        Color::Motion,
        0.2,
    );
    ship(&mut c, v(xs[1], y), 0.0, 52.0, Color::Orbit);
    ship(&mut c, v(262.0 - 29.0, y), 0.0, 52.0, Color::Motion);
    ship(&mut c, v(xs[2], y), 0.0, 52.0, Color::Faint);
    c.label(v(362.0, y), "swept path", Anchor::Left, Color::Motion);
    c
}

pub fn closest_approach() -> Canvas {
    let mut c = Canvas::new(v(-6.3, -1.9), v(12.6, 6.3), 36.0);
    let radius = 1.0;
    let start = v(-5.2, 3.3);
    let velocity = v(3.4, -0.75);
    let time = -start.dot(velocity) / velocity.length_squared();
    let closest = start + velocity * time;
    c.fill(ring(DVec2::ZERO, radius), Color::Frame, 0.16);
    ship(&mut c, DVec2::ZERO, 0.6, 46.0, Color::Frame);
    for (at, opacity) in [(start, 0.16), (closest, 0.1)] {
        c.fill(ring(at, 0.75), Color::Orbit, opacity);
    }
    ship(&mut c, start, velocity.to_angle(), 36.0, Color::Orbit);
    c.dashed(start, start + velocity * 3.1, Color::Neutral);
    c.arrow(start, start + velocity * 0.6, Color::Motion);
    c.label(
        start + velocity * 0.6 + v(0.15, 0.35),
        "𝐯, relative",
        Anchor::Left,
        Color::Motion,
    );
    c.line(DVec2::ZERO, closest, Color::Neutral);
    c.dot(closest, Color::Orbit);
    c.label(
        closest + v(0.95, 0.62),
        "closest at 𝑡 = −𝐫 · 𝐯/𝑣²",
        Anchor::Left,
        Color::Orbit,
    );
    c.arrow(DVec2::ZERO, start * 0.86, Color::Neutral);
    c.label(v(-2.9, 1.3), "𝐫", Anchor::Center, Color::Neutral);
    c.note(
        v(1.0, -1.45),
        "the spheres never touch: nothing more to compute",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// Where things are in the base of Cape Canaveral, in kilometers to the south and to the
/// east of its center: the numbers of `Config/Earth/Base/Canaveral.cfg`.
mod base {
    pub const RUNWAYS: [[(f64, f64); 2]; 2] = [
        [(-1.150, -2.880), (-5.600, -5.435)],
        [(13.930, 9.525), (12.048, 7.118)],
    ];
    pub const PADS: [(f64, f64, &str); 2] =
        [(-2.659, 4.635, "pad 39A"), (-4.759, 3.001, "pad 39B")];
    pub const BUILDINGS: (f64, f64) = (7.07, -2.28);
}

pub fn canaveral() -> Canvas {
    let mut c = Canvas::new(v(-7.2, -18.6), v(22.4, 25.6), 20.0);
    // East is to the right and north is up, although x points south in the file.
    let map = |(south, east): (f64, f64)| v(east, -south);
    for runway in base::RUNWAYS {
        c.stroke(runway.map(map), Color::Neutral, 5.0, "");
    }
    for (south, east, name) in base::PADS {
        let at = map((south, east));
        c.dot(at, Color::Motion);
        c.label(at + v(0.4, 0.0), name, Anchor::Left, Color::Motion);
    }
    let buildings = map(base::BUILDINGS);
    c.fill(
        rectangle(buildings - v(0.7, 0.6), buildings + v(0.7, 0.6)),
        Color::Ground,
        0.8,
    );
    c.label(
        buildings + v(0.0, -1.2),
        "buildings and landing pads",
        Anchor::Center,
        Color::Neutral,
    );
    c.arrow(DVec2::ZERO, v(0.0, -4.4), Color::Orbit);
    c.arrow(DVec2::ZERO, v(4.4, 0.0), Color::Orbit);
    c.label(v(0.3, -4.0), "𝑥, south", Anchor::Left, Color::Orbit);
    c.label(v(4.6, 0.0), "𝑧, east", Anchor::Left, Color::Orbit);
    c.dot(DVec2::ZERO, Color::Orbit);
    c.label(v(-0.4, -0.4), "VAB", Anchor::Right, Color::Neutral);
    c.label(v(-6.0, 5.5), "15", Anchor::Center, Color::Neutral);
    c.label(v(-2.35, 0.75), "33", Anchor::Center, Color::Neutral);
    c.label(v(-3.8, 4.1), "runway, 5.1 km", Anchor::Left, Color::Neutral);
    c.label(v(9.2, -11.6), "second runway", Anchor::Left, Color::Neutral);
    let vor = v(11.06, -16.77);
    c.circle(vor, 0.35, Color::Frame);
    c.dot(vor, Color::Frame);
    c.label(
        vor + v(-0.6, 0.0),
        "VOR 112.70 MHz",
        Anchor::Right,
        Color::Frame,
    );
    c.dimension(v(-6.2, -17.6), v(-1.2, -17.6), "5 km", Color::Neutral);
    c
}

pub fn curvature() -> Canvas {
    let mut plot = Plot::sized(
        Axis::linear(
            "distance from the center of the base, in km",
            [0.0, 20.0],
            5.0,
        ),
        Axis::linear("sphere below the plane, in m", [0.0, 35.0], 5.0),
        v(560.0, 270.0),
    );
    let drop = |km: f64| (km * 1e3).powi(2) / (2.0 * RADIUS);
    plot.function(drop, Color::Orbit);
    let [near, far] = base::RUNWAYS;
    let places = [
        (base::PADS[0].0, base::PADS[0].1, "pad 39A"),
        (near[1].0, near[1].1, "far end of the runway"),
        (far[0].0, far[0].1, "end of the second runway"),
    ];
    for (south, east, name) in places {
        let km = south.hypot(east);
        plot.dot(km, drop(km), Color::Motion);
        let text = format!("{name}: {:.1} m", drop(km));
        plot.label([km, drop(km)], v(-6.0, 11.0), &text, RIGHT(Color::Motion));
    }
    plot.finish()
}

pub fn instrument_landing() -> Canvas {
    let mut c = Canvas::points(470.0, 250.0);
    // From above.
    let touchdown = v(388.0, 182.0);
    c.stroke(
        [touchdown, touchdown + v(66.0, 0.0)],
        Color::Neutral,
        7.0,
        "",
    );
    c.dashed(v(20.0, 182.0), touchdown, Color::Neutral);
    let beam = |c: &mut Canvas, from: DVec2, length: f64, [low, high]: [f64; 2]| {
        let ends = [low, high].map(|angle| from - unit(angle) * length);
        c.fill([from, ends[0], ends[1]], Color::Planet, 0.2);
    };
    beam(&mut c, touchdown + v(66.0, 0.0), 400.0, [-0.045, 0.045]);
    let at = v(96.0, 196.0);
    ship(&mut c, at, -0.05, 34.0, Color::Orbit);
    c.label(
        at + v(0.0, 26.0),
        "a little to the left",
        Anchor::Center,
        Color::Orbit,
    );
    c.note(
        v(240.0, 160.0),
        "localizer: left or right",
        Anchor::Center,
        Color::Frame,
    );
    heading(&mut c, v(420.0, 214.0), "from above");
    // From the side, with the angle enlarged.
    let touchdown = v(388.0, 26.0);
    c.line(v(20.0, 26.0), v(460.0, 26.0), Color::Ground);
    c.stroke(
        [touchdown, touchdown + v(66.0, 0.0)],
        Color::Neutral,
        5.0,
        "",
    );
    let slope = -0.24;
    beam(&mut c, touchdown, 372.0, [slope - 0.04, slope + 0.04]);
    let end = touchdown - unit(slope) * 372.0;
    c.dashed(end, touchdown, Color::Neutral);
    c.arc(touchdown, 110.0, [PI + slope, PI], Color::Neutral);
    c.label(
        touchdown + v(-132.0, 13.0),
        "3°",
        Anchor::Center,
        Color::Neutral,
    );
    let at = touchdown - unit(slope) * 270.0;
    ship_side(&mut c, at, slope + 0.1, 40.0, Color::Orbit);
    c.note(
        v(180.0, 112.0),
        "glide slope: high or low",
        Anchor::Left,
        Color::Frame,
    );
    heading(&mut c, v(420.0, 62.0), "from the side");
    c
}

pub fn papi() -> Canvas {
    let mut c = Canvas::points(450.0, 118.0).with_background(Color::Glass);
    // Baseobj.cpp, for the first runway of Cape Canaveral.
    let [approach, aperture] = [20.0, 3.0];
    for (angle, x) in [14.0, 17.0, 20.0, 23.0, 26.0]
        .into_iter()
        .zip([50.0, 137.0, 225.0, 312.0, 400.0])
    {
        let white = ((angle - approach) / aperture + 2.5f64).clamp(0.0, 4.0) as i32;
        for (i, place) in (0..4).zip([-27.0, -9.0, 9.0, 27.0]) {
            let color = if i < white { Color::Paper } else { Color::Red };
            c.disc(v(x + place, 82.0), 6.0, color);
        }
        let text = format!("{angle:.0}°");
        c.label(v(x, 52.0), &text, Anchor::Center, Color::Phosphor);
        let text = match white {
            0 => "far too low",
            1 => "low",
            2 => "right",
            3 => "high",
            _ => "far too high",
        };
        c.note(v(x, 28.0), text, Anchor::Center, Color::Phosphor);
    }
    c
}

pub fn two_approaches() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("distance to the runway, in km", [0.0, 16.0], 2.0),
        Axis::linear("altitude, in km", [0.0, 5.0], 1.0),
    );
    let slope = |degrees: f64| degrees.to_radians().tan();
    // The steep path aims 2 km short of the threshold, the flat one 0.7 km behind it.
    let steep = |x: f64| slope(20.0) * (x - 2.0);
    let flat = |x: f64| slope(1.5) * (x + 0.7);
    let meet = (slope(20.0) * 2.0 + slope(1.5) * 0.7) / (slope(20.0) - slope(1.5));
    // A parabola that touches both lines.
    let half = 0.9;
    let glider = |x: f64| match x - meet {
        d if d < -half => flat(x),
        d if d > half => steep(x),
        d => {
            flat(x)
                + (steep(meet + half) - flat(meet + half))
                    * ((d + half) / (2.0 * half)).powi(2)
        }
    };
    plot.function(glider, Color::Orbit);
    plot.function(|x| slope(3.0) * x, Color::Motion);
    plot.dot(meet, glider(meet), Color::Orbit);
    plot.label(
        [9.0, steep(9.0)],
        v(-10.0, 4.0),
        "20°, a glider",
        RIGHT(Color::Orbit),
    );
    plot.label(
        [12.0, slope(3.0) * 12.0],
        v(0.0, 14.0),
        "3°, an airplane with engines",
        (Anchor::Center, Color::Motion),
    );
    plot.label(
        [meet, glider(meet)],
        v(-4.0, 34.0),
        "flare",
        RIGHT(Color::Orbit),
    );
    plot.finish()
}

pub fn great_circle() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("longitude, in degrees", [-90.0, 90.0], 30.0),
        Axis::linear("latitude, in degrees", [0.0, 80.0], 20.0),
    );
    let [from, to] = [CANAVERAL, BAIKONUR].map(on_sphere);
    let angle = from.angle_between(to);
    let great = steps(0.0, 1.0, 200).map(|t| {
        let at =
            (from * ((1.0 - t) * angle).sin() + to * (t * angle).sin()) / angle.sin();
        (at.y.atan2(at.x).to_degrees(), at.z.asin().to_degrees())
    });
    let great: Vec<_> = great.collect();
    plot.curve(great.iter().copied(), Color::Orbit);
    // The line of constant heading is straight in Mercator's projection.
    let mercator = |latitude: f64| latitude.to_radians().tan().asinh();
    let [south, north] = [CANAVERAL.y, BAIKONUR.y].map(mercator);
    let heading = (BAIKONUR.x - CANAVERAL.x).to_radians().atan2(north - south);
    let constant = steps(CANAVERAL.y, BAIKONUR.y, 100).map(|latitude| {
        let part = (mercator(latitude) - south) / (north - south);
        (CANAVERAL.x + (BAIKONUR.x - CANAVERAL.x) * part, latitude)
    });
    plot.dashed(constant, Color::Motion);
    let length = (BAIKONUR.y - CANAVERAL.y).to_radians() / heading.cos() * RADIUS;
    let first = great[1].0 - great[0].0;
    let start = (first * CANAVERAL.y.to_radians().cos()).atan2(great[1].1 - great[0].1);
    let text = format!(
        "great circle: {:.0} km, sets out at {:.0}°",
        angle * RADIUS / 1e3,
        start.to_degrees()
    );
    plot.label(
        [-8.0, 70.0],
        v(0.0, 14.0),
        &text,
        (Anchor::Center, Color::Orbit),
    );
    let text = format!(
        "always {:.0}°: {:.0} km",
        heading.to_degrees(),
        length / 1e3
    );
    plot.label([5.0, 36.0], v(0.0, -16.0), &text, LEFT(Color::Motion));
    for (place, name, offset) in [
        (CANAVERAL, "Cape Canaveral", v(4.0, -13.0)),
        (BAIKONUR, "Baikonur", v(8.0, -8.0)),
    ] {
        plot.dot(place.x, place.y, Color::Neutral);
        plot.label([place.x, place.y], offset, name, LEFT(Color::Neutral));
    }
    plot.finish()
}

pub fn children() -> Canvas {
    let mut c = Canvas::points(450.0, 226.0);
    let mono = |size: f64| Text {
        font: Font::Mono,
        size,
        ..Text::default()
    };
    let tile = Tile {
        level: 8,
        row: 5,
        column: 7,
    };
    let (low, size) = (v(66.0, 40.0), 150.0);
    c.fill(rectangle(low, low + size), Color::Planet, 0.2);
    c.text(low + size / 2.0, "8/5/7", mono(16.0));
    let [southwest, northeast] = corners(tile);
    c.note(
        low + v(0.0, -13.0),
        "101.25° W",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        low + v(size, -13.0),
        "90° W",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(low + v(-6.0, 0.0), "22.5° N", Anchor::Right, Color::Neutral);
    c.note(
        low + v(-6.0, size),
        "33.75° N",
        Anchor::Right,
        Color::Neutral,
    );
    debug_assert_eq!(southwest, v(-101.25, 22.5));
    debug_assert_eq!(northeast, v(-90.0, 33.75));
    c.arrow(v(230.0, 115.0), v(268.0, 115.0), Color::Neutral);
    let low = v(284.0, 40.0);
    for (i, child) in (0..).zip(tile.children()) {
        let [west, south] = [i % 2, 1 - i / 2].map(f64::from);
        let corner = low + v(west, south) * (size / 2.0);
        c.fill(rectangle(corner, corner + size / 2.0), Color::Planet, 0.2);
        let middle = corner + size / 4.0;
        let text = format!("{}/{}/{}", child.level, child.row, child.column);
        c.text(middle + v(0.0, 8.0), &text, mono(12.0));
        let text = format!("child {i}");
        c.note(middle - v(0.0, 12.0), &text, Anchor::Center, Color::Orbit);
    }
    c.note(v(141.0, 208.0), "north", Anchor::Center, Color::Neutral);
    c.note(v(359.0, 208.0), "north", Anchor::Center, Color::Neutral);
    c
}
