# Chapter 3 · What Is a Vessel?

The file `Vessel.cpp` of the original has 11,779 lines. It knows about engines and tanks, wings and
wheels, docking ports, radios, animations, exhaust smoke and the flight recorder. No wonder: in
Orbiter, everything that is not a star, a planet or a moon is a vessel. A glider is one, and so is a
space station, a satellite, or an empty fuel tank that somebody has dropped.

What do all these have in common? Surprisingly little. In this chapter we take the giant apart, and
look at what remains when we put only the necessary pieces together again.

**In this chapter you will learn:**

- which data every ship has, and which only some
- how a text file describes a ship
- how the parts of a ship become entities of their own
- what a ship's module may do, and when it is asked
- in what order forces are collected and used
- why the push of the engines is computed only once per step

## What every ship has

Think about what our simulator already asks of a ship. Volume 1 asked where it is and how fast it
moves. Chapter 1 asked how it points, and Chapter 2 how hard it is to turn. Everything else is
optional. A ship *may* have tanks. It *may* have engines, and if it has some, there may be one or
fifty of them. A station has docking ports and no engine. The empty tank has nothing at all.

So there is a short list of facts that every ship needs, and several lists of parts, which may be
empty. We call the whole description a **design**. Four of its lists belong to the next volume: the
flames and puffs of the engines, and what the air and the ground can touch. The last ones, from
`ramjets` on, are for the large ships of Volume 4, and for ships that other people add:

```rust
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
    /// The thrusters that take their oxygen from the air, as indices.
    pub ramjets: Vec<(usize, Ramjet)>,
    /// The thrusters behind a door, and the animation of this door. They get no propellant
    /// before it is open.
    pub doors: Vec<(usize, usize)>,
    /// What the wings bear. Without this they bear everything.
    pub strength: Option<Strength>,
    /// The rooms with air for the crew.
    pub cabin: Option<CabinDesign>,
    /// The seats for passengers.
    pub seats: Vec<Seat>,
    /// The lights that others shall see.
    pub beacons: Vec<Beacon>,
    /// The lights that shine on something.
    pub lights: Vec<Light>,
    /// The thrusters that sit on a moving part, each with the index of this part in
    /// [`Animations::parts`]. The design has them as the ship is drawn in its mesh file.
    pub mounts: Vec<(usize, usize)>,
    /// The engines that the pilot can turn.
    pub pods: Vec<Pod>,
    /// Whether the ship feels the mass of what hangs on it. In the original only the ships
    /// that are made for cargo do.
    pub feels_loads: bool,
    /// How the pilot takes something with the holds of the ship, if this is possible.
    pub grapple: Option<Grapple>,
    /// The parachutes on which it comes down.
    pub parachutes: Option<Bag>,
    /// What it does in a rocket that consists of several ships.
    pub role: Option<Role>,
    /// The program that made this design, if it is not one of this port. It may do more for
    /// the ship while it flies.
    pub module: Option<String>,
}

impl Design {
    /// Numbers all engines and all tanks anew, so that there is room for some before them.
    /// The files of the original count them in the order in which it makes them.
    pub(crate) fn make_room(&mut self, engines: usize, tanks: usize) {
        for tank in self.thrusters.iter_mut().filter_map(|it| it.tank.as_mut()) {
            *tank += tanks;
        }
        let members = self.groups.iter_mut().flat_map(|(_, members)| members);
        let flames = self.flames.iter_mut().map(|flame| &mut flame.thruster);
        let jets = self.jets.iter_mut().map(|jet| &mut jet.thruster);
        let pairs = self.doors.iter_mut().chain(&mut self.mounts);
        let pairs = pairs.map(|(thruster, _)| thruster);
        let lights = self.lights.iter_mut();
        let lights = lights.filter_map(|light| match &mut light.source {
            Source::Engine(number) => Some(number),
            Source::Lamp(_) => None,
        });
        let ramjets = self.ramjets.iter_mut().map(|(thruster, _)| thruster);
        let numbers = members.chain(flames).chain(jets).chain(pairs);
        for number in numbers.chain(lights).chain(ramjets) {
            *number += engines;
        }
    }
}

/// What a ship does in a rocket that consists of several ships.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// It has the crew and steers all others.
    Orbiter,
    /// It has the propellant for the engines of the orbiter.
    Tank,
    /// It burns by itself, and leaves first.
    Booster,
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
            ramjets: Vec::new(),
            doors: Vec::new(),
            strength: None,
            cabin: None,
            seats: Vec::new(),
            beacons: Vec::new(),
            lights: Vec::new(),
            mounts: Vec::new(),
            pods: Vec::new(),
            feels_loads: false,
            grapple: None,
            parachutes: None,
            role: None,
            module: None,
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
```

A design is not a ship. It is what all ships of one class have in common, such as all Delta-gliders.
A flight has one design for the class `DeltaGlider`, and perhaps five ships that were built from it.
The original has no such type. It makes a ship first, and the ship then describes itself with a
hundred function calls.

The `Default` is worth a look. An author who forgets a line gets a ship that is 10 meters large and
has a mass of 1000 kilograms. If the moments of inertia are missing, the size has to do: twice the
size about the two long axes, and once the size about $z$. The unit is wrong, because meters are not
square meters, so this is no more than a guess. We take over the numbers, because old add-ons rely
on them.

## Tanks and engines

The two most important kinds of parts need only a few numbers:

```rust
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
```

An engine has a place, a direction and a largest thrust, and Chapter 2 told us what to do with them:

```rust
/// An engine. The place and the direction are in the axes of the ship.
/// C++: `ThrustSpec`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Engine {
    /// Where it pushes. C++: `ref`.
    pub place: DVec3,
    /// To where it pushes the ship, with length 1. C++: `dir`.
    pub direction: DVec3,
    /// The largest thrust in vacuum, in newtons. C++: `maxth0`.
    pub thrust: f64,
    /// The speed of the exhaust in vacuum, in m/s. C++: `isp0`.
    pub exhaust_speed: f64,
    /// How much of the thrust is lost per pascal of air pressure. C++: `pfac`.
    pub loss_in_air: f64,
}

impl Engine {
    /// How much propellant leaves the engine each second, in kg/s, at a level from 0 to 1.
    /// The air does not change it.
    pub fn flow(&self, level: f64) -> f64 {
        self.thrust * level / self.exhaust_speed
    }

    /// The force on the ship, in newtons, at a level and in air of a pressure in pascals.
    /// C++: `Vessel::ThrusterAtmScale`.
    pub fn force(&self, level: f64, pressure: f64) -> DVec3 {
        let left = (1.0 - pressure * self.loss_in_air).max(0.0);
        self.direction * (self.thrust * level * left)
    }

    /// The torque of a force that acts where the engine is, in N·m. The frame is
    /// left-handed, and the force comes first in the product.
    pub fn torque(&self, force: DVec3) -> DVec3 {
        force.cross(self.place)
    }
}
```

What the exhaust speed means, and where the propellant goes, is the subject of the next chapter. For
the moment it is enough that a running engine empties a tank.

Look at the field `tank`. In a design, the parts refer to each other by their number in the list.
This is simple and easy to write down, but it works only as long as nobody removes a part from the
middle of a list. A design never changes, so it is good enough here. In the world of the simulation
we will do better.

Thrusters rarely work alone. To lift the nose, a ShuttlePB fires four of its small thrusters, two in
front that push up and two behind that push down. Such a team is a **group**. The original has 15
kinds of groups with a fixed meaning, and the pilot commands groups, never single thrusters. (We add
two for ships of Volume 4: engines that breathe air, and engines that turn. In the original they are
the private matter of one ship. `Own` is for what a ship that is written as a script adds.)

```rust
/// Thrusters that get the same command, by what they do to the ship.
/// C++: `THGROUP_TYPE`, in the same order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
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
    /// C++: `THGROUP_USER`.
    Ramjet,
    /// C++: `THGROUP_USER` as well.
    Pods,
    /// Something that only this ship has, by its number. The first one is 1.
    /// C++: `THGROUP_USER` once more.
    Own(u8),
}

impl Group {
    /// All groups with a name, in the order of the original.
    pub const ALL: [Self; 17] = [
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
        Self::Ramjet,
        Self::Pods,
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
            Self::Ramjet => "ramjet",
            Self::Pods => "pods",
            Self::Own(number) => return write!(f, "group {number}"),
        })
    }
}
```

A design needs to say only which thrusters belong to which group. A thruster may be in several of
them. The one at the front right that pushes up is in "nose up", in "bank left" and in "up".

## A ship in a text file

LDEF, the satellite from Chapter 2, is described by a text file, `Config/Vessels/LDEF.cfg`. Among
others, it has these lines, with the keys on the left and the values on the right:

```text
Size = 12.0
Mass = 2500
Inertia = 11.7 11.7 2.85
PropellantResource1 = 50
ISP = 97654321
MaxAttitudeThrust = 500
```

The real LDEF had no engines. This one has a tank of 50 kilograms, and an exhaust speed of a third
of the speed of light, so that it can be moved about for a very long time. The file does not say
where its thrusters are. One line about the thrust is enough, and the simulator arranges them by
itself:

```rust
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
```

Six thrusters in the center move the ship along its axes. Six pairs, as far away from the center as
the size says, turn it. The two thrusters of a pair push in opposite directions, so their forces
cancel, and their torques add up.

The reader of these files needs nothing new. Chapter 10 of Volume 1 has built the tools, and here
they are asked for one key after the other:

```rust
impl Design {
    /// Reads the description of a class. C++: `Vessel::OpenConfigFile`, `SetClassCaps`.
    pub fn read(orbiter: &Installation, class: &str) -> Result<Self, FileError> {
        Self::read_for(orbiter, class, FlightModel::default())
    }

    /// The same for a flight model.
    pub fn read_for(
        orbiter: &Installation,
        class: &str,
        model: FlightModel,
    ) -> Result<Self, FileError> {
        if let Ok(file) = ship_file(orbiter, class) {
            let ship = file.text.parse::<Blueprint>();
            return ship
                .map_or_else(|flaw| Err(file.flawed(flaw)), |ship| Ok(ship.design));
        }
        let modules = orbiter.modules();
        // The ships of a program need no file.
        let file = class_file(orbiter, class).or_else(|error| {
            modules.program(class).ok_or(error).map(|_| TextFile {
                path: class.into(),
                text: format!("Module = {class}"),
            })
        })?;
        let config = Config::parse(&file.text);
        let module = config.get("Module").map_or("", |item| item.value);
        let design = match (modules.program(module), modules.file(module)) {
            (Some(make), _) => {
                let brief = Brief {
                    config: &config,
                    model,
                    orbiter,
                };
                make(&brief).map_err(|mistake| file.wrong(mistake))?
            }
            (None, Some(ship)) => ship.design,
            (None, None) => ships::stranger(module),
        };
        let design = Self {
            module: modules.has(module).then(|| module.to_owned()),
            ..design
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
```

The first lines and those about modules are for later: a class can also have a file of a new kind,
which says more, or it can belong to a program that somebody has added (Volume 4, Chapter 10).

A class can name another one as its base. Then the file of the base is read first, and the lines of
the class itself come after it and replace what they repeat. A class whose file is missing is an
error, as in the original. A scenario with an unknown ship is not worth starting.

## Ships that are programs

The file of the ShuttlePB is even shorter. It has a name, and the line `Module = ShuttlePB`. The
rest is a program: a library for Windows whose C++ code the simulator calls. The author of a ship
writes functions with fixed names, and four of them matter most:

- `clbkSetClassCaps` is called once and describes the ship: its mass, its tanks, its thrusters.
- `clbkPreStep` and `clbkPostStep` are called in every step, before and after everything has moved.
  Here a ship does what only this ship can do. It moves its landing gear, watches the temperature of
  its hull, or lets something fail.
- `clbkConsumeBufferedKey` is called when somebody presses a key. The ship may take it, and then the
  simulator does not see it.

We cannot call a Windows library from macOS, and we would not want to. But the source code of these
ships is part of the original, and what `clbkSetClassCaps` does is not really a program. It is data
in the clothes of a program. In Rust we write it as data:

```rust
/// The smallest ship. C++: `ShuttlePB::clbkSetClassCaps`.
pub fn shuttle_pb() -> Design {
    /// The speed of the exhaust, in m/s, for all engines.
    const EXHAUST: f64 = 5e4;
    let engine = |place, direction, thrust| ThrusterDesign {
        engine: Engine {
            place,
            direction,
            thrust,
            exhaust_speed: EXHAUST,
            loss_in_air: 0.0,
        },
        tank: Some(0),
    };
    let small = |place, direction| engine(place, direction, 200.0);
    let (up, down) = (DVec3::Y, -DVec3::Y);
    let (left, right) = (-DVec3::X, DVec3::X);
    let [main, hover] = [14, 15];
    Design {
        size: 3.5,
        empty_mass: 500.0,
        inertia: Some(v(2.28, 2.31, 0.79)),
        tanks: vec![TankDesign::new(750.0)],
        thrusters: vec![
            small(v(1.0, 0.0, 3.0), up),
            small(v(1.0, 0.0, 3.0), down),
            small(v(-1.0, 0.0, 3.0), up),
            small(v(-1.0, 0.0, 3.0), down),
            small(v(1.0, 0.0, -3.0), up),
            small(v(1.0, 0.0, -3.0), down),
            small(v(-1.0, 0.0, -3.0), up),
            small(v(-1.0, 0.0, -3.0), down),
            small(v(1.0, 0.0, 3.0), left),
            small(v(-1.0, 0.0, 3.0), right),
            small(v(1.0, 0.0, -3.0), left),
            small(v(-1.0, 0.0, -3.0), right),
            small(v(0.0, 0.0, -3.0), DVec3::Z),
            small(v(0.0, 0.0, 3.0), -DVec3::Z),
            engine(v(0.0, 0.0, -4.35), DVec3::Z, 3e4),
            engine(v(0.0, -1.5, 0.0), up, 1.5e4),
        ],
        groups: vec![
            (Group::Main, vec![main]),
            (Group::Hover, vec![hover]),
            (Group::PitchUp, vec![0, 2, 5, 7]),
            (Group::PitchDown, vec![1, 3, 4, 6]),
            (Group::BankLeft, vec![0, 4, 3, 7]),
            (Group::BankRight, vec![1, 5, 2, 6]),
            (Group::Up, vec![0, 4, 2, 6]),
            (Group::Down, vec![1, 5, 3, 7]),
            (Group::YawLeft, vec![8, 11]),
            (Group::YawRight, vec![9, 10]),
            (Group::Left, vec![8, 10]),
            (Group::Right, vec![9, 11]),
            (Group::Forward, vec![12]),
            (Group::Back, vec![13]),
        ],
        ports: vec![Port {
            place: v(0.0, 1.3, -1.0),
            direction: up,
            up: -DVec3::Z,
            channel: None,
        }],
        meshes: vec![("ShuttlePB".to_owned(), DVec3::ZERO)],
        animations: flaps(),
        flames: pb_flames(main, hover),
        jets: pb_jets(main, hover),
        airframe: pb_airframe(),
        gear: pb_gear(),
        camera: v(0.0, 0.8, 0.0),
        ..Design::default()
    }
}
```

This is the complete ShuttlePB. The four functions `pb_flames`, `pb_jets`, `pb_airframe` and
`pb_gear` describe its fire, its wings and its feet. They have to wait for Volume 3. The closures
`engine` and `small` save us from repeating what all its engines share. The indices are those of the
original, and they must not change: old scenarios store the levels of the engines by their number.

A mistake in such a table is hard to see. If one thruster of "nose up" pushed to the wrong side, the
ship would still fly, and only feel a little odd. So we let a test compare the groups with their
names:

```rust
#[test]
fn every_group_does_what_its_name_says() {
    for design in fleet() {
        for (group, force, torque) in [
            (Group::Main, DVec3::Z, DVec3::ZERO),
            (Group::Hover, DVec3::Y, DVec3::ZERO),
            (Group::PitchUp, DVec3::ZERO, DVec3::X),
            (Group::PitchDown, DVec3::ZERO, -DVec3::X),
            (Group::YawLeft, DVec3::ZERO, DVec3::Y),
            (Group::YawRight, DVec3::ZERO, -DVec3::Y),
            (Group::BankLeft, DVec3::ZERO, -DVec3::Z),
            (Group::BankRight, DVec3::ZERO, DVec3::Z),
            (Group::Right, DVec3::X, DVec3::ZERO),
            (Group::Left, -DVec3::X, DVec3::ZERO),
            (Group::Up, DVec3::Y, DVec3::ZERO),
            (Group::Down, -DVec3::Y, DVec3::ZERO),
            (Group::Forward, DVec3::Z, DVec3::ZERO),
            (Group::Back, -DVec3::Z, DVec3::ZERO),
        ] {
            // The main engines of the space shuttle turn (Volume 4, Chapter 5).
            if design.role.is_some() && group == Group::Main {
                continue;
            }
            let Some((pushed, turned)) = push(&design, group) else {
                // Not every ship can hover, and a jet pack has only small thrusters.
                assert!(matches!(group, Group::Main | Group::Hover), "{group}");
                continue;
            };
            for (is, wanted) in [(pushed, force), (turned, torque)] {
                // Engines that balance leave a rounding error, which has no
                // direction.
                let balanced = is.length() < 1e-9 * 1e5;
                let is = if balanced {
                    DVec3::ZERO
                } else {
                    is.normalize()
                };
                assert!(is.distance(wanted) < 1e-9, "{group:?}: {is}");
            }
        }
    }
}
```

A turning group must have no force, and its torque must point along the right axis. A moving group
must have no torque. (The retro engines have a test of their own.) A ship may have no main engines
or none for hovering, but it must be able to turn to all sides. `fleet` lists all ships that we have
ported, so the Delta-glider is on trial here, too. Its three hover engines are not alike, and the
author of the original has chosen the thrust of the two rear ones so that they balance the one in
front.

## Parts as entities

Now we build ships from designs. In the original, a vessel is one large object with arrays of tanks,
thrusters and ports. We make each part an entity of its own:

![A ship is an entity, and its tanks, thrusters, groups and ports are entities that belong to it. A dashed line is a reference.](../images/ch03-components.svg)

What ties them to their ship is a relationship, the tool that already tied the moons to their
planets in Volume 1:

```rust
/// The ship to which something belongs. A part disappears with its ship.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[relationship(relationship_target = Parts)]
pub struct PartOf(pub Entity);

/// All parts of a ship, in the order in which its [`Design`] has them.
#[derive(Component, Debug)]
#[relationship_target(relationship = PartOf, linked_spawn)]
pub struct Parts(Vec<Entity>);

impl Parts {
    /// The parts, in their order.
    pub fn iter(&self) -> impl Iterator<Item = Entity> {
        self.0.iter().copied()
    }
}

/// What a ship is without its parts.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Hull {
    /// The distance from the center to the farthest part, roughly, in meters.
    pub size: f64,
    /// The mass with empty tanks, in kilograms.
    pub empty_mass: f64,
    /// The eyes of the pilot, as seen from the center of mass, in meters.
    pub seat: DVec3,
    /// Whether the ship feels the mass of what hangs on it.
    pub feels_loads: bool,
}
```

There is one difference. The relationship between a moon and a planet did not say what happens to
the moon when the planet disappears. A tank without its ship makes no sense, and so `linked_spawn`
tells Bevy to remove the parts together with the ship. The compiler and Bevy now guarantee what the
original does by hand in its destructor, with a dozen calls such as `ClearThrusterDefinitions`.

The parts themselves are small components:

```rust
/// A tank.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Tank {
    /// How much fits in, in kilograms.
    pub capacity: f64,
    /// How much is in it, in kilograms.
    pub contents: f64,
    /// How much better the engines use this propellant than others.
    pub efficiency: f64,
}

/// An engine.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Throttle)]
pub struct Thruster(pub Engine);

/// The tank from which an engine drinks. Without one it never runs.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FedBy(pub Entity);

/// How much an engine shall do, and how much it does, as parts of its largest thrust.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Throttle {
    /// A lever stays where it is put. C++: `level_permanent`.
    pub lever: f64,
    /// A key counts for one step. C++: `level_override`.
    pub held: f64,
    /// What the engine did in the last step, from 0 to 1. C++: `level`.
    pub level: f64,
}

impl Throttle {
    /// An engine that runs when the flight begins has run before, too.
    /// C++: `Vessel::SetThrusterLevel`.
    pub(crate) fn begin(&mut self, lever: f64) {
        (self.lever, self.level) = (lever, lever);
    }

    /// Puts the lever to a place. An engine that shall do less does it at once, one that
    /// shall do more waits for the next step, which knows whether there is fuel.
    pub(crate) fn put(&mut self, lever: f64) {
        self.lever = lever.clamp(0.0, 1.0);
        self.level = self.level.min(self.lever);
    }
}

/// Engines that work together.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct ThrusterGroup {
    /// What they do.
    pub kind: Group,
    /// The engines.
    pub thrusters: Vec<Entity>,
}

/// A place where another ship can dock.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct DockingPort(pub vessel::Port);

/// A place where something can be attached.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Attachment(pub vessel::Attachment);
```

`Thruster` contains the `Engine` that we have seen above. It never changes in flight. `Throttle`
changes all the time, and so it is a component of its own. A system that draws the flames of the
engines will want to read only the throttles, and a system that moves the levers has no business
with the place of an engine.

`FedBy` replaces the number of the tank. An `Entity` keeps its meaning when other parts come and go,
and if the tank itself is gone, the engine finds nothing and stops.

The function `equip` builds all of this from a design:

```rust
/// Gives a ship everything that its design has, with full tanks. Parts that it had before
/// disappear.
pub fn equip(world: &mut World, ship: Entity, design: &Design) {
    let full: f64 = design.tanks.iter().map(|tank| tank.capacity).sum();
    let hull = Hull {
        size: design.size,
        empty_mass: design.empty_mass,
        seat: design.camera,
        feels_loads: design.feels_loads,
    };
    let mass = Mass(design.empty_mass + full);
    let shape = Shape {
        meshes: design.meshes.clone(),
        animations: design.animations.clone(),
    };
    let states = AnimationStates::from(&design.animations);
    let switches = Switches(design.switches.clone());
    let wings = Wings(design.airframe.clone());
    let feet = Feet::new(design.gear.clone(), design.belly.clone());
    let mut entity = world.entity_mut(ship);
    entity
        .despawn_related::<Parts>()
        .insert((
            hull,
            mass,
            Rigid(design.body()),
            shape,
            states,
            switches,
            wings,
            feet,
            Hidden::default(),
        ))
        .insert_if_new(Attitude::default());
    if design.has_pilot {
        entity.insert_if_new(Pilot::default());
        entity.insert(Receivers(vec![Channel::default(); design.receivers]));
    } else {
        entity.remove::<(Pilot, Receivers)>();
    }
    furnish(&mut entity, design);

    let tanks: Vec<_> = (1..)
        .zip(&design.tanks)
        .map(|(number, tank)| {
            let name = Name::new(format!("tank {number}"));
            let tank = Tank {
                capacity: tank.capacity,
                contents: tank.capacity,
                efficiency: tank.efficiency,
            };
            world.spawn((name, PartOf(ship), tank)).id()
        })
        .collect();
    let thrusters: Vec<_> = (1..)
        .zip(&design.thrusters)
        .map(|(number, thruster)| {
            let name = Name::new(format!("thruster {number}"));
            let engine = (Thruster(thruster.engine), Swivel::from(thruster.engine));
            let mut part = world.spawn((name, PartOf(ship), engine));
            if let Some(&tank) = thruster.tank.and_then(|tank| tanks.get(tank)) {
                part.insert(FedBy(tank));
            }
            part.id()
        })
        .collect();
    let engine = |index: usize| thrusters.get(index).copied();
    let flames = design.flames.iter();
    let flames = flames.filter_map(|flame| Some((engine(flame.thruster)?, *flame)));
    let jets = design.jets.iter();
    let jets = jets.filter_map(|jet| Some((engine(jet.thruster)?, *jet)));
    let fire = Fire {
        flames: flames.collect(),
        jets: jets.collect(),
    };
    world.entity_mut(ship).insert(fire);
    fit(world, ship, design, &thrusters);
    for (kind, members) in &design.groups {
        let members = members.iter().filter_map(|&member| thrusters.get(member));
        let group = ThrusterGroup {
            kind: *kind,
            thrusters: members.copied().collect(),
        };
        world.spawn((Name::new(format!("group {kind}")), PartOf(ship), group));
    }
    for (number, port) in (1..).zip(&design.ports) {
        let name = Name::new(format!("port {number}"));
        let mut part = world.spawn((name, PartOf(ship), DockingPort(*port)));
        if let Some(channel) = port.channel {
            let channel = Channel::new(channel).unwrap_or_default();
            part.insert(Beacon::new(channel));
        }
    }
    for (number, place) in (1..).zip(&design.attachments) {
        let name = Name::new(format!("attachment {number}"));
        world.spawn((name, PartOf(ship), Attachment(place.clone())));
    }
}
```

You need not understand every line yet. Some of the parts belong to later chapters: `Pilot` to
Chapter 5, `Shape` and `AnimationStates` to Chapter 6, and the radios to Chapter 14. `Wings`, `Feet`
and `Fire` belong to Volume 3. The functions `furnish` and `fit` add what only some ships have, such
as a cabin with air or lamps. They are for Volume 4.

The order of the loops matters. The tanks come first, so that the thrusters can refer to them, and
the thrusters come before the groups. Bevy keeps the parts in the order in which they were added, so
thruster 5 of the design is thruster 5 of the ship.

Is this wasteful? A Delta-glider now consists of 40 entities instead of one object. We have measured
it on a laptop, with a hundred gliders and all their main engines running among the planets of the
solar system. We could not see a difference to a hundred ships without parts. The planets need more
time than all the tanks.

And the gain? A station has no thrusters, so no system that deals with thrusters ever sees it. A
window that lists all tanks in the world needs one line, `Query<(&Name, &Tank)>`. A damaged thruster
can get a component `Broken` some day, without a change to any type that exists.

## The module is a plugin

One thing is still missing: the code that only one ship has. In the original it lives in a class
that is derived from `VESSEL2`, `VESSEL3` or `VESSEL4`, and overrides `clbkPreStep`. With Bevy we
need no base class. A module is a plugin, and its functions are systems that ask only for their own
ships:

```rust
/// A ship with a thrifty engine: it stops when only half of the propellant is left.
#[derive(Component)]
struct Thrifty;

fn save_fuel(
    mut helm: Helm,
    ships: Query<(Entity, &Parts), With<Thrifty>>,
    tanks: Query<&Tank>,
) {
    for (ship, parts) in &ships {
        let mut tanks = parts.iter().filter_map(|part| tanks.get(part).ok());
        if tanks.any(|tank| tank.contents <= tank.capacity / 2.0) {
            helm.set(ship, Group::Main, 0.0);
        }
    }
}

/// The module of the thrifty ship.
fn thrifty_module(app: &mut App) {
    app.add_systems(SimStep, save_fuel.in_set(Thrust::Command));
}
```

The empty component `Thrifty` is a **marker**. It holds no data and only says "this ship is one of
ours". The filter `With<Thrifty>` does the rest, and the system never meets another ship.

The module does not touch the thrusters itself. It asks for a `Helm`, which knows how to find the
group of a ship and moves its levers:

```rust
/// Gives commands to the engines of ships.
#[derive(SystemParam)]
pub struct Helm<'w, 's> {
    ships: Query<'w, 's, &'static Parts>,
    groups: Query<'w, 's, &'static ThrusterGroup>,
    throttles: Query<'w, 's, &'static mut Throttle>,
}

impl Helm<'_, '_> {
    /// Changes the throttles of a group. A ship without this group does nothing.
    pub fn command(
        &mut self,
        ship: Entity,
        group: Group,
        mut change: impl FnMut(&mut Throttle),
    ) {
        let parts = self.ships.get(ship).into_iter().flat_map(Parts::iter);
        for part in parts {
            if let Ok(ThrusterGroup { kind, thrusters }) = self.groups.get(part)
                && *kind == group
            {
                for &thruster in thrusters {
                    if let Ok(mut throttle) = self.throttles.get_mut(thruster) {
                        change(&mut throttle);
                    }
                }
            }
        }
    }

    /// Holds a key: the group works during the next step. Several keys add up.
    /// C++: `Vessel::IncThrusterGroupOverride`.
    pub fn hold(&mut self, ship: Entity, group: Group, level: f64) {
        self.command(ship, group, |throttle| throttle.held += level);
    }

    /// Puts the lever of a group to a level. C++: `Vessel::SetThrusterGroupLevel`.
    pub fn set(&mut self, ship: Entity, group: Group, level: f64) {
        self.command(ship, group, |throttle| throttle.put(level));
    }
}
```

A `SystemParam` bundles several queries that belong together, so that a system can ask for all of
them with one word. The keyboard in Chapter 5 and the autopilots in Chapter 8 will hold the same
helm. None of them has to know how thrusters are stored.

## One step

When may a module speak? The answer is a matter of order, and it is the same for all who give
commands:

![The order of a step for a ship. In the orange box, everybody may speak who wants to command the ship.](../images/ch03-step.svg)

First the planets move. Then follows the phase `Forces`, which has two halves. In `Thrust::Command`,
keys, autopilots and modules say what the engines shall do. In `Thrust::Burn`, one system does it
for all engines in the world:

```rust
/// Lets all engines work for the duration of the step. C++: `Vessel::UpdateThrustForces`.
// DIVERGES: the original grants the thrust of a whole step to an engine whose tank
// becomes empty during the step, and divides by the mass at the beginning of the step.
fn burn(
    clock: Res<Clock>,
    unlimited: Res<UnlimitedFuel>,
    mut ships: Query<(&Parts, Option<&Nearby>, &mut Push)>,
    mut engines: Query<(&Thruster, &mut Throttle, Option<&FedBy>)>,
    mut tanks: Query<&mut Tank>,
) {
    for (parts, nearby, mut push) in &mut ships {
        let pressure = nearby.map_or(0.0, Nearby::pressure);
        for part in parts.iter() {
            let Ok((Thruster(engine), mut throttle, tank)) = engines.get_mut(part)
            else {
                continue;
            };
            let held = mem::take(&mut throttle.held);
            throttle.level = (throttle.lever + held).clamp(0.0, 1.0);
            if throttle.level == 0.0 {
                continue;
            }
            let tank = tank.and_then(|tank| tanks.get_mut(tank.0).ok());
            let Some(mut tank) = tank.filter(|tank| tank.contents > 0.0) else {
                *throttle = Throttle::default();
                continue;
            };
            let mut force = engine.force(throttle.level, pressure);
            if !unlimited.0 {
                let wanted =
                    engine.flow(throttle.level) / tank.efficiency * clock.step();
                let burned = wanted.min(tank.contents);
                tank.contents -= burned;
                push.burned += burned;
                if burned < wanted {
                    force *= burned / wanted;
                }
            }
            push.force += force;
            push.torque += engine.torque(force);
        }
    }
}

/// Everything on a ship that has a mass, except for its tanks.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct Weighed {
    hull: &'static Hull,
    parts: &'static Parts,
    crew: Option<&'static Crew>,
    cargo: Option<&'static Cargo>,
    mass: &'static mut Mass,
}

/// Weighs all ships at the end of the step. C++: `Vessel::UpdateMass`.
pub(crate) fn weigh(mut ships: Query<Weighed>, tanks: Query<&Tank>) {
    for mut ship in &mut ships {
        let tanks = ship.parts.iter().filter_map(|part| tanks.get(part).ok());
        let contents: f64 = tanks.map(|tank| tank.contents).sum();
        let crew = ship.crew.map_or(0.0, Crew::mass);
        let cargo = ship.cargo.map_or(0.0, |cargo| cargo.0);
        let mass = Mass(ship.hull.empty_mass + crew + cargo + contents);
        ship.mass.set_if_neq(mass);
    }
}
```

For every engine, the system adds the force and the torque to the `Push` of Chapter 2, where they
wait for the integrator. It takes the propellant out of the tank, and notes how much it was. In the
original the two sums are called `Flin_add` and `Amom_add`. (`Nearby` is the air around the ship. In
empty space its pressure is zero.)

After that the ships move, and at the very end `weigh` puts them on the scales. (Its lines about the
crew and the cargo are for the ships of Volume 4.)

There is a detail here that is easy to miss. The integrator of Chapter 2 looks at gravity several
times per step, at the places where the ship will be a little later. It does not ask the engines
again. It takes the push that was computed at the beginning, and only turns it with the ship. In a
frame of a sixtieth of a second, a pilot cannot move a lever far, so nothing is lost. But a ship
also becomes lighter while it burns, and at a time warp of 1000 a frame lasts 17 seconds. The next
chapter looks into this.

## At work

The program of this chapter first reads LDEF from its file:

```rust
let satellite = Design::read(&orbiter, "LDEF")?;
println!(
    "LDEF: {} kg, {} m, inertia {}, {} thrusters in {} groups",
    satellite.empty_mass,
    satellite.size,
    satellite.body().inertia,
    satellite.thrusters.len(),
    satellite.groups.len(),
);
```

```text
LDEF: 2500 kg, 12 m, inertia [11.7, 11.7, 2.85], 18 thrusters in 12 groups
```

Then it builds a ShuttlePB in a world of its own and walks through its parts. Here are some of them:

```text
PB-01, 1250 kg
tank 1            750 of 750 kg
thruster 1          200 N at  1    0     3, up      from tank 1
thruster 2          200 N at  1    0     3, down    from tank 1
thruster 3          200 N at -1    0     3, up      from tank 1
thruster 4          200 N at -1    0     3, down    from tank 1
…
thruster 13         200 N at  0    0    -3, forward from tank 1
thruster 14         200 N at  0    0     3, back    from tank 1
thruster 15       30000 N at  0    0 -4.35, forward from tank 1
thruster 16       15000 N at  0 -1.5     0, up      from tank 1
group main        thrusters 15
group hover       thrusters 16
group nose up     thrusters 1, 3, 6, 8
group nose down   thrusters 2, 4, 5, 7
…
port 1            at [0, 1.3, -1], looks up
```

Take thruster 1 with your finger, one meter to the right and three meters in front of the center. It
pushes up. Which way does it turn the ship? The nose goes up, because the thruster is in front, and
the right side goes up as well, because it is on the right. That is why it always works in a team.
The program adds up three of them:

```text
thrusters                     force, N       torque, N m
1, 3, 6, 8: nose up          [0, 0, 0]      [2400, 0, 0]
1, 3, 5, 7: up             [0, 800, 0]         [0, 0, 0]
1, 3, 6: one has failed    [0, 200, 0]    [1800, 0, 200]
```

In the first line the forces cancel and the torques do not. The ship turns and stays where it is. In
the second line it is the other way around. The third line is the first one with a failure: thruster
8 does not work. Now the ship not only turns more slowly. It also drifts upward and begins to bank.
If you have ever flown a real or simulated spacecraft with a dead thruster, you know the feeling.
Nothing does only what you asked for.

Finally the ShuttlePB gets the marker `Thrifty`, and its main lever is pushed all the way:

```rust
println!("\n  time  propellant         mass  engines");
app.world_mut().entity_mut(ship).insert(Thrifty);
let mut start = SystemState::<Helm>::new(app.world_mut());
start.get_mut(app.world_mut())?.set(ship, Group::Main, 1.0);
for minute in 1..=12 {
    for _ in 0..600 {
        advance(app.world_mut(), 0.1);
    }
    if minute % 2 == 0 {
        println!("{}", report(app.world(), ship, minute));
    }
}
```

```text
  time  propellant         mass  engines
 2 min     678.0 kg    1178.0 kg        1
 4 min     606.0 kg    1106.0 kg        1
 6 min     534.0 kg    1034.0 kg        1
 8 min     462.0 kg     962.0 kg        1
10 min     390.0 kg     890.0 kg        1
12 min     374.9 kg     874.9 kg        0
```

Every two minutes the tank loses 72 kilograms, and the ship becomes lighter by the same amount.
Between the tenth and the twelfth minute the tank is half empty. Our module pulls the lever back,
and nothing burns any more.

## How we know

For the generic keys, we have a test with the lines of LDEF's file and some more. It checks the
numbers that come out, thruster by thruster:

```rust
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
```

A second test reads every class file in the folder `Config/Vessels` of the original, and the ships
that are described elsewhere. A third one loads all scenarios of the original, saves them, loads
them again and compares. More than 700 ships in them now have their right mass, their tanks and
their engines, as far as the port knows their classes.

## What it leaves out

- Of the ships with a module, this volume has the ShuttlePB and the two versions of the
  Delta-glider. Volume 4 adds the Shuttle-A, Atlantis and, as files of a new kind, some others, such
  as the Dragonfly. Until then they take part with what their files say, which is not much. They are
  heavier or lighter than they should be, and have no engines.
- Wings, feet and fire do nothing yet (Volume 3). The meshes and the parts that move on them come to
  life in Chapter 6.
- A ship cannot get a new design in flight through a command. The function `equip` is ready for it,
  though, because it removes the old parts first.
- Only we can add a module, because it has to be compiled into the simulator. Volume 4, Chapter 10
  looks for a way out.

## Summary

- Every ship has a place, an attitude, a mass and moments of inertia. All else is a part that it may
  have or not.
- A design describes a class of ships. It comes from a text file, or from a module that we have
  rewritten as data.
- In the world, each part is an entity. A relationship ties it to its ship, and it disappears with
  the ship.
- Thrusters work in groups. In a turning group the forces cancel, and in a moving group the torques
  do.
- A module is a plugin whose systems look for a marker.
- Commands come first, then the engines burn once, then the ships move, and then they are weighed.

## Exercises

1. The ISS file says `Size = 55.0` and `Inertia = 395 559 290`. Suppose that the author had
   forgotten the second line. Which moments of inertia would the station get, and how much faster or
   slower would it turn about each axis with the same torque? *Hint:* look at `Design::body`.
2. Thruster 8 of the ShuttlePB has failed. Which other thruster would you switch off as well, so
   that "nose up" is a clean turn again? What does it cost? *Hint:* the forces must cancel in pairs,
   and the torque about $z$, too.
3. Write a module for a ship with a leak: its first tank loses one gram per second, whether an
   engine runs or not. Where in the step should the system run, and does the ship become lighter at
   the right time? *Hint:* follow the arrows in the figure of the step.
4. LDEF fires "nose up" for ten seconds. How much propellant does it use, and how fast does it turn
   afterward? *Hint:* the flow is the thrust divided by the exhaust speed.
5. A tank is dropped in flight: it shall become a ship of its own that flies beside the old one.
   Which components does it need, and which relationship has to change? *Hint:* what does every ship
   have?
