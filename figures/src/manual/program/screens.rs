//! Chapters 4 and 8: the launchpad, the screen, its bars and dialogs.

use std::f64::consts::PI;

use orbiter_core::glam::DVec2;

use super::{camera, key, mono, title};
use crate::canvas::{Anchor, Canvas, Color, rectangle, ring, steps, unit, v};
use crate::shapes::{block, planet, ship, ship_side};

pub fn scenario() -> Canvas {
    let mut c = Canvas::points(440.0, 268.0);
    let [low, high] = [v(150.0, 16.0), v(290.0, 252.0)];
    c.panel(low, high, Color::Paper, Color::Neutral);
    title(&mut c, v(168.0, 238.0), "a scenario file");
    let parts = [
        ("the date", Color::Orbit),
        ("which ship you fly", Color::Motion),
        ("the camera", Color::Frame),
        ("the instruments", Color::Other),
        ("every ship:", Color::Neutral),
        ("on a pad, or", Color::Neutral),
        ("in an orbit", Color::Neutral),
    ];
    for ((name, color), row) in parts.into_iter().zip((0..).map(f64::from)) {
        let y = 212.0 - row * 30.0;
        c.fill(
            rectangle(v(156.0, y - 11.0), v(284.0, y + 11.0)),
            color,
            0.14,
        );
        c.note(v(220.0, y), name, Anchor::Center, Color::Neutral);
    }
    let link = |c: &mut Canvas, y: f64, to: DVec2, color: Color| {
        let from = v(if to.x < 220.0 { 156.0 } else { 284.0 }, y);
        c.stroke([from, to], color, 1.0, "");
        c.dot(from, color);
    };
    // The date: a clock.
    let dial = v(66.0, 218.0);
    c.circle(dial, 24.0, Color::Orbit);
    c.line(dial, dial + unit(1.0) * 15.0, Color::Orbit);
    c.line(dial, dial + unit(-0.5) * 20.0, Color::Orbit);
    link(&mut c, 212.0, dial + v(26.0, 0.0), Color::Orbit);
    ship(&mut c, v(384.0, 206.0), 0.4, 54.0, Color::Motion);
    link(&mut c, 182.0, v(350.0, 196.0), Color::Motion);
    camera(&mut c, v(66.0, 152.0), 0.0, Color::Frame);
    c.fill(
        [v(72.0, 152.0), v(112.0, 170.0), v(112.0, 134.0)],
        Color::Frame,
        0.14,
    );
    link(&mut c, 152.0, v(114.0, 152.0), Color::Frame);
    let screen = v(360.0, 104.0);
    c.panel(screen, screen + v(48.0, 48.0), Color::Glass, Color::Other);
    let orbit = ring(DVec2::ZERO, 1.0)
        .map(|p| screen + v(24.0 + p.x * 18.0, 24.0 + p.y * 12.0));
    c.stroke(orbit, Color::Phosphor, 1.2, "");
    link(&mut c, 122.0, v(358.0, 126.0), Color::Other);
    let pad = v(66.0, 58.0);
    c.fill(
        rectangle(pad - v(46.0, 10.0), pad + v(46.0, 0.0)),
        Color::Ground,
        1.0,
    );
    ship_side(&mut c, pad + v(0.0, 8.0), 0.0, 50.0, Color::Neutral);
    link(&mut c, 62.0, v(116.0, 62.0), Color::Neutral);
    let globe = v(384.0, 42.0);
    planet(&mut c, globe, 20.0, 0.6);
    c.circle(globe, 30.0, Color::Neutral);
    ship(
        &mut c,
        globe + unit(2.5) * 30.0,
        2.5 + PI / 2.0,
        16.0,
        Color::Neutral,
    );
    link(&mut c, 32.0, v(352.0, 38.0), Color::Neutral);
    c
}

/// Where a flight is saved, and by what.
pub fn saving() -> Canvas {
    let mut c = Canvas::points(440.0, 212.0);
    let boxes: [(DVec2, &[&str], Color); 5] = [
        (
            v(68.0, 106.0),
            &["a scenario", "of the launchpad"],
            Color::Neutral,
        ),
        (v(208.0, 106.0), &["your flight"], Color::Orbit),
        (
            v(366.0, 182.0),
            &["Quicksave", "name 0001, 0002 ..."],
            Color::Frame,
        ),
        (v(366.0, 106.0), &["the last flight"], Color::Frame),
        (v(366.0, 30.0), &["your own name"], Color::Frame),
    ];
    for (center, text, color) in boxes {
        block(&mut c, center, v(120.0, 42.0), text, color);
    }
    c.arrow(v(130.0, 106.0), v(146.0, 106.0), Color::Neutral);
    c.arrow(v(268.0, 118.0), v(304.0, 172.0), Color::Orbit);
    c.arrow(v(270.0, 106.0), v(304.0, 106.0), Color::Orbit);
    c.arrow(v(366.0, 83.0), v(366.0, 53.0), Color::Orbit);
    key(&mut c, v(224.0, 170.0), v(34.0, 18.0), "Ctrl", Color::Orbit);
    key(&mut c, v(254.0, 170.0), v(20.0, 18.0), "S", Color::Orbit);
    c.note(
        v(208.0, 74.0),
        "when you leave",
        Anchor::Center,
        Color::Orbit,
    );
    c.note(v(358.0, 68.0), "Keep a copy", Anchor::Right, Color::Orbit);
    c.stroke(
        [v(304.0, 10.0), v(68.0, 10.0), v(68.0, 74.0)],
        Color::Neutral,
        1.2,
        "4 3",
    );
    c.arrow(v(68.0, 72.0), v(68.0, 84.0), Color::Neutral);
    c.note(
        v(76.0, 22.0),
        "all of them are scenarios again",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

/// The two info boxes, enlarged, and the small signs next to the time.
pub fn info_bars() -> Canvas {
    let mut c = Canvas::points(440.0, 206.0);
    let [low, high] = [v(118.0, 118.0), v(318.0, 192.0)];
    c.panel(low, high, Color::Glass, Color::Neutral);
    let rows = ["Tgt GL-01", "Cam track (rel-pos)", "FoV 50 deg   Dst 63.50"];
    for (text, row) in rows.into_iter().zip((0..).map(f64::from)) {
        mono(
            &mut c,
            v(128.0, 178.0 - row * 23.0),
            text,
            14.0,
            Color::Paper,
        );
    }
    let notes = [
        (
            v(110.0, 178.0),
            v(125.0, 178.0),
            Anchor::Right,
            "the camera looks at",
        ),
        (
            v(326.0, 155.0),
            v(292.0, 155.0),
            Anchor::Left,
            "camera mode",
        ),
        (
            v(110.0, 132.0),
            v(125.0, 132.0),
            Anchor::Right,
            "field of view",
        ),
        (
            v(326.0, 132.0),
            v(316.0, 132.0),
            Anchor::Left,
            "its distance, m",
        ),
    ];
    for (from, to, anchor, text) in notes {
        c.line(from, to, Color::Motion);
        let gap = if matches!(anchor, Anchor::Left) {
            4.0
        } else {
            -4.0
        };
        c.note(from + v(gap, 0.0), text, anchor, Color::Motion);
    }
    title(
        &mut c,
        v(8.0, 94.0),
        "The last line of the box with the time",
    );
    let films = [
        ("REC          15s", "you are recording", Color::Red),
        (
            "Film   15s of 205s",
            "a recorded flight is shown",
            Color::Amber,
        ),
    ];
    for ((text, note, color), row) in films.into_iter().zip((0..).map(f64::from)) {
        let y = 58.0 - row * 34.0;
        let [low, high] = [v(28.0, y - 12.0), v(198.0, y + 12.0)];
        c.panel(low, high, Color::Glass, Color::Neutral);
        mono(&mut c, v(38.0, y - 1.0), text, 14.0, color);
        c.line(v(198.0, y), v(222.0, y), Color::Motion);
        c.note(v(226.0, y), note, Anchor::Left, Color::Motion);
    }
    c
}

/// What the recorder writes down, and what happens at the end of the playback.
pub fn recording() -> Canvas {
    let mut c = Canvas::points(440.0, 214.0);
    let path = |x: f64| v(x, 96.0 + 74.0 / (1.0 + (-(x - 190.0) / 42.0).exp()));
    c.stroke(steps(24.0, 300.0, 80).map(path), Color::Orbit, 1.6, "");
    c.stroke(steps(300.0, 432.0, 30).map(path), Color::Motion, 1.8, "5 4");
    // A sample after equal times, and more of them where the path bends.
    let samples = [
        24.0, 70.0, 112.0, 142.0, 164.0, 182.0, 200.0, 218.0, 240.0, 270.0, 300.0,
    ];
    for x in samples {
        c.dot(path(x), Color::Orbit);
    }
    ship_side(
        &mut c,
        path(46.0) + v(0.0, 13.0),
        0.08,
        36.0,
        Color::Neutral,
    );
    ship_side(&mut c, path(388.0) + v(0.0, 14.0), 0.0, 36.0, Color::Motion);
    c.note(
        v(24.0, 196.0),
        "position and attitude,",
        Anchor::Left,
        Color::Orbit,
    );
    c.note(
        v(24.0, 182.0),
        "more often in a turn",
        Anchor::Left,
        Color::Orbit,
    );
    let events = [
        (112.0, "gear up"),
        (200.0, "engine 60 %"),
        (270.0, "warp 10x"),
    ];
    for (x, name) in events {
        c.dashed(path(x), v(x, 62.0), Color::Faint);
        c.note(v(x, 54.0), name, Anchor::Center, Color::Frame);
    }
    c.note(v(24.0, 54.0), "events:", Anchor::Left, Color::Frame);
    c.line(v(300.0, 200.0), v(300.0, 26.0), Color::Neutral);
    c.arrow(v(24.0, 34.0), v(298.0, 34.0), Color::Neutral);
    c.arrow(v(302.0, 34.0), v(434.0, 34.0), Color::Motion);
    c.note(
        v(160.0, 18.0),
        "playback: you watch",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        v(368.0, 18.0),
        "then you fly on",
        Anchor::Center,
        Color::Motion,
    );
    c
}
