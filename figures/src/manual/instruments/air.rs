//! Chapter 16: the Surface MFD and the HSI, on one approach to the Cape's long runway.

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::glam::DVec2;

use super::flight::earth;
use super::glass::{self, CH, CW, GREEN, GREY, Glass, WHITE, YELLOW, four};
use crate::canvas::{Anchor, Canvas, Color, rectangle, unit, v};
use crate::instruments::SCREEN;
use crate::plot::{Axis, Plot};
use crate::shapes::ship;

/// A ship on its way to runway 33 of Cape Canaveral, a little left of the course and above
/// the glide slope. The runway, the beacon and the formulas are the original's.
pub struct Approach {
    /// Longitude and latitude, in radians.
    pub place: DVec2,
    pub altitude: f64,
    pub true_airspeed: f64,
    pub vertical_speed: f64,
    pub heading: f64,
    pub pitch: f64,
    /// Positive with the left wing down.
    pub bank: f64,
    pub angle_of_attack: f64,
}

/// The threshold of runway 33, whose ILS transmitter stands there, and its direction.
pub const THRESHOLD: DVec2 = v(-80.681_15, 28.594_72);
pub const COURSE: f64 = 330.14;
/// The beacon KSCX.
const BEACON: DVec2 = v(-80.538_35, 28.433_52);

pub const APPROACH: Approach = Approach {
    place: v(-80.623_6, 28.502_4),
    altitude: 982.0,
    true_airspeed: 152.0,
    vertical_speed: -10.4,
    heading: 336.0,
    pitch: 0.7,
    bank: -10.0,
    angle_of_attack: 4.6,
};

/// Distance in meters and bearing in degrees from one place to another.
pub fn way(from: DVec2, to: DVec2) -> [f64; 2] {
    let [a, b] = [from, to].map(|place| v(place.x.to_radians(), place.y.to_radians()));
    let east = b.x - a.x;
    let (y, x) = (
        east.sin() * b.y.cos(),
        a.y.cos() * b.y.sin() - a.y.sin() * b.y.cos() * east.cos(),
    );
    let cosine = a.y.sin() * b.y.sin() + a.y.cos() * b.y.cos() * east.cos();
    [
        v(x, y).length().atan2(cosine) * earth().radius,
        y.atan2(x).to_degrees().rem_euclid(360.0),
    ]
}

/// Temperature, pressure and density of the standard atmosphere up to 20 km.
fn air(altitude: f64) -> [f64; 3] {
    const GAS: f64 = 287.05;
    const LAPSE: f64 = 6.5e-3;
    let temperature = 288.15 - LAPSE * altitude.min(11e3);
    let lower = (temperature / 288.15_f64).powf(9.806_65 / (GAS * LAPSE));
    let upper = (-9.806_65 * (altitude - 11e3).max(0.0) / (GAS * temperature)).exp();
    let pressure = 101_325.0 * lower * upper;
    [temperature, pressure, pressure / (GAS * temperature)]
}

/// Mach number and indicated airspeed for a true airspeed at an altitude.
fn on_the_dials(airspeed: f64, altitude: f64) -> [f64; 2] {
    let [temperature, pressure, _] = air(altitude);
    let sound = |temperature: f64| (1.4 * 287.05 * temperature).sqrt();
    let mach = airspeed / sound(temperature);
    let rise = pressure * ((mach * mach / 5.0 + 1.0).powf(3.5) - 1.0) / 101_325.0;
    let indicated = sound(288.15) * (5.0 * ((rise + 1.0).powf(1.0 / 3.5) - 1.0)).sqrt();
    [mach, indicated]
}

/// A tape with ticks and numbers that moves behind a window with the exact value.
struct Tape {
    /// The corners of the tape.
    low: DVec2,
    high: DVec2,
    value: f64,
    /// The value of a division, of which five are visible.
    division: f64,
    /// Whether the numbers are left of the ticks.
    left: bool,
    labels: fn(f64) -> String,
    window: String,
}

impl Tape {
    fn draw(&self, g: &mut Glass) {
        let Self { low, high, .. } = *self;
        g.area(rectangle(low, high), Color::Orbit, 1.0);
        let middle = f64::midpoint(low.y, high.y);
        let spacing = (high.y - low.y) / 5.0;
        let y = |value: f64| middle - (value - self.value) / self.division * spacing;
        let (edge, away) = if self.left {
            (high.x, -1.0)
        } else {
            (low.x, 1.0)
        };
        let first = (self.value / self.division).floor() - 3.0;
        for step in 0..28 {
            let quarter = first + f64::from(step) / 4.0;
            let at = y(quarter * self.division);
            let visible = |margin: f64| at > low.y + margin && at < high.y - margin;
            let length = [CW, CW / 4.0, CW / 2.0, CW / 4.0][step as usize % 4];
            if visible(0.5) {
                g.thin(v(edge, at), v(edge + away * length, at), WHITE);
            }
            let hidden = (at - middle).abs() < CH * 1.05;
            if step % 4 == 0 && visible(4.0) && !hidden {
                let color = if quarter < 0.0 { Color::Sun } else { WHITE };
                let anchor = if self.left {
                    Anchor::Right
                } else {
                    Anchor::Left
                };
                let place = v(edge + away * (CW + 1.0), at);
                g.small(
                    place,
                    &(self.labels)(quarter * self.division),
                    anchor,
                    color,
                );
            }
        }
        let half = CH / 2.0 + 0.5;
        let far = if self.left {
            low.x - CW / 2.0
        } else {
            high.x + CW / 2.0
        };
        let near = edge + away * CW * 0.75;
        let outline = [
            v(far, middle - half),
            v(near, middle - half),
            v(near, middle - 3.0),
            v(near - away * 3.0, middle),
            v(near, middle + 3.0),
            v(near, middle + half),
            v(far, middle + half),
        ];
        g.area(outline, Color::Glass, 1.0);
        g.stroke(outline.into_iter().chain([outline[0]]), WHITE, 0.9, "");
        let center = v(f64::midpoint(far, near), middle);
        g.small(center, &self.window, Anchor::Center, WHITE);
    }
}

/// The artificial horizon: a window of 60 by 60 degrees.
fn horizon(g: &mut Glass, center: DVec2, radius: f64, approach: &Approach) {
    let (bank, per_degree) = (approach.bank.to_radians(), radius / 30.0);
    // The horizon turns against the ship; y points down on the glass.
    let turned = |p: DVec2| {
        center
            + v(
                p.x * bank.cos() - p.y * bank.sin(),
                p.x * bank.sin() + p.y * bank.cos(),
            )
    };
    let shift = approach.pitch * per_degree;
    g.area(
        rectangle(center - radius, center + radius),
        Color::Planet,
        1.0,
    );
    let slope = |x: f64| center.y + shift / bank.cos() + (x - center.x) * bank.tan();
    let [left, right] = [center.x - radius, center.x + radius];
    let ground = [
        v(left, slope(left)),
        v(right, slope(right)),
        center + radius,
        v(left, center.y + radius),
    ];
    g.area(ground, Color::Glass, 1.0);
    g.area(ground, Color::Sun, 0.65);
    g.stroke(ground[..2].iter().copied(), WHITE, 2.0, "");
    g.circle(center, radius - 5.0, GREY, 0.8);
    let r = radius - 5.0;
    let up = |angle: f64, r: f64| center + v(angle.sin(), -angle.cos()) * r;
    let pointer = [
        up(bank - 0.1, 0.8 * r),
        up(bank, r),
        up(bank + 0.1, 0.8 * r),
    ];
    g.stroke(pointer.into_iter().chain([pointer[0]]), WHITE, 1.0, "");
    for hour in 0..12 {
        let at = up(f64::from(hour) * PI / 6.0, radius - 2.0);
        g.frame(at - 1.6, at + 1.6, WHITE);
    }
    for tens in [-2.0, -1.0, 1.0, 2.0] {
        let y = shift - tens * 10.0 * per_degree;
        let half = radius / 4.0;
        g.line(turned(v(-half, y)), turned(v(half, y)), WHITE);
        for side in [-1.0, 1.0] {
            let text = format!("{:.0}", f64::abs(tens) * 10.0);
            g.small(
                turned(v(side * half * 1.55, y)),
                &text,
                Anchor::Center,
                WHITE,
            );
        }
    }
    for halves in [-1.5, -0.5, 0.5, 1.5] {
        let y = shift - halves * 10.0 * per_degree;
        let half = radius / 4.0 * 0.56;
        g.thin(turned(v(-half, y)), turned(v(half, y)), WHITE);
    }
    for (from, to) in [(0.25, 0.5), (1.5, 1.75)] {
        let bar = rectangle(
            v(left + radius * from, center.y - 2.5),
            v(left + radius * to, center.y + 2.5),
        );
        g.area(bar, Color::Glass, 1.0);
        g.stroke(bar.into_iter().chain([bar[0]]), WHITE, 0.8, "");
    }
    g.area(rectangle(center - 2.5, center + 2.5), Color::Glass, 1.0);
    g.frame(center - 2.5, center + 2.5, WHITE);
}

fn compass(g: &mut Glass, center: DVec2, radius: f64, heading: f64) {
    let [low, high] = [center - v(radius, CH * 0.75), center + v(radius, CH * 0.75)];
    g.area(rectangle(low, high), Color::Orbit, 1.0);
    let per_degree = radius * 2.0 / 80.0;
    for tick in 0..90 {
        let angle = f64::from(tick) * 2.0 + (heading / 10.0).floor() * 10.0 - 90.0;
        let x = center.x + (angle - heading) * per_degree;
        if (x - center.x).abs() < radius - 1.0 {
            let ten = angle.rem_euclid(10.0) < 0.1;
            let top = if ten { 5.5 } else { 3.0 };
            g.thin(v(x, high.y), v(x, high.y - top), WHITE);
        }
        if angle.rem_euclid(30.0) < 0.1 && (x - center.x).abs() < radius - 10.0 {
            let name = match angle.rem_euclid(360.0) {
                0.0 => "N".to_owned(),
                90.0 => "E".to_owned(),
                180.0 => "S".to_owned(),
                270.0 => "W".to_owned(),
                other => format!("{other:03.0}"),
            };
            g.small(v(x, low.y + 6.0), &name, Anchor::Center, WHITE);
        }
    }
}

const SURFACE_BUTTONS: [&str; 12] =
    ["IAS", "TAS", "GS", "OS", "HUD", "", "", "", "", "", "", ""];

pub fn surface() -> Canvas {
    glass::screen(SURFACE_BUTTONS, |g| {
        let a = &APPROACH;
        g.title("Surface: Earth");
        let gap = 0.75 * CW;
        let radius = (SCREEN - 19.0 * CW - 3.0 * gap) / 2.0;
        let center = v(7.0 * CW + gap + radius, 3.5 * CH + radius);
        let [top, bottom] = [center.y - radius, center.y + radius];
        let alt = center.x + radius + gap;
        let vs = alt + 6.0 * CW + gap;

        horizon(g, center, radius, a);
        compass(g, v(center.x, top - 0.75 * CH - 2.0), radius, a.heading);
        let window = v(center.x, top - 1.5 * CH - 9.0);
        g.area(
            rectangle(window - v(13.0, 6.5), window + v(13.0, 6.5)),
            Color::Glass,
            1.0,
        );
        g.frame(window - v(13.0, 6.5), window + v(13.0, 6.5), WHITE);
        g.small(
            window,
            &format!("{:03.0}", a.heading),
            Anchor::Center,
            WHITE,
        );
        g.thin(window + v(0.0, 6.5), v(center.x, top - 2.0), WHITE);

        let tapes = [
            Tape {
                low: v(CW, top),
                high: v(7.0 * CW, bottom),
                value: a.true_airspeed,
                division: 100.0,
                left: true,
                labels: |x| {
                    if x < 0.0 {
                        String::new()
                    } else {
                        format!("{x:05.0}")
                    }
                },
                window: format!("{:.0}", a.true_airspeed),
            },
            Tape {
                low: v(alt, top),
                high: v(alt + 6.0 * CW, bottom),
                value: a.altitude / 1e3,
                division: 1.0,
                left: false,
                labels: |x| {
                    if x < 0.0 {
                        String::new()
                    } else {
                        format!("{x:05.0}")
                    }
                },
                window: format!("{:.2}", a.altitude / 1e3),
            },
            Tape {
                low: v(vs, top),
                high: v(vs + 5.0 * CW, bottom),
                value: a.vertical_speed,
                division: 10.0,
                left: false,
                labels: |x| format!("{x:+05.0}"),
                window: format!("{:+.1}", a.vertical_speed),
            },
        ];
        tapes.iter().for_each(|tape| tape.draw(g));

        let upper = bottom + 2.75 * CH;
        let lower = SCREEN - CH / 2.0;
        let attack = vs - 4.0 * CW - gap;
        let small = |x: f64| format!("{x:+03.0}");
        let tapes = [
            Tape {
                low: v(CW, upper),
                high: v(6.0 * CW, lower),
                value: -0.35,
                division: 1.0,
                left: true,
                labels: small,
                window: "-0.35".to_owned(),
            },
            Tape {
                low: v(vs, upper),
                high: v(vs + 5.0 * CW, lower),
                value: 0.12,
                division: 1.0,
                left: false,
                labels: small,
                window: "0.12".to_owned(),
            },
            Tape {
                low: v(attack, upper),
                high: v(attack + 4.0 * CW, lower),
                value: a.angle_of_attack,
                division: 1.0,
                left: false,
                labels: small,
                window: format!("{:.1}", a.angle_of_attack),
            },
        ];
        tapes.iter().for_each(|tape| tape.draw(g));

        let mut over = |x: f64, y: f64, name: &str, dimension: &str| {
            g.small(v(x, y - 1.25 * CH), name, Anchor::Center, GREEN);
            g.small(v(x, y - 0.5 * CH), dimension, Anchor::Center, GREEN);
        };
        over(4.0 * CW, top, "TAS", "m/s");
        over(alt + 3.0 * CW, top, "ALT-R", "km");
        over(vs + 2.5 * CW, top, "VS", "m/s");
        over(3.5 * CW, upper, "ACC", "m/s²");
        over(vs + 2.5 * CW, upper, "VACC", "m/s²");
        over(attack + 2.0 * CW, upper, "AOA", "deg");

        let line = bottom + CH - 1.0;
        let pitch = format!("PTCH {:+03.0}°", a.pitch);
        let side = if a.bank >= 0.0 { 'L' } else { 'R' };
        let bank = format!("BNK {:03.0}°{side}", a.bank.abs());
        g.small(
            v(center.x - radius, bottom + 6.0),
            &pitch,
            Anchor::Left,
            GREEN,
        );
        g.small(
            v(center.x + radius, bottom + 6.0),
            &bank,
            Anchor::Right,
            GREEN,
        );
        g.thin(v(CW / 2.0, line), v(SCREEN - CW / 2.0, line), GREEN);
        data(g, v(7.0 * CW, line), attack - CW / 2.0 - 1.0);
        for (number, at) in [
            (1, v(center.x + 24.0, window.y)),
            (2, center + v(-42.0, 14.0)),
            (3, center + v(35.0, -42.0)),
            (4, center + v(-23.0, -50.0)),
            (5, v(center.x + 1.0, bottom + 5.5)),
        ] {
            g.mark(number, at);
        }
    })
}

/// The block with the state of the air and the position, whose left upper corner is given.
fn data(g: &mut Glass, corner: DVec2, right: f64) {
    let a = &APPROACH;
    let [temperature, pressure, density] = air(a.altitude);
    let [mach, _] = on_the_dials(a.true_airspeed, a.altitude);
    let push = density * a.true_airspeed.powi(2) / 2.0;
    let left = corner.x;
    g.thin(v(left - 3.0, corner.y), v(left - 3.0, SCREEN - 6.0), GREEN);
    g.thin(v(right, corner.y), v(right, SCREEN - 6.0), GREEN);
    let middle = corner.y + 3.5 * CH;
    g.thin(v(left - 3.0, middle), v(right, middle), GREEN);
    let second = left + 11.3 * CW;
    let row = |line: f64| corner.y + (line + 0.6) * CH;
    let mut pair = |x: f64, line: f64, name: &str, value: &str| {
        g.small(v(x, row(line)), name, Anchor::Left, WHITE);
        g.small(v(x + 21.0, row(line)), value, Anchor::Left, GREEN);
    };
    pair(left, 0.0, "ATM DATA", "");
    pair(left, 1.0, "OAT", &format!("{temperature:.0}K"));
    pair(left, 2.0, "M", &format!("{mach:.2}"));
    pair(second, 0.0, "DNS", &format!("{density:.3}"));
    pair(second, 1.0, "STP", format!("{}Pa", four(pressure)).trim());
    pair(second, 2.0, "DNP", format!("{}Pa", four(push)).trim());
    pair(left, 3.7, "EQU POS", "");
    pair(second, 3.7, "RATE", "");
    let speed = v(a.heading.to_radians().sin(), a.heading.to_radians().cos())
        * a.true_airspeed
        / (earth().radius + a.altitude);
    let rate = [speed.x / a.place.y.to_radians().cos(), speed.y].map(f64::to_degrees);
    let rows = [
        (a.place.x, rate[0], ["E", "W"], 4.7),
        (a.place.y, rate[1], ["N", "S"], 5.6),
    ];
    for (angle, rate, names, line) in rows {
        let name = |x: f64| names[usize::from(x < 0.0)];
        let place = format!("{:07.3}° {}", angle.abs(), name(angle));
        let change = format!("[{:.4}°/s {}]", rate.abs(), name(rate));
        g.small(v(left, row(line)), &place, Anchor::Left, GREEN);
        g.small(v(second - 6.0, row(line)), &change, Anchor::Left, GREEN);
    }
}

/// What one of the two dials of the HSI is tuned to.
struct Dial {
    receiver: &'static str,
    source: &'static str,
    course: f64,
    transmitter: DVec2,
    /// The angle of the glide slope, if the transmitter has one.
    slope: Option<f64>,
}

impl Dial {
    fn draw(&self, g: &mut Glass, center: DVec2, in_focus: bool) {
        let unit_length = SCREEN / 42.0;
        let radius = SCREEN / 5.0;
        let heading = APPROACH.heading;
        // Angles on the dial count clockwise from the top.
        let toward = |angle: f64, r: f64| {
            let angle = angle.to_radians();
            center + v(angle.sin(), -angle.cos()) * r
        };
        for angle in [90.0, 180.0, 270.0] {
            g.thin(
                toward(angle, radius),
                toward(angle, radius + unit_length),
                WHITE,
            );
        }
        for angle in [0.0, 45.0, 135.0, 225.0, 315.0] {
            let side = 6.0;
            let marker = [
                toward(angle, radius),
                toward(angle - side, radius + unit_length),
                toward(angle + side, radius + unit_length),
                toward(angle, radius),
            ];
            g.stroke(marker, WHITE, 0.8, "");
        }
        const NAMES: [&str; 12] = [
            "N", "3", "6", "E", "12", "15", "S", "21", "24", "W", "30", "33",
        ];
        for (ten, on_card) in (0..36_u8).map(|ten| (ten, f64::from(ten) * 10.0)) {
            let inner = if ten % 3 == 0 { 0.85 } else { 0.9 };
            let angle = on_card - heading;
            g.thin(toward(angle, radius), toward(angle, radius * inner), WHITE);
            if ten % 3 == 0 {
                let name = NAMES[usize::from(ten / 3)];
                g.small(toward(angle, radius * 0.74), name, Anchor::Center, WHITE);
            }
        }

        let [distance, bearing] = way(APPROACH.place, self.transmitter);
        let off = (bearing - self.course + 540.0).rem_euclid(360.0) - 180.0;
        let deviation = if off.abs() > 90.0 {
            180.0 * off.signum() - off
        } else {
            off
        };
        if let Some(slope) = self.slope {
            let along = (bearing - self.course).to_radians().cos() * distance;
            let above = APPROACH.altitude.atan2(along).to_degrees() - slope;
            let y = above.clamp(-2.0, 2.0) * 0.3 * radius;
            let bar = rectangle(
                center + v(-radius / 2.0, y - 2.0),
                center + v(radius / 2.0, y + 2.0),
            );
            g.area(bar, YELLOW, 1.0);
        }
        // The arrow, drawn along the course; `side` is to its right.
        let turn = (self.course - heading).to_radians();
        let ahead = v(turn.sin(), -turn.cos());
        let right = v(turn.cos(), turn.sin());
        let at = |along: f64, side: f64| center + ahead * along + right * side;
        let (tip, long, half) = (SCREEN / 6.0, SCREEN / 24.0, 2.0);
        let head = [
            at(tip, 0.0),
            at(tip - long, 5.3),
            at(tip - long, half),
            at(tip - 2.0 * long, half),
            at(tip - 2.0 * long, -half),
            at(tip - long, -half),
            at(tip - long, -5.3),
        ];
        g.area(head, YELLOW, 1.0);
        let bar = |from: f64, to: f64, side: f64| {
            [
                at(from, side - half),
                at(from, side + half),
                at(to, side + half),
                at(to, side - half),
            ]
        };
        g.area(bar(-tip, -tip + 2.0 * long, 0.0), YELLOW, 1.0);
        let needle = deviation.clamp(-10.0, 10.0) * 0.06 * radius;
        g.area(
            bar(-tip + 2.0 * long, tip - 2.0 * long, needle),
            YELLOW,
            1.0,
        );
        for mark in -5..=5 {
            let side = f64::from(mark) * 0.12 * radius;
            g.thin(at(-3.0, side), at(3.0, side), WHITE);
        }
        let frame = radius + 2.0 * unit_length;
        let color = if in_focus { GREEN } else { Color::Frame };
        g.frame(center - frame, center + frame, color);
        g.stroke(
            [
                v(0.0, -10.7),
                v(0.0, 0.0),
                v(6.1, 10.7),
                v(-6.1, 10.7),
                v(0.0, 0.0),
            ]
            .map(|p| center + p),
            Color::Sun,
            1.3,
            "",
        );

        let left = center.x - radius - unit_length;
        let right_edge = center.x + radius + unit_length;
        let mut line = |x: f64, y: f64, text: &str, anchor: Anchor, color: Color| {
            g.small(v(x, center.y + y), text, anchor, color);
        };
        line(left, -frame - 17.0, self.receiver, Anchor::Left, GREEN);
        line(left, -frame - 7.0, self.source, Anchor::Left, GREEN);
        let direction = if off.abs() < 84.0 { "TO" } else { "FROM" };
        line(left, radius + 4.0, direction, Anchor::Left, WHITE);
        let course = format!("CRS {:03.0}°", self.course);
        line(left, frame + 8.0, &course, Anchor::Left, GREEN);
        let text = format!("DEV {:02.0}°", deviation.abs());
        line(left, frame + 18.0, &text, Anchor::Left, GREEN);
        let text = format!("BRG {bearing:03.0}°");
        line(right_edge, frame + 8.0, &text, Anchor::Right, GREEN);
        let text = format!("DST{}", four(distance));
        line(right_edge, frame + 18.0, &text, Anchor::Right, GREEN);
    }
}

pub fn hsi() -> Canvas {
    let labels = ["L/R", "NAV", "OB-", "OB+", "", "", "", "", "", "", "", ""];
    glass::screen(labels, |g| {
        g.title("HSI");
        let [left, right] = [v(64.0, 128.0), v(192.0, 128.0)];
        Dial {
            receiver: "NAV1 112.70MHz",
            source: "VOR KSCX",
            course: 140.0,
            transmitter: BEACON,
            slope: None,
        }
        .draw(g, left, false);
        Dial {
            receiver: "NAV2 134.20MHz",
            source: "ILS Rwy 33 Cape Canaveral",
            course: COURSE,
            transmitter: THRESHOLD,
            slope: Some(4.0),
        }
        .draw(g, right, true);
        for (number, at) in [
            (1, v(117.0, 48.0)),
            (2, v(247.0, 184.0)),
            (3, v(82.0, 71.0)),
            (4, v(42.0, 109.0)),
            (5, v(67.0, 97.0)),
            (6, v(208.0, 113.0)),
            (7, v(47.0, 147.0)),
            (8, v(181.0, 151.0)),
            (9, v(160.0, 183.0)),
            (10, v(181.0, 202.0)),
            (11, v(196.0, 202.0)),
        ] {
            g.mark(number, at);
        }
    })
}

/// Where the needle is on both sides of the course, seen from above.
pub fn needle() -> Canvas {
    let mut c = Canvas::points(440.0, 250.0);
    let station = v(220.0, 226.0);
    let cone = [-10.0, 10.0].map(|angle: f64| {
        station + unit(-FRAC_PI_2 + angle.to_radians() * 1.8) * 215.0
    });
    c.area([station, cone[0], cone[1]], Color::Frame);
    c.dashed(station, v(220.0, 12.0), Color::Frame);
    c.dot(station, Color::Frame);
    c.note(
        station + v(12.0, 4.0),
        "transmitter",
        Anchor::Left,
        Color::Frame,
    );
    c.note(v(226.0, 140.0), "the course", Anchor::Left, Color::Frame);
    for (x, needle, text) in [(176.0, 12.0, "fly right"), (264.0, -12.0, "fly left")] {
        ship(&mut c, v(x, 70.0), FRAC_PI_2, 26.0, Color::Orbit);
        let dial = v(if x < 220.0 { 70.0 } else { 370.0 }, 118.0);
        c.disc(dial, 44.0, Color::Glass);
        c.circle(dial, 44.0, Color::Neutral);
        for mark in -5..=5 {
            let at = dial + v(f64::from(mark) * 5.4, 0.0);
            c.stroke([at - v(0.0, 3.0), at + v(0.0, 3.0)], WHITE, 0.7, "");
        }
        let mut bar = |from: DVec2, to: DVec2| c.stroke([from, to], YELLOW, 3.4, "");
        bar(dial + v(0.0, -36.0), dial + v(0.0, -20.0));
        bar(dial + v(0.0, 20.0), dial + v(0.0, 28.0));
        bar(dial + v(needle, -16.0), dial + v(needle, 16.0));
        c.fill(
            [v(0.0, 38.0), v(-6.0, 27.0), v(6.0, 27.0)].map(|p| dial + p),
            YELLOW,
            1.0,
        );
        c.note(dial - v(0.0, 58.0), text, Anchor::Center, Color::Neutral);
    }
    c
}

/// The true airspeed at which the indicator shows a speed, by bisection.
fn true_airspeed(indicated: f64, altitude: f64) -> f64 {
    let halve = |(slow, fast): (f64, f64), _| {
        let middle = f64::midpoint(slow, fast);
        let [_, shown] = on_the_dials(middle, altitude);
        if shown < indicated {
            (middle, fast)
        } else {
            (slow, middle)
        }
    };
    (0..50).fold((0.0, 2_000.0), halve).0
}

/// Indicated and true airspeed in a climb.
pub fn speeds() -> Canvas {
    let mut plot = Plot::sized(
        Axis::linear("altitude [km]", [0.0, 20.0], 5.0),
        Axis::linear("speed [m/s]", [0.0, 600.0], 200.0),
        v(440.0, 230.0),
    );
    plot.function(|km| true_airspeed(150.0, km * 1e3), Color::Orbit);
    plot.function(|_| 150.0, Color::Motion);
    let below = v(8.0, -12.0);
    let above = v(-10.0, 12.0);
    let tas = [15.0, true_airspeed(150.0, 15e3)];
    plot.label(
        tas,
        above,
        "TAS: how fast you move through the air",
        (Anchor::Right, Color::Orbit),
    );
    plot.label(
        [5.0, 150.0],
        below,
        "IAS: how strongly the air pushes",
        (Anchor::Left, Color::Motion),
    );
    plot.finish()
}
