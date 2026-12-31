//! Engines that burn: thrust, torque, and tanks that become empty.
//!
//! Port of: Src/Orbiter/Vessel.cpp, Src/Orbiter/Vesselstatus.cpp

use std::mem;

use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use orbiter_core::config::{Item, Mistake};
use orbiter_core::scenario::Notes;
use orbiter_core::vessel::Group;

use crate::air::Nearby;
use crate::cabin::Crew;
use crate::cargo::Cargo;
use crate::celestials::Mass;
use crate::pilot::Lever;
use crate::playback::is_playing;
use crate::session::FlightResources;
use crate::turning::Push;
use crate::vessels::{FedBy, Hull, Parts, Tank, Throttle, Thruster, ThrusterGroup};
use crate::{Clock, SimStep, StepPhase};

/// Whether engines need propellant.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnlimitedFuel(pub bool);

/// Moments within [`StepPhase::Forces`].
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Thrust {
    /// Pilots and autopilots say what the engines shall do.
    Command,
    /// The engines do it.
    Burn,
}

// ANCHOR: burn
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
        // ANCHOR: pressure
        let pressure = nearby.map_or(0.0, Nearby::pressure);
        // ANCHOR_END: pressure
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
// ANCHOR_END: burn

/// Weighs all ships at once, for somebody who has changed a tank or a hull.
pub fn weigh_all(world: &mut World) {
    world.run_system_cached(weigh).ok();
}

// ANCHOR: helm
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
// ANCHOR_END: helm

// ANCHOR: levers
impl Helm<'_, '_> {
    /// The mean value of something in the throttles of a group.
    fn mean(&self, ship: Entity, group: Group, value: fn(&Throttle) -> f64) -> f64 {
        let parts = self.ships.get(ship).into_iter().flat_map(Parts::iter);
        let mut groups = parts.filter_map(|part| self.groups.get(part).ok());
        let Some(members) = groups.find(|other| other.kind == group) else {
            return 0.0;
        };
        let throttles = members.thrusters.iter().map(|&one| self.throttles.get(one));
        let values: Vec<_> = throttles.flatten().map(value).collect();
        values.iter().sum::<f64>() / values.len().max(1) as f64
    }

    /// Where the lever of a group is, from 0 to 1.
    pub fn lever(&self, ship: Entity, group: Group) -> f64 {
        self.mean(ship, group, |throttle| throttle.lever)
    }

    /// Moves the lever of a group.
    pub fn shift(&mut self, ship: Entity, group: Group, way: f64) {
        let lever = self.lever(ship, group);
        self.set(ship, group, lever + way);
    }

    /// Moves the lever that the main and the retro engines share. It stops in the middle.
    /// It begins at what the engines do now, even if a key does it and not the lever.
    /// C++: `Vessel::IncMainRetroLevel`.
    pub fn shift_main(&mut self, ship: Entity, way: f64) {
        let [ahead, behind] = if way > 0.0 {
            [Group::Main, Group::Retro]
        } else {
            [Group::Retro, Group::Main]
        };
        let thrust = |helm: &Self, group| {
            helm.mean(ship, group, |throttle| throttle.lever.max(throttle.level))
        };
        let open = thrust(self, behind);
        if open > 0.0 {
            self.set(ship, behind, open - way.abs());
            self.set(ship, ahead, 0.0);
        } else {
            self.set(ship, ahead, thrust(self, ahead) + way.abs());
        }
    }
}
// ANCHOR_END: levers

/// The throttles of a group.
fn group_of(world: &World, ship: Entity, kind: Group) -> Vec<Entity> {
    let groups = parts_with::<ThrusterGroup>(world, ship).into_iter();
    let mut groups = groups.filter_map(|part| world.get::<ThrusterGroup>(part));
    let group = groups.find(|group| group.kind == kind);
    group.map_or_else(Vec::new, |group| group.thrusters.clone())
}

/// Where the lever of a group is, from 0 to 1, for somebody who has the whole world.
pub(crate) fn lever(world: &World, ship: Entity, group: Group) -> f64 {
    let engines = group_of(world, ship, group);
    let levers = engines.iter().filter_map(|&one| world.get::<Throttle>(one));
    levers.map(|one| one.lever).sum::<f64>() / engines.len().max(1) as f64
}

/// Lets a group work during the next step, for somebody who has the whole world.
pub(crate) fn hold(world: &mut World, ship: Entity, group: Group, level: f64) {
    for engine in group_of(world, ship, group) {
        if let Some(mut throttle) = world.get_mut::<Throttle>(engine) {
            throttle.held += level;
        }
    }
}

/// Puts a lever to a value: that of one engine, or those of all. The lever of the main
/// engines also has values below zero, for the retro engines. C++: `SetMainRetroLevel`.
pub fn put_lever(
    world: &mut World,
    ship: Entity,
    lever: Lever,
    engine: Option<usize>,
    value: f64,
) {
    if is_playing(world, ship) {
        return;
    }
    let levels = match lever {
        Lever::Main => vec![(Group::Main, value), (Group::Retro, -value)],
        Lever::Hover => vec![(Group::Hover, value)],
        Lever::Ramjet => vec![(Group::Ramjet, value)],
        Lever::Pods => vec![(Group::Pods, value)],
        Lever::Trim | Lever::Tilt(_) | Lever::Joint(_) => return,
    };
    for (kind, level) in levels {
        for (number, thruster) in group_of(world, ship, kind).into_iter().enumerate() {
            if engine.is_none_or(|engine| engine == number)
                && let Some(mut throttle) = world.get_mut::<Throttle>(thruster)
            {
                throttle.put(level);
            }
        }
    }
}

// ANCHOR: supplies
/// What the notes of a ship say about its tanks and engines.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Supplies {
    fuel: Fuel,
    /// The levers of single engines, by their number.
    levers: Vec<(usize, f64)>,
    /// The levers of groups, as very old scenarios have them.
    groups: Vec<(Group, f64)>,
}

/// How full the tanks are, from 0 to 1.
#[derive(Clone, Debug, Default, PartialEq)]
enum Fuel {
    /// The notes say nothing.
    #[default]
    Full,
    /// All tanks have the same level.
    Equal(f64),
    /// The levels of some tanks, by their number. The others are empty.
    Each(Vec<(usize, f64)>),
}

/// Pairs such as `0:1.000 1:0.993`.
pub(crate) fn levels(item: Item) -> Result<Vec<(usize, f64)>, Mistake> {
    let pair = |word: &str| {
        let (number, level) = word.split_once(':')?;
        Some((number.parse().ok()?, level.parse().ok()?))
    };
    Ok(item.value.split_whitespace().filter_map(pair).collect())
}

impl Supplies {
    /// Reads the notes. C++: `Vessel::ParseScenarioLineEx`.
    pub fn read(notes: &Notes) -> Result<Self, Mistake> {
        let fuel = match notes.read("PRPLEVEL", levels)? {
            Some(levels) => Fuel::Each(levels),
            None => {
                let level = notes.read("FUEL", |item| item.number())?;
                level.map_or(Fuel::Full, Fuel::Equal)
            }
        };
        let lever = |key| notes.read(key, |item| item.number());
        let main = lever("ENGINE_MAIN")?.unwrap_or(0.0);
        let hover = lever("ENGINE_HOVR")?.unwrap_or(0.0);
        let groups = [
            (Group::Main, main),
            // The old main lever could be pulled back.
            (Group::Retro, -main),
            (Group::Hover, hover),
        ];
        Ok(Self {
            fuel,
            levers: notes.read("THLEVEL", levels)?.unwrap_or_default(),
            groups: groups
                .into_iter()
                .filter(|(_, lever)| *lever > 0.0)
                .collect(),
        })
    }

    /// Fills the tanks of a ship that has its parts, and moves its levers.
    pub fn deliver(&self, world: &mut World, ship: Entity) {
        for (number, tank) in parts_with::<Tank>(world, ship).into_iter().enumerate() {
            let level = match &self.fuel {
                Fuel::Full => 1.0,
                Fuel::Equal(level) => *level,
                Fuel::Each(levels) => find(levels, number),
            };
            if let Some(mut tank) = world.get_mut::<Tank>(tank) {
                tank.contents = tank.capacity * level.clamp(0.0, 1.0);
            }
        }
        let engines = parts_with::<Throttle>(world, ship);
        for (number, &engine) in engines.iter().enumerate() {
            let lever = find(&self.levers, number);
            if let Some(mut throttle) = world.get_mut::<Throttle>(engine) {
                throttle.begin(lever);
            }
        }
        for part in parts_with::<ThrusterGroup>(world, ship) {
            let group = world.get::<ThrusterGroup>(part).cloned();
            let Some(ThrusterGroup { kind, thrusters }) = group else {
                continue;
            };
            let level = self.groups.iter().find(|(group, _)| *group == kind);
            let Some(&(_, level)) = level else { continue };
            for thruster in thrusters {
                if let Some(mut throttle) = world.get_mut::<Throttle>(thruster) {
                    throttle.begin(level);
                }
            }
        }
        weigh_all(world);
    }

    /// Writes into the notes what has changed. A ship whose class is not known has no
    /// tanks here, and its notes stay as they are. C++: `Vessel::WriteDefault`.
    pub fn write(world: &World, ship: Entity, notes: &mut Notes) {
        let list = |levels: Vec<f64>| {
            let pairs = levels
                .iter()
                .enumerate()
                .filter(|(_, level)| **level != 0.0);
            let words: Vec<_> = pairs
                .map(|(number, level)| format!("{number}:{level:.6}"))
                .collect();
            words.join(" ")
        };
        let tanks = parts_with::<Tank>(world, ship);
        if !tanks.is_empty() {
            let levels = tanks
                .iter()
                .filter_map(|&tank| world.get::<Tank>(tank))
                .map(|tank| {
                    if tank.capacity > 0.0 {
                        tank.contents / tank.capacity
                    } else {
                        0.0
                    }
                });
            let text = list(levels.collect());
            notes.remove("FUEL");
            // DIVERGES: the original writes nothing about a ship whose tanks are all
            // empty, and reads that as full tanks.
            let empty = if text.is_empty() { "0:0.000000" } else { &text };
            notes.set("PRPLEVEL", empty);
        }
        let engines = parts_with::<Throttle>(world, ship);
        if !engines.is_empty() {
            let levers = engines
                .iter()
                .filter_map(|&engine| world.get::<Throttle>(engine))
                .map(|throttle| throttle.lever);
            let text = list(levers.collect());
            for old in ["ENGINE_MAIN", "ENGINE_HOVR", "THLEVEL"] {
                notes.remove(old);
            }
            if !text.is_empty() {
                notes.set("THLEVEL", text);
            }
        }
    }
}
// ANCHOR_END: supplies

fn find(levels: &[(usize, f64)], number: usize) -> f64 {
    let found = levels.iter().find(|(other, _)| *other == number);
    found.map_or(0.0, |(_, level)| *level)
}

/// The parts of a ship that have a component, in their order.
pub fn parts_with<C: Component>(world: &World, ship: Entity) -> Vec<Entity> {
    let parts = world.get::<Parts>(ship).into_iter().flat_map(Parts::iter);
    parts
        .filter(|&part| world.get::<C>(part).is_some())
        .collect()
}

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<UnlimitedFuel>()
        .configure_sets(
            SimStep,
            (Thrust::Command, Thrust::Burn)
                .chain()
                .in_set(StepPhase::Forces),
        )
        .add_systems(
            SimStep,
            (burn.in_set(Thrust::Burn), weigh.in_set(StepPhase::Publish)),
        );
}

#[cfg(test)]
mod tests {
    use orbiter_core::config::Config;
    use orbiter_core::glam::DVec3;
    use orbiter_core::scenario::Scenario;
    use orbiter_core::ships::{delta_glider, shuttle_pb};
    use orbiter_golden::assert_close;

    use super::*;
    use crate::advance;
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, seen, world};
    use crate::turning::Attitude;
    use crate::vessels::equip;

    /// A ShuttlePB and a stone beside it, so far away from the planet that it pulls
    /// both in the same way.
    fn flight() -> (App, [Entity; 2]) {
        let (mut app, [_, planet, _]) = world();
        let start = circle(MU, 1e9);
        let ships = ["PB-01", "Stone"].map(|name| {
            launch(app.world_mut(), name, planet, start).expect("a planet")
        });
        equip(app.world_mut(), ships[0], &shuttle_pb());
        (app, ships)
    }

    fn contents(app: &App, ship: Entity) -> Vec<f64> {
        let tanks = parts_with::<Tank>(app.world(), ship);
        let tanks = tanks
            .iter()
            .filter_map(|&tank| app.world().get::<Tank>(tank));
        tanks.map(|tank| tank.contents).collect()
    }

    fn set(app: &mut App, ship: Entity, group: Group, level: f64) {
        let mut state = bevy::ecs::system::SystemState::<Helm>::new(app.world_mut());
        let mut helm = state.get_mut(app.world_mut()).expect("a valid world");
        helm.set(ship, group, level);
    }

    // ANCHOR: test_burn
    #[test]
    fn a_burn_follows_the_rocket_equation() {
        let (mut app, [ship, stone]) = flight();
        set(&mut app, ship, Group::Main, 1.0);
        // 30 kN with an exhaust of 50 km/s: 0.6 kg per second.
        for _ in 0..1000 {
            advance(app.world_mut(), 0.1);
        }
        assert_close(contents(&app, ship)[0], 690.0, 1e-12);
        assert_close(
            app.world().get::<Mass>(ship).expect("a mass").0,
            1190.0,
            1e-12,
        );
        let speed = seen(&app, ship, stone).velocity.length();
        let expected = orbiter_core::engine::gain(5e4, 1250.0, 1190.0);
        assert!(
            (speed - expected).abs() < 3.0,
            "{speed} instead of {expected}"
        );
    }
    // ANCHOR_END: test_burn

    #[test]
    fn an_engine_without_propellant_puts_its_lever_back() {
        let (mut app, [ship, _]) = flight();
        let tank = parts_with::<Tank>(app.world(), ship)[0];
        app.world_mut()
            .get_mut::<Tank>(tank)
            .expect("a tank")
            .contents = 0.01;
        set(&mut app, ship, Group::Main, 1.0);
        let levels: Vec<_> = (0..3)
            .map(|_| {
                advance(app.world_mut(), 0.1);
                let engine = parts_with::<Throttle>(app.world(), ship)[14];
                app.world()
                    .get::<Throttle>(engine)
                    .expect("an engine")
                    .level
            })
            .collect();
        // It worked in the step that emptied the tank, but not for the whole step.
        assert_eq!(levels, [1.0, 0.0, 0.0]);
        assert_eq!(contents(&app, ship), [0.0]);
        assert_eq!(app.world().get(ship), Some(&Mass(500.0)));
    }

    #[test]
    fn a_held_key_turns_the_ship_for_one_step() {
        let (mut app, [ship, _]) = flight();
        app.add_systems(
            SimStep,
            (move |mut helm: Helm, mut step: Local<u32>| {
                *step += 1;
                if *step <= 10 {
                    helm.hold(ship, Group::YawLeft, 0.5);
                }
            })
            .in_set(Thrust::Command),
        );
        for _ in 0..30 {
            advance(app.world_mut(), 0.1);
        }
        // Two thrusters of 200 N, 3 m from the center, half open for a second.
        let spin = app
            .world()
            .get::<Attitude>(ship)
            .expect("an attitude")
            .0
            .spin;
        let expected = DVec3::Y * (600.0 / 1250.0 / 2.31);
        assert!(
            spin.distance(expected) < 1e-5,
            "{spin} instead of {expected}"
        );
    }

    #[test]
    fn notes_fill_the_tanks() {
        let supplies = |lines: &str| {
            let text =
                format!("BEGIN_SHIPS\nGL:DeltaGlider\n{lines}\nEND\nEND_SHIPS\n");
            let scenario = Scenario::from_config(&Config::parse(&text)).expect("ships");
            let (mut app, [_, planet, _]) = world();
            let ship = launch(app.world_mut(), "GL", planet, circle(MU, 7e6));
            let ship = ship.expect("a planet");
            equip(app.world_mut(), ship, &delta_glider(false));
            let mut notes = scenario.ships[0].notes.clone();
            let supplies = Supplies::read(&notes).expect("numbers");
            supplies.deliver(app.world_mut(), ship);
            Supplies::write(app.world(), ship, &mut notes);
            let note = |key| notes.get(key).unwrap_or("-").to_owned();
            (contents(&app, ship), note("PRPLEVEL"), note("THLEVEL"))
        };
        let (full, half) = (vec![12_900.0, 600.0], vec![6450.0, 300.0]);
        let text = "0:1.000000 1:1.000000".to_owned();
        assert_eq!(supplies(""), (full, text, "-".to_owned()));
        let text = "0:0.500000 1:0.500000".to_owned();
        let main = "0:0.500000 1:0.500000".to_owned();
        assert_eq!(supplies("FUEL 0.5\nENGINE_MAIN 0.5"), (half, text, main));
        let (one, text) = (vec![0.0, 150.0], "1:0.250000".to_owned());
        let hover = "4:0.750000".to_owned();
        assert_eq!(
            supplies("PRPLEVEL 1:0.25\nTHLEVEL 4:0.75"),
            (one, text, hover)
        );
    }
}
