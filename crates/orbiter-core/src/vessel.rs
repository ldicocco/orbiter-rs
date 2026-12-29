//! What a ship is made of, before it flies: the description of a class of ships.
//!
//! Port of: Src/Orbiter/Vessel.cpp
//! Not ported: lights and sounds (Volume 4)
//!
//! Many ships are only a file in the folder `Config`. Others have a module, a program
//! that describes them. The modules that this port knows are in
//! [`ships`](crate::ships).

use std::fmt;

use glam::DVec3;

use crate::aerodynamics::Airframe;
use crate::animation::Animations;
use crate::config::{Config, Item, Line, Mistake};
use crate::contact::{Foot, Gear};
use crate::engine::Engine;
use crate::exhaust::{Flame, Jet};
use crate::files::{FileError, Installation};
use crate::rigid::RigidBody;
use crate::ships;

// ANCHOR: design
/// The description of a class of ships. All places and directions are in the axes of the
/// ship: x to the right, y up, z forward.
#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    /// The distance from the center to the farthest part, roughly, in meters.
    pub size: f64,
    /// The mass without propellant, in kilograms. C++: `emass`.
    pub empty_mass: f64,
    /// The moments of inertia per kilogram, in m². C++: `pmi`.
    pub inertia: Option<DVec3>,
    /// How planets brake its turn. C++: `tidaldamp`.
    pub damping: f64,
    /// The tanks.
    pub tanks: Vec<TankDesign>,
    /// All engines, large and small.
    pub thrusters: Vec<ThrusterDesign>,
    /// Which thrusters work together, as indices.
    pub groups: Vec<(Group, Vec<usize>)>,
    /// The docking ports.
    pub ports: Vec<Port>,
    /// Places where something can be attached.
    pub attachments: Vec<Attachment>,
    /// The names of its meshes, and where they are.
    pub meshes: Vec<(String, DVec3)>,
    /// What moves on them.
    pub animations: Animations,
    /// Which of them the pilot can start.
    pub switches: Vec<Switch>,
    /// The fire behind its engines.
    pub flames: Vec<Flame>,
    /// The puffs behind them.
    pub jets: Vec<Jet>,
    /// What the air can touch.
    pub airframe: Airframe,
    /// What the ground can touch.
    pub gear: Gear,
    /// The same while the landing gear is not all the way down.
    pub belly: Option<Gear>,
    /// The eye of the pilot. C++: `campos`.
    pub camera: DVec3,
    /// Whether a pilot can sit in it. C++: `enablefocus`.
    pub has_pilot: bool,
    /// The channel on which others can find it. C++: `xpdr`.
    pub transponder: Option<u32>,
    /// How many navigation receivers the pilot has. C++: `nnav`.
    pub receivers: usize,
}

/// What the original assumes for a ship that says nothing about itself.
/// C++: `Vessel::DefaultGenericCaps`.
impl Default for Design {
    fn default() -> Self {
        Self {
            size: 10.0,
            empty_mass: 1000.0,
            inertia: None,
            damping: 0.0,
            tanks: Vec::new(),
            thrusters: Vec::new(),
            groups: Vec::new(),
            ports: Vec::new(),
            attachments: Vec::new(),
            meshes: Vec::new(),
            animations: Animations::default(),
            switches: Vec::new(),
            flames: Vec::new(),
            jets: Vec::new(),
            airframe: Airframe::default(),
            gear: Gear::default(),
            belly: None,
            camera: DVec3::ZERO,
            has_pilot: true,
            transponder: None,
            receivers: 2,
        }
    }
}

impl Design {
    /// The body of a ship of this class. C++: `Vessel::Setup`.
    pub fn body(&self) -> RigidBody {
        let guess = DVec3::new(2.0, 2.0, 1.0) * self.size;
        RigidBody {
            inertia: self.inertia.unwrap_or(guess),
            damping: self.damping,
        }
    }
}
// ANCHOR_END: design

// ANCHOR: switch
/// Something on a ship that a pilot can open and close.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Device {
    /// The landing gear.
    Gear,
    /// The cone in front of a docking port.
    NoseCone,
    /// Flaps that only brake.
    AirBrake,
}

/// How a device moves. C++: `AnimState2`.
#[derive(Clone, Debug, PartialEq)]
pub struct Switch {
    /// The device.
    pub device: Device,
    /// Its animation, as an index.
    pub animation: usize,
    /// The part of its way that it covers in a second.
    pub speed: f64,
    /// Where it can rest, from the closed to the open state.
    pub rests: Vec<f64>,
}
// ANCHOR_END: switch

// ANCHOR: propulsion
/// A tank. C++: `TankSpec`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TankDesign {
    /// How much propellant fits in, in kilograms. C++: `maxmass`.
    pub capacity: f64,
    /// How much better the engines use this propellant than others. Usually 1.
    pub efficiency: f64,
}

impl TankDesign {
    /// A tank with normal propellant.
    pub fn new(capacity: f64) -> Self {
        Self {
            capacity,
            efficiency: 1.0,
        }
    }
}

/// An engine and the tank that feeds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThrusterDesign {
    /// The engine.
    pub engine: Engine,
    /// The tank, as an index. An engine without a tank never runs.
    pub tank: Option<usize>,
}
// ANCHOR_END: propulsion

// ANCHOR: group
/// Thrusters that get the same command, by what they do to the ship.
/// C++: `THGROUP_TYPE`, in the same order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[expect(missing_docs, reason = "the names say it")]
pub enum Group {
    Main,
    Retro,
    Hover,
    PitchUp,
    PitchDown,
    YawLeft,
    YawRight,
    BankLeft,
    BankRight,
    Right,
    Left,
    Up,
    Down,
    Forward,
    Back,
}

impl Group {
    /// All groups, in the order of the original.
    pub const ALL: [Self; 15] = [
        Self::Main,
        Self::Retro,
        Self::Hover,
        Self::PitchUp,
        Self::PitchDown,
        Self::YawLeft,
        Self::YawRight,
        Self::BankLeft,
        Self::BankRight,
        Self::Right,
        Self::Left,
        Self::Up,
        Self::Down,
        Self::Forward,
        Self::Back,
    ];

    /// Whether the group turns a ship. C++: the groups `THGROUP_ATT_PITCHUP` to
    /// `THGROUP_ATT_BANKRIGHT`.
    pub fn turns(self) -> bool {
        (Self::PitchUp..=Self::BankRight).contains(&self)
    }

    /// Whether the group moves a ship with small thrusters.
    pub fn moves(self) -> bool {
        (Self::Right..=Self::Back).contains(&self)
    }
}

impl fmt::Display for Group {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::Main => "main",
            Self::Retro => "retro",
            Self::Hover => "hover",
            Self::PitchUp => "nose up",
            Self::PitchDown => "nose down",
            Self::YawLeft => "nose left",
            Self::YawRight => "nose right",
            Self::BankLeft => "bank left",
            Self::BankRight => "bank right",
            Self::Right => "right",
            Self::Left => "left",
            Self::Up => "up",
            Self::Down => "down",
            Self::Forward => "forward",
            Self::Back => "back",
        })
    }
}
// ANCHOR_END: group

/// A place where two ships can be connected. C++: `PortSpec`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Port {
    /// Where it is. C++: `ref`.
    pub place: DVec3,
    /// To where it looks, away from the ship. C++: `dir`.
    pub direction: DVec3,
    /// Which side is up. C++: `rot`.
    pub up: DVec3,
    /// The channel of its radio beam. C++: `ids`.
    pub channel: Option<u32>,
}

/// A place where one ship can hold another. C++: `AttachmentSpec`.
#[derive(Clone, Debug, PartialEq)]
pub struct Attachment {
    /// Whether the ship hangs on another one here, or holds one. C++: `toparent`.
    pub to_parent: bool,
    /// Where it is.
    pub place: DVec3,
    /// To where it looks, away from the ship.
    pub direction: DVec3,
    /// Which side is up.
    pub up: DVec3,
    /// A mark by which programs find out what fits. C++: `id`.
    pub name: String,
    /// Whether a ship that hangs here keeps the attitude in which it was caught.
    pub is_loose: bool,
    /// The moving part of the ship on which this point sits, as an index into
    /// [`Animations::parts`], such as the hand of a robot arm.
    pub part: Option<usize>,
}

// ANCHOR: read
impl Design {
    /// Reads the description of a class. C++: `Vessel::OpenConfigFile`, `SetClassCaps`.
    pub fn read(orbiter: &Installation, class: &str) -> Result<Self, FileError> {
        let file = orbiter
            .read(&format!("Config/Vessels/{class}.cfg"))
            .or_else(|_| orbiter.read(&format!("Config/{class}.cfg")))?;
        let config = Config::parse(&file.text);
        let module = config.get("Module").map_or("", |item| item.value);
        let scramjet = config
            .flag("Scramjet")
            .map_err(|mistake| file.wrong(mistake))?;
        let design = match module.to_ascii_lowercase().as_str() {
            "shuttlepb" => ships::shuttle_pb(),
            "deltaglider" => ships::delta_glider(scramjet),
            _ => ships::stranger(module),
        };
        let design = design.refined(orbiter, &file.text, 0);
        design.map_err(|problem| match problem {
            Refusal::Mistake(mistake) => file.wrong(mistake),
            Refusal::File(error) => error,
        })
    }

    /// The same design with everything that a file says about it.
    /// C++: `Vessel::ReadGenericCaps`.
    fn refined(
        mut self,
        orbiter: &Installation,
        text: &str,
        depth: usize,
    ) -> Result<Self, Refusal> {
        /// A class that is its own base would never end.
        const DEEPEST: usize = 8;
        let config = Config::parse(text);
        if let Some(base) = config.get("BaseClass")
            && depth < DEEPEST
            && let Ok(base) = orbiter.read(&format!("Config/{}.cfg", base.value))
        {
            self = self.refined(orbiter, &base.text, depth + 1)?;
        }
        self.refine(&config)?;
        Ok(self)
    }
    // ANCHOR_END: read

    fn refine(&mut self, config: &Config) -> Result<(), Mistake> {
        let vector = |key| Ok(config.numbers::<3>(key)?.map(DVec3::from));
        let set = |value: &mut f64, key| {
            config.number(key).map(|new| *value = new.unwrap_or(*value))
        };
        set(&mut self.size, "Size")?;
        set(&mut self.empty_mass, "Mass")?;
        set(&mut self.damping, "GravityGradientDamping")?;
        self.inertia = vector("Inertia")?.or(self.inertia);
        self.camera = vector("CameraOffset")?.unwrap_or(self.camera);
        let frame = &mut self.airframe;
        frame.cross_sections = vector("CrossSections")?.unwrap_or(frame.cross_sections);
        // One file has a single number here. The original ignores it without a word.
        if let Some(line) = config.get("RotResistance")
            && let Ok(drag) = line.numbers::<3>()
        {
            frame.turning_drag = drag.into();
        }
        if let Some(coefficients) = config.get("CW") {
            // The second number is for a flow from behind. The original reads it, too,
            // and never uses it.
            let mut given = coefficients.all_numbers();
            let ahead = given.next().unwrap_or(0.1);
            let mut across = given.skip(1);
            let [side, up] = [(); 2].map(|()| across.next().unwrap_or(0.3));
            frame.blunt = Some(DVec3::new(side, up, ahead));
        }
        if let Some([nose, left, right]) = config
            .get("TouchdownPoints")
            .map(|feet| feet.numbers::<9>())
            .transpose()?
            .map(|all| [0, 3, 6].map(|first| DVec3::from_slice(&all[first..])))
        {
            self.gear = Gear::new([nose, left, right].map(Foot::usual), &[]);
        }
        if let Some(focus) = config.get("EnableFocus") {
            self.has_pilot = focus.flag()?;
        }
        if config.flag("EnableXPDR")? {
            let channel = config.number("XPDR")?.unwrap_or(0.0);
            self.transponder = Some(channel as u32);
        }
        if let Some(mesh) = config.get("MeshName") {
            self.meshes.push((mesh.value.to_owned(), DVec3::ZERO));
        }

        for number in 1.. {
            let Some(item) = config.get(&format!("PropellantResource{number}")) else {
                break;
            };
            let mut numbers = item.all_numbers();
            let capacity = numbers.next().unwrap_or(0.0);
            self.tanks.push(TankDesign {
                capacity,
                efficiency: numbers.next().unwrap_or(1.0),
            });
        }
        if self.tanks.is_empty() {
            let capacity = config.number("MaxFuel")?;
            self.tanks.extend(capacity.map(TankDesign::new));
        }

        let mut exhaust_speed = 5e4;
        set(&mut exhaust_speed, "Isp")?;
        for (key, group, direction) in [
            ("MaxMainThrust", Group::Main, DVec3::Z),
            ("MaxRetroThrust", Group::Retro, -DVec3::Z),
            ("MaxHoverThrust", Group::Hover, DVec3::Y),
        ] {
            if let Some(thrust) = config.number(key)? {
                let engine = (DVec3::ZERO, direction);
                self.add_group(group, thrust, exhaust_speed, &[engine]);
            }
        }
        if let Some(thrust) = config.number("MaxAttitudeThrust")? {
            self.add_small_thrusters(thrust, exhaust_speed);
        }
        self.light(config)?;

        if let (Some(place), Some(direction), Some(up)) =
            (vector("DockRef")?, vector("DockDir")?, vector("DockRot")?)
        {
            let port = Port {
                place,
                direction,
                up,
                channel: None,
            };
            match self.ports.first_mut() {
                Some(first) => *first = port,
                None => self.ports.push(port),
            }
        }
        let ports = config.list("DOCKLIST").unwrap_or_default();
        self.ports.extend(ports.iter().filter_map(port));
        let attachments = config.list("ATTACHMENT").unwrap_or_default();
        self.attachments
            .extend(attachments.iter().filter_map(attachment));
        Ok(())
    }

    // ANCHOR: light
    /// Gives flames to the engines, at the places that a file names.
    fn light(&mut self, config: &Config) -> Result<(), Mistake> {
        use Group::*;
        let mut add = |key: &str, engines: &[(Group, usize)], size: [f64; 2]| {
            let [length, width] = size;
            let Some(place) = config.numbers::<3>(key)? else {
                return Ok(false);
            };
            for (group, member) in engines {
                let mut groups = self.groups.iter();
                let group = groups.find(|(kind, _)| kind == group);
                let Some(&thruster) = group.and_then(|(_, all)| all.get(*member))
                else {
                    continue;
                };
                self.flames.push(Flame {
                    thruster,
                    place: place.into(),
                    direction: -self.thrusters[thruster].engine.direction,
                    length,
                    width,
                    flicker: 0.0,
                });
            }
            Ok(true)
        };
        for (key, group, size) in [
            ("MEngineRef", Main, [16.0, 1.0]),
            ("REngineRef", Retro, [8.0, 0.5]),
            ("HEngineRef", Hover, [12.0, 1.0]),
        ] {
            let mut number = 1;
            while add(&format!("{key}{number}"), &[(group, 0)], size)? {
                number += 1;
            }
        }
        const SMALL: [f64; 2] = [3.0, 0.39];
        for (key, engines) in [
            ("AttRefX00", &[(PitchUp, 0), (Up, 0)][..]),
            ("AttRefX01", &[(PitchUp, 1), (Down, 0)]),
            ("AttRefX10", &[(PitchDown, 0), (Down, 0)]),
            ("AttRefX11", &[(PitchDown, 1), (Up, 0)]),
            ("AttRefY01", &[(YawLeft, 0), (Left, 0)]),
            ("AttRefY00", &[(YawLeft, 1), (Right, 0)]),
            ("AttRefY11", &[(YawRight, 0), (Right, 0)]),
            ("AttRefY10", &[(YawRight, 1), (Left, 0)]),
            ("AttRefZ00", &[(BankRight, 0)]),
            ("AttRefZ01", &[(BankRight, 1)]),
            ("AttRefZ11", &[(BankLeft, 0)]),
            ("AttRefZ10", &[(BankLeft, 1)]),
        ] {
            add(key, engines, SMALL)?;
        }
        for (key, group) in [("LongAttRef0", Back), ("LongAttRef1", Forward)] {
            let mut number = 0;
            while add(&format!("{key}{number}"), &[(group, 0)], SMALL)? {
                number += 1;
            }
        }
        Ok(())
    }
    // ANCHOR_END: light

    /// Adds engines that work together and draw from the first tank.
    pub(crate) fn add_group(
        &mut self,
        group: Group,
        thrust: f64,
        exhaust_speed: f64,
        engines: &[(DVec3, DVec3)],
    ) {
        let first = self.thrusters.len();
        let tank = (!self.tanks.is_empty()).then_some(0);
        self.thrusters
            .extend(engines.iter().map(|&(place, direction)| ThrusterDesign {
                engine: Engine {
                    place,
                    direction,
                    thrust,
                    exhaust_speed,
                    loss_in_air: 0.0,
                },
                tank,
            }));
        let members = (first..self.thrusters.len()).collect();
        self.groups.push((group, members));
    }

    // ANCHOR: small
    /// Six thrusters that move the ship and six pairs that turn it, at the distance of
    /// its size. C++: `Vessel::CreateDefaultAttitudeSet`.
    fn add_small_thrusters(&mut self, thrust: f64, exhaust_speed: f64) {
        use DVec3 as V;
        for (group, direction) in [
            (Group::Up, V::Y),
            (Group::Down, -V::Y),
            (Group::Left, -V::X),
            (Group::Right, V::X),
            (Group::Forward, V::Z),
            (Group::Back, -V::Z),
        ] {
            self.add_group(group, thrust, exhaust_speed, &[(V::ZERO, direction)]);
        }
        for (group, arm, direction) in [
            (Group::PitchUp, V::Z, V::Y),
            (Group::PitchDown, V::Z, -V::Y),
            (Group::YawLeft, V::Z, -V::X),
            (Group::YawRight, V::Z, V::X),
            (Group::BankLeft, V::X, V::Y),
            (Group::BankRight, -V::X, V::Y),
        ] {
            let arm = arm * self.size;
            let pair = [(arm, direction), (-arm, -direction)];
            self.add_group(group, thrust / 2.0, exhaust_speed, &pair);
        }
    }
    // ANCHOR_END: small
}

/// Why a design cannot be read.
enum Refusal {
    Mistake(Mistake),
    File(FileError),
}

impl From<Mistake> for Refusal {
    fn from(mistake: Mistake) -> Self {
        Self::Mistake(mistake)
    }
}

impl From<FileError> for Refusal {
    fn from(error: FileError) -> Self {
        Self::File(error)
    }
}

/// Three vectors at the beginning of a list of numbers.
fn vectors(numbers: &[f64]) -> Option<[DVec3; 3]> {
    let (&[a, b, c, d, e, f, g, h, i], _) = numbers.split_first_chunk::<9>()?;
    Some([[a, b, c], [d, e, f], [g, h, i]].map(DVec3::from))
}

/// The whole line as a value.
fn whole<'a>(line: &Line<'a>) -> Item<'a> {
    Item {
        line: *line,
        key: "",
        value: line.text,
    }
}

/// A line such as `0 0 5   0 0 1   0 1 0   540`.
fn port(line: &Line) -> Option<Port> {
    let numbers: Vec<_> = whole(line).all_numbers().collect();
    let [place, direction, up] = vectors(&numbers)?;
    Some(Port {
        place,
        direction,
        up,
        channel: numbers.get(9).map(|&channel| channel as u32),
    })
}

/// A line such as `P 0 2.6 0   0 1 0   0 0 1  XS`.
fn attachment(line: &Line) -> Option<Attachment> {
    let entry = line.entry();
    let numbers: Vec<_> = entry.all_numbers().collect();
    let [place, direction, up] = vectors(&numbers)?;
    let name = entry.value.split_whitespace().nth(9).unwrap_or_default();
    Some(Attachment {
        to_parent: entry.key.eq_ignore_ascii_case("P"),
        place,
        direction,
        up,
        name: name.to_owned(),
        is_loose: false,
        part: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn design(text: &str) -> Design {
        let mut design = Design::default();
        design.refine(&Config::parse(text)).expect("a design");
        design
    }

    #[test]
    fn a_ship_without_words_is_the_originals() {
        let nothing = design("");
        assert_eq!(nothing, Design::default());
        assert_eq!(nothing.body().inertia, DVec3::new(20.0, 20.0, 10.0));
    }

    #[test]
    fn a_file_says_where_the_flames_are() {
        let ship = design(
            "MaxFuel = 10\nMaxMainThrust = 1000\nMaxAttitudeThrust = 10\n\
             MEngineRef1 = -1 0 -5\nMEngineRef2 = 1 0 -5\nREngineRef1 = 0 0 5\n\
             AttRefX00 = 0 -2 6.5\nAttRefX11 = 0 -2 -6\nLongAttRef00 = 0 0 9",
        );
        // There is no retro engine for a flame. Two small nozzles have two tasks each.
        assert_eq!(ship.flames.len(), 2 + 2 + 2 + 1);
        assert_eq!(ship.flames[0].direction, -DVec3::Z);
        for flame in &ship.flames {
            let Engine { direction, .. } = ship.thrusters[flame.thruster].engine;
            assert_eq!(flame.direction, -direction);
        }
    }

    // ANCHOR: test_file
    #[test]
    fn a_file_describes_a_ship() {
        let ship = design(
            "Size = 12.0\nMass = 2500\nInertia = 11.7 11.7 2.85 ; was: 7.57 5.85 10.94\n\
             EnableXPDR = TRUE\nXPDR = 470\nPropellantResource1 = 50\nISP = 3000\n\
             MaxAttitudeThrust = 500\n\
             BEGIN_DOCKLIST\n0 0 5   0 0 1    0 1 0  540\n0 0 -5  0 0 -1  0 1 0\n\
             END_DOCKLIST\n\
             BEGIN_ATTACHMENT\nP 0 2.6 0  0 1 0  0 0 1  XS\nC 0 0 -5  0 0 1  0 1 0\n\
             END_ATTACHMENT\n",
        );
        assert_eq!(ship.empty_mass, 2500.0);
        assert_eq!(ship.inertia, Some(DVec3::new(11.7, 11.7, 2.85)));
        assert_eq!(ship.transponder, Some(470));
        assert_eq!(ship.tanks, [TankDesign::new(50.0)]);
        // Six thrusters to move, and six pairs to turn.
        assert_eq!(ship.thrusters.len(), 18);
        assert_eq!(ship.groups.len(), 12);
        let (_, nose_up) = &ship.groups[6];
        let front = ship.thrusters[nose_up[0]].engine;
        assert_eq!(front.place, DVec3::Z * 12.0);
        assert_eq!(front.direction, DVec3::Y);
        assert_eq!((front.thrust, front.exhaust_speed), (250.0, 3000.0));
        let channels: Vec<_> = ship.ports.iter().map(|port| port.channel).collect();
        assert_eq!(channels, [Some(540), None]);
        let [parent, child] = &ship.attachments[..] else {
            panic!("two attachments");
        };
        assert!(parent.to_parent && !child.to_parent);
        assert_eq!((&*parent.name, &*child.name), ("XS", ""));
    }
    // ANCHOR_END: test_file

    #[test]
    fn a_wrong_number_is_reported() {
        let mistake = Design::default().refine(&Config::parse("Size = large"));
        assert_eq!(mistake.map_err(|mistake| mistake.line), Err(1));
    }

    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn all_classes_of_the_original_are_read() {
        let orbiter =
            Installation::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data"));
        let names = orbiter.names("Config/Vessels", "cfg");
        assert!(names.len() >= 7, "{names:?}");
        let classes = names.iter().filter_map(|name| name.strip_suffix(".cfg"));
        let others = ["LDEF", "ShuttlePB", "DeltaGlider", "DG-S", "Carina"];
        for class in classes.chain(others) {
            let design = Design::read(&orbiter, class);
            let design = design.unwrap_or_else(|error| panic!("{class}: {error}"));
            assert!(design.empty_mass > 0.0 && design.size > 0.0, "{class}");
        }
        let station = Design::read(&orbiter, "ISS").expect("a station");
        assert_eq!(
            (station.empty_mass, station.transponder),
            (450e3, Some(466))
        );
        assert!(!station.ports.is_empty() && station.thrusters.is_empty());
        assert!(Design::read(&orbiter, "Nothing").is_err());
    }
}
