//! What the instruments of a panel measure.
//!
//! Port of: Src/Vessel/Common/Instrument.cpp, Src/Vessel/DeltaGlider/FailureSubsys.cpp

use bevy::prelude::*;
use orbiter_core::aerodynamics::AirControl;
use orbiter_core::ball::{Aim, Yardstick};
use orbiter_core::damage::Damage;
use orbiter_core::elements::Orbit;
use orbiter_core::engine::Engine;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::hud::Mode;
use orbiter_core::lamps::Lamp;
use orbiter_core::mfd::hsi::GLIDE;
use orbiter_core::panel::{Dials, Guidance};
use orbiter_core::ships::atlantis::ARM;
use orbiter_core::stations::Kind;
use orbiter_core::vessel::{Device, Group};

use super::{Act, BallSettings, BallView, Hand};
use crate::air::Rudders;
use crate::air_pilot::{self, AirPilot};
use crate::animations::{AnimationStates, Progress, Switches};
use crate::autopilots::{Autopilot, Program};
use crate::bay::{BayPanel, BaySwitch, Position};
use crate::cabin::LifeSupport;
use crate::cargo::Clamps;
use crate::cockpit_light::{CockpitLight, Dimmer, Flood};
use crate::damage::Fragile;
use crate::displays::Cockpit;
use crate::feet::Brakes;
use crate::hud::HeadUp;
use crate::lamps::Lamps;
use crate::orders::Toggle;
use crate::pilot::{Control, Lever, SmallThrusters, Wheel};
use crate::pods::Pods;
use crate::turning::{Attitude, Rigid};
use crate::vessels::{Parts, Tank, Throttle, Thruster, ThrusterGroup};

// ANCHOR: reading
/// Something that a part of a panel can show, as a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reading {
    /// For a switch with a spring: 1 while a hand does the first thing of its element, −1
    /// while it does the second one, and 0 in between.
    Hand,
    /// 1 while a hand on the panel raises a lever that springs back, −1 while it lowers it.
    Push(Lever),
    /// Where something is that opens, or where it is going, from 0 to 1.
    Goal(Device),
    /// 1 for a switch of something that is open or opening, and otherwise −1.
    Put(Device),
    /// How far something is on a part of its way: 0 before the first state, 1 after the
    /// second one, and between them what lies between.
    Way(Device, [f64; 2]),
    /// 0 for closed and 1 for open. In between, it changes from 2 to 0 so often per second.
    Blink(Device, f64),
    /// 1 for a switch that is on, and otherwise −1.
    On(Toggle),
    /// 1 for the light for docking, −1 for that for landing, 0 for none.
    SearchLight,
    /// What an engine does, from 0 to 1, or to −1 for one that brakes.
    Engine(Lever, usize),
    /// Where the main lever of an engine is on its way, from 0 for full braking to 1 for
    /// full thrust. At a third the engine is off.
    Handle(usize),
    /// The trim, from −1 to 1.
    Trim,
    /// How far the wheel for the trim is from one tooth to the next, from 0 to 1. Between
    /// the ends of the trim it turns by 40 teeth.
    Tooth,
    /// How hard a wheel brakes, from 0 to 1.
    Brake(Wheel),
    /// 0 for small thrusters that are off, 1 for those that turn, 2 for those that move.
    Thrusters,
    /// 0 for rudders that do not listen, 1 for an elevator that does, 2 for all.
    Rudders,
    /// The same for the dial in the virtual cockpit: 0 for none, 1 for all, 2 for the
    /// elevator.
    RudderDial,
    /// 1 for a program that is on.
    Program(Program),
    /// 1 for something that the autopilot for the atmosphere holds.
    Follows(air_pilot::Goal),
    /// A letter of its number for this, counted from the left: a digit, 10 for a point, 11
    /// to 13 for thousands, millions and billions, and 14 for an empty place.
    Letter(air_pilot::Goal, usize),
    /// 1 for the mode of the head-up display.
    HeadUp(Mode),
    /// 1 for a ship that is docked. In the first seconds, it blinks.
    Docked,
    /// Changes from 1 to 0 while something is wrong.
    Warning,
    /// How full a tank is, from 0 to 1.
    Tank(usize),
    /// 1 for a white lamp above the pilot, −1 for a red one, 0 for none.
    Flood,
    /// How far the knob of a light is turned, from 0 to 1.
    Dimmer(Dimmer),
    /// 0 for something that is closed, 1 if it is open, 2 in between.
    Stage(Device),
    /// How a switch for the payload bay stands: 0 for up, 0.5 for the middle, 1 for down.
    Bay(BaySwitch),
    /// What leaves an engine, in kg/s.
    Flow(Group, usize),
    /// What leaves a tank, in kg/s.
    Drain(usize),
    /// The angle to which a pod has to turn, as a part of its whole way.
    Wish(usize),
    /// 1 while the pods are on their way to this angle in degrees.
    Turning(u8),
    /// A place where a load can hang: 0 if it is locked, 1 if it can be let go, 2 if there
    /// is none.
    Hold(usize),
    /// The position of the dial for the frame of the ball, and of that for its aim.
    Yardstick,
    /// See [`Reading::Yardstick`].
    Aim,
    /// How far the ship leans on the ball, in radians.
    Roll,
    /// How far a needle of the ball is away from the middle, as a part of its radius: the
    /// first one to the right, the second one up.
    Needle(usize),
    /// 0 without an aim, 1 for one on the side that the pilot sees, 2 for one behind.
    Flag,
    /// How fast the ship turns, from −1 to 1 at 10.25° in a second or more: up, to the
    /// left, and with the left wing up.
    Rate(usize),
    /// How the climb becomes faster: the root of the change in m/s², at most that of 40.
    Lift,
}
// ANCHOR_END: reading

// ANCHOR: dashboard
/// What the instruments of a ship remember between two pictures.
#[derive(Component, Clone, Debug, Default)]
pub struct Dashboard {
    /// The course on the compass. C++: `InstrHSI::crs`.
    course: f64,
    /// What the ship had lost at the last look, and whether somebody has to be warned.
    /// C++: `FailureSubsystem::bMWSActive`.
    damage: Option<Damage>,
    is_warning: bool,
    /// Since when the ship is docked, in seconds of the simulation.
    docked: Option<f64>,
    /// What was measured at the last look.
    last: Option<Measure>,
    /// How fast the turn changes, in rad/s².
    acceleration: DVec3,
    /// How much leaves the tanks, in kg/s.
    pub(super) flows: Vec<f64>,
    /// How much faster the ship climbs with each second, in m/s².
    lift: f64,
    /// What the ball shows, and since when.
    pub(super) ball: BallView,
    seen: Option<f64>,
    /// The hand on the panel.
    pub(super) hand: Option<Hand>,
}

/// Something of which the instruments show the change.
#[derive(Clone, Debug)]
struct Measure {
    time: f64,
    spin: DVec3,
    climb: f64,
    contents: Vec<f64>,
}

impl Dashboard {
    /// Silences the warning. C++: `FailureSubsystem::MWSReset`.
    pub fn silence(&mut self) {
        self.is_warning = false;
    }

    /// Turns the course on the compass. C++: `InstrHSI::SetCrs`.
    pub(crate) fn set_course(&mut self, course: f64) {
        self.course = course;
    }

    /// Whether something is wrong that the pilot has not confirmed yet.
    pub fn is_warning(&self) -> bool {
        self.is_warning
    }

    /// Looks at the ship again.
    fn look(&mut self, cockpit: Cockpit) {
        /// Shorter differences say more about rounding than about the ship.
        const SHORTEST: f64 = 0.05;
        let time = cockpit.clock().now();
        if let Some((_, Some(course))) = cockpit.guide() {
            self.course = course;
        }
        let damage = cockpit.part::<Fragile>().map(|fragile| fragile.damage);
        self.is_warning |= self.damage.is_some() && self.damage != damage;
        self.damage = damage;
        self.docked = cockpit.is_docked().then(|| self.docked.unwrap_or(time));
        if let Some(settings) = cockpit.part::<BallSettings>() {
            // At first, and when the time has jumped back, the ball does not need any time.
            let passed = self.seen.map(|seen| time - seen);
            let passed = passed.filter(|passed| *passed >= 0.0);
            self.ball = self.ball.after(
                passed.unwrap_or(f64::INFINITY),
                settings,
                cockpit.attitudes(settings),
                cockpit.spin(),
            );
            self.seen = Some(time);
        }

        let now = Measure {
            time,
            spin: cockpit.spin(),
            climb: cockpit.nearby().map_or(0.0, |around| around.velocity.y),
            contents: cockpit.tanks().map(|(_, tank)| tank.contents).collect(),
        };
        let Some(last) = &self.last else {
            self.flows = vec![0.0; now.contents.len()];
            self.last = Some(now);
            return;
        };
        let passed = time - last.time;
        if (0.0..SHORTEST).contains(&passed) {
            return;
        }
        // The time can also have jumped back.
        if passed > 0.0 {
            self.acceleration = (now.spin - last.spin) / passed;
            self.lift = (now.climb - last.climb) / passed;
            let pairs = last.contents.iter().zip(&now.contents);
            self.flows = pairs.map(|(old, new)| (old - new) / passed).collect();
        }
        self.last = Some(now);
    }
}
// ANCHOR_END: dashboard

/// The number of a position of a dial.
fn position<T: PartialEq>(positions: &[T], now: T) -> f64 {
    let place = positions.iter().position(|other| *other == now);
    place.unwrap_or_default() as f64
}

/// Lets the instruments look at their ship. They need this once for each picture.
pub fn refresh(world: &mut World, ship: Entity) {
    let Some(mut dashboard) = world.get::<Dashboard>(ship).cloned() else {
        return;
    };
    dashboard.look(Cockpit { world, ship });
    world.entity_mut(ship).insert(dashboard);
}

/// What the instruments read. They look at the world and do not change it.
impl<'w> Cockpit<'w> {
    pub(super) fn part<C: Component>(self) -> Option<&'w C> {
        self.world.get(self.ship)
    }

    pub(super) fn dashboard(self) -> Option<&'w Dashboard> {
        self.part()
    }

    pub(super) fn parts(self) -> impl Iterator<Item = Entity> + 'w {
        self.part::<Parts>().into_iter().flat_map(Parts::iter)
    }

    pub(super) fn tanks(self) -> impl Iterator<Item = (Entity, &'w Tank)> {
        self.parts()
            .filter_map(move |part| Some((part, self.world.get::<Tank>(part)?)))
    }

    fn spin(self) -> DVec3 {
        self.part::<Attitude>()
            .map_or(DVec3::ZERO, |attitude| attitude.0.spin)
    }

    fn is_docked(self) -> bool {
        let mut parts = self.parts();
        parts.any(|part| self.docked_to(part).is_some())
    }

    /// The engines of a group, and what each of them does, from 0 to 1.
    pub(super) fn engines(
        self,
        group: Group,
    ) -> impl Iterator<Item = (&'w Engine, f64)> {
        let mut groups = self
            .parts()
            .filter_map(|part| self.world.get::<ThrusterGroup>(part));
        let members = groups.find(|members| members.kind == group);
        let engines = members.into_iter().flat_map(|members| &members.thrusters);
        engines.filter_map(move |&engine| {
            let Thruster(design) = self.world.get(engine)?;
            Some((design, self.world.get::<Throttle>(engine)?.level))
        })
    }

    /// What one engine of a group does, from 0 to 1.
    fn level(self, group: Group, engine: usize) -> f64 {
        self.engines(group)
            .nth(engine)
            .map_or(0.0, |(_, level)| level)
    }

    /// Something about the way of a pod.
    fn pods(self, number: usize, read: impl Fn(&Progress) -> f64) -> f64 {
        let pod = self.part::<Pods>().and_then(|pods| pods.0.get(number));
        let states = self.part::<AnimationStates>();
        let progress = pod
            .zip(states)
            .and_then(|(pod, states)| states.0.get(pod.animation));
        progress.map_or(0.0, read)
    }

    /// How something moves that can be opened.
    fn door(self, device: Device) -> Option<&'w Progress> {
        let switches = &self.part::<Switches>()?.0;
        let switch = switches.iter().find(|switch| switch.device == device)?;
        self.part::<AnimationStates>()?.0.get(switch.animation)
    }

    // ANCHOR: read
    /// What a part of an element shows at the moment. The number of the element counts
    /// only for a switch with a spring.
    pub fn read(self, reading: Reading, element: usize) -> f64 {
        let time = self.clock().now();
        let blinks = |hertz: f64| (time * hertz).fract() < 0.5;
        let truth = |is_so: bool| if is_so { 1.0 } else { -1.0 };
        match reading {
            Reading::Hand => {
                let hand = self
                    .dashboard()
                    .and_then(|dashboard| dashboard.hand.as_ref());
                match hand.filter(|hand| hand.element == element).map(Hand::first) {
                    Some(0) => 1.0,
                    Some(_) => -1.0,
                    None => 0.0,
                }
            }
            Reading::Push(lever) => {
                let hand = self
                    .dashboard()
                    .and_then(|dashboard| dashboard.hand.as_ref());
                let does =
                    |control| hand.is_some_and(|hand| hand.does(Act::Hold(control)));
                f64::from(does(Control::Raise(lever)))
                    - f64::from(does(Control::Lower(lever)))
            }
            Reading::Goal(device) => self.door(device).map_or(0.0, |door| door.bound()),
            Reading::Put(device) => {
                truth(self.door(device).is_some_and(|door| door.bound() > 0.0))
            }
            Reading::Way(device, [from, to]) => self.door(device).map_or(0.0, |door| {
                ((door.state - from) / (to - from)).clamp(0.0, 1.0)
            }),
            Reading::Blink(device, hertz) => match self.door(device) {
                Some(door) if door.speed != 0.0 => 2.0 * f64::from(blinks(hertz)),
                Some(door) => door.state.round(),
                None => 0.0,
            },
            Reading::On(toggle) => truth(self.is_on(toggle)),
            Reading::SearchLight => {
                f64::from(self.is_lit(Lamp::Docking))
                    - f64::from(self.is_lit(Lamp::Landing))
            }
            Reading::Engine(Lever::Main, engine) => {
                self.level(Group::Main, engine) - self.level(Group::Retro, engine)
            }
            Reading::Handle(engine) => {
                match self.read(Reading::Engine(Lever::Main, engine), element) {
                    level if level > 0.0 => (1.0 + 2.0 * level) / 3.0,
                    level => (1.0 + level) / 3.0,
                }
            }
            Reading::Engine(Lever::Hover, engine) => self.level(Group::Hover, engine),
            Reading::Engine(Lever::Ramjet, engine) => self.level(Group::Ramjet, engine),
            Reading::Engine(Lever::Pods, engine) => self.level(Group::Pods, engine),
            Reading::Engine(Lever::Tilt(_), pod) => self.pods(pod, |now| now.state),
            Reading::Engine(Lever::Joint(joint), _) => {
                let states = self.part::<AnimationStates>();
                let now = states.and_then(|states| states.0.get(ARM[joint as usize]));
                now.map_or(0.0, |now| now.state)
            }
            Reading::Trim | Reading::Engine(Lever::Trim, _) => {
                let trim = |rudders: &Rudders| rudders.level(AirControl::ElevatorTrim);
                self.part::<Rudders>().map_or(0.0, trim)
            }
            Reading::Tooth => {
                let trim = self.read(Reading::Trim, element);
                (20.0 * (1.0 - trim)).fract()
            }
            Reading::Brake(wheel) => self
                .part::<Brakes>()
                .map_or(0.0, |brakes| brakes.level(wheel)),
            Reading::Thrusters => match self.part::<SmallThrusters>() {
                None | Some(SmallThrusters::Off) => 0.0,
                Some(SmallThrusters::Turn) => 1.0,
                Some(SmallThrusters::Move) => 2.0,
            },
            Reading::Rudders => {
                match self.part::<Rudders>().map(|rudders| rudders.listening) {
                    None | Some([false, false, false]) => 0.0,
                    Some([true, false, false]) => 1.0,
                    Some(_) => 2.0,
                }
            }
            Reading::RudderDial => match self.read(Reading::Rudders, element) {
                1.0 => 2.0,
                2.0 => 1.0,
                _ => 0.0,
            },
            Reading::Program(program) => {
                let autopilot = self.part::<Autopilot>();
                f64::from(autopilot.is_some_and(|autopilot| autopilot.is_on(program)))
            }
            Reading::Follows(goal) => {
                let pilot = self.part::<AirPilot>();
                f64::from(pilot.is_some_and(|pilot| pilot.is_on(goal)))
            }
            Reading::Letter(goal, place) => {
                /// What the picture has besides digits.
                const OTHERS: [char; 4] = ['.', 'k', 'M', 'G'];
                let text = self.part().map(|pilot: &AirPilot| pilot.text(goal));
                let letter = text.and_then(|text| text.chars().nth(place));
                let number = letter.and_then(|letter| {
                    let other = || OTHERS.iter().position(|other| *other == letter);
                    let digit = letter.to_digit(10).map(|digit| digit as usize);
                    digit.or_else(|| Some(10 + other()?))
                });
                number.unwrap_or(14) as f64
            }
            Reading::HeadUp(mode) => {
                let display = self.world.get_resource::<HeadUp>();
                f64::from(
                    display
                        .is_some_and(|display| display.is_on && display.mode == mode),
                )
            }
            Reading::Docked => {
                /// For so many seconds, everybody shall see that it is new.
                const NEW: f64 = 10.0;
                let since = self.dashboard().and_then(|dashboard| dashboard.docked);
                f64::from(since.is_some_and(|since| time - since > NEW || blinks(1.7)))
            }
            Reading::Warning => {
                let is_warning = self.dashboard().is_some_and(Dashboard::is_warning);
                f64::from(is_warning && blinks(1.0))
            }
            Reading::Tank(number) => {
                let tank = self.tanks().nth(number);
                tank.map_or(0.0, |(_, tank)| tank.contents / tank.capacity.max(1.0))
            }
            Reading::Flood => match self.light().lamp {
                Some(Flood::White) => 1.0,
                None => 0.0,
                Some(Flood::Red) => -1.0,
            },
            Reading::Dimmer(dimmer) => self.light().level(dimmer),
            Reading::Stage(device) => match self.door(device) {
                Some(door) if door.rests_at(1.0) => 1.0,
                Some(door) if !door.rests_at(0.0) => 2.0,
                _ => 0.0,
            },
            Reading::Bay(switch) => {
                let panel = self.part::<BayPanel>().copied().unwrap_or_default();
                match panel.position(switch) {
                    Position::Up => 0.0,
                    Position::Middle => 0.5,
                    Position::Down => 1.0,
                }
            }
            Reading::Flow(group, engine) => {
                let engine = self.engines(group).nth(engine);
                engine.map_or(0.0, |(engine, level)| engine.flow(level))
            }
            Reading::Drain(tank) => {
                let flows = self.dashboard().map(|dashboard| &dashboard.flows);
                flows
                    .and_then(|flows| flows.get(tank))
                    .map_or(0.0, |flow| *flow)
            }
            Reading::Wish(pod) => self.pods(pod, Progress::bound),
            Reading::Turning(degrees) => {
                let goal = f64::from(degrees) / 180.0;
                let pods = [0, 1].map(|pod| {
                    [Progress::bound, |pod: &Progress| pod.state]
                        .map(|read| self.pods(pod, read))
                });
                let is_near = |state: f64| (state - goal).abs() < 1e-6;
                let is_wanted = pods.iter().all(|[bound, _]| is_near(*bound));
                let is_there = pods.iter().all(|[_, state]| is_near(*state));
                f64::from(is_wanted && !is_there)
            }
            Reading::Hold(number) => {
                let hold = self.holds(self.ship).nth(number);
                match hold.and_then(|hold| self.load_at(hold)) {
                    Some(_) => f64::from(self.is_on(Toggle::Clamps)),
                    None => 2.0,
                }
            }
            Reading::Yardstick => {
                position(&Yardstick::ALL, self.ball_settings().yardstick)
            }
            Reading::Aim => position(&Aim::ALL, self.ball_settings().aim),
            Reading::Roll => self.ball().ball.angles.roll,
            Reading::Needle(axis) => self.ball().needles[axis],
            Reading::Flag => match self.ball() {
                BallView { aim: None, .. } => 0.0,
                BallView { is_ahead: true, .. } => 1.0,
                BallView { .. } => 2.0,
            },
            Reading::Rate(axis) => {
                /// Where the marks end, in degrees per second.
                const MOST: f64 = 41.0 / 4.0;
                (self.ball().rates[axis].to_degrees() / MOST).clamp(-1.0, 1.0)
            }
            Reading::Lift => {
                let lift = self.dashboard().map_or(0.0, |dashboard| dashboard.lift);
                lift.abs().min(40.0).sqrt().copysign(lift)
            }
        }
    }
    // ANCHOR_END: read

    fn light(self) -> CockpitLight {
        self.part().copied().unwrap_or_default()
    }

    pub(super) fn ball_settings(self) -> BallSettings {
        self.part().copied().unwrap_or_default()
    }

    pub(super) fn ball(self) -> BallView {
        self.dashboard()
            .map_or_else(BallView::default, |dashboard| dashboard.ball)
    }

    /// Whether a switch is on.
    fn is_on(self, toggle: Toggle) -> bool {
        match toggle {
            Toggle::Lamp(lamp) => self.is_lit(lamp),
            Toggle::Valve(number) => {
                let valves = self.part::<LifeSupport>().map(|life| &life.cabin.valves);
                valves.and_then(|valves| valves.get(number)) == Some(&true)
            }
            Toggle::Labels => self.light().labels,
            Toggle::Clamps => {
                self.part::<Clamps>().is_some_and(|clamps| clamps.is_armed)
            }
            Toggle::AimOffset => self.ball_settings().sets_aim,
            Toggle::AngleRates => self.ball_settings().shows_change,
        }
    }

    fn is_lit(self, lamp: Lamp) -> bool {
        self.part::<Lamps>()
            .is_some_and(|lamps| lamps.lit.contains(&lamp))
    }

    // ANCHOR: dials
    /// The station that the first receiver hears, and the course to it if it is a runway.
    fn guide(self) -> Option<(Place, Option<f64>)> {
        let channel = *self.receivers().first()?;
        let station = self.signal(channel)?.sender.station(self)?;
        match station.kind {
            Kind::Beacon(_) => Some((station.place, None)),
            Kind::Runway { course, .. } => Some((station.place, Some(course))),
            _ => None,
        }
    }

    /// What the drawn instruments show.
    pub fn dials(self) -> Dials {
        let empty = Dashboard::default();
        let dashboard = self.dashboard().unwrap_or(&empty);
        let spin = self.spin();
        let torque = self.part::<Rigid>().map_or(DVec3::ZERO, |body| {
            // DIVERGES: the original shows the torque with which it computes. Here it
            // is the one that explains the turn, whatever its reason was.
            let free = body.0.angular_acceleration(DVec3::ZERO, spin);
            let mass = self.mass(self.ship).unwrap_or_default();
            (dashboard.acceleration - free) * body.0.inertia * mass
        });
        let turning = Dials {
            spin,
            acceleration: dashboard.acceleration,
            torque,
            course: dashboard.course,
            ball: dashboard.ball.ball,
            ..Dials::default()
        };
        let Some(around) = self.nearby() else {
            return turning;
        };
        let guidance = self.guide().and_then(|(place, runway)| {
            let fix = self.fix(place)?;
            let course = runway.unwrap_or(dashboard.course);
            Some(Guidance {
                bearing: fix.bearing,
                deviation: fix.deviation(course),
                slope: runway
                    .map(|_| fix.slope(course, around.height()) - GLIDE.to_radians()),
            })
        });
        // The highest, the lowest and the fastest place of the orbit.
        let orbit = self.center(self.ship).and_then(|body| {
            let motion = self.motion(self.ship, body)?;
            let orbit = Orbit::from_state(motion, self.mu(body)?);
            Some((orbit, self.radius(body)?))
        });
        let apsides = orbit.map(|(orbit, radius)| {
            let high = orbit.apoapsis_distance().unwrap_or(f64::INFINITY);
            [orbit.periapsis_distance(), high].map(|distance| distance - radius)
        });
        let most_climb = orbit.map(|(orbit, _)| {
            orbit.elements.eccentricity * (orbit.mu / orbit.semi_latus_rectum).sqrt()
        });
        let [load, most_load] = self.wing_load().unwrap_or([0.0, 1.0]);
        Dials {
            pitch: around.angles.pitch,
            heading: around.angles.heading,
            bank: around.angles.bank,
            altitude: around.height(),
            speed: around.speed(),
            attack: around.stream.shown_angle_of_attack(),
            load,
            most_load,
            climb: around.velocity.y,
            ground_speed: around.velocity.length(),
            apsides,
            most_climb,
            guidance,
            ..turning
        }
    }
    // ANCHOR_END: dials
}
