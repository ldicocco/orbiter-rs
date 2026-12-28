//! Part III, and Appendix B: planets, moons and what disturbs them.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use orbiter_core::bodies::{BODIES, find};
use orbiter_core::constants::DAY;
use orbiter_core::glam::{DQuat, DVec2, DVec3};

use crate::canvas::{Anchor, Canvas, Color, ring, steps, unit, v};
use crate::orbit::{Ellipse, Projection};
use crate::plot::{Axis, Plot};
use crate::shapes::{planet, sun};

/// The amplitudes of the longest series of the Earth's heliocentric longitude in VSOP87, in
/// units of 1e-8 radians, as abridged by J. Meeus (*Astronomical Algorithms*, Appendix III).
/// The first, constant term is left out.
const EARTH_L0: [f64; 63] = [
    3_341_656.0,
    34_894.0,
    3_497.0,
    3_418.0,
    3_136.0,
    2_676.0,
    2_343.0,
    1_324.0,
    1_273.0,
    1_199.0,
    990.0,
    902.0,
    857.0,
    780.0,
    753.0,
    505.0,
    492.0,
    357.0,
    317.0,
    284.0,
    271.0,
    243.0,
    206.0,
    205.0,
    202.0,
    156.0,
    132.0,
    126.0,
    115.0,
    103.0,
    102.0,
    102.0,
    99.0,
    98.0,
    86.0,
    85.0,
    85.0,
    80.0,
    79.0,
    75.0,
    74.0,
    74.0,
    70.0,
    62.0,
    61.0,
    57.0,
    56.0,
    56.0,
    52.0,
    52.0,
    51.0,
    49.0,
    41.0,
    41.0,
    39.0,
    37.0,
    37.0,
    36.0,
    36.0,
    33.0,
    30.0,
    30.0,
    25.0,
];

pub fn series() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("number of the term", [0.0, 65.0], 10.0),
        Axis::log("size along the orbit, in km", [1, 7]),
    );
    const KM_PER_UNIT: f64 = 1e-8 * 1.496e8;
    for (amplitude, number) in EARTH_L0.iter().zip((1..).map(f64::from)) {
        let size = amplitude * KM_PER_UNIT;
        plot.curve([(number, 10.0), (number, size)], Color::Orbit);
        plot.dot(number, size, Color::Orbit);
    }
    let style = (Anchor::Left, Color::Neutral);
    plot.label([1.0, 5e6], v(10.0, 0.0), "the ellipse itself", style);
    let radius = find("Earth").expect("a body").radius / 1e3;
    plot.dashed([(0.0, radius), (65.0, radius)], Color::Motion);
    plot.label(
        [30.0, radius],
        v(0.0, 9.0),
        "the Earth's radius",
        (Anchor::Left, Color::Motion),
    );
    plot.finish()
}

/// The mean longitude and the longitude of the perihelion at J2000, in degrees, from
/// E. M. Standish's table of approximate elements (JPL).
const LONGITUDES: [(&str, f64, f64); 8] = [
    ("Mercury", 252.250_32, 77.457_80),
    ("Venus", 181.979_10, 131.602_47),
    ("Earth", 100.464_57, 102.937_68),
    ("Mars", -4.553_43, -23.943_63),
    ("Jupiter", 34.396_44, 14.728_48),
    ("Saturn", 49.954_24, 92.598_88),
    ("Uranus", 313.238_10, 170.954_28),
    ("Neptune", -55.120_03, 44.964_76),
];

/// Draws orbits from above at J2000, `scale` meters to a unit.
fn draw_orbits(c: &mut Canvas, planets: &[(&str, f64, f64)], scale: f64) {
    for &(name, longitude, perihelion) in planets {
        let orbit = find(name).and_then(|body| body.orbit).expect("an orbit");
        let ellipse = Ellipse {
            a: orbit.semi_major_axis / scale,
            e: orbit.eccentricity,
        };
        let turn = |p: DVec2| unit(perihelion.to_radians()).rotate(p);
        c.curve(ellipse.points().map(turn), Color::Faint);
        let mean = (longitude - perihelion).to_radians();
        // The last sixth of the way, to show the direction.
        let trail = steps(mean - TAU / 6.0, mean, 40);
        c.curve(trail.map(|m| turn(ellipse.at_mean(m))), Color::Orbit);
        let at = turn(ellipse.at_mean(mean));
        c.dot(turn(ellipse.at_mean(0.0)), Color::Motion);
        c.disc(at, c.pt(5.0), Color::Planet);
        c.note(
            at + at.normalize() * c.pt(20.0),
            name,
            Anchor::Center,
            Color::Neutral,
        );
    }
    sun(c, DVec2::ZERO, c.pt(6.0));
}

pub fn inner_planets() -> Canvas {
    let mut c = Canvas::new(v(-1.85, -1.75), v(3.7, 3.5), 130.0);
    draw_orbits(&mut c, &LONGITUDES[..4], 1.496e11);
    c.arrow(v(1.2, -1.6), v(1.75, -1.6), Color::Neutral);
    c.note(
        v(1.12, -1.6),
        "vernal equinox ϒ",
        Anchor::Right,
        Color::Neutral,
    );
    c
}

pub fn outer_planets() -> Canvas {
    let mut c = Canvas::new(v(-32.5, -32.5), v(65.0, 65.0), 7.4);
    draw_orbits(&mut c, &LONGITUDES[4..], 1.496e11);
    c
}

pub fn moons_of_jupiter() -> Canvas {
    let jupiter = find("Jupiter").expect("a body");
    let mut c = Canvas::new(v(-30.5, -27.6), v(60.0, 29.6), 9.6);
    // Time runs downward; a day is `DAY_HEIGHT` radii of Jupiter high.
    const DAY_HEIGHT: f64 = 3.6;
    for day in 0..=7 {
        let y = -f64::from(day) * DAY_HEIGHT;
        c.stroke([v(-27.0, y), v(27.0, y)], Color::Faint, 0.6, "");
        c.note(v(-27.5, y), &day.to_string(), Anchor::Right, Color::Neutral);
    }
    c.note(v(-27.5, 0.9), "day", Anchor::Right, Color::Neutral);
    c.fill(
        [v(-1.0, 0.0), v(1.0, 0.0), v(1.0, -25.2), v(-1.0, -25.2)],
        Color::Sun,
        0.5,
    );
    // The longitudes at the start obey Laplace's relation: l1 - 3 l2 + 2 l3 = 180°.
    let moons = [
        ("Io", PI, Color::Motion),
        ("Europa", 0.0, Color::Orbit),
        ("Ganymede", 0.0, Color::Frame),
        ("Callisto", 2.0, Color::Other),
    ];
    for (name, longitude, color) in moons {
        let distance = find(name)
            .and_then(|moon| moon.orbit)
            .expect("an orbit")
            .semi_major_axis;
        let rate = (jupiter.mu() / distance.powi(3)).sqrt() * DAY;
        let reach = distance / jupiter.radius;
        let place = |day: f64| {
            let x = (longitude + rate * day).sin() * reach;
            v(x, -day * DAY_HEIGHT)
        };
        c.curve(steps(0.0, 7.0, 400).map(place), color);
        let label = match name {
            "Io" => v(0.0, -26.3),
            "Europa" => v(-12.5, -10.0),
            "Ganymede" => v(19.0, -6.4),
            _ => v(21.5, -2.4),
        };
        c.note(label, name, Anchor::Center, color);
    }
    c
}

pub fn two_kinds_of_day() -> Canvas {
    let mut c = Canvas::new(v(-1.0, -0.8), v(6.6, 4.1), 88.0);
    sun(&mut c, DVec2::ZERO, 0.28);
    let radius = 4.3;
    c.stroke(
        steps(-0.12, 0.85, 60).map(|a| unit(a) * radius),
        Color::Faint,
        1.4,
        "",
    );
    // A day's motion is about 1 degree; the drawing makes it 32.
    let step = 32f64.to_radians();
    for angle in [0.0, step] {
        let center = unit(angle) * radius;
        planet(&mut c, center, 0.42, angle + PI);
        c.dashed(center, center - unit(angle) * (radius - 0.4), Color::Sun);
        c.arrow(center - v(0.42, 0.0), center - v(1.05, 0.0), Color::Motion);
    }
    let later = unit(step) * radius;
    c.arrow(
        later - unit(step) * 0.42,
        later - unit(step) * 1.05,
        Color::Orbit,
    );
    c.turn(later, 0.8, [PI, PI + step], Color::Orbit);
    c.turn(later, 0.6, [0.4, 0.4 + 1.4], Color::Neutral);
    c.note(v(4.85, 0.0), "noon", Anchor::Left, Color::Neutral);
    c.note(
        later + v(-1.1, 0.1),
        "one turn later:",
        Anchor::Right,
        Color::Motion,
    );
    c.note(
        later + v(-1.1, -0.08),
        "23 h 56 min 4 s",
        Anchor::Right,
        Color::Motion,
    );
    c.note(
        later + v(-1.3, -0.62),
        "noon again: 24 h",
        Anchor::Right,
        Color::Orbit,
    );
    c
}

pub fn precession() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -1.75), v(5.4, 4.3), 96.0);
    let view = Projection {
        azimuth: -FRAC_PI_2 - 0.35,
        elevation: 0.25,
    };
    let obliquity = 23.44f64.to_radians();
    let axis = |angle: f64| {
        let (sin, cos) = angle.sin_cos();
        DVec3::new(
            obliquity.sin() * cos,
            obliquity.sin() * sin,
            obliquity.cos(),
        )
    };
    let ecliptic = steps(0.0, TAU, 96)
        .map(|t| view.place(DVec3::new(t.cos(), t.sin(), 0.0) * 2.2));
    c.area(ecliptic, Color::Frame);
    planet(&mut c, DVec2::ZERO, 0.85, 0.4);
    let now = axis(2.9);
    let north = DQuat::from_rotation_arc(DVec3::Z, now);
    let equator = steps(0.0, TAU, 120)
        .map(|t| north * DVec3::new(t.cos(), t.sin(), 0.0) * 0.85)
        .filter(|p| view.depth(*p) > 0.0);
    let mut front: Vec<_> = equator.map(|p| view.place(p)).collect();
    front.sort_by(|a, b| a.x.total_cmp(&b.x));
    c.curve(front, Color::Orbit);
    c.stroke(
        steps(0.0, TAU, 96).map(|t| view.place(axis(t) * 2.0)),
        Color::Motion,
        1.4,
        "5 4",
    );
    c.dashed(DVec2::ZERO, view.place(DVec3::Z * 2.2), Color::Frame);
    c.arrow(view.place(now * 0.85), view.place(now * 2.0), Color::Orbit);
    c.line(
        view.place(now * -0.85),
        view.place(now * -1.3),
        Color::Orbit,
    );
    c.arrow(
        view.place(axis(4.35) * 2.0),
        view.place(axis(4.15) * 2.0),
        Color::Motion,
    );
    c.note(
        view.place(DVec3::Z * 2.35),
        "pole of the ecliptic",
        Anchor::Center,
        Color::Frame,
    );
    c.note(
        v(1.05, 1.95),
        "26 000 years for one round",
        Anchor::Left,
        Color::Motion,
    );
    c.note(
        view.place(now * 2.0) + v(-0.12, 0.05),
        "axis today",
        Anchor::Right,
        Color::Orbit,
    );
    c.note(v(-0.13, 1.25), "23.4°", Anchor::Left, Color::Neutral);
    c.note(v(1.55, -0.62), "ecliptic", Anchor::Center, Color::Frame);
    c
}

pub fn ground_track() -> Canvas {
    let earth = find("Earth").expect("a body");
    let mut plot = Plot::new(
        Axis::linear("longitude, in degrees", [-180.0, 180.0], 30.0),
        Axis::linear("latitude, in degrees", [-90.0, 90.0], 30.0),
    );
    let inclination = 51.64f64.to_radians();
    let period = earth.circular_period(420e3);
    let track = |time: f64| {
        let along = TAU * time / period;
        let latitude = (inclination.sin() * along.sin()).asin();
        let inertial = (inclination.cos() * along.sin()).atan2(along.cos());
        let longitude = inertial - TAU * time / earth.rotation - 0.8;
        let wrapped = (longitude + PI).rem_euclid(TAU) - PI;
        (wrapped.to_degrees(), latitude.to_degrees())
    };
    for (orbit, color) in [
        (0.0, Color::Orbit),
        (1.0, Color::Frame),
        (2.0, Color::Other),
    ] {
        let points: Vec<_> = steps(orbit, orbit + 1.0, 720)
            .map(|t| track(t * period))
            .collect();
        // A new piece begins where the track leaves the map on the right.
        for piece in points.chunk_by(|a, b| b.0 > a.0) {
            plot.curve(piece.iter().copied(), color);
        }
        let (longitude, latitude) = track(orbit * period);
        plot.dot(longitude, latitude, color);
        let text = format!("{:.0}", orbit + 1.0);
        plot.label(
            [longitude, latitude],
            v(7.0, -9.0),
            &text,
            (Anchor::Left, color),
        );
    }
    let shift = TAU.to_degrees() * period / earth.rotation;
    let text = format!("each revolution starts {shift:.1}° farther west");
    plot.label(
        [-60.0, -75.0],
        DVec2::ZERO,
        &text,
        (Anchor::Center, Color::Neutral),
    );
    plot.finish()
}

/// The pieces of the curve `f = level`, found cell by cell (marching squares).
fn contour(
    f: impl Fn(DVec2) -> f64,
    [low, high]: [DVec2; 2],
    cells: u32,
    level: f64,
) -> Vec<[DVec2; 2]> {
    let size = (high - low) / f64::from(cells);
    let corner = |i: u32, j: u32| low + size * v(f64::from(i), f64::from(j));
    let cross = |a: DVec2, b: DVec2| {
        let [fa, fb] = [f(a) - level, f(b) - level];
        ((fa < 0.0) != (fb < 0.0)).then(|| a.lerp(b, fa / (fa - fb)))
    };
    let cell = |i: u32, j: u32| {
        let corners = [
            corner(i, j),
            corner(i + 1, j),
            corner(i + 1, j + 1),
            corner(i, j + 1),
        ];
        let edges = [(0, 1), (1, 2), (2, 3), (3, 0)];
        let cuts: Vec<_> = edges
            .iter()
            .filter_map(|&(a, b)| cross(corners[a], corners[b]))
            .collect();
        cuts.as_chunks::<2>().0.to_vec()
    };
    (0..cells)
        .flat_map(|j| (0..cells).map(move |i| (i, j)))
        .flat_map(|(i, j)| cell(i, j))
        .collect()
}

pub fn lagrange() -> Canvas {
    let [earth, moon] = ["Earth", "Moon"].map(|name| find(name).expect("a body").mass);
    let share = moon / (earth + moon);
    let [at_earth, at_moon] = [v(-share, 0.0), v(1.0 - share, 0.0)];
    let mut c = Canvas::new(v(-1.45, -1.25), v(2.95, 2.5), 180.0);
    // Jacobi's constant of a body at rest in the frame that turns with the Moon.
    let jacobi = |p: DVec2| {
        let pull = (1.0 - share) / p.distance(at_earth) + share / p.distance(at_moon);
        p.length_squared() + 2.0 * pull
    };
    // The points on the line are where the forces cancel: the slope of `jacobi` is zero.
    let slope = |x: f64| (jacobi(v(x + 1e-6, 0.0)) - jacobi(v(x - 1e-6, 0.0))) / 2e-6;
    let zero = |mut low: f64, mut high: f64| {
        for _ in 0..60 {
            let middle = low.midpoint(high);
            match slope(low) * slope(middle) > 0.0 {
                true => low = middle,
                false => high = middle,
            }
        }
        v(low, 0.0)
    };
    let line = [zero(0.6, 0.95), zero(1.02, 1.5), zero(-1.5, -0.6)];
    let area = [v(-1.45, -1.25), v(1.5, 1.25)];
    let mut draw = |level: f64, color: Color| {
        for piece in contour(jacobi, area, 240, level) {
            c.stroke(piece, color, 1.0, "");
        }
    };
    for (point, color) in line.iter().zip([Color::Orbit, Color::Frame, Color::Other]) {
        draw(jacobi(*point), color);
    }
    draw(2.997, Color::Faint);
    draw(3.6, Color::Faint);
    let triangle = [1.0, -1.0].map(|side| v(0.5 - share, side * 0.75f64.sqrt()));
    for peak in triangle {
        c.dashed(at_earth, peak, Color::Neutral);
        c.dashed(at_moon, peak, Color::Neutral);
    }
    c.disc(at_earth, 0.05, Color::Planet);
    c.disc(at_moon, 0.025, Color::Ground);
    let shifts = [
        v(-0.07, 0.07),
        v(0.08, 0.07),
        v(0.08, 0.07),
        v(0.0, 0.09),
        v(0.0, -0.09),
    ];
    for ((point, shift), i) in line.iter().chain(&triangle).zip(shifts).zip(1..) {
        c.dot(*point, Color::Motion);
        c.label(
            *point + shift,
            &format!("L{i}"),
            Anchor::Center,
            Color::Motion,
        );
    }
    c.note(
        at_earth + v(0.0, -0.1),
        "Earth",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(
        at_moon + v(0.0, -0.09),
        "Moon",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn influence() -> Canvas {
    let planets: Vec<_> = BODIES
        .iter()
        .filter_map(|body| {
            let center = find(body.orbit?.around)?;
            Some((body, body.sphere_of_influence(center)? / 1e3))
        })
        .collect();
    let mut plot = Plot::sized(
        Axis::log("km", [3, 9]),
        Axis::linear("", [0.0, planets.len() as f64], 100.0),
        v(580.0, 340.0),
    );
    for ((body, influence), row) in
        planets.iter().rev().zip((0..).map(|i| f64::from(i) + 0.5))
    {
        let radius = body.radius / 1e3;
        for (from, to, color) in [
            (1e3, radius, Color::Neutral),
            (radius, *influence, Color::Orbit),
        ] {
            let [low, high] = [plot.at(from, row - 0.32), plot.at(to, row + 0.32)];
            plot.canvas().fill(
                [low, v(high.x, low.y), high, v(low.x, high.y)],
                color,
                0.45,
            );
        }
        let style = (Anchor::Right, Color::Neutral);
        plot.label([1e3, row], v(-5.0, 0.0), body.name, style);
        let text = format!("{:.0} radii", influence / radius);
        plot.label(
            [*influence, row],
            v(6.0, 0.0),
            &text,
            (Anchor::Left, Color::Orbit),
        );
    }
    plot.finish()
}

pub fn bulge() -> Canvas {
    let mut c = Canvas::new(v(-3.1, -1.9), v(6.2, 3.9), 92.0);
    let globe = ring(DVec2::ZERO, 1.0).map(|p| p * v(1.15, 0.9));
    c.fill(globe, Color::Planet, 0.5);
    c.curve(ring(DVec2::ZERO, 0.9), Color::Faint);
    c.dashed(v(0.0, -1.5), v(0.0, 1.6), Color::Neutral);
    c.dashed(v(-2.6, 0.0), v(2.6, 0.0), Color::Neutral);
    let tilt = 0.62;
    let along = unit(tilt);
    c.line(along * -2.5, along * 2.5, Color::Orbit);
    for side in [1.0, -1.0] {
        let ship = along * 2.1 * side;
        c.dot(ship, Color::Orbit);
        // The bulge pulls toward the equator, off the line to the center.
        c.arrow(ship, ship - along * side * 0.75, Color::Neutral);
        c.arrow(ship, ship - v(0.0, side * 0.5), Color::Motion);
    }
    let normal = along.perp();
    c.arrow(DVec2::ZERO, normal * 1.6, Color::Orbit);
    c.label(
        normal * 1.6 + v(-0.12, 0.1),
        "𝐡",
        Anchor::Center,
        Color::Orbit,
    );
    c.turn(DVec2::ZERO, 1.35, [0.0, tilt], Color::Frame);
    c.label(unit(tilt / 2.0) * 1.52, "𝑖", Anchor::Center, Color::Frame);
    c.note(v(0.08, 1.7), "axis", Anchor::Left, Color::Neutral);
    c.note(v(-2.65, 0.14), "equator", Anchor::Left, Color::Neutral);
    c.note(v(1.85, 0.62), "pull of the", Anchor::Left, Color::Motion);
    c.note(v(1.85, 0.45), "bulge", Anchor::Left, Color::Motion);
    c.note(
        v(-2.95, -1.7),
        "the orbit, seen from its edge",
        Anchor::Left,
        Color::Orbit,
    );
    c
}

pub fn node_drift() -> Canvas {
    const J2: f64 = 1.0826e-3;
    const EQUATOR: f64 = 6.378_137e6;
    let earth = find("Earth").expect("a body");
    let mut plot = Plot::new(
        Axis::linear("inclination, in degrees", [0.0, 180.0], 30.0),
        Axis::linear("drift of the node, in degrees per day", [-9.0, 9.0], 3.0),
    );
    let drift = |altitude: f64, inclination: f64| {
        let radius = EQUATOR + altitude;
        let rate = (earth.mu() / radius.powi(3)).sqrt();
        let precession = -1.5
            * J2
            * rate
            * (EQUATOR / radius).powi(2)
            * inclination.to_radians().cos();
        precession.to_degrees() * DAY
    };
    for (altitude, color) in [
        (400e3, Color::Orbit),
        (800e3, Color::Frame),
        (2_000e3, Color::Other),
    ] {
        plot.function(|inclination| drift(altitude, inclination), color);
    }
    let year = 360.0 / 365.2422;
    plot.dashed([(0.0, year), (180.0, year)], Color::Sun);
    let station = 51.64;
    plot.dot(station, drift(400e3, station), Color::Motion);
    let left = |color| (Anchor::Left, color);
    plot.label(
        [station, drift(400e3, station)],
        v(8.0, -8.0),
        "ISS",
        left(Color::Motion),
    );
    plot.label(
        [4.0, year],
        v(0.0, 9.0),
        "once a year: the orbit follows the Sun",
        left(Color::Sun),
    );
    plot.label(
        [128.0, 6.2],
        v(-10.0, 0.0),
        "400 km",
        (Anchor::Right, Color::Orbit),
    );
    plot.label([150.0, 4.6], DVec2::ZERO, "800 km", left(Color::Frame));
    plot.label([155.0, 2.6], DVec2::ZERO, "2000 km", left(Color::Other));
    plot.finish()
}

pub fn sizes() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -13.2), v(88.0, 24.6), 7.0);
    let mut x = 0.0;
    let row = [
        "Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune",
    ];
    for name in row {
        let radius = find(name).expect("a body").radius / 6.371e6;
        x += radius;
        planet(&mut c, v(x, 0.0), radius, 2.4);
        c.note(
            v(x, -radius.max(1.0) - 1.1),
            name,
            Anchor::Center,
            Color::Neutral,
        );
        x += radius + if radius < 2.0 { 4.8 } else { 1.2 };
    }
    c
}
