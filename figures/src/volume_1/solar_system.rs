//! Part III, and Appendix B: planets, moons and what disturbs them.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use orbiter_core::bodies::find;
use orbiter_core::constants::DAY;
use orbiter_core::elements::Orbit;
use orbiter_core::ephemeris::between;
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::integrators::{Method, falling};
use orbiter_golden::horizons;

use crate::canvas::{Anchor, Canvas, Color, steps, unit, v};
use crate::orbit::{Ellipse, Projection};
use crate::plot::{Axis, Plot};
use crate::shapes::{planet, sun};

/// The amplitudes of the longest series of the Earth's heliocentric longitude in
/// VSOP87, in units of 1e-8 radians, as abridged by J. Meeus (*Astronomical
/// Algorithms*, Appendix III). The first, constant term is left out.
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

/// A body at J2000, relative to its parent, from JPL Horizons.
fn at_j2000(name: &str) -> StateVector {
    let [_, (_, state), ..] = horizons("centuries", name)[..] else {
        panic!("Horizons has no {name} at J2000");
    };
    state.into()
}

/// How far Mars is from the ellipse on which it was at J2000, because planets pull it.
pub fn pull_on_mars() -> Canvas {
    const STEP: f64 = 4.0 * DAY;
    const YEARS: f64 = 12.0;
    let mu = |name: &str| find(name).expect("a body").mu();
    let sun = mu("Sun");
    let mars = at_j2000("Mars");
    let ellipse = Orbit::from_state(mars, sun);
    let distances = |names: &[&str]| {
        let planets: Vec<_> = names
            .iter()
            .map(|name| (Orbit::from_state(at_j2000(name), sun + mu(name)), mu(name)))
            .collect();
        // The planets pull Mars, and they pull the Sun, from which we measure.
        let rate = falling(|time, position: DVec3| {
            let pulls = planets.iter().map(|(orbit, mu)| {
                let place = orbit.state_at(time).position;
                pull(place - position, *mu) - pull(place, *mu)
            });
            pull(-position, sun) + pulls.sum::<DVec3>()
        });
        let count = (YEARS * 365.25 * DAY / STEP) as u32;
        let mut state = mars;
        (0..count)
            .map(|step| {
                let time = f64::from(step) * STEP;
                state =
                    Method::Rk4.step(state, STEP, |ahead, at| rate(time + ahead, at));
                let time = time + STEP;
                let error = state.position.distance(ellipse.state_at(time).position);
                (time / (365.25 * DAY), error / 1e6)
            })
            .collect::<Vec<_>>()
    };
    let mut plot = Plot::new(
        Axis::linear("years after 1 January 2000", [0.0, YEARS], 2.0),
        Axis::linear("distance from the ellipse, in 1000 km", [0.0, 250.0], 50.0),
    );
    plot.curve(distances(&["Jupiter"]), Color::Orbit);
    plot.curve(
        distances(&["Venus", "Earth", "Jupiter", "Saturn"]),
        Color::Motion,
    );
    for (at, text, color) in [
        ([6.0, 200.0], "Jupiter alone", Color::Orbit),
        (
            [6.0, 225.0],
            "with Venus, the Earth and Saturn",
            Color::Motion,
        ),
    ] {
        plot.label(at, DVec2::ZERO, text, (Anchor::Left, color));
    }
    plot.finish()
}

/// What remains of the Sun's pull on the Moon when the Earth's share is taken away.
pub fn pull_of_the_sun() -> Canvas {
    let mut c = Canvas::new(v(-3.3, -1.75), v(7.4, 3.5), 78.0);
    let radius = 1.2;
    c.circle(DVec2::ZERO, radius, Color::Orbit);
    planet(&mut c, DVec2::ZERO, 0.22, PI);
    c.note(v(0.0, -0.4), "Earth", Anchor::Center, Color::Neutral);
    for step in 0..8 {
        let place = unit(f64::from(step) * PI / 4.0) * radius;
        // The difference is 2x along the line to the Sun and -y across it.
        let tide = v(2.0 * place.x, -place.y) * 0.36;
        c.arrow(place, place + tide, Color::Motion);
        c.disc(place, 0.07, Color::Ground);
    }
    for y in [-0.9, 0.0, 0.9] {
        c.arrow(v(-2.5, y), v(-3.1, y), Color::Sun);
    }
    c.note(v(-2.75, 1.25), "to the Sun", Anchor::Center, Color::Sun);
    c.note(v(2.35, 0.3), "away", Anchor::Left, Color::Motion);
    c.note(v(2.35, 0.08), "from the Earth", Anchor::Left, Color::Motion);
    c.note(
        v(0.0, 1.5),
        "toward the Earth",
        Anchor::Center,
        Color::Motion,
    );
    c
}

/// The eccentricity of the Moon's ellipse of the moment, over a year and a half.
pub fn evection() -> Canvas {
    const STEP: f64 = 3600.0;
    const DAYS: u32 = 560;
    let mu = |name: &str| find(name).expect("a body").mu();
    let [sun, both] = [mu("Sun"), mu("Earth") + mu("Moon")];
    let year = Orbit::from_state(at_j2000("Earth"), sun + both);
    let to_sun = |time: f64| -year.state_at(time).position;
    let rate = falling(|time, position: DVec3| {
        let offset = to_sun(time);
        pull(-position, both) + pull(offset - position, sun) - pull(offset, sun)
    });
    let mut state = at_j2000("Moon");
    let orbits: Vec<_> = (0..DAYS * 24)
        .map(|step| {
            let time = f64::from(step) * STEP;
            state = Method::Rk4.step(state, STEP, |ahead, at| rate(time + ahead, at));
            let elements = Orbit::from_state(state, both).elements;
            let sun = to_sun(time + STEP);
            let angle = sun.z.atan2(sun.x) - elements.periapsis;
            ((time + STEP) / DAY, elements.eccentricity, angle)
        })
        .collect();
    let mut plot = Plot::new(
        Axis::linear("days after 1 January 2000", [0.0, f64::from(DAYS)], 80.0),
        Axis::linear("eccentricity", [0.0, 0.10], 0.02),
    );
    // The line through perigee and apogee points to the Sun where the sine changes sign.
    // The ellipse of the moment trembles, so only the first of several changes counts.
    let mut last = f64::NEG_INFINITY;
    for pair in orbits.windows(2) {
        let [(day, _, before), (_, _, after)] = [pair[0], pair[1]];
        if before.sin() * after.sin() < 0.0 && day > last + 60.0 {
            last = day;
            plot.dashed([(day, 0.0), (day, 0.1)], Color::Sun);
        }
    }
    plot.curve(
        orbits
            .iter()
            .map(|&(day, eccentricity, _)| (day, eccentricity)),
        Color::Motion,
    );
    let mean = 0.0549;
    plot.dashed([(0.0, mean), (f64::from(DAYS), mean)], Color::Neutral);
    plot.finish()
}

/// The path of Jupiter's center around the barycenter with its moons, in a month.
pub fn jupiters_dance() -> Canvas {
    let jupiter = find("Jupiter").expect("a body");
    let moons = JUPITERS_MOONS.map(|(name, longitude, _)| {
        let moon = find(name).expect("a body");
        let distance = moon.orbit.expect("an orbit").semi_major_axis;
        let rate = (jupiter.mu() / distance.powi(3)).sqrt() * DAY;
        (distance * moon.mass / jupiter.mass / 1e3, longitude, rate)
    });
    let place = |day: f64| {
        let offsets = moons
            .iter()
            .map(|(size, longitude, rate)| -*size * unit(longitude + rate * day));
        offsets.sum::<DVec2>()
    };
    let mut plot = Plot::sized(
        Axis::linear("km", [-250.0, 250.0], 50.0),
        Axis::linear("km", [-250.0, 250.0], 50.0),
        v(440.0, 422.0),
    );
    let path = steps(0.0, 30.0, 1500).map(|day| place(day).into());
    plot.curve(path, Color::Orbit);
    plot.dot(0.0, 0.0, Color::Motion);
    plot.label(
        [0.0, 0.0],
        v(8.0, -12.0),
        "barycenter",
        (Anchor::Left, Color::Motion),
    );
    let start = place(0.0);
    plot.dot(start.x, start.y, Color::Orbit);
    plot.label(
        start.into(),
        v(-8.0, 0.0),
        "day 0",
        (Anchor::Right, Color::Orbit),
    );
    plot.finish()
}

/// A path between two samples: a straight line, and the curve that also has the velocities.
pub fn curve_between_samples() -> Canvas {
    let mut c = Canvas::new(v(-1.25, -0.08), v(2.5, 1.26), 200.0);
    let state = |angle: f64| StateVector {
        position: DVec3::new(angle.cos(), angle.sin(), 0.0),
        velocity: DVec3::new(-angle.sin(), angle.cos(), 0.0),
    };
    let [from, to] = [0.12 * PI, 0.88 * PI];
    let ends = [state(from), state(to)];
    let path = |angles: [f64; 2]| steps(angles[0], angles[1], 80).map(unit);
    c.stroke(path([from, to]), Color::Faint, 7.0, "");
    let curve =
        steps(0.0, 1.0, 60).map(|u| between(ends, to - from, u).position.truncate());
    c.curve(curve, Color::Orbit);
    let [a, b] = ends.map(|state| state.position.truncate());
    c.dashed(a, b, Color::Neutral);
    for end in ends {
        let at = end.position.truncate();
        c.arrow(at, at + end.velocity.truncate() * 0.42, Color::Motion);
        c.dot(at, Color::Orbit);
    }
    let low = Anchor::Center;
    c.note(v(0.0, a.y - 0.09), "a straight line", low, Color::Neutral);
    c.note(v(0.0, 0.8), "the cubic curve", low, Color::Orbit);
    c.note(v(0.0, 1.1), "the real path", low, Color::Neutral);
    c.note(a + v(0.05, 0.0), "sample 1", Anchor::Left, Color::Orbit);
    c.note(b + v(-0.05, 0.03), "sample 2", Anchor::Right, Color::Orbit);
    c
}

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

/// Longitudes at the start that obey Laplace's relation: l1 - 3 l2 + 2 l3 = 180°.
const JUPITERS_MOONS: [(&str, f64, Color); 4] = [
    ("Io", PI, Color::Motion),
    ("Europa", 0.0, Color::Orbit),
    ("Ganymede", 0.0, Color::Frame),
    ("Callisto", 2.0, Color::Other),
];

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
    c.note(v(-27.5, 1.35), "day", Anchor::Right, Color::Neutral);
    c.fill(
        [v(-1.0, 0.0), v(1.0, 0.0), v(1.0, -25.2), v(-1.0, -25.2)],
        Color::Sun,
        0.5,
    );
    for (name, longitude, color) in JUPITERS_MOONS {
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
            _ => v(16.8, -1.2),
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

/// The point of the Moon that is below the Earth, over a year.
pub fn libration() -> Canvas {
    const ECCENTRICITY: f64 = 0.0549;
    // The angle between the Moon's equator and its orbit.
    const TILT: f64 = 6.68;
    let place = |day: f64| {
        let mean = TAU * day / 27.5546;
        let from_node = TAU * day / 27.2122 + 0.9;
        let ellipse = 2.0 * ECCENTRICITY * mean.sin()
            + 1.25 * ECCENTRICITY.powi(2) * (2.0 * mean).sin();
        let latitude = -TILT * from_node.sin();
        (ellipse.to_degrees(), latitude)
    };
    let mut plot = Plot::sized(
        Axis::linear("longitude, in degrees", [-10.0, 10.0], 2.0),
        Axis::linear("latitude, in degrees", [-10.0, 10.0], 2.0),
        v(400.0, 382.0),
    );
    plot.curve(steps(0.0, 365.0, 3000).map(place), Color::Faint);
    plot.curve(steps(0.0, 27.5, 200).map(place), Color::Orbit);
    plot.dot(0.0, 0.0, Color::Neutral);
    plot.finish()
}

/// How far a launch pad is from the plane of an orbit, in the course of a day.
pub fn launch_window() -> Canvas {
    let latitude = 28.6_f64.to_radians();
    let inclination = 51.64_f64.to_radians();
    let away = |hour: f64| {
        let angle = TAU * hour / 23.934_5;
        let sine = latitude.sin() * inclination.cos()
            - latitude.cos() * inclination.sin() * angle.cos();
        sine.asin().to_degrees()
    };
    let mut plot = Plot::new(
        Axis::linear("hours", [0.0, 24.0], 2.0),
        Axis::linear("degrees from the plane", [-40.0, 100.0], 20.0),
    );
    plot.dashed([(0.0, 0.0), (24.0, 0.0)], Color::Neutral);
    plot.function(away, Color::Orbit);
    let half = (latitude.tan() / inclination.tan()).acos() * 23.934_5 / TAU;
    for (hour, text, shift, anchor) in [
        (half, "to the northeast", v(10.0, -14.0), Anchor::Left),
        (
            23.934_5 - half,
            "to the southeast",
            v(-10.0, -14.0),
            Anchor::Right,
        ),
    ] {
        plot.dot(hour, 0.0, Color::Motion);
        plot.label([hour, 0.0], shift, text, (anchor, Color::Motion));
    }
    plot.finish()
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
    c.note(v(-0.32, 1.44), "23.4°", Anchor::Center, Color::Neutral);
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
