//! Chapters 1 to 3: what the program is, and the first minutes with it.

use std::f64::consts::PI;

use orbiter_core::bodies::{Body, find};
use orbiter_core::constants::ASTRONOMICAL_UNIT;

use super::{camera, flame, key, lines, sans, title};
use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, v};
use crate::shapes::{block, planet, ship, sun};

fn body(name: &str) -> &'static Body {
    find(name).expect("a body of the table")
}

/// The same thirty seconds of thrust in a film and in space.
pub fn no_brakes() -> Canvas {
    const ACCELERATION: f64 = 10.0;
    const BURN: f64 = 30.0;
    const COAST: f64 = 60.0;
    let mut c = Canvas::points(440.0, 210.0);
    let top_speed = ACCELERATION * BURN;
    let burned = |t: f64| ACCELERATION * t * t / 2.0;
    // In a film the ship loses its speed when the engine stops, as a boat does.
    let film = |t: f64| match t - BURN {
        coasting if coasting > 0.0 => {
            burned(BURN) + top_speed * 9.0 * (1.0 - (-coasting / 9.0).exp())
        }
        _ => burned(t),
    };
    let real = |t: f64| match (t - BURN, t - BURN - COAST) {
        (_, braking) if braking > 0.0 => {
            burned(BURN) + top_speed * (COAST + braking) - burned(braking)
        }
        (coasting, _) if coasting > 0.0 => burned(BURN) + top_speed * coasting,
        _ => burned(t),
    };
    let end = 2.0 * BURN + COAST;
    let scale = 390.0 / real(end);
    let place = |x: f64, y: f64| v(22.0 + x * scale, y);

    title(&mut c, v(8.0, 198.0), "In many films and games");
    title(&mut c, v(8.0, 108.0), "In space, and in this simulator");
    for (y, path) in [(150.0, &film as &dyn Fn(f64) -> f64), (56.0, &real)] {
        c.line(place(0.0, y), place(real(end), y), Color::Faint);
        for t in steps(0.0, end, 12) {
            c.dot(place(path(t), y), Color::Orbit);
        }
    }
    let shown = [
        (150.0, film(15.0), 0.0, true),
        (150.0, film(end), 0.0, false),
        (56.0, real(15.0), 0.0, true),
        (56.0, real(60.0), 0.0, false),
        (56.0, real(105.0), PI, true),
    ];
    for (y, x, heading, burning) in shown {
        let at = place(x, y + 18.0);
        let ahead = v(heading.cos(), 0.0);
        if burning {
            flame(&mut c, at - ahead * 11.0, -ahead * 16.0, 7.0);
        }
        ship(&mut c, at, heading, 30.0, Color::Neutral);
    }
    let notes = [
        (
            film(end) + 1500.0,
            168.0,
            "engine off: the ship stops",
            Anchor::Left,
        ),
        (0.0, 36.0, "30 s of thrust", Anchor::Left),
        (
            real(60.0),
            36.0,
            "engine off, still 300 m/s",
            Anchor::Center,
        ),
        (real(end), 36.0, "turned around, 30 s", Anchor::Right),
    ];
    for (x, y, text, anchor) in notes {
        c.note(place(x, y), text, anchor, Color::Neutral);
    }
    c.note(
        v(220.0, 14.0),
        "The dots are ten seconds apart.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// A time in the unit that people would use for it.
fn duration(seconds: f64) -> String {
    let (value, unit) = match seconds {
        s if s < 100.0 => (s, "seconds"),
        s if s < 6000.0 => (s / 60.0, "minutes"),
        s if s < 172_800.0 => (s / 3600.0, "hours"),
        s if s < 6e7 => (s / 86_400.0, "days"),
        s => (s / 3.155_76e7, "years"),
    };
    let decimals = usize::from(value < 10.0);
    format!("{value:.decimals$} {unit}")
}

/// Distances on a scale of powers of ten, and how long the station would need for them.
pub fn distances() -> Canvas {
    let mut c = Canvas::points(440.0, 236.0);
    let speed = body("Earth").circular_speed(400e3);
    let neptune = body("Neptune").orbit.expect("an orbit").semi_major_axis;
    let moon = body("Moon").orbit.expect("an orbit").semi_major_axis;
    let rows = [
        ("the Shuttle's runway in Florida", 4.6e3),
        ("up to the Space Station", 400e3),
        ("through the Earth", 2.0 * body("Earth").radius),
        ("to the Moon", moon),
        ("to the Sun", ASTRONOMICAL_UNIT),
        ("from the Sun to Neptune", neptune),
    ];
    let x = |meters: f64| 170.0 + (meters / 1e3).log10() * 17.0;
    c.note(v(8.0, 224.0), "How far", Anchor::Left, Color::Neutral);
    c.note(
        v(432.0, 224.0),
        &format!("at {:.1} km/s", speed / 1e3),
        Anchor::Right,
        Color::Motion,
    );
    for exponent in (0..=9).step_by(3) {
        let meters = 10f64.powi(exponent + 3);
        c.line(v(x(meters), 34.0), v(x(meters), 212.0), Color::Faint);
        let name = ["1 km", "1000 km", "1 million", "1 billion"][exponent as usize / 3];
        c.note(v(x(meters), 22.0), name, Anchor::Center, Color::Neutral);
    }
    for ((name, meters), row) in rows.into_iter().zip((0..).map(f64::from)) {
        let y = 196.0 - row * 29.0;
        let [low, high] = [v(x(1e3), y - 8.0), v(x(meters), y + 8.0)];
        c.fill(rectangle(low, high), Color::Orbit, 0.7);
        c.note(v(162.0, y), name, Anchor::Right, Color::Neutral);
        let time = duration(meters / speed);
        c.note(v(432.0, y), &time, Anchor::Right, Color::Motion);
    }
    c.note(
        v(220.0, 7.0),
        "each step of the scale is a thousand times longer",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// The five milestones, and what a pilot gets from each.
pub fn milestones() -> Canvas {
    let mut c = Canvas::points(440.0, 170.0);
    let stages: [(&str, &[&str]); 5] = [
        ("M1", &["the right", "positions", "of planets"]),
        ("M2", &["look around", "at any date,", "time warp"]),
        ("M3", &["fly ships in", "space, dock,", "the Moon"]),
        ("M4", &["air, runways,", "launch and", "landing"]),
        ("M5", &["cockpits,", "launchpad,", "recordings"]),
    ];
    c.arrow(v(6.0, 60.0), v(434.0, 60.0), Color::Neutral);
    for ((name, gains), i) in stages.into_iter().zip((0..).map(f64::from)) {
        let x = 80.0 + i * 79.6;
        block(&mut c, v(x, 108.0), v(76.0, 60.0), gains, Color::Orbit);
        c.line(v(x, 60.0), v(x, 78.0), Color::Orbit);
        c.dot(v(x, 60.0), Color::Orbit);
        title(&mut c, v(x - 9.0, 151.0), name);
    }
    c.dot(v(22.0, 60.0), Color::Motion);
    c.arrow(v(22.0, 30.0), v(22.0, 54.0), Color::Motion);
    lines(
        &mut c,
        v(8.0, 21.0),
        &["today: a view of the Earth, the Moon and the Sun"],
        Anchor::Left,
        Color::Motion,
    );
    c
}

/// What the mouse does in today's program.
pub fn dragging() -> Canvas {
    let mut c = Canvas::points(440.0, 292.0);
    let center = v(168.0, 146.0);
    let radius = 38.0;
    let distance = 3.2 * radius;
    let limit = 0.98 * PI / 2.0;
    planet(&mut c, center, radius, 0.5);
    c.stroke(
        steps(-limit, limit, 60).map(|a| center + crate::canvas::unit(a) * distance),
        Color::Faint,
        1.6,
        "",
    );
    let now = 0.42;
    let eye = center + crate::canvas::unit(now) * distance;
    c.dashed(eye, center, Color::Faint);
    c.turn(center, distance, [now + 0.14, now + 0.75], Color::Motion);
    c.turn(center, distance, [now - 0.1, now - 0.65], Color::Motion);
    let ray = crate::canvas::unit(now);
    c.arrow(eye + ray * 10.0, eye + ray * 62.0, Color::Frame);
    c.arrow(eye - ray * 12.0, eye - ray * 50.0, Color::Frame);
    camera(&mut c, eye, now + PI, Color::Neutral);
    lines(
        &mut c,
        v(300.0, 262.0),
        &["drag: the camera moves", "around the Earth"],
        Anchor::Left,
        Color::Motion,
    );
    lines(
        &mut c,
        v(318.0, 150.0),
        &[
            "scroll: the distance",
            "changes, from just",
            "above the ground to",
            "100 Earth radii",
        ],
        Anchor::Left,
        Color::Frame,
    );
    c.note(
        center + v(-6.0, 134.0),
        "it stops just before the poles",
        Anchor::Right,
        Color::Neutral,
    );
    c.dot(
        center + crate::canvas::unit(limit) * distance,
        Color::Neutral,
    );
    c.dot(
        center + crate::canvas::unit(-limit) * distance,
        Color::Neutral,
    );
    c.note(
        center - v(0.0, radius + 13.0),
        "Earth",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// Earth and Moon at their true sizes and distance.
pub fn true_scale() -> Canvas {
    let mut c = Canvas::points(440.0, 132.0);
    let earth = body("Earth").radius;
    let moon = body("Moon");
    let distance = moon.orbit.expect("an orbit").semi_major_axis;
    let scale = 4.0 / earth;
    let y = 74.0;
    let x = |meters: f64| 20.0 + meters * scale;
    c.line(v(x(0.0), y), v(434.0, y), Color::Faint);
    c.disc(v(x(0.0), y), earth * scale, Color::Planet);
    c.disc(v(x(distance), y), moon.radius * scale, Color::Neutral);
    c.note(v(6.0, y - 34.0), "Earth", Anchor::Left, Color::Neutral);
    c.note(
        v(x(distance), y + 18.0),
        "Moon",
        Anchor::Center,
        Color::Neutral,
    );
    c.dimension(
        v(x(0.0), y - 18.0),
        v(x(distance), y - 18.0),
        &format!("{:.0} Earth radii", distance / earth),
        Color::Orbit,
    );
    for (radii, name) in [(3.2, "start"), (100.0, "farthest")] {
        let at = v(x(radii * earth), y);
        c.line(at - v(0.0, 6.0), at + v(0.0, 34.0), Color::Motion);
        let anchor = if radii < 50.0 {
            Anchor::Left
        } else {
            Anchor::Right
        };
        let side = if radii < 50.0 { 4.0 } else { -4.0 };
        let text = format!("the camera's {name} distance");
        c.note(at + v(side, 38.0), &text, anchor, Color::Motion);
    }
    let point = 0.0254 / 72.0;
    let sun_away = ASTRONOMICAL_UNIT * scale * point;
    let sun_size = 2.0 * body("Sun").radius * scale * point;
    c.note(
        v(220.0, 16.0),
        &format!(
            "In this picture the Sun would be {:.0} cm large and {sun_away:.0} m away.",
            sun_size * 100.0
        ),
        Anchor::Center,
        Color::Neutral,
    );
    sun(&mut c, v(424.0, 16.0), 4.0);
    c
}

/// A card with the keys that matter most.
pub fn ten_keys() -> Canvas {
    let mut c = Canvas::points(440.0, 218.0);
    let cards: [(&[&str], &str); 10] = [
        (&["F1"], "cockpit or outside view"),
        (&["Ctrl", "P"], "pause and continue"),
        (&["T"], "time ten times faster"),
        (&["R"], "time ten times slower"),
        (&["F4"], "menu always or on demand"),
        (&["Num +"], "main engines, while pressed"),
        (&["Num 5"], "stop turning"),
        (&["["], "nose into the flight direction"),
        (&["H"], "change the head-up display"),
        (&["Ctrl", "S"], "save this moment"),
    ];
    for ((keys, meaning), i) in cards.into_iter().zip(0u32..) {
        let (column, row) = (f64::from(i / 5), f64::from(i % 5));
        let left = 6.0 + column * 214.0;
        let y = 198.0 - row * 40.0;
        let width = 40.0;
        let end = keys.iter().fold(left, |x, name| {
            key(
                &mut c,
                v(x + width / 2.0, y),
                v(width, 26.0),
                name,
                Color::Orbit,
            );
            x + width + 4.0
        });
        sans(
            &mut c,
            v(end + 3.0, y),
            meaning,
            9.6,
            Anchor::Left,
            Color::Neutral,
        );
    }
    c
}
