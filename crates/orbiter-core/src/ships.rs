//! The ships of the original whose descriptions are programs.
//!
//! Port of: Src/Vessel/ShuttlePB/ShuttlePB.cpp, Src/Vessel/HST/HST.cpp,
//!   Src/Vessel/Dragonfly/Dragonfly.cpp, Src/Vessel/Sphere/Sphere.cpp
//! Not ported: what is inside a Dragonfly

pub mod atlantis;
pub mod glider;
pub mod mmu;
pub mod shuttle_a;

use glam::DVec3;

pub use self::glider::delta_glider;
use crate::aerodynamics::{
    AirControl, Airfoil, Airframe, ControlSurface, Lift, Profile,
};
use crate::animation::{Animation, Animations, Motion, MovingPart};
use crate::blueprint::Blueprint;
use crate::config::{Config, Mistake};
use crate::contact::{Foot, Gear};
use crate::engine::Engine;
use crate::exhaust::{Flame, Jet, Puffs, Scale};
use crate::files::Installation;
use crate::vessel::{Design, FlightModel, Group, Port, TankDesign, ThrusterDesign};

const fn v(x: f64, y: f64, z: f64) -> DVec3 {
    DVec3::new(x, y, z)
}

// ANCHOR: pb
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
// ANCHOR_END: pb

fn pb_flames(main: usize, hover: usize) -> Vec<Flame> {
    let flame = |thruster, place, direction| Flame {
        thruster,
        place,
        direction,
        length: 8.0,
        width: 1.0,
        flicker: 0.0,
    };
    vec![
        flame(main, v(0.0, 0.3, -4.35), -DVec3::Z),
        flame(hover, v(0.0, -1.5, 1.0), -DVec3::Y),
        flame(hover, v(0.0, -1.5, -1.0), -DVec3::Y),
    ]
}

fn pb_jets(main: usize, hover: usize) -> Vec<Jet> {
    let smoke = Puffs {
        size: 5.0,
        rate: 16.0,
        speed: 200.0,
        spread: 0.15,
        life: 1.0,
        growth: 5.0,
        slowdown: 3.0,
        ..SMOKE
    };
    let fire = Puffs {
        size: 2.0,
        rate: 20.0,
        speed: 200.0,
        spread: 0.05,
        life: 0.1,
        growth: 8.0,
        ..FIRE
    };
    let main = |z, puffs| Jet {
        thruster: main,
        place: v(0.0, 0.3, z),
        direction: -DVec3::Z,
        puffs,
    };
    let below = |y, z, puffs| Jet {
        thruster: hover,
        place: v(0.0, y, z),
        direction: -DVec3::Y,
        puffs,
    };
    let thin = Puffs { rate: 8.0, ..smoke };
    let short = Puffs {
        rate: 10.0,
        life: 0.05,
        ..fire
    };
    vec![
        main(-10.0, smoke),
        main(-5.0, fire),
        below(-3.0, 1.0, thin),
        below(-3.0, -1.0, thin),
        below(-2.0, 1.0, short),
        below(-2.0, -1.0, short),
    ]
}

// ANCHOR: flaps
/// The two flaps of the ShuttlePB. As ailerons they move against each other, as elevators
/// together. C++: `trans_Laileron` and the three after it.
fn flaps() -> Animations {
    const LEFT: usize = 2;
    const RIGHT: usize = 3;
    let flap = |animation, group, degrees: f64| {
        let side = if group == LEFT { -1.0 } else { 1.0 };
        MovingPart {
            animation,
            during: [0.0, 1.0],
            mesh: 0,
            groups: vec![group],
            motion: Motion::Turn {
                hinge: v(side * 1.3, -0.725, -1.5),
                axis: v(side * 0.9619, -0.2735, 0.0).normalize(),
                angle: degrees.to_radians(),
            },
            parent: None,
        }
    };
    // Left aileron, right aileron, elevator: all are level in the middle.
    let level = Animation {
        drawn: 0.5,
        start: 0.5,
        word: None,
    };
    Animations {
        list: vec![level; 3],
        parts: vec![
            flap(0, LEFT, 20.0),
            flap(1, RIGHT, 20.0),
            flap(2, LEFT, -30.0),
            flap(2, RIGHT, 30.0),
        ],
    }
}
// ANCHOR_END: flaps

// ANCHOR: pb_air
/// The stubby wings of the ShuttlePB. C++: `ShuttlePB::vlift`, `hlift`.
fn pb_airframe() -> Airframe {
    /// The lift every 10 degrees of attack, from −180 to 180.
    const WING: [f64; 37] = [
        -0.1, -0.5, -0.4, -0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -0.2,
        -0.6, -0.6, -0.4, 0.2, 0.5, 0.9, 0.8, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 0.1, 0.4, 0.5, 0.3, -0.1,
    ];
    /// The lift every 45 degrees of slip.
    const HULL: [f64; 9] = [0.0, 0.4, 0.0, -0.4, 0.0, 0.4, 0.0, -0.4, 0.0];
    let table = |lifts: &[f64], step: f64| {
        let angles = (0u32..).map(|row| -180.0 + step * f64::from(row));
        angles
            .zip(lifts)
            .map(|(angle, &lift)| [angle, lift, 0.0])
            .collect()
    };
    let aileron = |side: f64, animation| ControlSurface {
        control: AirControl::Aileron,
        area: 1.5,
        lift: 0.25,
        place: v(side, 0.0, -2.5),
        axis: v(side, 0.0, 0.0),
        animation: Some(animation),
    };
    Airframe {
        cross_sections: v(10.5, 15.0, 5.8),
        turning_drag: v(0.025, 0.025, 0.02),
        airfoils: vec![
            Airfoil {
                lift: Lift::Vertical,
                place: DVec3::ZERO,
                chord: 2.0,
                area: 2.0,
                profile: Profile {
                    table: table(&WING, 10.0),
                    least_drag: 0.03,
                    broadside_drag: 0.4,
                    aspect_ratio: 1.0,
                    efficiency: 0.5,
                    has_waves: true,
                }
                .into(),
            },
            Airfoil {
                lift: Lift::Horizontal,
                place: DVec3::ZERO,
                chord: 2.0,
                area: 1.5,
                profile: Profile {
                    table: table(&HULL, 45.0),
                    least_drag: 0.03,
                    broadside_drag: 0.0,
                    aspect_ratio: 1.5,
                    efficiency: 0.6,
                    has_waves: true,
                }
                .into(),
            },
        ],
        surfaces: vec![
            ControlSurface {
                control: AirControl::Elevator,
                area: 1.5,
                lift: 0.7,
                place: v(0.0, 0.0, -2.5),
                axis: DVec3::X,
                animation: Some(2),
            },
            aileron(1.0, 0),
            aileron(-1.0, 1),
        ],
        ..Airframe::default()
    }
}
// ANCHOR_END: pb_air

/// A foot at a place, with a spring, and its friction to the side and along its way.
const fn foot(
    [x, y, z]: [f64; 3],
    [stiffness, damping]: [f64; 2],
    [grip, roll]: [f64; 2],
) -> Foot {
    Foot {
        place: v(x, y, z),
        stiffness,
        damping,
        grip,
        roll,
    }
}

/// The three skids of the ShuttlePB, and the corners of its hull. C++: `tdvtx`.
fn pb_gear() -> Gear {
    const SPRING: [f64; 2] = [2e4, 1e3];
    let legs = [
        foot([0.0, -1.5, 2.0], SPRING, [1.6, 1.0]),
        foot([-1.0, -1.5, -1.5], SPRING, [3.0, 1.0]),
        foot([1.0, -1.5, -1.5], SPRING, [3.0, 1.0]),
    ];
    let hull = [
        [-0.5, -0.75, 3.0],
        [0.5, -0.75, 3.0],
        [-2.6, -1.1, -1.9],
        [2.6, -1.1, -1.9],
        [-1.0, 1.3, 0.0],
        [1.0, 1.3, 0.0],
        [-1.0, 1.3, -2.0],
        [1.0, 1.3, -2.0],
        [0.0, 0.3, -3.8],
    ];
    Gear::new(legs, &hull.map(|place| foot(place, SPRING, [3.0; 2])))
}

// ANCHOR: puffs
/// White trails behind engines, which the Sun lights, as the ships of the original have
/// them. C++: `contrail`.
pub const SMOKE: Puffs = Puffs {
    size: 8.0,
    rate: 4.0,
    speed: 150.0,
    spread: 0.25,
    life: 3.0,
    growth: 4.0,
    slowdown: 2.0,
    glows: false,
    by_level: Scale::Root([0.0, 2.0]),
    by_air: Scale::Logarithm([1e-4, 1.0]),
};

/// Glowing gas behind the nozzle. C++: `exhaust_main`.
pub const FIRE: Puffs = Puffs {
    size: 2.0,
    rate: 13.0,
    speed: 150.0,
    spread: 0.1,
    life: 0.2,
    growth: 16.0,
    slowdown: 1.0,
    glows: true,
    by_level: Scale::Root([0.0, 1.0]),
    by_air: Scale::Logarithm([1e-5, 0.1]),
};
// ANCHOR_END: puffs

// ANCHOR: modules
/// What a program can look at when it describes a ship.
#[derive(Clone, Copy, Debug)]
pub struct Brief<'a> {
    /// The file of the class.
    pub config: &'a Config<'a>,
    /// How exactly the ship shall fly.
    pub model: FlightModel,
    /// All other files.
    pub orbiter: &'a Installation,
}

/// A program that says what a ship is made of. C++: `VESSEL2::clbkSetClassCaps`.
pub type Maker = fn(&Brief) -> Result<Design, Mistake>;

/// The modules of the original that are programs here, too.
const PROGRAMS: [(&str, Maker); 8] = [
    ("shuttlepb", |_| Ok(shuttle_pb())),
    ("deltaglider", |brief| {
        let has_ramjets = brief.config.flag("Scramjet")?;
        Ok(glider::design(has_ramjets, brief.model))
    }),
    ("shuttlea", |_| Ok(shuttle_a::shuttle_a())),
    ("shuttlea_pl", |_| Ok(shuttle_a::container())),
    ("atlantis", |_| Ok(atlantis::orbiter())),
    ("atlantis_tank", |_| Ok(atlantis::tank())),
    ("atlantis_srb", |_| Ok(atlantis::booster())),
    ("mmu", |_| Ok(mmu::mmu())),
];

/// The modules of the original that are ship files here.
const FILES: [(&str, &str); 3] = [
    ("dragonfly", include_str!("../ships/dragonfly.toml")),
    ("hst", include_str!("../ships/hst.toml")),
    ("sphere", include_str!("../ships/sphere.toml")),
];

/// Everything that has a name and describes a ship. An installation can have more of them
/// than this port.
#[derive(Clone, Debug, Default)]
pub struct Modules {
    programs: Vec<(String, Option<Maker>)>,
    /// The names of those that are no class by themselves.
    helpers: Vec<String>,
}

impl Modules {
    /// Adds a program. It takes the place of one with the same name. If it does not say
    /// what the ship is made of, a ship file does.
    pub fn add(&mut self, name: &str, maker: Option<Maker>) {
        self.programs
            .retain(|(other, _)| !other.eq_ignore_ascii_case(name));
        self.programs.push((name.to_owned(), maker));
    }

    /// Adds a program that only helps the files that name it: without one it is no ship.
    pub fn add_helper(&mut self, name: &str, maker: Option<Maker>) {
        self.add(name, maker);
        self.helpers.push(name.to_owned());
    }

    /// The program with this name. Upper and lower case do not matter.
    pub fn program(&self, name: &str) -> Option<Maker> {
        let added = self.programs.iter();
        let added = added.filter_map(|(name, maker)| Some((name.as_str(), (*maker)?)));
        let mut all = added.chain(PROGRAMS);
        let found = all.find(|(other, _)| other.eq_ignore_ascii_case(name));
        found.map(|(_, maker)| maker)
    }

    /// The ship file that takes the place of a program of the original.
    pub fn file(&self, name: &str) -> Option<Blueprint> {
        let is_it = |(own, _): &&(&str, &str)| own.eq_ignore_ascii_case(name);
        let (_, text) = FILES.iter().find(is_it)?;
        text.parse().ok()
    }

    /// Whether this installation has an additional program with this name.
    pub fn has(&self, name: &str) -> bool {
        let mut programs = self.programs.iter();
        programs.any(|(own, _)| own.eq_ignore_ascii_case(name))
    }

    /// The names of the additional programs that make ships without a file.
    pub fn added(&self) -> impl Iterator<Item = &str> {
        let whole = self.programs.iter().filter(|(_, maker)| maker.is_some());
        let names = whole.map(|(name, _)| name.as_str());
        names.filter(|&name| !self.helpers.iter().any(|helper| helper == name))
    }
}
// ANCHOR_END: modules

// ANCHOR: strangers
/// The meshes of ships whose modules come as plugins. In a program without these plugins
/// they cannot do what they should, but they can be seen.
pub fn stranger(module: &str) -> Design {
    let mesh = match module.to_ascii_lowercase().as_str() {
        "quadcopter" => "Quadcopter/quadcopter",
        "solarsail" => "SolarSail",
        _ => return Design::default(),
    };
    Design {
        meshes: vec![(mesh.to_owned(), DVec3::ZERO)],
        ..Design::default()
    }
}
// ANCHOR_END: strangers

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::Word;

    /// All ships with engines and a pilot.
    fn fleet() -> [Design; 6] {
        [
            shuttle_pb(),
            delta_glider(false),
            delta_glider(true),
            shuttle_a::shuttle_a(),
            atlantis::orbiter(),
            mmu::mmu(),
        ]
    }

    /// Force and torque of a group with full thrust, if the ship has this group.
    fn push(design: &Design, group: Group) -> Option<(DVec3, DVec3)> {
        let (_, members) = design.groups.iter().find(|(other, _)| *other == group)?;
        let engines = members
            .iter()
            .map(|&member| design.thrusters[member].engine);
        Some(
            engines.fold((DVec3::ZERO, DVec3::ZERO), |(force, torque), engine| {
                let push = engine.force(1.0, 0.0);
                (force + push, torque + engine.torque(push))
            }),
        )
    }

    /// The flames of a group turn or move a ship as its engines do.
    #[test]
    fn flames_belong_to_their_engines() {
        for ship in fleet() {
            for (group, members) in &ship.groups {
                let engines =
                    members.iter().map(|&member| ship.thrusters[member].engine);
                let force: DVec3 = engines
                    .clone()
                    .map(|engine| engine.direction * engine.thrust)
                    .sum();
                let torque: DVec3 = engines
                    .map(|engine| engine.torque(engine.direction * engine.thrust))
                    .sum();
                let flames = ship.flames.iter();
                for flame in flames.filter(|flame| members.contains(&flame.thruster)) {
                    let turns = (-flame.direction).cross(flame.place).dot(torque);
                    let moves = -flame.direction.dot(force);
                    assert!(
                        if group.turns() {
                            turns > 0.0
                        } else {
                            moves > 0.0
                        },
                        "{group}: {flame:?}"
                    );
                }
            }
            let all = ship.thrusters.len();
            assert!(ship.jets.iter().all(|jet| jet.thruster < all));
            assert!(ship.flames.iter().all(|flame| flame.thruster < all));
        }
    }

    // ANCHOR: test_files
    #[test]
    fn the_ship_files_of_this_port_have_no_mistakes() {
        for (name, text) in FILES {
            let ship = text.parse::<Blueprint>();
            ship.unwrap_or_else(|flaw| panic!("{name}: {flaw}"));
        }
        let modules = Modules::default();
        let hubble = modules.file("HST").expect("a ship").design;
        let titles = hubble.switches.iter().map(|switch| switch.name());
        assert!(titles.eq(["antennas", "lid of the telescope", "solar arrays"]));
        // The arrays are open in the mesh, and at the beginning.
        let arrays = &hubble.animations.list[2];
        assert_eq!((arrays.drawn, arrays.start), (1.0, 1.0));
        assert_eq!(arrays.word.as_ref().map(Word::key), Some("FOLD"));

        let tug = modules.file("Dragonfly").expect("a ship");
        assert!(tug.missing.is_some());
        let tug = tug.design;
        assert_eq!((tug.thrusters.len(), tug.groups.len()), (14, 12));
        for (group, members) in &tug.groups {
            // The thrusters that turn it sit at one end, and so they also push it.
            let turned: DVec3 = members
                .iter()
                .map(|&member| tug.thrusters[member].engine)
                .map(|engine| engine.torque(engine.force(1.0, 0.0)))
                .sum();
            let wanted = match group {
                Group::PitchUp => DVec3::X,
                Group::PitchDown => -DVec3::X,
                Group::YawLeft => DVec3::Y,
                Group::YawRight => -DVec3::Y,
                Group::BankLeft => -DVec3::Z,
                Group::BankRight => DVec3::Z,
                _ => DVec3::ZERO,
            };
            assert_eq!(turned.normalize_or_zero(), wanted, "{group}");
        }
    }
    // ANCHOR_END: test_files

    #[test]
    fn a_new_program_takes_the_place_of_an_old_one() {
        let mut modules = Modules::default();
        assert!(modules.program("Sailboat").is_none());
        let old = modules.program("ShuttlePB").expect("a program");
        let make: Maker = |_| Ok(mmu::mmu());
        modules.add("SHUTTLEPB", Some(make));
        modules.add("Sailboat", Some(make));
        modules.add("Radio", None);
        let brief = Brief {
            config: &Config::default(),
            model: FlightModel::default(),
            orbiter: &Installation::new("nowhere"),
        };
        let ship = |maker: Maker| maker(&brief).expect("a ship");
        assert_eq!(ship(old), shuttle_pb());
        let new = modules.program("ShuttlePB").expect("a program");
        assert_eq!(ship(new), mmu::mmu());
        assert!(modules.program("Radio").is_none() && modules.has("radio"));
        assert!(modules.added().eq(["SHUTTLEPB", "Sailboat"]));
    }

    // ANCHOR: test_groups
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
    // ANCHOR_END: test_groups

    /// The files of the original name engines and tanks by numbers.
    #[test]
    fn the_ramjets_of_the_glider_come_first() {
        let ship = delta_glider(true);
        let members = |group: Group| {
            let found = ship.groups.iter().find(|(other, _)| *other == group);
            found.expect("a group").1.clone()
        };
        assert_eq!(members(Group::Ramjet), [0, 1]);
        assert_eq!(members(Group::Main), [2, 3]);
        assert_eq!(members(Group::Hover), [6, 7, 8]);
        let doors = ship.doors.iter().map(|(thruster, _)| *thruster);
        assert_eq!(doors.collect::<Vec<_>>(), members(Group::Retro));
        let tanks = ship.tanks.iter().map(|tank| tank.capacity);
        assert_eq!(tanks.collect::<Vec<_>>(), [2500.0, 10_400.0, 600.0]);
        for (group, tank) in [
            (Group::Ramjet, 0),
            (Group::Main, 1),
            (Group::Retro, 1),
            (Group::BankLeft, 2),
        ] {
            let tanks = members(group).into_iter();
            let mut tanks = tanks.map(|member| ship.thrusters[member].tank);
            assert!(tanks.all(|other| other == Some(tank)), "{group}");
        }
        // The light behind the ship is that of the main engines.
        let mut engines = ship.lights.iter().filter_map(|light| match light.source {
            crate::lamps::Source::Engine(number) => Some(number),
            crate::lamps::Source::Lamp(_) => None,
        });
        assert!(engines.all(|engine| members(Group::Main).contains(&engine)));
    }

    #[test]
    fn the_retro_engines_push_through_the_center() {
        // They are below the center of mass, and therefore a little tilted.
        let glider = delta_glider(false);
        let (force, torque) = push(&glider, Group::Retro).expect("retro engines");
        assert!(force.z < -6.7e4 && force.y > 0.0);
        assert!(torque.length() < 1.0, "{torque}");
    }
}
