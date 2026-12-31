//! Ships that touch the ground: their wheels and brakes, and how they come to rest and
//! wake up.
//!
//! Port of: Src/Orbiter/Vessel.cpp, Src/Orbiter/Vesselbase.cpp,
//!   Src/Vessel/DeltaGlider/DeltaGlider.cpp

use std::iter::once;
use std::mem;

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use orbiter_core::attitude::Leveled;
use orbiter_core::composite::Member;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::contact::{Gear, Tread};
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::Turning;
use orbiter_core::surroundings::{Neighborhood, Outside};
use orbiter_core::vessel::Device;

use crate::air::{WingedItem, Worlds, look_around};
use crate::animations::{AnimationStates, Switches};
use crate::attachments::AttachedTo;
use crate::celestials::{Mass, Orbits};
use crate::composites::{Company, FliesWith, company_of, lead_of, stand_with};
use crate::engines::{self, Thrust};
use crate::ground::Landed;
use crate::modules::Moment;
use crate::pilot::Wheel;
use crate::playback::Playing;
use crate::ships::{Course, Passage};
use crate::stack::{Shuttle, Stage};
use crate::turning::{self, Attitude, NextAttitude, Push, Standing};
use crate::{Clock, SimStep, State, StepPhase, publish};

// ANCHOR: feet
/// What a ship stands on.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(Brakes, Footing)]
pub struct Feet {
    wheels: Gear,
    /// What touches the ground if the wheels are not down.
    belly: Option<Gear>,
    is_down: bool,
}

impl Feet {
    /// A ship with its wheels down. A ship without a `belly` cannot pull them up.
    pub fn new(wheels: Gear, belly: Option<Gear>) -> Self {
        Self {
            wheels,
            belly,
            is_down: true,
        }
    }

    /// The points that can touch the ground at the moment.
    pub fn gear(&self) -> &Gear {
        let belly = self.belly.as_ref().filter(|_| !self.is_down);
        belly.unwrap_or(&self.wheels)
    }

    /// Changes the points that can touch the ground at the moment. As soon as the landing
    /// gear moves, the ship has its other ones.
    pub fn set_gear(&mut self, gear: Gear) {
        match &mut self.belly {
            Some(belly) if !self.is_down => *belly = gear,
            _ => self.wheels = gear,
        }
    }

    /// Whether the wheels are down, or `None` for a ship without wheels that go up.
    /// Skids are no wheels: they do not roll.
    pub fn wheels(&self) -> Option<bool> {
        let rolls = self.wheels.legs().iter().any(|foot| foot.roll < foot.grip);
        (rolls && self.belly.is_some()).then_some(self.is_down)
    }
}

/// The brakes of the left and of the right wheel.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Brakes {
    /// What the pilot does during the next step, from 0 to 1. C++: `wbrake_override`.
    held: [f64; 2],
    /// How far they stay pulled. C++: `wbrake_permanent`.
    stay: [f64; 2],
    /// How far they are pulled in this step. C++: `wbrake`.
    levels: [f64; 2],
}

impl Brakes {
    /// Pulls a brake during the next step.
    pub fn hold(&mut self, wheel: Wheel, strength: f64) {
        let held = match wheel {
            Wheel::Left => &mut self.held[0],
            Wheel::Right => &mut self.held[1],
        };
        *held = held.max(strength).min(1.0);
    }

    /// Pulls a brake that stays so until somebody changes it. C++: `SetWheelbrakeLevel`.
    pub fn pull(&mut self, wheel: Wheel, strength: f64) {
        let wheel = match wheel {
            Wheel::Left => 0,
            Wheel::Right => 1,
        };
        self.stay[wheel] = strength.clamp(0.0, 1.0);
    }

    /// How far one of them is pulled.
    pub fn level(&self, wheel: Wheel) -> f64 {
        match wheel {
            Wheel::Left => self.levels[0],
            Wheel::Right => self.levels[1],
        }
    }

    /// How far they are pulled.
    pub fn levels(&self) -> [f64; 2] {
        self.levels
    }
}

/// Pulls the brakes. C++: `Vessel::EndStateUpdate`.
fn brake(mut ships: Query<&mut Brakes>) {
    for mut brakes in &mut ships {
        let next = Brakes {
            held: [0.0; 2],
            levels: [0, 1].map(|wheel| brakes.held[wheel].max(brakes.stay[wheel])),
            ..*brakes
        };
        brakes.set_if_neq(next);
    }
}

impl Feet {
    /// Takes the feet that belong to the state of the landing gear. Returns whether
    /// they are other ones than before. C++: `DeltaGlider::SetGearParameters`.
    fn follow(&mut self, switches: &Switches, states: &AnimationStates) -> bool {
        let mut switches = switches.0.iter();
        let gear = switches.find(|switch| switch.device == Device::Gear);
        let gear = gear.and_then(|gear| states.0.get(gear.animation));
        let is_down = gear.is_none_or(|gear| gear.state == 1.0);
        mem::replace(&mut self.is_down, is_down) != is_down
    }
}
// ANCHOR_END: feet

// ANCHOR: shod
/// What the ground has to know about a ship.
#[derive(QueryData)]
pub(crate) struct Shod {
    pub(crate) feet: Option<&'static Feet>,
    brakes: Option<&'static Brakes>,
}

impl ShodItem<'_, '_> {
    /// The ship on the ground of a body.
    pub(crate) fn tread<'a>(
        &'a self,
        [mass, date]: [f64; 2],
        inertia: DVec3,
        body: Neighborhood<'a>,
    ) -> Option<Tread<'a>> {
        Some(Tread {
            body,
            date,
            gear: self.feet?.gear(),
            brakes: self.brakes.map_or([0.0; 2], Brakes::levels),
            mass,
            inertia,
        })
    }
}
// ANCHOR_END: shod

// ANCHOR: outside
impl<'a> Passage<'a> {
    /// Everything that may push a ship from outside on this way.
    pub(crate) fn outside(
        &self,
        winged: &'a WingedItem,
        shod: &'a ShodItem,
        ship: &Member,
    ) -> Outside<'a> {
        let Passage {
            course,
            body,
            times,
            is_low,
        } = *self;
        let tread = || shod.tread([ship.mass, times[0]], ship.body.inertia, body);
        Outside {
            air: winged.exposure(ship, course, body, times),
            ground: is_low.then(tread).flatten(),
        }
    }
}
// ANCHOR_END: outside

// ANCHOR: footing
/// Whether a ship touches the ground.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Footing {
    /// Whether at least one of its feet does at the end of the step.
    /// C++: `VesselBase::bSurfaceContact`.
    pub touches: bool,
    /// For how many seconds it has not moved over the ground.
    still: f64,
}

/// A ship at the end of a step, as the ground finds it.
#[derive(QueryData)]
#[query_data(mutable)]
struct Footed {
    course: &'static Course,
    orbits: &'static Orbits,
    attitude: &'static NextAttitude,
    mass: &'static Mass,
    shod: Shod,
    footing: &'static mut Footing,
    is_landed: Has<Landed>,
}

/// Finds out which ships touch the ground, and which of them have come to rest.
// DIVERGES: the original compares squares of the ways of single frames with a small
// number, so that a ship comes to rest more easily on a fast computer.
fn feel(clock: Res<Clock>, worlds: Worlds, mut ships: Query<Footed>) {
    /// Slower than this, in m/s and in rad/s, is no motion.
    const STILL: [f64; 2] = [0.03, 1e-3];
    let date = clock.next_date();
    for mut ship in &mut ships {
        let Some(body) = worlds.neighborhood(ship.orbits.0) else {
            continue;
        };
        let (Course(course), turning) = (*ship.course, ship.attitude.0);
        let is_still = || {
            let to_body = body.spin.attitude_at(date).inverse();
            let ground = body.spin.velocity_of_ground(to_body * course.position);
            let speed = to_body * course.velocity - ground;
            let rest = Turning::carried(to_body * turning.attitude, body.spin, date);
            speed.length() < STILL[0] && (turning.spin - rest.spin).length() < STILL[1]
        };
        let tread = ship.shod.tread([ship.mass.0, date], DVec3::ONE, body);
        let touches =
            ship.is_landed || tread.is_some_and(|on| on.touches(0.0, course, turning));
        let still = match touches && is_still() {
            true => ship.footing.still + clock.step(),
            false => 0.0,
        };
        ship.footing.set_if_neq(Footing { touches, still });
    }
}
// ANCHOR_END: footing

// ANCHOR: rest
/// A ship that moves, and all that are docked to it.
type Moving = (
    Without<Landed>,
    Without<FliesWith>,
    Without<AttachedTo>,
    Without<Playing>,
);

/// Lets a ship stand for good that has not moved for a while.
/// C++: `VesselBase::CheckLanded`.
fn settle_down(
    ships: Query<(Entity, &Push, &Footing, Option<&Company>), Moving>,
    others: Query<(&Push, &Footing)>,
    mut commands: Commands,
) {
    /// In seconds.
    const LONG_ENOUGH: f64 = 5.0;
    for (ship, push, footing, company) in &ships {
        let company = company.into_iter().flat_map(Company::iter);
        let all = once((push, footing)).chain(others.iter_many(company).flatten());
        let (pushed, still) =
            all.fold((false, 0.0), |(pushed, still), (push, footing)| {
                let is_pushed = *push != Push::default();
                (pushed || is_pushed, footing.still.max(still))
            });
        if still >= LONG_ENOUGH && !pushed {
            commands.queue(move |world: &mut World| hold_still(world, ship));
        }
    }
}

/// Lets a ship stand where it is, and as it is.
pub(crate) fn hold_still(world: &mut World, ship: Entity) {
    let date = world.resource::<Clock>().next_date();
    let Some((&Course(course), &NextAttitude(turning), &Orbits(body))) = world
        .entity(ship)
        .get_components::<(&Course, &NextAttitude, &Orbits)>()
        .ok()
    else {
        return;
    };
    let ground = world.run_system_cached_with(ground_under, (body, course, date));
    let Ok(Some((to_body, ground))) = ground else {
        return;
    };
    let landed = Landed::held(to_body * course.position, ground);
    let standing = Standing(to_body * turning.attitude);
    world.entity_mut(ship).insert((landed, standing));
    stand_with(world, ship);
}

/// The way from the global frame to the axes of a body, and the distance of the ground
/// below a ship from its center.
fn ground_under(
    In((body, course, date)): In<(Entity, StateVector, f64)>,
    worlds: Worlds,
) -> Option<(DQuat, f64)> {
    let body = worlds.neighborhood(body)?;
    let to_body = body.spin.attitude_at(date).inverse();
    let place = Place::from(to_body * course.position);
    Some((to_body, body.radius + body.ground(place).elevation))
}
// ANCHOR_END: rest

// ANCHOR: wake
/// A ship that stands so still that nobody computes it.
type Asleep = (With<Landed>, Without<AttachedTo>, Without<Playing>);

/// Lets go of a ship that stands on the ground if an engine of it works.
/// C++: `VesselBase::UpdatePassive`.
fn wake(ships: Query<(Entity, &Push), Asleep>, mut commands: Commands) {
    for (ship, push) in &ships {
        if *push != Push::default() {
            commands.queue(move |world: &mut World| let_go(world, ship));
        }
    }
}

/// The same if the wheels are up or down now.
fn unfold(
    mut ships: Query<(Entity, &mut Feet, &Switches, &AnimationStates, Has<Playing>)>,
    mut commands: Commands,
) {
    for (ship, mut feet, switches, states, is_playing) in &mut ships {
        if feet.follow(switches, states) && !is_playing {
            commands.queue(move |world: &mut World| let_go(world, ship));
        }
    }
}

/// From now on, a ship and all that are docked to it have to keep themselves up.
pub(crate) fn let_go(world: &mut World, ship: Entity) {
    let lead = lead_of(world, ship);
    let ships = company_of(world, lead);
    // Bolts hold a rocket on its pad until the boosters burn.
    // New: in the original it is only too heavy for its main engines.
    let shuttles = ships.iter().filter_map(|&ship| world.get::<Shuttle>(ship));
    if shuttles
        .into_iter()
        .any(|shuttle| shuttle.stage == Stage::Pad)
    {
        return;
    }
    for ship in ships {
        world.entity_mut(ship).remove::<(Landed, Standing)>();
    }
}
// ANCHOR_END: wake

// ANCHOR: stand_up
impl Landed {
    /// The same ship on its feet, as its weight and the slope of the ground want it.
    /// `gravity` is the acceleration there, in m/s². C++: `Vessel::InitLanded`.
    pub(crate) fn on_feet(
        self,
        feet: &Feet,
        mass: f64,
        gravity: f64,
        body: &Neighborhood,
    ) -> (Self, Standing) {
        let stance = feet.gear().stance(mass * gravity);
        let place = Place::from(self.place);
        let ground = body.ground(place);
        let heading = self.spot.heading.unwrap_or(0.0).to_radians();
        let standing = stance.attitude(heading, ground.normal);
        // The height is measured along the normal of the slope, the place straight down.
        let height = stance.height / ground.normal.y;
        let elevation = body.radius + ground.elevation;
        let place = Place {
            radius: elevation + height,
            ..place
        };
        // What the scenario says about the place stays as it is: the ship has not moved.
        let landed = Self {
            place: place.into(),
            ground: elevation,
            ..self
        };
        (landed, Standing(place.horizon().rotation * standing))
    }
}

/// Puts a ship that has landed onto its feet.
pub(crate) fn stand_up(world: &mut World, ship: Entity) {
    if let Ok((mut feet, switches, states)) = world
        .entity_mut(ship)
        .get_components_mut::<(&mut Feet, &Switches, &AnimationStates)>()
    {
        feet.follow(switches, states);
    }
    let better = world.run_system_cached_with(on_feet, ship);
    if let Ok(Some((landed, standing, course, center, turning))) = better {
        let state = State::from(center + course.0);
        let ship = &mut world.entity_mut(ship);
        ship.insert((landed, standing, course, state, turning));
    }
}

/// Puts a ship that stands somewhere above the ground, or in it, onto its feet. Its nose
/// stays where it is.
// New: the ground of a recorded flight may be that of an older version. A film of the
// original lands 200 meters above Brighton Beach.
pub(crate) fn come_down(world: &mut World, ship: Entity) {
    /// So far can the feet be from where the weight wants them, in meters.
    const NEAR: f64 = 0.3;
    let mut entity = world.entity_mut(ship);
    let parts = entity.get_components_mut::<(&mut Landed, &Standing, &Feet, &Mass)>();
    let Ok((mut landed, standing, feet, mass)) = parts else {
        return;
    };
    // On every body, a ship is nearly as high as at home.
    let height = feet.gear().stance(mass.0 * 9.81).height;
    let above = landed.place.length() - landed.ground;
    if (above - height).abs() < NEAR {
        return;
    }
    let horizon = Place::from(landed.place).horizon().rotation;
    let Leveled { heading, .. } = Leveled::from(horizon.inverse() * standing.0);
    landed.spot.heading = Some(heading.to_degrees());
    stand_up(world, ship);
    look_around(world);
}

/// A ship on its feet, and everything that follows from it.
fn on_feet(
    ship: In<Entity>,
    clock: Res<Clock>,
    worlds: Worlds,
    bodies: Query<(&Mass, &State)>,
    ships: Query<(&Landed, &Orbits, &Mass, &Feet)>,
) -> Option<(Landed, Standing, Course, StateVector, Attitude)> {
    let (landed, orbits, mass, feet) = ships.get(*ship).ok()?;
    let body = worlds.neighborhood(orbits.0)?;
    let (heavy, center) = bodies.get(orbits.0).ok()?;
    let gravity = GRAVITATIONAL_CONSTANT * heavy.0 / body.radius.powi(2);
    let (landed, standing) = landed.clone().on_feet(feet, mass.0, gravity, &body);
    let date = clock.date();
    let course = Course(landed.state_at(body.spin, date));
    let turning = Attitude(Turning::carried(standing.0, body.spin, date));
    Some((landed, standing, course, (*center).into(), turning))
}
// ANCHOR_END: stand_up

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        SimStep,
        (
            unfold.in_set(StepPhase::Forces).before(Moment::Steer),
            brake.in_set(StepPhase::Forces).after(Thrust::Command),
            wake.in_set(StepPhase::Forces).after(Moment::Push),
            (feel, settle_down)
                .chain()
                .in_set(StepPhase::Publish)
                .before(turning::forget_pushes)
                .before(turning::publish)
                .before(engines::weigh)
                .before(publish),
        ),
    );
}

#[cfg(test)]
pub(crate) mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use orbiter_core::scenario::Spot;
    use orbiter_core::ships::{delta_glider, shuttle_pb};
    use orbiter_core::vessel::{Design, Group};

    use super::*;
    use crate::advance;
    use crate::animations::{Turn, operate};
    use crate::celestials::{Radius, Rotation, Sky};
    use crate::composites::settle;
    use crate::docking::dock;
    use crate::engines::Helm;
    use crate::ground::land;
    use crate::jump::jump_to;
    use crate::radiation::{RadiationPressure, Sunshine};
    use crate::ships::tests::{seen, world};
    use crate::vessels::{DockingPort, Parts, equip};

    /// A ship on its feet, on a planet without air whose ground pulls with 4 m/s².
    pub(crate) fn standing(design: &Design) -> (App, Entity, Entity) {
        let (mut app, [_, planet, _]) = world();
        let world = app.world_mut();
        // The planet of the tests is as heavy as the Earth, and has only 1,000
        // kilometers.
        world.entity_mut(planet).insert(Radius(1e7));
        let mut spin = world.get_mut::<Rotation>(planet).expect("a body");
        spin.0.period = 86_400.0;
        let landed = Landed::new(Spot::default(), [10.0, 20.0], 1e7);
        let ship = land(world, "GL-01", planet, landed).expect("a planet");
        equip(world, ship, design);
        // Without a word about it, the wheels of the Delta-glider are up.
        if let Some(gear) = world
            .get_mut::<AnimationStates>(ship)
            .as_mut()
            .and_then(|states| states.0.first_mut())
            .filter(|_| design.belly.is_some())
        {
            gear.state = 1.0;
        }
        stand_up(world, ship);
        (app, planet, ship)
    }

    fn push(app: &mut App, ship: Entity, group: Group, level: f64) {
        let system = move |mut helm: Helm| helm.set(ship, group, level);
        app.world_mut().run_system_once(system).expect("a helm");
    }

    fn height(app: &App, ship: Entity, planet: Entity) -> f64 {
        seen(app, ship, planet).position.length() - 1e7
    }

    /// Whether it stands so quietly that nobody has to compute it.
    fn is_landed(app: &App, ship: Entity) -> bool {
        app.world().get::<Landed>(ship).is_some()
    }

    fn fly(app: &mut App, seconds: u32) {
        for _ in 0..seconds * 20 {
            advance(app.world_mut(), 0.05);
        }
    }

    // ANCHOR: test_hop
    #[test]
    fn a_ship_hops_and_stands_again() {
        for design in [shuttle_pb(), delta_glider(false)] {
            let (mut app, planet, ship) = standing(&design);
            let start = height(&app, ship, planet);
            fly(&mut app, 1);
            assert!(is_landed(&app, ship), "it sleeps");
            // Far away from the Sun, a place has only five digits after the point.
            assert!((height(&app, ship, planet) - start).abs() < 1e-4);

            push(&mut app, ship, Group::Hover, 1.0);
            fly(&mut app, 2);
            assert!(!is_landed(&app, ship));
            assert!(height(&app, ship, planet) > start + 1.0, "it flies");
            push(&mut app, ship, Group::Hover, 0.0);
            // Even a hop takes a while, and the ship has to stand still for five seconds.
            fly(&mut app, 60);
            assert!(is_landed(&app, ship), "it sleeps again");
            let end = height(&app, ship, planet);
            // It has burned some propellant, so that its springs are a little longer.
            assert!((0.0..0.01).contains(&(end - start)), "{start} {end}");
        }
    }
    // ANCHOR_END: test_hop

    #[test]
    fn sunlight_does_not_keep_a_ship_awake() {
        let (mut app, planet, ship) = standing(&delta_glider(false));
        // Here, the tests begin at night.
        let date = app.world().resource::<Clock>().date();
        jump_to(app.world_mut(), date + 0.5);
        let star = app.world().resource::<Sky>().entities()[0];
        let to_star = -seen(&app, planet, star).position;
        let up = seen(&app, ship, planet).position;
        assert!(up.dot(to_star) > 0.0, "it is day");
        app.world_mut().insert_resource(RadiationPressure(true));
        push(&mut app, ship, Group::Hover, 1.0);
        fly(&mut app, 2);
        assert!(!is_landed(&app, ship));
        push(&mut app, ship, Group::Hover, 0.0);
        fly(&mut app, 60);
        assert_ne!(app.world().get(ship), Some(&Sunshine::default()));
        assert!(is_landed(&app, ship));
    }

    #[test]
    fn a_glider_without_wheels_lies_on_its_belly() {
        let (mut app, planet, ship) = standing(&delta_glider(false));
        let start = height(&app, ship, planet);
        operate(app.world_mut(), ship, Device::Gear, Turn::Close);
        fly(&mut app, 1);
        assert!(!is_landed(&app, ship), "it falls");
        fly(&mut app, 20);
        assert!(is_landed(&app, ship));
        let drop = start - height(&app, ship, planet);
        assert!((1.2..1.4).contains(&drop), "{drop}");
        // Wheels that come out below a ship lift it, as they do in the original.
        operate(app.world_mut(), ship, Device::Gear, Turn::Open);
        fly(&mut app, 30);
        assert!((start - height(&app, ship, planet)).abs() < 1e-3);
    }

    // ANCHOR: test_brakes
    #[test]
    fn brakes_stop_a_glider() {
        let roll = |strength: f64| {
            let (mut app, _, ship) = standing(&delta_glider(false));
            let world = app.world_mut();
            world.entity_mut(ship).remove::<(Landed, Standing)>();
            let turning = world.get::<NextAttitude>(ship).expect("a ship").0;
            let ahead = turning.attitude * DVec3::Z * 60.0;
            world.get_mut::<Course>(ship).expect("a ship").0.velocity += ahead;
            world.get_mut::<State>(ship).expect("a ship").velocity += ahead;
            let mut seconds = 0.0;
            while !is_landed(&app, ship) && seconds < 60.0 {
                if let Some(mut pedals) = app.world_mut().get_mut::<Brakes>(ship) {
                    pedals.hold(Wheel::Left, strength);
                    pedals.hold(Wheel::Right, strength);
                }
                advance(app.world_mut(), 0.02);
                seconds += 0.02;
            }
            seconds
        };
        // Five of these seconds it stands already, and waits.
        let [braked, free] = [1.0, 0.0].map(roll);
        assert!((10.0..17.0).contains(&braked), "{braked}");
        assert!(free > 40.0, "{free}");
    }
    // ANCHOR_END: test_brakes

    #[test]
    fn docked_ships_stand_together() {
        // Two gliders, nose to nose.
        let (mut app, planet, first) = standing(&delta_glider(false));
        let world = app.world_mut();
        let landed = Landed::new(Spot::default(), [10.0, 20.001], 1e7);
        let second = land(world, "GL-02", planet, landed).expect("a planet");
        equip(world, second, &delta_glider(false));
        let states = world.get::<AnimationStates>(first).cloned();
        world.entity_mut(second).insert(states.expect("a gear"));
        stand_up(world, second);
        let port = |world: &World, ship| {
            let mut parts = world.get::<Parts>(ship).expect("parts").iter();
            parts.find(|&part| world.get::<DockingPort>(part).is_some())
        };
        let ships = [first, second];
        let ports = ships.map(|ship| port(world, ship).expect("a port"));
        dock(world, ports[0], ports[1]);
        settle(world, first);
        let heights = |app: &App| ships.map(|ship| height(app, ship, planet));
        let start = heights(&app);
        for ship in ships {
            push(&mut app, ship, Group::Hover, 1.0);
        }
        fly(&mut app, 2);
        assert!(ships.iter().all(|&ship| !is_landed(&app, ship)));
        for ship in ships {
            push(&mut app, ship, Group::Hover, 0.0);
        }
        fly(&mut app, 60);
        assert!(ships.iter().all(|&ship| is_landed(&app, ship)));
        for (start, end) in start.into_iter().zip(heights(&app)) {
            assert!((start - end).abs() < 0.05, "{start} {end}");
        }
    }
}
