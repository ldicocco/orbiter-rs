//! The ball for the attitude: against what it measures, and where its needles lead.
//!
//! Port of: Src/Vessel/ShuttleA/attref.cpp, Src/Vessel/ShuttleA/adictrl.cpp,
//!   Src/Vessel/ShuttleA/adiball.cpp

use bevy::prelude::*;
use orbiter_core::ball::{
    Aim, Angles, Ball, Layout, Yardstick, along_the_orbit, axes, level,
};
use orbiter_core::config::Mistake;
use orbiter_core::glam::{DMat3, DVec2, DVec3};
use orbiter_core::scenario::Notes;

use crate::celestials::Rotation;
use crate::displays::Cockpit;
use crate::radio::Sender;
use crate::turning::Attitude;

// ANCHOR: settings
/// What the pilot has chosen for the ball. C++: `AttitudeReference`, `ADICtrl`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct BallSettings {
    /// The frame.
    pub yardstick: Yardstick,
    /// Where the needles lead.
    pub aim: Aim,
    /// Where the poles of the ball are.
    pub layout: Layout,
    /// What is added to the angles of the ship, and to those of the aim.
    pub offsets: [Angles; 2],
    /// Whether the buttons change the second one, and not the first one.
    pub sets_aim: bool,
    /// Whether the marks at the edge show how the angles change, and not how the ship turns
    /// around its own axes.
    pub shows_change: bool,
}

/// One of the three angles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    /// Around the long axis of the ship.
    Roll,
    /// Up and down.
    Pitch,
    /// To the sides.
    Yaw,
}

impl BallSettings {
    /// Adds an angle to the offset that the pilot is changing.
    /// C++: `ADICtrl::ProcessSwitches`.
    pub fn shift(&mut self, axis: Axis, angle: f64) {
        let mut step = Angles::default();
        match axis {
            Axis::Roll => step.roll = angle,
            Axis::Pitch => step.pitch = angle,
            Axis::Yaw => step.yaw = angle,
        }
        let offset = self.offset();
        *offset = offset.plus(step);
    }

    /// The offset that the pilot is changing.
    pub fn offset(&mut self) -> &mut Angles {
        &mut self.offsets[usize::from(self.sets_aim)]
    }
}
// ANCHOR_END: settings

// ANCHOR: shown
/// What the ball shows at the moment. It follows the ship with some delay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BallView {
    /// How it is turned.
    pub ball: Ball,
    /// How the ship lies, without the delay.
    pub angles: Angles,
    /// The angles of the aim, if there is one.
    pub aim: Option<Angles>,
    /// The two needles, as parts of the radius to the right and up.
    pub needles: DVec2,
    /// Whether the aim is on the side of the ball that the pilot sees.
    pub is_ahead: bool,
    /// How fast the ship turns, in radians per second: up, to the left, and to the left
    /// around its long axis.
    pub rates: DVec3,
}

impl BallView {
    /// How far a needle can go, as a part of the radius of the ball.
    const REACH: f64 = 42.0 / 68.0;

    /// The next view after some seconds. C++: `ADIBall::Redraw2D`.
    pub(super) fn after(
        self,
        seconds: f64,
        settings: &BallSettings,
        [angles, aim]: [Option<Angles>; 2],
        spin: DVec3,
    ) -> Self {
        /// The ball turns by so much in a second, and a needle needs half a second for its
        /// radius.
        const PACE: f64 = 3.0;
        const NEEDLE: f64 = 50.0 / 68.0;
        let angles = angles.unwrap_or(self.angles);
        let ball = Ball {
            angles: self.ball.angles.follow(angles, PACE * seconds),
            layout: settings.layout,
        };
        let (goal, is_ahead) = aim.map_or((DVec2::ZERO, false), |aim| ball.sees(aim));
        let goal = goal.clamp(DVec2::splat(-Self::REACH), DVec2::splat(Self::REACH));
        let most = DVec2::splat(NEEDLE * seconds);
        let rates = if settings.shows_change && seconds > 0.0 {
            // DIVERGES: in the original, the marks jump when an angle passes north.
            let Angles { roll, pitch, yaw } = self.angles.way_to(angles);
            DVec3::new(pitch, -yaw, -roll) / seconds
        } else if settings.shows_change {
            self.rates
        } else {
            spin
        };
        Self {
            ball,
            angles,
            aim,
            needles: self.needles + (goal - self.needles).clamp(-most, most),
            is_ahead,
            rates,
        }
    }
}
// ANCHOR_END: shown

// ANCHOR: measure
impl Cockpit<'_> {
    /// The axes of a frame in space. C++: `AttitudeReference::GetFrameRotMatrix`.
    fn frame(self, yardstick: Yardstick) -> Option<DMat3> {
        let body = self.center(self.ship);
        let motion = || self.motion(self.ship, body?);
        let spin = || self.world.get::<Rotation>(body?).map(|rotation| rotation.0);
        let date = self.clock().date();
        match yardstick {
            Yardstick::Ecliptic => Some(axes(DVec3::X, DVec3::Y)),
            Yardstick::Equator => {
                let equator = DMat3::from_quat(spin()?.equator_at(date).rotation());
                Some(axes(equator.x_axis, equator.y_axis))
            }
            Yardstick::Orbit => {
                let motion = motion()?;
                Some(along_the_orbit(motion.position, motion.velocity))
            }
            Yardstick::Horizon => {
                let pole = spin()?.attitude_at(date) * DVec3::Y;
                Some(level(motion()?.position, pole))
            }
            Yardstick::Receiver(number) => {
                let channel = *self.receivers().get(number)?;
                match self.signal(channel).map(|signal| signal.sender) {
                    // The frame of a port: straight into it, with its upper side above.
                    Some(Sender::Port { port, .. }) => {
                        let port =
                            DMat3::from_quat(self.port_from_here(port)?.rotation);
                        Some(axes(-port.z_axis, port.y_axis))
                    }
                    // DIVERGES: the original knows beacons and landing pads here, but no
                    // runways.
                    Some(sender @ Sender::Station { .. }) => {
                        let (away, _) = self.way_to(sender)?;
                        Some(level(motion()?.position, away))
                    }
                    Some(Sender::Transponder(_)) | None => {
                        Some(axes(DVec3::Z, DVec3::Y))
                    }
                }
            }
        }
    }

    /// The way to a sender, and the velocity of the ship as this one sees it.
    /// C++: `AttitudeReference::PostStep`.
    fn way_to(self, sender: Sender) -> Option<(DVec3, DVec3)> {
        let to = |other| {
            let motion = self.motion(other, self.ship)?;
            Some((motion.position, -motion.velocity))
        };
        match sender {
            Sender::Transponder(ship) => to(ship),
            Sender::Port { ship, port } => {
                let (_, velocity) = to(ship)?;
                Some((self.port_from_here(port)?.origin, velocity))
            }
            Sender::Station { body, .. } => {
                let Rotation(spin) = self.world.get(body)?;
                let place = DVec3::from(sender.station(self)?.place);
                let attitude = spin.attitude_at(self.clock().date());
                let (center, velocity) = to(body)?;
                let of_ground = attitude * spin.velocity_of_ground(place);
                Some((center + attitude * place, velocity - of_ground))
            }
        }
    }

    /// How the ship lies, and where the needles have to lead.
    pub(super) fn attitudes(self, settings: &BallSettings) -> [Option<Angles>; 2] {
        let BallSettings {
            yardstick,
            layout,
            offsets,
            ..
        } = *settings;
        let frame = self.frame(yardstick);
        let angles = frame.zip(self.world.get::<Attitude>(self.ship)).map(
            |(frame, Attitude(turning))| {
                let ship = DMat3::from_quat(turning.attitude);
                layout.angles(frame, ship).plus(offsets[0])
            },
        );
        let toward = |pick: fn((DVec3, DVec3)) -> DVec3| {
            let Yardstick::Receiver(number) = yardstick else {
                return None;
            };
            let sender = self.signal(*self.receivers().get(number)?)?.sender;
            let direction = pick(self.way_to(sender)?).try_normalize()?;
            Some(layout.toward(frame?.transpose() * direction))
        };
        let aim = match settings.aim {
            Aim::Nothing => None,
            Aim::Fixed => Some(Angles::default()),
            Aim::Station => toward(|(way, _)| way),
            Aim::Velocity => toward(|(_, velocity)| velocity),
        };
        [angles, aim.map(|aim| aim.plus(offsets[1]))]
    }
}
// ANCHOR_END: measure

// ANCHOR: notes
impl BallSettings {
    /// Reads `ATTREF 4 2 1` and `ADI_LAYOUT 1`: the frame, the aim and the receiver, and
    /// where the poles are. C++: `ShuttleA::clbkLoadStateEx`.
    pub(crate) fn read(notes: &Notes) -> Result<Self, Mistake> {
        let numbers = notes.read("ATTREF", |line| line.numbers())?;
        let [mode, aim, receiver] = numbers.unwrap_or_default();
        let place = |number: f64| number.max(0.0) as usize;
        let yardstick = match place(mode) {
            4 => Yardstick::Receiver(place(receiver)),
            mode => Yardstick::ALL.get(mode).copied().unwrap_or_default(),
        };
        let layout = match notes.read("ADI_LAYOUT", |line| line.number())? {
            Some(layout) if layout != 0.0 => Layout::Lying,
            _ => Layout::Upright,
        };
        Ok(Self {
            yardstick,
            aim: Aim::ALL.get(place(aim)).copied().unwrap_or_default(),
            layout,
            ..Self::default()
        })
    }

    /// Writes the lines, if the ship has a ball.
    pub(crate) fn write(world: &World, ship: Entity, notes: &mut Notes) {
        let Some(settings) = world.get::<Self>(ship) else {
            return;
        };
        let place = Yardstick::ALL
            .iter()
            .position(|other| *other == settings.yardstick)
            .unwrap_or_default();
        let [mode, receiver] = [place.min(4), place.saturating_sub(4)];
        let aim = Aim::ALL.iter().position(|other| *other == settings.aim);
        let aim = aim.unwrap_or_default();
        notes.set("ATTREF", format_args!("{mode} {aim} {receiver}"));
        let layout = u8::from(settings.layout == Layout::Lying);
        notes.set("ADI_LAYOUT", layout);
    }
}
// ANCHOR_END: notes

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use orbiter_core::glam::DQuat;

    use super::*;
    use crate::bases::tests::{airfield, notes, tune};
    use crate::docking::tests::glider;

    /// Turns a ship so that it looks in a direction, with another one above it.
    fn look(world: &mut World, ship: Entity, ahead: DVec3, up: DVec3) {
        let ahead = ahead.normalize();
        let up = ahead.cross(up).cross(ahead).normalize();
        let attitude = DQuat::from_mat3(&axes(ahead, up));
        let mut turning = world.get_mut::<Attitude>(ship).expect("an attitude");
        turning.0.attitude = attitude;
    }

    fn near(angles: Option<Angles>, expected: [f64; 3]) {
        let Angles { roll, pitch, yaw } = angles.expect("angles");
        for (angle, expected) in [roll, pitch, yaw].into_iter().zip(expected) {
            let error = (angle - expected.to_radians() + PI).rem_euclid(2.0 * PI) - PI;
            assert!(error.abs() < 1e-9, "{angles:?}, not {expected:?}");
        }
    }

    // ANCHOR: test_orbit
    #[test]
    fn a_ship_along_its_orbit_shows_zero() {
        let (mut app, planet, ship) = glider();
        let world = app.world_mut();
        let motion = Cockpit { world, ship }.motion(ship, planet);
        let motion = motion.expect("an orbit");
        let settings = BallSettings {
            yardstick: Yardstick::Orbit,
            ..BallSettings::default()
        };
        let measure = |world: &World, layout| {
            let settings = BallSettings { layout, ..settings };
            Cockpit { world, ship }.attitudes(&settings)[0]
        };
        look(world, ship, motion.velocity, motion.position);
        for layout in [Layout::Upright, Layout::Lying] {
            near(measure(world, layout), [0.0; 3]);
        }
        // The nose 30° higher, and then backward with the head below.
        let climb = motion.velocity.normalize() * 30_f64.to_radians().cos()
            + motion.position.normalize() * 30_f64.to_radians().sin();
        look(world, ship, climb, motion.position);
        for layout in [Layout::Upright, Layout::Lying] {
            near(measure(world, layout), [0.0, 30.0, 0.0]);
        }
        look(world, ship, -motion.velocity, -motion.position);
        near(measure(world, Layout::Upright), [180.0, 0.0, 180.0]);
        near(measure(world, Layout::Lying), [0.0, 180.0, 0.0]);
    }
    // ANCHOR_END: test_orbit

    #[test]
    fn the_ball_over_the_ground_agrees_with_the_horizon() {
        let (mut app, _, ship) = airfield(9.0);
        let world = app.world_mut();
        let settings = BallSettings {
            yardstick: Yardstick::Horizon,
            ..BallSettings::default()
        };
        for turn in [[0.3, 0.2, 0.1], [2.5, -0.7, 1.4], [-1.2, 1.1, -2.9]] {
            let [yaw, pitch, roll] = turn;
            let turn = DQuat::from_rotation_y(yaw)
                * DQuat::from_rotation_x(pitch)
                * DQuat::from_rotation_z(roll);
            let mut turning = world.get_mut::<Attitude>(ship).expect("an attitude");
            turning.0.attitude *= turn;
            crate::air::look_around(world);
            let cockpit = Cockpit { world, ship };
            let angles = cockpit.nearby().expect("the ground").angles;
            let expected = [angles.bank, angles.pitch, angles.heading];
            let expected = expected.map(f64::to_degrees);
            near(cockpit.attitudes(&settings)[0], expected);
        }
    }

    #[test]
    fn needles_lead_to_a_station() {
        let (mut app, _, ship) = airfield(9.0);
        let world = app.world_mut();
        tune(world, ship, &[112.7, 134.2]);
        for receiver in [0, 1] {
            let settings = BallSettings {
                yardstick: Yardstick::Receiver(receiver),
                aim: Aim::Station,
                ..BallSettings::default()
            };
            let cockpit = Cockpit { world, ship };
            let channel = cockpit.receivers()[receiver];
            let sender = cockpit.signal(channel).expect("a signal").sender;
            let (way, velocity) = cockpit.way_to(sender).expect("a way");
            assert!((8e3..13e3).contains(&way.length()), "{way}");
            // The ground below the ship moves with the planet, and so does the station.
            assert!((velocity.length() - 150.0).abs() < 0.5, "{velocity}");
            let see = |world: &World| {
                let cockpit = Cockpit { world, ship };
                let attitudes = cockpit.attitudes(&settings);
                let still = BallView::default();
                still.after(1e3, &settings, attitudes, DVec3::ZERO)
            };
            look(world, ship, way, DVec3::Y);
            let view = see(world);
            assert!(view.is_ahead && view.needles.length() < 1e-9, "{view:?}");
            look(world, ship, -way, DVec3::Y);
            assert!(!see(world).is_ahead);
            // A little to the left of the station: the needle for the sides goes to the
            // right.
            let mut turning = world.get_mut::<Attitude>(ship).expect("an attitude");
            turning.0.attitude *= DQuat::from_rotation_y(PI - 0.2);
            let view = see(world);
            assert!(view.is_ahead && view.needles.length() > 0.15, "{view:?}");
        }
    }

    #[test]
    fn a_ball_needs_time() {
        let settings = BallSettings::default();
        let goal = Angles {
            pitch: 1.0,
            ..Angles::default()
        };
        let after = |view: BallView, seconds| {
            view.after(seconds, &settings, [Some(goal), None], DVec3::ZERO)
        };
        let first = after(BallView::default(), 0.1);
        assert!((first.ball.angles.pitch - 0.3).abs() < 1e-9, "{first:?}");
        assert_eq!(first.angles, goal);
        assert_eq!(after(first, 10.0).ball.angles, goal);
    }

    #[test]
    fn a_scenario_keeps_the_ball() {
        let lines = "ATTREF 4 2 1\nADI_LAYOUT 1";
        let settings = BallSettings::read(&notes(lines)).expect("numbers");
        let expected = BallSettings {
            yardstick: Yardstick::Receiver(1),
            aim: Aim::Station,
            layout: Layout::Lying,
            ..BallSettings::default()
        };
        assert_eq!(settings, expected);
        let mut world = World::new();
        let ship = world.spawn(settings).id();
        let mut written = Notes::default();
        BallSettings::write(&world, ship, &mut written);
        assert_eq!(written.get("ATTREF"), Some("4 2 1"));
        assert_eq!(BallSettings::read(&written).expect("numbers"), expected);
        let nothing = BallSettings::read(&Notes::default()).expect("nothing");
        assert_eq!(nothing, BallSettings::default());
    }
}
