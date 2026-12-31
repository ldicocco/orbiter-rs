//! Ships that break if their pilots ask too much of them.
//!
//! Port of: Src/Vessel/DeltaGlider/DeltaGlider.cpp, Src/Vessel/DeltaGlider/FailureSubsys.cpp
//!
//! The lamp that warns the pilot is in [`panels`](crate::panels).

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use orbiter_core::aerodynamics::{Airframe, Posture, Stream};
use orbiter_core::damage::{Damage, Strength, chance};
use orbiter_core::dice::Dice;
use orbiter_core::glam::DVec3;

use crate::air::{LookAround, Nearby, Rudders, Wings};
use crate::animations::{AnimationStates, Hidden};
use crate::displays::Cockpit;
use crate::ground::Landed;
use crate::parachutes;
use crate::playback::Playing;
use crate::session::FlightResources;
use crate::vessels::Hull;
use crate::{Clock, SimStep, StepPhase};

// ANCHOR: wear
/// Whether ships can break, and the dice that decide it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Failures {
    /// Off, as in the original, until somebody wants it. C++: `DamageSetting`.
    pub is_on: bool,
    /// Every flight with the same steps has the same accidents.
    pub dice: Dice,
}

/// A ship that can break.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Fragile {
    /// What it bears.
    pub strength: Strength,
    /// What is left of it.
    pub damage: Damage,
    /// Its wings when it was new.
    pub whole: Airframe,
}

/// What pulls at the wings of a ship.
#[derive(QueryData)]
#[query_data(mutable)]
struct Strained {
    fragile: &'static mut Fragile,
    wings: &'static mut Wings,
    nearby: &'static Nearby,
    rudders: &'static Rudders,
    states: &'static AnimationStates,
    hull: &'static Hull,
    hidden: &'static mut Hidden,
}

/// The lift of all wings, in newtons.
fn lift(
    Wings(frame): &Wings,
    stream: Stream,
    rudders: &Rudders,
    states: &AnimationStates,
    hull: &Hull,
) -> f64 {
    let posture = Posture {
        stream,
        spin: DVec3::ZERO,
        controls: rudders.levels(),
        states: &states.states(),
        stopping: DVec3::INFINITY,
        bulk: hull.size * hull.empty_mass,
    };
    frame.load(&posture).lift
}

impl Cockpit<'_> {
    /// How much each square meter of the wings carries, and how much it bears, in pascals.
    pub(crate) fn wing_load(self) -> Option<[f64; 2]> {
        let ship = self.world.entity(self.ship);
        let strength = &ship.get::<Fragile>()?.strength;
        let lift = lift(
            ship.get()?,
            ship.get::<Nearby>()?.0.as_ref()?.stream,
            ship.get()?,
            ship.get()?,
            ship.get()?,
        );
        Some([lift / strength.area, strength.most])
    }
}

/// Lets ships break that bear too much. C++: `DeltaGlider::TestDamage`.
fn wear(
    clock: Res<Clock>,
    mut failures: ResMut<Failures>,
    mut ships: Query<Strained, (Without<Landed>, Without<Playing>)>,
) {
    if !failures.is_on {
        return;
    }
    // A query promises no order, but every ship takes its numbers from the same dice.
    for mut ship in ships.iter_mut().sort::<Entity>() {
        let Some(stream) = ship.nearby.0.as_ref().map(|near| near.stream) else {
            continue;
        };
        let lift = lift(&ship.wings, stream, ship.rudders, ship.states, ship.hull);
        let pressure = stream.dynamic_pressure();
        let danger = ship.fragile.strength.danger(lift, pressure);
        if danger > 0.0 && failures.dice.hits(chance(danger, clock.step())) {
            let mut damage = ship.fragile.damage;
            damage.strike(danger, &mut failures.dice);
            ship.fragile.damage = damage;
            ship.wings.0 = damage.applied_to(&ship.fragile.whole);
            ship.hidden.show(&ship.fragile);
        }
    }
}

impl Hidden {
    /// Hides the ailerons that are gone.
    fn show(&mut self, fragile: &Fragile) {
        let sides = fragile.strength.ailerons.iter();
        for (groups, is_there) in sides.zip(fragile.damage.ailerons) {
            self.set(groups, !is_there);
        }
    }
}

/// Makes a ship as good as new. C++: `DeltaGlider::RepairDamage`.
pub fn repair(world: &mut World, ship: Entity) {
    let Some(mut fragile) = world.get_mut::<Fragile>(ship) else {
        return;
    };
    fragile.damage = Damage::default();
    let new = fragile.clone();
    if let Some(mut hidden) = world.get_mut::<Hidden>(ship) {
        hidden.show(&new);
    }
    world.entity_mut(ship).insert(Wings(new.whole));
}
// ANCHOR_END: wear

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<Failures>().add_systems(
        SimStep,
        wear.in_set(StepPhase::Publish)
            .after(LookAround)
            .before(parachutes::open),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::advance;
    use crate::air::tests::flight;

    // ANCHOR: test_wear
    #[test]
    fn too_much_speed_near_the_ground_breaks_a_ship() {
        let fly = |speed, is_on| {
            let (mut app, ship) = flight(1e3, speed);
            app.world_mut().resource_mut::<Failures>().is_on = is_on;
            for _ in 0..100 {
                advance(app.world_mut(), 0.02);
            }
            (app, ship)
        };
        let damage = |app: &App, ship| {
            let fragile = app.world().get::<Fragile>(ship).expect("wings");
            fragile.damage
        };
        // 1.1 kg/m³ and 1200 m/s are 800 kilopascals.
        for (speed, is_on, breaks) in [
            (200.0, true, false),
            (1200.0, false, false),
            (1200.0, true, true),
        ] {
            let (app, ship) = fly(speed, is_on);
            assert_eq!(damage(&app, ship) != Damage::default(), breaks, "{speed}");
        }
        let (mut app, ship) = fly(1200.0, true);
        let (other, twin) = fly(1200.0, true);
        assert_eq!(damage(&app, ship), damage(&other, twin));

        let area = |app: &App| {
            let Wings(frame) = app.world().get(ship).expect("wings");
            frame.airfoils[0].area
        };
        repair(app.world_mut(), ship);
        assert_eq!(area(&app), 90.0);
        assert_eq!(damage(&app, ship), Damage::default());
    }
    // ANCHOR_END: test_wear
}
