//! Ships that point somewhere, turn, and push.
//!
//! Port of: Src/Orbiter/Rigidbody.cpp, Src/Orbiter/Vessel.cpp
//!

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use orbiter_core::attitude::{Leveled, angles};
use orbiter_core::composite::Member;
use orbiter_core::config::Mistake;
use orbiter_core::engine::mean_mass;
use orbiter_core::frames::{Frame, Place, attitude};
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::rigid::{Craft, Load, RigidBody, Turning};
use orbiter_core::scenario::Notes;

use crate::air::{Nearby, Winged};
use crate::attachments::AttachedTo;
use crate::cargo::Stowed;
use crate::celestials::{Mass, Orbits, Rotation};
use crate::composites::{Company, FliesWith};
use crate::feet::{Feet, Shod};
use crate::ground::Landed;
use crate::playback::Playing;
use crate::radiation::Sunshine;
use crate::session::FlightResources;
use crate::ships::{Contact, Integration, Passage, Ship, Traveler, Voyage};
use crate::{Clock, SimStep, StepPhase};

// ANCHOR: attitude
/// How a ship points and turns, as everybody may read it during a step.
/// C++: `StateVectors::Q`, `omega` of `S0`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
#[require(NextAttitude, Rigid, Mass(1000.0), Push, Nearby, Sunshine)]
pub struct Attitude(pub Turning);

/// The same at the end of the step, written by the system that moves the ship.
/// C++: `S1`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct NextAttitude(pub Turning);

/// How hard a ship is to turn.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Rigid(pub RigidBody);

/// What the original assumes for a ship of ten meters that says nothing about itself.
/// C++: `Vessel::DefaultGenericCaps`, `Setup`.
impl Default for Rigid {
    fn default() -> Self {
        Self(RigidBody {
            inertia: DVec3::new(20.0, 20.0, 10.0),
            damping: 0.0,
        })
    }
}

/// The sum of all pushes on a ship during a step, along its own axes. Systems in the
/// phase [`StepPhase::Forces`] add to it, and it is empty at the beginning of each
/// step.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Push {
    /// The force, in newtons. C++: `Flin_add`.
    pub force: DVec3,
    /// The torque, in N·m. C++: `Amom_add`.
    pub torque: DVec3,
    /// How much lighter the ship becomes during the step, in kilograms.
    pub burned: f64,
}

/// Whether planets turn long ships.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tides(pub bool);
// ANCHOR_END: attitude

// ANCHOR: fly
/// A ship that turns on its way.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct Turner {
    pub(crate) traveler: Traveler,
    pub(crate) attitude: &'static Attitude,
    pub(crate) next: &'static mut NextAttitude,
    pub(crate) rigid: &'static Rigid,
    pub(crate) mass: &'static Mass,
    pub(crate) push: &'static Push,
    pub(crate) winged: Winged,
    pub(crate) shod: Shod,
    pub(crate) stowed: Option<&'static Stowed>,
}

/// A ship that flies by itself: it is not docked to another one, no other one carries it,
/// if it carries something, this does not move its center of mass, and it follows no track.
type Alone = (
    With<Ship>,
    Without<Landed>,
    Without<Company>,
    Without<FliesWith>,
    Without<AttachedTo>,
    Without<Stowed>,
    Without<Playing>,
);

/// Moves and turns all these ships to the end of the step.
fn fly(
    integration: Res<Integration>,
    tides: Res<Tides>,
    mut voyage: Voyage,
    mut ships: Query<Turner, Alone>,
    mut commands: Commands,
) {
    for mut ship in &mut ships {
        // Only a ship without feet ends its flight when its center reaches the ground.
        let flight = if ship.shod.feet.is_some() {
            voyage.flight_of(&ship.traveler)
        } else {
            voyage.begin(&mut ship.traveler)
        };
        if let Some(flight) = flight {
            let mass = mean_mass(ship.mass.0, ship.push.burned);
            let field = voyage.field();
            let member = Member {
                frame: Frame::default(),
                mass,
                body: ship.rigid.0,
            };
            let passage = voyage.passage(&flight, ship.push.force.length() / mass);
            let outside = passage
                .map(|passage| passage.outside(&ship.winged, &ship.shod, &member))
                .filter(|outside| !outside.is_empty());
            let craft = Craft {
                body: ship.rigid.0,
                push: ship.push.force / mass,
                torque: ship.push.torque / mass,
                tides: tides.0,
                load: outside.as_ref().map(|outside| outside as &dyn Load),
            };
            let turning = ship.attitude.0;
            let (flight, turning) =
                flight.after_with(turning, &craft, field, integration.0);
            ship.next.0 = turning;
            let flight = flight.from_strongest(field);
            if let Some(contact) = voyage.buried(&flight) {
                let mu = field.bodies[flight.center].mu;
                let stand = passage.zip(ship.shod.feet);
                let (landed, standing) = crash(&contact, stand, [mass, mu]);
                if let Some(standing) = standing {
                    commands.entity(ship.traveler.ship).insert(standing);
                }
                voyage.stop(&mut ship.traveler, &contact, landed);
                continue;
            }
            voyage.end(&mut ship.traveler, flight);
        }
    }
}
// ANCHOR_END: fly

/// How a ship stands that has hit the ground too hard for any spring: it stays there. The
/// last two numbers are its mass, and that of the body as `mu`.
fn crash(
    contact: &Contact,
    stand: Option<(Passage, &Feet)>,
    [mass, mu]: [f64; 2],
) -> (Landed, Option<Standing>) {
    let Contact { state, spin, .. } = contact;
    let landed = Landed::touching(*state, spin, contact.radius, contact.date);
    let Some((passage, feet)) = stand else {
        return (landed, None);
    };
    let gravity = mu / passage.body.radius.powi(2);
    let (better, standing) = landed.on_feet(feet, mass, gravity, &passage.body);
    // A scenario has to say how high it is.
    (Landed::held(better.place, better.ground), Some(standing))
}

impl TurnerReadOnlyItem<'_, '_> {
    /// The ship as a part of a composite.
    pub(crate) fn member(&self, frame: Frame) -> Member {
        Member {
            frame,
            mass: self.mass.0,
            body: self.rigid.0,
        }
    }
}

/// The push of a step is gone when the step is over.
pub(crate) fn forget_pushes(mut pushes: Query<&mut Push>) {
    for mut push in &mut pushes {
        push.set_if_neq(Push::default());
    }
}

pub(crate) fn publish(mut ships: Query<(&mut Attitude, &NextAttitude)>) {
    for (mut attitude, next) in &mut ships {
        attitude.set_if_neq(Attitude(next.0));
    }
}

/// A ship that no system turns points where it was told to.
fn start_with_equal_attitudes(
    added: On<Insert<Attitude>>,
    mut ships: Query<(&Attitude, &mut NextAttitude)>,
) {
    if let Ok((attitude, mut next)) = ships.get_mut(added.entity) {
        next.0 = attitude.0;
    }
}

// ANCHOR: standing
/// How a ship stands on the ground: its attitude in the axes of the body, which turn with
/// it. Without this component it stands level. C++: `Vessel::land_rot`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Standing(pub DQuat);

impl Landed {
    /// The attitude, in the axes of the body, of a ship that stands level.
    pub fn level(&self) -> DQuat {
        let heading = self.spot.heading.unwrap_or(0.0).to_radians();
        let leveled = Leveled {
            heading,
            ..default()
        };
        Place::from(self.place).horizon().rotation * DQuat::from(leveled)
    }
}

/// Turns the ships on the ground with it.
// DIVERGES: in the original a ship on the ground has no spin, although it turns.
fn carry(
    clock: Res<Clock>,
    bodies: Query<&Rotation>,
    mut ships: Query<(&Landed, Option<&Standing>, &Orbits, &mut NextAttitude)>,
) {
    for (landed, standing, orbits, mut next) in &mut ships {
        if let Ok(Rotation(spin)) = bodies.get(orbits.0) {
            let standing =
                standing.map_or_else(|| landed.level(), |standing| standing.0);
            next.0 = Turning::carried(standing, spin, clock.next_date());
        }
    }
}
// ANCHOR_END: standing

// ANCHOR: pointing
/// What the notes of a ship say about its attitude.
///
/// `AROT` has three angles in degrees. In flight they describe the attitude in the global
/// frame, and on the ground in the axes of the body. `VROT` has the spin in degrees per
/// second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pointing {
    /// The attitude, if the notes have one.
    pub attitude: Option<DQuat>,
    /// The spin, in radians per second.
    pub spin: DVec3,
}

impl Pointing {
    /// Reads the notes.
    pub fn read(notes: &Notes) -> Result<Self, Mistake> {
        let vector = |key| {
            let vector = notes.read(key, |line| line.numbers::<3>())?;
            Ok(vector.map(|degrees| DVec3::from(degrees.map(f64::to_radians))))
        };
        Ok(Self {
            attitude: vector("AROT")?.map(attitude),
            spin: vector("VROT")?.unwrap_or_default(),
        })
    }

    /// Writes into the notes what has changed. C++: `Vessel::WriteDefault`.
    // DIVERGES: the original leaves out a spin of less than 0.006 degrees per second.
    // Thin air turns a ship more slowly than that, and a saved world should be the same.
    pub fn write(self, notes: &mut Notes) {
        /// Angles that are nearer than this are the same, in radians.
        const SAME: f64 = 1e-12;
        let old = Self::read(notes).unwrap_or_default();
        let text = |radians: DVec3| {
            let [x, y, z] = radians.to_array().map(f64::to_degrees);
            format!("{x} {y} {z}")
        };
        if let Some(attitude) = self.attitude
            && old
                .attitude
                .is_none_or(|old| (old - attitude).length() > SAME)
        {
            notes.set("AROT", text(angles(attitude)));
        }
        if self.spin == DVec3::ZERO {
            notes.remove("VROT");
        } else if (old.spin - self.spin).length() > SAME {
            notes.set("VROT", text(self.spin));
        }
    }
}

/// Gives an attitude to a ship that flies or stands in the world.
pub fn point(world: &mut World, ship: Entity, pointing: Pointing) {
    let date = world.resource::<Clock>().date();
    let ground = world.get::<Landed>(ship).and_then(|landed| {
        let body = world.get::<Orbits>(ship)?.0;
        let Rotation(spin) = *world.get(body)?;
        let standing = pointing.attitude.unwrap_or_else(|| landed.level());
        Some((standing, Turning::carried(standing, &spin, date)))
    });
    let mut ship = world.entity_mut(ship);
    match ground {
        Some((standing, turning)) => {
            ship.insert((Standing(standing), Attitude(turning)))
        }
        None => ship.insert(Attitude(Turning {
            attitude: pointing.attitude.unwrap_or_default(),
            spin: pointing.spin,
        })),
    };
}
// ANCHOR_END: pointing

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<Tides>()
        .add_systems(
            SimStep,
            (
                // In this order, because a ship may come down in this very step.
                (fly, carry).chain().in_set(StepPhase::Vessels),
                (publish, forget_pushes).in_set(StepPhase::Publish),
            ),
        )
        .add_observer(start_with_equal_attitudes);
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use orbiter_core::config::Config;
    use orbiter_core::scenario::Scenario;

    use super::*;
    use crate::advance;
    use crate::ground::land;
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, seen, world};

    fn turning(app: &App, ship: Entity) -> Turning {
        app.world()
            .get::<Attitude>(ship)
            .expect("a ship that points")
            .0
    }

    // ANCHOR: test_push
    #[test]
    fn a_push_lasts_one_step() {
        let (mut app, [_, planet, _]) = world();
        let start = circle(MU, 7e6);
        let ship = launch(app.world_mut(), "GL-01", planet, start).expect("a planet");
        let other = launch(app.world_mut(), "GL-02", planet, start).expect("a planet");
        app.world_mut().entity_mut(ship).insert(Attitude::default());
        let push = Push {
            force: DVec3::Z * 2000.0,
            torque: DVec3::Y * 200.0,
            burned: 0.0,
        };
        for number in 0..10 {
            if number < 5 {
                app.world_mut().entity_mut(ship).insert(push);
            }
            advance(app.world_mut(), 0.1);
        }
        // Half a second with 2 m/s² for the 1000 kg of a ship that says nothing, and
        // 0.2 N·m/kg against an inertia of 20 m².
        let speed = (seen(&app, ship, other).velocity).length();
        assert!((speed - 1.0).abs() < 1e-4, "{speed}");
        let spin = turning(&app, ship).spin;
        assert!(spin.distance(DVec3::Y * 0.005) < 1e-12, "{spin}");
    }
    // ANCHOR_END: test_push

    #[test]
    fn a_ship_on_the_ground_turns_with_it() {
        let (mut app, [_, planet, _]) = world();
        let mut rotation = app.world_mut().get_mut::<Rotation>(planet).expect("a body");
        rotation.0.period = 3600.0;
        rotation.0.obliquity = 0.4;
        let spot = orbiter_core::scenario::Spot {
            heading: Some(90.0),
            ..default()
        };
        let landed = Landed::new(spot, [20.0, 50.0], 1e6);
        let ship = land(app.world_mut(), "GL-01", planet, landed).expect("a planet");
        point(app.world_mut(), ship, Pointing::default());
        for step in [0.0, 0.1, 900.0, 5000.0] {
            let before = turning(&app, ship);
            advance(app.world_mut(), step);
            let Turning { attitude, spin } = turning(&app, ship);
            let state = seen(&app, ship, planet);
            let [back, nose] = [DVec3::Y, DVec3::Z].map(|axis| attitude * axis);
            assert!(back.distance(state.position.normalize()) < 1e-9);
            // To the east goes the ground, too.
            assert!(nose.distance(state.velocity.normalize()) < 1e-9);
            assert!((spin.length() - TAU / 3600.0).abs() < 1e-12);
            let turned = before.attitude * orbiter_core::frames::turn(spin * step);
            assert!(
                (attitude - turned)
                    .length()
                    .min((attitude + turned).length())
                    < 1e-9
            );
        }
    }

    #[test]
    fn notes_change_only_if_the_attitude_does() {
        let text = "BEGIN_SHIPS\nGL-01:Deltaglider\n  STATUS Orbiting Earth\n  RPOS 7e6 0 0\n  \
                    RVEL 0 0 7e3\n  AROT 30.00 -0.04 -90.00\n  VROT 0 1.5 0\nEND\nEND_SHIPS\n";
        let scenario = Scenario::from_config(&Config::parse(text)).expect("a flight");
        let notes = &scenario.ships[0].notes;
        let pointing = Pointing::read(notes).expect("numbers");
        assert_eq!(pointing.spin, DVec3::Y * 1.5f64.to_radians());

        let mut same = notes.clone();
        pointing.write(&mut same);
        assert_eq!(&same, notes);

        let turned = Pointing {
            attitude: pointing
                .attitude
                .map(|old| old * DQuat::from_rotation_x(0.1)),
            spin: DVec3::ZERO,
        };
        turned.write(&mut same);
        assert_eq!(same.get("VROT"), None);
        let read = Pointing::read(&same).expect("numbers");
        let [read, turned] = [read, turned].map(|p| p.attitude.expect("an attitude"));
        assert!((read - turned).length() < 1e-14);
    }
}
