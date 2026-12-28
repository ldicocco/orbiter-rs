//! Parts I to III: the program, its controls, and flying.

mod air;
mod controls;
mod files;
mod glider;
mod screens;
mod ships;
mod start;
mod time;
mod views;

use orbiter_core::glam::DVec2;

use crate::Figure;
use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, unit, v};

pub const FIGURES: &[Figure] = &[
    ("ch01-no-brakes", start::no_brakes),
    ("ch01-distances", start::distances),
    ("ch01-milestones", start::milestones),
    ("ch03-dragging", start::dragging),
    ("ch03-true-scale", start::true_scale),
    ("ch03-ten-keys", start::ten_keys),
    ("ch04-launchpad", screens::launchpad),
    ("ch04-scenario", screens::scenario),
    ("ch04-saving", screens::saving),
    ("ch05-clock", time::clock),
    ("ch05-waiting", time::waiting),
    ("ch05-steps", time::frame_steps),
    ("ch05-late", time::late),
    ("ch06-tracking", views::tracking),
    ("ch06-two-objects", views::two_objects),
    ("ch06-ground", views::ground),
    ("ch06-field-of-view", views::field_of_view),
    ("ch07-three-cockpits", views::three_cockpits),
    ("ch07-glass", views::glass),
    ("ch07-panels", views::panels),
    ("ch07-lean", views::lean),
    ("ch08-screen", screens::screen),
    ("ch08-menu", screens::menu),
    ("ch08-info-bars", screens::info_bars),
    ("ch08-forces", screens::forces),
    ("ch08-recording", screens::recording),
    ("ch09-engines", ships::engines),
    ("ch09-throttle", ships::throttle),
    ("ch09-rotation", ships::rotation),
    ("ch09-translation", ships::translation),
    ("ch09-coasting", ships::coasting),
    ("ch10-keypads", controls::keypads),
    ("ch10-joystick", controls::joystick),
    ("ch10-dead-zone", controls::dead_zone),
    ("ch10-laptop", controls::laptop),
    ("ch11-directions", ships::directions),
    ("ch11-around-the-orbit", ships::around_the_orbit),
    ("ch11-level", ships::level),
    ("ch11-hold-altitude", ships::hold_altitude),
    ("ch12-forces", air::wing_forces),
    ("ch12-lift-curve", air::lift_curve),
    ("ch12-speed-and-height", air::speed_and_height),
    ("ch12-surfaces", air::surfaces),
    ("ch12-approach", air::approach),
    ("ch12-lights", air::lights),
    ("appa-keyboard", controls::keyboard_plain),
    ("appa-keyboard-ctrl", controls::keyboard_ctrl),
    ("appb-anatomy", files::anatomy),
    ("appb-frame", files::frame),
    ("appc-files", files::files),
];

/// Upright text for user interfaces, keys and headings.
fn sans(
    c: &mut Canvas,
    at: DVec2,
    text: &str,
    size: f64,
    anchor: Anchor,
    color: Color,
) {
    let style = Text {
        anchor,
        color,
        size,
        font: Font::Sans,
        ..Text::default()
    };
    c.text(at, text, style);
}

/// Text in a fixed grid, as in instruments and files.
fn mono(c: &mut Canvas, at: DVec2, text: &str, size: f64, color: Color) {
    let style = Text {
        anchor: Anchor::Left,
        color,
        size,
        font: Font::Mono,
        ..Text::default()
    };
    c.text(at, text, style);
}

/// A heading at the left edge of a part of the figure.
fn title(c: &mut Canvas, at: DVec2, text: &str) {
    let style = Text {
        anchor: Anchor::Left,
        font: Font::Sans,
        size: 12.5,
        bold: true,
        ..Text::default()
    };
    c.text(at, text, style);
}

/// Several lines of small text; `at` is the middle of the first one.
fn lines(c: &mut Canvas, at: DVec2, texts: &[&str], anchor: Anchor, color: Color) {
    let step = c.pt(14.0);
    for (text, row) in texts.iter().zip((0..).map(f64::from)) {
        c.note(at - v(0.0, row * step), text, anchor, color);
    }
}

/// A key as it looks on a keyboard.
fn key(c: &mut Canvas, center: DVec2, size: DVec2, label: &str, color: Color) {
    let half = size / 2.0;
    c.panel(center - half, center + half, Color::Paper, color);
    sans(c, center, label, 10.0, Anchor::Center, Color::Neutral);
}

/// The camera, looking in the direction `toward` (an angle).
fn camera(c: &mut Canvas, at: DVec2, toward: f64, color: Color) {
    let (ahead, side) = (unit(toward), unit(toward).perp());
    let place = |x: f64, y: f64| at + (ahead * x + side * y) * c.pt(1.0);
    let body = [(-14.0, 5.0), (0.0, 5.0), (0.0, -5.0), (-14.0, -5.0)];
    let lens = [(0.0, 2.0), (6.0, 5.0), (6.0, -5.0), (0.0, -2.0)];
    let [body, lens] = [body, lens].map(|part| part.map(|(x, y)| place(x, y)));
    c.fill(body, color, 1.0);
    c.fill(lens, color, 1.0);
}

/// A window of the planned program: a title bar and an empty area.
fn window(c: &mut Canvas, low: DVec2, high: DVec2, name: &str) {
    c.panel(low, high, Color::Paper, Color::Neutral);
    let bar = v(low.x, high.y - 18.0);
    c.fill(rectangle(bar, high), Color::Neutral, 0.16);
    for (i, color) in (0..).zip([Color::Red, Color::Amber, Color::Phosphor]) {
        c.disc(
            v(low.x + 11.0 + 12.0 * f64::from(i), high.y - 9.0),
            3.6,
            color,
        );
    }
    // In a narrow window the name makes room for the three dots.
    let room = if high.x - low.x < 150.0 { 16.0 } else { 0.0 };
    let middle = v(low.midpoint(high).x + room, high.y - 9.0);
    sans(c, middle, name, 10.0, Anchor::Center, Color::Neutral);
}

/// The exhaust of an engine: a flame that starts at `from`.
fn flame(c: &mut Canvas, from: DVec2, along: DVec2, width: f64) {
    let side = along.perp().normalize_or_zero() * width / 2.0;
    c.fill(
        [from + side, from - side, from + along],
        Color::Motion,
        0.55,
    );
}
