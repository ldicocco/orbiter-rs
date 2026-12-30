//! Engines that turn.
//!
//! Port of: Src/Vessel/ShuttleA/ShuttleA.cpp

use bevy::prelude::*;
use orbiter_core::engine::Engine;
use orbiter_core::glam::{DAffine3, DQuat, DVec3};
use orbiter_core::vessel::Pod;

use crate::air::steer;
use crate::animations::{AnimationStates, Shape};
use crate::engines::Thrust;
use crate::ramjets::breathe;
use crate::vessels::{Parts, Thruster};
use crate::{SimStep, StepPhase};

// ANCHOR: mounted
/// An engine that sits on a moving part of its ship: the part, as an index into the parts
/// of the [`Shape`].
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mounted(pub usize);

/// How an engine has turned, for everything that turns with it, such as its flame.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Swivel {
    /// The engine as the design has it.
    at_rest: Engine,
    /// How it has moved since.
    change: DAffine3,
}

impl From<Engine> for Swivel {
    fn from(at_rest: Engine) -> Self {
        Self {
            at_rest,
            change: DAffine3::IDENTITY,
        }
    }
}

impl Swivel {
    /// The engine after a motion from where the design has it.
    pub fn moved(&mut self, change: DAffine3) -> Engine {
        self.change = change;
        self.at_rest.moved(&change)
    }

    /// The engine if it stays at its place, but pushes in another direction.
    pub fn pointed(&mut self, direction: DVec3) -> Engine {
        let place = DAffine3::from_translation(self.at_rest.place);
        let turn = DQuat::from_rotation_arc(self.at_rest.direction, direction);
        self.moved(place * DAffine3::from_quat(turn) * place.inverse())
    }

    /// A place on the part and a direction, such as those of a flame, as they are now.
    pub fn carry(&self, place: DVec3, direction: DVec3) -> [DVec3; 2] {
        [
            self.change.transform_point3(place),
            self.change.transform_vector3(direction),
        ]
    }
}

// ANCHOR_END: mounted

// ANCHOR: swivel
/// Turns the engines with the parts on which they sit. C++: `ShuttleA::clbkPostStep`.
// DIVERGES: the original turns them at the end of a step, and we before they push.
pub(crate) fn swivel(
    ships: Query<(&Parts, &Shape, &AnimationStates), Changed<AnimationStates>>,
    mut engines: Query<(&Mounted, &mut Swivel, &mut Thruster)>,
) {
    for (parts, shape, states) in &ships {
        if !parts.iter().any(|part| engines.contains(part)) {
            continue;
        }
        let changes = shape.animations.changes(&states.states());
        for part in parts.iter() {
            if let Ok((mounted, mut swivel, mut thruster)) = engines.get_mut(part)
                && let Some(&change) = changes.get(mounted.0)
                && change != swivel.change
            {
                thruster.0 = swivel.moved(change);
            }
        }
    }
}
// ANCHOR_END: swivel

// ANCHOR: tilt
/// The engines of a ship that the pilot can turn.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Pods(pub Vec<Pod>);

impl Pods {
    /// The angles of all pods, in radians.
    pub fn angles(&self, states: &AnimationStates) -> Vec<f64> {
        let state = |pod: &Pod| states.0.get(pod.animation).map(|now| now.state);
        let pods = self.0.iter();
        pods.filter_map(|pod| Some(state(pod)? * pod.angle))
            .collect()
    }

    /// The angles to which they turn, in radians. C++: `ShuttleA::pod_angle_request`.
    pub fn goals(&self, states: &AnimationStates) -> Vec<f64> {
        let goal = |pod: &Pod| states.0.get(pod.animation).map(|now| now.bound());
        let pods = self.0.iter();
        pods.filter_map(|pod| Some(goal(pod)? * pod.angle))
            .collect()
    }

    /// Asks for an angle in radians, of one pod or of all.
    /// C++: `ShuttleA::CommandPodAngle`.
    pub fn turn_to(
        &self,
        states: &mut AnimationStates,
        which: Option<usize>,
        angle: f64,
    ) {
        self.ask(states, which, |_, _| angle);
    }

    /// A hand on the lever: it moves the wanted angle for some seconds, faster than the
    /// pods can follow. C++: `AuxPodCtrl::ProcessMouse2D`.
    pub fn push(
        &self,
        states: &mut AnimationStates,
        which: Option<usize>,
        seconds: f64,
    ) {
        self.ask(states, which, |pod, goal| goal + pod.hand * seconds);
    }

    fn ask(
        &self,
        states: &mut AnimationStates,
        which: Option<usize>,
        wish: impl Fn(&Pod, f64) -> f64,
    ) {
        for (number, pod) in self.0.iter().enumerate() {
            if which.is_none_or(|which| which == number)
                && let Some(progress) = states.0.get_mut(pod.animation)
            {
                let angle = wish(pod, progress.bound() * pod.angle);
                let goal = (angle / pod.angle).clamp(0.0, 1.0);
                progress.send(goal, pod.speed / pod.angle);
            }
        }
    }
}
// ANCHOR_END: tilt

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        SimStep,
        swivel
            .in_set(StepPhase::Forces)
            .after(Thrust::Command)
            .before(steer)
            .before(breathe)
            .before(Thrust::Burn),
    );
}

#[cfg(test)]
mod tests {
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    use orbiter_core::ships::shuttle_a::shuttle_a;
    use orbiter_core::vessel::Group;
    use orbiter_golden::{assert_close, cases, numbers, section};

    use super::*;
    use crate::engines::parts_with;
    use crate::pilot::{Control, Lever, Pilot};
    use crate::vessels::equip;
    use crate::{SimulationPlugin, advance};

    fn freighter() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: 0.0 });
        let ship = app.world_mut().spawn_empty().id();
        equip(app.world_mut(), ship, &shuttle_a());
        (app, ship)
    }

    fn with_pods<T>(
        app: &mut App,
        ship: Entity,
        act: impl Fn(&Pods, &mut AnimationStates) -> T,
    ) -> T {
        let mut ship = app.world_mut().entity_mut(ship);
        let (pods, mut states) = ship
            .get_components_mut::<(&Pods, &mut AnimationStates)>()
            .expect("a ship with pods");
        act(pods, &mut states)
    }

    // ANCHOR: test_golden
    #[test]
    fn the_pods_turn_as_in_the_original() {
        let (mut app, ship) = freighter();
        with_pods(&mut app, ship, |pods, states| {
            for (number, [from, to]) in
                [[0.3, FRAC_PI_2], [2.5, FRAC_PI_4]].into_iter().enumerate()
            {
                states.0[pods.0[number].animation].state = from / PI;
                pods.turn_to(states, Some(number), to);
            }
        });
        for case in cases(&section("ships", "pods")) {
            advance(app.world_mut(), 0.25);
            let angles = with_pods(&mut app, ship, |pods, states| pods.angles(states));
            for (ours, theirs) in angles.into_iter().zip(numbers::<2>(&case["angles"]))
            {
                assert_close(ours, theirs, 1e-14);
            }
        }
    }
    // ANCHOR_END: test_golden

    #[test]
    fn a_hand_is_faster_than_the_pods() {
        let (mut app, ship) = freighter();
        for _ in 0..10 {
            let mut pilot = app.world_mut().get_mut::<Pilot>(ship).expect("a pilot");
            pilot.hold(Control::Raise(Lever::Tilt(Some(1))), 1.0);
            pilot.hold(Control::Raise(Lever::Pods), 1.0);
            pilot.hold(Control::Fire(Group::Pods), 1.0);
            advance(app.world_mut(), 0.1);
        }
        let look = |app: &mut App| {
            with_pods(app, ship, |pods, states| {
                [pods.goals(states), pods.angles(states)].map(|pair| {
                    let round = |angle: f64| (angle * 1e9).round() / 1e9;
                    pair.into_iter().map(round).collect::<Vec<_>>()
                })
            })
        };
        assert_eq!(look(&mut app), [[0.0, 0.4], [0.0, 0.2]]);
        for _ in 0..20 {
            advance(app.world_mut(), 0.1);
        }
        assert_eq!(look(&mut app), [[0.0, 0.4], [0.0, 0.4]]);
        // The engines point as their pods do.
        let engines = parts_with::<Thruster>(app.world(), ship);
        let direction = |number: usize| {
            let Some(Thruster(engine)) = app.world().get(engines[number]) else {
                panic!("an engine");
            };
            engine.direction
        };
        assert_eq!(direction(4), DVec3::NEG_Z);
        let (up, ahead) = 0.4f64.sin_cos();
        assert!(direction(5).distance(DVec3::new(0.0, up, -ahead)) < 1e-12);
    }
}
