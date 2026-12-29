//! Chapter 19: the Transfer MFD, set up for a flight to the Moon.

use std::f64::consts::{PI, TAU};

use orbiter_core::bodies;
use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::elements::Orbit;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::mfd::transfer;
use orbiter_core::sketch::Sketch;

use super::flight::{DATE, Elements, Plane, State, earth};
use super::glass::{self, DIM, GREY, cell};
use crate::canvas::{Anchor, Canvas, Color, steps, v};
use crate::instruments::SCREEN;
use crate::shapes::{heading, planet};

/// The Moon's place some seconds after the date of the flight: the largest terms of the
/// series in Jean Meeus, "Astronomical Algorithms", chapter 47.
fn moon_at(seconds: f64) -> DVec3 {
    let centuries = (DATE - MJD_J2000 + seconds / DAY) / 36_525.0;
    let angle = |start: f64, rate: f64| (start + rate * centuries).to_radians();
    let mean = angle(218.316_447_7, 481_267.881_234);
    let d = angle(297.850_192_1, 445_267.111_403);
    let sun = angle(357.529_109_2, 35_999.050_291);
    let m = angle(134.963_396_4, 477_198.867_506);
    let f = angle(93.272_095_0, 483_202.017_523);
    let sines = |terms: &[(f64, f64)]| -> f64 {
        terms.iter().map(|(size, angle)| size * angle.sin()).sum()
    };
    let longitude = mean
        + sines(&[
            (6.288_774, m),
            (1.274_027, 2.0 * d - m),
            (0.658_314, 2.0 * d),
            (0.213_618, 2.0 * m),
            (-0.185_116, sun),
            (-0.114_332, 2.0 * f),
            (0.058_793, 2.0 * d - 2.0 * m),
            (0.057_066, 2.0 * d - sun - m),
            (0.053_322, 2.0 * d + m),
            (0.045_758, 2.0 * d - sun),
        ])
        .to_radians();
    let latitude = sines(&[
        (5.128_122, f),
        (0.280_602, m + f),
        (0.277_693, m - f),
        (0.173_237, 2.0 * d - f),
        (0.055_413, 2.0 * d - m + f),
        (0.046_271, 2.0 * d - m - f),
    ])
    .to_radians();
    let quarter = PI / 2.0;
    let distance = 385_000_560.0
        + sines(&[
            (-20_905_355.0, m + quarter),
            (-3_699_111.0, 2.0 * d - m + quarter),
            (-2_955_968.0, 2.0 * d + quarter),
            (-569_925.0, 2.0 * m + quarter),
            (246_158.0, 2.0 * d - 2.0 * m + quarter),
            (-204_586.0, 2.0 * d - sun + quarter),
            (-170_733.0, 2.0 * d + m + quarter),
            (-152_138.0, 2.0 * d - sun - m + quarter),
        ]);
    let (sin, cos) = latitude.sin_cos();
    DVec3::new(cos * longitude.cos(), cos * longitude.sin(), sin) * distance
}

fn moon() -> Elements {
    let mu = earth().mu() + bodies::find("Moon").expect("the catalogue has it").mu();
    let state = State {
        position: moon_at(0.0),
        velocity: (moon_at(60.0) - moon_at(-60.0)) / 120.0,
    };
    Elements::around(mu, state)
}

/// Everything that the instrument computes for a ship, a target and a planned burn.
struct Plan {
    ship: Elements,
    target: Elements,
    /// True longitude of the burn, and its strength.
    eject: f64,
    dv: f64,
    transfer: Elements,
    /// Seconds from now to the burn and to the target's orbit.
    to_eject: f64,
    to_target: f64,
    /// True anomaly of the transfer orbit where it meets the target's orbit.
    meeting: f64,
}

impl Plan {
    fn new(ship: Elements, target: Elements, eject: f64, dv: f64) -> Self {
        let burn = eject - ship.longitude_of_periapsis();
        let before = Elements {
            true_anomaly: burn.rem_euclid(TAU),
            ..ship
        }
        .state();
        let after = State {
            velocity: before.velocity * (1.0 + dv / before.velocity.length()),
            ..before
        };
        let transfer = Elements::around(ship.mu, after);
        let meeting = meeting(&transfer, &target).expect("the orbits meet");
        let to_eject = ship.time_to(burn);
        Self {
            to_target: to_eject + transfer.time_to(meeting),
            ship,
            target,
            eject,
            dv,
            transfer,
            to_eject,
            meeting,
        }
    }

    /// The target's true longitude when the ship gets to its orbit.
    fn target_then(&self) -> f64 {
        self.target.later(self.to_target).true_longitude()
    }

    /// What the instrument shows of it.
    fn sketch(&self) -> Sketch {
        let orbit =
            |orbit: &Elements| Orbit::from_state(orbit.state().into(), orbit.mu);
        transfer::draw(&transfer::Facts {
            reference: "Earth",
            source: None,
            own: orbit(&self.ship),
            target: Some(("Moon", orbit(&self.target))),
            burn: Some(transfer::Burn {
                longitude: self.eject,
                change: self.dv,
            }),
            path: None,
        })
    }

    fn meeting_longitude(&self) -> f64 {
        (self.transfer.longitude_of_periapsis() + self.meeting).rem_euclid(TAU)
    }

    /// The same burn at the place from which the ship meets the target.
    fn tuned(self) -> Self {
        (0..20).fold(self, |plan, _| {
            let ahead = plan.target_then() - plan.meeting_longitude();
            let eject = (plan.eject + ahead).rem_euclid(TAU);
            Self::new(plan.ship, plan.target, eject, plan.dv)
        })
    }
}

/// Where an orbit crosses another one on the way out, as if both were in one plane.
fn meeting(own: &Elements, other: &Elements) -> Option<f64> {
    let turned = other.longitude_of_periapsis() - own.longitude_of_periapsis();
    let short = |orbit: &Elements| orbit.a * (1.0 - orbit.e * orbit.e);
    let gap = |anomaly: f64| {
        (1.0 + other.e * (anomaly - turned).cos()) / short(other)
            - (1.0 + own.e * anomaly.cos()) / short(own)
    };
    steps(0.0, PI, 720)
        .zip(steps(0.0, PI, 720).skip(1))
        .find(|(from, to)| gap(*from) < 0.0 && gap(*to) >= 0.0)
        .map(|(from, to)| {
            let (low, high) = (0..40).fold((from, to), |(low, high), _| {
                let middle = (low + high) / 2.0;
                if gap(middle) < 0.0 {
                    (middle, high)
                } else {
                    (low, middle)
                }
            });
            (low + high) / 2.0
        })
}

/// A ship in a low circular orbit, almost in the Moon's plane, and a burn that gets it
/// just beyond the Moon's distance.
fn plan() -> Plan {
    let target = moon();
    let tilt = 0.35_f64.to_radians();
    let ship = Elements {
        mu: earth().mu(),
        a: earth().radius + 300e3,
        e: 0.0004,
        inclination: target.inclination + tilt,
        node: target.node,
        periapsis: 1.2,
        true_anomaly: 5.0,
    };
    Plan::new(ship, target, 0.0, 3_120.0).tuned()
}

/// The same plan for a burn from a circle at an altitude, some seconds before the burn.
pub fn before_burn(altitude: f64, dv: f64, seconds: f64) -> Sketch {
    let target = moon();
    let ship = Elements {
        mu: earth().mu(),
        a: earth().radius + altitude,
        e: 0.0004,
        inclination: target.inclination + 0.42_f64.to_radians(),
        node: target.node,
        periapsis: 0.0,
        true_anomaly: 0.0,
    };
    let angle = seconds / earth().circular_period(altitude) * TAU;
    let plan = (0..20).fold(Plan::new(ship, target, 0.0, dv), |plan, _| {
        let true_anomaly = plan.eject - ship.longitude_of_periapsis() - angle;
        let ship = Elements {
            true_anomaly: true_anomaly.rem_euclid(TAU),
            ..ship
        };
        Plan::new(ship, target, plan.eject, dv).tuned()
    });
    plan.sketch()
}

pub const BUTTONS: [&str; 12] = [
    "REF", "SRC", "TGT", "NT", "HTO", "NUM", "UPD", "STP", "EJ-", "EJ+", "DV-", "DV+",
];

pub fn screen() -> Canvas {
    let plan = plan();
    glass::live(&BUTTONS, &plan.sketch(), |g| {
        let plane = Plane::of(&plan.ship);
        // Beside the line from the middle toward a point.
        let along = |point: DVec3, share: f64, aside: f64| {
            let line = plane.place(point).normalize() * v(1.0, -1.0);
            let rim = SCREEN * 4.0 / 9.0;
            DVec2::splat(SCREEN / 2.0) + line * rim * share + line.perp() * aside
        };
        for (mark, at) in [
            (1, cell(23.6, 0.0)),
            (2, cell(12.6, 2.0)),
            (3, cell(12.6, 5.5)),
            (4, cell(12.6, 7.0)),
            (5, cell(12.6, 8.5)),
            (6, cell(12.6, 10.0)),
            (7, cell(22.8, 2.5)),
            (8, cell(13.6, 19.8)),
            (9, along(plan.ship.position(), 0.6, 9.0)),
            (10, along(plan.transfer.position(), 0.6, -9.0)),
            (11, along(plan.target.position(), 0.6, 9.0)),
            (
                12,
                along(plan.transfer.position_at(plan.meeting), 0.72, 9.0),
            ),
        ] {
            g.mark(mark, at);
        }
    })
}

/// The same plan in space, with names.
pub fn in_space() -> Canvas {
    let plan = plan();
    let mut c = Canvas::points(440.0, 330.0);
    let center = v(214.0, 165.0);
    let plane = Plane::of(&plan.ship);
    let scale = 138.0 / plan.target.highest();
    let place = |point: DVec3| center + plane.place(point) * scale;
    let around = |orbit: &Elements, from: f64, to: f64| {
        steps(from, to, 160)
            .map(|a| place(orbit.position_at(a)))
            .collect::<Vec<_>>()
    };
    c.stroke(around(&plan.target, 0.0, TAU), Color::Sun, 1.4, "");
    c.stroke(
        around(&plan.transfer, plan.meeting, TAU),
        Color::Orbit,
        1.0,
        "4 3",
    );
    c.stroke(
        around(&plan.transfer, 0.0, plan.meeting),
        Color::Orbit,
        2.0,
        "",
    );
    planet(&mut c, center, 7.0, 0.7);
    let [now, then] = [0.0, plan.to_target].map(|t| plan.target.later(t));
    for (moon, name) in [(now, "the Moon now"), (then, "the Moon at arrival")] {
        let at = place(moon.position());
        c.disc(at, 5.5, Color::Ground);
        let out = (at - center).normalize();
        let anchor = if out.x < 0.0 {
            Anchor::Right
        } else {
            Anchor::Left
        };
        c.note(at + out * 13.0, name, anchor, Color::Neutral);
        c.stroke([center, at], Color::Sun, 0.9, "4 3");
    }
    let burn = plane.place(plan.transfer.position()).normalize();
    c.arrow(
        center + burn * 9.0,
        center + burn * 9.0 + burn.perp() * 34.0,
        Color::Motion,
    );
    c.note(
        center + burn * 17.0,
        "burn here",
        if burn.x < 0.0 {
            Anchor::Right
        } else {
            Anchor::Left
        },
        Color::Motion,
    );
    let half = place(plan.transfer.position_at(TAU - 2.6));
    c.note(
        half + v(9.0, 0.0),
        "transfer orbit",
        Anchor::Left,
        Color::Orbit,
    );
    c
}

/// The grey line and the dashed yellow line for three places of the burn.
pub fn tuning() -> Canvas {
    let mut c = Canvas::points(440.0, 212.0);
    let tuned = plan();
    let plane = Plane::of(&tuned.ship);
    let cases = [(-22.0, "too early"), (0.0, "right"), (22.0, "too late")];
    for ((shift, name), column) in cases.into_iter().zip((0..).map(f64::from)) {
        let eject = tuned.eject + f64::to_radians(shift);
        let plan = Plan::new(tuned.ship, tuned.target, eject, tuned.dv);
        let center = v(74.0 + 146.0 * column, 118.0);
        let scale = 56.0 / plan.target.highest();
        let place = |point: DVec3| center + plane.place(point) * scale;
        c.disc(center, 66.0, Color::Glass);
        for (orbit, color, dashes) in
            [(&plan.target, Color::Sun, ""), (&plan.transfer, DIM, "4 3")]
        {
            let curve = steps(0.0, TAU, 128).map(|a| place(orbit.position_at(a)));
            c.stroke(curve, color, 1.0, dashes);
        }
        let mut rim = |point: DVec3, color: Color, dashes: &str| {
            let end = center + plane.place(point).normalize() * 56.0;
            c.stroke([center, end], color, 1.3, dashes);
        };
        rim(plan.transfer.position_at(plan.meeting), GREY, "");
        let then = plan.target.later(plan.to_target).position();
        rim(then, Color::Sun, "4 3");
        heading(&mut c, v(center.x, 200.0), name);
        let lines = match name {
            "too early" => ["the Moon is still ahead:", "EJ+ until they coincide"],
            "right" => ["the lines coincide:", "the Moon will be there"],
            _ => ["the Moon has passed:", "EJ− until they coincide"],
        };
        for (line, y) in lines.into_iter().zip([36.0, 22.0]) {
            c.note(v(center.x, y), line, Anchor::Center, Color::Neutral);
        }
    }
    c
}

/// How many degrees behind the right place the ship burns in `numerical`.
const LATE: f64 = 4.0;

/// The real path past the Moon, step by step, and the ellipse of the plan.
pub fn numerical() -> Canvas {
    // Not in the middle of the Moon, but in front of it.
    let tuned = plan();
    let eject = tuned.eject + LATE.to_radians();
    let plan = Plan::new(tuned.ship, tuned.target, eject, tuned.dv);
    let lunar = bodies::find("Moon").expect("the catalogue has it").mu();
    let moon = |t: f64| plan.target.later(plan.to_eject + t).position();
    let pull = |point: DVec3, t: f64| {
        let home = moon(t);
        let toward = home - point;
        -point * plan.ship.mu / point.length().powi(3)
            + (toward / toward.length().powi(3) - home / home.length().powi(3)) * lunar
    };
    // Turned so that the Moon is on the right when the ship passes it.
    let plane = Plane::of(&plan.ship);
    let flight = plan.to_target - plan.to_eject;
    let far = plane.place(moon(flight)).normalize();
    let origin = v(40.0, 118.0);
    let scale = 312.0 / plan.target.highest();
    let place = |point: DVec3| {
        let p = plane.place(point);
        origin + v(p.dot(far), p.dot(far.perp())) * scale
    };
    let inside = |p: &DVec2| p.x > 4.0 && p.x < 436.0 && p.y > 4.0 && p.y < 226.0;

    let State {
        position: mut at,
        velocity: mut speed,
    } = plan.transfer.state();
    let mut t = 0.0;
    let mut path = vec![place(at)];
    let mut nearest = (f64::INFINITY, 0.0);
    while t < flight * 1.5 {
        let near = at.distance(moon(t));
        if near < nearest.0 {
            nearest = (near, t);
        }
        let paces = [
            (at.length().powi(3) / plan.ship.mu).sqrt(),
            (near.powi(3) / lunar).sqrt(),
        ];
        let step = 0.01 * paces[0].min(paces[1]);
        // The method of the midpoint is good enough for a drawing.
        let half = speed + pull(at, t) * step / 2.0;
        speed += pull(at + speed * step / 2.0, t + step / 2.0) * step;
        at += half * step;
        t += step;
        let point = place(at);
        if path.last().is_none_or(|last| last.distance(point) > 1.0) {
            path.push(point);
        }
    }

    let mut c = Canvas::points(440.0, 230.0);
    let then = plan.target.later(plan.to_eject + nearest.1);
    let orbit = steps(-0.5, 0.5, 96)
        .map(|a| place(then.position_at(then.true_anomaly + a)))
        .filter(inside);
    c.stroke(orbit.collect::<Vec<_>>(), Color::Sun, 1.2, "");
    let ellipse = steps(0.0, TAU, 720).map(|a| place(plan.transfer.position_at(a)));
    c.stroke(ellipse, Color::Orbit, 1.1, "4 3");
    c.stroke(path.into_iter().filter(inside), Color::Motion, 1.8, "");
    planet(&mut c, origin, 5.5, 0.7);
    let place_then = place(then.position());
    let closest = format!("{:.0},000 km away", nearest.0 / 1e6);
    c.disc(place_then, 4.0, Color::Ground);
    for (at, text, anchor, color) in [
        (
            origin + v(0.0, 17.0),
            "the Earth",
            Anchor::Center,
            Color::Neutral,
        ),
        (
            place_then + v(9.0, 6.0),
            "the Moon",
            Anchor::Left,
            Color::Neutral,
        ),
        (
            v(150.0, 206.0),
            "HTO: the Earth alone",
            Anchor::Center,
            Color::Orbit,
        ),
        (
            place_then + v(9.0, -9.0),
            closest.as_str(),
            Anchor::Left,
            Color::Motion,
        ),
        (
            v(200.0, 40.0),
            "Num orbit: with the Moon",
            Anchor::Center,
            Color::Motion,
        ),
    ] {
        c.note(at, text, anchor, color);
    }
    c
}
