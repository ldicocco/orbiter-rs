//! The people in a ship, and the air that they breathe.
//!
//! Port of: Src/Vessel/DeltaGlider/PressureSubsys.cpp, Src/Vessel/DeltaGlider/DeltaGlider.cpp

use bevy::prelude::*;
use orbiter_core::cabin::{Cabin, CabinDesign, Weather};
use orbiter_core::config::Mistake;
use orbiter_core::scenario::Notes;
use orbiter_core::vessel::{Device, Seat};

use crate::air::{LookAround, Nearby};
use crate::animations::{AnimationStates, Hidden, Switches};
use crate::docking::DockedTo;
use crate::vessels::Parts;
use crate::{Clock, SimStep, StepPhase};

// ANCHOR: life
/// The rooms of a ship and the air in them.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct LifeSupport {
    /// The rooms and the ways between them.
    pub design: CabinDesign,
    /// The pressures, and the valves.
    pub cabin: Cabin,
}

/// Lets the air flow through doors and valves.
fn breathe(
    clock: Res<Clock>,
    mut ships: Query<(
        &mut LifeSupport,
        &Switches,
        &AnimationStates,
        Option<&Nearby>,
        &Parts,
    )>,
    docked: Query<(), With<DockedTo>>,
) {
    for (mut life, switches, states, nearby, parts) in &mut ships {
        let opened = |device| switches.state(device, states).unwrap_or(0.0);
        let around = nearby.and_then(|nearby| nearby.0.as_ref());
        let outside = around.map_or(0.0, |around| around.pressure());
        let wind = around.map_or(0.0, |around| around.stream.dynamic_pressure());
        let weather = Weather {
            outside,
            // The nose cone keeps the wind away from the lock.
            ahead: outside + wind * opened(Device::NoseCone),
            is_docked: parts.iter().any(|part| docked.contains(part)),
        };
        let LifeSupport { design, cabin } = &mut *life;
        cabin.breathe(design, weather, opened, clock.step());
    }
}
// ANCHOR_END: life

// ANCHOR: crew
/// The passengers.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Crew {
    /// The seats.
    pub seats: Vec<Seat>,
    /// Whether somebody sits in each of them.
    pub taken: Vec<bool>,
}

impl Crew {
    /// Empty seats.
    pub fn new(seats: &[Seat]) -> Self {
        Self {
            seats: seats.to_vec(),
            taken: vec![false; seats.len()],
        }
    }

    /// What they weigh, in kilograms.
    pub fn mass(&self) -> f64 {
        let seats = self.seats.iter().zip(&self.taken);
        seats
            .filter_map(|(seat, taken)| taken.then_some(seat.mass))
            .sum()
    }

    /// Reads who is on board, such as `PSNGR 1 2 4`.
    pub(crate) fn read(notes: &Notes) -> Result<Vec<usize>, Mistake> {
        let seats = notes.read("PSNGR", |line| {
            let numbers = line.all_numbers();
            Ok(numbers.map(|number| number as usize).collect())
        });
        Ok(seats?.unwrap_or_default())
    }

    /// Lets people take these seats, counted from 1.
    pub(crate) fn board(&mut self, numbers: &[usize]) {
        for (number, taken) in (1..).zip(&mut self.taken) {
            *taken = numbers.contains(&number);
        }
    }

    /// Writes who is on board. C++: `DeltaGlider::clbkSaveState`.
    pub(crate) fn write(&self, notes: &mut Notes) {
        let seats = (1..).zip(&self.taken);
        let taken: Vec<_> = seats
            .filter(|(_, taken)| **taken)
            .map(|(number, _): (usize, _)| number.to_string())
            .collect();
        if taken.is_empty() {
            notes.remove("PSNGR");
        } else {
            notes.set("PSNGR", taken.join(" "));
        }
    }
}

/// Shows only the passengers who are there. C++: `DeltaGlider::SetPassengerVisuals`.
fn show(mut ships: Query<(&Crew, &mut Hidden), Changed<Crew>>) {
    for (crew, mut hidden) in &mut ships {
        for (seat, &taken) in crew.seats.iter().zip(&crew.taken) {
            hidden.set(&seat.groups, !taken);
        }
    }
}
// ANCHOR_END: crew

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        SimStep,
        (
            breathe
                .in_set(StepPhase::Publish)
                .after(LookAround)
                .after(crate::animations::run),
            show.in_set(StepPhase::Publish).before(LookAround),
        ),
    )
    .add_systems(Update, show);
}

#[cfg(test)]
mod tests {
    use orbiter_core::glam::DVec3;
    use orbiter_core::ships::{delta_glider, shuttle_pb};

    use super::*;
    use crate::animations::{Turn, operate};
    use crate::celestials::Mass;
    use crate::docking::tests::{before, glider};
    use crate::vessels::equip;
    use crate::{SimulationPlugin, advance};

    fn pressures(app: &App, ship: Entity) -> Vec<f64> {
        let life = app.world().get::<LifeSupport>(ship).expect("a cabin");
        life.cabin.pressures.clone()
    }

    // ANCHOR: test_cabin
    #[test]
    fn a_hatch_in_space_empties_the_cabin() {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 60_000.0 });
        let world = app.world_mut();
        let ship = world.spawn_empty().id();
        equip(world, ship, &delta_glider(false));
        operate(world, ship, Device::OuterLock, Turn::Open);
        for _ in 0..50 {
            advance(app.world_mut(), 0.1);
        }
        let [cabin, lock] = pressures(&app, ship)[..] else {
            panic!("two rooms");
        };
        assert_eq!(cabin, 100e3);
        assert!(lock < 1.0, "{lock}");
        operate(app.world_mut(), ship, Device::Hatch, Turn::Open);
        for _ in 0..70 {
            advance(app.world_mut(), 0.1);
        }
        assert!(pressures(&app, ship)[0] < 1.0);
    }
    // ANCHOR_END: test_cabin

    #[test]
    fn a_docked_ship_keeps_its_air() {
        let (mut app, _, ship) = glider();
        let [error, velocity] = [DVec3::ZERO; 2];
        before(&mut app, &shuttle_pb(), ship, error, velocity);
        advance(app.world_mut(), 0.1);
        operate(app.world_mut(), ship, Device::OuterLock, Turn::Open);
        for _ in 0..20 {
            advance(app.world_mut(), 0.5);
        }
        assert!((pressures(&app, ship)[1] - 100e3 * 4.0 / 6.0).abs() < 1.0);
    }

    #[test]
    fn passengers_weigh_something() {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 60_000.0 });
        let world = app.world_mut();
        let ship = world.spawn_empty().id();
        equip(world, ship, &delta_glider(false));
        let mass = world.get::<Mass>(ship).expect("a mass").0;
        let mut notes = Notes::default();
        notes.set("PSNGR", "2 4");
        let numbers = Crew::read(&notes).expect("numbers");
        let mut crew = world.get_mut::<Crew>(ship).expect("seats");
        crew.board(&numbers);
        advance(world, 0.1);
        assert_eq!(world.get::<Mass>(ship).expect("a mass").0, mass + 170.0);
        let hidden = world.get::<Hidden>(ship).expect("a shape");
        assert!(hidden.contains([0, 111]) && !hidden.contains([0, 112]));
        let mut again = Notes::default();
        world.get::<Crew>(ship).expect("seats").write(&mut again);
        assert_eq!(again.get("PSNGR"), Some("2 4"));
    }
}
