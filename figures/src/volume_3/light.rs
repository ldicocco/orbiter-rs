//! Chapters 14 to 17: light, shadow, fire, and the last flight.

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::bodies::find;
use orbiter_core::glam::DVec2;

use super::flight::{falling_capsule, gliding_entry};
use super::motion::{Flight, RADIUS, density};
use crate::canvas::{Anchor, Canvas, Color, ring, steps, unit, v};
use crate::orbit::{Ellipse, Projection};
use crate::plot::{Axis, Plot};
use crate::shapes::{planet, ship, sun};

const LEFT: fn(Color) -> (Anchor, Color) = |color| (Anchor::Left, color);
const RIGHT: fn(Color) -> (Anchor, Color) = |color| (Anchor::Right, color);

/// Rayleigh scattering of the air on the ground, per meter, at a wavelength in nanometers.
/// The value at 680 nanometers is the one that Hillaire uses.
fn rayleigh_coefficient(wavelength: f64) -> f64 {
    5.802e-6 * (680.0 / wavelength).powi(4)
}

/// Red, green and blue: wavelength, absorption by ozone per meter, and the color.
const LIGHTS: [(f64, f64, Color); 3] = [
    (680.0, 0.650e-6, Color::Red),
    (550.0, 1.881e-6, Color::Frame),
    (440.0, 0.085e-6, Color::Orbit),
];

pub fn rayleigh() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("wavelength, in nm", [400.0, 760.0], 40.0),
        Axis::linear("scattered per 100 km of air on the ground", [0.0, 5.0], 1.0),
    );
    let along = |wavelength: f64| rayleigh_coefficient(wavelength) * 1e5;
    plot.function(along, Color::Neutral);
    for (wavelength, _, color) in LIGHTS {
        let value = along(wavelength);
        plot.dashed([(wavelength, 0.0), (wavelength, value)], color);
        plot.dot(wavelength, value, color);
        let text = format!("{wavelength:.0} nm: {value:.2}");
        plot.label([wavelength, value], v(9.0, 10.0), &text, LEFT(color));
    }
    plot.label(
        [500.0, 4.4],
        v(0.0, 0.0),
        "grows like 1/λ⁴ toward blue",
        LEFT(Color::Neutral),
    );
    plot.finish()
}

pub fn phase() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear(
            "angle to the light's direction, in degrees",
            [0.0, 180.0],
            30.0,
        ),
        Axis::log("light, compared with even scattering", [-2, 2]),
    );
    let molecules = |cosine: f64| 0.75 * (1.0 + cosine * cosine);
    // Cornette and Shanks, with g = 0.8 for haze.
    let g = 0.8f64;
    let haze = |cosine: f64| {
        1.5 * (1.0 - g * g) * (1.0 + cosine * cosine)
            / ((2.0 + g * g) * (1.0 + g * g - 2.0 * g * cosine).powf(1.5))
    };
    plot.dashed([(0.0, 1.0), (180.0, 1.0)], Color::Neutral);
    plot.function(|angle| molecules(angle.to_radians().cos()), Color::Orbit);
    plot.function(|angle| haze(angle.to_radians().cos()), Color::Motion);
    plot.label(
        [104.0, 1.0],
        v(0.0, 18.0),
        "molecules (Rayleigh)",
        LEFT(Color::Orbit),
    );
    plot.label(
        [22.0, 10.0],
        v(8.0, 6.0),
        "haze (Mie, 𝑔 = 0.8)",
        LEFT(Color::Motion),
    );
    plot.finish()
}

pub fn path() -> Canvas {
    let mut c = Canvas::new(v(-3.1, 3.7), v(6.3, 2.75), 74.0);
    let [ground, top] = [4.6, 5.35];
    let arc =
        |radius: f64| steps(2.35, 0.79, 60).map(move |angle| unit(angle) * radius);
    let corners = |radius: f64| arc(radius).chain([v(3.4, 3.0), v(-3.4, 3.0)]);
    c.fill(corners(top), Color::Planet, 0.2);
    c.fill(corners(ground), Color::Ground, 1.0);
    let eye = v(0.0, ground);
    let zenith = v(0.0, top);
    let edge = v(-(top * top - ground * ground).sqrt(), ground);
    c.stroke([eye, zenith], Color::Orbit, 3.0, "");
    c.stroke([eye, edge], Color::Motion, 3.0, "");
    c.dashed(zenith, v(0.0, 6.0), Color::Sun);
    c.dashed(edge, v(-2.95, ground), Color::Sun);
    c.dot(eye, Color::Neutral);
    sun(&mut c, v(0.0, 6.2), 0.1);
    c.label(v(0.15, 5.0), "noon: 60 km", Anchor::Left, Color::Orbit);
    c.label(
        v(-1.05, 4.74),
        "sunset: 880 km",
        Anchor::Center,
        Color::Motion,
    );
    c.label(v(0.1, 4.4), "you", Anchor::Left, Color::Neutral);
    c.note(v(1.9, 5.42), "top of the air", Anchor::Left, Color::Orbit);
    c
}

/// The part of the light that arrives on the ground from the Sun at an elevation.
fn transmittance(elevation: f64, wavelength: f64, ozone: f64) -> f64 {
    const STEP: f64 = 250.0;
    let sine = elevation.sin();
    // The altitude after a distance along a straight ray from the ground.
    let altitude = |along: f64| {
        (RADIUS * RADIUS + along * along + 2.0 * RADIUS * along * sine).sqrt() - RADIUS
    };
    let depth: f64 = (0..)
        .map(|i| altitude((f64::from(i) + 0.5) * STEP))
        .take_while(|h| *h < 100e3)
        .map(|h| {
            let layer = (1.0 - (h - 25e3).abs() / 15e3).max(0.0);
            (rayleigh_coefficient(wavelength) * (-h / 8e3).exp()
                + 8.396e-6 * (-h / 1.2e3).exp()
                + ozone * layer)
                * STEP
        })
        .sum();
    (-depth).exp()
}

pub fn sunset() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("elevation of the Sun, in degrees", [0.0, 60.0], 10.0),
        Axis::linear("part of the light that arrives", [0.0, 1.0], 0.2),
    );
    for (row, (wavelength, ozone, color)) in (0..).map(f64::from).zip(LIGHTS) {
        let arriving =
            |degrees: f64| transmittance(degrees.to_radians(), wavelength, ozone);
        plot.function(arriving, color);
        let name = match color {
            Color::Red => "red",
            Color::Frame => "green",
            _ => "blue",
        };
        // On the horizon, rounded to two digits.
        let parts = arriving(0.0).recip();
        let unit = 10f64.powf(parts.log10().floor() - 1.0);
        let text = format!(
            "{name}: one part in {:.0} on the horizon",
            (parts / unit).round() * unit
        );
        plot.label([25.0, 0.34 - 0.08 * row], DVec2::ZERO, &text, LEFT(color));
    }
    plot.finish()
}

pub fn umbra() -> Canvas {
    let mut c = Canvas::new(v(-7.6, -1.95), v(13.8, 3.9), 34.0);
    let [star, body, distance] = [1.35, 0.6, 5.6];
    let from = v(-distance, 0.0);
    let reach = 6.0;
    // Both circles touch these lines; the angle is the one between line and axis.
    let outer: f64 = ((star - body) / distance).asin();
    let inner: f64 = ((star + body) / distance).asin();
    let tip = v(body / outer.sin(), 0.0);
    let touch = |angle: f64, side: f64| unit(side * (FRAC_PI_2 - angle)) * body;
    let wide = |side: f64| {
        let start = unit(side * (FRAC_PI_2 + inner)) * body;
        let slope = inner.tan() * side;
        [start, start + v(1.0, slope) * (reach - start.x)]
    };
    let [upper, lower] = [wide(1.0), wide(-1.0)];
    c.fill(
        [upper[0], upper[1], lower[1], lower[0]],
        Color::Neutral,
        0.14,
    );
    c.fill(
        [touch(outer, 1.0), tip, touch(outer, -1.0)],
        Color::Neutral,
        0.75,
    );
    for side in [1.0, -1.0] {
        let bright = from + unit(side * (FRAC_PI_2 - outer)) * star;
        c.stroke([bright, tip], Color::Sun, 0.9, "");
        let bright = from + unit(-side * (FRAC_PI_2 - inner)) * star;
        c.stroke([bright, wide(side)[1]], Color::Sun, 0.9, "4 3");
    }
    c.disc(from, star, Color::Sun);
    planet(&mut c, DVec2::ZERO, body, PI);
    c.label(from, "Sun", Anchor::Center, Color::Neutral);
    c.label(v(1.7, 0.0), "umbra", Anchor::Center, Color::Paper);
    c.label(v(3.6, 1.0), "penumbra", Anchor::Center, Color::Neutral);
    c.note(
        v(tip.x + 0.15, 0.0),
        "annular",
        Anchor::Left,
        Color::Neutral,
    );
    c
}

/// The part of a disc of radius 1 that another disc covers.
fn covered(radius: f64, distance: f64) -> f64 {
    if distance >= 1.0 + radius {
        return 0.0;
    }
    if distance <= (radius - 1.0).abs() {
        return radius.min(1.0).powi(2);
    }
    // Two circular segments that share a chord.
    let segment = |r: f64, to_chord: f64| {
        r * r * (to_chord / r).acos() - to_chord * (r * r - to_chord * to_chord).sqrt()
    };
    let chord = (distance * distance + 1.0 - radius * radius) / (2.0 * distance);
    (segment(1.0, chord) + segment(radius, distance - chord)) / PI
}

pub fn overlap() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear(
            "from the planet's edge to the Sun's center, in radii of the Sun",
            [-1.5, 1.5],
            0.5,
        ),
        Axis::linear("part of the Sun that shines", [0.0, 1.0], 0.2),
    );
    plot.dashed(
        steps(-1.5, 1.5, 300).map(|u| (u, f64::midpoint(u, 1.0).clamp(0.0, 1.0))),
        Color::Neutral,
    );
    // The Earth from a low orbit, and the Moon from the Earth, in radii of the Sun.
    for (radius, color) in [(250.0, Color::Orbit), (1.03, Color::Motion)] {
        plot.function(|u| 1.0 - covered(radius, (radius + u).max(0.0)), color);
    }
    plot.label(
        [0.1, 0.3],
        v(8.0, 0.0),
        "straight line: Orbiter",
        LEFT(Color::Neutral),
    );
    plot.label(
        [-0.12, 0.7],
        v(0.0, 0.0),
        "the Moon covers it",
        RIGHT(Color::Motion),
    );
    plot.label(
        [0.1, 0.18],
        v(8.0, 0.0),
        "the Earth covers it",
        LEFT(Color::Orbit),
    );
    plot.finish()
}

pub fn rings() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -1.35), v(5.2, 2.7), 86.0);
    let [viewed_from, elevation] = [-0.5, 24f64.to_radians()];
    let view = Projection {
        azimuth: viewed_from,
        elevation,
    };
    // Saturn.cfg: the inner and the outer edge, in radii of the planet.
    let [inner, outer] = [1.278, 2.407];
    // Where the Sun stands: its longitude, and its height above the plane of the rings.
    let [noon, height] = [-1.2, 14f64.to_radians()];
    let on_ring = |radius: f64, angle: f64| {
        let at = unit(angle) * radius;
        view.place(at.extend(0.0))
    };
    let half = |c: &mut Canvas, from: f64| {
        let edge =
            |radius: f64| steps(from, from + PI, 90).map(move |angle| (radius, angle));
        let back = edge(outer).collect::<Vec<_>>().into_iter().rev();
        let corners = edge(inner).chain(back);
        c.fill(
            corners.map(|(r, angle)| on_ring(r, angle)),
            Color::Ground,
            1.0,
        );
        for radius in steps(inner, outer, 9) {
            let line = edge(radius).map(|(r, angle)| on_ring(r, angle));
            c.stroke(line, Color::Faint, 0.6, "");
        }
    };
    half(&mut c, viewed_from + FRAC_PI_2);
    // The planet's shadow on the far half: within one radius of the axis of the shadow.
    let width = |radius: f64| {
        let cosine = (1.0 - radius.powi(-2)).sqrt() / height.cos();
        cosine.min(1.0).acos()
    };
    let edge = |[from, to]: [f64; 2], across: [f64; 2]| {
        steps(from, to, 60)
            .zip(steps(across[0], across[1], 60))
            .map(|(r, across)| (r, noon + PI + across * width(r)))
    };
    let corners = edge([inner, outer], [-1.0, -1.0])
        .chain(edge([outer, outer], [-1.0, 1.0]))
        .chain(edge([outer, inner], [1.0, 1.0]))
        .chain(edge([inner, inner], [1.0, -1.0]));
    c.fill(
        corners.map(|(r, angle)| on_ring(r, angle)),
        Color::Neutral,
        1.0,
    );
    // The planet. A direction is seen (or lit) above a latitude that depends on its
    // longitude.
    c.disc(DVec2::ZERO, 1.0, Color::Amber);
    let limit = |longitude: f64, from: f64, elevation: f64| {
        (-(longitude - from).cos() / elevation.tan()).atan()
    };
    let seen = |longitude: f64| limit(longitude, viewed_from, elevation);
    let on_sphere = |latitude: f64, longitude: f64| {
        let (sine, cosine) = latitude.sin_cos();
        (unit(longitude) * cosine).extend(sine)
    };
    let sun = on_sphere(height, noon);
    // The latitude whose shadow falls from this radius of the rings.
    let shaded_from = |longitude: f64, radius: f64| {
        let crossing = |latitude: f64| {
            let p = on_sphere(latitude, longitude);
            (p - sun * (p.z / sun.z)).length()
        };
        let mut latitudes = steps(0.0, -FRAC_PI_2, 720);
        latitudes.find(|latitude| crossing(*latitude) >= radius)
    };
    let night = |longitude: f64| [seen(longitude), limit(longitude, noon, height)];
    let ring_shadow = |longitude: f64| {
        let low = shaded_from(longitude, outer).unwrap_or(-FRAC_PI_2);
        let high = shaded_from(longitude, inner).unwrap_or(-FRAC_PI_2);
        [low.max(seen(longitude)), high]
    };
    let longitudes = || steps(viewed_from - PI, viewed_from + PI, 240);
    let strip = |c: &mut Canvas, range: &dyn Fn(f64) -> [f64; 2]| {
        let ranges: Vec<_> = longitudes().map(|lng| (lng, range(lng))).collect();
        for run in ranges.split(|(_, [low, high])| low >= high) {
            let edge = |i: usize| {
                run.iter()
                    .map(move |(lng, range)| view.place(on_sphere(range[i], *lng)))
            };
            if run.len() > 1 {
                c.fill(edge(0).chain(edge(1).rev()), Color::Neutral, 1.0);
            }
        }
    };
    strip(&mut c, &night);
    strip(&mut c, &ring_shadow);
    half(&mut c, viewed_from - FRAC_PI_2);
    c
}

pub fn exhaust() -> Canvas {
    let mut c = Canvas::new(v(-560.0, -84.0), v(656.0, 170.0), 0.7);
    // The contrail of the Delta-glider: 8 meters, 4 per second, 3 seconds, 4 m/s of growth;
    // 150 m/s backward out of a ship that flies with 200 m/s.
    let [flight, backward, slowdown] = [200.0, 150.0, 2.0];
    let life = 3.0;
    for i in (0..12).rev() {
        let age = f64::from(i) * 0.25;
        let forward = flight - backward;
        let drift = forward * (1.0 - f64::exp(-slowdown * age)) / slowdown;
        // A fixed list of small sideways speeds stands for the random ones.
        let sideways = [
            0.3, -0.7, 0.9, -0.2, 0.5, -0.9, 0.1, 0.8, -0.5, 0.6, -0.4, 0.2,
        ];
        let aside = 14.0 * sideways[i as usize] * (1.0 - f64::exp(-slowdown * age));
        let at = v(-10.0 + drift - flight * age, aside);
        let radius = f64::midpoint(8.0, 8.0 + 8.0 * age);
        c.fill(ring(at, radius), Color::Neutral, 0.5 * (1.0 - age / life));
        if i % 4 == 0 && i > 0 {
            let text = format!("{age:.0} s");
            c.note(at - v(0.0, 48.0), &text, Anchor::Center, Color::Neutral);
        }
    }
    ship(&mut c, v(6.0, 0.0), 0.0, 20.0, Color::Orbit);
    c.arrow(v(22.0, 0.0), v(70.0, 0.0), Color::Motion);
    c.label(v(76.0, 14.0), "𝑣", Anchor::Center, Color::Motion);
    c.dimension(v(-530.0, 54.0), v(-430.0, 54.0), "100 m", Color::Neutral);
    c.note(
        v(-200.0, 54.0),
        "older puffs are larger and fainter",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn opacity() -> Canvas {
    let mut plot = Plot::sized(
        Axis::linear("altitude, in km", [0.0, 80.0], 10.0),
        Axis::linear("opacity of a new puff", [0.0, 1.0], 0.2),
        v(560.0, 260.0),
    );
    // PARTICLESTREAMSPEC with ATM_PLOG and ATM_PLIN, from 1e-4 to 1 kg/m³.
    let [least, most] = [1e-4, 1.0];
    let air = |km: f64| density(km * 1e3);
    let logarithmic =
        |km: f64| ((air(km) / least).ln() / f64::ln(most / least)).clamp(0.0, 1.0);
    let linear = |km: f64| ((air(km) - least) / (most - least)).clamp(0.0, 1.0);
    plot.function(logarithmic, Color::Orbit);
    plot.function(linear, Color::Motion);
    plot.label(
        [30.0, logarithmic(30.0)],
        v(8.0, 8.0),
        "ATM_PLOG",
        LEFT(Color::Orbit),
    );
    plot.label(
        [10.0, linear(10.0)],
        v(8.0, 8.0),
        "ATM_PLIN",
        LEFT(Color::Motion),
    );
    plot.finish()
}

pub fn plasma() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("altitude, in km", [20.0, 120.0], 20.0),
        Axis::log("½ϱ𝑣³, in W/m²", [3, 10]),
    );
    let power = |now: &Flight| now.dynamic_pressure() * now.speed;
    let cases = [
        (falling_capsule(), Color::Motion, "a capsule", [36.0, 5e8]),
        (gliding_entry(), Color::Orbit, "a glider", [57.0, 7e6]),
    ];
    for (path, color, name, label) in cases {
        let points = path.iter().map(|now| (now.altitude / 1e3, power(now)));
        plot.curve(points, color);
        plot.label(label, DVec2::ZERO, name, LEFT(color));
    }
    for (limit, text) in [
        (6e7, "flames, limit of the original"),
        (2e8, "glowing trail begins"),
    ] {
        plot.dashed([(20.0, limit), (120.0, limit)], Color::Sun);
        plot.label([119.0, limit], v(0.0, 8.0), text, RIGHT(Color::Sun));
    }
    plot.finish()
}

pub fn journey() -> Canvas {
    let [earth, moon] = ["Earth", "Moon"].map(|name| find(name).expect("a body"));
    let distance = moon.orbit.expect("an orbit").semi_major_axis;
    let unit_length = distance;
    let mut c = Canvas::new(v(-0.13, -0.28), v(1.29, 0.57), 365.0);
    let way = Ellipse::between((earth.radius + 200e3) / unit_length, 1.0);
    // The apoapsis, where the Moon will be, is to the right.
    let place = |p: DVec2| -p;
    let half: Vec<_> = steps(0.0, PI, 200)
        .map(|angle| place(way.at_eccentric(angle)))
        .collect();
    c.curve(half, Color::Orbit);
    let a = way.a * unit_length;
    let half_period = PI * (a.powi(3) / earth.mu()).sqrt() / 86_400.0;
    for day in (1..).map(f64::from).take_while(|day| *day < half_period) {
        let at = place(way.at_mean(PI * day / half_period));
        c.dot(at, Color::Orbit);
        let text = format!("day {day:.0}");
        c.note(at - v(0.02, 0.042), &text, Anchor::Center, Color::Orbit);
    }
    c.arc(DVec2::ZERO, 1.0, [-0.25, 0.25], Color::Faint);
    planet(&mut c, DVec2::ZERO, earth.radius / unit_length, 0.8);
    planet(&mut c, v(1.0, 0.0), moon.radius / unit_length, 0.8);
    let texts = [
        (v(-0.1, 0.24), "1  runway"),
        (v(-0.1, 0.19), "2  through the air"),
        (v(-0.1, 0.14), "3  parking orbit"),
        (v(-0.1, 0.09), "4  injection: 3.1 km/s"),
        (v(0.56, 0.19), "5  capture: 0.8 km/s"),
        (v(0.56, 0.14), "6  descent and approach"),
        (v(0.56, 0.09), "7  Brighton Beach"),
    ];
    for (at, text) in texts {
        c.label(at, text, Anchor::Left, Color::Neutral);
    }
    c.label(v(-0.03, -0.02), "Earth", Anchor::Right, Color::Neutral);
    c.label(v(1.02, 0.0), "Moon", Anchor::Left, Color::Neutral);
    c
}

pub fn descent() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("speed downward, in m/s", [0.0, 300.0], 50.0),
        Axis::linear("altitude, in km", [0.0, 10.0], 2.0),
    );
    let gravity = find("Moon").expect("a body").surface_gravity();
    // The hover engines of a Delta-glider with 15 tonnes.
    let full = 1.4e5 / 15e3 - gravity;
    let half = 0.7e5 / 15e3 - gravity;
    let start = 10_000.0;
    for (net, color, name, row) in [
        (full, Color::Motion, "full thrust", 0.5),
        (half, Color::Frame, "half thrust", 1.2),
    ] {
        let speed = |altitude: f64| (2.0 * net * altitude).sqrt();
        plot.dashed(
            steps(0.0, 100.0, 200)
                .map(|root| root * root)
                .map(|h| (speed(h), h / 1e3)),
            color,
        );
        // Falling from rest meets braking where the energies agree.
        let meet = start * gravity / (net + gravity);
        plot.dot(speed(meet), meet / 1e3, color);
        let text = format!(
            "{name}: brake at {:.1} km, {:.0} m/s",
            meet / 1e3,
            speed(meet)
        );
        plot.label([175.0, row], DVec2::ZERO, &text, LEFT(color));
    }
    let fall = |altitude: f64| (2.0 * gravity * (start - altitude)).sqrt();
    let lowest = start * gravity / (full + gravity);
    plot.curve(
        steps(start, lowest, 200).map(|h| (fall(h), h / 1e3)),
        Color::Orbit,
    );
    plot.curve(
        steps(lowest, 0.0, 200).map(|h| ((2.0 * full * h).sqrt(), h / 1e3)),
        Color::Orbit,
    );
    plot.label(
        [fall(8000.0), 8.0],
        v(8.0, 6.0),
        "free fall",
        LEFT(Color::Orbit),
    );
    plot.finish()
}
