//! The Map MFD and the large map: the ground below the ships, drawn flat.
//!
//! Port of: Src/Orbiter/MfdMap.cpp, Src/Orbiter/VectorMap.cpp
//! Not ported: the sets of markers in `Config/<Body>/Marker`
//!
//! On the map a degree of longitude is everywhere as long as a degree of latitude.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::{DVec2, DVec3};

use super::{CELL, GREEN, SIDE, WHITE, YELLOW, page, write};
use crate::atlas::{Atlas, Outlines};
use crate::frames::Place;
use crate::ground_track::{Track, circle_around, horizon_angle, terminator};
use crate::sketch::{Align, Ink, Sketch};
use crate::stations::Fix;
use crate::units::Distance;

// ANCHOR: show
/// What is on the map. C++: the `DISP_` flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Show {
    /// The line for the orbit of the ship and of the target.
    pub orbit: OrbitLine,
    /// How far one sees from the ships.
    pub horizon: bool,
    /// Where the night begins.
    pub night: Night,
    /// Lines every thirty degrees.
    pub grid: bool,
    /// The borders of land and sea.
    pub coasts: bool,
    /// The edges of craters and mountains.
    pub contours: bool,
    /// Bases.
    pub bases: bool,
    /// Radio beacons.
    pub beacons: bool,
    /// Moons.
    pub moons: bool,
}

/// How an orbit is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrbitLine {
    /// Not at all.
    Off,
    /// As the places below it, while the body turns.
    Track,
    /// As the circle in which its plane cuts the body now.
    Plane,
}

/// How the border between day and night is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Night {
    /// Not at all.
    Off,
    /// As a line.
    Line,
    /// The day is a little brighter.
    Shade,
    /// As a line and as an area.
    Both,
}

/// C++: `dispflag_default`.
impl Default for Show {
    fn default() -> Self {
        Self {
            orbit: OrbitLine::Track,
            horizon: true,
            night: Night::Both,
            grid: true,
            coasts: true,
            contours: true,
            bases: true,
            beacons: false,
            moons: false,
        }
    }
}

impl Show {
    /// How many settings there are.
    pub const COUNT: usize = 9;

    /// Reads the number behind `DISP` in a scenario.
    pub fn from_flags(flags: u32) -> Self {
        let has = |flag: u32| flags & flag != 0;
        Self {
            orbit: if has(0x0800) {
                OrbitLine::Track
            } else if has(0x0400) {
                OrbitLine::Plane
            } else {
                OrbitLine::Off
            },
            horizon: has(0x0020),
            night: match (has(0x4000), has(0x8000)) {
                (false, false) => Night::Off,
                (true, false) => Night::Line,
                (false, true) => Night::Shade,
                (true, true) => Night::Both,
            },
            grid: has(0x0001),
            coasts: has(0x0002),
            contours: has(0x0004),
            bases: has(0x0080),
            beacons: has(0x0040),
            moons: has(0x0100),
        }
    }

    /// The number for a scenario. It contains three things that are always on the map here:
    /// ships, the own orbit and the one of the target.
    pub fn flags(self) -> u32 {
        let orbit = match self.orbit {
            OrbitLine::Track => 0x0800,
            OrbitLine::Plane => 0x0400,
            OrbitLine::Off => 0,
        };
        let night = match self.night {
            Night::Off => 0,
            Night::Line => 0x4000,
            Night::Shade => 0x8000,
            Night::Both => 0xc000,
        };
        let others = [
            (self.horizon, 0x0020),
            (self.grid, 0x0001),
            (self.coasts, 0x0002),
            (self.contours, 0x0004),
            (self.bases, 0x0080),
            (self.beacons, 0x0040),
            (self.moons, 0x0100),
        ];
        let others = others.into_iter().filter(|(is_on, _)| *is_on);
        0x3008 | orbit | night | others.map(|(_, flag)| flag).sum::<u32>()
    }

    /// Changes the setting in a line of the list. C++: `Instrument_Map::ToggleDispParam`.
    pub fn change(&mut self, line: usize) {
        let flag = match line {
            0 => {
                self.orbit = match self.orbit {
                    OrbitLine::Track => OrbitLine::Plane,
                    OrbitLine::Plane => OrbitLine::Off,
                    OrbitLine::Off => OrbitLine::Track,
                };
                return;
            }
            2 => {
                self.night = match self.night {
                    Night::Off => Night::Line,
                    Night::Line => Night::Shade,
                    Night::Shade => Night::Both,
                    Night::Both => Night::Off,
                };
                return;
            }
            1 => &mut self.horizon,
            3 => &mut self.grid,
            4 => &mut self.coasts,
            5 => &mut self.contours,
            6 => &mut self.bases,
            7 => &mut self.beacons,
            _ => &mut self.moons,
        };
        *flag = !*flag;
    }

    /// The names and the values, as they are in the list.
    fn lines(self) -> [(&'static str, &'static str); Self::COUNT] {
        let on = |flag| if flag { "ON" } else { "OFF" };
        let orbit = match self.orbit {
            OrbitLine::Off => "OFF",
            OrbitLine::Track => "Groundtrack",
            OrbitLine::Plane => "Orbit plane",
        };
        let night = match self.night {
            Night::Off => "OFF",
            Night::Line => "Line",
            Night::Shade => "Shading",
            Night::Both => "Line+shading",
        };
        [
            ("Orbit lines", orbit),
            ("Horizon lines", on(self.horizon)),
            ("Terminator", night),
            ("Grid lines", on(self.grid)),
            ("Coastlines", on(self.coasts)),
            ("Contour lines", on(self.contours)),
            ("Base markers", on(self.bases)),
            ("Navaid markers", on(self.beacons)),
            ("Natural satellites", on(self.moons)),
        ]
    }
}

/// Draws the list of all settings. C++: `Instrument_Map::UpdateDraw_Dispprm`.
pub fn settings(show: Show, selected: usize) -> Sketch {
    let mut sketch = page("Map: Display parameters");
    sketch.ink = WHITE[0];
    for ((name, value), row) in show.lines().into_iter().zip(0..) {
        let row = 3.0 + f64::from(row);
        write(&mut sketch, [2.5, row], Align::Begin, name);
        write(&mut sketch, [23.0, row], Align::Begin, value);
    }
    let row = (0..)
        .nth(selected)
        .map_or(3.0, |row: i32| 3.0 + f64::from(row));
    let corner = |x: f64, y: f64| DVec2::new(x, y * CELL.y);
    let [left, right] = [2.0 * CELL.x, SIDE - 2.0 * CELL.x];
    sketch.outline([
        corner(left, row),
        corner(right, row),
        corner(right, row + 1.0),
        corner(left, row + 1.0),
    ]);
    sketch
}
// ANCHOR_END: show

// ANCHOR: facts
/// What the instrument has to know.
#[derive(Clone, Debug, PartialEq)]
pub struct Facts<'a> {
    /// The name of the body.
    pub name: &'a str,
    /// Its mean radius, in meters.
    pub radius: f64,
    /// Its maps.
    pub atlas: Option<&'a Atlas>,
    /// The place that has the Sun in its zenith.
    pub sun: Place,
    /// The bases.
    pub bases: Vec<Mark<'a>>,
    /// The beacons.
    pub beacons: Vec<Mark<'a>>,
    /// The moons.
    pub moons: Vec<Mark<'a>>,
    /// The other ships near the body.
    pub ships: Vec<Mark<'a>>,
    /// The ship of the pilot, if there is one.
    pub own: Option<Traveler<'a>>,
    /// What the pilot has chosen.
    pub target: Option<Target<'a>>,
}

/// Something with a name at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark<'a> {
    /// Its name.
    pub name: &'a str,
    /// The place, or the one below it.
    pub place: Place,
}

/// Something that moves around the body.
#[derive(Clone, Debug, PartialEq)]
pub struct Traveler<'a> {
    /// Where it is.
    pub at: Mark<'a>,
    /// In which direction it moves over the ground, in radians.
    pub course: Option<f64>,
    /// Where it has been.
    pub past: Vec<Place>,
    /// Where it will be.
    pub track: Track,
    /// The pole of its orbit, in the axes of the body.
    pub pole: Option<DVec3>,
}

/// What the pilot has chosen as the target.
#[derive(Clone, Debug, PartialEq)]
pub enum Target<'a> {
    /// A base, and the way to it.
    Base(Mark<'a>, Fix),
    /// A ship or a moon.
    Traveler(Traveler<'a>),
}
// ANCHOR_END: facts

// ANCHOR: view
/// The part of the map that is on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// The longitude and the latitude of its middle, in radians.
    pub center: [f64; 2],
    /// How much larger it is than the whole map: 1, 2, 4 and so on.
    pub zoom: f64,
    /// The width and the height of the screen.
    pub screen: DVec2,
}

/// The whole map on the screen of an instrument.
impl Default for View {
    fn default() -> Self {
        Self {
            center: [0.0; 2],
            zoom: 1.0,
            screen: DVec2::splat(SIDE),
        }
    }
}

impl View {
    /// The largest zoom.
    pub const LARGEST: f64 = 128.0;

    // ANCHOR: scale
    /// Units of the screen for a radian. Without a zoom the whole map fits on it.
    /// C++: `scalefac`.
    fn scale(&self) -> f64 {
        let DVec2 { x, y } = self.screen;
        self.zoom * x.min(2.0 * y) / TAU
    }
    // ANCHOR_END: scale

    // ANCHOR: drag
    /// Moves the map by so many units of the screen, as if a hand held it.
    pub fn drag(&mut self, by: DVec2) {
        let DVec2 { x, y } = by / self.scale();
        let [longitude, latitude] = &mut self.center;
        *longitude = (*longitude - x + PI).rem_euclid(TAU) - PI;
        *latitude = (*latitude + y).clamp(-FRAC_PI_2, FRAC_PI_2);
    }

    /// Makes the map larger or smaller. The place under the mouse stays there.
    // DIVERGES: the original always keeps the middle of the map.
    pub fn zoom_at(&mut self, at: DVec2, factor: f64) {
        let away = self.screen / 2.0 - at;
        self.drag(away);
        self.zoom = (self.zoom * factor).clamp(1.0, Self::LARGEST);
        self.drag(-away);
    }
    // ANCHOR_END: drag

    /// Where a place would be if the map did not end on the left and on the right.
    /// C++: `VectorMap::GetMapPos`.
    fn place(&self, place: Place) -> DVec2 {
        let [longitude, latitude] = self.center;
        let east = (place.longitude - longitude + PI).rem_euclid(TAU) - PI;
        let north = place.latitude - latitude;
        self.screen / 2.0 + self.scale() * DVec2::new(east, -north)
    }

    /// The same, if it is on the screen.
    pub fn visible(&self, place: Place) -> Option<DVec2> {
        let at = self.place(place);
        let inside = at.cmpge(DVec2::ZERO) & at.cmple(self.screen);
        inside.all().then_some(at)
    }

    /// Draws a line on the globe. Where it leaves the map on one side, it comes back on
    /// the other. C++: `VectorMap::DrawPolyline`.
    fn line(&self, sketch: &mut Sketch, places: impl IntoIterator<Item = Place>) {
        let around = DVec2::X * self.scale() * TAU;
        let mut pen = Pen::new(self.screen);
        let mut last: Option<DVec2> = None;
        for place in places {
            let mut to = self.place(place);
            if let Some(from) = last {
                // Never the long way around.
                to.x -= around.x * ((to.x - from.x) / around.x).round();
                // Points that are too close to each other cost only time.
                if from.distance_squared(to) < 1.0 {
                    continue;
                }
                pen.draw(sketch, [from, to]);
                // The same line, one map farther.
                for copy in [-around, around] {
                    let ends = [from + copy, to + copy];
                    if let Some(ends) = inside(ends, self.screen) {
                        sketch.line(ends);
                    }
                }
            }
            last = Some(to);
        }
        pen.lift(sketch);
    }
}
// ANCHOR_END: view

// ANCHOR: pen
/// Collects the pieces of a line that are on the screen.
struct Pen {
    screen: DVec2,
    points: Vec<DVec2>,
}

impl Pen {
    fn new(screen: DVec2) -> Self {
        let points = Vec::new();
        Self { screen, points }
    }

    fn draw(&mut self, sketch: &mut Sketch, ends: [DVec2; 2]) {
        let Some([from, to]) = inside(ends, self.screen) else {
            return self.lift(sketch);
        };
        if self.points.last() != Some(&from) {
            self.lift(sketch);
            self.points.push(from);
        }
        self.points.push(to);
    }

    fn lift(&mut self, sketch: &mut Sketch) {
        let points = std::mem::take(&mut self.points);
        if points.len() > 1 {
            sketch.line(points);
        }
    }
}

/// The part of a straight line that is on the screen.
fn inside([from, to]: [DVec2; 2], screen: DVec2) -> Option<[DVec2; 2]> {
    let way = to - from;
    let (mut first, mut last) = (0.0_f64, 1.0_f64);
    // Four times the same question: where does the line cross this edge?
    for (start, step, size) in [(from.x, way.x, screen.x), (from.y, way.y, screen.y)] {
        for (room, step) in [(start, -step), (size - start, step)] {
            if step == 0.0 {
                if room < 0.0 {
                    return None;
                }
            } else if step > 0.0 {
                last = last.min(room / step);
            } else {
                first = first.max(room / step);
            }
        }
    }
    let at = |part: f64| if part == 0.0 { from } else { from + part * way };
    let end = if last == 1.0 { to } else { at(last) };
    (first < last).then(|| [at(first), end])
}
// ANCHOR_END: pen

const BLUE: Ink = Ink([64, 128, 255]);
const BROWN: Ink = Ink([192, 112, 0]);
const DAY: Ink = Ink([48; 3]);
const LINES: Ink = Ink([80; 3]);
const BORDER: Ink = Ink([192; 3]);
const GREY: Ink = Ink([128; 3]);
/// The height of a letter on the map, and below it.
const LETTER: f64 = 5.5;

// ANCHOR: draw
/// Draws the screen of the instrument.
pub fn draw(facts: &Facts, view: &View, show: Show, is_tracking: bool) -> Sketch {
    let mut sketch = chart(facts, view, show);
    words(&mut sketch, facts, view, is_tracking);
    sketch
}

/// Draws the map alone. C++: `VectorMap::DrawMap_engine`.
pub fn chart(facts: &Facts, view: &View, show: Show) -> Sketch {
    let mut sketch = Sketch::new(GREEN[0]);
    night(&mut sketch, view, show.night, facts.sun);
    if show.grid {
        grid(&mut sketch, view);
    }
    if let Some(atlas) = facts.atlas {
        let maps = [
            (show.coasts, &atlas.coasts, BLUE),
            (show.contours, &atlas.contours, BROWN),
        ];
        for (_, outlines, ink) in maps.into_iter().filter(|(is_on, ..)| *is_on) {
            sketch.ink = ink;
            outline(&mut sketch, view, outlines);
        }
    }
    let marks = [
        (show.beacons, &facts.beacons, GREY, 1.5, 1400.0),
        (show.bases, &facts.bases, WHITE[0], 2.5, 700.0),
    ];
    for (_, marks, ink, size, near) in marks.into_iter().filter(|(is_on, ..)| *is_on) {
        sketch.ink = ink;
        boxes(&mut sketch, view, marks, size, view.scale() > near);
    }
    if show.moons {
        for moon in &facts.moons {
            cross(&mut sketch, view, *moon, WHITE[0]);
        }
    }
    let target = match &facts.target {
        Some(Target::Traveler(traveler)) => Some(traveler),
        _ => None,
    };
    let travelers = target.map(|target| (target, YELLOW));
    let own = facts.own.as_ref().map(|own| (own, GREEN));
    for (traveler, inks) in travelers.into_iter().chain(own) {
        way(&mut sketch, view, facts.radius, traveler, show, inks);
    }
    let ships = facts.ships.iter().chain(target.map(|target| &target.at));
    for ship in ships {
        cross(&mut sketch, view, *ship, YELLOW[0]);
    }
    if let Some(own) = &facts.own {
        cross(&mut sketch, view, own.at, GREEN[0]);
    }
    let chosen = facts.target.as_ref().map(|target| match target {
        Target::Base(base, _) => base.place,
        Target::Traveler(traveler) => traveler.at.place,
    });
    if let Some(at) = chosen.and_then(|place| view.visible(place)) {
        sketch.ink = YELLOW[0];
        sketch.circle(at, 5.0);
        sketch.circle(at, 8.0);
    }
    sketch
}
// ANCHOR_END: draw

// ANCHOR: night
/// The day as a brighter area, and the line around it. C++: `VectorMap::DrawSunnySide`.
fn night(sketch: &mut Sketch, view: &View, night: Night, sun: Place) {
    if matches!(night, Night::Off) {
        return;
    }
    /// Between two points of the line, in units of the screen.
    const STEP: f64 = 2.0;
    let [longitude, latitude] = view.center;
    let DVec2 {
        x: width,
        y: height,
    } = view.screen;
    let row = |angle: f64| {
        let y = height / 2.0 - view.scale() * (angle - latitude);
        y.clamp(0.0, height)
    };
    let border: Vec<_> = (0..)
        .map(|point| f64::from(point) * STEP)
        .take_while(|x| *x < width)
        .chain([width])
        .map(|x| {
            let there = longitude + (x - width / 2.0) / view.scale();
            let (border, is_north) = terminator(sun, there);
            let pole = if is_north { FRAC_PI_2 } else { -FRAC_PI_2 };
            [border, pole].map(|angle| DVec2::new(x, row(angle)))
        })
        .collect();
    if matches!(night, Night::Shade | Night::Both) {
        sketch.ink = DAY;
        let there = border.iter().map(|[border, _]| *border);
        let back = border.iter().rev().map(|[_, pole]| *pole);
        sketch.area(there.chain(back));
    }
    if matches!(night, Night::Line | Night::Both) {
        sketch.ink = BORDER;
        let mut pen = Pen::new(view.screen);
        let is_outside = |y: f64| y == 0.0 || y == height;
        for [[from, _], [to, _]] in border.array_windows::<2>() {
            if !(is_outside(from.y) && from.y == to.y) {
                pen.draw(sketch, [*from, *to]);
            }
        }
        pen.lift(sketch);
    }
}
// ANCHOR_END: night

/// Lines every thirty degrees. C++: `VectorMap::DrawGridlines`.
fn grid(sketch: &mut Sketch, view: &View) {
    sketch.ink = LINES;
    let place = |longitude: i32, latitude: i32| Place {
        longitude: f64::from(longitude).to_radians(),
        latitude: f64::from(latitude).to_radians(),
        radius: 1.0,
    };
    for longitude in (-180..180).step_by(30) {
        view.line(sketch, [-90, 90].map(|latitude| place(longitude, latitude)));
    }
    for latitude in (-90..=90).step_by(30) {
        let quarters = (-180..=180).step_by(90);
        view.line(sketch, quarters.map(|longitude| place(longitude, latitude)));
    }
}

/// C++: `VectorMap::DrawPolySet`.
fn outline(sketch: &mut Sketch, view: &View, Outlines(lines): &Outlines) {
    for line in lines {
        let places = line.iter().map(|location| {
            let [longitude, latitude] = location.map(f64::to_radians);
            Place {
                longitude,
                latitude,
                radius: 1.0,
            }
        });
        view.line(sketch, places);
    }
}

/// Small squares, and from near by their names. C++: `VectorMap::DrawBases`,
/// `DrawNavaids`.
fn boxes(sketch: &mut Sketch, view: &View, marks: &[Mark], half: f64, has_names: bool) {
    for mark in marks {
        let Some(at) = view.visible(mark.place) else {
            continue;
        };
        sketch.outline([
            at - half,
            at + DVec2::new(half, -half),
            at + half,
            at + DVec2::new(-half, half),
        ]);
        if has_names {
            name(sketch, view.screen, at + 6.0 * DVec2::Y, mark.name);
        }
    }
}

/// A name beside a mark, on the side where there is room for it.
fn name(sketch: &mut Sketch, screen: DVec2, at: DVec2, name: &str) {
    let width = 0.9 * LETTER * name.chars().map(|_| 1.0).sum::<f64>();
    let (x, align) = if at.x + width + 4.0 < screen.x {
        (at.x + 4.0, Align::Begin)
    } else {
        (at.x - 4.0, Align::End)
    };
    let y = at.y.clamp(LETTER, screen.y - LETTER);
    sketch.write(name, DVec2::new(x, y), align, LETTER);
}

/// A ship or a moon. C++: `VectorMap::DrawMarker`.
fn cross(sketch: &mut Sketch, view: &View, mark: Mark, ink: Ink) {
    let Some(at) = view.visible(mark.place) else {
        return;
    };
    sketch.ink = ink;
    // Two lines beside each other make a thick one.
    for shift in [-0.5, 0.5] {
        for arm in [DVec2::X, DVec2::Y] {
            let middle = at + shift * arm.perp();
            let ends = [middle - 7.0 * arm, middle + 7.0 * arm];
            if let Some(ends) = inside(ends, view.screen) {
                sketch.line(ends);
            }
        }
    }
    name(sketch, view.screen, at - 7.0 * DVec2::Y, mark.name);
}

// ANCHOR: way
/// The horizon of a ship and its way. C++: `VectorMap::DrawVesselOrbit`.
fn way(
    sketch: &mut Sketch,
    view: &View,
    radius: f64,
    traveler: &Traveler,
    show: Show,
    [bright, dim]: [Ink; 2],
) {
    let place = traveler.at.place;
    sketch.ink = dim;
    if let Some(angle) = horizon_angle(place, radius).filter(|_| show.horizon) {
        view.line(sketch, circle_around(place, angle));
    }
    match show.orbit {
        OrbitLine::Off => {}
        OrbitLine::Track => {
            view.line(sketch, traveler.past.iter().copied().chain([place]));
            sketch.ink = bright;
            let Track {
                places,
                ends_in_ground,
            } = &traveler.track;
            view.line(sketch, places.iter().copied());
            let end = places.last().filter(|_| *ends_in_ground);
            if let Some(at) = end.and_then(|end| view.visible(*end)) {
                sketch.outline(
                    [[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0]]
                        .map(|corner| at + DVec2::from(corner)),
                );
            }
        }
        OrbitLine::Plane => {
            sketch.ink = bright;
            if let Some(pole) = traveler.pole {
                view.line(sketch, circle_around(pole.into(), FRAC_PI_2));
            }
        }
    }
}
// ANCHOR_END: way

// ANCHOR: words
/// The title, and what is known about the ship and the target. In the original every
/// one of them has a single line of narrow letters.
fn words(sketch: &mut Sketch, facts: &Facts, view: &View, is_tracking: bool) {
    sketch.ink = WHITE[0];
    write(
        sketch,
        [0.5, 0.0],
        Align::Begin,
        &format!("Map: {}", facts.name),
    );
    if is_tracking {
        write(sketch, [25.0, 0.0], Align::Begin, "TRK");
    }
    if view.zoom > 1.0 {
        write(
            sketch,
            [30.0, 0.0],
            Align::Begin,
            &format!("ZM {}", view.zoom),
        );
    }
    let rows = (0..5).rev().map(|row| 20.6 - 0.8 * f64::from(row)).skip(1);
    let texts = captions(facts)
        .into_iter()
        .flat_map(|Caption { ink, lines }| {
            let [first, more] = lines;
            [(ink, first, 0.0), (ink, more, 4.5)]
        });
    for ((ink, text, indent), row) in texts.zip(rows) {
        sketch.ink = ink;
        let at = DVec2::new(3.5 + indent * LETTER, row * CELL.y);
        sketch.write(text, at, Align::Begin, LETTER);
    }
}

/// Two lines about something on the map, and their color.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caption {
    /// The color, which is that of the cross on the map.
    pub ink: Ink,
    /// What it is and where, and how it moves.
    pub lines: [String; 2],
}

/// What is known about the ship of the pilot and about the target.
pub fn captions(facts: &Facts) -> Vec<Caption> {
    let caption = |ink: Ink, word: &str, mark: Mark, more: String| {
        let first = format!("{word}: {} {}", mark.name, position(mark.place));
        let lines = [first, more];
        Caption { ink, lines }
    };
    let traveler = |traveler: &Traveler| {
        let height = Distance(traveler.at.place.radius - facts.radius);
        let course = traveler.course.map(|course| {
            let degrees = course.to_degrees().rem_euclid(360.0);
            format!(", Crs {degrees:05.1}°")
        });
        format!("Alt {height}{}", course.unwrap_or_default())
    };
    let own = facts.own.as_ref();
    let own = own.map(|own| caption(GREEN[0], "SHP", own.at, traveler(own)));
    let target = facts.target.as_ref().map(|target| match target {
        Target::Traveler(target) => {
            caption(YELLOW[0], "TGT", target.at, traveler(target))
        }
        Target::Base(base, fix) => {
            let bearing = fix.bearing.to_degrees();
            let distance = Distance(fix.distance);
            let way = format!("Dst {distance}, Brg {bearing:05.1}°");
            caption(WHITE[0], "BSE", *base, way)
        }
    });
    own.into_iter().chain(target).collect()
}

/// A place in degrees: `80.65°W 28.58°N`.
pub fn position(place: Place) -> String {
    let longitude = (place.longitude.to_degrees() + 180.0).rem_euclid(360.0) - 180.0;
    let latitude = place.latitude.to_degrees();
    let side = if longitude < 0.0 { 'W' } else { 'E' };
    let half = if latitude < 0.0 { 'S' } else { 'N' };
    format!("{:.2}°{side} {:.2}°{half}", longitude.abs(), latitude.abs())
}
// ANCHOR_END: words

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sketch;

    fn place(longitude: f64, latitude: f64) -> Place {
        Place {
            longitude: longitude.to_radians(),
            latitude: latitude.to_radians(),
            radius: 1.0,
        }
    }

    fn view(center: [f64; 2], zoom: f64) -> View {
        View {
            center: center.map(f64::to_radians),
            zoom,
            ..View::default()
        }
    }

    fn strokes(view: &View, places: &[Place]) -> Vec<Vec<DVec2>> {
        let mut sketch = Sketch::new(GREEN[0]);
        view.line(&mut sketch, places.iter().copied());
        sketch.strokes().map(|(_, line)| line).collect()
    }

    // ANCHOR: test_edge
    #[test]
    fn a_line_comes_back_on_the_other_side() {
        let whole = view([0.0, 0.0], 1.0);
        let lines = strokes(&whole, &[place(170.0, 0.0), place(-170.0, 0.0)]);
        let ends: Vec<_> = lines
            .iter()
            .flat_map(|line| [line[0].x.round(), line[1].x.round()])
            .collect();
        // Ten degrees at the left edge, and ten at the right one.
        assert_eq!(ends, [0.0, 7.0, 249.0, 256.0]);
        // With the edge in the middle of the screen it is one line.
        let turned = view([180.0, 0.0], 1.0);
        let lines = strokes(&turned, &[place(170.0, 0.0), place(-170.0, 0.0)]);
        assert_eq!(lines.len(), 1);
    }
    // ANCHOR_END: test_edge

    // ANCHOR: test_zoom
    #[test]
    fn the_place_under_the_mouse_stays_there() {
        let habana = place(-82.4, 23.0);
        let mut view = View {
            screen: DVec2::new(900.0, 400.0),
            ..view([-60.0, 10.0], 2.0)
        };
        let before = view.visible(habana).expect("on the screen");
        view.zoom_at(before, 4.0);
        assert_eq!(view.zoom, 8.0);
        assert!(view.place(habana).distance(before) < 1e-9);
        view.drag(DVec2::new(30.0, -20.0));
        let after = before + DVec2::new(30.0, -20.0);
        assert!(view.place(habana).distance(after) < 1e-9);
    }
    // ANCHOR_END: test_zoom

    #[test]
    fn nothing_is_outside_of_the_screen() {
        for zoom in [1.0, 4.0, 128.0] {
            let view = view([-80.0, 28.0], zoom);
            let circle: Vec<_> = circle_around(place(-80.0, 28.0), 0.4).collect();
            for line in strokes(&view, &circle) {
                for point in line {
                    let low = point.cmpge(DVec2::splat(-1e-9)).all();
                    assert!(low && point.cmple(DVec2::splat(SIDE + 1e-9)).all());
                }
            }
        }
    }

    #[test]
    fn a_line_is_cut_at_the_edge() {
        let [from, to] = [DVec2::new(-50.0, 100.0), DVec2::new(50.0, 100.0)];
        let inside = |ends| inside(ends, DVec2::splat(SIDE));
        assert_eq!(inside([from, to]), Some([DVec2::new(0.0, 100.0), to]));
        assert_eq!(inside([from, from + DVec2::Y]), None);
        assert_eq!(inside([to, to + DVec2::X]), Some([to, to + DVec2::X]));
        let far = DVec2::new(300.0, 300.0);
        assert_eq!(
            inside([DVec2::ZERO, far]),
            Some([DVec2::ZERO, DVec2::splat(SIDE)])
        );
    }

    #[test]
    fn the_flags_of_the_original_are_the_same_settings() {
        // `dispflag_default`
        let flags =
            0x1 | 0x2 | 0x4 | 0x20 | 0x8 | 0x80 | 0x800 | 0xC000 | 0x1000 | 0x2000;
        assert_eq!(Show::from_flags(flags), Show::default());
        assert_eq!(Show::default().flags(), flags);
        // Every line of the list comes back to its first value.
        for line in 0..Show::COUNT {
            let mut show = Show::default();
            let around = match line {
                0 => 3,
                2 => 4,
                _ => 2,
            };
            for step in 1..=around {
                show.change(line);
                assert_eq!(show == Show::default(), step == around, "{line}");
            }
        }
    }

    #[test]
    fn a_target_has_two_lines_below_the_map() {
        let at = |name, longitude, latitude| Mark {
            name,
            place: place(longitude, latitude),
        };
        let base = at("Habana", -82.4, 23.0);
        let ship = Mark {
            name: "GL-01",
            place: Place {
                radius: 1.5,
                ..place(-80.65, 28.58)
            },
        };
        let facts = Facts {
            name: "Earth",
            radius: 1.0,
            atlas: None,
            sun: place(0.0, 10.0),
            bases: vec![base],
            beacons: Vec::new(),
            moons: Vec::new(),
            ships: Vec::new(),
            own: Some(Traveler {
                at: ship,
                course: Some(-1.0),
                past: Vec::new(),
                track: Track::default(),
                pole: None,
            }),
            target: Some(Target::Base(base, Fix::new(ship.place, base.place))),
        };
        let sketch = draw(&facts, &view([0.0, 0.0], 1.0), Show::default(), false);
        let words: Vec<_> = sketch
            .marks()
            .filter_map(|(_, mark)| match mark {
                sketch::Mark::Words(words) => Some(words.text.as_str()),
                _ => None,
            })
            .collect();
        for text in [
            "Map: Earth",
            "SHP: GL-01 80.65°W 28.58°N",
            "Alt 0.50, Crs 302.7°",
            "BSE: Habana 82.40°W 23.00°N",
        ] {
            assert!(words.contains(&text), "{text}: {words:?}");
        }
    }
}
