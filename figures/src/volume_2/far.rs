//! To the Moon and to Mars (Chapters 17 and 18).

use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

use orbiter_core::bodies::{Body, find};
use orbiter_core::constants::DAY;
use orbiter_core::elements::Orbit;
use orbiter_core::flight::{Attractor, Field};
use orbiter_core::forecast::{Forecast, Visit, aim};
use orbiter_core::glam::{DMat3, DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::lambert::Passage;
use orbiter_core::maneuvers::{Escape, Leap};
use orbiter_core::mfd::transfer::{self, Burn, Facts, Path};

use crate::canvas::{Anchor, Canvas, Color, ring, steps, unit, v};
use crate::instruments::display;
use crate::orbit::{Ellipse, eccentric_anomaly, fall};
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, planet, sun};

fn body(name: &str) -> &'static Body {
    find(name).expect("a body of the catalogue")
}

/// The burn from a circular orbit to a hyperbola with the speed `excess` far away.
fn leave(body: &Body, altitude: f64, excess: f64) -> f64 {
    Escape::new(body.mu(), body.radius + altitude, excess).burn
}

/// The Earth, the Moon and a small ship, seen in the frame that turns with the Moon.
/// Lengths are in distances of the Moon, times in radians of its orbit.
struct EarthAndMoon {
    /// The Moon's share of the mass.
    share: f64,
    distance: f64,
}

impl EarthAndMoon {
    fn new() -> Self {
        let [earth, moon] = ["Earth", "Moon"].map(body);
        Self {
            share: moon.mass / (earth.mass + moon.mass),
            distance: moon.orbit.expect("an orbit").semi_major_axis,
        }
    }

    fn earth(&self) -> DVec2 {
        v(-self.share, 0.0)
    }

    fn moon(&self) -> DVec2 {
        v(1.0 - self.share, 0.0)
    }

    fn rate(&self, [r, w]: [DVec2; 2]) -> [DVec2; 2] {
        let pull = |center: DVec2, mass: f64| {
            let away = r - center;
            -away * mass / away.length().powi(3)
        };
        let gravity =
            pull(self.earth(), 1.0 - self.share) + pull(self.moon(), self.share);
        // Centrifugal and Coriolis accelerations of the turning frame.
        [w, gravity + r - 2.0 * w.perp()]
    }

    /// The flight away from the point behind the Moon where it crosses the line of the two
    /// bodies at a right angle, until it is nearest to the Earth: positions and times.
    fn home(&self, altitude: f64, speed: f64) -> Vec<(DVec2, f64)> {
        let radius = (body("Moon").radius + altitude) / self.distance;
        let mut state = [self.moon() + v(radius, 0.0), v(0.0, -speed)];
        let mut time = 0.0;
        let mut path = vec![(state[0], time)];
        let add =
            |[r, w]: [DVec2; 2], [dr, dw]: [DVec2; 2], h: f64| [r + dr * h, w + dw * h];
        loop {
            let [near, far] = [self.moon(), self.earth()].map(|c| state[0].distance(c));
            let step = (0.02 * near.powf(1.5) / self.share.sqrt())
                .min(0.02 * far.powf(1.5))
                .min(0.004);
            let k1 = self.rate(state);
            let k2 = self.rate(add(state, k1, step / 2.0));
            let k3 = self.rate(add(state, k2, step / 2.0));
            let k4 = self.rate(add(state, k3, step));
            let sum = [0, 1].map(|i| (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) / 6.0);
            let next = add(state, sum, step);
            time += step;
            let before = state[0].distance(self.earth());
            if (next[0].distance(self.earth()) > before && before < 0.4) || time > 2.0 {
                return path;
            }
            state = next;
            path.push((state[0], time));
        }
    }

    /// A flight around the Moon and back, both ends 400 km above the Earth.
    fn free_return(&self, altitude: f64) -> Vec<(DVec2, f64)> {
        let goal = (body("Earth").radius + 400e3) / self.distance;
        let escape = (2.0 * self.share
            / ((body("Moon").radius + altitude) / self.distance))
            .sqrt();
        let lowest = |speed: f64| {
            let path = self.home(altitude, speed);
            path.last().map_or(f64::MAX, |p| p.0.distance(self.earth()))
        };
        let [mut low, mut high] = [1.08 * escape, 1.12 * escape];
        for _ in 0..40 {
            let middle = f64::midpoint(low, high);
            if lowest(middle) > goal {
                low = middle;
            } else {
                high = middle;
            }
        }
        let back = self.home(altitude, low);
        // The way there is the mirror image of the way back.
        let there = back.iter().rev().map(|&(r, t)| (v(r.x, -r.y), -t));
        let there: Vec<_> = there.collect();
        [there, back].concat()
    }
}

pub fn free_return() -> Canvas {
    let system = EarthAndMoon::new();
    let path = system.free_return(250e3);
    let days = body("Moon").orbit.map_or(0.0, |orbit| {
        let mu = body("Earth").mu() + body("Moon").mu();
        (orbit.semi_major_axis.powi(3) / mu).sqrt() / DAY
    });
    let mut c = Canvas::new(v(-0.15, -0.82), v(2.95, 1.72), 150.0);
    let earth = body("Earth").radius / system.distance;
    let moon = body("Moon").radius / system.distance;
    // Above: the frame that turns with the Moon.
    c.curve(path.iter().map(|&(r, _)| r), Color::Orbit);
    c.dashed(system.earth(), system.moon() + v(0.12, 0.0), Color::Faint);
    planet(&mut c, system.earth(), earth, 2.4);
    c.disc(system.moon(), moon.max(0.012), Color::Ground);
    c.note(v(-0.02, 0.1), "Earth", Anchor::Center, Color::Neutral);
    c.note(v(0.99, 0.13), "Moon", Anchor::Center, Color::Neutral);
    heading(&mut c, v(0.5, 0.78), "turning with the Moon");
    // To the right: the frame that does not turn.
    let shift = v(1.7, 0.0);
    let fixed = |r: DVec2, t: f64| shift + unit(t).rotate(r);
    c.curve(path.iter().map(|&(r, t)| fixed(r, t)), Color::Orbit);
    let last = path.last().map_or(0.0, |p| p.1);
    c.stroke(
        steps(-last, last, 60).map(|t| fixed(system.moon(), t)),
        Color::Ground,
        1.2,
        "4 3",
    );
    planet(&mut c, fixed(system.earth(), 0.0), earth, 2.4);
    for (time, text, offset, anchor) in [
        (-last, "Moon at the start", v(-0.05, -0.04), Anchor::Right),
        (0.0, "at the visit", v(0.05, 0.1), Anchor::Right),
        (last, "at the end", v(-0.05, 0.03), Anchor::Right),
    ] {
        let at = fixed(system.moon(), time);
        c.disc(at, 0.014, Color::Ground);
        c.note(at + offset, text, anchor, Color::Neutral);
    }
    heading(&mut c, v(2.1, 0.78), "not turning");
    let whole = format!("back after {:.1} days", 2.0 * last * days);
    c.note(v(0.5, -0.4), &whole, Anchor::Center, Color::Orbit);
    c
}

/// One step for a body around a center with μ = 1. `late` is the flaw in the original's
/// Transfer MFD: the position moves before the last stage is computed.
fn runge_kutta([r, w]: [DVec2; 2], step: f64, late: bool) -> [DVec2; 2] {
    let pull = |r: DVec2| -r / r.length().powi(3);
    let half = step / 2.0;
    let a0 = pull(r);
    let v1 = w + a0 * half;
    let a1 = pull(r + w * half);
    let v2 = w + a1 * half;
    let a2 = pull(r + v1 * half);
    let next = r + (w + (v1 + v2) * 2.0 + w + a2 * step) * step / 6.0;
    let base = if late { next } else { r };
    let a3 = pull(base + v2 * step);
    [next, w + (a0 + (a1 + a2) * 2.0 + a3) * step / 6.0]
}

pub fn order_of_the_method() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("steps per revolution", [2, 4]),
        Axis::log("error after one revolution, in radii", [-12, 1]),
    );
    // An ellipse with e = 0.5, from the periapsis, once around.
    let orbit = Ellipse { a: 1.0, e: 0.5 };
    let start = [orbit.at_true(0.0), v(0.0, 3f64.sqrt())];
    let error = |count: u32, late: bool| {
        let step = TAU / f64::from(count);
        let end = (0..count).fold(start, |state, _| runge_kutta(state, step, late));
        end[0].distance(start[0])
    };
    let counts: Vec<u32> = (0..=20)
        .map(|i| {
            100 * 10u32.pow(i / 10)
                * [10, 13, 16, 20, 25, 32, 40, 50, 63, 79][i as usize % 10]
                / 10
        })
        .collect();
    for (late, color, text, at) in [
        (
            true,
            Color::Motion,
            "in the original's order",
            [1200.0, 1.8],
        ),
        (
            false,
            Color::Orbit,
            "the method as it should be",
            [230.0, 1e-9],
        ),
    ] {
        let points: Vec<_> = counts
            .iter()
            .map(|&count| (f64::from(count), error(count, late)))
            .collect();
        plot.curve(points, color);
        plot.label(at, DVec2::ZERO, text, (Anchor::Left, color));
    }
    plot.finish()
}

pub fn days_to_the_moon() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("days to the Moon", [2.0, 5.0], 0.5),
        Axis::linear("m/s more than the cheapest flight", [0.0, 600.0], 100.0),
    );
    let [earth, moon] = ["Earth", "Moon"].map(body);
    let distance = moon.orbit.expect("an orbit").semi_major_axis;
    let radius = earth.radius + 400e3;
    let circular = earth.circular_speed(400e3);
    let cheapest = circular * (2.0 * distance / (radius + distance)).sqrt();
    let moon_speed = ((earth.mu() + moon.mu()) / distance).sqrt();
    let flight = |days: f64| {
        let Leap { speed, .. } = Leap::new(earth.mu(), radius, distance, days * DAY);
        let axis = 1.0 / (2.0 / radius - speed.powi(2) / earth.mu());
        let sideways = radius * speed / distance;
        let square = earth.mu() * (2.0 / distance - 1.0 / axis);
        let outward = (square - sideways.powi(2)).max(0.0).sqrt();
        let excess = outward.hypot(sideways - moon_speed);
        (days, speed, leave(moon, 100e3, excess))
    };
    let slowest = Leap::new(earth.mu(), radius, distance, 10.0 * DAY).time / DAY;
    let (_, _, capture) = flight(slowest);
    let flights: Vec<_> = steps(2.0, slowest, 300).map(flight).collect();

    for (which, color, name, at) in [
        (0, Color::Orbit, "leaving the Earth", [2.12, 105.0]),
        (1, Color::Frame, "braking at the Moon", [2.12, 148.0]),
        (2, Color::Motion, "both", [2.62, 262.0]),
    ] {
        let points = flights.iter().map(|&(days, speed, burn)| {
            let extra = [speed - cheapest, burn - capture];
            let [leaving, braking] = extra;
            (days, [leaving, braking, leaving + braking][which])
        });
        plot.curve(points, color);
        plot.label(at, DVec2::ZERO, name, (Anchor::Left, color));
    }
    plot.finish()
}

/// The Earth and the Moon, on circles around their common center of mass.
fn sky(days: f64) -> Vec<StateVector> {
    let [earth, moon] = ["Earth", "Moon"].map(body);
    let distance = moon.orbit.expect("an orbit").semi_major_axis;
    let sum = earth.mu() + moon.mu();
    let rate = (sum / distance.powi(3)).sqrt();
    let (sin, cos) = (rate * days * DAY).sin_cos();
    let shares = [-moon.mu() / sum, earth.mu() / sum];
    let states = shares.map(|share| StateVector {
        position: share * distance * DVec3::new(cos, 0.0, sin),
        velocity: share * rate * distance * DVec3::new(-sin, 0.0, cos),
    });
    states.to_vec()
}

/// A ship that leaves a circle 265 kilometers high for the Moon, `angle` before the
/// direction of the Moon.
struct Departure {
    burn: f64,
    angle: f64,
}

impl Departure {
    const ALTITUDE: f64 = 265e3;

    /// A flight of three days that passes the Moon 100 kilometers above the ground.
    fn new() -> Self {
        let goal = body("Moon").radius + 100e3;
        let burn = 3_137.0;
        let angle = aim(2.3, 0.01, 10.0, |angle| {
            // Around the Moon against its own sense of motion.
            Self { burn, angle }.visit().miss(goal, DVec3::NEG_Y)
        });
        Self {
            burn,
            angle: angle.expect("a way to the Moon"),
        }
    }

    /// The motion on the circle at the moment of the burn.
    fn before(&self) -> StateVector {
        let earth = body("Earth");
        let (sin, cos) = (-self.angle).sin_cos();
        StateVector {
            position: (earth.radius + Self::ALTITUDE) * DVec3::new(cos, 0.0, sin),
            velocity: earth.circular_speed(Self::ALTITUDE) * DVec3::new(-sin, 0.0, cos),
        }
    }

    fn forecast(&self) -> Forecast {
        let mut ship = self.before();
        ship.velocity += self.burn * ship.velocity.normalize();
        let bodies = ["Earth", "Moon"].map(body).into_iter().zip(sky(0.0));
        let bodies = bodies.map(|(body, state)| Attractor {
            mu: body.mu(),
            ends: [state; 2],
            lumps: None,
        });
        let field = Field {
            bodies: bodies.collect(),
            ..Field::default()
        };
        Forecast::new(sky(0.0)[0] + ship, field).expect("two bodies")
    }

    fn visit(&self) -> Visit {
        let moon = body("Moon");
        self.forecast().visit((1, moon.radius), 10.0, sky)
    }
}

pub fn aiming() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("seconds later than planned", [-40.0, 40.0], 10.0),
        Axis::linear("1000 km", [-10.0, 10.0], 5.0),
    );
    let [earth, moon] = ["Earth", "Moon"].map(body);
    let plan = Departure::new();
    // In a second the ship goes on by this angle.
    let radius = earth.radius + Departure::ALTITUDE;
    let rate = earth.circular_speed(Departure::ALTITUDE) / radius;
    let visits: Vec<_> = steps(-40.0, 40.0, 160)
        .map(|seconds| {
            let angle = plan.angle - rate * seconds;
            (seconds, Departure { angle, ..plan }.visit())
        })
        .collect();
    let goal = moon.radius + 100e3;
    let altitudes = visits.iter().map(|(seconds, visit)| {
        let altitude = visit.orbit.periapsis_distance() - moon.radius;
        (*seconds, altitude / 1e6)
    });
    plot.curve(altitudes, Color::Motion);
    let misses = visits
        .iter()
        .map(|(seconds, visit)| (*seconds, visit.miss(goal, DVec3::NEG_Y) / 1e6));
    plot.curve(misses, Color::Orbit);
    plot.dot(0.0, 0.0, Color::Orbit);
    let right = (Anchor::Right, Color::Motion);
    plot.label([-24.0, 7.6], DVec2::ZERO, "lowest altitude", right);
    let left = (Anchor::Left, Color::Orbit);
    plot.label([-20.0, -6.6], DVec2::ZERO, "distance from the goal", left);
    plot.finish()
}

/// The instrument five minutes before the burn, with the plan and the path.
pub fn transfer_mfd() -> Canvas {
    let mut c = Canvas::points(440.0, 292.0);
    let [earth, moon] = ["Earth", "Moon"].map(body);
    let plan = Departure::new();
    let early = -300.0;
    let own = Orbit::from_state(plan.before(), earth.mu()).state_at(early);
    let own = Orbit::from_state(own, earth.mu());
    let bodies = sky(early / DAY);
    let target = bodies[1] - bodies[0];
    let mut forecast = plan.forecast();
    let nearest = plan.visit().orbit.periapsis_distance();
    let mut points = vec![forecast.seen_from(0).position];
    while points.len() < 2_000 {
        forecast.go_on(10.0, sky);
        points.push(forecast.seen_from(0).position);
    }
    let path = Path {
        points,
        time: forecast.date() * DAY,
        nearest: Some(nearest),
    };
    let screen = transfer::draw(&Facts {
        reference: earth.name,
        source: None,
        own,
        target: Some((moon.name, Orbit::from_state(target, earth.mu() + moon.mu()))),
        burn: Some(Burn {
            longitude: (-plan.angle).rem_euclid(TAU),
            change: plan.burn,
        }),
        path: Some(&path),
    });
    let buttons = [
        "REF", "SRC", "TGT", "NT", "HTO", "NUM", "UPD", "STP", "EJ-", "EJ+", "DV-",
        "DV+",
    ];
    display(&mut c, v(92.0, 26.0), &screen, &buttons);
    c
}

pub fn to_mars() -> Canvas {
    let mut c = Canvas::new(v(-1.75, -1.72), v(4.6, 3.44), 95.0);
    let [earth, mars] =
        ["Earth", "Mars"].map(|name| body(name).orbit.expect("an orbit"));
    let ratio = mars.semi_major_axis / earth.semi_major_axis;
    let path = Ellipse::between(1.0, ratio);
    let duration = PI * path.a.powf(1.5);
    let rate = ratio.powf(-1.5);
    let lead = PI - rate * duration;
    sun(&mut c, DVec2::ZERO, 0.07);
    c.curve(ring(DVec2::ZERO, 1.0), Color::Frame);
    c.curve(ring(DVec2::ZERO, ratio), Color::Other);
    c.stroke(
        steps(0.0, PI, 90).map(|angle| path.at_eccentric(angle)),
        Color::Orbit,
        2.2,
        "",
    );
    c.dashed(DVec2::ZERO, v(1.0, 0.0), Color::Neutral);
    c.dashed(DVec2::ZERO, unit(lead) * ratio, Color::Neutral);
    c.arc(DVec2::ZERO, 0.42, [0.0, lead], Color::Neutral);
    let angle = format!("{:.0}°", lead.to_degrees());
    c.note(
        unit(lead / 2.0) * 0.58,
        &angle,
        Anchor::Center,
        Color::Neutral,
    );
    for (at, text, offset, anchor, color) in [
        (
            v(1.0, 0.0),
            "Earth at the start",
            v(-0.07, -0.1),
            Anchor::Right,
            Color::Frame,
        ),
        (
            unit(duration),
            "Earth at the end",
            v(0.02, -0.14),
            Anchor::Center,
            Color::Frame,
        ),
        (
            unit(lead) * ratio,
            "Mars at the start",
            v(0.07, 0.08),
            Anchor::Left,
            Color::Other,
        ),
        (
            v(-ratio, 0.0),
            "Mars at the end",
            v(0.1, 0.0),
            Anchor::Left,
            Color::Other,
        ),
    ] {
        c.dot(at, color);
        c.note(at + offset, text, anchor, color);
    }
    let days = duration / TAU * 365.257;
    c.note(
        v(0.0, 1.12),
        &format!("{days:.0} days"),
        Anchor::Center,
        Color::Orbit,
    );
    c
}

pub fn escape() -> Canvas {
    let mut c = Canvas::new(v(-7.8, -2.2), v(12.2, 7.4), 36.0);
    let [sun_body, earth, mars] = ["Sun", "Earth", "Mars"].map(body);
    let [home, there] =
        [earth, mars].map(|b| b.orbit.expect("an orbit").semi_major_axis);
    let excess =
        (sun_body.mu() / home).sqrt() * ((2.0 * there / (home + there)).sqrt() - 1.0);
    // Lengths in radii of the Earth.
    let low = 1.0 + 400e3 / earth.radius;
    let e = 1.0 + low * earth.radius * excess.powi(2) / earth.mu();
    let limit = (-1.0 / e).acos();
    // Turned so that the asymptote points to the left, along the Earth's velocity.
    let turn = PI - limit;
    planet(&mut c, DVec2::ZERO, 1.0, -1.57);
    c.stroke(ring(DVec2::ZERO, low), Color::Frame, 1.4, "");
    let radius = |angle: f64| low * (1.0 + e) / (1.0 + e * angle.cos());
    let path = steps(0.0, limit - 0.02, 300)
        .map(|angle| unit(angle + turn) * radius(angle))
        .take_while(|p| p.x > -7.6);
    c.curve(path, Color::Orbit);
    let burn = unit(turn) * low;
    let forward = unit(turn).perp();
    c.arrow(burn, burn + forward * 1.7, Color::Motion);
    c.dot(burn, Color::Motion);
    c.dashed(DVec2::ZERO, burn, Color::Neutral);
    c.dashed(DVec2::ZERO, v(-3.2, 0.0), Color::Neutral);
    c.arc(DVec2::ZERO, 1.9, [turn, PI], Color::Neutral);
    let center = format!("{:.0}°", limit.to_degrees());
    c.note(
        unit((turn + PI) / 2.0) * 2.25,
        &center,
        Anchor::Center,
        Color::Neutral,
    );
    c.arrow(v(-3.4, -1.55), v(-6.6, -1.55), Color::Frame);
    c.note(
        v(-3.2, -1.55),
        "the Earth's flight around the Sun",
        Anchor::Left,
        Color::Frame,
    );
    let speed = leave(earth, 400e3, excess) / 1e3;
    c.note(
        burn + forward * 1.7 + v(0.1, 0.25),
        &format!("burn: {speed:.2} km/s"),
        Anchor::Left,
        Color::Motion,
    );
    let rest = format!("{:.2} km/s remain far away", excess / 1e3);
    c.note(v(-7.6, 4.6), &rest, Anchor::Left, Color::Orbit);
    c
}

pub fn lambert_arcs() -> Canvas {
    let mut c = Canvas::new(v(-2.2, -1.0), v(5.2, 3.35), 88.0);
    let from = v(1.0, 0.0);
    let to = unit(f64::to_radians(125.0)) * 1.5;
    sun(&mut c, DVec2::ZERO, 0.07);
    c.dashed(DVec2::ZERO, from, Color::Neutral);
    c.dashed(DVec2::ZERO, to, Color::Neutral);
    let flat = |p: DVec2| DVec3::new(p.x, p.y, 0.0);
    for (time, color, at, anchor) in [
        (1.2, Color::Motion, v(0.1, 0.55), Anchor::Center),
        (2.2, Color::Other, v(1.4, 0.9), Anchor::Left),
        (3.6, Color::Orbit, v(1.4, 1.15), Anchor::Left),
        (6.0, Color::Frame, v(1.4, 1.4), Anchor::Left),
    ] {
        // Against the hands of a clock, as seen from the reader.
        let ends = [flat(from), flat(to)];
        let Some(passage) = Passage::new(1.0, ends, time, DVec3::NEG_Z) else {
            continue;
        };
        let velocity = v(passage.departure.x, passage.departure.y);
        let step = 0.01;
        let path = fall(from, velocity, step).map(|[r, _]| r);
        c.curve(path.take((time / step) as usize + 1), color);
        c.arrow(from, from + velocity * 0.35, color);
        let days = time / TAU * 365.257;
        c.note(at, &format!("{days:.0} days"), anchor, color);
    }
    c.dot(from, Color::Neutral);
    c.dot(to, Color::Neutral);
    c.note(from + v(0.08, -0.12), "start", Anchor::Left, Color::Neutral);
    c.note(to + v(-0.08, -0.12), "goal", Anchor::Right, Color::Neutral);
    c
}

/// The mean orbit of a planet at J2000 and its change per century: a, e, i, L, ϖ, Ω, in
/// astronomical units and degrees (E. M. Standish, JPL).
type Elements = [[f64; 2]; 6];

const EARTH: Elements = [
    [1.000_002_61, 0.000_005_62],
    [0.016_711_23, -0.000_043_92],
    [-0.000_015_31, -0.012_946_68],
    [100.464_571_66, 35_999.372_449_81],
    [102.937_681_93, 0.323_273_64],
    [0.0, 0.0],
];
const MARS: Elements = [
    [1.523_710_34, 0.000_018_47],
    [0.093_394_10, 0.000_078_82],
    [1.849_691_42, -0.008_131_31],
    [-4.553_432_05, 19_140.302_684_99],
    [-23.943_629_59, 0.444_410_88],
    [49.559_538_91, -0.292_573_43],
];

/// The position and velocity in units of AU and of the Earth's mean speed, `days` after
/// J2000, in the frame of the ecliptic.
fn planet_state(elements: Elements, days: f64) -> [DVec3; 2] {
    let centuries = days / 36_525.0;
    let [a, e, i, long, peri, node] = elements.map(|[at, rate]| at + rate * centuries);
    let [i, long, peri, node] = [i, long, peri, node].map(f64::to_radians);
    let anomaly = eccentric_anomaly((long - peri).rem_euclid(TAU), e);
    let b = a * (1.0 - e * e).sqrt();
    let place = DVec3::new(a * (anomaly.cos() - e), b * anomaly.sin(), 0.0);
    let rate = a.powf(-1.5) / (1.0 - e * anomaly.cos());
    let velocity = DVec3::new(-a * anomaly.sin(), b * anomaly.cos(), 0.0) * rate;
    let turn = DMat3::from_rotation_z(node)
        * DMat3::from_rotation_x(i)
        * DMat3::from_rotation_z(peri - node);
    [place, velocity].map(|p| turn * p)
}

/// The curve where a function on a grid has the value `level`, as lists of points.
fn contour(values: &[Vec<f64>], level: f64) -> Vec<Vec<DVec2>> {
    // Every point lies on an edge between two neighbors of the grid.
    type Edge = (usize, usize, bool);
    let mut next: BTreeMap<Edge, Vec<Edge>> = BTreeMap::new();
    let mut place: BTreeMap<Edge, DVec2> = BTreeMap::new();
    let value = |x: usize, y: usize| values[x][y];
    let number = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    for (x, columns) in values.windows(2).enumerate() {
        for (y, _) in columns[0].windows(2).enumerate() {
            let edges = [
                (x, y, true),
                (x + 1, y, false),
                (x, y + 1, true),
                (x, y, false),
            ];
            let crossed: Vec<Edge> = edges
                .into_iter()
                .filter(|&(i, j, flat)| {
                    let [a, b] = if flat {
                        [value(i, j), value(i + 1, j)]
                    } else {
                        [value(i, j), value(i, j + 1)]
                    };
                    // The steep ridge of flights by half a revolution has no contour.
                    (a < level) != (b < level) && (a - b).abs() < 0.6
                })
                .collect();
            for &(i, j, flat) in &crossed {
                let a = value(i, j);
                let b = if flat {
                    value(i + 1, j)
                } else {
                    value(i, j + 1)
                };
                let part = (level - a) / (b - a);
                let along = if flat { v(part, 0.0) } else { v(0.0, part) };
                place.insert((i, j, flat), v(number(i), number(j)) + along);
            }
            for &[a, b] in crossed.as_chunks().0 {
                next.entry(a).or_default().push(b);
                next.entry(b).or_default().push(a);
            }
        }
    }
    let mut curves = Vec::new();
    // Begin at the ends of open curves, and then take the closed ones.
    let ends: Vec<Edge> = next
        .iter()
        .filter(|(_, links)| links.len() == 1)
        .map(|(&edge, _)| edge)
        .collect();
    let all: Vec<Edge> = next.keys().copied().collect();
    for start in ends.into_iter().chain(all) {
        let mut curve = Vec::new();
        let mut at = start;
        while let Some(links) = next.remove(&at) {
            curve.push(place[&at]);
            match links.iter().find(|link| next.contains_key(link)) {
                Some(&link) => at = link,
                None => {
                    // Close the curve if it came back to its start.
                    if links.contains(&start) && curve.len() > 2 {
                        curve.push(place[&start]);
                    }
                    break;
                }
            }
        }
        if curve.len() > 12 {
            curves.push(curve);
        }
    }
    curves
}

pub fn porkchop() -> Canvas {
    // Days after 1 September 2028 and after 1 June 2029.
    let mut plot = Plot::sized(
        Axis::linear("start, days after 1 September 2028", [0.0, 200.0], 20.0),
        Axis::linear("arrival, days after 1 June 2029", [0.0, 300.0], 50.0),
        v(560.0, 400.0),
    );
    let [first_start, first_arrival] = [10_470.5, 10_743.5];
    let step = 2.5;
    let [sun_body, earth] = ["Sun", "Earth"].map(body);
    let home = earth.orbit.expect("an orbit").semi_major_axis;
    let unit_speed = (sun_body.mu() / home).sqrt();
    let day = DAY * unit_speed / home;
    let costs = |start: f64, arrival: f64| -> Option<[f64; 2]> {
        let [from, moving] = planet_state(EARTH, start);
        let [to, waiting] = planet_state(MARS, arrival);
        let time = (arrival - start) * day;
        let passage = Passage::new(1.0, [from, to], time, DVec3::NEG_Z)?;
        let excess = (passage.departure - moving).length() * unit_speed;
        let rest = (passage.arrival - waiting).length() * unit_speed;
        Some([leave(earth, 400e3, excess) / 1e3, rest / 1e3])
    };
    let grid: Vec<Vec<[f64; 2]>> = (0..=80)
        .map(|i| {
            (0..=120)
                .map(|j| {
                    let start = first_start + f64::from(i) * step;
                    let arrival = first_arrival + f64::from(j) * step;
                    costs(start, arrival)
                        .map_or([99.0; 2], |cost| cost.map(|c| c.min(99.0)))
                })
                .collect()
        })
        .collect();
    for (which, levels, color) in [
        (0, [3.6, 3.8, 4.0, 4.5, 5.0, 6.0].as_slice(), Color::Orbit),
        (1, &[3.0, 4.0, 5.0], Color::Motion),
    ] {
        let layer: Vec<Vec<f64>> = grid
            .iter()
            .map(|column| column.iter().map(|cost| cost[which]).collect())
            .collect();
        for &level in levels {
            let curves = contour(&layer, level)
                .into_iter()
                .map(|curve| curve.into_iter().map(|p| p * step).collect::<Vec<_>>());
            for curve in curves {
                let points = curve.iter().map(|p| (p.x, p.y));
                // The number stands where the curve crosses a certain day of arrival.
                let (day, side) = if which == 0 {
                    (152.0, 95.0)
                } else {
                    (75.0, 125.0)
                };
                let place = curve
                    .iter()
                    .filter(|p| (p.x < side) == (which == 0) && (p.y - day).abs() < 3.0)
                    .min_by(|a, b| a.x.total_cmp(&b.x));
                if which == 0 {
                    plot.curve(points, color);
                } else {
                    plot.dashed(points, color);
                }
                if let Some(place) = place {
                    let text = format!("{level:.1}");
                    let (offset, anchor) = (v(-3.0, 6.0), Anchor::Right);
                    plot.label([place.x, place.y], offset, &text, (anchor, color));
                }
            }
        }
    }
    let best = grid
        .iter()
        .zip(0..)
        .flat_map(|(column, i)| {
            column.iter().zip(0..).map(move |(cost, j)| (cost[0], i, j))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((cost, i, j)) = best {
        let [x, y] = [i, j].map(|n: i32| f64::from(n) * step);
        plot.dot(x, y, Color::Motion);
        let text = format!("{cost:.2}");
        plot.label([x, y], v(5.0, 8.0), &text, (Anchor::Left, Color::Neutral));
    }
    plot.finish()
}
