//! Chapters 1 and 2: air at rest.

use orbiter_core::atmosphere::{
    EARTH_2006, Exponential, Layered, MARS_2006, US_STANDARD_1976,
};
use orbiter_core::bodies::find;
use orbiter_core::glam::DVec2;
use volume_3::high_air::HighAir;
use volume_3::path::{Flight, runge_kutta};

use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, v};
use crate::plot::{Axis, Plot};

/// One of the situations of the high atmosphere.
type Column = fn(&HighAir) -> f64;

const LEFT: fn(Color) -> (Anchor, Color) = |color| (Anchor::Left, color);
const RIGHT: fn(Color) -> (Anchor, Color) = |color| (Anchor::Right, color);

pub fn column() -> Canvas {
    let mut c = Canvas::points(440.0, 262.0);
    let [left, right, ground, top] = [70.0, 170.0, 24.0, 246.0];
    c.fill(
        rectangle(v(20.0, 8.0), v(420.0, ground)),
        Color::Ground,
        1.0,
    );
    // Slices of equal weight: each reaches from one height to the next.
    let height = |part: f64| ground - 74.0 * f64::ln(1.0 - part);
    let edges = steps(0.0, 0.95, 19).map(height);
    for y in edges.filter(|y| *y < top) {
        c.stroke([v(left, y), v(right, y)], Color::Planet, 1.0, "");
    }
    c.fill(
        rectangle(v(left, ground), v(right, top)),
        Color::Planet,
        0.12,
    );
    let [low, high] = [108.0, 132.0];
    c.area(rectangle(v(left, low), v(right, high)), Color::Orbit);
    let middle = f64::midpoint(left, right);
    c.arrow(v(middle, 62.0), v(middle, low), Color::Frame);
    c.arrow(v(middle, 178.0), v(middle, high), Color::Motion);
    c.label(
        v(200.0, 82.0),
        "from below: 𝑝(ℎ) 𝐴",
        Anchor::Left,
        Color::Frame,
    );
    c.label(
        v(200.0, 158.0),
        "from above: 𝑝(ℎ + dℎ) 𝐴",
        Anchor::Left,
        Color::Motion,
    );
    c.label(
        v(200.0, 120.0),
        "weight of the slice: ϱ 𝑔 𝐴 dℎ",
        Anchor::Left,
        Color::Orbit,
    );
    c.dimension(v(48.0, low), v(48.0, high), "", Color::Neutral);
    c.label(v(38.0, 120.0), "dℎ", Anchor::Right, Color::Neutral);
    c.note(
        v(200.0, 226.0),
        "All slices between thin lines weigh the same.",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

pub fn planets() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("density, in kg/m³", [-9, 2]),
        Axis::linear("altitude, in km", [0.0, 250.0], 50.0),
    );
    // Pressure and density at the mean radius, from the original's planet files.
    let cases = [
        ("Earth", 101.4e3, 1.293, Color::Orbit, [2e-4, 84.0]),
        ("Mars", 0.61e3, 0.02, Color::Motion, [8e-9, 170.0]),
        ("Venus", 9.2e6, 65.0, Color::Frame, [1e-2, 146.0]),
        ("Titan", 1.46e5, 6.131, Color::Other, [2e-2, 224.0]),
    ];
    for (name, pressure, density, color, label) in cases {
        let gravity = find(name).expect("a body").surface_gravity();
        let air = Exponential {
            pressure,
            density,
            gravity,
        };
        plot.curve(
            steps(0.0, 250.0, 100).map(|km| (air.at(km * 1e3).density, km)),
            color,
        );
        let text = format!("{name}: 𝐻 = {:.1} km", air.scale_height() / 1e3);
        plot.label(label, DVec2::ZERO, &text, LEFT(color));
    }
    plot.finish()
}

pub fn fall_from_the_stratosphere() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("speed, in m/s", [0.0, 400.0], 50.0),
        Axis::linear("altitude, in km", [0.0, 40.0], 10.0),
    );
    // A person in a pressure suit: mass and drag area.
    let [mass, drag_area] = [130.0, 0.75];
    let start = Flight {
        time: 0.0,
        altitude: 39_000.0,
        distance: 0.0,
        speed: 0.1,
        angle: -std::f64::consts::FRAC_PI_2,
    };
    let path: Vec<_> = start
        .fly(0.1, |now| {
            v(-now.dynamic_pressure() * drag_area / mass, 0.0)
        })
        .take_while(|now| now.altitude > 0.0)
        .collect();
    let sound = steps(0.0, 39_800.0, 200)
        .map(|h| (US_STANDARD_1976.speed_of_sound(h), h / 1e3));
    plot.dashed(sound, Color::Frame);
    plot.curve(
        path.iter().map(|now| (now.speed, now.altitude / 1e3)),
        Color::Orbit,
    );
    plot.label(
        [308.0, 8.0],
        v(8.0, 0.0),
        "speed of sound",
        LEFT(Color::Frame),
    );
    let fastest = path.iter().max_by(|a, b| a.speed.total_cmp(&b.speed));
    if let Some(fastest) = fastest {
        let [speed, km] = [fastest.speed, fastest.altitude / 1e3];
        plot.dot(speed, km, Color::Motion);
        let text = format!("after {:.0} s: {speed:.0} m/s", fastest.time);
        plot.label([speed, km], v(-98.0, 0.0), &text, RIGHT(Color::Motion));
    }
    for (seconds, offset) in [
        (20.0, v(4.0, -12.0)),
        (90.0, v(6.0, -10.0)),
        (180.0, v(8.0, -5.0)),
    ] {
        if let Some(now) = path.iter().find(|now| now.time >= seconds) {
            let km = now.altitude / 1e3;
            plot.dot(now.speed, km, Color::Orbit);
            let text = format!("{seconds:.0} s");
            plot.label([now.speed, km], offset, &text, LEFT(Color::Orbit));
        }
    }
    plot.finish()
}

pub fn temperature() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("temperature, in K", [150.0, 300.0], 25.0),
        Axis::linear("altitude, in km", [0.0, 120.0], 20.0),
    );
    let profile = |air: Layered, top: f64| {
        steps(0.0, top, 600).map(move |km| (air.at(km * 1e3).temperature, km))
    };
    plot.curve(profile(US_STANDARD_1976, 86.0), Color::Orbit);
    plot.dashed(profile(EARTH_2006, 120.0), Color::Motion);
    plot.curve(profile(MARS_2006, 120.0), Color::Other);
    plot.label(
        [240.0, 65.0],
        v(6.0, 8.0),
        "US Standard 1976",
        LEFT(Color::Orbit),
    );
    plot.label(
        [226.0, 113.0],
        v(6.0, 0.0),
        "Earth, 2006",
        LEFT(Color::Motion),
    );
    plot.label([165.0, 60.0], v(8.0, 0.0), "Mars, 2006", LEFT(Color::Other));
    plot.label(
        [238.0, 13.5],
        v(0.0, 0.0),
        "troposphere: 6.5 K less per km",
        LEFT(Color::Neutral),
    );
    plot.label(
        [217.0, 24.0],
        v(24.0, 0.0),
        "even temperature",
        LEFT(Color::Neutral),
    );
    plot.finish()
}

pub fn density() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("density, in kg/m³", [-15, 1]),
        Axis::linear("altitude, in km", [0.0, 1000.0], 200.0),
    );
    let low = steps(0.0, 200.0, 200).map(|km| (EARTH_2006.at(km * 1e3).density, km));
    let column = |of: Column| {
        steps(100.0, 1000.0, 18).map(move |km| (of(&HighAir::at(km * 1e3)), km))
    };
    for (low, high, color) in [
        (
            column(|air| air.quiet),
            column(|air| air.active),
            Color::Sun,
        ),
        (column(|air| air.night), column(|air| air.day), Color::Orbit),
    ] {
        let high: Vec<_> = high.collect();
        let corners: Vec<_> = low
            .chain(high.into_iter().rev())
            .map(|(density, km)| plot.at(density.max(1e-15), km))
            .collect();
        plot.canvas().fill(corners, color, 0.3);
    }
    plot.dashed(low, Color::Motion);
    plot.label(
        [1e-13, 60.0],
        v(4.0, 0.0),
        "Earth, 2006: ends at 200 km",
        LEFT(Color::Motion),
    );
    plot.label(
        [1e-12, 740.0],
        v(16.0, 0.0),
        "from a quiet to an active Sun",
        LEFT(Color::Sun),
    );
    plot.label(
        [2e-12, 640.0],
        v(16.0, 0.0),
        "from night to day, as Orbiter has it",
        LEFT(Color::Orbit),
    );
    let station = [3.5e-12, 415.0];
    plot.dot(station[0], station[1], Color::Neutral);
    plot.label(
        station,
        v(26.0, 0.0),
        "the International Space Station",
        LEFT(Color::Neutral),
    );
    plot.finish()
}

pub fn decay() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("time, in days", [0.0, 1200.0], 200.0),
        Axis::linear("altitude, in km", [150.0, 450.0], 50.0),
    );
    let earth = find("Earth").expect("a body");
    // Drag coefficient times area over mass, as for the International Space Station.
    let drag_area_per_mass = 2.2 * 1000.0 / 420e3;
    const DAY: f64 = 86_400.0;
    let sink = |column: Column| {
        let rate = move |[a]: [f64; 1]| {
            let density = column(&HighAir::at(a - earth.radius));
            [-density * (earth.mu() * a).sqrt() * drag_area_per_mass * DAY]
        };
        std::iter::successors(Some([earth.radius + 420e3]), move |a| {
            Some(runge_kutta(*a, 0.5, rate))
        })
        .map(move |[a]| (a - earth.radius) / 1e3)
        .zip((0..).map(|i| f64::from(i) * 0.5))
        .map(|(km, day)| (day, km))
        .take_while(|(day, km)| *day < 1200.0 && *km > 155.0)
        .collect::<Vec<_>>()
    };
    let cases: [(Column, Color); 3] = [
        (|air| air.quiet, Color::Frame),
        (|air| (air.night * air.day).sqrt(), Color::Orbit),
        (|air| air.active, Color::Motion),
    ];
    for (column, color) in cases {
        let path = sink(column);
        let end = path.last().copied().unwrap_or_default();
        plot.curve(path, color);
        if end.0 < 1100.0 {
            let text = format!("{:.0} days", end.0);
            plot.label([end.0, 155.0], v(6.0, 6.0), &text, LEFT(color));
        }
    }
    plot.label(
        [600.0, 418.0],
        v(0.0, 8.0),
        "a quiet Sun, night air",
        LEFT(Color::Frame),
    );
    plot.label(
        [400.0, 325.0],
        v(0.0, 0.0),
        "the Sun that Orbiter assumes",
        LEFT(Color::Orbit),
    );
    plot.label(
        [238.0, 262.0],
        v(6.0, 0.0),
        "an active Sun, day air",
        LEFT(Color::Motion),
    );
    plot.finish()
}
