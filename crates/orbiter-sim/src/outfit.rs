//! What a scenario says about a ship besides its place: how it is turned, its fuel, its
//! radios, what it hangs on. This is the way in and the way out for all of it.
//!
//! Port of: Src/Orbiter/Vessel.cpp
//! Not ported: the lines that a module reads itself (they are kept as text)

use bevy::prelude::*;
use orbiter_core::config::Mistake;
use orbiter_core::files::{FileError, Installation, TextFile};
use orbiter_core::hull::Hull;
use orbiter_core::rigid::Turning;
use orbiter_core::scenario::{self, Notes};
use orbiter_core::vessel::Design;

use crate::air::Rudders;
use crate::animations::{AnimationStates, Shape};
use crate::attachments::AttachedTo;
use crate::autopilots::Autopilot;
use crate::collisions::Shell;
use crate::composites::{lead_of, settle};
use crate::docking::Connection;
use crate::engines::Supplies;
use crate::feet::stand_up;
use crate::ground::Landed;
use crate::pilot::SmallThrusters;
use crate::radio::Radios;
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
    states: AnimationStates,
    radios: Radios,
    /// To whom the ship is docked.
    connections: Vec<Connection>,
    /// Which ship carries it.
    carrier: Option<Connection>,
    /// Whether the scenario says where the ship itself is.
    has_place: bool,
}

impl Outfit {
    /// Reads what the file says about a ship, and the file of its class.
    pub(crate) fn read(
        orbiter: &Installation,
        file: &TextFile,
        ship: &scenario::Ship,
    ) -> Result<Self, FileError> {
        let design = Design::read(orbiter, &ship.class)?;
        let read = |notes| -> Result<Self, Mistake> {
            Ok(Self {
                pointing: Pointing::read(notes)?,
                supplies: Supplies::read(notes)?,
                mode: SmallThrusters::read(notes)?,
                rudders: Rudders::read(notes)?,
                autopilot: Autopilot::read(notes)?,
                states: AnimationStates::read(&design.animations, notes)?,
                radios: Radios::read(notes)?,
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
        self.supplies.deliver(world, ship);
        world.entity_mut(ship).insert((self.states, self.shell));
        if self.pointing.attitude.is_none() {
            // Nobody has seen yet how it stands, if it does.
            stand_up(world, ship);
        }
        if let Some(mut mode) = world.get_mut::<SmallThrusters>(ship) {
            *mode = self.mode;
        }
        if let Some(mut rudders) = world.get_mut::<Rudders>(ship) {
            *rudders = self.rudders;
        }
        if let Some(mut autopilot) = world.get_mut::<Autopilot>(ship) {
            *autopilot = self.autopilot;
        }
        self.radios.tune(world, ship);
        Bonds {
            ship,
            lines,
            connections: self.connections,
            carrier: self.carrier,
            has_place: self.has_place,
        }
    }
}

// ANCHOR: notes
/// Something that writes lines about a ship as it is now, in place of the old ones.
type Writer = fn(&World, Entity, &mut Notes);

/// One writer for every part of the outfit.
const WRITERS: [Writer; 9] = [
    write_pointing,
    Supplies::write,
    write_mode,
    write_rudders,
    write_programs,
    Radios::write,
    Connection::write,
    AttachedTo::write,
    write_animations,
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
    for (load, carrier) in carried {
        AttachedTo::restore(world, load, &carrier, find);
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
}
