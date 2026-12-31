//! Chapters 14 to 17: light, shadow, fire, and the last flight.

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::atmosphere::Atmosphere;
use orbiter_core::bodies::find;
use orbiter_core::constants::DAY;
use orbiter_core::exhaust::{Plasma, friction};
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::maneuvers::Leap;
use orbiter_core::skylight::{self, Gas, Mixture, Sight, WAVELENGTHS};
use volume_3::entry::capsule;
use volume_3::landing::{Gate, Model, Moment};
use volume_3::path::{Flight, RADIUS, density};

use super::flight::{falling_capsule, gliding_entry};
use crate::canvas::{Anchor, Canvas, Color, steps, unit, v};
use crate::orbit::{Ellipse, Projection};
use crate::plot::{Axis, Plot};
use crate::shapes::{planet, ship, sun};

const LEFT: fn(Color) -> (Anchor, Color) = |color| (Anchor::Left, color);
const RIGHT: fn(Color) -> (Anchor, Color) = |color| (Anchor::Right, color);

/// The air of the Earth as the simulator draws it.
fn earth() -> Mixture {
    let air = Atmosphere::by_name("EarthAtmJ71G").expect("a model of the original");
    Mixture::of("Earth", &air, RADIUS, 9.82).expect("air that can be seen")
}

/// The colors of red, green and blue light in the figures.
const LIGHTS: [Color; 3] = [Color::Red, Color::Frame, Color::Orbit];

pub fn rayleigh() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("wavelength, in nm", [400.0, 760.0], 40.0),
        Axis::linear("scattered per 100 km of air on the ground", [0.0, 5.0], 1.0),
    );
    let gas = earth().parts[0].scattering.x / Gas::Air.cross_section(WAVELENGTHS[0]);
    let along = |wavelength: f64| gas * Gas::Air.cross_section(wavelength / 1e3) * 1e5;
    plot.function(along, Color::Neutral);
    for (wavelength, color) in WAVELENGTHS.into_iter().zip(LIGHTS) {
        let wavelength = 1e3 * wavelength;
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
    let even = |forward: f64, degrees: f64| {
        4.0 * PI * skylight::phase(DVec3::splat(forward), degrees.to_radians().cos()).x
    };
    plot.dashed([(0.0, 1.0), (180.0, 1.0)], Color::Neutral);
    plot.function(|angle| even(0.0, angle), Color::Orbit);
    plot.function(|angle| even(0.8, angle), Color::Motion);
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

/// How the picture of the sky is made: a line of sight in steps, and at each of them a
/// look at the Sun.
pub fn march() -> Canvas {
    let mut c = Canvas::new(v(-1.45, 4.25), v(6.0, 2.3), 78.0);
    let [ground, top] = [4.6, 5.5];
    let arc = |radius: f64| steps(2.1, 0.5, 60).map(move |angle| unit(angle) * radius);
    let corners = |radius: f64| arc(radius).chain([v(5.4, 3.0), v(-2.8, 3.0)]);
    c.fill(corners(top), Color::Planet, 0.2);
    c.fill(corners(ground), Color::Ground, 1.0);
    let eye = unit(1.69) * ground;
    let direction = unit(0.16);
    let to_sun = unit(1.1);
    // The way from a place to the top of the air.
    let to_top = |place: DVec2, direction: DVec2| {
        let middle = place.dot(direction);
        (middle * middle + top * top - place.length_squared()).sqrt() - middle
    };
    let edge = eye + direction * to_top(eye, direction);
    c.arrow(edge, eye, Color::Motion);
    const STEPS: u32 = 7;
    for step in 0..STEPS {
        let part = (f64::from(step) + 0.5) / f64::from(STEPS);
        let place = eye.lerp(edge, part * part);
        let sun = place + to_sun * to_top(place, to_sun);
        c.dashed(sun, place, Color::Sun);
        c.dot(place, Color::Motion);
    }
    c.dot(eye, Color::Neutral);
    c.label(eye - v(0.12, 0.0), "eye", Anchor::Right, Color::Neutral);
    c.note(v(1.15, 5.68), "from the Sun", Anchor::Center, Color::Sun);
    c.note(edge + v(0.1, 0.0), "space", Anchor::Left, Color::Neutral);
    c
}

pub fn sunset() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("elevation of the Sun, in degrees", [0.0, 60.0], 10.0),
        Axis::linear("part of the light that arrives", [0.0, 1.0], 0.2),
    );
    let earth = earth();
    let arriving = |degrees: f64| {
        let sight = Sight {
            altitude: 0.0,
            up: degrees.to_radians().sin(),
        };
        let way = sight.crossings(earth.top, earth.radius);
        earth
            .left(sight, way.map_or(0.0, |[_, way]| way))
            .to_array()
    };
    let names = ["red", "green", "blue"];
    for (index, (name, color)) in names.into_iter().zip(LIGHTS).enumerate() {
        plot.function(|degrees| arriving(degrees)[index], color);
        // On the horizon, rounded to two digits.
        let parts = arriving(0.0)[index].recip();
        let unit = 10f64.powf(parts.log10().floor() - 1.0);
        let text = format!(
            "{name}: one part in {:.0} on the horizon",
            (parts / unit).round() * unit
        );
        plot.label(
            [25.0, 0.34 - 0.08 * index as f64],
            DVec2::ZERO,
            &text,
            LEFT(color),
        );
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

/// Why an eclipsed Moon is red: the air of the Earth bends light into the shadow.
pub fn red() -> Canvas {
    let mut c = Canvas::new(v(-2.6, -1.35), v(10.2, 2.7), 60.0);
    const AIR: f64 = 0.24;
    let moon = v(6.7, 0.12);
    // The shadow of the Earth without its air.
    let narrow = |x: f64| 1.0 - 0.045 * x;
    c.fill(
        [
            v(0.0, 1.0),
            v(7.6, narrow(7.6)),
            v(7.6, -narrow(7.6)),
            v(0.0, -1.0),
        ],
        Color::Neutral,
        0.28,
    );
    let air = steps(0.0, 2.0 * PI, 120).map(|angle| unit(angle) * (1.0 + AIR));
    c.fill(air, Color::Planet, 0.3);
    // The lower a ray passes, the more it is bent, and the redder it is.
    for (height, color) in [
        (0.03, Color::Red),
        (0.08, Color::Red),
        (0.14, Color::Motion),
        (0.21, Color::Sun),
    ] {
        for side in [1.0, -1.0] {
            let bend = 0.24 * (-height / 0.09_f64).exp();
            let passes = v(0.0, side * (1.0 + height));
            let end = passes + v(1.0, -side * bend.tan()) * 7.6;
            c.stroke([v(-2.6, passes.y), passes, end], color, 1.3, "");
        }
    }
    planet(&mut c, DVec2::ZERO, 1.0, PI);
    c.disc(moon, 0.27, Color::Red);
    c.label(v(0.0, 0.0), "Earth", Anchor::Center, Color::Paper);
    c.label(moon + v(0.0, 0.49), "Moon", Anchor::Center, Color::Neutral);
    c.label(v(2.7, 0.0), "umbra", Anchor::Center, Color::Neutral);
    c.label(v(-2.5, 0.0), "sunlight", Anchor::Left, Color::Sun);
    c
}

/// One layer of clouds, and the two lines that ask for it.
pub fn layer() -> Canvas {
    let mut c = Canvas::new(v(-2.75, 4.1), v(6.3, 2.35), 74.0);
    let [ground, clouds] = [4.6, 5.25];
    let arc = |radius: f64, from: f64, to: f64| {
        steps(from, to, 60).map(move |angle| unit(angle) * radius)
    };
    let corners = arc(ground, 2.3, 0.7).chain([v(3.7, 3.0), v(-3.0, 3.0)]);
    c.fill(corners, Color::Ground, 1.0);
    c.stroke(arc(clouds, 2.3, 0.7), Color::Faint, 1.0, "4 3");
    for [from, to] in [[1.93, 1.72], [1.42, 1.17]] {
        c.stroke(arc(clouds, from, to), Color::Neutral, 6.0, "");
    }
    // The way from a place to the layer.
    let to_layer = |place: DVec2, direction: DVec2| {
        let along = place.dot(direction);
        let below = clouds * clouds - place.length_squared();
        place + direction * below / (along + (along * along + below).sqrt())
    };
    let shaded = unit(1.66) * ground;
    let to_sun = unit(0.86);
    let crossing = to_layer(shaded, to_sun);
    c.stroke([shaded, crossing], Color::Motion, 1.6, "");
    c.dashed(crossing, crossing + to_sun * 0.8, Color::Sun);
    sun(&mut c, crossing + to_sun * 0.95, 0.1);
    c.dot(shaded, Color::Motion);
    c.dot(crossing, Color::Motion);
    c.label(
        shaded - v(0.0, 0.22),
        "in the shadow",
        Anchor::Center,
        Color::Neutral,
    );

    let eye = v(-2.2, 6.1);
    let sight = (unit(1.86) * clouds - eye).normalize();
    let seen = {
        let along = -eye.dot(sight);
        let above = eye.length_squared() - clouds * clouds;
        eye + sight * above / (along + (along * along - above).sqrt())
    };
    c.stroke([eye, seen], Color::Orbit, 1.6, "");
    c.dot(eye, Color::Orbit);
    c.dot(seen, Color::Orbit);
    c.label(eye + v(0.12, 0.05), "eye", Anchor::Left, Color::Orbit);
    c.note(
        unit(1.22) * (clouds + 0.14),
        "clouds",
        Anchor::Left,
        Color::Neutral,
    );
    c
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

/// The contrail of the Delta-glider: 8 meters, 3 seconds, 4 m/s of growth; 150 m/s backward
/// out of a ship that flies with 200 m/s. Above with four puffs per second, below with a
/// hundred.
pub fn exhaust() -> Canvas {
    let mut c = Canvas::new(v(-560.0, -124.0), v(656.0, 264.0), 0.7);
    let [flight, backward, slowdown, life] = [200.0, 150.0, 2.0, 3.0];
    let mut trail = |height: f64, count: u32, dark: f64| {
        for i in (0..count).rev() {
            let age = life * f64::from(i) / f64::from(count);
            let slowed = 1.0 - f64::exp(-slowdown * age);
            let drift = (flight - backward) * slowed / slowdown;
            // A fixed list of small sideways speeds stands for the random ones.
            let sideways = [
                0.3, -0.7, 0.9, -0.2, 0.5, -0.9, 0.1, 0.8, -0.5, 0.6, -0.4, 0.2, -0.6,
            ];
            let aside = 10.0 * sideways[i as usize % sideways.len()] * slowed;
            let at = v(-10.0 + drift - flight * age, height + aside);
            let radius = 4.0 + 2.0 * age;
            c.haze(at, radius, Color::Neutral, dark * (1.0 - age / life));
        }
        let bow = v(6.0, height);
        ship(&mut c, bow, 0.0, 20.0, Color::Orbit);
        c.arrow(bow + v(16.0, 0.0), bow + v(64.0, 0.0), Color::Motion);
        c.label(bow + v(70.0, 14.0), "𝑣", Anchor::Center, Color::Motion);
    };
    trail(48.0, 12, 0.5);
    trail(-78.0, 300, 0.2);
    for (height, text) in [
        (100.0, "four puffs per second, as in the original"),
        (-38.0, "a hundred per second"),
    ] {
        c.note(v(-200.0, height), text, Anchor::Center, Color::Neutral);
    }
    for age in 1..=2 {
        let at = v(-10.0 - 178.0 - 198.0 * (f64::from(age) - 1.0), 8.0);
        c.note(at, &format!("{age} s"), Anchor::Center, Color::Neutral);
    }
    c.dimension(v(-530.0, 116.0), v(-430.0, 116.0), "100 m", Color::Neutral);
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
        "logarithmic",
        LEFT(Color::Orbit),
    );
    plot.label(
        [10.0, linear(10.0)],
        v(8.0, 8.0),
        "linear",
        LEFT(Color::Motion),
    );
    plot.finish()
}

pub fn plasma() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("altitude, in km", [20.0, 120.0], 20.0),
        Axis::log("½ϱ𝑣³, in W/m²", [4, 9]),
    );
    let power = |now: &Flight| friction(density(now.altitude), now.speed);
    let from_the_moon = Flight::entry(11e3, 5.6)
        .fly(0.5, capsule(0.0))
        .take_while(|now| now.altitude > 20e3)
        .collect();
    let cases = [
        (from_the_moon, Color::Other, "from the Moon", [79.0, 3e7]),
        (falling_capsule(), Color::Motion, "a capsule", [33.0, 1.6e7]),
        (gliding_entry(), Color::Orbit, "a glider", [52.0, 5e6]),
    ];
    for (path, color, name, label) in cases {
        let points = path.iter().map(|now| (now.altitude / 1e3, power(now)));
        plot.curve(points, color);
        plot.label(label, DVec2::ZERO, name, LEFT(color));
    }
    let limit = Plasma::default().limit;
    for (limit, text) in [
        (2e8, "the original: a glowing trail"),
        (limit, "the original: flames"),
        (limit / 60.0, "here the glow begins"),
    ] {
        plot.dashed([(20.0, limit), (120.0, limit)], Color::Sun);
        plot.label([119.0, limit], v(0.0, 8.0), text, RIGHT(Color::Sun));
    }
    plot.finish()
}

pub fn journey() -> Canvas {
    let [earth, moon] = ["Earth", "Moon"].map(|name| find(name).expect("a body"));
    let distance = moon.orbit.expect("an orbit").semi_major_axis;
    let mut c = Canvas::new(v(-0.13, -0.28), v(1.29, 0.57), 365.0);
    // The way of the program: from 200 kilometers in a little less than three days.
    const DAYS: f64 = 2.9;
    let low = earth.radius + 200e3;
    let leap = Leap::new(earth.mu(), low, distance, DAYS * DAY);
    let axis = 1.0 / (2.0 / low - leap.speed.powi(2) / earth.mu());
    let way = Ellipse {
        a: axis / distance,
        e: 1.0 - low / axis,
    };
    // The Moon is to the right when the ship arrives.
    let place = |p: DVec2| p.rotate(unit(-leap.angle));
    c.curve(
        steps(0.0, leap.angle, 400).map(|angle| place(way.at_true(angle))),
        Color::Orbit,
    );
    // The mean anomaly grows by so much in a day.
    let turn = DAY * (earth.mu() / axis.powi(3)).sqrt();
    for day in (1..).map(f64::from).take_while(|day| *day < DAYS) {
        let at = place(way.at_mean(turn * day));
        c.dot(at, Color::Orbit);
        let text = format!("day {day:.0}");
        c.note(at - v(0.02, 0.042), &text, Anchor::Center, Color::Orbit);
    }
    c.arc(DVec2::ZERO, 1.0, [-0.25, 0.25], Color::Faint);
    planet(&mut c, DVec2::ZERO, earth.radius / distance, 0.8);
    planet(&mut c, v(1.0, 0.0), moon.radius / distance, 0.8);
    let texts = [
        (v(-0.1, 0.24), "1  runway"),
        (v(-0.1, 0.19), "2  through the air"),
        (v(-0.1, 0.14), "3  parking orbit"),
        (v(-0.1, 0.09), "4  injection: 3.2 km/s"),
        (v(0.56, 0.19), "5  capture: 0.9 km/s"),
        (v(0.56, 0.14), "6  descent: 2.2 km/s"),
        (v(0.56, 0.09), "7  landing pad"),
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
        Axis::linear("way to the pad, in km", [0.0, 220.0], 20.0),
        Axis::linear("height above the pad, in km", [0.0, 20.0], 5.0),
    );
    // A Delta-glider with 17.2 tonnes, as in the log book of the program.
    let moon = Model {
        gravity: find("Moon").expect("a body").surface_gravity(),
        radius: 1735.6e3,
        engines: [3.2e5, 1.825e5, 5e3].map(|thrust| thrust / 17_189.0),
    };
    let gate = Gate::default();
    for (share, color, row) in [
        (0.9, Color::Red, 9.0),
        (0.5, Color::Frame, 7.2),
        (0.38, Color::Orbit, 5.4),
    ] {
        let path = moon.brake(gate, 17.4e3, share);
        let point = |(way, _): &Moment| (way.distance / 1e3, way.height / 1e3);
        plot.curve(path.iter().map(point), color);
        let (Some(first), Some(last)) = (path.first(), path.last()) else {
            continue;
        };
        let [start, end] = [first, last].map(point);
        plot.dot(start.0, start.1, color);
        plot.dot(end.0, end.1, color);
        let text = format!(
            "{:.0} % of the thrust: at the end it sinks with {:.0} m/s",
            100.0 * share,
            -last.1.y
        );
        plot.label([92.0, row], DVec2::ZERO, &text, LEFT(color));
    }
    plot.finish()
}
