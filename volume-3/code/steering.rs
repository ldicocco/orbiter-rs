//! A program that steers a ship through the air, with rudders and with small thrusters.

use bevy::ecs::system::SystemState;
use orbiter_core::aerodynamics::{AirControl, AirControls, AirLoad, Airframe, Posture};
use orbiter_core::attitude::Leveled;
use orbiter_core::engine::Engine;
use orbiter_core::frames::turn;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::vessel::Group;
use orbiter_sim::advance;
use orbiter_sim::air::{Rudders, Wings};
use orbiter_sim::animations::AnimationStates;
use orbiter_sim::engines::Helm;
use orbiter_sim::turning::{Attitude, Rigid};
use orbiter_sim::vessels::{Parts, Throttle, Thruster, ThrusterGroup};

use crate::flight::Flight;

// ANCHOR: wish
/// How a ship shall lie in the air.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wish {
    /// The angle of attack, in degrees.
    pub attack: f64,
    /// The bank about the path, in degrees. Positive with the left wing down.
    pub bank: f64,
}

impl Flight {
    /// The attitude for a wish, in the frame of the horizon: along the path, then banked,
    /// then with the nose above the path. There is no slip.
    pub fn along_the_path(&self, wish: Wish) -> DQuat {
        let velocity = self.around().velocity;
        let path = Leveled {
            heading: velocity.x.atan2(velocity.z),
            pitch: (velocity.y / velocity.length()).asin(),
            bank: wish.bank.to_radians(),
        };
        DQuat::from(path) * turn(DVec3::X * wish.attack.to_radians())
    }
}
// ANCHOR_END: wish

/// The rudder and the two groups of thrusters for each axis of the ship.
const HANDS: [(AirControl, [Group; 2]); 3] = [
    (AirControl::Elevator, [Group::PitchUp, Group::PitchDown]),
    (AirControl::Rudder, [Group::YawLeft, Group::YawRight]),
    (AirControl::Aileron, [Group::BankRight, Group::BankLeft]),
];

impl Flight {
    // ANCHOR: torques
    /// The torque that the ship needs to reach an attitude which turns itself with this
    /// spin, along its own axes, in N·m.
    fn wanted(&self, target: DQuat, leading: DVec3) -> DVec3 {
        /// The seconds in which an error shall shrink to 37 percent.
        const PATIENCE: f64 = 1.5;
        /// The same for a wrong spin.
        const REACTION: f64 = 0.4;
        /// The fastest turn, in radians per second.
        const FASTEST: f64 = 0.15;
        let world = self.app.world();
        let Attitude(now) = world.get(self.ship).expect("a ship");
        let Rigid(body) = world.get(self.ship).expect("a ship");
        // The horizon turns while the ship flies around the Earth.
        let horizon = now.attitude * DQuat::from(self.around().angles).inverse();
        let error = now.attitude.inverse() * horizon * target;
        // The shorter way, with the sign of our spins.
        let error = -(error * error.w.signum()).to_scaled_axis();
        let spin = (error / PATIENCE + leading).clamp_length_max(FASTEST);
        body.inertia * self.mass() * (spin - now.spin) / REACTION
    }

    /// What the ship offers to the air.
    pub fn airframe(&self) -> &Airframe {
        let Wings(frame) = self.app.world().get(self.ship).expect("wings");
        frame
    }

    /// What the air does to the ship, for these positions of the rudders.
    pub fn load_of_air(&self, controls: AirControls) -> AirLoad {
        let world = self.app.world();
        let frame = self.airframe();
        let Attitude(now) = world.get(self.ship).expect("a ship");
        let states = world.get::<AnimationStates>(self.ship);
        frame.load(&Posture {
            stream: self.around().stream,
            spin: now.spin,
            controls,
            states: &states.map_or_else(Vec::new, AnimationStates::states),
            stopping: DVec3::INFINITY,
            bulk: 0.0,
        })
    }
    // ANCHOR_END: torques

    /// The engines of a group, and how far their levers are open.
    pub fn engines(&self, group: Group) -> impl Iterator<Item = (Engine, f64)> {
        let world = self.app.world();
        let parts = world.get::<Parts>(self.ship).expect("a ship");
        let mut groups = parts
            .iter()
            .filter_map(|part| world.get::<ThrusterGroup>(part));
        let group = groups.find(|members| members.kind == group);
        let members = group.into_iter().flat_map(|group| &group.thrusters);
        members.filter_map(|&member| {
            let Thruster(engine) = world.get(member)?;
            Some((*engine, world.get::<Throttle>(member)?.lever))
        })
    }

    /// The torque of a group of thrusters with full thrust, in N·m.
    fn torque_of(&self, group: Group) -> DVec3 {
        self.engines(group)
            .map(|(engine, _)| engine.torque(engine.force(1.0, 0.0)))
            .sum()
    }

    // ANCHOR: hold
    /// Turns the ship toward an attitude during the next step. The attitude itself may
    /// turn.
    pub fn steer_to(&mut self, target: DQuat, leading: DVec3, step: f64) {
        let world = self.app.world();
        let rudders = *world.get::<Rudders>(self.ship).expect("a ship with wings");
        // The trim stays as it is.
        let mut straight = AirControls::default();
        let trim = AirControl::ElevatorTrim;
        straight.set(trim, rudders.level(trim));
        // What is left to do when all other rudders are straight.
        let still = self.load_of_air(straight).torque;
        let task = self.wanted(target, leading) - still;
        let mut set = rudders.set;
        let mut orders = [(Group::Main, 0.0); 3];
        for (axis, (control, groups)) in HANDS.into_iter().enumerate() {
            // The air is asked what a whole turn of this rudder would do.
            let mut one = straight;
            one.set(control, 1.0);
            let strength = (self.load_of_air(one).torque - still)[axis];
            let level = (task[axis] / strength).clamp(-1.0, 1.0);
            let level = if strength.abs() < 1.0 { 0.0 } else { level };
            set.set(control, level);
            // A rudder needs its time. The thrusters do what it cannot do yet.
            let now = rudders.level(control);
            let soon = now + (level - now).clamp(-step, step);
            let rest = task[axis] - soon * strength;
            let group = groups[usize::from(rest < 0.0)];
            let strongest = self.torque_of(group)[axis].abs();
            orders[axis] = (group, (rest.abs() / strongest).min(1.0));
        }
        let world = self.app.world_mut();
        world
            .get_mut::<Rudders>(self.ship)
            .expect("a ship with wings")
            .set = set;
        let mut state = SystemState::<Helm>::new(world);
        let mut helm = state.get_mut(world).expect("a valid world");
        for (group, level) in orders {
            helm.hold(self.ship, group, level);
        }
    }

    /// Flies for some seconds and turns the ship toward an attitude in the frame of the
    /// horizon, which may change in every step. Ends early if there is none.
    pub fn fly_as(
        &mut self,
        seconds: f64,
        mut target: impl FnMut(&mut Self) -> Option<DQuat>,
    ) {
        const STEP: f64 = 0.1;
        let mut last: Option<DQuat> = None;
        for _ in 0..(seconds / STEP).round() as u32 {
            let Some(target) = target(self) else { break };
            // In a curve the path turns, and the ship has to turn with it.
            let turned = last.map_or(DQuat::IDENTITY, |last| last.inverse() * target);
            last = Some(target);
            let leading = -turned.to_scaled_axis() / STEP;
            self.steer_to(target, leading, STEP);
            advance(self.app.world_mut(), STEP);
        }
    }

    /// The same with a wish.
    pub fn fly(&mut self, seconds: f64, mut wish: impl FnMut(&Self) -> Option<Wish>) {
        self.fly_as(seconds, |flight| {
            wish(flight).map(|wish| flight.along_the_path(wish))
        });
    }
    // ANCHOR_END: hold
}
