//! What the pilot looks at: the head-up display and the displays (Chapters 9 to 14).

use std::f64::consts::PI;

use orbiter_core::bodies::find;
use orbiter_core::camera::View;
use orbiter_core::canvas::Canvas as Pixels;
use orbiter_core::docking::{Approach, Site};
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::frames;
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::hud;
use orbiter_core::mfd;
use orbiter_core::mfd::orbit::{Facts, Frame, Settings, Share, Show};
use orbiter_core::mfd::{align, docking, sync};
use orbiter_core::radio::Channel;
use orbiter_core::rendezvous::Phasing;
use orbiter_core::rigid::Turning;
use orbiter_core::sketch::{Ink, Sketch};
use orbiter_core::vessel::Port;

use super::model::turned;
use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, v};
use crate::instruments::{SCREEN, WINDOW, display, glass, show, show_glass};
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, ship_side};

pub fn pinhole() -> Canvas {
    let mut c = Canvas::new(v(-0.7, -1.4), v(9.6, 4.6), 46.0);
    let eye = DVec2::ZERO;
    let glass = 3.0;
    let object = v(8.0, 2.4);
    c.line(v(glass, -1.0), v(glass, 2.0), Color::Neutral);
    c.arrow(eye, v(8.6, 0.0), Color::Frame);
    c.dashed(eye, object, Color::Motion);
    let mark = object * (glass / object.x);
    c.dot(mark, Color::Motion);
    c.line(v(glass, 0.0), mark, Color::Motion);
    ship_side(&mut c, object, 0.3, 36.0, Color::Orbit);
    c.dashed(v(object.x, 0.0), object, Color::Neutral);
    c.dot(eye, Color::Neutral);
    c.note(v(0.0, -0.3), "eye", Anchor::Center, Color::Neutral);
    c.note(v(glass, 2.25), "glass", Anchor::Center, Color::Neutral);
    c.label(v(8.55, -0.35), "𝑧", Anchor::Center, Color::Frame);
    c.dimension(v(0.0, -0.75), v(glass, -0.75), "𝑓", Color::Neutral);
    c.label(
        v(5.2, -0.4),
        "component 𝑑_{z}",
        Anchor::Center,
        Color::Neutral,
    );
    c.label(
        v(object.x + 0.12, 1.2),
        "𝑑_{y}",
        Anchor::Left,
        Color::Neutral,
    );
    c.label(
        v(glass + 0.15, 0.36),
        "𝑦 = 𝑓 𝑑_{y}/𝑑_{z}",
        Anchor::Left,
        Color::Motion,
    );
    c
}

/// The marks of the simulator's own display.
pub fn orbit_hud() -> Canvas {
    let mut c = Canvas::points(WINDOW.x, WINDOW.y).with_background(Color::Glass);
    let earth = find("Earth").expect("a body");
    // The scene: prograde is z, away from the planet is x, and the normal is y.
    let motion = StateVector {
        position: DVec3::X * (earth.radius + 400e3),
        velocity: DVec3::Z * earth.circular_speed(400e3),
    };
    let [right, up, bank] = [7.0, 6.0, 9.0].map(f64::to_radians);
    let attitude =
        turned(DVec3::Y, -right) * turned(DVec3::X, up) * turned(DVec3::Z, bank);
    let glass = glass(View {
        position: motion.position,
        attitude,
    });
    show_glass(&mut c, &hud::orbit(&glass, motion, earth.name));
    c
}

/// The marks on the way to a port, from 245 meters in front of it, to the right of the path
/// and too low. The ship drifts away from it.
pub fn docking_hud() -> Canvas {
    let mut c = Canvas::points(WINDOW.x, WINDOW.y).with_background(Color::Glass);
    let nose = turned(DVec3::Y, f64::to_radians(-4.0));
    let glass = glass(View {
        position: DVec3::ZERO,
        attitude: nose,
    });
    let port = frames::Frame {
        origin: DVec3::new(-14.0, 8.0, 245.0),
        rotation: turned(DVec3::Y, PI),
    };
    let target = hud::Target {
        name: "ISS",
        signal: "IDS D-01 ISS",
        // The port is at the front of the station.
        way: port.origin + DVec3::new(0.0, 5.8, 15.7),
        velocity: DVec3::new(0.5, -0.2, 2.0),
        port: Some(port),
    };
    let receiver = Channel::new(588).map(|channel| (1, channel));
    let sketch = hud::docking(&glass, receiver, Some(target));
    show_glass(&mut c, &sketch);
    c
}

pub fn pixels() -> Canvas {
    const SIZE: [u32; 2] = [20, 10];
    let mut c = Canvas::new(v(-0.5, -1.2), v(43.0, 12.6), 10.4);
    // Down on the screen of the simulator is up here.
    let ends = [v(1.0, 8.6), v(19.0, 1.94)];
    let mut line = Sketch::new(Ink([255; 3]));
    line.line(ends);
    let mut smooth = Pixels::new(SIZE);
    smooth.draw(&line, 1.0);
    let slope = (ends[1].y - ends[0].y) / (ends[1].x - ends[0].x);
    for (shift, title) in [(0.0, "one pixel in each column"), (22.0, "by covered area")]
    {
        for (x, y) in (0..20).flat_map(|x| (0..10).map(move |y| (x, y))) {
            let is_smooth = shift > 0.0;
            let light = smooth.pixel(x, y).map_or(0, |ink| ink.0[0]);
            let [x, y] = [x, y].map(f64::from);
            let middle = ends[0].y + slope * (x + 0.5 - ends[0].x);
            let is_on = middle.floor() == y && (1.0..19.0).contains(&x);
            let shade = if is_smooth {
                f64::from(light) / 255.0
            } else {
                f64::from(u8::from(is_on))
            };
            let low = v(shift + x, 9.0 - y);
            let pixel = rectangle(low, low + v(1.0, 1.0));
            c.fill(pixel, Color::Glass, 1.0);
            if shade > 0.0 {
                c.fill(pixel, Color::Phosphor, shade);
            }
            // The gap between the pixels, over the outlines.
            c.stroke(pixel.into_iter().chain([low]), Color::Paper, 1.2, "");
        }
        heading(&mut c, v(shift + 10.0, 10.7), title);
    }
    c
}

pub fn refresh() -> Canvas {
    let mut plot = Plot::new(
        Axis::log("time warp", [-1, 5]),
        Axis::log("pictures per real second", [-1, 2]),
    );
    // Every half second of simulated time, but at most ten times per real second.
    plot.function(|warp| (2.0 * warp).min(10.0), Color::Orbit);
    plot.function(|warp| (4.0 * warp).min(10.0), Color::Frame);
    plot.dashed([(0.1, 60.0), (1e5, 60.0)], Color::Neutral);
    let left = |color| (Anchor::Left, color);
    plot.label(
        [1.0, 60.0],
        v(4.0, -10.0),
        "the simulation: every frame",
        left(Color::Neutral),
    );
    plot.label(
        [1.2, 2.4],
        v(8.0, -4.0),
        "most displays",
        left(Color::Orbit),
    );
    plot.label(
        [0.11, 5.0],
        DVec2::ZERO,
        "Surface and HSI",
        left(Color::Frame),
    );
    plot.label(
        [100.0, 10.0],
        v(0.0, -11.0),
        "never more than 10 per second",
        left(Color::Orbit),
    );
    plot.finish()
}

/// A ship and a station around the Earth, as the Orbit MFD sees them: distances in
/// meters from the center, and angles in degrees.
fn two_orbits(orbits: [([f64; 2], [f64; 4]); 2]) -> Facts<'static> {
    let earth = find("Earth").expect("a body");
    let [ship, target] = orbits.map(|([low, high], angles)| {
        let [inclination, node, argument, anomaly] = angles.map(f64::to_radians);
        let elements = Elements {
            semi_major_axis: (low + high) / 2.0,
            eccentricity: (high - low) / (high + low),
            inclination,
            node,
            periapsis: node + argument,
            mean_longitude: 0.0,
        };
        Orbit::new(elements, earth.mu()).state_at_true_anomaly(anomaly)
    });
    Facts {
        reference: "Earth",
        radius: earth.radius,
        mu: earth.mu(),
        // The angles are those against the equator already.
        equator: DQuat::IDENTITY,
        share: Share {
            part: 1.0,
            is_largest: true,
        },
        ship,
        target: Some(("ISS", target)),
    }
}

/// The screen of the simulator for a ship on its way to a station in the same plane.
pub fn orbit_mfd() -> Canvas {
    let mut c = Canvas::points(440.0, 292.0);
    let earth = find("Earth").expect("a body").radius;
    let facts = two_orbits([
        (
            [220e3, 408e3].map(|height| earth + height),
            [51.62, 126.0, 40.1, 134.6],
        ),
        (
            [406e3, 414e3].map(|height| earth + height),
            [51.62, 126.0, 57.3, 157.6],
        ),
    ]);
    let settings = Settings {
        frame: Frame::Equator,
        view: mfd::orbit::View::Ship,
        ..Settings::default()
    };
    let buttons = ["REF", "AR", "TGT", "NT", "MOD", "FRM", "PRJ", "DST", "HUD"];
    let screen = mfd::orbit::draw(&settings, &facts);
    display(&mut c, v(92.0, 26.0), &screen, &buttons);
    c
}

/// The instrument for planes, some minutes before the burn at the ascending node.
pub fn align_mfd() -> Canvas {
    let mut c = Canvas::points(440.0, 292.0);
    let earth = find("Earth").expect("a body");
    let place = |inclination: f64, node: f64, along: f64| {
        let elements = Elements {
            semi_major_axis: earth.radius + 300e3,
            eccentricity: 0.0005,
            inclination: inclination.to_radians(),
            node: node.to_radians(),
            periapsis: (node + 30.0).to_radians(),
            mean_longitude: (node + along).to_radians(),
        };
        Orbit::new(elements, earth.mu()).state_at(0.0)
    };

    let facts = align::Facts {
        reference: "Earth",
        radius: earth.radius,
        mu: earth.mu(),
        time: 0.0,
        ship: place(36.0, 60.34, 87.0),
        mass: 1250.0,
        thrust: 30_000.0,
        target: Some(("ISS", place(36.27, 59.22, 150.0))),
        phase: align::Phase::Orbit,
        is_auto: true,
        pole: DVec3::Y,
    };
    let plan = align::Plan::new(&facts, None);
    let screen = align::draw(&facts, plan.as_ref());
    display(
        &mut c,
        v(92.0, 26.0),
        &screen,
        &["REF", "AR", "TGT", "ELS", "MOD"],
    );
    c
}

/// The instrument for a meeting, four minutes after the ship has braked. It was 40 degrees
/// behind the station, and will have caught up after five revolutions.
pub fn sync_mfd() -> Canvas {
    let mut c = Canvas::points(440.0, 292.0);
    let earth = find("Earth").expect("a body");
    let (mu, radius) = (earth.mu(), earth.radius + 407e3);
    let lead = 40_f64.to_radians();
    let burn = Phasing::new(mu, radius, lead, 5).burn;
    let state = |angle: f64, burn: f64| {
        let (sin, cos) = angle.sin_cos();
        let speed = earth.circular_speed(407e3) + burn;
        let state = StateVector {
            position: radius * DVec3::new(cos, 0.0, sin),
            velocity: speed * DVec3::new(-sin, 0.0, cos),
        };
        Orbit::from_state(state, mu).state_at(240.0)
    };
    let settings = sync::Settings {
        axis: sync::Axis::OwnApoapsis,
        ..sync::Settings::default()
    };
    let target = Some(("ISS", state(lead, 0.0)));
    let screen = sync::draw(&settings, mu, state(0.0, burn), target);
    display(
        &mut c,
        v(92.0, 26.0),
        &screen,
        &["TGT", "MOD", "LEN", "R-", "R+"],
    );
    c
}

pub fn gravity_shares() -> Canvas {
    let [sun, earth, moon] =
        ["Sun", "Earth", "Moon"].map(|name| find(name).expect("a body"));
    let distance = moon.orbit.expect("an orbit").semi_major_axis;
    let year = earth.orbit.expect("an orbit").semi_major_axis;
    let mut plot = Plot::new(
        Axis::linear("distance from the Earth, 1000 km", [0.0, 450.0], 50.0),
        Axis::linear("share of the attraction", [0.0, 1.0], 0.2),
    );
    // As the original does it: the strengths are added without their directions.
    let share = |thousands: f64| {
        let from_earth = (thousands * 1e6).max(earth.radius);
        let from_moon = (from_earth - distance).abs().max(moon.radius);
        let pulls = [
            earth.mu() / from_earth.powi(2),
            moon.mu() / from_moon.powi(2),
            sun.mu() / year.powi(2),
        ];
        let sum: f64 = pulls.iter().sum();
        pulls.map(|pull| pull / sum)
    };
    for (which, color, name, at) in [
        (0, Color::Orbit, "Earth", [20.0, 0.83]),
        (1, Color::Neutral, "Moon", [404.0, 0.86]),
        (2, Color::Sun, "Sun", [190.0, 0.27]),
    ] {
        plot.curve(steps(6.4, 450.0, 1200).map(|x| (x, share(x)[which])), color);
        plot.label(at, DVec2::ZERO, name, (Anchor::Left, color));
    }
    plot.finish()
}

/// The same two orbits, onto two planes.
pub fn planes_on_a_screen() -> Canvas {
    const SCALE: f64 = 0.78;
    let mut c = Canvas::points(440.0, 226.0);
    let earth = find("Earth").expect("a body").radius;
    let facts = two_orbits([
        (
            [300e3, 6000e3].map(|height| earth + height),
            [60.0, 20.0, 60.0, 105.0],
        ),
        (
            [5000e3, 5200e3].map(|height| earth + height),
            [6.0, 20.0, 100.0, 250.0],
        ),
    ]);
    for (x, title, view) in [
        (10.0, "Prj EQU: onto the equator", mfd::orbit::View::Frame),
        (
            230.0,
            "Prj SHP: onto the ship's orbit",
            mfd::orbit::View::Ship,
        ),
    ] {
        let side = SCREEN * SCALE;
        let corner = v(x, 4.0);
        c.panel(corner, corner + v(side, side), Color::Glass, Color::Glass);
        let settings = Settings {
            show: Show::Drawing,
            frame: Frame::Equator,
            view,
            ..Settings::default()
        };
        let screen = mfd::orbit::draw(&settings, &facts);
        show(&mut c, corner + v(0.0, side), SCALE, &screen);
        heading(&mut c, v(x + side / 2.0, side + 13.0), title);
    }
    c
}

/// The instrument sixty meters before a port.
pub fn docking_mfd() -> Canvas {
    let mut c = Canvas::points(440.0, 292.0);
    let port = |direction| Port {
        place: DVec3::ZERO,
        direction,
        up: DVec3::Y,
        channel: None,
    };
    // The path to the port goes along z.
    let state = |position, velocity| StateVector { position, velocity };
    let start = state(DVec3::new(-2.4, 1.1, 0.0), DVec3::new(-0.05, 0.03, 0.42));
    let [right, up, bank] = [3.1, 1.2, 6.0].map(f64::to_radians);
    let attitude =
        turned(DVec3::Y, -right) * turned(DVec3::X, up) * turned(DVec3::Z, bank);
    let turning = Turning {
        attitude,
        spin: DVec3::ZERO,
    };
    let own = Site::new(&port(DVec3::Z), start, turning);
    let goal = state(DVec3::Z * 61.6, DVec3::ZERO);
    let other = Site::new(&port(DVec3::NEG_Z), goal, Turning::default());
    let screen = docking::draw(&docking::Facts {
        port: Some((1, 1)),
        receiver: Channel::new(588).map(|channel| (1, channel)),
        target: Some((
            "IDS D-01 ISS",
            docking::Source::Beam,
            docking::View::Port(Approach::new(&own, &other)),
        )),
        is_docked: false,
        is_fine: false,
    });
    display(
        &mut c,
        v(92.0, 26.0),
        &screen,
        &["DCK", "NAV", "VIS", "TGT", "SCL", "HUD"],
    );
    c
}
