//! What a scenario says about a ship besides its place: how it is turned, its fuel, its
//! radios, what it hangs on. This is the way in and the way out for all of it.
//!
//! Port of: Src/Orbiter/Vessel.cpp
//!
//! The lines that nobody here knows are kept as text. A module may know them: see
//! [`modules`].

use std::collections::BTreeSet;

use bevy::prelude::*;
use orbiter_core::config::Mistake;
use orbiter_core::files::{FileError, Installation, TextFile};
use orbiter_core::hull::Hull;
use orbiter_core::lamps::Lamp;
use orbiter_core::parachute::Descent;
use orbiter_core::rigid::Turning;
use orbiter_core::scenario::{self, Notes};
use orbiter_core::vessel::{Design, FlightModel, Role};

use crate::Clock;
use crate::air::{Rudders, Wings};
use crate::air_pilot::AirPilot;
use crate::animations::{AnimationStates, Shape};
use crate::ascent::AscentPilot;
use crate::attachments::{AttachedTo, carry};
use crate::autopilots::Autopilot;
use crate::cabin::Crew;
use crate::cargo::{Cargo, Clamps};
use crate::cockpit_light::CockpitLight;
use crate::collisions::Shell;
use crate::composites::{lead_of, settle};
use crate::docking::Connection;
use crate::engines::Supplies;
use crate::feet::stand_up;
use crate::ground::Landed;
use crate::lamps::Lamps;
use crate::modules;
use crate::panels::BallSettings;
use crate::parachutes::Canopies;
use crate::pilot::SmallThrusters;
use crate::pods::swivel;
use crate::radio::Radios;
use crate::stack::{Bay, Booster, Shuttle, arrange};
use crate::turning::{Attitude, Pointing, Standing, point};
use crate::vessels::equip;

/// Everything about a ship besides its place.
pub(crate) struct Outfit {
    design: Design,
    shell: Shell,
    pointing: Pointing,
    supplies: Supplies,
    mode: SmallThrusters,
    rudders: Rudders,
    autopilot: Autopilot,
    air_pilot: AirPilot,
    states: AnimationStates,
    radios: Radios,
    /// The seats that are taken.
    passengers: Vec<usize>,
    lit: BTreeSet<Lamp>,
    light: CockpitLight,
    /// Whether the clamps for cargo may move.
    is_armed: bool,
    descent: Descent,
    ball: BallSettings,
    /// To whom the ship is docked.
    connections: Vec<Connection>,
    /// Which ship carries it.
    carrier: Option<Connection>,
    /// Whether the scenario says where the ship itself is.
    has_place: bool,
    /// What only the ships of a shuttle have.
    shuttle: Option<ShuttleOutfit>,
}

/// What the notes say about a ship of a shuttle.
enum ShuttleOutfit {
    Orbiter(Box<(Shuttle, AscentPilot, Bay)>),
    Booster(Booster),
}

impl ShuttleOutfit {
    fn read(role: Role, notes: &Notes) -> Result<Option<Self>, Mistake> {
        Ok(match role {
            Role::Orbiter => Some(Self::Orbiter(Box::new((
                Shuttle::read(notes)?,
                AscentPilot::read(notes)?,
                Bay::read(notes)?,
            )))),
            Role::Booster => Some(Self::Booster(Booster::read(notes)?)),
            Role::Tank => None,
        })
    }

    fn deliver(self, world: &mut World, ship: Entity) {
        match self {
            Self::Orbiter(orbiter) => {
                let (shuttle, pilot, bay) = *orbiter;
                world.entity_mut(ship).insert((shuttle, pilot));
                bay.deliver(world, ship);
            }
            Self::Booster(booster) => {
                world.entity_mut(ship).insert(booster);
            }
        }
    }
}

impl Outfit {
    /// Reads what the file says about a ship, and the file of its class.
    pub(crate) fn read(
        orbiter: &Installation,
        file: &TextFile,
        ship: &scenario::Ship,
        model: FlightModel,
    ) -> Result<Self, FileError> {
        let design = Design::read_for(orbiter, &ship.class, model)?;
        let read = |notes| -> Result<Self, Mistake> {
            let shuttle = design.role.map(|role| ShuttleOutfit::read(role, notes));
            Ok(Self {
                shuttle: shuttle.transpose()?.flatten(),
                pointing: Pointing::read(notes)?,
                supplies: Supplies::read(notes)?,
                mode: SmallThrusters::read(notes)?,
                rudders: Rudders::read(notes)?,
                autopilot: Autopilot::read(notes)?,
                air_pilot: AirPilot::read(notes)?,
                states: AnimationStates::read(&design.animations, notes)?,
                radios: Radios::read(notes)?,
                passengers: Crew::read(notes)?,
                lit: Lamps::read(notes)?,
                light: CockpitLight::read(notes)?,
                is_armed: Clamps::are_armed(notes),
                descent: Canopies::read(notes)?,
                ball: BallSettings::read(notes)?,
                connections: Connection::read(notes),
                carrier: AttachedTo::read(notes),
                has_place: ship.place.is_complete(),
                shell: Shell::new(Hull::read(orbiter, &design)),
                design,
            })
        };
        read(&ship.notes).map_err(|mistake| file.wrong(mistake))
    }

    /// Gives a ship what it needs. Its bonds to other ships have to wait until all of
    /// them are there.
    pub(crate) fn deliver(
        self,
        world: &mut World,
        ship: Entity,
        lines: Notes,
    ) -> Bonds {
        equip(world, ship, &self.design);
        point(world, ship, self.pointing);
        if let Some(mut crew) = world.get_mut::<Crew>(ship) {
            crew.board(&self.passengers);
        }
        if let Some(mut lamps) = world.get_mut::<Lamps>(ship) {
            lamps.lit = self.lit;
        }
        if let Some(mut light) = world.get_mut::<CockpitLight>(ship) {
            *light = self.light;
        }
        if let Some(mut clamps) = world.get_mut::<Clamps>(ship) {
            clamps.is_armed = self.is_armed;
        }
        if let Some(mut ball) = world.get_mut::<BallSettings>(ship) {
            *ball = self.ball;
        }
        if let Ok((mut canopies, mut wings, mut shape)) = world
            .entity_mut(ship)
            .get_components_mut::<(&mut Canopies, &mut Wings, &mut Shape)>()
        {
            canopies.descent = self.descent;
            canopies.show(&mut wings, &mut shape);
        }
        self.supplies.deliver(world, ship);
        world.entity_mut(ship).insert((self.states, self.shell));
        world.run_system_cached(swivel).ok();
        if self.pointing.attitude.is_none() {
            // Nobody has seen yet how it stands, if it does.
            stand_up(world, ship);
        }
        let is_free = self.pointing.attitude.is_none();
        if let Some(mut mode) = world.get_mut::<SmallThrusters>(ship) {
            *mode = self.mode;
        }
        if let Some(mut rudders) = world.get_mut::<Rudders>(ship) {
            *rudders = self.rudders;
        }
        if let Some(mut autopilot) = world.get_mut::<Autopilot>(ship) {
            *autopilot = self.autopilot;
        }
        if let Some(mut pilot) = world.get_mut::<AirPilot>(ship) {
            *pilot = self.air_pilot;
        }
        self.radios.tune(world, ship);
        if let Some(shuttle) = self.shuttle {
            shuttle.deliver(world, ship);
        }
        if let Some(module) = &self.design.module {
            modules::rig(world, ship, module, &lines);
        }
        Bonds {
            ship,
            lines,
            connections: self.connections,
            carrier: self.carrier,
            has_place: self.has_place,
            is_free,
        }
    }
}

// ANCHOR: notes
/// Something that writes lines about a ship as it is now, in place of the old ones.
type Writer = fn(&World, Entity, &mut Notes);

/// One writer for every part of the outfit.
const WRITERS: [Writer; 19] = [
    write_pointing,
    Supplies::write,
    write_mode,
    write_rudders,
    write_programs,
    AirPilot::write,
    Radios::write,
    Connection::write,
    AttachedTo::write,
    write_animations,
    write_crew,
    write_lamps,
    write_cockpit_light,
    Clamps::write,
    Canopies::write,
    BallSettings::write,
    write_shuttle,
    write_booster,
    modules::write,
];

/// What a scenario says about a ship besides its place.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub(crate) struct ShipNotes {
    lines: Notes,
    /// What each writer makes of these lines at the beginning of the flight.
    start: [Notes; WRITERS.len()],
}

impl ShipNotes {
    /// Remembers the lines of the file, for a ship that is complete.
    pub(crate) fn new(world: &World, ship: Entity, lines: Notes) -> Self {
        let start = WRITERS.map(|write| written(write, world, ship, &lines));
        Self { lines, start }
    }

    /// The lines as they have to be now. If a writer makes the same of the old lines as
    /// at the beginning, its part has not changed, and its lines stay as people have
    /// written them.
    pub(crate) fn now(&self, world: &World, ship: Entity) -> Notes {
        let has_changed = |(write, start): &(&Writer, &Notes)| {
            written(**write, world, ship, &self.lines) != **start
        };
        let changed = WRITERS.iter().zip(&self.start).filter(has_changed);
        changed.fold(self.lines.clone(), |lines, (write, _)| {
            written(*write, world, ship, &lines)
        })
    }

    /// Takes a line away for good.
    pub(crate) fn forget(&mut self, key: &str) {
        self.lines.remove(key);
        // The writers have not changed anything else.
        for lines in &mut self.start {
            lines.remove(key);
        }
    }
}

fn written(write: Writer, world: &World, ship: Entity, lines: &Notes) -> Notes {
    let mut lines = lines.clone();
    write(world, ship, &mut lines);
    lines
}
// ANCHOR_END: notes

fn write_pointing(world: &World, ship: Entity, notes: &mut Notes) {
    let Some(&Attitude(Turning { attitude, spin })) = world.get(ship) else {
        return;
    };
    let pointing = match world.get::<Landed>(ship) {
        Some(landed) => {
            let lean = world.get::<Standing>(ship).map(|lean| lean.0);
            Pointing {
                attitude: Some(lean.unwrap_or_else(|| landed.level())),
                ..default()
            }
        }
        None => Pointing {
            attitude: Some(attitude),
            spin,
        },
    };
    pointing.write(notes);
}

fn write_mode(world: &World, ship: Entity, notes: &mut Notes) {
    if let Some(mode) = world.get::<SmallThrusters>(ship) {
        mode.write(notes);
    }
}

fn write_rudders(world: &World, ship: Entity, notes: &mut Notes) {
    if let Some(rudders) = world.get::<Rudders>(ship) {
        rudders.write(notes);
    }
}

fn write_programs(world: &World, ship: Entity, notes: &mut Notes) {
    if let Some(autopilot) = world.get::<Autopilot>(ship) {
        autopilot.write(notes);
    }
}

fn write_crew(world: &World, ship: Entity, notes: &mut Notes) {
    if let Some(crew) = world.get::<Crew>(ship) {
        crew.write(notes);
    }
}

fn write_lamps(world: &World, ship: Entity, notes: &mut Notes) {
    if let Some(lamps) = world.get::<Lamps>(ship) {
        lamps.write(notes);
    }
}

fn write_cockpit_light(world: &World, ship: Entity, notes: &mut Notes) {
    if let Some(light) = world.get::<CockpitLight>(ship) {
        light.write(notes);
    }
}

fn write_shuttle(world: &World, ship: Entity, notes: &mut Notes) {
    if let (Some(shuttle), Some(pilot)) =
        (world.get::<Shuttle>(ship), world.get::<AscentPilot>(ship))
    {
        shuttle.write(world.resource::<Clock>().now(), notes);
        pilot.write(shuttle.log.liftoff.is_some(), notes);
    }
}

fn write_booster(world: &World, ship: Entity, notes: &mut Notes) {
    if let Some(booster) = world.get::<Booster>(ship) {
        booster.write(world.resource::<Clock>().now(), notes);
    }
}

fn write_animations(world: &World, ship: Entity, notes: &mut Notes) {
    if let (Some(shape), Some(states)) =
        (world.get::<Shape>(ship), world.get::<AnimationStates>(ship))
    {
        states.write(&shape.animations, notes);
    }
}

/// What holds a ship to others.
pub(crate) struct Bonds {
    ship: Entity,
    lines: Notes,
    connections: Vec<Connection>,
    carrier: Option<Connection>,
    has_place: bool,
    /// Whether the scenario does not say how it is turned.
    is_free: bool,
}

/// Docks and attaches all ships of a new world. `find` knows their names. After that they
/// are complete, and their lines are noted.
pub(crate) fn restore_bonds(
    world: &mut World,
    mut bonds: Vec<Bonds>,
    find: &dyn Fn(&str) -> Option<Entity>,
) {
    for bond in &bonds {
        Connection::restore(world, bond.ship, &bond.connections, find);
    }
    let lines: Vec<_> = bonds
        .iter_mut()
        .map(|bond| (bond.ship, std::mem::take(&mut bond.lines)))
        .collect();
    // Loads follow at the end, and in the order of the file.
    let carried: Vec<_> = bonds
        .iter_mut()
        .filter_map(|bond| Some((bond.ship, bond.carrier.take()?)))
        .collect();
    let free = bonds.iter().filter(|bond| bond.is_free);
    let free: Vec<_> = free.map(|bond| bond.ship).collect();
    // Ships that say where they are come first, and take the others with them.
    bonds.sort_by_key(|bond| !bond.has_place);
    for Bonds {
        ship, connections, ..
    } in bonds
    {
        if !connections.is_empty() && lead_of(world, ship) == ship {
            settle(world, ship);
        }
    }
    for &(ship, _) in &lines {
        arrange(world, ship);
    }
    for (load, carrier) in carried {
        AttachedTo::restore(world, load, &carrier, find);
    }
    for ship in free {
        // With its cargo, a ship stands a little lower.
        if world.get::<Cargo>(ship).is_some() && world.get::<Landed>(ship).is_some() {
            stand_up(world, ship);
            carry(world, ship);
        }
    }
    for (ship, lines) in lines {
        let notes = ShipNotes::new(world, ship, lines);
        world.entity_mut(ship).insert(notes);
    }
}

#[cfg(test)]
mod tests {
    use orbiter_core::ships::delta_glider;

    use super::*;
    use crate::engines::parts_with;
    use crate::ships::Ship;
    use crate::vessels::Tank;
    use crate::{SimulationPlugin, State};

    // ANCHOR: test_lines
    #[test]
    fn a_line_changes_only_if_the_ship_does() {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 0.0 });
        let world = app.world_mut();
        let ship = world.spawn((Ship, State::default())).id();
        let design = delta_glider(false);
        equip(world, ship, &design);
        let mut lines = Notes::default();
        // Not as the program would write it, but it means the same.
        for (key, value) in [("FUEL", "1.000"), ("GEAR", "1 1.0"), ("SEAT", "warm")] {
            lines.set(key, value);
        }
        Supplies::read(&lines).unwrap().deliver(world, ship);
        let states = AnimationStates::read(&design.animations, &lines).unwrap();
        world.entity_mut(ship).insert(states);
        let notes = ShipNotes::new(world, ship, lines.clone());
        assert_eq!(notes.now(world, ship), lines);

        let tank = parts_with::<Tank>(world, ship)[0];
        world.get_mut::<Tank>(tank).unwrap().contents /= 2.0;
        let now = notes.now(world, ship);
        assert_eq!(now.get("FUEL"), None);
        assert_eq!(now.get("PRPLEVEL"), Some("0:0.500000 1:1.000000"));
        assert_eq!(now.get("GEAR"), Some("1 1.0"));
        assert_eq!(now.get("SEAT"), Some("warm"));
    }
    // ANCHOR_END: test_lines

    #[test]
    fn who_forgets_a_line_leaves_the_others_alone() {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 0.0 });
        let world = app.world_mut();
        let ship = world.spawn((Ship, State::default())).id();
        equip(world, ship, &delta_glider(false));
        let mut lines = Notes::default();
        lines.set("FUEL", "1.000");
        lines.set("ATTACHED", "0:1,GL-02");
        Supplies::read(&lines).unwrap().deliver(world, ship);
        let mut notes = ShipNotes::new(world, ship, lines.clone());
        notes.forget("ATTACHED");
        lines.remove("ATTACHED");
        assert_eq!(notes.now(world, ship), lines);
    }
}
