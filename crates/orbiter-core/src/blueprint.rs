//! Ships that are files: a description in TOML that people write with an editor.
//!
//! New: a `.cfg` file of the original can describe a ship, but no wings, no moving
//!   parts and only one kind of engine. For everything else the original needs a
//!   program.
//!
//! What this file accepts is more than its fields say. A direction has a length, a mass is
//! more than nothing. Whoever writes something else learns in which line it is.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use glam::DVec3;
use serde::Deserialize;
use toml::Spanned;

use crate::aerodynamics::{AirControl, Airfoil, ControlSurface, Lift, Profile};
use crate::animation::{Animation, Motion, MovingPart, Word};
use crate::constants::SEA_LEVEL_PRESSURE;
use crate::contact::{Foot, Gear};
use crate::engine::Engine;
use crate::exhaust::{Flame, Jet, Puffs};
use crate::lamps::{Beacon, Flash, Lamp};
use crate::ships::{FIRE, SMOKE};
use crate::vessel::{
    Attachment, Design, Device, Group, Port, Switch, TankDesign, ThrusterDesign,
};

// ANCHOR: blueprint
/// What a ship file says.
#[derive(Clone, Debug, PartialEq)]
pub struct Blueprint {
    /// The ship.
    pub design: Design,
    /// What the ship should be able to do and cannot, in words. This is for the ships of
    /// the original of which only the hull and the engines are here.
    pub missing: Option<String>,
    /// Whether somebody can make a new one while the simulation runs.
    pub is_offered: bool,
}

impl FromStr for Blueprint {
    type Err = Flaw;

    fn from_str(text: &str) -> Result<Self, Flaw> {
        let sheet: Sheet =
            toml::from_str(text).map_err(|error| Flaw::of(&error, text))?;
        sheet.complete(text)
    }
}
// ANCHOR_END: blueprint

// ANCHOR: flaw
/// Why a text does not describe a ship.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flaw {
    /// The line. The first one is 1.
    pub line: usize,
    /// What is wrong with it.
    pub reason: String,
}

impl Flaw {
    fn new(text: &str, place: usize, reason: impl Into<String>) -> Self {
        let before = text.bytes().take(place);
        Self {
            line: 1 + before.filter(|&byte| byte == b'\n').count(),
            reason: reason.into(),
        }
    }

    fn of(error: &toml::de::Error, text: &str) -> Self {
        let place = error.span().map_or(0, |span| span.start);
        Self::new(text, place, error.message())
    }
}

impl fmt::Display for Flaw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}

impl Error for Flaw {}
// ANCHOR_END: flaw

// ANCHOR: values
/// A place or an extent in the axes of the ship, in meters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(try_from = "[f64; 3]")]
struct Place(DVec3);

impl TryFrom<[f64; 3]> for Place {
    type Error = &'static str;

    fn try_from(numbers: [f64; 3]) -> Result<Self, Self::Error> {
        let place = DVec3::from(numbers);
        let is_number = place.is_finite().then_some(Self(place));
        is_number.ok_or("expected three finite numbers")
    }
}

/// A direction. The file need not give it the length 1.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(try_from = "Place")]
struct Direction(DVec3);

impl TryFrom<Place> for Direction {
    type Error = &'static str;

    fn try_from(Place(place): Place) -> Result<Self, Self::Error> {
        let direction = place.try_normalize().map(Self);
        direction.ok_or("a direction needs a length")
    }
}

/// A number that makes no sense if it is zero or less, such as a mass.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(try_from = "f64")]
struct Positive(f64);

impl TryFrom<f64> for Positive {
    type Error = &'static str;

    fn try_from(number: f64) -> Result<Self, Self::Error> {
        let is_positive = number > 0.0 && number.is_finite();
        let number = is_positive.then_some(Self(number));
        number.ok_or("expected a number above zero")
    }
}
// ANCHOR_END: values

/// The state of something that moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(try_from = "f64")]
struct Part(f64);

impl TryFrom<f64> for Part {
    type Error = &'static str;

    fn try_from(number: f64) -> Result<Self, Self::Error> {
        let is_inside = (0.0..=1.0).contains(&number);
        is_inside
            .then_some(Self(number))
            .ok_or("expected a number from 0 to 1")
    }
}

/// The states between which a part moves.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(try_from = "[Part; 2]")]
struct During([f64; 2]);

impl Default for During {
    fn default() -> Self {
        Self([0.0, 1.0])
    }
}

impl TryFrom<[Part; 2]> for During {
    type Error = &'static str;

    fn try_from([Part(begin), Part(end)]: [Part; 2]) -> Result<Self, Self::Error> {
        let is_way = (begin < end).then_some(Self([begin, end]));
        is_way.ok_or("the first number must be less than the second one")
    }
}

/// The number of a device that only this ship has. It is on a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "u8")]
struct Number(u8);

impl TryFrom<u8> for Number {
    type Error = &'static str;

    fn try_from(number: u8) -> Result<Self, Self::Error> {
        let has_key = (1..=9).contains(&number);
        has_key
            .then_some(Self(number))
            .ok_or("expected a number from 1 to 9")
    }
}

// ANCHOR: sheet
/// The file itself.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct Sheet {
    size: Positive,
    mass: Positive,
    inertia: Option<Place>,
    #[serde(default)]
    tidal_damping: f64,
    pilot: Option<bool>,
    #[serde(default)]
    eyes: Place,
    transponder: Option<u32>,
    receivers: Option<u8>,
    exhaust_speed: Option<Positive>,
    offered: Option<bool>,
    missing: Option<String>,
    module: Option<String>,
    #[serde(default, rename = "mesh")]
    meshes: Vec<MeshSheet>,
    #[serde(default, rename = "tank")]
    tanks: Vec<TankSheet>,
    #[serde(default, rename = "engine")]
    engines: Vec<EngineSheet>,
    #[serde(default, rename = "port")]
    ports: Vec<PortSheet>,
    #[serde(default, rename = "hold")]
    holds: Vec<HoldSheet>,
    #[serde(default, rename = "device")]
    devices: Vec<DeviceSheet>,
    #[serde(default, rename = "beacon")]
    beacons: Vec<BeaconSheet>,
    ground: Option<GroundSheet>,
    air: Option<AirSheet>,
}
// ANCHOR_END: sheet

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct MeshSheet {
    /// The path below the folder `Meshes`, without `.msh`.
    name: String,
    #[serde(default)]
    at: Place,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct TankSheet {
    name: Option<Spanned<String>>,
    capacity: Positive,
    efficiency: Option<Positive>,
}

// ANCHOR: engine
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct EngineSheet {
    /// The commands to which it listens.
    #[serde(default)]
    groups: Vec<Group>,
    at: Place,
    /// To where it pushes the ship.
    push: Direction,
    /// In vacuum, in newtons.
    thrust: Positive,
    thrust_at_sea_level: Option<Spanned<f64>>,
    exhaust_speed: Option<Positive>,
    /// The name of its tank. Without one, it is the first.
    tank: Option<Spanned<String>>,
    #[serde(default)]
    flames: Vec<FlameSheet>,
    #[serde(default)]
    puffs: Vec<PuffSheet>,
}
// ANCHOR_END: engine

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct FlameSheet {
    at: Option<Place>,
    length: Positive,
    width: Positive,
    #[serde(default)]
    flicker: Part,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct PuffSheet {
    kind: PuffKind,
    at: Option<Place>,
    size: Option<Positive>,
    rate: Option<Positive>,
    speed: Option<Positive>,
    life: Option<Positive>,
    growth: Option<Positive>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum PuffKind {
    Smoke,
    Fire,
}

impl PuffSheet {
    fn puffs(&self) -> Puffs {
        let usual = match self.kind {
            PuffKind::Smoke => SMOKE,
            PuffKind::Fire => FIRE,
        };
        let or = |own: Option<Positive>, usual| own.map_or(usual, |own| own.0);
        Puffs {
            size: or(self.size, usual.size),
            rate: or(self.rate, usual.rate),
            speed: or(self.speed, usual.speed),
            life: or(self.life, usual.life),
            growth: or(self.growth, usual.growth),
            ..usual
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct PortSheet {
    at: Place,
    /// Away from the ship.
    direction: Direction,
    up: Spanned<Direction>,
    channel: Option<u32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct HoldSheet {
    /// What fits.
    #[serde(default)]
    mark: String,
    /// Whether this ship hangs on another one here, and does not hold it.
    #[serde(default)]
    hangs: bool,
    at: Place,
    direction: Direction,
    up: Spanned<Direction>,
}

// ANCHOR: device
/// Something that opens and closes. Without a kind and a number, only a program can move
/// it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct DeviceSheet {
    title: Option<String>,
    /// One that many ships have, such as `gear`.
    kind: Option<Device>,
    /// Or one that only this ship has. It is on the key Ctrl+1 to Ctrl+9.
    number: Option<Spanned<Number>>,
    /// How much of the way it goes in a second.
    speed: Positive,
    /// Its word in scenarios.
    word: Option<String>,
    /// The state of a new ship.
    #[serde(default)]
    start: Part,
    /// The state in the mesh file.
    #[serde(default)]
    drawn: Part,
    #[serde(default)]
    moves: Vec<MoveSheet>,
}

/// What some groups of a mesh do. It is one of `turn`, `shift` and `grow`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct MoveSheet {
    #[serde(default)]
    mesh: usize,
    groups: Spanned<Vec<usize>>,
    #[serde(default)]
    during: During,
    turn: Option<TurnSheet>,
    shift: Option<Place>,
    grow: Option<GrowSheet>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TurnSheet {
    hinge: Place,
    axis: Direction,
    degrees: f64,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GrowSheet {
    center: Place,
    factors: Place,
}

impl MoveSheet {
    /// The motion, if there is exactly one.
    fn motion(&self) -> Option<Motion> {
        let turn = self.turn.map(|turn| Motion::Turn {
            hinge: turn.hinge.0,
            axis: turn.axis.0,
            angle: turn.degrees.to_radians(),
        });
        let shift = self.shift.map(|shift| Motion::Shift(shift.0));
        let grow = self.grow.map(|grow| Motion::Grow {
            center: grow.center.0,
            factors: grow.factors.0,
        });
        let mut motions = [turn, shift, grow].into_iter().flatten();
        let first = motions.next()?;
        motions.next().is_none().then_some(first)
    }
}
// ANCHOR_END: device

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct BeaconSheet {
    lamp: Lamp,
    at: Place,
    color: [Part; 3],
    size: Positive,
    #[serde(default)]
    falloff: Part,
    /// From one flash to the next, its length, and when the first one begins, in seconds.
    flash: Option<[f64; 3]>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct GroundSheet {
    /// The nose, the left and the right one.
    feet: [Place; 3],
    /// What else can touch the ground.
    #[serde(default)]
    hull: Vec<Place>,
    stiffness: Option<Positive>,
    damping: Option<Positive>,
    grip: Option<f64>,
    roll: Option<f64>,
}

impl GroundSheet {
    fn gear(&self) -> Gear {
        let foot = |place: Place| {
            let usual = Foot::usual(place.0);
            let or = |own: Option<Positive>, usual| own.map_or(usual, |own| own.0);
            Foot {
                stiffness: or(self.stiffness, usual.stiffness),
                damping: or(self.damping, usual.damping),
                grip: self.grip.unwrap_or(usual.grip),
                roll: self.roll.unwrap_or(usual.roll),
                ..usual
            }
        };
        // A hull has no wheels.
        let scrape = |&place: &Place| {
            let foot = foot(place);
            Foot {
                roll: foot.grip,
                ..foot
            }
        };
        let hull: Vec<_> = self.hull.iter().map(scrape).collect();
        Gear::new(self.feet.map(foot), &hull)
    }
}

// ANCHOR: air
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct AirSheet {
    /// What the ship shows to the side, up and ahead, in m².
    cross_sections: Option<Place>,
    turning_drag: Option<Place>,
    /// The drag coefficients of a ship without wings, in the same order.
    drag: Option<Place>,
    #[serde(default, rename = "wing")]
    wings: Vec<WingSheet>,
    #[serde(default, rename = "rudder")]
    rudders: Vec<RudderSheet>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct WingSheet {
    lift: Lift,
    #[serde(default)]
    at: Place,
    chord: Positive,
    area: Positive,
    /// Pairs of an angle in degrees and the lift there, from −180 to 180.
    table: Spanned<Vec<[f64; 2]>>,
    least_drag: f64,
    #[serde(default)]
    broadside_drag: f64,
    aspect_ratio: Positive,
    efficiency: Option<Positive>,
    waves: Option<bool>,
}
// ANCHOR_END: air

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct RudderSheet {
    control: AirControl,
    area: Positive,
    lift: f64,
    at: Place,
    axis: Direction,
    #[serde(default)]
    moves: Vec<MoveSheet>,
}

// ANCHOR: complete
/// A ship on its way from the sheet to the design. It knows the text for its complaints.
struct Yard<'a> {
    text: &'a str,
    design: Design,
}

impl Sheet {
    /// Makes the ship. What one part of the file says about another one can only be
    /// checked here.
    fn complete(self, text: &str) -> Result<Blueprint, Flaw> {
        let usual = Design::default();
        let mut yard = Yard {
            text,
            design: Design {
                size: self.size.0,
                empty_mass: self.mass.0,
                inertia: self.inertia.map(|inertia| inertia.0),
                damping: self.tidal_damping,
                has_pilot: self.pilot.unwrap_or(usual.has_pilot),
                camera: self.eyes.0,
                transponder: self.transponder,
                receivers: self.receivers.map_or(usual.receivers, usize::from),
                module: self.module,
                ..usual
            },
        };
        let meshes = self.meshes.into_iter().map(|mesh| (mesh.name, mesh.at.0));
        yard.design.meshes = meshes.collect();
        yard.propel(&self.tanks, &self.engines, self.exhaust_speed)?;
        for port in &self.ports {
            yard.design.ports.push(Port {
                place: port.at.0,
                direction: port.direction.0,
                up: yard.upright(port.direction, &port.up)?,
                channel: port.channel,
            });
        }
        for hold in self.holds {
            yard.design.attachments.push(Attachment {
                to_parent: hold.hangs,
                place: hold.at.0,
                direction: hold.direction.0,
                up: yard.upright(hold.direction, &hold.up)?,
                name: hold.mark,
                is_loose: false,
                part: None,
            });
        }
        for device in self.devices {
            yard.add_device(device)?;
        }
        yard.design.beacons = self.beacons.iter().map(Beacon::from).collect();
        if let Some(ground) = &self.ground {
            yard.design.gear = ground.gear();
        }
        if let Some(air) = &self.air {
            yard.add_air(air)?;
        }
        Ok(Blueprint {
            design: yard.design,
            missing: self.missing,
            is_offered: self.offered.unwrap_or(true),
        })
    }
}
// ANCHOR_END: complete

impl Yard<'_> {
    fn flaw<T>(&self, place: &Spanned<T>, reason: impl Into<String>) -> Flaw {
        Flaw::new(self.text, place.span().start, reason)
    }

    /// The direction `up` of a port or a hold. Together with the other direction it says
    /// how a ship is turned, so the two cannot be the same.
    fn upright(
        &self,
        direction: Direction,
        up: &Spanned<Direction>,
    ) -> Result<DVec3, Flaw> {
        let Direction(axis) = *up.get_ref();
        if axis.cross(direction.0).length() < 1e-3 {
            return Err(self.flaw(up, "`up` must lead to the side of `direction`"));
        }
        Ok(axis)
    }

    // ANCHOR: propel
    fn propel(
        &mut self,
        tanks: &[TankSheet],
        engines: &[EngineSheet],
        exhaust_speed: Option<Positive>,
    ) -> Result<(), Flaw> {
        /// What the original assumes, in m/s. C++: `Vessel::DefaultGenericCaps`.
        const USUAL: Positive = Positive(5e4);
        self.design.tanks = tanks
            .iter()
            .map(|tank| TankDesign {
                capacity: tank.capacity.0,
                efficiency: tank.efficiency.map_or(1.0, |it| it.0),
            })
            .collect();
        let find = |name: &Spanned<String>| {
            let is_it = |tank: &TankSheet| {
                let own = tank.name.as_ref();
                own.is_some_and(|own| own.get_ref() == name.get_ref())
            };
            tanks.iter().position(is_it).ok_or_else(|| {
                let name = name.get_ref();
                format!("there is no tank with the name `{name}`")
            })
        };
        for engine in engines {
            let thruster = self.design.thrusters.len();
            let tank = match &engine.tank {
                Some(name) => {
                    Some(find(name).map_err(|reason| self.flaw(name, reason))?)
                }
                None => (!tanks.is_empty()).then_some(0),
            };
            let speed = engine.exhaust_speed.or(exhaust_speed).unwrap_or(USUAL);
            self.design.thrusters.push(ThrusterDesign {
                engine: Engine {
                    place: engine.at.0,
                    direction: engine.push.0,
                    thrust: engine.thrust.0,
                    exhaust_speed: speed.0,
                    loss_in_air: self.loss_in_air(engine)?,
                },
                tank,
            });
            for &group in &engine.groups {
                self.join(thruster, group);
            }
            let place = |own: Option<Place>| own.unwrap_or(engine.at).0;
            let flames = engine.flames.iter().map(|flame| Flame {
                thruster,
                place: place(flame.at),
                direction: -engine.push.0,
                length: flame.length.0,
                width: flame.width.0,
                flicker: flame.flicker.0,
            });
            self.design.flames.extend(flames);
            let jets = engine.puffs.iter().map(|puffs| Jet {
                thruster,
                place: place(puffs.at),
                direction: -engine.push.0,
                puffs: puffs.puffs(),
            });
            self.design.jets.extend(jets);
        }
        // In the order of the original, whatever the file does.
        self.design.groups.sort_by_key(|(group, _)| *group);
        Ok(())
    }
    // ANCHOR_END: propel

    fn join(&mut self, thruster: usize, group: Group) {
        let groups = &mut self.design.groups;
        match groups.iter_mut().find(|(other, _)| *other == group) {
            Some((_, members)) => members.push(thruster),
            None => groups.push((group, vec![thruster])),
        }
    }

    fn loss_in_air(&self, engine: &EngineSheet) -> Result<f64, Flaw> {
        let Some(at_sea_level) = &engine.thrust_at_sea_level else {
            return Ok(0.0);
        };
        let left = *at_sea_level.get_ref() / engine.thrust.0;
        if (0.0..=1.0).contains(&left) {
            Ok((1.0 - left) / SEA_LEVEL_PRESSURE)
        } else {
            let reason = "the air can only take thrust away";
            Err(self.flaw(at_sea_level, reason))
        }
    }

    // ANCHOR: add_device
    fn add_device(&mut self, sheet: DeviceSheet) -> Result<(), Flaw> {
        let number = sheet.number.as_ref();
        let own = number.map(|number| Device::Own(number.get_ref().0));
        if let Some(device) = own.or(sheet.kind) {
            let mut others = self.design.switches.iter();
            if let Some(number) = number
                && others.any(|other| other.device == device)
            {
                return Err(self.flaw(number, "another device has this number"));
            }
            let animation = self.design.animations.list.len();
            self.design.switches.push(Switch {
                title: sheet.title,
                ..Switch::new(device, animation, sheet.speed.0)
            });
        }
        let word = sheet.word.map(|word| Word::Door {
            word: word.into(),
            speed: sheet.speed.0,
            is_reversed: false,
        });
        self.animate(sheet.drawn.0, sheet.start.0, word, &sheet.moves)?;
        Ok(())
    }

    /// Adds an animation. The answer is its number.
    fn animate(
        &mut self,
        drawn: f64,
        start: f64,
        word: Option<Word>,
        moves: &[MoveSheet],
    ) -> Result<usize, Flaw> {
        let animation = self.design.animations.list.len();
        let meshes = self.design.meshes.len();
        for sheet in moves {
            let motion = sheet.motion().ok_or_else(|| {
                let reason = "expected one of `turn`, `shift` and `grow`";
                self.flaw(&sheet.groups, reason)
            })?;
            // The file of the original for the same ship may have the mesh.
            if meshes > 0 && sheet.mesh >= meshes {
                let reason = format!("there is no mesh {}", sheet.mesh);
                return Err(self.flaw(&sheet.groups, reason));
            }
            self.design.animations.parts.push(MovingPart {
                animation,
                during: sheet.during.0,
                mesh: sheet.mesh,
                groups: sheet.groups.get_ref().clone(),
                motion,
                parent: None,
            });
        }
        self.design
            .animations
            .list
            .push(Animation { drawn, start, word });
        Ok(animation)
    }
    // ANCHOR_END: add_device

    fn add_air(&mut self, air: &AirSheet) -> Result<(), Flaw> {
        for wing in &air.wings {
            let table = wing.table.get_ref();
            let is_sorted = table.is_sorted_by(|a, b| a[0] < b[0]);
            let ends = [table.first(), table.last()].map(|row| row.map(|row| row[0]));
            if !is_sorted || ends != [Some(-180.0), Some(180.0)] {
                let reason = "the angles must rise from -180 to 180 degrees";
                return Err(self.flaw(&wing.table, reason));
            }
        }
        let frame = &mut self.design.airframe;
        let or = |own: Option<Place>, usual| own.map_or(usual, |own| own.0);
        frame.cross_sections = or(air.cross_sections, frame.cross_sections);
        frame.turning_drag = or(air.turning_drag, frame.turning_drag);
        frame.blunt = air.drag.map(|drag| drag.0);
        frame.airfoils = air.wings.iter().map(Airfoil::from).collect();
        for rudder in &air.rudders {
            let is_drawn = !rudder.moves.is_empty();
            let animation = is_drawn
                .then(|| self.animate(0.5, 0.5, None, &rudder.moves))
                .transpose()?;
            self.design.airframe.surfaces.push(ControlSurface {
                control: rudder.control,
                area: rudder.area.0,
                lift: rudder.lift,
                place: rudder.at.0,
                axis: rudder.axis.0,
                animation,
            });
        }
        Ok(())
    }
}

impl From<&BeaconSheet> for Beacon {
    fn from(sheet: &BeaconSheet) -> Self {
        Self {
            lamp: sheet.lamp,
            place: sheet.at.0,
            color: sheet.color.map(|part| part.0),
            size: sheet.size.0,
            falloff: sheet.falloff.0,
            flash: sheet.flash.map(|[period, duration, offset]| Flash {
                period,
                duration,
                offset,
            }),
        }
    }
}

impl From<&WingSheet> for Airfoil {
    fn from(sheet: &WingSheet) -> Self {
        let rows = sheet.table.get_ref().iter();
        Self {
            lift: sheet.lift,
            place: sheet.at.0,
            chord: sheet.chord.0,
            area: sheet.area.0,
            profile: Profile {
                table: rows.map(|&[angle, lift]| [angle, lift, 0.0]).collect(),
                least_drag: sheet.least_drag,
                broadside_drag: sheet.broadside_drag,
                aspect_ratio: sheet.aspect_ratio.0,
                efficiency: sheet.efficiency.map_or(1.0, |it| it.0),
                has_waves: sheet.waves.unwrap_or(true),
            }
            .into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: test_ship
    const TUG: &str = r#"
size = 4
mass = 1000
exhaust-speed = 3000

[[mesh]]
name = "Tug"

[[tank]]
name = "cold gas"
capacity = 20

[[tank]]
name = "main"
capacity = 500

[[engine]]
groups = ["main"]
at = [0, 0, -4]
push = [0, 0, 2]
thrust = 5000
thrust-at-sea-level = 4000
tank = "main"
flames = [{ length = 6, width = 0.5 }]

[[engine]]
groups = ["up", "pitch-up"]
at = [0, 0, 3]
push = [0, 1, 0]
thrust = 10
exhaust-speed = 700

[[device]]
title = "mirror"
number = 1
speed = 0.1
word = "MIRROR"

[[device.moves]]
groups = [2]
turn = { hinge = [0, 1, 0], axis = [0, 0, 5], degrees = 180 }
"#;

    #[test]
    fn a_file_becomes_a_ship() {
        let ship: Blueprint = TUG.parse().expect("a ship");
        let design = ship.design;
        assert_eq!((design.size, design.empty_mass), (4.0, 1000.0));
        let [main, small] = &design.thrusters[..] else {
            panic!("two engines")
        };
        // The length of a direction in the file does not matter.
        assert_eq!(main.engine.direction, DVec3::Z);
        assert_eq!((main.tank, small.tank), (Some(1), Some(0)));
        assert_eq!(main.engine.exhaust_speed, 3000.0);
        assert_eq!(small.engine.exhaust_speed, 700.0);
        let at_sea_level = main.engine.force(1.0, SEA_LEVEL_PRESSURE);
        assert!((at_sea_level.z - 4000.0).abs() < 1e-9);
        let groups = [Group::Main, Group::PitchUp, Group::Up];
        let members = [vec![0], vec![1], vec![1]];
        assert!(
            design
                .groups
                .iter()
                .cloned()
                .eq(groups.into_iter().zip(members))
        );
        // A flame begins at the engine and goes the other way.
        let flame = design.flames[0];
        assert_eq!((flame.place.z, flame.direction), (-4.0, -DVec3::Z));
        let switch = &design.switches[0];
        assert_eq!((switch.device, &*switch.name()), (Device::Own(1), "mirror"));
        // What the file does not say is as for every other ship.
        assert_eq!(design.gear, Gear::default());
        assert!(ship.is_offered && design.has_pilot);
    }
    // ANCHOR_END: test_ship

    // ANCHOR: test_flaws
    #[test]
    fn a_mistake_has_a_line() {
        for (old, new, line, reason) in [
            ("mass = 1000", "mass = -1", 3, "above zero"),
            ("mass = 1000", "", 1, "missing field `mass`"),
            ("size = 4", "length = 4", 2, "unknown field `length`"),
            ("push = [0, 0, 2]", "push = [0, 0, 0]", 20, "needs a length"),
            ("tank = \"main\"", "tank = \"mian\"", 23, "`mian`"),
            (
                "sea-level = 4000",
                "sea-level = 6000",
                22,
                "only take thrust",
            ),
            (
                "\"pitch-up\"",
                "\"nose-up\"",
                27,
                "unknown variant `nose-up`",
            ),
            ("number = 1", "number = 0", 35, "from 1 to 9"),
            (
                "turn = {",
                "shift = [1, 0, 0]\nturn = {",
                40,
                "expected one of",
            ),
            (
                "[[device.moves]]",
                "[[device.moves]]\nmesh = 1",
                41,
                "no mesh 1",
            ),
            ("degrees = 180", "degrees = 180", 0, ""),
        ] {
            let text = TUG.replacen(old, new, 1);
            assert!(TUG.contains(old), "{old}");
            let flaw = text.parse::<Blueprint>().err();
            let found = flaw.map(|flaw| (flaw.line, flaw.reason));
            let (found, words) = found.unwrap_or_default();
            assert_eq!(found, line, "{new}: {words}");
            assert!(words.contains(reason), "{new}: {words}");
        }
    }
    // ANCHOR_END: test_flaws

    #[test]
    fn two_devices_cannot_have_one_key() {
        let device = "[[device]]\nspeed = 1\nnumber = 3\n";
        let text = format!("size = 1\nmass = 1\n{device}{device}");
        let flaw = text.parse::<Blueprint>().expect_err("a mistake");
        assert_eq!(flaw.line, 8, "{flaw}");
    }

    #[test]
    fn a_port_knows_what_is_up() {
        let ship = |up| {
            let text = format!(
                "size = 1\nmass = 1\n[[port]]\nat = [0, 0, 1]\ndirection = [0, 0, 1]\n\
                 up = {up}\n"
            );
            text.parse::<Blueprint>()
        };
        let port = &ship("[0, 2, 0]").expect("a ship").design.ports[0];
        assert_eq!((port.direction, port.up), (DVec3::Z, DVec3::Y));
        let flaw = ship("[0, 0, -3]").expect_err("no such port");
        assert_eq!(flaw.line, 6, "{flaw}");
        let flaw = "size = 1\nmass = 1\nreceivers = 1000000000000";
        let flaw = flaw.parse::<Blueprint>().expect_err("too many");
        assert_eq!(flaw.line, 3, "{flaw}");
    }

    #[test]
    fn a_wing_answers_to_every_angle() {
        let ship = |table| {
            let text = format!(
                "size = 1\nmass = 1\n[[air.wing]]\nlift = \"vertical\"\nchord = 1\n\
                 area = 1\nleast-drag = 0.02\naspect-ratio = 6\ntable = {table}\n"
            );
            text.parse::<Blueprint>()
        };
        let good = ship("[[-180, 0], [0, 0.2], [15, 1.4], [180, 0]]").expect("a ship");
        let profile = &good.design.airframe.airfoils[0].profile;
        assert_eq!(profile.at(0.0, 0.0).lift, 0.2);
        for bad in ["[]", "[[0, 0]]", "[[-180, 0], [20, 1], [10, 1], [180, 0]]"] {
            assert_eq!(ship(bad).map_err(|flaw| flaw.line), Err(9), "{bad}");
        }
    }
}
