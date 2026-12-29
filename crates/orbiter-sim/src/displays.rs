//! The multifunction displays of the cockpit: which mode each one shows, what its
//! buttons do, and when it is drawn again.
//!
//! Port of: Src/Orbiter/Mfd.cpp, Src/Orbiter/Pane.cpp
//! Not ported: names typed on the keyboard; more than twelve functions in a mode; displays in
//!   windows of their own and on panels (Volume 4)
//!
//! How a page looks is decided in [`orbiter_core::mfd`].

pub mod align;
pub mod docking;
pub mod hsi;
pub mod map;
pub mod orbit;
pub mod radios;
pub mod surface;
pub mod sync;
pub mod transfer;
pub mod vtol;

use std::array;

use bevy::prelude::*;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::mfd::{self, BUTTONS, Button, Knob};
use orbiter_core::scenario::Notes;
use orbiter_core::sketch::{Align, Sketch};
use orbiter_core::vessel::Group;

use crate::bases::SurfaceBase;
use crate::celestials::{Mass, Orbits, Radius, Sky};
use crate::pilot::Focus;
use crate::ships::Ship;
use crate::vessels::{Parts, Thruster, ThrusterGroup};
use crate::{Clock, State};

// ANCHOR: cockpit
/// What the instruments of a ship can see. They look at the world and cannot change it.
#[derive(Clone, Copy)]
pub struct Cockpit<'w> {
    /// The world around the ship.
    pub world: &'w World,
    /// The ship.
    pub ship: Entity,
}

impl<'w> Cockpit<'w> {
    /// The simulated time.
    pub fn clock(self) -> &'w Clock {
        self.world.resource()
    }

    /// The body around which something moves.
    pub fn center(self, thing: Entity) -> Option<Entity> {
        self.world.get::<Orbits>(thing).map(|orbits| orbits.0)
    }

    /// Where something is, in the global frame.
    pub fn place(self, thing: Entity) -> Option<DVec3> {
        self.world.get::<State>(thing).map(|state| state.position)
    }

    /// How something moves relative to a body.
    pub fn motion(self, thing: Entity, center: Entity) -> Option<StateVector> {
        let [thing, center] =
            [thing, center].map(|entity| self.world.get::<State>(entity));
        Some(StateVector::from(*thing?) - StateVector::from(*center?))
    }

    /// The mass of a body, or of a ship with everything in its tanks, in kilograms.
    pub fn mass(self, thing: Entity) -> Option<f64> {
        self.world.get::<Mass>(thing).map(|mass| mass.0)
    }

    /// The gravitational parameter of a body, G · m.
    pub fn mu(self, body: Entity) -> Option<f64> {
        self.mass(body).map(|mass| GRAVITATIONAL_CONSTANT * mass)
    }

    /// The largest thrust of a group of engines, in newtons.
    pub fn thrust(self, kind: Group) -> f64 {
        let parts = self.world.get::<Parts>(self.ship);
        let parts = parts.into_iter().flat_map(|parts| parts.iter());
        let mut groups = parts.filter_map(|part| self.world.get::<ThrusterGroup>(part));
        let group = groups.find(|group| group.kind == kind);
        let members = group.into_iter().flat_map(|group| &group.thrusters);
        members
            .filter_map(|&member| Some(self.world.get::<Thruster>(member)?.0.thrust))
            .sum()
    }

    /// The mean radius of a body.
    pub fn radius(self, body: Entity) -> Option<f64> {
        self.world.get::<Radius>(body).map(|radius| radius.0)
    }

    /// A name for the screen.
    pub fn name(self, thing: Entity) -> &'w str {
        self.world.get::<Name>(thing).map_or("-", Name::as_str)
    }

    /// The Sun, the planets and the moons, beginning with the nearest one.
    pub fn bodies(self) -> Vec<Entity> {
        let sky = self.world.get_resource::<Sky>();
        self.nearest_first(sky.map_or(&[][..], Sky::entities).iter().copied())
    }

    /// All other ships, beginning with the nearest one.
    pub fn ships(self) -> Vec<Entity> {
        let ships = self.world.try_query_filtered::<Entity, With<Ship>>();
        let ships = ships
            .into_iter()
            .flat_map(|mut ships| ships.iter(self.world).collect::<Vec<_>>());
        self.nearest_first(ships.filter(|ship| *ship != self.ship))
    }

    /// Everything that moves around a body, except the ship itself, beginning with the
    /// nearest one.
    pub fn around(self, center: Entity) -> Vec<Entity> {
        let mut things = self.ships();
        things.extend(self.bodies());
        let is_there = |thing: &Entity| self.center(*thing) == Some(center);
        self.nearest_first(things.into_iter().filter(is_there))
    }

    fn nearest_first(self, things: impl Iterator<Item = Entity>) -> Vec<Entity> {
        let mut things: Vec<_> = things
            .filter_map(|thing| {
                let away = self.motion(thing, self.ship)?.position.length();
                Some((away, thing))
            })
            .collect();
        things.sort_by(|(one, _), (other, _)| one.total_cmp(other));
        things.into_iter().map(|(_, thing)| thing).collect()
    }
}
// ANCHOR_END: cockpit

// ANCHOR: instrument
/// What everybody has to know about a mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct About {
    /// The name on the page with all modes.
    pub name: &'static str,
    /// The name in a scenario, after `TYPE`.
    pub kind: &'static str,
    /// The key that chooses it on this page.
    pub key: char,
}

/// A mode of a display. It remembers its own settings. C++: class `Instrument`.
pub trait Instrument: Send + Sync {
    /// Its names and its key.
    fn about(&self) -> About;

    /// What the buttons do, twelve at most.
    fn buttons(&self) -> &[Button];

    /// Draws the screen.
    fn draw(&self, cockpit: Cockpit) -> Sketch;

    /// Looks at the world before every picture. A mode that shows how something changes
    /// has to remember what it saw the last time.
    fn observe(&mut self, _cockpit: Cockpit) {}

    /// Does what a button says.
    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer;

    /// The pilot has chosen something from the list that `press` returned for this key.
    fn choose(&mut self, _key: char, _choice: Entity) {}

    /// Reads the settings from a scenario. The function finds a body or a ship by its
    /// name.
    fn read(&mut self, _notes: &Notes, _find: &dyn Fn(&str) -> Option<Entity>) {}

    /// Where the pilot wants to fly. If it is a base, the head-up display marks it.
    fn destination(&self) -> Option<Entity> {
        None
    }

    /// How long a picture is good for, in seconds of the simulation. C++: `instrDT`.
    fn interval(&self) -> f64 {
        0.5
    }
}

/// What a mode answers when a button is pressed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// This does nothing now.
    Ignored,
    /// The settings have changed.
    Done,
    /// The pilot has to choose one of these.
    Ask(&'static str, Vec<Entity>),
}
// ANCHOR_END: instrument

/// The screen of a mode that has nothing to show here.
fn nothing(title: &str) -> Sketch {
    let mut sketch = mfd::page(title);
    mfd::write(&mut sketch, [18.0, 10.0], Align::Middle, "no data");
    sketch
}

// ANCHOR: mfd
/// What is on a screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Page {
    /// The mode.
    #[default]
    Mode,
    /// All modes, to choose one.
    Modes,
    /// What the buttons of the mode do.
    Menu,
    /// Something to choose for the mode.
    List(List),
}

/// A question that a mode has asked.
#[derive(Clone, Debug, PartialEq, Eq)]
struct List {
    /// The key to which this is the answer.
    key: char,
    title: &'static str,
    choices: Vec<Entity>,
    /// How many of them were on the pages before.
    turned: usize,
}

/// One display. C++: `MFDspec` and the common part of `Instrument`.
pub struct Mfd {
    is_on: bool,
    page: Page,
    /// The number of the mode in the list.
    mode: usize,
    modes: Vec<Box<dyn Instrument>>,
    picture: Option<Picture>,
    /// How often the button that is held now has counted again.
    held: u32,
}

/// What a display has shown last.
struct Picture {
    screen: Sketch,
    /// When it was drawn, in seconds of the simulation.
    time: f64,
    /// How long ago that was for the pilot, in seconds.
    age: f64,
}
// ANCHOR_END: mfd

// ANCHOR: displays
/// The two displays of the cockpit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    /// The left one.
    Left,
    /// The right one.
    Right,
}

impl Side {
    /// Both of them.
    pub const BOTH: [Self; 2] = [Self::Left, Self::Right];
}

/// All displays. They belong to the pilot and not to a ship: whoever changes to another
/// ship finds the same settings there.
#[derive(Resource)]
pub struct Displays {
    mfds: [Mfd; 2],
    /// Makes each mode, with its first settings.
    makers: Vec<fn() -> Box<dyn Instrument>>,
    /// The ship for which the pictures were drawn.
    ship: Option<Entity>,
}

impl Default for Displays {
    fn default() -> Self {
        Self {
            mfds: array::from_fn(|_| Mfd::new(&[])),
            makers: Vec::new(),
            ship: None,
        }
    }
}

impl Displays {
    /// Adds a mode to every display. C++: `Instrument::RegisterBuiltinModes`,
    /// `oapiRegisterMFDMode`.
    pub fn offer<I: Instrument + Default + 'static>(&mut self) {
        let make = || -> Box<dyn Instrument> { Box::<I>::default() };
        self.makers.push(make);
        for mfd in &mut self.mfds {
            mfd.modes.push(make());
        }
    }

    /// Everything off, and all settings as at the beginning.
    pub fn restart(&mut self) {
        self.mfds = array::from_fn(|_| Mfd::new(&self.makers));
    }

    /// The base that the pilot has chosen in some mode, even if this is not on the
    /// screen now.
    /// C++: `Vessel::landtgt`.
    pub fn destination<'w>(&self, world: &'w World) -> Option<&'w SurfaceBase> {
        let modes = self.mfds.iter().flat_map(|mfd| &mfd.modes);
        let mut goals = modes.filter_map(|mode| mode.destination());
        goals.find_map(|goal| world.get::<SurfaceBase>(goal))
    }

    /// One of the displays.
    pub fn at(&self, side: Side) -> &Mfd {
        match side {
            Side::Left => &self.mfds[0],
            Side::Right => &self.mfds[1],
        }
    }

    /// One of the displays, to change it.
    pub fn at_mut(&mut self, side: Side) -> &mut Mfd {
        match side {
            Side::Left => &mut self.mfds[0],
            Side::Right => &mut self.mfds[1],
        }
    }
}
// ANCHOR_END: displays

impl Mfd {
    fn new(makers: &[fn() -> Box<dyn Instrument>]) -> Self {
        Self {
            is_on: false,
            page: Page::default(),
            mode: 0,
            modes: makers.iter().map(|make| make()).collect(),
            picture: None,
            held: 0,
        }
    }

    /// The mode, unless the display is off.
    fn mode(&self) -> Option<&dyn Instrument> {
        let mode = self.modes.get(self.mode).filter(|_| self.is_on)?;
        Some(&**mode)
    }

    /// Switches on, in the mode and with the settings of a scenario.
    pub fn open(&mut self, notes: &Notes, find: &dyn Fn(&str) -> Option<Entity>) {
        let kind = notes.get("TYPE").unwrap_or_default();
        let mut kinds = self.modes.iter().map(|mode| mode.about().kind);
        // An add-on of the original may have a mode that we do not know.
        if let Some(number) = kinds.position(|other| other.eq_ignore_ascii_case(kind)) {
            self.is_on = true;
            self.mode = number;
            self.modes[number].read(notes, find);
        }
    }

    // ANCHOR: press
    /// Presses a button of the frame. C++: `Pane::MFDConsumeKeyBuffered` and
    /// `Instrument::ConsumeButton`.
    fn press(&mut self, knob: Knob, world: &mut World, ship: Entity) {
        let page = std::mem::take(&mut self.page);
        self.page = match (knob, page) {
            (Knob::Power, _) => {
                self.is_on = !self.is_on;
                Page::Mode
            }
            (_, page) if !self.is_on => page,
            (Knob::Select, Page::Mode | Page::Menu) => Page::Modes,
            (Knob::Menu, Page::Mode | Page::Modes) => Page::Menu,
            // The same button leads back.
            (Knob::Select | Knob::Menu, _) => Page::Mode,
            (Knob::Function(number), Page::Mode | Page::Menu) => {
                self.ask(number, world, ship)
            }
            (Knob::Function(number), Page::Modes) => {
                if number < self.modes.len() {
                    self.mode = number;
                }
                Page::Mode
            }
            (Knob::Function(number), Page::List(list)) => self.answer(number, list),
        };
        self.picture = None;
    }

    /// Tells the mode that one of its buttons has been pressed.
    fn ask(&mut self, number: usize, world: &mut World, ship: Entity) -> Page {
        let Some(mode) = self.modes.get_mut(self.mode) else {
            return Page::Mode;
        };
        let Some(&Button { key, .. }) = mode.buttons().get(number) else {
            return Page::Mode;
        };
        match mode.press(key, world, ship) {
            Answer::Ask(title, choices) if !choices.is_empty() => Page::List(List {
                key,
                title,
                choices,
                turned: 0,
            }),
            _ => Page::Mode,
        }
    }

    /// Tells the mode what the pilot has chosen, or turns to the next page of the list.
    fn answer(&mut self, number: usize, list: List) -> Page {
        if let Some(turned) = list.next_page().filter(|_| number + 1 == BUTTONS) {
            return Page::List(List { turned, ..list });
        }
        match (list.page().get(number), self.modes.get_mut(self.mode)) {
            (Some(&choice), Some(mode)) => {
                mode.choose(list.key, choice);
                Page::Mode
            }
            _ => Page::List(list),
        }
    }
    // ANCHOR_END: press

    /// The button for a key. C++: `Instrument::ConsumeKeyBuffered`.
    pub fn knob(&self, key: char) -> Option<Knob> {
        /// The keys for a list.
        const DIGITS: [char; BUTTONS] =
            ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '='];
        let number = match &self.page {
            Page::Mode | Page::Menu => {
                let mut buttons = self.mode()?.buttons().iter();
                buttons.position(|button| button.key == key)
            }
            Page::Modes => self.modes.iter().position(|mode| mode.about().key == key),
            Page::List(_) => DIGITS.iter().position(|digit| *digit == key),
        };
        number.map(Knob::Function)
    }

    /// How often a button counts now that is pressed, or that is still held.
    fn counts(&mut self, knob: Knob, again: bool) -> u32 {
        /// A button that is held for a second has counted again so often.
        const SECOND: u32 = 6;
        self.held = if again { self.held + 1 } else { 0 };
        let button = match (knob, &self.page, self.mode()) {
            (Knob::Function(number), Page::Mode, Some(mode)) => {
                mode.buttons().get(number)
            }
            _ => None,
        };
        match button {
            _ if !again => 1,
            Some(button) if button.speeds_up && self.held >= SECOND => 10,
            Some(button) => u32::from(button.repeats),
            None => 0,
        }
    }

    // ANCHOR: refresh
    /// Draws the screen again if the picture is too old. C++: `Instrument::Update`.
    fn refresh(&mut self, side: Side, cockpit: Cockpit, frame: f64) {
        /// Nobody can read more than ten pictures in a second.
        const SHORTEST: f64 = 0.1;
        let time = cockpit.clock().now();
        let interval = self.mode().map_or(f64::INFINITY, Instrument::interval);
        if let Some(picture) = &mut self.picture {
            picture.age += frame;
            // The time can also have jumped back.
            let is_old = (time - picture.time).abs() >= interval;
            if !is_old || picture.age < SHORTEST {
                return;
            }
        }
        if let Some(mode) = self.modes.get_mut(self.mode) {
            mode.observe(cockpit);
        }
        self.picture = self.draw(side, cockpit).map(|screen| Picture {
            screen,
            time,
            age: 0.0,
        });
    }
    // ANCHOR_END: refresh

    /// The page that is on the screen now, or nothing if the display is off.
    fn draw(&self, side: Side, cockpit: Cockpit) -> Option<Sketch> {
        let shift = match side {
            Side::Left => 'L',
            Side::Right => 'R',
        };
        let mode = self.mode()?;
        Some(match &self.page {
            Page::Mode => mode.draw(cockpit),
            Page::Modes => {
                let modes = self.modes.iter().map(|mode| mode.about());
                let rows = modes.map(|about| ([about.name, ""], about.key));
                mfd::list("MODES", shift, rows)
            }
            Page::Menu => {
                let rows = mode
                    .buttons()
                    .iter()
                    .map(|button| (button.help, button.key));
                mfd::list(mode.about().name, shift, rows)
            }
            Page::List(list) => {
                let names = list.page().iter().map(|choice| cockpit.name(*choice));
                let more = list.next_page().map(|_| "more");
                let rows = names.chain(more).map(|name| [name, ""]);
                mfd::list(list.title, shift, rows.zip("1234567890-=".chars()))
            }
        })
    }

    /// What the screen shows, or nothing if the display is off.
    pub fn picture(&self) -> Option<&Sketch> {
        self.picture.as_ref().map(|picture| &picture.screen)
    }

    /// What is on the buttons beside the screen.
    pub fn labels(&self) -> impl Iterator<Item = &str> {
        let mode = self.mode().filter(|_| self.page == Page::Mode);
        let buttons = mode.map_or(&[][..], |mode| mode.buttons());
        buttons.iter().map(|button| button.label)
    }
}

// ANCHOR: functions
/// Presses a button of a display, for the ship in which the pilot sits. A button that is
/// still held does it `again`, if it is one of those that go on.
pub fn press(world: &mut World, side: Side, knob: Knob, again: bool) {
    let Some(ship) = world.resource::<Focus>().0 else {
        return;
    };
    world.resource_scope(|world, mut displays: Mut<Displays>| {
        let mfd = displays.at_mut(side);
        for _ in 0..mfd.counts(knob, again) {
            mfd.press(knob, world, ship);
        }
    });
}

/// Draws all displays whose pictures are too old, after a frame of `frame` seconds.
pub fn refresh(world: &mut World, frame: f64) {
    let ship = world.resource::<Focus>().0;
    world.resource_scope(|world, mut displays: Mut<Displays>| {
        let is_new = std::mem::replace(&mut displays.ship, ship) != ship;
        for side in Side::BOTH {
            let mfd = displays.at_mut(side);
            if is_new {
                mfd.picture = None;
            }
            if let Some(ship) = ship {
                mfd.refresh(side, Cockpit { world, ship }, frame);
            }
        }
    });
}
// ANCHOR_END: functions

impl List {
    /// The choices on this page.
    fn page(&self) -> &[Entity] {
        let rest = &self.choices[self.turned..];
        match self.next_page() {
            // The last button turns the page.
            Some(_) => &rest[..BUTTONS - 1],
            None => rest,
        }
    }

    /// How many choices are before the next page, if one is needed.
    fn next_page(&self) -> Option<usize> {
        let rest = self.choices.len() - self.turned;
        (rest > BUTTONS).then(|| self.turned + BUTTONS - 1)
    }
}

pub(crate) fn plugin(app: &mut App) {
    let mut displays = Displays::default();
    displays.offer::<orbit::OrbitMode>();
    displays.offer::<surface::SurfaceMode>();
    displays.offer::<map::MapMode>();
    displays.offer::<hsi::HsiMode>();
    displays.offer::<vtol::VtolMode>();
    displays.offer::<docking::DockingMode>();
    displays.offer::<align::AlignMode>();
    displays.offer::<sync::SyncMode>();
    displays.offer::<transfer::TransferMode>();
    displays.offer::<radios::RadiosMode>();
    app.insert_resource(displays);
}

#[cfg(test)]
mod tests {
    use orbiter_core::constants::MJD_J2000;
    use orbiter_core::glam::DVec3;
    use orbiter_core::sketch::Mark;

    use super::*;
    use crate::{SimulationPlugin, advance};

    /// A mode that writes the time, and remembers a ship and a number.
    #[derive(Default)]
    struct Watch {
        target: Option<Entity>,
        count: u32,
    }

    impl Instrument for Watch {
        fn about(&self) -> About {
            About {
                name: "Watch",
                kind: "Watch",
                key: 'W',
            }
        }

        fn buttons(&self) -> &[Button] {
            const BUTTONS: [Button; 2] = [
                Button::new("TGT", 'T', ["Choose a ship", ""]),
                Button::new("+", 'P', ["Count", ""]).repeating(),
            ];
            &BUTTONS
        }

        fn draw(&self, cockpit: Cockpit) -> Sketch {
            mfd::page(&format!("{:.2} {}", cockpit.clock().now(), self.count))
        }

        fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer {
            match key {
                'T' => Answer::Ask("TARGET", Cockpit { world, ship }.ships()),
                'P' => {
                    self.count += 1;
                    Answer::Done
                }
                _ => Answer::Ignored,
            }
        }

        fn choose(&mut self, _key: char, choice: Entity) {
            self.target = Some(choice);
        }
    }

    /// A world with ships at 0, 1, 2 … kilometers, and a pilot in the first one.
    fn world(ships: u32) -> (App, Vec<Entity>) {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: MJD_J2000 });
        let world = app.world_mut();
        let ships: Vec<_> = (0..ships)
            .map(|number| {
                let state = State {
                    position: DVec3::X * 1e3 * f64::from(number),
                    ..default()
                };
                world
                    .spawn((Ship, state, Name::new(format!("S{number}"))))
                    .id()
            })
            .collect();
        world.insert_resource(Focus(ships.first().copied()));
        world.insert_resource(Displays::default());
        world.resource_mut::<Displays>().offer::<Watch>();
        (app, ships)
    }

    fn title(world: &World, side: Side) -> Option<String> {
        let picture = world.resource::<Displays>().at(side).picture()?;
        picture.marks().find_map(|(_, mark)| match mark {
            Mark::Words(words) => Some(words.text.clone()),
            _ => None,
        })
    }

    #[test]
    fn a_display_waits_for_both_clocks() {
        let (mut app, _) = world(1);
        let world = app.world_mut();
        press(world, Side::Left, Knob::Power, false);
        let mut pictures = |warp: f64, frame: f64, frames: u32| {
            world.resource_mut::<Clock>().set_warp(warp, 0.0);
            let mut seen: Vec<_> = (0..frames)
                .map(|_| {
                    advance(world, frame);
                    refresh(world, frame);
                    title(world, Side::Left)
                })
                .collect();
            seen.dedup();
            seen.len()
        };
        // Two seconds with 64 frames in each.
        assert_eq!(pictures(1.0, 1.0 / 64.0, 128), 4);
        // Now ten seconds pass in each of them: not 20 pictures in a second, but the
        // first frame after a tenth of a second.
        assert_eq!(pictures(10.0, 1.0 / 64.0, 128), 128 / 7 + 1);
        assert_eq!(title(world, Side::Right), None);
    }

    #[test]
    fn a_key_changes_the_picture_at_once() {
        let (mut app, _) = world(1);
        let world = app.world_mut();
        for knob in [Knob::Power, Knob::Function(1)] {
            press(world, Side::Right, knob, false);
        }
        refresh(world, 0.0);
        assert_eq!(title(world, Side::Right).as_deref(), Some("0.00 1"));
        press(world, Side::Right, Knob::Function(1), true);
        refresh(world, 0.0);
        assert_eq!(title(world, Side::Right).as_deref(), Some("0.00 2"));
        // This one does not go on.
        press(world, Side::Right, Knob::Power, true);
        refresh(world, 0.0);
        assert_eq!(title(world, Side::Right).as_deref(), Some("0.00 2"));
    }

    #[test]
    fn long_lists_have_pages() {
        let (mut app, ships) = world(25);
        let world = app.world_mut();
        for knob in [Knob::Power, Knob::Function(0)] {
            press(world, Side::Left, knob, false);
        }
        // Eleven ships and "more", eleven again, and the last two.
        for shown in [12, 12, 2] {
            let displays = world.resource::<Displays>();
            let cockpit = Cockpit {
                world,
                ship: ships[0],
            };
            let picture = displays.at(Side::Left).draw(Side::Left, cockpit).unwrap();
            // The title, and two rows for each choice.
            assert_eq!(picture.marks().count(), 1 + 2 * shown);
            if shown == 12 {
                press(world, Side::Left, Knob::Function(11), false);
            }
        }
        // Nothing is beside this button.
        press(world, Side::Left, Knob::Function(2), false);
        press(world, Side::Left, Knob::Function(1), false);
        let page = &world.resource::<Displays>().at(Side::Left).page;
        assert_eq!(*page, Page::Mode);
    }

    #[test]
    fn select_and_menu_lead_there_and_back() {
        let (mut app, _) = world(1);
        let world = app.world_mut();
        let mut page = |knob| {
            press(world, Side::Left, knob, false);
            world.resource::<Displays>().at(Side::Left).page.clone()
        };
        assert_eq!(page(Knob::Select), Page::Mode, "it is off");
        assert_eq!(page(Knob::Power), Page::Mode);
        assert_eq!(page(Knob::Select), Page::Modes);
        assert_eq!(page(Knob::Menu), Page::Menu);
        assert_eq!(page(Knob::Menu), Page::Mode);
        assert_eq!(page(Knob::Select), Page::Modes);
        assert_eq!(page(Knob::Function(0)), Page::Mode);
    }
}
