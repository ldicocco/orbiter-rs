//! Instrument panels and cockpits: what everything there shows, and what a hand does.
//!
//! Port of: Src/Vessel/Common/Instrument.cpp, Src/Vessel/DeltaGlider/DeltaGlider.cpp,
//!   Src/Orbiter/Panel2D.cpp, Src/Orbiter/VCockpit.cpp
//! Not ported: areas that repaint their texture themselves
//!
//! How corners of a mesh move is in [`orbiter_core::panel`]. This module connects them with
//! a ship. A [`Console`] consists of [`Element`]s, and each of them has both sides: the
//! parts that show something, and the places that a hand can touch.

mod atlantis;
mod ball;
pub mod cockpit;
pub mod glider;
mod readings;
mod shuttle_a;
mod texts;
mod workbench;

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use bevy::prelude::*;
use orbiter_core::camera::{Heading, Lean};
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::mesh::{Corner, MeshGroup};
use orbiter_core::mfd::Knob;
use orbiter_core::panel::{Area, Change, Dials, Edge, Face, Ray};
use orbiter_core::vessel::{Design, Role};

pub use self::ball::{Axis, BallSettings, BallView};
pub use self::readings::{Dashboard, Reading, refresh};
pub use self::texts::Text;
pub use self::workbench::Form;
use crate::air_pilot::{self, AirPilot, Goal};
use crate::cabin::Crew;
use crate::cockpit_light::{CockpitLight, Dimmer};
use crate::displays::{Cockpit, Side, press, press_below, press_page};
use crate::engines::put_lever;
use crate::orders::{Order, obey};
use crate::pilot::{Control, Lever, Pilot};

// ANCHOR: panel
/// The panels of a ship. The first one is that with which a flight begins.
/// C++: `VESSEL2::clbkLoadPanel2D`.
#[derive(Component, Clone, Debug)]
pub struct Panels(pub Arc<[Panel]>);

/// A panel in front of the pilot. The unit of its mesh is a pixel.
#[derive(Clone, Debug)]
pub struct Panel {
    /// The mesh, and what lives on it.
    pub console: Console,
    /// Its width and its height.
    pub size: DVec2,
    /// Where in the window it is.
    pub edge: Edge,
    /// The panels to the left, to the right, above and below.
    pub neighbors: [Option<usize>; 4],
}

// ANCHOR: highlight
/// A place on a flat panel that blinks, so that a pupil finds it: its corners at the upper
/// left, the upper right, the lower left and the lower right, in pixels of the panel.
/// C++: `Pane::SetPanel2DBlink`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Highlight(pub Option<[DVec2; 4]>);
// ANCHOR_END: highlight

/// A mesh with instruments, and everything that moves on it or can be touched.
#[derive(Clone, Debug, Default)]
pub struct Console {
    /// The mesh, without the folder of all meshes.
    pub mesh: Form,
    /// The groups of the mesh that show the displays.
    pub screens: Vec<(Side, usize)>,
    /// Groups that nobody shall see.
    pub hidden: Vec<usize>,
    /// The switches, levers and instruments.
    pub elements: Vec<Element>,
    /// The places for texts.
    pub sheets: Vec<Sheet>,
}

/// A switch, a lever or an instrument. C++: `PanelElement`.
#[derive(Clone, Debug, Default)]
pub struct Element {
    /// What a hand does, and where.
    pub touch: Vec<(Area, Act)>,
    /// What moves.
    pub parts: Vec<Part>,
}

/// Some corners of the mesh that show something together.
#[derive(Clone, Debug)]
pub struct Part {
    /// The group in the mesh.
    pub group: usize,
    /// The corners in this group. The end can be beyond the last one.
    pub corners: Range<usize>,
    /// What they show.
    pub shows: Shows,
}

/// What some corners show.
#[derive(Clone, Debug)]
pub enum Shows {
    /// A number, by a change of all these corners.
    Value(Reading, Change),
    /// Something more difficult.
    Face(Face),
}
// ANCHOR_END: panel

// ANCHOR: element
impl Element {
    /// Something that a hand can touch.
    fn touched(touch: impl Into<Vec<(Area, Act)>>) -> Self {
        Self {
            touch: touch.into(),
            parts: Vec::new(),
        }
    }

    /// A part of it that changes with a number.
    fn showing(
        mut self,
        group: usize,
        corners: Range<usize>,
        reading: Reading,
        change: Change,
    ) -> Self {
        self.parts.push(Part {
            group,
            corners,
            shows: Shows::Value(reading, change),
        });
        self
    }

    /// An instrument that nobody can touch.
    fn face(group: usize, first: usize, face: Face) -> Self {
        let part = Part {
            group,
            corners: first..first + face.corners(),
            shows: Shows::Face(face),
        };
        Self {
            touch: Vec::new(),
            parts: vec![part],
        }
    }
}

/// Two things to do, each at its own place.
fn pair([first, second]: [Area; 2], [one, other]: [Act; 2]) -> [(Area, Act); 2] {
    [(first, one), (second, other)]
}
// ANCHOR_END: element

/// Other pieces of a picture for the values `from`, `from` + 1, and so on: how far they are
/// away from the piece in the mesh, in pixels.
fn pieces_of<const N: usize>(size: DVec2, from: f64, shifts: [[f64; 2]; N]) -> Change {
    let pieces = shifts.map(|shift| DVec2::from(shift) / size).into();
    Change::Picture { from, pieces }
}

// ANCHOR: room
/// The cockpit of a ship as a room. C++: `VESSEL3::clbkLoadVC`.
#[derive(Component, Clone, Debug)]
pub struct VirtualCockpit(pub Arc<Room>);

/// A room with instruments. The unit of its mesh is a meter, and its axes are those of the
/// ship.
#[derive(Clone, Debug)]
pub struct Room {
    /// The mesh, and what lives on it.
    pub console: Console,
    /// The seats. In the first one sits the pilot.
    pub chairs: Vec<Chair>,
    /// The lights that somebody can turn on, if there are any.
    pub lights: Option<Lights>,
    /// The meshes of the ship that one sees through the windows, by their numbers.
    /// C++: `MESHVIS_VC`.
    pub outside: Vec<usize>,
}

/// The lights in a room.
#[derive(Clone, Debug)]
pub struct Lights {
    /// The paints of the buttons and of the labels that shine by themselves.
    pub shining: [usize; 2],
    /// Where the lamp above the pilot is.
    pub lamp: DVec3,
}

/// A seat, and what somebody can do in it. C++: `DeltaGlider::clbkLoadVC`.
#[derive(Clone, Debug)]
pub struct Chair {
    /// Where the eyes are, in meters.
    pub eyes: DVec3,
    /// Where they look at first. C++: `SetCameraDefaultDirection`.
    pub ahead: Heading,
    /// The glass in front of them, on which the head-up display appears.
    /// C++: `VCHUDSPEC`.
    pub glass: Option<Area>,
    /// How somebody leans forward, to the left and to the right.
    pub leans: [Lean; 3],
    /// The seats to the left, to the right, before and behind this one.
    pub neighbors: [Option<usize>; 4],
    /// The number of the passenger to whom it belongs, or none for the pilot.
    pub passenger: Option<usize>,
    /// The groups of the mesh for whoever sits there, like the body and the visor.
    pub body: Vec<usize>,
}

impl Room {
    /// The people whom somebody in a seat does not see: those who are not there, and the
    /// observer. C++: `DeltaGlider::SetPassengerVisuals`, `InitVCMesh`.
    // DIVERGES: in the original only the pilot does not see the own body.
    pub fn unseen(
        &self,
        crew: Option<&Crew>,
        seat: usize,
    ) -> impl Iterator<Item = usize> {
        let chairs = self.chairs.iter().enumerate();
        let unseen = chairs.filter(move |(number, chair)| {
            let is_there = |passenger| {
                crew.is_some_and(|crew| crew.taken.get(passenger) == Some(&true))
            };
            *number == seat || !chair.passenger.is_none_or(is_there)
        });
        unseen.flat_map(|(_, chair)| chair.body.iter().copied())
    }
}
// ANCHOR_END: room

// ANCHOR: act
/// What a hand does at a place of a panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Something at once.
    Order(Order),
    /// Something at once, and as long as the hand is there again and again, faster and
    /// faster.
    Repeat(Order),
    /// Something as long as it is there.
    Hold(Control),
    /// Presses the button of a display.
    Press(Side, Knob),
    /// Presses one of the few buttons below a display.
    PressBelow(Side, usize),
    /// Shows what these buttons do besides, see [`press_page`].
    Page(Side),
    /// Moves the lever of one engine, or of all.
    Pull(Grip),
    /// Turns the knob of a light as long as it is there, by a part of its way in each
    /// second.
    Dim(Dimmer, f64),
    /// Changes a number of the autopilot for the atmosphere as long as it is there: up for
    /// 1, and down for −1.
    Wish(Goal, f64),
}

/// Where a lever goes when a hand takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    /// The lever.
    pub lever: Lever,
    /// The number of the engine, if every engine has its own lever.
    pub engine: Option<usize>,
    /// The parts of the height at which it is at 1, at 0, still at 0, and at −1.
    pub marks: [f64; 4],
}

impl Grip {
    /// The value of the lever for a hand at a part of the height.
    fn value(&self, height: f64) -> f64 {
        let [full, idle, back, end] = self.marks;
        if height < idle {
            ((idle - height) / (idle - full)).min(1.0)
        } else if height > back {
            -((height - back) / (end - back)).min(1.0)
        } else {
            0.0
        }
    }
}
// ANCHOR_END: act

// ANCHOR: sheet
/// A place for a text. The original copies letters from picture to picture; here it is a
/// small [`Sketch`](orbiter_core::sketch::Sketch) on a transparent sheet in front of the
/// panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// Where it is.
    pub spot: Spot,
    /// Its width and its height, in the units of the drawing.
    pub size: DVec2,
    /// What is written on it.
    pub text: Text,
}

/// Where a sheet is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    /// Here.
    At(Area),
    /// Where three corners of a mesh show a piece of their picture.
    On {
        /// The group in the mesh.
        group: usize,
        /// The first one of the corners.
        first: usize,
        /// The left, upper, right and lower edges, as parts of the picture.
        piece: [f64; 4],
    },
}

impl Spot {
    /// The area on a mesh, a little in front of it.
    pub fn area(&self, groups: &[MeshGroup]) -> Option<Area> {
        /// In meters.
        const HEIGHT: f64 = 0.0004;
        match *self {
            Self::At(area) => Some(area),
            Self::On {
                group,
                first,
                piece,
            } => {
                let corners = groups.get(group)?.corners.get(first..)?;
                Some(Area::on_picture(corners, piece)?.raised(HEIGHT))
            }
        }
    }
}
// ANCHOR_END: sheet

// ANCHOR: corners
impl Console {
    /// The display on a group.
    pub fn screen(&self, group: usize) -> Option<Side> {
        let mut screens = self.screens.iter();
        screens.find_map(|&(side, screen)| (screen == group).then_some(side))
    }

    /// Which groups change, and how many corners each of them needs in addition to those in
    /// the file.
    pub fn moving(&self) -> BTreeMap<usize, usize> {
        let mut groups = BTreeMap::new();
        for part in self.elements.iter().flat_map(|element| &element.parts) {
            *groups.entry(part.group).or_default() += match &part.shows {
                Shows::Face(face) => face.added(),
                Shows::Value(..) => 0,
            };
        }
        groups
    }

    /// Moves the corners of a group to where they are now. They come as they are in the
    /// file, and after them those that are needed in addition.
    pub fn arrange(
        &self,
        cockpit: Cockpit,
        dials: &Dials,
        group: usize,
        corners: &mut [Corner],
    ) {
        let count = self.moving().get(&group).copied().unwrap_or_default();
        let (corners, mut added) = corners.split_at_mut(corners.len() - count);
        for (number, element) in self.elements.iter().enumerate() {
            for part in element.parts.iter().filter(|part| part.group == group) {
                let end = part.corners.end.min(corners.len());
                let Some(corners) = corners.get_mut(part.corners.start..end) else {
                    continue;
                };
                match &part.shows {
                    Shows::Value(reading, change) => {
                        change.apply(cockpit.read(*reading, number), corners);
                    }
                    Shows::Face(face) => {
                        let (own, rest) = added.split_at_mut(face.added());
                        face.show(dials, corners, own);
                        added = rest;
                    }
                }
            }
        }
    }
}
// ANCHOR_END: corners

// ANCHOR: hand
/// A hand on a panel, and what it does there.
#[derive(Clone, Debug, PartialEq)]
struct Hand {
    /// The number of the element.
    element: usize,
    /// The first thing that it does, by its number in the element.
    first: usize,
    /// Everything that it does, and where.
    acts: Vec<(Area, Act)>,
    /// The seconds until a button counts again.
    rest: f64,
    /// The seconds from there to the next time, and by how much this pause becomes shorter
    /// each time.
    pause: f64,
    haste: f64,
    /// The seconds since it has come there.
    held: f64,
}

impl Hand {
    fn first(&self) -> usize {
        self.first
    }

    fn does(&self, act: Act) -> bool {
        self.acts.iter().any(|(_, other)| *other == act)
    }
}

impl Console {
    /// The nearest element that a ray meets.
    fn nearest(&self, ray: Ray) -> Option<(usize, &Element)> {
        let elements = self.elements.iter().enumerate();
        let hits = elements.filter_map(|(number, element)| {
            let hits = element.touch.iter().filter_map(|(area, _)| area.hit(ray));
            let away = hits.map(|(away, _)| away).min_by(f64::total_cmp)?;
            Some((away, number, element))
        });
        let nearest = hits.min_by(|(one, ..), (other, ..)| one.total_cmp(other));
        nearest.map(|(_, number, element)| (number, element))
    }

    /// Whether there is something that a hand can touch.
    pub fn reaches(&self, ray: Ray) -> bool {
        self.nearest(ray).is_some()
    }
}

/// Whether a hand changes a number of the autopilot for the atmosphere.
fn wishes(acts: &[(Area, Act)]) -> bool {
    acts.iter().any(|(_, act)| matches!(act, Act::Wish(..)))
}

/// A hand touches a panel of a ship. Returns whether there is something at this place. If
/// several elements lie behind each other, it is the nearest one.
/// C++: `Panel2D::ProcessMouse`, `VirtualCockpit::ProcessMouse`.
pub fn touch(world: &mut World, ship: Entity, console: &Console, ray: Ray) -> bool {
    let Some((number, element)) = console.nearest(ray) else {
        return false;
    };
    let touched = element.touch.iter().enumerate();
    let touched: Vec<_> = touched
        .filter(|(_, (area, _))| area.hit(ray).is_some())
        .collect();
    let first = touched.first().map_or(0, |(number, _)| *number);
    let acts: Vec<_> = touched.into_iter().map(|(_, act)| *act).collect();
    // The seconds until something that is held counts again for the first time and from
    // then on. C++: `ADICtrl::ProcessSwitches`.
    let repeats = acts.iter().any(|(_, act)| matches!(act, Act::Repeat(_)));
    let [rest, pause, haste] = if repeats {
        [0.27, 0.243, 0.9]
    } else if wishes(&acts) {
        [air_pilot::pause(0.0), 0.0, 1.0]
    } else {
        [0.5, 0.1, 1.0]
    };
    let hand = Hand {
        element: number,
        first,
        acts,
        rest,
        pause,
        haste,
        held: 0.0,
    };
    for &(area, act) in &hand.acts {
        match act {
            Act::Order(order) | Act::Repeat(order) => obey(world, ship, order),
            Act::Press(side, knob) => press(world, side, knob, false),
            Act::PressBelow(side, button) => press_below(world, side, button, false),
            Act::Page(side) => press_page(world, side, false),
            Act::Hold(_) | Act::Dim(..) | Act::Wish(..) => {}
            Act::Pull(grip) => pull(world, ship, grip, area, ray),
        }
    }
    if let Some(mut dashboard) = world.get_mut::<Dashboard>(ship) {
        dashboard.hand = Some(hand);
    }
    true
}

/// The hand is still there, `frame` seconds later. It can have moved: what it holds
/// follows, also when it leaves the place at which it began.
pub fn hold(world: &mut World, ship: Entity, ray: Ray, frame: f64) {
    /// The shortest pause.
    const SHORTEST: f64 = 0.0114;
    let Some(mut dashboard) = world.get_mut::<Dashboard>(ship) else {
        return;
    };
    let Some(hand) = &mut dashboard.hand else {
        return;
    };
    hand.held += frame;
    hand.rest -= frame;
    let counts_again = hand.rest <= 0.0;
    if counts_again {
        if wishes(&hand.acts) {
            hand.pause = air_pilot::pause(hand.held);
        }
        hand.rest += hand.pause;
        hand.pause = (hand.pause * hand.haste).max(SHORTEST);
    }
    let held = hand.held;
    for (area, act) in hand.acts.clone() {
        match act {
            Act::Repeat(order) if counts_again => obey(world, ship, order),
            Act::Order(_) | Act::Repeat(_) => {}
            Act::Press(side, knob) if counts_again => press(world, side, knob, true),
            Act::PressBelow(side, button) if counts_again => {
                press_below(world, side, button, true);
            }
            Act::Page(side) if counts_again => press_page(world, side, true),
            Act::Press(..) | Act::PressBelow(..) | Act::Page(_) => {}
            Act::Hold(control) => {
                if let Some(mut pilot) = world.get_mut::<Pilot>(ship) {
                    pilot.hold(control, 1.0);
                }
            }
            Act::Dim(dimmer, pace) => {
                if let Some(mut light) = world.get_mut::<CockpitLight>(ship) {
                    light.dim(dimmer, pace * frame);
                }
            }
            Act::Wish(goal, way) => {
                let time = (held, frame, counts_again);
                air_pilot::change(world, ship, (goal, way), time);
            }
            Act::Pull(grip) => pull(world, ship, grip, area, ray),
        }
    }
}

/// The hand leaves the panel.
pub fn release(world: &mut World, ship: Entity) {
    if let Some(mut dashboard) = world.get_mut::<Dashboard>(ship) {
        dashboard.hand = None;
    }
}

fn pull(world: &mut World, ship: Entity, grip: Grip, area: Area, ray: Ray) {
    if let Some((_, place)) = area.meet(ray) {
        put_lever(world, ship, grip.lever, grip.engine, grip.value(place.y));
    }
}
// ANCHOR_END: hand

/// Gives a ship the panels, the cockpit and the instruments that belong to its design.
pub(crate) fn install(ship: &mut EntityWorldMut, design: &Design) {
    ship.remove::<(
        Panels,
        VirtualCockpit,
        Dashboard,
        CockpitLight,
        BallSettings,
        AirPilot,
    )>();
    let mesh = design.meshes.first().map_or("", |(mesh, _)| mesh);
    if mesh.starts_with("DG/deltaglider") {
        let has_ramjets = !design.ramjets.is_empty();
        ship.insert((
            Panels(glider::panels(has_ramjets).into()),
            VirtualCockpit(cockpit::room(has_ramjets).into()),
            Dashboard::default(),
            CockpitLight::default(),
            AirPilot::default(),
        ));
    } else if mesh == "ShuttleA/ShuttleA" {
        ship.insert((
            Panels(shuttle_a::panels().into()),
            VirtualCockpit(shuttle_a::room().into()),
            Dashboard::default(),
            BallSettings::default(),
        ));
    } else if design.role == Some(Role::Orbiter) {
        ship.insert((
            VirtualCockpit(atlantis::room().into()),
            Dashboard::default(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use orbiter_core::hud::Mode;
    use orbiter_core::lamps::Lamp;
    use orbiter_core::ships::delta_glider;
    use orbiter_core::vessel::{Device, Group};

    use super::*;
    use crate::animations::Turn;
    use crate::cockpit_light::Flood;
    use crate::engines::parts_with;
    use crate::orders::{Dial, Toggle};
    use crate::pilot::Focus;
    use crate::vessels::{Throttle, Thruster, equip};
    use crate::{SimulationPlugin, advance};

    fn glider(has_ramjets: bool) -> (App, Entity, Arc<[Panel]>) {
        ship_of(&delta_glider(has_ramjets))
    }

    /// A ship in space, and its panels.
    pub(super) fn ship_of(design: &Design) -> (App, Entity, Arc<[Panel]>) {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 0.0 });
        let world = app.world_mut();
        let ship = world.spawn_empty().id();
        equip(world, ship, design);
        world.insert_resource(Focus(Some(ship)));
        let Panels(panels) = world.get::<Panels>(ship).expect("panels").clone();
        (app, ship, panels)
    }

    pub(super) fn at(x: f64, y: f64) -> Ray {
        Ray::onto(DVec2::new(x, y))
    }

    /// Presses something for a moment.
    pub(super) fn click(
        app: &mut App,
        ship: Entity,
        panel: &Panel,
        x: f64,
        y: f64,
    ) -> bool {
        let is_there = touch(app.world_mut(), ship, &panel.console, at(x, y));
        release(app.world_mut(), ship);
        is_there
    }

    pub(super) fn read(app: &App, ship: Entity, reading: Reading) -> f64 {
        let world = app.world();
        Cockpit { world, ship }.read(reading, 0)
    }

    #[test]
    fn a_hand_opens_doors_and_turns_dials() {
        let (mut app, ship, panels) = glider(false);
        let [main, overhead] = &*panels else {
            panic!("two panels")
        };
        assert!(!click(&mut app, ship, main, 641.0, 20.0), "nothing there");

        // The gear is down at the beginning.
        let gear = [
            Reading::Goal(Device::Gear),
            Reading::Blink(Device::Gear, 1.0),
        ];
        let see = |app: &App| gear.map(|reading| read(app, ship, reading));
        let before = see(&app);
        assert!(click(&mut app, ship, main, 109.0, 480.0));
        assert_eq!(see(&app)[0], 1.0 - before[0]);
        let mut lamps = Vec::new();
        for _ in 0..10 {
            advance(app.world_mut(), 0.25);
            lamps.push(see(&app)[1]);
        }
        assert!(lamps.contains(&0.0) && lamps.contains(&2.0), "{lamps:?}");
        for _ in 0..40 {
            advance(app.world_mut(), 0.25);
        }
        assert_eq!(see(&app), [1.0 - before[0]; 2]);

        // From turning to moving, and there the dial ends.
        for expected in [2.0, 2.0] {
            assert!(click(&mut app, ship, main, 135.0, 90.0));
            assert_eq!(read(&app, ship, Reading::Thrusters), expected);
        }
        for expected in [1.0, 0.0, 0.0] {
            assert!(click(&mut app, ship, main, 105.0, 90.0));
            assert_eq!(read(&app, ship, Reading::Thrusters), expected);
        }

        // Search lights and valves above.
        for (y, expected) in [(200.0, 1.0), (240.0, 0.0), (240.0, -1.0), (200.0, 0.0)] {
            assert!(click(&mut app, ship, overhead, 720.0, y));
            assert_eq!(read(&app, ship, Reading::SearchLight), expected);
        }
        assert_eq!(read(&app, ship, Reading::On(Toggle::Valve(3))), -1.0);
        assert!(click(&mut app, ship, overhead, 540.0, 50.0));
        assert_eq!(read(&app, ship, Reading::On(Toggle::Valve(3))), 1.0);
    }

    #[test]
    fn a_hand_between_two_levers_takes_both() {
        let (mut app, ship, panels) = glider(true);
        let main = &panels[0];
        let engines = |app: &App| {
            let levers = [0, 1].map(|engine| Reading::Engine(Lever::Main, engine));
            levers.map(|lever| read(app, ship, lever))
        };
        for (x, y, expected) in [
            (30.0, 122.0 + 117.0 - 54.0, [0.5, 0.5]),
            (8.0, 122.0 + 9.0, [1.0, 0.5]),
            (50.0, 122.0 + 125.0, [1.0, 0.0]),
            (30.0, 122.0 + 125.0, [0.0, 0.0]),
        ] {
            assert!(click(&mut app, ship, main, x, y));
            advance(app.world_mut(), 0.1);
            let seen = engines(&app).map(|level| (level * 1e6).round() / 1e6);
            assert_eq!(seen, expected);
        }

        // What a hand holds follows it, also beyond the end of the lever.
        let world = app.world_mut();
        assert!(touch(world, ship, &main.console, at(8.0, 200.0)));
        hold(world, ship, at(500.0, -900.0), 0.1);
        release(world, ship);
        hold(world, ship, at(8.0, 238.0), 0.1);
        advance(world, 0.1);
        assert_eq!(engines(&app), [1.0, 0.0]);
    }

    #[test]
    fn a_hand_sets_the_autopilot_for_the_atmosphere() {
        let (mut app, ship, panels) = glider(false);
        let main = &panels[0];
        let text = |app: &App, goal| {
            let pilot = app.world().get::<AirPilot>(ship).expect("an autopilot");
            pilot.text(goal)
        };
        let right = 144.0;
        let mut hold_for = |goal, y: f64, seconds: f64| {
            let world = app.world_mut();
            assert!(touch(world, ship, &main.console, at(right, y)));
            for _ in 0..(seconds * 60.0) as usize {
                hold(world, ship, at(right, y), 1.0 / 60.0);
            }
            release(world, ship);
            text(&app, goal)
        };
        // A step after a tenth of a second, and another one after each further tenth.
        assert_eq!(hold_for(Goal::Altitude, 174.0, 0.55), "  5.0 ");
        // Ten steps of 1 in the first second, three in the next one, and then the tens: at
        // 2.2 s it is 20, and every half second it is ten more.
        assert_eq!(hold_for(Goal::Altitude, 174.0, 5.0), " 70.0 ");
        // The speed is 0.2 √t radians per second. After a second these are 2/3 of 0.2
        // radians, or 7.6 degrees.
        assert_eq!(hold_for(Goal::Heading, 266.0, 1.0), "008");
        let course = Cockpit {
            world: app.world(),
            ship,
        };
        let heading = app.world().get::<AirPilot>(ship).expect("an autopilot");
        assert_eq!(course.dials().course, heading.value(Goal::Heading));

        let follows = Reading::Follows(Goal::Altitude);
        assert_eq!(read(&app, ship, follows), 0.0);
        assert!(click(&mut app, ship, main, 97.0, 156.0));
        assert_eq!(read(&app, ship, follows), 1.0);
        let letters = [0, 1, 2, 3, 4, 5].map(|place| {
            let letter = Reading::Letter(Goal::Altitude, place);
            read(&app, ship, letter)
        });
        assert_eq!(letters, [14.0, 7.0, 0.0, 10.0, 0.0, 14.0]);
    }

    #[test]
    fn a_spring_brings_a_switch_back() {
        let (mut app, ship, panels) = glider(false);
        let main = &panels[0];
        let number = main.console.elements.iter().position(|element| {
            let mut acts = element.touch.iter().map(|(_, act)| *act);
            acts.any(|act| {
                act == Act::Order(Order::Operate(Device::Ladder, Turn::Open))
            })
        });
        let number = number.expect("a switch for the ladder");
        let see = |app: &App| {
            let world = app.world();
            Cockpit { world, ship }.read(Reading::Hand, number)
        };
        assert_eq!(see(&app), 0.0);
        assert!(touch(
            app.world_mut(),
            ship,
            &main.console,
            at(1180.0, 540.0)
        ));
        assert_eq!(see(&app), -1.0);
        release(app.world_mut(), ship);
        assert_eq!(see(&app), 0.0);
        assert_eq!(read(&app, ship, Reading::Goal(Device::Ladder)), 0.0);
    }

    #[test]
    fn instruments_measure_what_changes() {
        let (mut app, _, ship) = crate::docking::tests::glider();
        let world = app.world_mut();
        refresh(world, ship);
        let dials = Cockpit { world, ship }.dials();
        assert_eq!(dials.acceleration, DVec3::ZERO);
        // The nose goes up.
        let pitch = Control::Fire(Group::PitchUp);
        for _ in 0..5 {
            let mut pilot = world.get_mut::<Pilot>(ship).expect("a pilot");
            pilot.hold(pitch, 1.0);
            advance(world, 0.1);
            refresh(world, ship);
        }
        let cockpit = Cockpit { world, ship };
        let dials = cockpit.dials();
        assert!(dials.spin.x.abs() > 0.01, "{dials:?}");
        let expected = dials.spin.x / 0.5;
        let error = dials.acceleration.x / expected - 1.0;
        assert!(error.abs() < 1e-3, "{dials:?}");
        // The torque of the thrusters explains it.
        let engines = parts_with::<Thruster>(world, ship);
        let torques = engines.into_iter().filter_map(|engine| {
            let level = world.get::<Throttle>(engine)?.level;
            let Thruster(engine) = world.get(engine)?;
            Some(engine.torque(engine.force(level, 0.0)).x)
        });
        let expected: f64 = torques.sum();
        assert!(
            (dials.torque.x / expected - 1.0).abs() < 1e-3,
            "{dials:?} {expected}"
        );
        // The fuel that flows away is written on the panel.
        assert_eq!(
            cockpit.write(Text::Fuel(&[0, 1]), &dials).marks().count(),
            6
        );
        let flow = world.get::<Dashboard>(ship).expect("a dashboard").flows[1];
        assert!(flow > 0.1, "{flow}");
    }

    /// The middle of an area, seen by the pilot.
    pub(super) fn toward(room: &Room, area: &Area, height: f64) -> Ray {
        let from = room.chairs[0].eyes;
        let place = area.corner + 0.5 * area.right + height * area.down;
        Ray {
            from,
            way: place - from,
        }
    }

    /// Something that a hand can do in the cockpit, and where.
    fn find(room: &Room, act: Act) -> Area {
        let elements = room.console.elements.iter();
        let mut touch = elements.flat_map(|element| &element.touch);
        let found = touch.find(|(_, other)| *other == act);
        found.unwrap_or_else(|| panic!("nowhere {act:?}")).0
    }

    #[test]
    fn a_pilot_reaches_everything_in_the_cockpit() {
        let (mut app, ship, _) = glider(true);
        let world = app.world_mut();
        world.init_resource::<crate::hud::HeadUp>();
        let VirtualCockpit(room) = world.get(ship).expect("a cockpit");
        let room = room.clone();
        let press = |app: &mut App, act| {
            let ray = toward(&room, &find(&room, act), 0.5);
            assert!(touch(app.world_mut(), ship, &room.console, ray), "{act:?}");
            release(app.world_mut(), ship);
        };
        for (order, reading, expected) in [
            (Order::Next(Dial::Flood), Reading::Flood, 1.0),
            (Order::Previous(Dial::Flood), Reading::Flood, 0.0),
            (
                Order::Put(Toggle::Labels, true),
                Reading::On(Toggle::Labels),
                1.0,
            ),
            (
                Order::Put(Toggle::Lamp(Lamp::Strobe), true),
                Reading::On(Toggle::Lamp(Lamp::Strobe)),
                1.0,
            ),
            (Order::Next(Dial::RudderDial), Reading::Rudders, 2.0),
            (Order::Next(Dial::RudderDial), Reading::RudderDial, 2.0),
            (Order::Next(Dial::RudderDial), Reading::Rudders, 1.0),
            (
                Order::HeadUp(Mode::Docking),
                Reading::HeadUp(Mode::Docking),
                1.0,
            ),
            (
                Order::Operate(Device::NoseCone, Turn::Open),
                Reading::Goal(Device::NoseCone),
                1.0,
            ),
            (
                Order::Operate(Device::Hatch, Turn::Open),
                Reading::Put(Device::Hatch),
                1.0,
            ),
        ] {
            press(&mut app, Act::Order(order));
            assert_eq!(read(&app, ship, reading), expected, "{reading:?}");
        }
        assert_eq!(
            app.world()
                .get::<CockpitLight>(ship)
                .and_then(|light| light.lamp),
            None::<Flood>
        );

        // The hand pushes the lever of the hover engines forward, and turns a knob.
        let grip = room
            .console
            .elements
            .iter()
            .flat_map(|element| &element.touch);
        let mut grip = grip.filter_map(|&(area, act)| match act {
            Act::Pull(grip) if grip.lever == Lever::Hover => Some((area, grip)),
            _ => None,
        });
        let (area, _) = grip.next().expect("a lever");
        let world = app.world_mut();
        assert!(touch(
            world,
            ship,
            &room.console,
            toward(&room, &area, 0.72)
        ));
        assert_eq!(read(&app, ship, Reading::Engine(Lever::Hover, 0)), 0.0);
        let world = app.world_mut();
        hold(world, ship, toward(&room, &area, 0.37), 0.1);
        release(world, ship);
        advance(world, 0.1);
        let level = read(&app, ship, Reading::Engine(Lever::Hover, 0));
        assert!((level - 0.5).abs() < 1e-9, "{level}");
        let brighter = Act::Dim(Dimmer::Lamp, 0.3);
        let ray = toward(&room, &find(&room, brighter), 0.5);
        let world = app.world_mut();
        assert!(touch(world, ship, &room.console, ray));
        hold(world, ship, ray, 0.5);
        let level = read(&app, ship, Reading::Dimmer(Dimmer::Lamp));
        assert!((level - 0.85).abs() < 1e-9, "{level}");
    }

    #[test]
    fn a_lever_shows_what_the_engine_does() {
        let (mut app, ship, _) = glider(false);
        // Behind closed doors, the retro engines stay off.
        let doors = Order::Operate(Device::RetroDoors, Turn::Open);
        obey(app.world_mut(), ship, doors);
        advance(app.world_mut(), 60.0);
        for (value, expected) in
            [(0.0, 1.0 / 3.0), (1.0, 1.0), (-1.0, 0.0), (0.5, 2.0 / 3.0)]
        {
            put_lever(app.world_mut(), ship, Lever::Main, Some(1), value);
            advance(app.world_mut(), 0.1);
            let place = read(&app, ship, Reading::Handle(1));
            assert!((place - expected).abs() < 1e-6, "{value}: {place}");
        }
    }

    #[test]
    fn everybody_sees_the_others() {
        let room = cockpit::room(false);
        let mut crew = Crew::new(&delta_glider(false).seats);
        crew.board(&[1, 3]);
        // The pilot sees the first and the third passenger, who sit in the seats 1 and 2.
        let unseen: Vec<_> = room.unseen(Some(&crew), 0).collect();
        assert_eq!(unseen, [83, 84, 73, 80, 75, 82]);
        let unseen: Vec<_> = room.unseen(Some(&crew), 2).collect();
        assert_eq!(unseen, [74, 81, 73, 80, 75, 82]);
        // Whoever has a neighbor on the left is the right neighbor of that seat.
        for (number, chair) in room.chairs.iter().enumerate().skip(1) {
            if let Some(left) = chair.neighbors[0] {
                assert_eq!(room.chairs[left].neighbors[1], Some(number));
            }
        }
    }

    /// Everything is where the original has it.
    #[test]
    fn the_cockpit_is_that_of_the_original() {
        /// Half a millimeter.
        const NEAR: f64 = 5e-4;
        let golden = orbiter_golden::section("panel", "room");
        let places = |value: &orbiter_golden::Value| -> Vec<DVec3> {
            let places = value.as_array().expect("places").iter();
            places
                .map(|place| {
                    let number = |axis: usize| place[axis].as_f64().expect("a number");
                    DVec3::new(number(0), number(1), number(2))
                })
                .collect()
        };
        let elements = cockpit::room(true).console.elements;
        // The first and the last corner of all that a hand can touch on one element.
        let touched = elements.iter().filter_map(|element| {
            let (first, _) = element.touch.first()?;
            let (last, _) = element.touch.last()?;
            Some([first.corner, last.corner + last.right + last.down])
        });
        let touched: Vec<_> = touched.collect();
        let parts = elements.iter().flat_map(|element| &element.parts);
        let turned = parts.filter_map(|part| match part.shows {
            Shows::Value(_, Change::Turn { hinge, axis, .. }) => Some([hinge, axis]),
            _ => None,
        });
        // Buttons are pressed along an axis through their middle.
        let pressed = elements.iter().filter_map(|element| {
            let (area, Act::Order(_)) = element.touch.first()? else {
                return None;
            };
            let middle = area.corner + 0.5 * (area.right + area.down);
            Some([middle, area.down.cross(area.right).normalize()])
        });
        let hinges: Vec<_> = turned.chain(pressed).collect();

        let mut missing = Vec::new();
        for (name, value) in golden.as_object().expect("names") {
            let places = places(value);
            let is_there = if name.ends_with("area") {
                let ours = |[first, last]: &[DVec3; 2]| {
                    first.distance(places[2]) < NEAR && last.distance(places[1]) < NEAR
                };
                touched.iter().any(ours)
            } else {
                let ours = |[hinge, axis]: &[DVec3; 2]| {
                    hinge.distance(places[0]) < NEAR && axis.dot(places[1]) > 0.9999
                };
                hinges.iter().any(ours)
            };
            if !is_there {
                missing.push(name.as_str());
            }
        }
        // What is not ported, the instruments without a hinge, and the common areas of
        // buttons that have an area each here.
        let known = [
            "GIMBAL",
            "HOVER_",
            "HOVERMODE",
            "COOLING",
            "HUDRETRACT",
            "HUD_BRIGHTNESS",
            "PUMP_SWITCH",
            "VC_AOA",
            "VC_VS",
            "VC_HSI",
            "HUD_BUTTONS",
            "NAV_BUTTONS",
        ];
        missing.retain(|name| !known.iter().any(|known| name.contains(known)));
        assert!(missing.is_empty(), "{missing:#?}");
    }

    /// Every corner that a panel or the cockpit moves is there.
    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn the_panels_fit_to_their_meshes() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
        let orbiter = orbiter_core::files::Installation::new(root);
        // How much the units on a sheet may be higher than wide, or the other way round.
        let ships = [
            (glider::panels(false), cockpit::room(false), 1.45),
            (glider::panels(true), cockpit::room(true), 1.45),
            (shuttle_a::panels(), shuttle_a::room(), 1.03),
        ];
        for (panels, room, most) in ships {
            let eyes = room.chairs[0].eyes;
            let panels = panels.into_iter().map(|panel| (panel.console, None));
            for (console, eyes) in panels.chain([(room.console, Some(eyes))]) {
                let mesh = console.mesh.model(&orbiter);
                let groups = mesh.expect("a mesh").groups;
                for part in console.elements.iter().flat_map(|element| &element.parts) {
                    let count = groups[part.group].corners.len();
                    let Range { start, end } = part.corners;
                    // The ball has no corners in the file.
                    assert!(start < count || start == end, "{part:?}");
                    assert!(end <= count || end == usize::MAX, "{part:?}");
                }
                for &(side, group) in &console.screens {
                    assert_eq!(groups[group].corners.len(), 4, "{side:?}");
                }
                for sheet in &console.sheets {
                    let area = sheet.spot.area(&groups).expect("a place for a text");
                    let is_front = match eyes {
                        Some(eyes) => {
                            let front = area.right.cross(area.down);
                            front.dot(eyes - area.corner) > 0.0
                        }
                        None => area.right.x > 0.0,
                    };
                    assert!(is_front, "{sheet:?}");
                    // Nothing is written askew. The places in a file are rounded, and so
                    // it cannot be better than a twentieth of a millimeter.
                    let [width, height] = [area.right, area.down].map(DVec3::length);
                    let askew = area.right.dot(area.down).abs() / width;
                    assert!(askew < f64::max(1e-3 * height, 5e-5), "{sheet:?} {askew}");
                    let stretch = width / height / (sheet.size.x / sheet.size.y);
                    assert!(stretch.max(1.0 / stretch) < most, "{sheet:?} {stretch}");
                }
            }
        }
    }
}
