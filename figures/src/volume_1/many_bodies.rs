//! Chapter 14: who pulls, who matters, and the five points of Lagrange.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_3};

use orbiter_core::bodies::{BODIES, find};
use orbiter_core::constants::DAY;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::ephemeris::between;
use orbiter_core::frames::turn;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::integrators::{Method, falling};
use orbiter_core::lagrange::{on_the_line, points};
use orbiter_core::sources::{Source, acceleration};
use orbiter_golden::horizons;

use crate::canvas::{Anchor, Canvas, Color, steps, unit, v};
use crate::contour::Grid;
use crate::plot::{Axis, Plot};

const DISTANCE_OF_MOON: f64 = 3.844e8;

fn mu(name: &str) -> f64 {
    find(name).expect("a body").mu()
}

/// The pulls of the bodies at a ship in the geostationary orbit, and their tides.
pub fn pulls_and_tides() -> Canvas {
    const SHIP: f64 = 4.2164e7;
    let earth = mu("Earth") / (SHIP * SHIP);
    let year = 1.495_978_707e11;
    // As near as they come, and in a line with the ship.
    let bodies: Vec<_> = ["Moon", "Sun", "Venus", "Jupiter", "Mars", "Saturn"]
        .into_iter()
        .map(|name| {
            let distance = match name {
                "Moon" => DISTANCE_OF_MOON,
                "Sun" => year,
                _ => {
                    let orbit = find(name).and_then(|body| body.orbit);
                    (orbit.expect("a planet").semi_major_axis - year).abs()
                }
            };
            let source = Source {
                position: DVec3::X * distance,
                mu: mu(name),
            };
            let ship = DVec3::X * SHIP;
            let parts = [source.pull(ship), source.tide(ship)];
            (name, parts.map(|part| part.length() / earth))
        })
        .collect();
    let mut plot = Plot::sized(
        Axis::log("part of the Earth's pull", [-12, 0]),
        Axis::linear("", [0.5, bodies.len() as f64 + 0.5], 100.0),
        v(560.0, 260.0),
    );
    let rows = (1..).map(f64::from);
    for ((name, [pull, tide]), row) in bodies.iter().rev().zip(rows) {
        for (value, [low, high], color) in [
            (*pull, [0.02, 0.36], Color::Neutral),
            (*tide, [-0.36, -0.02], Color::Orbit),
        ] {
            let [low, high] = [plot.at(1e-12, row + low), plot.at(value, row + high)];
            plot.canvas().fill(
                [low, v(high.x, low.y), high, v(low.x, high.y)],
                color,
                0.55,
            );
        }
        let style = (Anchor::Right, Color::Neutral);
        plot.label([1e-12, row], v(-5.0, 0.0), name, style);
    }
    let top = bodies.len() as f64;
    let [(_, [pull, tide]), ..] = bodies[..] else {
        unreachable!("the Moon comes first")
    };
    for (value, up, text, color) in [
        (pull, 0.19, "pull", Color::Neutral),
        (tide, -0.19, "tide", Color::Orbit),
    ] {
        plot.label([value, top + up], v(6.0, 0.0), text, (Anchor::Left, color));
    }
    plot.finish()
}

/// How much the other body disturbs an orbit around the Moon, and one around the Earth.
pub fn two_descriptions() -> Canvas {
    let [earth, moon] = ["Earth", "Moon"].map(mu);
    // On the side of the Earth, where both bodies are in a line with the ship.
    let ratio = |center: f64, other: f64, distance: f64| {
        let other = Source {
            position: DVec3::X * DISTANCE_OF_MOON,
            mu: other,
        };
        let ship = DVec3::X * distance;
        other.tide(ship).length() / (center / (distance * distance))
    };
    let around_moon = |away: f64| ratio(moon, earth, away * 1e6);
    let around_earth = |away: f64| ratio(earth, moon, DISTANCE_OF_MOON - away * 1e6);
    let mut plot = Plot::new(
        Axis::linear("distance from the Moon, in 1000 km", [0.0, 100.0], 20.0),
        Axis::log("disturbance, in parts of the pull", [-4, 1]),
    );
    let ways = steps(4.0, 100.0, 200);
    plot.curve(
        ways.clone().map(|away| (away, around_moon(away))),
        Color::Orbit,
    );
    plot.curve(
        ways.clone().map(|away| (away, around_earth(away))),
        Color::Other,
    );
    let crossing = ways
        .clone()
        .find(|&away| around_moon(away) > around_earth(away))
        .expect("they cross");
    plot.dashed([(crossing, 1e-4), (crossing, 10.0)], Color::Neutral);
    for (at, shift, text, color) in [
        ([31.0, 2e-2], v(0.0, 0.0), "around the Moon", Color::Orbit),
        ([27.0, 5.0], v(0.0, 0.0), "around the Earth", Color::Other),
    ] {
        plot.label(at, shift, text, (Anchor::Left, color));
    }
    plot.finish()
}

/// How ships that begin one meter from the five points leave them.
pub fn one_meter() -> Canvas {
    const STEP: f64 = 3600.0;
    const DAYS: u32 = 120;
    let [earth, moon] = ["Earth", "Moon"].map(mu);
    let share = moon / (earth + moon);
    let circle = Elements {
        semi_major_axis: DISTANCE_OF_MOON,
        ..Elements::default()
    };
    let orbit = Orbit::new(circle, earth + moon);
    let start = orbit.state_at(0.0);
    let mut plot = Plot::new(
        Axis::linear("days", [0.0, f64::from(DAYS)], 20.0),
        Axis::log("meters from the point", [-1, 9]),
    );
    let lines = [
        (0, "L1", Color::Orbit),
        (1, "L2", Color::Frame),
        (2, "L3", Color::Other),
        (3, "L4", Color::Motion),
    ];
    for (index, name, color) in lines {
        let mut ship = points(start, share)[index];
        ship.position += start.position.normalize();
        let path: Vec<_> = (0..DAYS * 24)
            .map(|step| {
                let time = f64::from(step) * STEP;
                let rate = falling(|part, position| {
                    let position_of_moon = orbit.state_at(time + part).position;
                    let source = Source {
                        position: position_of_moon,
                        mu: moon,
                    };
                    acceleration(position, earth, [source])
                });
                ship = Method::Rk8.step(ship, STEP, rate);
                let time = time + STEP;
                let place = points(orbit.state_at(time), share)[index];
                (time / DAY, ship.position.distance(place.position))
            })
            .take_while(|(_, away)| *away < 1e8)
            .collect();
        let (day, away) = match name {
            "L1" => (16.0, 1e6),
            "L2" => (28.0, 1e4),
            "L3" => (96.0, 1e3),
            _ => (96.0, 1.2e1),
        };
        plot.curve(path, color);
        plot.label([day, away], DVec2::ZERO, name, (Anchor::Center, color));
    }
    plot.finish()
}

/// A year of two ships that began in L4 and L5 of the real Earth and Moon, with the Sun.
/// The frame turns with the Moon, whose distance is always one.
pub fn a_year_with_the_sun() -> Canvas {
    const STEP: f64 = 3600.0;
    const DAYS: u32 = 330;
    let at_start = |name: &str| -> StateVector {
        let states = horizons("centuries", name);
        let state = states.iter().find(|(mjd, _)| *mjd == 61_402.0);
        state.expect("28 December 2026").1.into()
    };
    let [sun, earth, moon] = ["Sun", "Earth", "Moon"].map(mu);
    let share = moon / (earth + moon);
    let year = Orbit::from_state(at_start("Earth"), sun + earth + moon);
    let sun_at = |time: f64| Source {
        position: -year.state_at(time).position,
        mu: sun,
    };
    let mut c = Canvas::new(v(-0.6, -1.4), v(2.0, 2.8), 165.0);
    c.circle(DVec2::ZERO, 1.0, Color::Faint);
    let start = at_start("Moon");
    let [_, _, _, l4, l5] = points(start, share);
    for (ship, color, side) in [(l4, Color::Orbit, 1.0), (l5, Color::Other, -1.0)] {
        let mut pair = [start, ship];
        let path: Vec<_> = (0..DAYS * 24)
            .map(|step| {
                let time = f64::from(step) * STEP;
                let [moon_then, ship] = pair;
                // The Moon falls around the Earth and in the Sun's tide.
                let of_moon = falling(|part, position| {
                    acceleration(position, earth + moon, [sun_at(time + part)])
                });
                let next = Method::Rk8.step(moon_then, STEP, of_moon);
                let of_ship = falling(|part, position| {
                    let ends = [moon_then, next];
                    let moon = Source {
                        position: between(ends, STEP, part / STEP).position,
                        mu: moon,
                    };
                    acceleration(position, earth, [moon, sun_at(time + part)])
                });
                pair = [next, Method::Rk8.step(ship, STEP, of_ship)];
                let [moon, ship] = pair;
                let forward = turn(moon.angular_momentum().normalize() * FRAC_PI_2)
                    * moon.position;
                let scale = moon.position.length_squared();
                v(ship.position.dot(moon.position), ship.position.dot(forward)) / scale
            })
            .collect();
        c.stroke(path, color, 0.8, "");
        let point = unit(side * FRAC_PI_3);
        c.dot(point, Color::Motion);
    }
    c.disc(DVec2::ZERO, 0.05, Color::Planet);
    c.disc(v(1.0, 0.0), 0.025, Color::Ground);
    c.note(v(0.0, -0.1), "Earth", Anchor::Center, Color::Neutral);
    c.note(v(1.0, -0.09), "Moon", Anchor::Center, Color::Neutral);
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
        Axis::linear("", [0.5, planets.len() as f64 + 0.5], 100.0),
        v(580.0, 340.0),
    );
    for ((body, influence), row) in planets.iter().rev().zip((1..).map(f64::from)) {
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

pub fn lagrange() -> Canvas {
    let [earth, moon] = ["Earth", "Moon"].map(|name| find(name).expect("a body").mass);
    let share = moon / (earth + moon);
    let [at_earth, at_moon] = [v(-share, 0.0), v(1.0 - share, 0.0)];
    let mut c = Canvas::new(v(-1.45, -1.35), v(2.95, 2.7), 170.0);
    // Jacobi's constant of a body at rest in the frame that turns with the Moon.
    let jacobi = |p: DVec2| {
        let pull = (1.0 - share) / p.distance(at_earth) + share / p.distance(at_moon);
        p.length_squared() + 2.0 * pull
    };
    let line = on_the_line(share).map(|x| v(x - share, 0.0));
    let area = [v(-1.45, -1.35), v(1.5, 1.35)];
    let grid = Grid::new(jacobi, area, 240);
    let mut draw = |level: f64, color: Color| {
        for curve in grid.contour(level) {
            c.stroke(curve, color, 1.0, "");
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
        at_moon + v(0.0, -0.19),
        "Moon",
        Anchor::Center,
        Color::Neutral,
    );
    c
}
