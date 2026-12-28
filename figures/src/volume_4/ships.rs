//! Part I: real ships, drawn with the numbers of their source files.

use std::f64::consts::{FRAC_PI_2, PI};

use orbiter_core::bodies::find;
use orbiter_core::glam::DVec2;

use crate::canvas::{Anchor, Canvas, Color, Font, Text, rectangle, steps, unit, v};
use crate::plot::{Axis, Plot};
use crate::shapes::{heading, ship_side};

/// The ratio of the specific heats of air, and its gas constant in J/(kg K).
const GAMMA: f64 = 1.4;
const GAS_CONSTANT: f64 = 287.053;
const SEA_LEVEL_PRESSURE: f64 = 101_325.0;
const STANDARD_GRAVITY: f64 = 9.80665;

/// The layers of the standard atmosphere: the geopotential altitude where each begins, in
/// meters, and the change of the temperature with it, in kelvins per meter.
const LAYERS: [(f64, f64); 8] = [
    (0.0, -6.5e-3),
    (11e3, 0.0),
    (20e3, 1e-3),
    (32e3, 2.8e-3),
    (47e3, 0.0),
    (51e3, -2.8e-3),
    (71e3, -2e-3),
    (84_852.0, 0.0),
];

#[derive(Clone, Copy)]
struct Air {
    temperature: f64,
    pressure: f64,
}

impl Air {
    /// The U.S. Standard Atmosphere of 1976 up to 86 kilometers, and nothing above.
    fn at(altitude: f64) -> Self {
        let altitude = altitude.max(0.0);
        let height = 6_356_766.0 * altitude / (6_356_766.0 + altitude);
        let mut air = Self {
            temperature: 288.15,
            pressure: SEA_LEVEL_PRESSURE,
        };
        if height >= LAYERS[7].0 {
            return Self {
                pressure: 0.0,
                ..air
            };
        }
        for pair in LAYERS.windows(2) {
            let [(bottom, lapse), (top, _)] = [pair[0], pair[1]];
            let thickness = height.min(top) - bottom;
            if thickness <= 0.0 {
                break;
            }
            let Self { temperature, .. } = air;
            air.pressure *= if lapse == 0.0 {
                (-STANDARD_GRAVITY * thickness / (GAS_CONSTANT * temperature)).exp()
            } else {
                (1.0 + lapse * thickness / temperature)
                    .powf(-STANDARD_GRAVITY / (GAS_CONSTANT * lapse))
            };
            air.temperature += lapse * thickness;
        }
        air
    }

    fn sound(self) -> f64 {
        (GAMMA * GAS_CONSTANT * self.temperature).sqrt()
    }

    fn dynamic_pressure(self, mach: f64) -> f64 {
        0.5 * GAMMA * self.pressure * mach * mach
    }
}

/// The thrust of one ramjet of the Delta-glider at full throttle, in newtons, with the
/// "complex" flight model, the default. The formulas are those of `Src/Vessel/DeltaGlider/ScramSubsys.cpp`.
fn ramjet_thrust(mach: f64, air: Air) -> f64 {
    const HOTTEST: f64 = 3200.0;
    const HEATING_VALUE: f64 = 2.0e8;
    const FUEL_LIMIT: f64 = 3.0;
    let heat = GAMMA * GAS_CONSTANT / (GAMMA - 1.0);
    let compression = 1.0 + 0.5 * (GAMMA - 1.0) * mach * mach;
    let diffuser = air.temperature * compression;
    let pressure = air.pressure * compression.powf(GAMMA / (GAMMA - 1.0));
    let recovery = (1.0 - 0.075 * (mach.max(1.0) - 1.0).powf(1.35)).max(0.0);
    let air_flow = 2.7e-4 * recovery * pressure;
    if diffuser >= HOTTEST || air_flow == 0.0 {
        return 0.0;
    }
    let mixture = ((HOTTEST - diffuser) / (HEATING_VALUE / heat - HOTTEST))
        .min(FUEL_LIMIT / air_flow);
    let burner = (mixture * HEATING_VALUE / heat + diffuser) / (1.0 + mixture);
    let exhaust = burner / compression;
    let exhaust_speed = (2.0 * heat * (burner - exhaust)).sqrt();
    let thrust = ((1.0 + mixture) * exhaust_speed - mach * air.sound()) * air_flow;
    thrust.max(0.0)
}

pub fn scramjet() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("Mach number", [0.0, 9.0], 1.0),
        Axis::linear("thrust of one engine, in kN", [0.0, 400.0], 100.0),
    );
    plot.dashed([(0.0, 160.0), (9.0, 160.0)], Color::Neutral);
    plot.label(
        [0.15, 160.0],
        v(0.0, 9.0),
        "one main engine",
        (Anchor::Left, Color::Neutral),
    );
    for (kilometers, place, shift, color) in [
        (15.0, 5.0, v(0.0, 10.0), Color::Orbit),
        (20.0, 6.0, v(0.0, -12.0), Color::Frame),
        (25.0, 5.4, v(-6.0, 6.0), Color::Motion),
        (30.0, 5.2, v(-6.0, 6.0), Color::Other),
    ] {
        let air = Air::at(kilometers * 1e3);
        let thrust = move |mach: f64| ramjet_thrust(mach, air) / 1e3;
        plot.function(thrust, color);
        let anchor = match shift.x {
            0.0 => Anchor::Center,
            _ => Anchor::Right,
        };
        plot.label(
            [place, thrust(place)],
            shift,
            &format!("{kilometers} km"),
            (anchor, color),
        );
    }
    plot.finish()
}

/// The greatest altitude, in meters, at which `value` is at least `least`. It must fall
/// with the altitude above ten kilometers.
fn ceiling(least: f64, value: impl Fn(Air) -> f64) -> Option<f64> {
    let [mut low, mut high] = [0.0, 80e3];
    if value(Air::at(low)) < least {
        return None;
    }
    for _ in 0..40 {
        let middle = f64::midpoint(low, high);
        match value(Air::at(middle)) >= least {
            true => low = middle,
            false => high = middle,
        }
    }
    Some(low)
}

pub fn corridor() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("Mach number", [0.0, 9.0], 1.0),
        Axis::linear("altitude, in km", [0.0, 60.0], 10.0),
    );
    let machs = || steps(0.4, 9.0, 344);
    let curve = |least: f64| {
        machs()
            .filter_map(move |mach| {
                let altitude = ceiling(least, |air| ramjet_thrust(mach, air))?;
                (altitude > 9e3).then_some((mach, altitude / 1e3))
            })
            .collect::<Vec<_>>()
    };
    let limit: Vec<_> = machs()
        .filter_map(|mach| {
            Some((
                mach,
                ceiling(300e3, |air| air.dynamic_pressure(mach))? / 1e3,
            ))
        })
        .collect();
    let below = limit
        .iter()
        .copied()
        .chain([(9.0, 0.0)])
        .map(|(mach, altitude)| plot.at(mach, altitude))
        .collect::<Vec<_>>();
    plot.canvas().fill(below, Color::Motion, 0.12);
    plot.curve(limit, Color::Motion);
    plot.label(
        [5.4, 8.0],
        v(0.0, 0.0),
        "more than 300 kPa: damage",
        (Anchor::Center, Color::Motion),
    );
    for (thrust, color) in [
        (20e3, Color::Faint),
        (50e3, Color::Frame),
        (100e3, Color::Orbit),
    ] {
        plot.curve(curve(thrust), color);
        let at =
            ceiling(thrust, |air| ramjet_thrust(6.0, air)).unwrap_or_default() / 1e3;
        let color = match color {
            Color::Faint => Color::Neutral,
            color => color,
        };
        plot.label(
            [6.0, at],
            v(0.0, 8.0),
            &format!("{:.0} kN", thrust / 1e3),
            (Anchor::Center, color),
        );
    }
    plot.dashed([(7.812, 0.0), (7.812, 60.0)], Color::Neutral);
    plot.label(
        [7.812, 55.0],
        v(-6.0, 0.0),
        "no air gets in",
        (Anchor::Right, Color::Neutral),
    );
    plot.finish()
}

/// How the original decides when to draw an area again.
#[derive(Clone, Copy, PartialEq)]
enum Redraw {
    Always,
    OnRequest,
    OnClick,
    Never,
}

impl Redraw {
    fn look(self) -> (Color, f64) {
        match self {
            Self::Always => (Color::Motion, 0.6),
            Self::OnRequest => (Color::Orbit, 0.55),
            Self::OnClick => (Color::Frame, 0.55),
            Self::Never => (Color::Neutral, 0.6),
        }
    }
}

/// The mouse areas of the Delta-glider's main panel: left, top, right, bottom in pixels, as
/// its subsystems register them.
const AREAS: [([f64; 4], Redraw); 34] = {
    use Redraw::{Always, Never, OnClick, OnRequest};
    [
        ([4.0, 122.0, 57.0, 297.0], Always),
        ([4.0, 304.0, 57.0, 444.0], Always),
        ([4.0, 456.0, 57.0, 558.0], Always),
        ([15.0, 18.0, 122.0, 33.0], OnRequest),
        ([23.0, 69.0, 63.0, 113.0], OnClick),
        ([100.0, 69.0, 140.0, 113.0], OnClick),
        ([90.0, 149.0, 155.0, 273.0], OnClick),
        ([87.0, 299.0, 107.0, 359.0], Always),
        ([138.0, 299.0, 158.0, 359.0], OnRequest),
        ([93.0, 373.0, 125.0, 572.0], OnRequest),
        ([173.0, 100.0, 198.0, 323.0], OnRequest),
        ([521.0, 100.0, 546.0, 323.0], OnRequest),
        ([224.0, 359.0, 494.0, 377.0], Never),
        ([736.0, 100.0, 761.0, 323.0], OnRequest),
        ([1084.0, 100.0, 1109.0, 323.0], OnRequest),
        ([787.0, 359.0, 1057.0, 377.0], Never),
        ([203.0, 426.0, 243.0, 470.0], OnClick),
        ([285.0, 433.0, 320.0, 477.0], OnClick),
        ([280.0, 502.0, 324.0, 537.0], OnClick),
        ([356.0, 426.0, 396.0, 470.0], OnClick),
        ([436.0, 434.0, 452.0, 478.0], OnClick),
        ([423.0, 513.0, 467.0, 529.0], OnClick),
        ([491.0, 415.0, 533.0, 440.0], OnClick),
        ([486.0, 442.0, 543.0, 466.0], Always),
        ([484.0, 491.0, 528.0, 507.0], OnClick),
        ([532.0, 492.0, 546.0, 506.0], Never),
        ([487.0, 520.0, 541.0, 544.0], OnClick),
        ([1071.0, 6.0, 1098.0, 32.0], Always),
        ([1124.0, 62.0, 1272.0, 110.0], OnRequest),
        ([1221.0, 359.0, 1260.0, 473.0], OnRequest),
        ([1151.0, 369.0, 1193.0, 450.0], OnClick),
        ([1129.0, 496.0, 1155.0, 548.0], OnClick),
        ([1171.0, 496.0, 1197.0, 548.0], OnClick),
        ([1221.0, 494.0, 1273.0, 557.0], Always),
    ]
};

/// Screens and instruments that only show something. Their corners come from the panel's
/// mesh, `dg_2dpanel0.msh`, and from the files of the instruments.
const SHOWN: [[f64; 4]; 6] = [
    [216.0, 63.0, 504.0, 351.0],
    [778.0, 63.0, 1066.0, 351.0],
    [828.0, 396.0, 1094.0, 562.0],
    [1137.0, 155.0, 1262.0, 290.0],
    [571.0, 252.0, 615.0, 370.0],
    [660.0, 252.0, 704.0, 370.0],
];

pub fn panel_areas() -> Canvas {
    let [width, height] = [1280.0, 572.0];
    let scale = 440.0 / width;
    let mut c = Canvas::new(v(0.0, -80.0), v(width, height + 80.0), scale);
    c.fill(rectangle(DVec2::ZERO, v(width, height)), Color::Faint, 0.35);
    let corners = |[left, top, right, bottom]: [f64; 4]| {
        rectangle(v(left, height - bottom), v(right, height - top))
    };
    for shown in SHOWN {
        c.fill(corners(shown), Color::Glass, 0.8);
    }
    // The horizon and the compass lie behind round windows of the panel. The size of the upper
    // window is an estimate.
    for (y, radius) in [(150.0, 90.0), (473.0, 60.5)] {
        c.disc(v(641.0, height - y), radius, Color::Glass);
    }
    for (area, redraw) in AREAS {
        let (color, opacity) = redraw.look();
        c.fill(corners(area), color, opacity);
    }
    for (x, (color, opacity), text) in [
        (0.0, Redraw::Always.look(), "in every frame"),
        (290.0, Redraw::OnRequest.look(), "on request"),
        (520.0, Redraw::OnClick.look(), "after a click"),
        (785.0, Redraw::Never.look(), "never"),
        (945.0, (Color::Glass, 0.8), "display, no mouse"),
    ] {
        c.fill(rectangle(v(x, -58.0), v(x + 34.0, -30.0)), color, opacity);
        c.note(v(x + 46.0, -44.0), text, Anchor::Left, Color::Neutral);
    }
    c
}

pub fn atlas() -> Canvas {
    let mut c = Canvas::points(440.0, 228.0);
    heading(&mut c, v(105.0, 216.0), "texture");
    heading(&mut c, v(330.0, 216.0), "on the panel");
    c.panel(v(20.0, 26.0), v(190.0, 202.0), Color::Paper, Color::Neutral);
    c.panel(
        v(230.0, 26.0),
        v(430.0, 202.0),
        Color::Paper,
        Color::Neutral,
    );
    // A tape with numbers, higher than the window that shows a part of it.
    let [bottom, spacing] = [46.0, 20.0];
    let [from, to] = [55.0, 97.0];
    c.fill(rectangle(v(42.0, 34.0), v(82.0, 194.0)), Color::Glass, 1.0);
    c.fill(rectangle(v(270.0, from), v(310.0, to)), Color::Glass, 1.0);
    for i in 0..8 {
        let y = bottom + spacing * f64::from(i);
        let shown = (from + 5.0..to - 5.0).contains(&y);
        for x in [Some(62.0), shown.then_some(290.0)].into_iter().flatten() {
            c.text(
                v(x, y),
                &(10 * i).to_string(),
                Text {
                    color: Color::Phosphor,
                    font: Font::Mono,
                    size: 10.0,
                    ..Text::default()
                },
            );
        }
    }
    for y in [from, to] {
        c.line(v(38.0, y), v(86.0, y), Color::Motion);
        c.dashed(v(86.0, y), v(266.0, y), Color::Motion);
    }
    // The two positions of a switch, and a lamp, dark and lit.
    for (x, up, lamp) in [
        (110.0, true, Color::Faint),
        (150.0, false, Color::Amber),
        (350.0, false, Color::Amber),
    ] {
        switch(&mut c, v(x, 150.0), up);
        c.panel(v(x, 116.0), v(x + 26.0, 136.0), lamp, Color::Neutral);
    }
    for y in [126.0, 170.0] {
        c.dashed(v(178.0, y), v(348.0, y), Color::Orbit);
    }
    c.note(
        v(220.0, 9.0),
        "The corners on the panel stay; their texture coordinates move.",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

/// A toggle switch with its lower left corner at `corner`.
fn switch(c: &mut Canvas, corner: DVec2, up: bool) {
    c.panel(corner, corner + v(26.0, 40.0), Color::Faint, Color::Neutral);
    let middle = corner + v(13.0, 20.0);
    let tip = middle + v(0.0, if up { 13.0 } else { -13.0 });
    c.disc(middle, 5.0, Color::Neutral);
    c.stroke([middle, tip], Color::Neutral, 5.0, "");
    c.disc(tip, 4.0, Color::Motion);
}

/// Where the pilot of the Delta-glider has the eye, as height and distance to the front.
const EYE: DVec2 = v(6.782, 1.467);

pub fn pick() -> Canvas {
    let mut c = Canvas::new(v(6.62, 0.93), v(0.92, 0.66), 478.0);
    eye(&mut c, EYE);
    // The row of buttons below an MFD, and the screen above it, from MfdSubsys.cpp.
    let button = [v(7.2238, 1.0745), v(7.218, 1.0587)];
    let screen = [v(7.29, 1.3), v(7.226, 1.0875)];
    let panel = [v(7.33, 1.42), v(7.3, 1.33), v(7.215, 1.04), v(7.16, 0.95)];
    c.stroke(panel, Color::Neutral, 1.4, "");
    c.stroke(screen, Color::Glass, 5.0, "");
    c.stroke(button, Color::Motion, 6.0, "");
    c.note(v(7.315, 1.2), "screen", Anchor::Left, Color::Neutral);
    c.note(
        v(7.245, 1.062),
        "a row of buttons:",
        Anchor::Left,
        Color::Motion,
    );
    c.note(
        v(7.245, 1.033),
        "quadrilateral",
        Anchor::Left,
        Color::Motion,
    );
    let hit = button[0].midpoint(button[1]);
    c.arrow(EYE, hit, Color::Orbit);
    c.label(
        EYE.lerp(hit, 0.45) + v(-0.025, -0.02),
        "ray",
        Anchor::Right,
        Color::Orbit,
    );
    // A knob with a sphere around it.
    let knob = v(7.06, 0.99);
    c.circle(knob, 0.035, Color::Frame);
    c.disc(knob, 0.012, Color::Frame);
    c.note(
        v(7.0, 0.985),
        "a lever: sphere",
        Anchor::Right,
        Color::Frame,
    );
    c.note(EYE + v(0.0, 0.055), "eye", Anchor::Center, Color::Neutral);
    c
}

fn eye(c: &mut Canvas, at: DVec2) {
    let size = c.pt(14.0);
    let lid = |sign: f64| {
        [
            at + v(-0.7, 0.0) * size,
            at + v(0.1, 0.62 * sign) * size,
            at + v(1.0, 0.05 * sign) * size,
        ]
    };
    c.stroke(lid(1.0), Color::Neutral, 1.4, "");
    c.stroke(lid(-1.0), Color::Neutral, 1.4, "");
    c.disc(at + v(0.45, 0.0) * size, 0.28 * size, Color::Neutral);
}

pub fn glass() -> Canvas {
    let mut c = Canvas::new(v(-0.075, -0.205), v(0.9, 0.42), 490.0);
    // Distances from the eye to the glass, and the height of the glass, in meters.
    let [distance, half] = [7.09 - EYE.x, 0.075];
    eye(&mut c, DVec2::ZERO);
    c.stroke(
        [v(distance, -half), v(distance, half)],
        Color::Orbit,
        3.0,
        "",
    );
    c.dimension(
        v(distance + 0.035, -half),
        v(distance + 0.035, half),
        "15 cm",
        Color::Orbit,
    );
    c.dimension(v(0.0, -0.13), v(distance, -0.13), "31 cm", Color::Neutral);
    for sign in [1.0, -1.0] {
        c.dashed(DVec2::ZERO, v(distance, half * sign) * 1.9, Color::Faint);
    }
    c.note(v(0.1, 0.0), "27°", Anchor::Left, Color::Neutral);
    // Two eye positions look along the same direction and see the mark at the same star.
    let direction = unit(0.09);
    for (start, color) in [(v(0.0, 0.0), Color::Motion), (v(0.0, 0.045), Color::Frame)]
    {
        let end = start + direction * 0.72;
        let on_glass = start + direction * (distance / direction.x);
        c.arrow(start, end, color);
        c.dot(on_glass, color);
    }
    c.note(
        v(0.6, 0.155),
        "both rays go to the same star",
        Anchor::Center,
        Color::Neutral,
    );
    c.note(v(distance, 0.108), "glass", Anchor::Center, Color::Orbit);
    c
}

pub fn pods() -> Canvas {
    let mut c = Canvas::points(440.0, 190.0);
    for (i, (angle, name, use_)) in [
        (0.0, "0°", "brake"),
        (FRAC_PI_2, "90°", "hover"),
        (PI, "180°", "push"),
    ]
    .into_iter()
    .enumerate()
    {
        let center = v(75.0 + 145.0 * i as f64, 105.0);
        heading(&mut c, center + v(0.0, 72.0), name);
        // The skeleton with its containers, seen from the left: the nose is on the right.
        c.panel(
            center + v(-58.0, -7.0),
            center + v(50.0, 9.0),
            Color::Faint,
            Color::Neutral,
        );
        for x in [-52.0, -18.0, 14.0] {
            c.panel(
                center + v(x, -16.0),
                center + v(x + 29.0, 12.0),
                Color::Paper,
                Color::Neutral,
            );
        }
        c.fill(
            [v(50.0, 9.0), v(64.0, 4.0), v(64.0, -4.0), v(50.0, -7.0)]
                .map(|p| center + p),
            Color::Neutral,
            1.0,
        );
        // The original tilts the thrust from backward (0) over upward to forward.
        let thrust = v(-angle.cos(), angle.sin());
        let pod = center + v(0.0, 2.0);
        c.stroke(
            [pod - thrust * 13.0, pod + thrust * 13.0],
            Color::Neutral,
            10.0,
            "",
        );
        c.arrow(pod, pod + thrust * 48.0, Color::Motion);
        c.fill(
            [
                pod - thrust * 13.0 + thrust.perp() * 4.0,
                pod - thrust * 38.0,
                pod - thrust * 13.0 - thrust.perp() * 4.0,
            ],
            Color::Amber,
            0.7,
        );
        c.label(center - v(0.0, 58.0), use_, Anchor::Center, Color::Motion);
    }
    c.note(
        v(220.0, 16.0),
        "one of the two pods; the arrow is its force on the ship",
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn lift_with_cargo() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("containers of 20 tonnes", [0.0, 6.0], 1.0),
        Axis::linear("acceleration, in m/s²", [0.0, 30.0], 5.0),
    );
    // From ShuttleA.h: skeleton, main tank and small tank, in kilograms, and newtons.
    let mass = |containers: f64| 13_000.0 + 71_500.0 + 2_700.0 + containers * 20_000.0;
    let [hover, pods] = [1_489_950.0, 770_000.0];
    plot.function(|n| (hover + pods) / mass(n), Color::Motion);
    plot.function(|n| hover / mass(n), Color::Orbit);
    plot.label(
        [1.0, (hover + pods) / mass(1.0)],
        v(6.0, 8.0),
        "hover engines and pods",
        (Anchor::Left, Color::Motion),
    );
    plot.label(
        [1.6, hover / mass(1.6)],
        v(6.0, 8.0),
        "hover engines",
        (Anchor::Left, Color::Orbit),
    );
    for name in ["Earth", "Mars", "Moon"] {
        let body = find(name).expect("a body of the catalogue");
        let gravity = body.mu() / (body.radius * body.radius);
        plot.dashed([(0.0, gravity), (6.0, gravity)], Color::Frame);
        plot.label(
            [0.1, gravity],
            v(0.0, 8.0),
            &format!(
                "gravity on {}",
                if name == "Mars" {
                    name.to_owned()
                } else {
                    format!("the {name}")
                }
            ),
            (Anchor::Left, Color::Frame),
        );
    }
    plot.finish()
}

/// The numbers of `Src/Vessel/Atlantis/Atlantis/Atlantis.h`, in kilograms, newtons and
/// meters per second.
mod atlantis {
    pub const ORBITER: f64 = 77_564.3 + 11_284.23 + 2_162.622;
    pub const TANK: f64 = 29_937.0;
    pub const TANK_PROPELLANT: f64 = 624_252.0 + 104_463.23;
    pub const BOOSTERS: f64 = 2.0 * 87_603.65;
    pub const BOOSTER_PROPELLANT: f64 = 2.0 * 501_673.161;
    pub const MAIN_THRUST: f64 = 3.0 * 2_170_732.15;
    pub const BOOSTER_THRUST: f64 = 2.0 * 1.41e7;
    pub const MAIN_EXHAUST: [f64; 2] = [453.0 * 9.80665, 363.0 * 9.80665];
    pub const BOOSTER_EXHAUST: [f64; 2] = [2638.89, 2368.79];
    /// The thrust of the boosters, as a part of the greatest, over the seconds of flight.
    pub const BOOSTER_PROFILE: [(f64, f64); 9] = [
        (0.0, 0.9153),
        (8.0, 0.9772),
        (22.0, 1.0),
        (50.0, 0.7329),
        (78.0, 0.8306),
        (110.0, 0.5375),
        (117.0, 0.1954),
        (126.0, 0.05),
        (135.0, 0.0),
    ];
    pub const MAIN_PROFILE: [(f64, f64); 5] = [
        (0.0, 1.0),
        (35.0, 1.0),
        (42.0, 0.67),
        (70.0, 0.67),
        (77.0, 1.0),
    ];
    /// The pitch that the ascent autopilot wants, in degrees.
    pub const PITCH_PROFILE: [(f64, f64); 20] = [
        (0.0, 90.0),
        (5.0, 90.0),
        (10.0, 85.8),
        (20.0, 76.8),
        (30.0, 69.3),
        (40.0, 62.8),
        (50.0, 56.8),
        (60.0, 51.8),
        (70.0, 47.5),
        (80.0, 42.7),
        (90.0, 38.3),
        (100.0, 34.8),
        (120.0, 28.6),
        (140.0, 22.7),
        (164.0, 17.0),
        (195.0, 12.3),
        (250.0, 7.2),
        (300.0, 3.8),
        (420.0, -1.0),
        (530.0, -5.0),
    ];
    pub const SEPARATION: f64 = 126.0;
    pub const ROLL_UPRIGHT: f64 = 345.0;
}

fn interpolate(table: &[(f64, f64)], at: f64) -> f64 {
    let after = table.partition_point(|&(x, _)| x <= at);
    match (
        after.checked_sub(1).and_then(|i| table.get(i)),
        table.get(after),
    ) {
        (Some(&(x0, y0)), Some(&(x1, y1))) => y0 + (y1 - y0) * (at - x0) / (x1 - x0),
        (Some(&(_, y)), None) | (None, Some(&(_, y))) => y,
        (None, None) => 0.0,
    }
}

/// The parts of the shuttle that share one center of mass. Positions are in the orbiter's
/// frame: forward (z) and up (y), in meters. They follow from the docking ports that join
/// the parts.
#[derive(Clone, Copy)]
struct Stack {
    tank_propellant: f64,
    boosters: f64,
}

/// Where the parts are, as (z, y).
const TANK_CENTER: DVec2 = v(13.615, -7.98);
const BOOSTER_CENTER: DVec2 = v(2.215, -7.98);
const BOOSTER_NOZZLE: DVec2 = v(-18.185, -7.98);
const MAIN_NOZZLES: DVec2 = v(-12.5, (2.0 * -0.37 + 2.7) / 3.0);
/// The boosters push a little downward, seen from the orbiter: 2.3 degrees.
const BOOSTER_TILT: f64 = 2.3 * PI / 180.0;

impl Stack {
    fn mass(self) -> f64 {
        atlantis::ORBITER + atlantis::TANK + self.tank_propellant + self.boosters
    }

    fn center(self) -> DVec2 {
        (TANK_CENTER * (atlantis::TANK + self.tank_propellant)
            + BOOSTER_CENTER * self.boosters)
            / self.mass()
    }

    /// The angle, toward the tank, at which the main engines must push so that the whole
    /// stack does not turn.
    fn tilt(self, main: f64, boosters: f64) -> f64 {
        let center = self.center();
        let torque = boosters * (BOOSTER_NOZZLE - center).perp_dot(unit(-BOOSTER_TILT));
        let arm = MAIN_NOZZLES - center;
        // |arm| main sin(angle between arm and force) balances the boosters.
        let balance = (-torque / (main * arm.length())).clamp(-1.0, 1.0).asin();
        let along_arm = (-arm).to_angle();
        -(along_arm - balance)
    }
}

#[derive(Clone, Copy)]
struct Moment {
    time: f64,
    altitude: f64,
    /// Thrust per mass: what the crew feels.
    felt: f64,
}

/// Follows the shuttle eastward from the ground in a plane, without air resistance, until its
/// orbit would reach 350 kilometers or it falls back to the sea.
fn ascend(with_tilt: bool) -> Vec<Moment> {
    use atlantis::*;
    const STEP: f64 = 0.05;
    let earth = find("Earth").expect("a body of the catalogue");
    let mu = earth.mu();
    let mut position = v(0.0, earth.radius);
    let mut velocity = v(408.0, 0.0);
    let mut stack = Stack {
        tank_propellant: TANK_PROPELLANT,
        boosters: BOOSTERS + BOOSTER_PROPELLANT,
    };
    let mut time = 0.0;
    let mut moments = Vec::new();
    loop {
        let distance = position.length();
        let up = position / distance;
        let east = -up.perp();
        let pressure = Air::at(distance - earth.radius).pressure / SEA_LEVEL_PRESSURE;
        let at_pressure =
            |[vacuum, sea]: [f64; 2]| 1.0 - (1.0 - sea / vacuum) * pressure;
        let boosting = time < SEPARATION;
        if !boosting {
            stack.boosters = 0.0;
        }
        let booster_level = match boosting {
            true => interpolate(&BOOSTER_PROFILE, time),
            false => 0.0,
        };
        // Late in the flight the engines are throttled to three times the weight.
        let level = match time > 400.0 {
            true => (29.5 * stack.mass() / MAIN_THRUST).min(1.0),
            false => interpolate(&MAIN_PROFILE, time),
        };
        let main = MAIN_THRUST * level * at_pressure(MAIN_EXHAUST);
        let boosters = BOOSTER_THRUST * booster_level * at_pressure(BOOSTER_EXHAUST);
        let tilt = stack.tilt(main, boosters);
        let thrust = unit(-tilt) * main + unit(-BOOSTER_TILT) * boosters;
        // The shuttle flies head down, so that a push toward the tank is a push upward; after
        // it has rolled, the autopilot raises the nose by twice 15.1 degrees.
        let offset = match (with_tilt, time < ROLL_UPRIGHT) {
            (false, _) => 0.0,
            (true, true) => -thrust.to_angle(),
            (true, false) => 30.2_f64.to_radians() + thrust.to_angle(),
        };
        let pitch = interpolate(&PITCH_PROFILE, time).to_radians() + offset;
        let felt = thrust.length() / stack.mass();
        moments.push(Moment {
            time,
            altitude: distance - earth.radius,
            felt,
        });
        let acceleration = (east * pitch.cos() + up * pitch.sin()) * felt
            - up * mu / (distance * distance);
        velocity += acceleration * STEP;
        position += velocity * STEP;
        stack.tank_propellant -= MAIN_THRUST * level / MAIN_EXHAUST[0] * STEP;
        stack.boosters -= BOOSTER_THRUST * booster_level / BOOSTER_EXHAUST[0] * STEP;
        time += STEP;

        let momentum = position.perp_dot(velocity).abs();
        let energy = velocity.length_squared() / 2.0 - mu / position.length();
        let eccentricity = (1.0 + 2.0 * energy * (momentum / mu).powi(2))
            .max(0.0)
            .sqrt();
        let apoapsis = momentum * momentum / mu / (1.0 - eccentricity) - earth.radius;
        if apoapsis >= 350e3
            || stack.tank_propellant <= 0.0
            || position.length() < earth.radius
        {
            return moments;
        }
    }
}

pub fn shuttle_masses() -> Canvas {
    use atlantis::*;
    let mut c = Canvas::points(440.0, 172.0);
    let parts = [
        (
            "booster propellant",
            BOOSTER_PROPELLANT,
            Color::Motion,
            0.55,
        ),
        ("empty boosters", BOOSTERS, Color::Neutral, 0.6),
        ("tank propellant", TANK_PROPELLANT, Color::Orbit, 0.5),
        ("empty tank", TANK, Color::Amber, 0.7),
        ("orbiter", ORBITER, Color::Frame, 0.6),
    ];
    let total: f64 = parts.iter().map(|part| part.1).sum();
    let scale = 420.0 / total;
    let mut x = 10.0;
    for (name, mass, color, opacity) in parts {
        let width = mass * scale;
        c.fill(rectangle(v(x, 112.0), v(x + width, 150.0)), color, opacity);
        if width > 120.0 {
            let middle = x + width / 2.0;
            c.note(v(middle, 136.0), name, Anchor::Center, Color::Neutral);
            c.note(
                v(middle, 122.0),
                &format!("{:.0} t", mass / 1e3),
                Anchor::Center,
                Color::Neutral,
            );
        }
        x += width;
    }
    // The small parts have their names below, with a line to them.
    let boosters_end = 10.0 + (BOOSTER_PROPELLANT + BOOSTERS / 2.0) * scale;
    let orbiter_start = 430.0 - (ORBITER / 2.0) * scale;
    let tank_middle = 430.0 - (ORBITER + TANK / 2.0) * scale;
    for (at, place, anchor, text) in [
        (
            boosters_end,
            v(boosters_end, 88.0),
            Anchor::Center,
            format!("empty boosters: {:.0} t", BOOSTERS / 1e3),
        ),
        (
            tank_middle,
            v(tank_middle - 8.0, 66.0),
            Anchor::Right,
            format!("empty tank: {:.0} t", TANK / 1e3),
        ),
        (
            orbiter_start,
            v(430.0, 44.0),
            Anchor::Right,
            format!("orbiter with its own propellant: {:.0} t", ORBITER / 1e3),
        ),
    ] {
        c.line(v(at, 112.0), v(at, place.y + 8.0), Color::Neutral);
        c.note(place, &text, anchor, Color::Neutral);
    }
    c.dimension(v(10.0, 160.0), v(430.0, 160.0), "", Color::Neutral);
    c.label(
        v(220.0, 16.0),
        &format!("{:.0} tonnes on the launch pad", total / 1e3),
        Anchor::Center,
        Color::Neutral,
    );
    c
}

pub fn shuttle_balance() -> Canvas {
    use atlantis::*;
    let mut c = Canvas::new(v(-25.5, -13.0), v(65.0, 29.0), 6.75);
    // The tank and the orbiter, both seen from the left with their noses to the right.
    let tank = |x: f64| {
        let end = 24.0;
        let half = 4.2;
        match x {
            x if x > 12.0 => half * (1.0 - ((x - 12.0) / (end - 12.0)).powi(2)).sqrt(),
            x if x < -20.0 => {
                half * (1.0 - ((-20.0 - x) / 3.0).powi(2)).max(0.0).sqrt()
            }
            _ => half,
        }
    };
    let outline = |sign: f64| {
        steps(-23.0, 24.0, 120).map(move |x| TANK_CENTER + v(x, sign * tank(x)))
    };
    c.area(
        outline(1.0).chain(outline(-1.0).collect::<Vec<_>>().into_iter().rev()),
        Color::Amber,
    );
    ship_side(&mut c, v(2.5, 1.2), 0.0, 235.0, Color::Neutral);
    let full = Stack {
        tank_propellant: 540e3,
        boosters: 0.0,
    };
    let empty = Stack {
        tank_propellant: 0.0,
        boosters: 0.0,
    };
    for (stack, color, text, place, lift) in [
        (
            full,
            Color::Orbit,
            "center of mass, 140 s after launch",
            full.center() + v(1.2, 1.2),
            0.7,
        ),
        (
            empty,
            Color::Motion,
            "with an empty tank",
            v(13.0, -2.6),
            -0.9,
        ),
    ] {
        let center = stack.center();
        let thrust = unit(-stack.tilt(MAIN_THRUST, 0.0));
        c.dashed(MAIN_NOZZLES, center + thrust * 9.0, color);
        c.dot(center, color);
        let tail = MAIN_NOZZLES - thrust * 9.0;
        c.arrow(tail, MAIN_NOZZLES, color);
        c.note(place, text, Anchor::Left, color);
        c.note(
            tail + v(-0.4, lift),
            &format!("{:.0}°", -thrust.to_angle().to_degrees()),
            Anchor::Right,
            color,
        );
    }
    c.dashed(MAIN_NOZZLES - v(6.0, 0.0), MAIN_NOZZLES, Color::Faint);
    c
}

pub fn shuttle_ascent() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("seconds after launch", [0.0, 500.0], 100.0),
        Axis::linear("altitude, in km", [0.0, 160.0], 40.0),
    );
    for (with_tilt, color) in [(false, Color::Motion), (true, Color::Orbit)] {
        let path = ascend(with_tilt);
        plot.curve(
            path.iter()
                .step_by(20)
                .map(|m| (m.time, (m.altitude / 1e3).max(0.0))),
            color,
        );
        if let Some(end) = path.last() {
            plot.dot(end.time, (end.altitude / 1e3).max(0.0), color);
        }
    }
    plot.dashed([(126.0, 0.0), (126.0, 160.0)], Color::Faint);
    let note = |plot: &mut Plot, at: [f64; 2], text: &str, color: Color| {
        plot.label(at, DVec2::ZERO, text, (Anchor::Left, color));
    };
    note(
        &mut plot,
        [132.0, 150.0],
        "the boosters fall off",
        Color::Neutral,
    );
    note(
        &mut plot,
        [150.0, 132.0],
        "thrust through the center of mass",
        Color::Orbit,
    );
    note(
        &mut plot,
        [180.0, 40.0],
        "thrust along the ship's axis",
        Color::Motion,
    );
    plot.finish()
}

pub fn shuttle_acceleration() -> Canvas {
    let mut plot = Plot::new(
        Axis::linear("seconds after launch", [0.0, 500.0], 100.0),
        Axis::linear("felt acceleration, in units of 𝑔", [0.0, 3.5], 0.5),
    );
    let path = ascend(true);
    plot.curve(
        path.iter()
            .step_by(20)
            .map(|m| (m.time, m.felt / STANDARD_GRAVITY)),
        Color::Motion,
    );
    let at = |time: f64| {
        path.iter()
            .find(|m| m.time >= time)
            .map_or(0.0, |m| m.felt / STANDARD_GRAVITY)
    };
    let color = (Anchor::Center, Color::Neutral);
    for (time, shift, text) in [
        (55.0, v(2.0, -16.0), "throttled"),
        (135.0, v(18.0, -14.0), "without boosters"),
        (300.0, v(-46.0, 14.0), "the tank empties"),
        (455.0, v(-20.0, 11.0), "the 3-𝑔 limit"),
    ] {
        plot.label([time, at(time)], shift, text, color);
    }
    plot.dashed([(0.0, 1.0), (500.0, 1.0)], Color::Faint);
    if let Some(end) = path.last() {
        plot.dot(end.time, end.felt / STANDARD_GRAVITY, Color::Motion);
    }
    plot.finish()
}
