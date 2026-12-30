//! The arm of a shuttle, which takes satellites, and people who leave it for a walk.
//!
//! Port of: Src/Vessel/Atlantis/Atlantis/Atlantis.cpp, Src/Vessel/MMU/mmu.cpp

use std::mem;

use bevy::prelude::*;
use orbiter_core::scenario::{self, Notes, Relative, Whereabouts};
use orbiter_core::ships::atlantis::{ARM, CLAMP, HAND, PORT_ABOVE};

use crate::animations::{AnimationStates, run};
use crate::attachments::release;
use crate::cargo::catch;
use crate::displays::Cockpit;
use crate::docking::dock;
use crate::loading::{VesselClass, add};
use crate::pilot::Focus;
use crate::ships::Course;
use crate::stack::{Shuttle, Stage};
use crate::turning::Attitude;
use crate::vessels::DockingPort;
use crate::{Clock, SimStep, StepPhase};

// ANCHOR: arm
/// How near the hand must be to a satellite, or a satellite to the clamp in the bay, in
/// meters. C++: `MAX_GRAPPLING_DIST`.
const REACH: f64 = 0.5;

/// The joints of the arm, from the shoulder to the hand. Each has a state from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "the names say it")]
pub enum Joint {
    ShoulderYaw,
    ShoulderPitch,
    ElbowPitch,
    WristPitch,
    WristYaw,
    WristRoll,
}

impl Joint {
    /// All of them.
    pub const ALL: [Self; 6] = [
        Self::ShoulderYaw,
        Self::ShoulderPitch,
        Self::ElbowPitch,
        Self::WristPitch,
        Self::WristYaw,
        Self::WristRoll,
    ];

    /// Its state while the arm lies beside the bay.
    fn stowed(self) -> f64 {
        match self {
            Self::ShoulderPitch | Self::ElbowPitch => 0.0,
            _ => 0.5,
        }
    }
}

/// What moves an arm.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Arm {
    /// To where the hands push each joint during the next step, from −1 to 1.
    hands: [f64; 6],
    /// Whether it folds itself. C++: `Atlantis::center_arm`.
    pub folds: bool,
}

impl Arm {
    /// Moves a joint during the next step.
    pub(crate) fn push(&mut self, joint: Joint, way: f64) {
        self.hands[joint as usize] += way;
    }
}
// ANCHOR_END: arm

// ANCHOR: fold
/// Moves the arms. C++: the end of `Atlantis::clbkPreStep`, and `RMSDialog::OnDraw`.
fn bend(clock: Res<Clock>, mut arms: Query<(&mut Arm, &mut AnimationStates)>) {
    /// The part of its way that a joint covers in a second.
    const SPEED: f64 = 0.005;
    let way = SPEED * clock.step();
    for (mut arm, mut states) in &mut arms {
        if *arm == Arm::default() || way == 0.0 {
            continue;
        }
        let mut joints =
            ARM.map(|joint| states.0.get(joint).map_or(0.0, |it| it.state));
        for (joint, hand) in joints.iter_mut().zip(mem::take(&mut arm.hands)) {
            *joint = (*joint + way * hand.clamp(-1.0, 1.0)).clamp(0.0, 1.0);
        }
        if arm.folds {
            arm.folds = !fold(&mut joints, way);
        }
        for (joint, state) in ARM.into_iter().zip(joints) {
            if let Some(progress) = states.0.get_mut(joint) {
                progress.state = state;
            }
        }
    }
}

/// Folds an arm a little: the hand first, and the shoulder last, so that it does not sweep
/// through the bay. Returns whether it is done.
fn fold(joints: &mut [f64; 6], way: f64) -> bool {
    use Joint::*;
    let order = [
        WristRoll,
        WristYaw,
        WristPitch,
        ElbowPitch,
        ShoulderYaw,
        ShoulderPitch,
    ];
    for joint in order {
        let state = &mut joints[joint as usize];
        let away = joint.stowed() - *state;
        if away.abs() > way {
            *state += way * away.signum();
            return false;
        }
        *state = joint.stowed();
    }
    true
}
// ANCHOR_END: fold

// ANCHOR: grapple
/// The point of the load in the hand that fits into the clamp of the bay, if it is near
/// enough. C++: `Atlantis::CanArrest`.
pub fn can_arrest(world: &World, ship: Entity) -> Option<Entity> {
    let cockpit = Cockpit { world, ship };
    let [clamp, hand] = [CLAMP, HAND].map(|hold| cockpit.holds(ship).nth(hold));
    let load = cockpit.load_at(hand?)?;
    let hooks = cockpit.hooks_near(clamp?, REACH);
    hooks
        .into_iter()
        .find(|&hook| cockpit.ship_of(hook) == Some(load))
}

/// Closes the hand of the arm around the nearest satellite, or opens it. If the satellite
/// is in its place in the bay, the clamp takes it. C++: `Atlantis::ToggleGrapple`.
pub fn grapple(world: &mut World, ship: Entity) {
    let cockpit = Cockpit { world, ship };
    let [Some(clamp), Some(hand)] =
        [CLAMP, HAND].map(|hold| cockpit.holds(ship).nth(hold))
    else {
        return;
    };
    if let Some(load) = cockpit.load_at(hand) {
        let hook = can_arrest(world, ship);
        release(world, load, 0.0);
        if let Some(hook) = hook {
            catch(world, clamp, hook);
        }
    } else if let Some(hook) = cockpit.hooks_near(hand, REACH).first().copied() {
        // The clamp in the bay lets go before.
        let load = cockpit.ship_of(hook);
        if load.is_some() && cockpit.load_at(clamp) == load {
            load.map(|load| release(world, load, 0.0));
        }
        catch(world, hand, hook);
    }
}

/// Pushes the load out of the bay. Returns whether there was one.
pub(crate) fn push_out(world: &mut World, ship: Entity) -> bool {
    /// In m/s.
    const GENTLY: f64 = 0.1;
    let cockpit = Cockpit { world, ship };
    let clamp = cockpit.holds(ship).nth(CLAMP);
    let load = clamp.and_then(|clamp| cockpit.load_at(clamp));
    load.is_some_and(|load| release(world, load, GENTLY))
}

/// The same, or gives a load from the hand to the clamp. C++: `Atlantis::ToggleArrest`.
pub fn arrest(world: &mut World, ship: Entity) {
    if !push_out(world, ship) && can_arrest(world, ship).is_some() {
        grapple(world, ship);
    }
}
// ANCHOR_END: grapple

// ANCHOR: walk
/// The class of somebody who has left a shuttle.
const WALKER: &str = "Nasa_MMU";

/// Lets somebody leave the shuttle, or lets the one who is at a port come back inside.
/// C++: `Atlantis::SeparateMMU`, `MMU::clbkConsumeBufferedKey`.
pub fn walk(world: &mut World, ship: Entity) {
    let class = world.get::<VesselClass>(ship);
    if class.is_some_and(|VesselClass(class)| class.eq_ignore_ascii_case(WALKER)) {
        come_back(world, ship);
    } else if world
        .get::<Shuttle>(ship)
        .is_some_and(|shuttle| shuttle.stage == Stage::Orbit)
    {
        step_out(world, ship);
    }
}

/// The astronaut appears at the upper port, and the pilot is this astronaut from now on.
fn step_out(world: &mut World, ship: Entity) -> Option<()> {
    let cockpit = Cockpit { world, ship };
    let port = cockpit.ports(ship).nth(PORT_ABOVE)?;
    if cockpit.docked_to(port).is_some() {
        return None;
    }
    let taken = cockpit.ships();
    let is_free = |name: &String| {
        let mut names = taken.iter().map(|&other| cockpit.name(other));
        names.all(|other| !other.eq_ignore_ascii_case(name))
    };
    let own = cockpit.name(ship);
    let name = (1..)
        .map(|number| format!("{own}-MMU-{number}"))
        .find(is_free)?;
    let body = cockpit.name(cockpit.center(ship)?).to_owned();
    // In the hatch behind the port.
    let mut state = world.get::<Course>(ship)?.0;
    let Attitude(turning) = world.get(ship)?;
    state.position += turning.attitude * world.get::<DockingPort>(port)?.0.place;
    let walker = scenario::Ship {
        name,
        class: WALKER.to_owned(),
        place: Whereabouts::Orbiting {
            body,
            relative: Some(Relative::State(state)),
        },
        partners: Vec::new(),
        notes: Notes::default(),
    };
    // Without the files of this class, nobody has a suit.
    let walker = add(world, walker).ok()?;
    let other = Cockpit { world, ship }.ports(walker).next()?;
    dock(world, port, other);
    world.insert_resource(Focus(Some(walker)));
    Some(())
}

/// Whoever is at a port goes inside.
fn come_back(world: &mut World, walker: Entity) -> Option<()> {
    let cockpit = Cockpit {
        world,
        ship: walker,
    };
    let ship = cockpit.partner(walker, 0)?;
    world.insert_resource(Focus(Some(ship)));
    world.despawn(walker);
    Some(())
}
// ANCHOR_END: walk

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(SimStep, bend.in_set(StepPhase::Publish).before(run));
}

#[cfg(test)]
mod tests {
    use orbiter_core::glam::DVec3;
    use orbiter_core::vessel::{Attachment, Design};

    use super::*;
    use crate::advance;
    use crate::pilot::{Control, Lever, Pilot};
    use crate::ships::launch;
    use crate::ships::tests::{MU, circle, seen};
    use crate::stack::tests::shuttle;
    use crate::vessels::equip;

    fn joints(app: &App, ship: Entity) -> [f64; 6] {
        let states = app.world().get::<AnimationStates>(ship).expect("an arm");
        ARM.map(|joint| states.0[joint].state)
    }

    // ANCHOR: test_fold
    #[test]
    fn the_arm_folds_from_the_hand_to_the_shoulder() {
        let (mut app, [ship, ..]) = shuttle(Stage::Orbit);
        // A hand on the button of the shoulder for ten seconds.
        for _ in 0..100 {
            let mut pilot = app.world_mut().get_mut::<Pilot>(ship).expect("a pilot");
            pilot.hold(Control::Raise(Lever::Joint(Joint::ShoulderPitch)), 1.0);
            pilot.hold(Control::Lower(Lever::Joint(Joint::WristYaw)), 1.0);
            advance(app.world_mut(), 0.1);
        }
        let [_, shoulder, _, _, wrist, _] = joints(&app, ship);
        assert!((shoulder - 0.05).abs() < 1e-12 && (wrist - 0.45).abs() < 1e-12);

        app.world_mut().get_mut::<Arm>(ship).unwrap().folds = true;
        let mut wait = |seconds: usize| {
            (0..seconds).for_each(|_| advance(app.world_mut(), 1.0));
            joints(&app, ship)
        };
        let now = wait(8);
        assert!((now[1] - 0.05).abs() < 1e-12 && (now[4] - 0.49).abs() < 1e-12);
        assert_eq!(wait(15), [0.5, 0.0, 0.0, 0.5, 0.5, 0.5]);
        assert!(!app.world().get::<Arm>(ship).unwrap().folds);
    }
    // ANCHOR_END: test_fold

    // ANCHOR: test_grapple
    #[test]
    fn a_satellite_goes_from_the_bay_to_the_hand_and_back() {
        let (mut app, [ship, ..]) = shuttle(Stage::Orbit);
        let point = |place, name: &str| Attachment {
            to_parent: true,
            place,
            direction: DVec3::NEG_Y,
            up: DVec3::Z,
            name: name.to_owned(),
            is_loose: false,
            part: None,
        };
        let world = app.world_mut();
        let cockpit = Cockpit { world, ship };
        let [clamp, hand] = [CLAMP, HAND].map(|hold| {
            let hold = cockpit.holds(ship).nth(hold).expect("a hold");
            (hold, cockpit.point_in_space(hold).expect("a place"))
        });
        // Its handle is where the hand is while the arm is folded.
        let satellite = Design {
            attachments: vec![
                point(DVec3::ZERO, "XS"),
                point(hand.1 - clamp.1 + DVec3::Y * 0.3, "GS"),
            ],
            ..Design::default()
        };
        let planet = cockpit.center(ship).expect("a planet");
        let in_the_bay = clamp.1 - cockpit.place(ship).expect("a place");
        let load = launch(world, "Satellite", planet, circle(MU, 1e9)).unwrap();
        equip(world, load, &satellite);
        let hook = Cockpit { world, ship }.hooks(load).next().unwrap();
        assert!(catch(world, clamp.0, hook));

        let holder = |world: &World| {
            let cockpit = Cockpit { world, ship };
            [clamp.0, hand.0].map(|hold| cockpit.load_at(hold) == Some(load))
        };
        assert_eq!(holder(world), [true, false]);
        grapple(world, ship);
        assert_eq!(holder(world), [false, true]);
        // The handle comes into the hand.
        advance(world, 0.1);
        let place = |app: &App| seen(app, load, ship).position;
        let before = place(&app);
        assert!(
            before.distance(in_the_bay - DVec3::Y * 0.3) < 1e-6,
            "{before}"
        );

        // Near its place, the clamp takes it back.
        assert!(can_arrest(app.world(), ship).is_some());
        arrest(app.world_mut(), ship);
        assert_eq!(holder(app.world()), [true, false]);

        // And at last it flies.
        arrest(app.world_mut(), ship);
        assert_eq!(holder(app.world()), [false, false]);
        for _ in 0..10 {
            advance(app.world_mut(), 1.0);
        }
        let way = place(&app).y;
        assert!((way - 1.0).abs() < 0.05, "{way}");
    }
    // ANCHOR_END: test_grapple
}
