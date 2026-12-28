//! The figures of Chapter 22, all for the scenario `Delta-glider/DG Mk4 in orbit`.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use orbiter_core::constants::DAY;
use orbiter_core::glam::DVec3;

use super::drawing::{Kind, Screen, digits, timeline};
use super::flight::{Shape, earth, glider};
use super::meeting::{Frame, GLIDER, Readout, STATION};
use crate::canvas::{Anchor, Canvas, Color, ring, steps, unit, v};
use crate::orbit::Projection;
use crate::plot::{Axis, Plot};
use crate::shapes;

/// The mass of the glider in the scenario: its main tank is 55.3 % full.
pub const MASS: f64 = glider::DRY + 0.553 * glider::MAIN_TANK;
/// The altitude to which the chapter raises the orbit.
const HIGH: f64 = 1e6;

/// The burns of the chapter.
pub struct Tour {
    /// The orbit of the scenario.
    pub start: Shape,
    /// The way from the first circle up to the second.
    pub transfer: Shape,
    /// Name, change of speed, and mass of the ship before it.
    pub burns: Vec<(&'static str, f64, f64)>,
    /// The angle to the plane of the station, in radians.
    pub tilt: f64,
}

pub fn tour() -> Tour {
    let mu = earth().mu();
    let start = GLIDER.shape();
    let (low, high) = (start.apoapsis(), earth().radius + HIGH);
    let transfer = Shape::between(low, high);
    let circle = |r: f64| (mu / r).sqrt();
    let tilt = GLIDER.normal().dot(STATION.normal()).acos();
    let changes = [
        ("circle", circle(low) - start.speed(mu, low)),
        ("up", transfer.speed(mu, low) - circle(low)),
        ("stay up", circle(high) - transfer.speed(mu, high)),
        ("plane", circle(high) * tilt),
    ];
    let mut mass = MASS;
    let burns = changes
        .into_iter()
        .map(|(name, change)| {
            let before = mass;
            mass -= glider::fuel(mass, change);
            (name, change, before)
        })
        .collect();
    Tour {
        start,
        transfer,
        burns,
        tilt,
    }
}

/// The six directions of a burn, and what each does.
pub fn directions() -> Canvas {
    let mut c = Canvas::points(560.0, 266.0);
    let panels = [
        ("prograde", "the other side rises", 95.0, 1.10, false),
        ("retrograde", "the other side falls", 280.0, 0.93, false),
        ("normal, antinormal", "the plane turns", 465.0, 1.0, true),
    ];
    for (title, effect, x, change, tilted) in panels {
        let center = v(x, 122.0);
        shapes::heading(&mut c, v(x, 252.0), title);
        c.note(v(x, 236.0), effect, Anchor::Center, Color::Neutral);
        c.disc(center, 34.0, Color::Planet);
        if tilted {
            // Two circles from the side, turned around the line of sight.
            for (angle, color) in [(0.0, Color::Frame), (0.42, Color::Orbit)] {
                let (across, up) = (unit(angle) * 66.0, unit(angle + FRAC_PI_2) * 13.0);
                let loop_ = steps(0.0, TAU, 90)
                    .map(|t| center + across * t.cos() + up * t.sin());
                c.curve(loop_, color);
            }
            let at = center - v(0.0, 13.6);
            shapes::ship(&mut c, at, 0.0, 22.0, Color::Motion);
            c.arrow(at + v(0.0, 6.0), at + v(0.0, 42.0), Color::Motion);
            c.note(
                v(x, 30.0),
                "the keys ; and ' turn the ship",
                Anchor::Center,
                Color::Neutral,
            );
            c.note(
                v(x, 16.0),
                "across the orbit",
                Anchor::Center,
                Color::Neutral,
            );
            continue;
        }
        c.circle(center, 54.0, Color::Frame);
        // From the lowest point of the figure, flying to the right.
        let burn = 1.0f64;
        let speed = burn * change;
        let a = 54.0 / (2.0 - speed * speed);
        let e = (54.0 / a - 1.0).abs();
        let up = change > 1.0;
        let shape = Shape { a, e };
        let path = steps(0.0, TAU, 120).map(|t| {
            let start = if up { 0.0 } else { PI };
            center + unit(-FRAC_PI_2 + t) * shape.radius(start + t)
        });
        c.curve(path, Color::Orbit);
        let at = center - v(0.0, 54.0);
        let heading = if up { 0.0 } else { PI };
        shapes::ship(&mut c, at, heading, 22.0, Color::Motion);
        let push = v(if up { 14.0 } else { -14.0 }, 0.0);
        c.arrow(at + push, at + push * 3.4, Color::Motion);
        c.note(v(x, 44.0), "burn here", Anchor::Center, Color::Motion);
        let key = if up {
            "the key [ points the nose along"
        } else {
            "the key ] points the nose against"
        };
        c.note(v(x, 30.0), key, Anchor::Center, Color::Neutral);
        c.note(
            v(x, 16.0),
            "the direction of flight",
            Anchor::Center,
            Color::Neutral,
        );
    }
    c
}

/// The orbits of the tour, with the altitudes three times too large.
pub fn ladder() -> Canvas {
    let mut c = Canvas::new(v(-10.6, -9.6), v(21.2, 19.2), 26.0);
    let tour = tour();
    let ground = earth().radius;
    let show =
        |angle: f64, r: f64| unit(angle) * (ground + (r - ground) * 3.0) / 1e6 * 0.93;
    shapes::planet(&mut c, v(0.0, 0.0), ground / 1e6 * 0.93, 0.6);
    let low = tour.start.apoapsis();
    let high = ground + HIGH;
    c.stroke(
        steps(0.0, TAU, 160).map(|t| show(t, tour.start.radius(t))),
        Color::Neutral,
        1.2,
        "5 4",
    );
    c.curve(steps(0.0, TAU, 160).map(|t| show(t, low)), Color::Frame);
    c.curve(steps(0.0, TAU, 160).map(|t| show(t, high)), Color::Orbit);
    // The transfer begins opposite to the lowest point of the first orbit.
    c.curve(
        steps(0.0, PI, 90).map(|t| show(PI + t, tour.transfer.radius(t))),
        Color::Motion,
    );
    let burns = &tour.burns;
    let speed = |i: usize| format!("{:.0} m/s", burns[i].1);
    let at = show(PI, low);
    c.dot(at, Color::Motion);
    c.label(
        at + v(2.0, 0.75),
        "burn 1: circle",
        Anchor::Left,
        Color::Paper,
    );
    c.note(at + v(2.0, 0.2), &speed(0), Anchor::Left, Color::Paper);
    c.label(at + v(2.0, -0.5), "burn 2: up", Anchor::Left, Color::Paper);
    c.note(at + v(2.0, -1.05), &speed(1), Anchor::Left, Color::Paper);
    let at = show(TAU, high);
    c.dot(at, Color::Motion);
    c.label(
        at + v(-3.2, 0.3),
        "burn 3: stay up",
        Anchor::Right,
        Color::Paper,
    );
    c.note(at + v(-3.2, -0.3), &speed(2), Anchor::Right, Color::Paper);
    for (angle, r, text, color, shift) in [
        (1.95, high, "1,000 km", Color::Orbit, v(0.0, 0.5)),
        (1.95, low, "562 km", Color::Frame, v(-0.1, 0.45)),
    ] {
        c.note(show(angle, r) + shift, text, Anchor::Center, color);
    }
    c.note(
        v(0.0, 3.2),
        "dashed: the orbit of the scenario,",
        Anchor::Center,
        Color::Paper,
    );
    c.note(
        v(0.0, 2.6),
        "162 km at the lowest point",
        Anchor::Center,
        Color::Paper,
    );
    c.note(
        v(0.0, -4.0),
        "red: the way up, 50 minutes",
        Anchor::Center,
        Color::Paper,
    );
    c
}

/// The Orbit MFD ten seconds before the first burn.
pub fn before_the_burn() -> Canvas {
    let (mut c, screen) = Screen::alone(
        Anchor::Left,
        "Orbit: Earth",
        [
            &["REF", "AR", "TGT", "NT", "MOD", "FRM"],
            &["PRJ", "DST", "HUD"],
        ],
    );
    let wait = Readout::new(&GLIDER, Frame::Ecliptic).times()[1] - 10.0;
    let ship = GLIDER.at(GLIDER.date + wait / DAY);
    let readout = Readout::new(&ship, Frame::Ecliptic);
    screen.text(&mut c, [24.5, 0.0], "Frm ECL Prj SHP", Color::Amber);
    let scale = 106.0 / readout.shape.apoapsis();
    c.stroke(
        ring(screen.middle(v(0.0, 0.0)), scale * earth().radius),
        Color::Ground,
        1.0,
        "",
    );
    let turn = readout.argument - readout.anomaly;
    screen.orbit(
        &mut c,
        readout.shape,
        [turn, readout.anomaly],
        scale,
        Color::Phosphor,
    );
    screen.text(&mut c, [0.0, 1.0], "--OSC.EL.--", Color::Phosphor);
    screen.lines(&mut c, [0.0, 2.0], &readout.lines(true), Color::Phosphor);
    screen.text(&mut c, [17.0, 18.5], "G 1.00", Color::Phosphor);
    let mut remark = |line: f64, y: f64, lines: &[&str]| {
        screen.remark(&mut c, [-0.3, line], y, lines);
    };
    remark(
        4.0,
        244.0,
        &["the burn lifts this one", "until it equals ApA"],
    );
    remark(7.0, 196.0, &["watch this fall", "towards 0"]);
    remark(10.0, 148.0, &["10 seconds to the", "highest point"]);
    remark(16.0, 100.0, &["180° is the highest", "point of the orbit"]);
    c
}

/// The planes of the ship and the station, and the two places where they cross.
pub fn planes() -> Canvas {
    let mut c = Canvas::new(v(-1.62, -1.12), v(3.24, 2.24), 172.0);
    let tilt = tour().tilt;
    // The nodes are on the x axis.
    let view = Projection {
        azimuth: -1.05,
        elevation: 0.42,
    };
    let circle = |tilt: f64, r: f64| {
        steps(0.0, TAU, 160).map(move |t| {
            let (sin, cos) = t.sin_cos();
            DVec3::new(cos, sin * tilt.cos(), sin * tilt.sin()) * r
        })
    };
    for (angle, color) in [(0.0, Color::Orbit), (tilt, Color::Frame)] {
        c.area(circle(angle, 1.35).map(|p| view.place(p)), color);
    }
    c.disc(v(0.0, 0.0), 0.72, Color::Planet);
    for (angle, color) in [(0.0, Color::Orbit), (tilt, Color::Frame)] {
        let front: Vec<_> = circle(angle, 1.35)
            .filter(|p| view.depth(*p) > 0.0 || view.place(*p).length() > 0.72)
            .map(|p| view.place(p))
            .collect();
        for piece in front.chunk_by(|a, b| a.distance(*b) < 0.2) {
            c.curve(piece.iter().copied(), color);
        }
    }
    let [near, far] = [1.35, -1.35].map(|x| view.place(DVec3::X * x));
    c.dashed(near, far, Color::Neutral);
    c.dot(near, Color::Motion);
    c.dot(far, Color::Motion);
    c.label(near + v(0.06, -0.12), "node", Anchor::Left, Color::Motion);
    c.label(far + v(-0.02, 0.14), "node", Anchor::Center, Color::Motion);
    c.arrow(near, near + v(0.0, 0.42), Color::Motion);
    c.note(
        near + v(-0.05, 0.34),
        "burn across",
        Anchor::Right,
        Color::Motion,
    );
    let rise = [0.0, tilt]
        .map(|angle| view.place(DVec3::new(0.0, angle.cos(), angle.sin()) * 1.35));
    c.arrow(rise[0], rise[1], Color::Neutral);
    c.label(
        rise[1] + v(0.0, 0.1),
        &format!("RInc {:.1}°", tilt.to_degrees()),
        Anchor::Center,
        Color::Neutral,
    );
    c.label(v(-1.55, -0.98), "your orbit", Anchor::Left, Color::Orbit);
    c.label(
        v(-1.55, -0.85),
        "the station's orbit",
        Anchor::Left,
        Color::Frame,
    );
    c
}

/// What a plane change costs at two altitudes, and how much two ships could pay.
pub fn price() -> Canvas {
    let mut p = Plot::sized(
        Axis::linear("change of the plane (degrees)", [0.0, 60.0], 10.0),
        Axis::linear("change of speed (km/s)", [0.0, 8.0], 1.0),
        v(560.0, 320.0),
    );
    let cost = |altitude: f64| {
        let speed = earth().circular_speed(altitude) / 1e3;
        move |angle: f64| speed * angle.to_radians()
    };
    p.function(cost(364e3), Color::Orbit);
    p.function(cost(HIGH), Color::Frame);
    let tour = tour();
    let (angle, change) = (tour.tilt.to_degrees(), tour.burns[3].1 / 1e3);
    p.dashed([(angle, 0.0), (angle, change)], Color::Motion);
    p.dashed([(0.0, change), (angle, change)], Color::Motion);
    p.dot(angle, change, Color::Motion);
    p.label(
        [angle, change],
        v(8.0, -10.0),
        &format!("this chapter: {angle:.1}°, {change:.1} km/s"),
        (Anchor::Left, Color::Motion),
    );
    p.label(
        [48.0, 6.4],
        v(-8.0, 8.0),
        "364 km high",
        (Anchor::Right, Color::Orbit),
    );
    p.label(
        [48.0, 6.1],
        v(8.0, -10.0),
        "1,000 km high",
        (Anchor::Left, Color::Frame),
    );
    // The empty shuttle with full tanks in its tail.
    let shuttle = 316.0 * 9.80665 * ((77_564.3 + 13_446.85) / 77_564.3f64).ln() / 1e3;
    p.dashed([(0.0, shuttle), (60.0, shuttle)], Color::Neutral);
    p.label(
        [60.0, shuttle],
        v(-6.0, 9.0),
        "all that the Space Shuttle can do in orbit",
        (Anchor::Right, Color::Neutral),
    );
    p.finish()
}

/// Align Planes, two hundred seconds before the ascending node.
pub fn align() -> Canvas {
    const LEFT: f64 = 200.0;
    let (mut c, screen) = Screen::alone(
        Anchor::Right,
        "Align Planes: ISS",
        [&["REF", "AR", "TGT", "ELS", "MOD"], &[]],
    );
    let tour = tour();
    let period = earth().circular_period(HIGH);
    let (change, mass) = (tour.burns[3].1, tour.burns[3].2);
    let burn = change / (glider::THRUST / mass);
    let angle = LEFT / period * 360.0;
    let ship = Readout::new(&GLIDER, Frame::Ecliptic);
    let station = Readout::new(&STATION, Frame::Ecliptic);
    let green = Color::Phosphor;
    let plane = |r: &Readout| {
        [
            format!("Inc {:6.2}°", r.inclination.to_degrees()),
            format!("LAN {:6.2}°", r.node.to_degrees()),
        ]
    };
    screen.text(
        &mut c,
        [0.0, 1.3],
        "Current     Target      Relative",
        green,
    );
    screen.lines(&mut c, [0.0, 2.5], &plane(&ship), green);
    screen.lines(&mut c, [12.0, 2.5], &plane(&station), green);
    let relative = [
        format!("RInc {:5.2}°", tour.tilt.to_degrees()),
        "R +0.000°/s".to_owned(),
    ];
    screen.lines(&mut c, [24.0, 2.5], &relative, green);
    screen.lines(
        &mut c,
        [0.0, 5.5],
        &[
            "Node encounter".to_owned(),
            "   dA[°] TtN[s]".to_owned(),
            format!("AN{angle:6.1}{}", digits(LEFT, 3)),
            format!("DN{:6.1}{}", angle + 180.0, digits(LEFT + period / 2.0, 3)),
        ],
        green,
    );
    // The sight: the ship in the middle, the line of the nodes, the target's plane.
    let center = screen.middle(v(72.0, 8.0));
    c.stroke(ring(center, 42.0), green, 1.2, "");
    let node = unit(angle.to_radians());
    c.stroke(
        [center - node * 42.0, center + node * 42.0],
        Color::Amber,
        1.2,
        "3 3",
    );
    c.stroke([center, center + v(42.0, 0.0)], green, 1.2, "");
    c.disc(center + v(42.0, 0.0), 3.0, green);
    screen.text(&mut c, [37.0, 7.0], "AN", Color::Amber);
    screen.lines(
        &mut c,
        [0.0, 13.0],
        &[
            format!("Thrust [{}N]", digits(glider::THRUST, 4).trim()),
            "    Dir   dV[m/s]  BT[s]   TtB[s]".to_owned(),
            format!(
                "AN  NML- {}   {}    {}",
                digits(change, 4),
                digits(burn, 3),
                digits(LEFT - burn / 2.0, 3)
            ),
            format!(
                "DN  NML+ {}   {}    {}",
                digits(change, 4),
                digits(burn, 3),
                digits(LEFT + (period - burn) / 2.0, 3)
            ),
        ],
        green,
    );
    let mut remark = |at: [f64; 2], y: f64, lines: &[&str]| {
        screen.remark(&mut c, at, y, lines);
    };
    remark(
        [35.6, 2.5],
        262.0,
        &["the angle between the", "planes: bring it to 0"],
    );
    remark([15.3, 7.5], 200.0, &["the node ahead: 200 s", "to go"]);
    remark(
        [17.8, 15.0],
        138.0,
        &["the direction, the change", "of speed, the length"],
    );
    remark(
        [33.2, 15.0],
        76.0,
        &["start in 108 s: half the burn", "before the node"],
    );
    c
}

pub fn events() -> Canvas {
    let burns = tour().burns;
    let burn = |i: usize| {
        let (_, change, mass) = burns[i];
        format!("{change:.0} m/s, {:.0} s", glider::burn(mass, change))
    };
    let [one, two, three, four] = [0, 1, 2, 3].map(burn);
    timeline(&[
        ("0:00", &["prograde,", "warp to ApT 60"], Kind::Coast),
        ("42:09", &["circle:", &one], Kind::Burn),
        ("47:00", &["up:", &two], Kind::Burn),
        ("1 h 37 min", &["stay up:", &three], Kind::Burn),
        ("1 h 45 min", &["turn the plane:", &four], Kind::Burn),
    ])
}
