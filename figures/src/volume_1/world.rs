//! The simulated world, and products of vectors.

use orbiter_core::glam::DVec2;

use crate::canvas::{Anchor, Canvas, Color, unit, v};
use crate::orbit::fall;
use crate::shapes::planet;

pub fn encke() -> Canvas {
    let mut c = Canvas::new(v(-1.6, -1.7), v(5.2, 3.6), 104.0);
    let start = [v(1.25, 0.0), v(0.0, 0.98)];
    let conic: Vec<_> = fall(start[0], start[1], 0.02)
        .map(|[r, _]| r)
        .take(300)
        .collect();
    // The disturbed path: the same start, and a small constant push to the right.
    let push = v(0.045, 0.0);
    let real: Vec<_> = std::iter::successors(Some(start), |&[r, w]| {
        let w = w + (push - r / r.length().powi(3)) * 0.02;
        Some([r + w * 0.02, w])
    })
    .map(|[r, _]| r)
    .take(300)
    .collect();
    c.stroke(conic.iter().copied(), Color::Frame, 1.6, "6 4");
    c.curve(real.iter().copied(), Color::Orbit);
    planet(&mut c, DVec2::ZERO, 0.55, 2.4);
    for i in [100, 170, 240] {
        c.arrow(conic[i], real[i], Color::Motion);
        c.dot(conic[i], Color::Frame);
        c.dot(real[i], Color::Orbit);
    }
    c.dot(start[0], Color::Neutral);
    let x = 1.75;
    c.note(
        v(x, 1.2),
        "the ellipse: solved exactly",
        Anchor::Left,
        Color::Frame,
    );
    c.note(
        v(x, 0.95),
        "the deviation: integrated,",
        Anchor::Left,
        Color::Motion,
    );
    c.note(v(x, 0.78), "small and slow", Anchor::Left, Color::Motion);
    c.note(
        v(x, 0.53),
        "the path: their sum",
        Anchor::Left,
        Color::Orbit,
    );
    c
}

pub fn products() -> Canvas {
    let mut c = Canvas::new(v(-0.4, -0.85), v(8.0, 2.95), 76.0);
    let [a, b] = [v(2.2, 0.0), v(1.3, 1.5)];
    c.arrow(DVec2::ZERO, a, Color::Orbit);
    c.arrow(DVec2::ZERO, b, Color::Motion);
    c.dashed(b, v(b.x, 0.0), Color::Neutral);
    c.stroke([DVec2::ZERO, v(b.x, 0.0)], Color::Frame, 4.0, "");
    c.turn(DVec2::ZERO, 0.5, [0.0, b.to_angle()], Color::Neutral);
    c.label(unit(0.42) * 0.72, "φ", Anchor::Center, Color::Neutral);
    c.label(a + v(0.14, 0.0), "𝐚", Anchor::Left, Color::Orbit);
    c.label(b + v(0.1, 0.12), "𝐛", Anchor::Left, Color::Motion);
    c.note(v(0.65, -0.2), "|𝐛| cos φ", Anchor::Center, Color::Frame);
    c.label(
        v(0.95, -0.62),
        "𝐚 · 𝐛 = |𝐚| |𝐛| cos φ",
        Anchor::Center,
        Color::Neutral,
    );
    let at = v(3.7, 0.0);
    c.area([at, at + a, at + a + b, at + b], Color::Frame);
    c.arrow(at, at + a, Color::Orbit);
    c.arrow(at, at + b, Color::Motion);
    c.label(at + (a + b) / 2.0, "|𝐚 × 𝐛|", Anchor::Center, Color::Frame);
    c.label(
        at + v(1.6, -0.62),
        "the area |𝐚| |𝐛| sin φ",
        Anchor::Center,
        Color::Neutral,
    );
    c
}
