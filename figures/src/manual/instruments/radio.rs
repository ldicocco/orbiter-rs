//! Chapter 20: the COM/NAV MFD and the transmitters that it receives.

use std::f64::consts::PI;

use orbiter_core::glam::DVec2;

use super::flight;
use super::glass::{self, CH, CW, GREEN, WHITE, YELLOW};
use crate::canvas::{Anchor, Canvas, Color, rectangle, steps, unit, v};
use crate::instruments::SCREEN;
use crate::shapes::{heading, ship, ship_side};

/// How many of the five boxes are filled at a distance from a transmitter.
fn boxes(distance: f64, range: f64) -> Option<usize> {
    let thresholds = [0.0, 1.0, 2.0, 3.0, 4.0];
    let strength = (range / distance).ln();
    match thresholds.iter().filter(|t| strength > **t).count() {
        0 => None,
        filled => Some(filled),
    }
}

/// The radios of GL-02 behind the station, as in the scenario of the flight.
pub fn screen() -> Canvas {
    let labels = [
        "SL-", "SL+", "<", "<<", ">", ">>", "SC<", "SC>", "", "", "", "",
    ];
    let away = flight::ship().position.distance(flight::station().position);
    let radios = [
        (466, "XPDR ISS", 1_000e3),
        (586, "IDS D-02 ISS", 100e3),
        (580, "IDS D-05 ISS", 100e3),
        (588, "IDS D-01 ISS", 100e3),
    ];
    glass::screen(labels, |g| {
        g.title("NAV Receiver Stack");
        let x = CW / 2.0;
        let mut y = 1.5 * CH;
        for ((channel, name, range), radio) in radios.into_iter().zip(1..) {
            let color = if radio == 1 { YELLOW } else { GREEN };
            let frequency = 108.0 + 0.05 * f64::from(channel);
            g.text(v(x, y), &format!("NAV{radio}: {frequency:6.2} MHz"), color);
            let signal = boxes(away, range);
            let name = signal.map_or("-----------", |_| name);
            g.text(v(x + 3.0 * CW, y + CH), name, color);
            if let Some(signal) = signal {
                for (n, left) in (0..5).zip((0..).map(|n| f64::from(n) * CW)) {
                    let low = v(x + 20.0 * CW + left, y + (CH - CW) / 2.0);
                    let high = low + v(CW * 2.0 / 3.0, CW);
                    if n < signal {
                        g.area(rectangle(low, high), color, 1.0);
                    }
                    g.frame(low, high, color);
                }
                g.mark(3, v(x + 26.8 * CW, y + CH / 2.0));
            }
            y += 2.5 * CH;
        }
        g.line(v(x, y), v(SCREEN - x, y), GREEN);
        g.text(v(x, y + 0.5 * CH), "XPDR Transmitter", WHITE);
        g.text(v(x, y + 2.0 * CH), "XPDR: 108.00 MHz", GREEN);
        g.mark(1, v(18.2 * CW, 2.0 * CH));
        g.mark(2, v(18.2 * CW, 3.1 * CH));
        g.mark(4, v(18.2 * CW, 5.6 * CH));
        g.mark(5, v(18.2 * CW, y + 2.5 * CH));
    })
}

/// How far the transmitters reach, on a logarithmic scale.
pub fn ranges() -> Canvas {
    let mut c = Canvas::points(300.0, 150.0);
    let (low, high) = (v(20.0, 44.0), v(280.0, 142.0));
    let across = |km: f64| low.x + km.log10() / 3.0 * (high.x - low.x);
    for (km, text) in [(1.0, "1"), (10.0, "10"), (100.0, "100"), (1_000.0, "1,000")] {
        let x = across(km);
        c.stroke([v(x, low.y), v(x, high.y)], Color::Faint, 0.6, "");
        c.note(v(x, low.y - 12.0), text, Anchor::Center, Color::Neutral);
    }
    c.stroke([low, v(high.x, low.y)], Color::Neutral, 0.9, "");
    let name = v((low.x + high.x) / 2.0, 12.0);
    c.note(name, "distance in km", Anchor::Center, Color::Neutral);

    let bars = [
        ("XPDR", 1_000.0, "ships and stations", Color::Other),
        ("VOR", 500.0, "bases and beacons, typical", Color::Orbit),
        ("ILS", 30.0, "runways", Color::Frame),
        ("VTOL", 30.0, "landing pads", Color::Frame),
        ("IDS", 20.0, "docking ports", Color::Motion),
    ];
    let tops = (0..).map(|row| high.y - 19.5 * f64::from(row));
    for ((name, reach, what, color), top) in bars.into_iter().zip(tops) {
        let (from, to) = (v(low.x, top - 14.0), v(across(reach), top));
        c.area(rectangle(from, to), color);
        let middle = (from.y + to.y) / 2.0;
        c.note(v(from.x + 6.0, middle), name, Anchor::Left, color);
        let (x, anchor) = if reach > 100.0 {
            (to.x - 6.0, Anchor::Right)
        } else {
            (to.x + 6.0, Anchor::Left)
        };
        c.note(v(x, middle), what, anchor, Color::Neutral);
    }
    c
}

/// The five boxes of the signal strength at different distances from a beacon. The scale
/// is logarithmic, so that every box has the same width.
pub fn signal() -> Canvas {
    const RANGE: f64 = 500.0;
    const STEP: f64 = 75.0;
    let mut c = Canvas::points(440.0, 88.0);
    let line = 38.0;
    c.stroke([v(28.0, line), v(408.0, line)], Color::Neutral, 1.2, "");
    c.dot(v(28.0, line), Color::Orbit);
    c.note(v(28.0, 18.0), "beacon", Anchor::Center, Color::Orbit);
    for (filled, column) in (1..=5).zip((0..).map(f64::from)) {
        let far = v(408.0 - column * STEP, line);
        c.stroke(
            [far - v(0.0, 6.0), far + v(0.0, 6.0)],
            Color::Neutral,
            1.2,
            "",
        );
        let text = format!("{:.0} km", RANGE * (-column).exp());
        c.note(v(far.x, 18.0), &text, Anchor::Center, Color::Neutral);
        let low = v(far.x - STEP / 2.0 - 16.5, 58.0);
        c.panel(
            low - v(5.0, 5.0),
            low + v(38.0, 14.0),
            Color::Glass,
            Color::Glass,
        );
        for n in 0..5 {
            let corner = low + v(f64::from(n) * 7.0, 0.0);
            let frame = rectangle(corner, corner + v(5.0, 9.0));
            if n < filled {
                c.fill(frame, GREEN, 1.0);
            }
            c.stroke(frame.into_iter().chain([corner]), GREEN, 0.8, "");
        }
    }
    c
}

/// The two beams of an instrument landing system.
pub fn landing_system() -> Canvas {
    let mut c = Canvas::points(440.0, 344.0);
    // From above: the needle reaches its stops at ten degrees.
    let runway = v(392.0, 256.0);
    let beam = |angle: f64, length: f64| runway - unit(angle.to_radians()) * length;
    c.area(
        [runway, beam(10.0, 330.0), beam(-10.0, 330.0)],
        Color::Orbit,
    );
    c.dashed(runway, beam(0.0, 345.0), Color::Orbit);
    c.fill(
        rectangle(runway + v(0.0, -5.0), runway + v(40.0, 5.0)),
        Color::Neutral,
        1.0,
    );
    ship(&mut c, beam(-4.0, 250.0), 0.0, 30.0, Color::Orbit);
    heading(&mut c, v(110.0, 332.0), "from above");

    // From the side, with all angles made larger, or the drawing would be a thin line.
    let foot = v(392.0, 24.0);
    let slope = |angle: f64, length: f64| {
        foot + unit(PI - (angle * STEEPER).to_radians()) * length
    };
    c.area([foot, slope(6.0, 340.0), slope(2.0, 340.0)], Color::Orbit);
    c.dashed(foot, slope(4.0, 356.0), Color::Orbit);
    c.stroke([v(10.0, 24.0), v(432.0, 24.0)], Color::Neutral, 1.6, "");
    ship_side(&mut c, slope(4.9, 250.0), -0.08, 26.0, Color::Orbit);
    heading(&mut c, v(110.0, 160.0), "from the side");

    let texts = [
        (
            v(214.0, 306.0),
            "left of the course: needle on the right",
            Color::Motion,
        ),
        (
            v(60.0, 186.0),
            "10° to the side: needle at its stop",
            Color::Neutral,
        ),
        (v(394.0, 236.0), "runway", Color::Neutral),
        (
            v(200.0, 112.0),
            "above the glide slope: bar low",
            Color::Motion,
        ),
        (
            v(76.0, 136.0),
            "6° and more: bar at the lower stop",
            Color::Neutral,
        ),
        (
            v(76.0, 10.0),
            "2° and less: bar at the upper stop",
            Color::Neutral,
        ),
    ];
    for (at, text, color) in texts {
        c.note(at, text, Anchor::Left, color);
    }
    c.note(
        slope(4.0, 356.0) + v(-3.0, 2.0),
        "4°",
        Anchor::Right,
        Color::Orbit,
    );
    c
}

/// How much steeper than in reality the glide slope is drawn.
const STEEPER: f64 = 2.6;

/// Radials around a beacon, and the bearing to it.
pub fn radials() -> Canvas {
    let mut c = Canvas::points(440.0, 262.0);
    let center = v(220.0, 126.0);
    // Compass angles: clockwise from north.
    let compass = |angle: f64| {
        let angle = angle.to_radians();
        v(angle.sin(), angle.cos())
    };
    for angle in (0..12).map(|n| f64::from(n) * 30.0) {
        let way: DVec2 = compass(angle);
        c.stroke([center, center + way * 96.0], Color::Faint, 1.0, "");
        let text = format!("{angle:03.0}");
        c.note(center + way * 111.0, &text, Anchor::Center, Color::Neutral);
    }
    let at = center + compass(240.0) * 78.0;
    c.stroke(
        [center, center + compass(240.0) * 96.0],
        Color::Frame,
        1.8,
        "",
    );
    c.arrow(at, center + compass(240.0) * 12.0, Color::Motion);
    c.dot(center, Color::Orbit);
    ship(
        &mut c,
        at,
        (90.0_f64 - 20.0).to_radians(),
        24.0,
        Color::Orbit,
    );
    let north = steps(0.0, 60.0, 24).map(|a| at + compass(a) * 30.0);
    c.stroke(north, Color::Motion, 1.3, "");
    c.dashed(at, at + v(0.0, 44.0), Color::Neutral);
    for (at, text, anchor, color) in [
        (v(12.0, 52.0), "you are on", Anchor::Left, Color::Frame),
        (v(12.0, 37.0), "radial 240", Anchor::Left, Color::Frame),
        (
            v(12.0, 226.0),
            "bearing to the",
            Anchor::Left,
            Color::Motion,
        ),
        (
            v(12.0, 211.0),
            "beacon: BRG 060",
            Anchor::Left,
            Color::Motion,
        ),
        (v(230.0, 112.0), "beacon", Anchor::Left, Color::Orbit),
    ] {
        c.note(at, text, anchor, color);
    }
    c
}
