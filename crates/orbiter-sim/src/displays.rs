//! The multifunction displays of the cockpit: which mode each one shows, what its
//! buttons do, and when it is drawn again.
//!
//! Port of: Src/Orbiter/Mfd.cpp, Src/Orbiter/Pane.cpp
//! Not ported: more than twelve functions in a mode; displays in windows of their own
//!
//! How a page looks is decided in [`orbiter_core::mfd`].

pub mod align;
pub mod ascent;
pub mod docking;
pub mod hsi;
pub mod map;
pub mod orbit;
pub mod radios;
pub mod surface;
pub mod sync;
pub mod transfer;
pub mod vtol;

use std::mem::{discriminant, replace, take};
use std::{array, fmt};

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
use crate::ships::{Course, Ship};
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

    /// The same for a ship that may be on its way around this body. It knows its own way
    /// better than its place in space.
    pub fn course(self, ship: Entity, center: Entity) -> Option<StateVector> {
        let course = self.world.get::<Course>(ship);
        match course.filter(|_| self.center(ship) == Some(center)) {
            Some(course) => Some(course.0),
            None => self.motion(ship, center),
        }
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

    /// Whether this ship has it.
    fn is_for(&self, _cockpit: Cockpit) -> bool {
        true
    }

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

    /// The pilot has typed an answer to the question that `press` returned for this key.
    /// The result says whether the mode understands it.
    fn enter(&mut self, _key: char, _text: &str) -> bool {
        false
    }

    /// Reads the settings from a scenario. The function finds a body or a ship by its
    /// name.
    fn read(&mut self, _notes: &Notes, _find: &dyn Fn(&str) -> Option<Entity>) {}

    /// Writes them down, so that `read` understands them. The function knows the names.
    /// C++: `Instrument::WriteParams`.
    fn write(&self, _notes: &mut Notes, _name: &dyn Fn(Entity) -> String) {}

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
    /// The pilot has to type something. This is the question.
    Type(&'static str),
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
    /// The question to which somebody has to type an answer, and the key that asked it.
    question: Option<(char, &'static str)>,
    /// The numbers of the modes that this ship has.
    offer: Vec<usize>,
    /// How often somebody has asked for the next functions, if there are fewer buttons than
    /// functions. C++: `btnpage`, `modepage`.
    turned: usize,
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
/// A display of the cockpit. C++: `MFD_LEFT`, `MFD_RIGHT`, `MFD_USER1` and so on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    /// The left one.
    Left,
    /// The right one.
    Right,
    /// One more, from 3 to [`Side::COUNT`].
    Number(u8),
}

impl Side {
    /// The two that every cockpit has.
    pub const BOTH: [Self; 2] = [Self::Left, Self::Right];
    /// How many there can be. C++: `MAXMFD`.
    pub const COUNT: usize = 12;

    /// All of them, in their order.
    pub fn all() -> impl Iterator<Item = Self> {
        let others = (3..).take(Self::COUNT - Self::BOTH.len());
        Self::BOTH.into_iter().chain(others.map(Self::Number))
    }

    /// The name in a scenario, after `BEGIN_MFD`. C++: `mfdstr`.
    pub fn read(name: &str) -> Option<Self> {
        match name {
            _ if name.eq_ignore_ascii_case("Left") => Some(Self::Left),
            _ if name.eq_ignore_ascii_case("Right") => Some(Self::Right),
            _ => {
                let number = name.parse().ok()?;
                (3..=Self::COUNT)
                    .contains(&usize::from(number))
                    .then_some(Self::Number(number))
            }
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Left => 0,
            Self::Right => 1,
            Self::Number(number) => usize::from(number).clamp(3, Self::COUNT) - 1,
        }
    }
}

/// The name in a scenario.
impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Left => f.write_str("Left"),
            Self::Right => f.write_str("Right"),
            Self::Number(number) => number.fmt(f),
        }
    }
}

/// All displays. They belong to the pilot and not to a ship: whoever changes to another
/// ship finds the same settings there.
#[derive(Resource)]
pub struct Displays {
    mfds: [Mfd; Side::COUNT],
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
            mfd.offer.push(mfd.modes.len());
            mfd.modes.push(make());
        }
    }

    /// Everything off, and all settings as at the beginning.
    pub fn restart(&mut self) {
        self.mfds = array::from_fn(|_| Mfd::new(&self.makers));
        self.ship = None;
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
        &self.mfds[side.index()]
    }

    /// One of the displays, to change it.
    pub fn at_mut(&mut self, side: Side) -> &mut Mfd {
        &mut self.mfds[side.index()]
    }
}
// ANCHOR_END: displays

/// The keys for the rows of a list.
const DIGITS: [char; BUTTONS] =
    ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '='];
/// A button that is held for a second has counted again so often.
const SECOND: u32 = 6;
/// So many buttons are below a display that has no room for more.
pub const FEW: usize = 5;

/// The modes that belong to the original itself. All others are of the type `User`.
const BUILT_IN: [&str; 10] = [
    "Orbit", "Surface", "Map", "HSI", "Launch", "Docking", "OAlign", "OSync",
    "Transfer", "COM/NAV",
];

/// The kind of a display in a scenario. The modes of add-ons, and of the shuttle, have
/// their name in another line.
fn kind(notes: &Notes) -> &str {
    let kind = notes.get("TYPE").unwrap_or_default();
    let is_from_module = kind.eq_ignore_ascii_case("User");
    let module = notes.get("MODE").filter(|_| is_from_module);
    module.unwrap_or(kind)
}

impl Mfd {
    fn new(makers: &[fn() -> Box<dyn Instrument>]) -> Self {
        Self {
            is_on: false,
            page: Page::default(),
            mode: 0,
            modes: makers.iter().map(|make| make()).collect(),
            question: None,
            offer: (0..makers.len()).collect(),
            turned: 0,
            picture: None,
            held: 0,
        }
    }

    /// The mode, unless the display is off.
    fn mode(&self) -> Option<&dyn Instrument> {
        let mode = self.modes.get(self.mode).filter(|_| self.is_on)?;
        Some(&**mode)
    }

    /// The names of the mode, unless the display is off.
    pub fn about(&self) -> Option<About> {
        self.mode().map(Instrument::about)
    }

    /// Switches on, in the mode and with the settings of a scenario.
    pub fn open(&mut self, notes: &Notes, find: &dyn Fn(&str) -> Option<Entity>) {
        // An add-on of the original may have a mode that we do not know.
        if let Some(number) = self.number_of(kind(notes)) {
            self.is_on = true;
            self.mode = number;
            self.modes[number].read(notes, find);
        }
    }

    fn number_of(&self, kind: &str) -> Option<usize> {
        let mut kinds = self.modes.iter().map(|mode| mode.about().kind);
        kinds.position(|other| other.eq_ignore_ascii_case(kind))
    }

    /// The block of a scenario that opens this display as it is now, or none if it is off.
    /// `old` is the block from which it came. Lines that nobody here knows stay in it.
    /// C++: `Instrument::Write`.
    pub fn write(
        &self,
        old: Option<Notes>,
        name: &dyn Fn(Entity) -> String,
    ) -> Option<Notes> {
        let Some(mode) = self.mode() else {
            // Perhaps an add-on knows it.
            return old.filter(|old| self.number_of(kind(old)).is_none());
        };
        let own = mode.about().kind;
        let old = old.filter(|old| kind(old).eq_ignore_ascii_case(own));
        let mut notes = old.unwrap_or_else(|| {
            let mut notes = Notes::default();
            if BUILT_IN.contains(&own) {
                notes.set("TYPE", own);
            } else {
                notes.set("TYPE", "User");
                notes.set("MODE", own);
            }
            notes
        });
        mode.write(&mut notes, name);
        Some(notes)
    }

    /// Looks in which ship it is.
    fn look_around(&mut self, cockpit: Cockpit) {
        let modes = self.modes.iter().enumerate();
        let own = modes.filter(|(_, mode)| mode.is_for(cockpit));
        self.offer.clear();
        self.offer.extend(own.map(|(number, _)| number));
    }

    // ANCHOR: press
    /// Presses a button of the frame. C++: `Pane::MFDConsumeKeyBuffered` and
    /// `Instrument::ConsumeButton`.
    fn press(&mut self, knob: Knob, world: &mut World, ship: Entity) {
        let page = take(&mut self.page);
        self.question = None;
        let before = (self.mode, discriminant(&page));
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
                self.mode = self.offer.get(number).copied().unwrap_or(self.mode);
                Page::Mode
            }
            (Knob::Function(number), Page::List(list)) => self.answer(number, list),
        };
        if before != (self.mode, discriminant(&self.page)) {
            self.turned = 0;
        }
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
            Answer::Type(question) => {
                self.question = Some((key, question));
                Page::Mode
            }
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

    // ANCHOR: enter
    /// The question to which somebody has to type an answer.
    pub fn question(&self) -> Option<&'static str> {
        self.question.map(|(_, question)| question)
    }

    /// Gives an answer to it, or none if the pilot does not want to say anything. The
    /// result says whether the question is gone. C++: `InputBox::callback`.
    pub fn enter(&mut self, text: Option<&str>) -> bool {
        let mode = self.modes.get_mut(self.mode);
        let is_done = match (self.question, text, mode) {
            (Some((key, _)), Some(text), Some(mode)) => mode.enter(key, text),
            _ => true,
        };
        if is_done {
            self.question = None;
            self.picture = None;
        }
        is_done
    }
    // ANCHOR_END: enter

    /// The modes that this ship has.
    fn offered(&self) -> impl Iterator<Item = About> {
        self.offer.iter().map(|&mode| self.modes[mode].about())
    }

    /// The button for a key. C++: `Instrument::ConsumeKeyBuffered`.
    pub fn knob(&self, key: char) -> Option<Knob> {
        let number = match &self.page {
            Page::Mode | Page::Menu => {
                let mut buttons = self.mode()?.buttons().iter();
                buttons.position(|button| button.key == key)
            }
            Page::Modes => self.offered().position(|mode| mode.key == key),
            Page::List(_) => DIGITS.iter().position(|digit| *digit == key),
        };
        number.map(Knob::Function)
    }

    // ANCHOR: few
    /// What a button does that is below a display with only [`FEW`] of them, and what is
    /// written on it. Beside a list it is the key for its row.
    pub fn below(&self, button: usize) -> Option<(Knob, String)> {
        let number = self.turned * FEW + button;
        let mode = self.mode()?;
        let label = match &self.page {
            Page::Mode | Page::Menu => mode.buttons().get(number)?.label.to_owned(),
            Page::Modes => self.offered().nth(number)?.key.to_string(),
            Page::List(list) => {
                let rows = list.page().len() + usize::from(list.next_page().is_some());
                DIGITS[..rows].get(number)?.to_string()
            }
        };
        Some((Knob::Function(number), label))
    }

    /// Goes to the next functions, and after the last ones back to the first.
    fn turn(&mut self) {
        self.turned += 1;
        if self.below(0).is_none() {
            self.turned = 0;
        }
    }
    // ANCHOR_END: few

    /// How often a button counts now that is pressed, or that is still held.
    fn counts(&mut self, knob: Knob, again: bool) -> u32 {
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
        self.look_around(cockpit);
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
        // The other displays have no keys.
        let shift = match side {
            Side::Left => "LShift-",
            Side::Right => "RShift-",
            Side::Number(_) => "",
        };
        let mode = self.mode()?;
        Some(match &self.page {
            Page::Mode => mode.draw(cockpit),
            Page::Modes => {
                let modes = self.offered();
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
                mfd::list(list.title, shift, rows.zip(DIGITS))
            }
        })
    }

    /// Whether somebody has turned it on.
    pub fn is_on(&self) -> bool {
        self.is_on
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
        mfd.look_around(Cockpit { world, ship });
        for _ in 0..mfd.counts(knob, again) {
            mfd.press(knob, world, ship);
        }
    });
}

/// Presses one of the buttons below a display that has only [`FEW`] of them.
pub fn press_below(world: &mut World, side: Side, button: usize, again: bool) {
    let mfd = world.resource::<Displays>().at(side);
    if let Some((knob, _)) = mfd.below(button) {
        press(world, side, knob, again);
    }
}

/// Presses the last button there: it shows the next functions, and whoever holds it for a
/// second gets the list of all modes. C++: `Atlantis::clbkVCMouseEvent`.
pub fn press_page(world: &mut World, side: Side, again: bool) {
    let mut displays = world.resource_mut::<Displays>();
    let mfd = displays.at_mut(side);
    if again {
        mfd.held += 1;
        if mfd.held == SECOND {
            press(world, side, Knob::Select, false);
        }
    } else {
        mfd.held = 0;
        mfd.turn();
    }
}

/// Draws all displays whose pictures are too old, after a frame of `frame` seconds.
pub fn refresh(world: &mut World, frame: f64) {
    let ship = world.resource::<Focus>().0;
    world.resource_scope(|world, mut displays: Mut<Displays>| {
        let is_new = replace(&mut displays.ship, ship) != ship;
        let others = (3..).map(Side::Number);
        let sides = Side::BOTH.into_iter().chain(others);
        for (mfd, side) in displays.mfds.iter_mut().zip(sides) {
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
    displays.offer::<ascent::AscentMode>();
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
    fn a_scenario_says_which_mode_is_open() {
        let (mut app, _) = world(1);
        let world = app.world_mut();
        for (lines, is_on) in [
            (&[("TYPE", "watch")][..], true),
            (&[("TYPE", "User"), ("MODE", "Watch")], true),
            (&[("TYPE", "User"), ("MODE", "TransX")], false),
        ] {
            let mut notes = Notes::default();
            for (key, value) in lines {
                notes.set(key, value);
            }
            let mut displays = world.resource_mut::<Displays>();
            displays.restart();
            displays.at_mut(Side::Left).open(&notes, &|_| None);
            refresh(world, 0.0);
            assert_eq!(title(world, Side::Left).is_some(), is_on, "{lines:?}");
        }
    }

    #[test]
    fn a_display_is_written_as_it_was_read() {
        let mut app = App::new();
        app.add_plugins(crate::SimulationPlugin { start: 0.0 });
        let world = app.world_mut();
        let names = ["Earth", "ISS", "ISS 2", "Luna-OB1"];
        let things = names.map(|name| world.spawn(Name::new(name)).id());
        let known = || names.into_iter().zip(things);
        let find = |name: &str| known().find(|(n, _)| *n == name).map(|(_, t)| t);
        let name = |thing| {
            let name = known().find(|(_, other)| *other == thing);
            name.map(|(name, _)| name.to_owned())
                .expect("a known thing")
        };
        let blocks = [
            "TYPE Orbit|PROJ Ship|FRAME Equator|ALT|REF Earth|TARGET ISS",
            "TYPE Orbit|PROJ Frame|FRAME Ecliptic",
            "TYPE Surface|SPDMODE 3",
            "TYPE Map|REF Earth|TARGET ISS|ZOOM 4|POS -80.5 28.25|DISP 13323",
            "TYPE HSI|NAV 1 0|OBS 1.5 0",
            "TYPE Launch|NAV 3",
            "TYPE Docking|NAV 1|SCALE 1",
            "TYPE Docking|VIS",
            "TYPE Docking|TARGET ISS 2",
            "TYPE OAlign|REF Earth|TARGET ISS",
            "TYPE OAlign|REF Earth|TGTELS 28.5000 96.2000",
            "TYPE OSync|TARGET ISS|MODE Manual axis|MANUALREF 90|LISTLEN 7",
            "TYPE Transfer|SOURCE Luna-OB1|TARGET ISS|SIMORBIT 1.5 3100 SHOW|NUMERIC 2",
            "TYPE COM/NAV",
            "TYPE User|MODE AscentAP",
        ];
        for block in blocks {
            let mut notes = Notes::default();
            for line in block.split('|') {
                let (key, value) = line.split_once(' ').unwrap_or((line, ""));
                notes.set(key, value);
            }
            let mut displays = world.resource_mut::<Displays>();
            displays.restart();
            let display = displays.at_mut(Side::Left);
            assert_eq!(display.write(None, &name), None);
            display.open(&notes, &find);
            assert_eq!(display.write(None, &name).as_ref(), Some(&notes), "{block}");
            // A line of an add-on stays, and a block of another mode does not.
            let mut more = notes.clone();
            more.set("COLOR", "red");
            assert_eq!(display.write(Some(more.clone()), &name), Some(more));
            let mut other = Notes::default();
            other.set("TYPE", "User");
            other.set("MODE", "TransX");
            let old = Some(other.clone());
            assert_eq!(display.write(old.clone(), &name), Some(notes), "{block}");
            displays.restart();
            assert_eq!(displays.at(Side::Left).write(old, &name), Some(other));
        }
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
