//! A Delta-glider without engines on its way to a runway, from the end of the entry
//! until it stands.

use std::f64::consts::{PI, TAU};

use orbiter_core::aerodynamics::{AirControls, Posture, Stream};
use orbiter_core::attitude::Leveled;
use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::radio::Channel;
use orbiter_core::stations::{Fix, Kind, Station};
use orbiter_core::vessel::Device;
use orbiter_sim::animations::{AnimationStates, Turn, operate};
use orbiter_sim::feet::Brakes;
use orbiter_sim::pilot::Wheel;
use orbiter_sim::radio::Stations;

use crate::flight::Flight;
use crate::path::density;
use crate::steering::Wish;

// ANCHOR: plan
/// The pressure of the air at which the glider comes down, ½ϱv², in Pa for each ton of
/// its mass. A heavy ship has to fly faster.
const PRESSURE: f64 = 850.0;
/// The radius of the last curve, in meters.
const CURVE: f64 = 5.5e3;
/// Where the curve ends, in meters before the runway.
pub const GATE: f64 = 14e3;
/// Where the steep path leads to, in meters before the runway, and its angle in degrees.
pub const STEEP: [f64; 2] = [2e3, 20.0];
/// The same for the flat path. It leads to a place behind the beginning of the runway.
pub const FLAT: [f64; 2] = [-671.0, 1.5];
/// How far the glider comes for a meter of energy, with the air brakes half open.
const RATIO: f64 = 2.4;
/// A meter in a curve costs as much as so many meters straight ahead.
const EXTRA: f64 = 1.3;
// ANCHOR_END: plan

/// The height of the glider's middle when its wheels touch the ground, in meters.
const WHEELS: f64 = 2.6;
/// The numbers of the gear and of the air brakes in the list of the ship's animations.
const GEAR: usize = 0;
const AIR_BRAKES: usize = 2;

// ANCHOR: spot
/// Where a ship is, seen from the beginning of a runway.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// How far it is before the runway, in meters. Negative behind the beginning.
    pub ahead: f64,
    /// How far it is on the right side of the axis, in meters.
    pub aside: f64,
}

impl Spot {
    /// What the distance, the direction, and the course of the runway say together.
    pub fn new(fix: Fix, course: f64) -> Self {
        let (sine, cosine) = (fix.bearing - course).sin_cos();
        Self {
            ahead: fix.distance * cosine,
            aside: -fix.distance * sine,
        }
    }
}
// ANCHOR_END: spot

/// To which side a curve goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// To the left.
    Left,
    /// To the right.
    Right,
}

impl Side {
    /// 1 for the right side, and −1 for the left one.
    fn sign(self) -> f64 {
        match self {
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }
}

// ANCHOR: way
/// The way to the axis of the runway: straight ahead, and then a curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// The direction of the first part. The course of the runway is zero.
    pub heading: f64,
    /// Its length, in meters.
    pub straight: f64,
    /// The angle of the curve.
    pub turn: f64,
}

impl Way {
    /// The way that ends with a curve to this side.
    pub fn new(spot: Spot, side: Side) -> Self {
        let sign = side.sign();
        // The middle of the curve as the ship sees it: how far ahead, and how far to
        // the right.
        let middle = DVec2::new(spot.ahead - GATE, sign * CURVE - spot.aside);
        let distance = middle.length().max(CURVE);
        let heading = middle.y.atan2(middle.x) - sign * (CURVE / distance).asin();
        Self {
            heading,
            straight: (distance * distance - CURVE * CURVE).sqrt(),
            turn: (-sign * heading).rem_euclid(TAU),
        }
    }

    /// How far it is to the beginning of the runway, in meters.
    pub fn length(self) -> f64 {
        self.straight + CURVE * self.turn + GATE
    }
}
// ANCHOR_END: way

// ANCHOR: profile
/// The height for a place before the runway, and how steep the path is there: first the
/// steep line, then a parabola that touches both, then the flat one.
pub fn profile(ahead: f64) -> [f64; 2] {
    /// So far before and behind the corner the parabola reaches, in meters.
    const ROUND: f64 = 700.0;
    let [[steep_end, steep], [flat_end, flat]] =
        [STEEP, FLAT].map(|[end, degrees]| [end, degrees.to_radians().tan()]);
    let corner = (steep_end * steep - flat_end * flat) / (steep - flat);
    let low = (ahead - flat_end) * flat;
    match ahead - corner + ROUND {
        ..0.0 => [low, flat],
        over if over < 2.0 * ROUND => {
            let bend = (steep - flat) / (2.0 * ROUND);
            [low + bend * over * over / 2.0, flat + bend * over]
        }
        _ => [(ahead - steep_end) * steep, steep],
    }
}
// ANCHOR_END: profile

// ANCHOR: energy
/// The height at which a glider with this energy has this pressure at its wings. Energy
/// is a height, too: the one that the ship would reach if it gave all its speed for it.
pub fn height_for(energy: f64, pressure: f64) -> f64 {
    let [mut low, mut high] = [0.0, energy.max(0.0)];
    for _ in 0..30 {
        let middle = (low + high) / 2.0;
        let motion = pressure / density(middle) / STANDARD_GRAVITY;
        if middle + motion > energy {
            high = middle;
        } else {
            low = middle;
        }
    }
    (low + high) / 2.0
}
// ANCHOR_END: energy

/// The parts of an approach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// To the curve, and around it.
    Curve,
    /// Down along the axis of the runway.
    Glide,
    /// The last meters.
    Flare,
    /// On the wheels.
    Roll,
}

/// How a path shall bend: accelerations to the right and upward, in m/s².
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bend {
    /// To the right.
    pub right: f64,
    /// Upward.
    pub up: f64,
}

impl Flight {
    /// All transmitters on the ground of this planet that use a channel.
    pub fn stations(&self, channel: Channel) -> Vec<Station> {
        let cockpit = self.cockpit();
        let body = cockpit.center(self.ship);
        let stations = body.and_then(|body| cockpit.world.get::<Stations>(body));
        let stations = stations.into_iter().flat_map(|Stations(all)| all);
        let on_channel = stations.filter(|station| station.channel == channel);
        on_channel.cloned().collect()
    }

    /// Its energy as a height, in meters.
    pub fn energy(&self) -> f64 {
        let around = self.around();
        around.altitude + around.speed().powi(2) / (2.0 * STANDARD_GRAVITY)
    }

    /// The pressure at which it glides, in Pa.
    fn glide_pressure(&self) -> f64 {
        PRESSURE * self.mass() / 1e3
    }

    /// How far a device is open, from 0 to 1.
    fn device(&self, number: usize) -> f64 {
        let states = self.app.world().get::<AnimationStates>(self.ship);
        states.map_or(0.0, |AnimationStates(states)| states[number].state)
    }

    /// How far the air brakes are open, from 0 to 1.
    pub fn air_brakes(&self) -> f64 {
        self.device(AIR_BRAKES)
    }

    /// Moves a device of the ship.
    pub fn operate(&mut self, device: Device, turn: Turn) {
        operate(self.app.world_mut(), self.ship, device, turn);
    }

    /// Opens the air brakes by one step if the ship is too fast or too high, and closes
    /// them by one if it is the other way round. At an excess of 1 they are fully open.
    fn brake(&mut self, excess: f64) {
        let now = self.air_brakes();
        let wanted = 0.5 + excess / 2.0;
        // One step after the other: 0, 0.5 and 1 are the places where they rest.
        if (2.0 * now).fract() != 0.0 {
        } else if wanted > now + 0.3 {
            self.operate(Device::AirBrake, Turn::Open);
        } else if wanted < now - 0.3 {
            self.operate(Device::AirBrake, Turn::Close);
        }
    }

    /// Lift and drag at an angle of attack with straight rudders, in newtons.
    fn wings_at(&self, attack: f64) -> [f64; 2] {
        let around = self.around();
        let states = self.app.world().get::<AnimationStates>(self.ship);
        let (sine, cosine) = attack.sin_cos();
        let ahead = DVec3::new(0.0, -sine, cosine);
        let load = self.airframe().load(&Posture {
            stream: Stream {
                velocity: ahead * around.speed(),
                ..around.stream
            },
            spin: DVec3::ZERO,
            controls: AirControls::default(),
            states: &states.map_or_else(Vec::new, AnimationStates::states),
            stopping: DVec3::INFINITY,
            bulk: 0.0,
        });
        let up = DVec3::new(0.0, cosine, sine);
        [load.force.dot(up), -load.force.dot(ahead)]
    }

    /// The drag at this moment as an acceleration, in m/s².
    fn drag(&self) -> f64 {
        let [_, drag] = self.wings_at(self.around().stream.angle_of_attack());
        drag / self.mass()
    }

    // ANCHOR: bend
    /// The bank and the angle of attack that bend the path like this.
    pub fn wish_for(&self, bend: Bend) -> Wish {
        /// The largest angle of attack, in degrees.
        const MOST: f64 = 12.0;
        /// How strongly the ship pulls to the side, compared with upward: 52° of bank.
        const LEAN: f64 = 1.3;
        let around = self.around();
        let climb = around.velocity.y / around.speed();
        // The wings carry what the drag leaves over.
        let up = STANDARD_GRAVITY + bend.up + self.drag() * climb;
        let up = (up / climb.asin().cos()).max(1.0);
        let right = bend.right.clamp(-LEAN * up, LEAN * up);
        // Between 0° and 8° the lift grows evenly.
        let [none, some] =
            [0.0, 8.0].map(|angle: f64| self.wings_at(angle.to_radians())[0]);
        let attack = 8.0 * (self.mass() * up.hypot(right) - none) / (some - none);
        Wish {
            attack: attack.clamp(-3.0, MOST),
            bank: -right.atan2(up).to_degrees(),
        }
    }
    // ANCHOR_END: bend
}

/// Somebody who lands a glider on a runway.
#[derive(Clone, Debug)]
pub struct Approach {
    /// The beginning of the runway.
    pub beginning: Place,
    /// Its course, in radians.
    pub course: f64,
    /// Where the last curve goes to.
    pub side: Side,
    /// What the glider does now.
    pub phase: Phase,
}

impl Approach {
    // ANCHOR: choose
    /// To the runway whose way fits best to the energy of the ship: from both ends,
    /// with a curve to the left or to the right. High up it is too fast for a whole
    /// circle.
    pub fn choose(flight: &Flight, stations: &[Station]) -> Option<Self> {
        let ways = stations.iter().flat_map(|station| {
            let sides = [Side::Left, Side::Right].into_iter();
            sides.filter_map(|side| match station.kind {
                Kind::Runway { course, .. } => Some(Self {
                    beginning: station.place,
                    course,
                    side,
                    phase: Phase::Curve,
                }),
                _ => None,
            })
        });
        let error = |approach: &Self| approach.surplus(flight).abs();
        let is_short = |approach: &Self| {
            Way::new(approach.spot(flight), approach.side).turn < 1.5 * PI
        };
        ways.filter(is_short)
            .min_by(|one, other| error(one).total_cmp(&error(other)))
    }

    /// How much more energy the glider has than it needs for its way, in meters.
    pub fn surplus(&self, flight: &Flight) -> f64 {
        let way = Way::new(self.spot(flight), self.side);
        let [height, _] = profile(GATE);
        let motion = flight.glide_pressure() / density(height) / STANDARD_GRAVITY;
        let losses = (way.straight + EXTRA * CURVE * way.turn) / RATIO;
        flight.energy() - (height + motion + losses)
    }
    // ANCHOR_END: choose

    /// The way to the beginning of the runway, as an instrument shows it.
    pub fn fix(&self, flight: &Flight) -> Fix {
        Fix::new(flight.around().place, self.beginning)
    }

    /// Where the ship is.
    pub fn spot(&self, flight: &Flight) -> Spot {
        Spot::new(self.fix(flight), self.course)
    }

    /// In which direction the ship flies, compared with the runway.
    fn heading(&self, flight: &Flight) -> f64 {
        let velocity = flight.around().velocity;
        wrapped(velocity.x.atan2(velocity.z) - self.course)
    }

    // ANCHOR: next
    /// What comes after this moment.
    fn next(&self, flight: &Flight) -> Phase {
        let height = flight.around().height();
        match self.phase {
            Phase::Curve => {
                let way = Way::new(self.spot(flight), self.side);
                let is_near = way.straight < CURVE && way.turn < 0.1;
                if is_near && self.heading(flight).abs() < 0.3 {
                    Phase::Glide
                } else {
                    Phase::Curve
                }
            }
            Phase::Glide if height < 15.0 => Phase::Flare,
            Phase::Flare if height < WHEELS => Phase::Roll,
            phase => phase,
        }
    }
    // ANCHOR_END: next

    // ANCHOR: curve
    /// To the curve and around it, with the right energy.
    fn curve(&self, flight: &mut Flight) -> Bend {
        let way = Way::new(self.spot(flight), self.side);
        let surplus = self.surplus(flight);
        // The nearer the runway, the smaller is the surplus that opens the brakes.
        flight.brake(surplus / (200.0 + way.length() / 50.0));
        // If they are not enough: denser air brakes more. And who is slow comes farther.
        let pressure =
            flight.glide_pressure() * (1.0 + (surplus / 5e3).clamp(-0.2, 1.0));
        let around = flight.around();
        let speed = around.speed();
        let energy = flight.energy();
        // The energy of a second ago tells how fast this height becomes smaller.
        let height = height_for(energy, pressure);
        let loss = flight.drag() * speed / STANDARD_GRAVITY;
        let climb = height - height_for(energy + loss, pressure);
        let climb = climb + 0.05 * (height - around.altitude);

        let ahead = around.velocity.x.hypot(around.velocity.z);
        let is_in_curve = way.straight < 2.0 * ahead;
        let round = if is_in_curve { ahead / CURVE } else { 0.0 };
        let error = wrapped(way.heading - self.heading(flight));
        Bend {
            right: ahead * (0.2 * error + self.side.sign() * round),
            up: (0.3 * (climb - around.velocity.y)).clamp(-4.0, 8.0),
        }
    }
    // ANCHOR_END: curve

    // ANCHOR: glide
    /// Along the axis, first down the steep path and then down the flat one.
    fn glide(&self, flight: &mut Flight) -> Bend {
        let around = flight.around();
        if around.height() < 400.0 && flight.device(GEAR) == 0.0 {
            flight.operate(Device::Gear, Turn::Open);
        }
        let excess = around.stream.dynamic_pressure() / flight.glide_pressure() - 1.0;
        flight.brake(5.0 * excess);

        let ahead = around.velocity.x.hypot(around.velocity.z);
        let spot = self.spot(flight);
        let [height, slope] = profile(spot.ahead);
        let [_, soon] = profile(spot.ahead - ahead);
        let error = (0.3 * (height - around.height())).clamp(-20.0, 20.0);
        Bend {
            right: self.to_axis(flight),
            up: (slope - soon) * ahead
                + 0.8 * (error - slope * ahead - around.velocity.y),
        }
    }

    /// The bend that brings the ship to the axis of the runway.
    fn to_axis(&self, flight: &Flight) -> f64 {
        let velocity = flight.around().velocity;
        let ahead = velocity.x.hypot(velocity.z);
        // The nose points to a place on the axis that the ship will reach in ten seconds.
        let wanted = -(self.spot(flight).aside / (10.0 * ahead)).atan();
        ahead * 0.4 * (wanted - self.heading(flight))
    }

    /// Over the runway: the lower the ship, the more slowly it sinks.
    fn flare(&self, flight: &Flight) -> Bend {
        let around = flight.around();
        let sink = 0.5 + 0.2 * (around.height() - WHEELS);
        Bend {
            right: self.to_axis(flight),
            up: -sink - around.velocity.y,
        }
    }
    // ANCHOR_END: glide

    // ANCHOR: land
    /// Flies for some seconds, but not farther than to the ground. `tell` hears about
    /// every step.
    pub fn come_down(
        &mut self,
        flight: &mut Flight,
        seconds: f64,
        tell: &mut impl FnMut(&Self, &Flight),
    ) {
        flight.fly_as(seconds, |flight| {
            self.phase = self.next(flight);
            tell(self, flight);
            let bend = match self.phase {
                Phase::Curve => self.curve(flight),
                Phase::Glide => self.glide(flight),
                Phase::Flare => self.flare(flight),
                Phase::Roll => return None,
            };
            let wish = flight.wish_for(bend);
            Some(flight.along_the_path(wish))
        });
    }

    /// Flies until the ship stands.
    pub fn land(&mut self, flight: &mut Flight, mut tell: impl FnMut(&Self, &Flight)) {
        self.come_down(flight, 2000.0, &mut tell);
        let along = DQuat::from(Leveled {
            heading: self.course,
            pitch: 0.0,
            bank: 0.0,
        });
        flight.fly_as(200.0, |flight| {
            tell(self, flight);
            let speed = flight.around().speed();
            let world = flight.app.world_mut();
            if speed < 100.0
                && let Some(mut brakes) = world.get_mut::<Brakes>(flight.ship)
            {
                brakes.hold(Wheel::Left, 0.3);
                brakes.hold(Wheel::Right, 0.3);
            }
            (speed > 0.5).then_some(along)
        });
        // The rudders and the small thrusters rest, and the ship, too.
        flight.wait(10.0, 0.1);
    }
    // ANCHOR_END: land
}

/// An angle between −π and π.
fn wrapped(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: test_way
    #[test]
    fn whoever_follows_the_way_arrives_at_the_gate() {
        const STEP: f64 = 1.0;
        for (ahead, aside) in [(-40e3, 85e3), (60e3, 5e3), (14e3, -30e3), (30e3, 0.0)] {
            for side in [Side::Left, Side::Right] {
                let start = Spot { ahead, aside };
                let way = Way::new(start, side);
                let mut spot = start;
                let mut heading = way.heading;
                for step in 0..(way.length() - GATE).round() as u32 {
                    if f64::from(step) * STEP >= way.straight {
                        heading += side.sign() * STEP / CURVE;
                    }
                    spot.ahead -= heading.cos() * STEP;
                    spot.aside += heading.sin() * STEP;
                }
                assert!((spot.ahead - GATE).abs() < 5.0, "{start:?}, {side:?}");
                assert!(spot.aside.abs() < 5.0, "{start:?}, {side:?}: {spot:?}");
                assert!(wrapped(heading).abs() < 1e-3);
            }
        }
    }
    // ANCHOR_END: test_way

    #[test]
    fn the_profile_has_no_corner() {
        let mut last = profile(5000.0);
        for ahead in (-700..5000).rev() {
            let [height, slope] = profile(f64::from(ahead));
            assert!((last[0] - height - slope).abs() < 1e-3, "at {ahead} m");
            assert!((last[1] - slope).abs() < 1e-3);
            last = [height, slope];
        }
        // It ends on the ground.
        assert!(profile(FLAT[0])[0].abs() < 1e-9);
    }

    #[test]
    fn a_height_belongs_to_its_energy() {
        let height = height_for(20e3, 9e3);
        let speed = (2.0 * 9e3 / density(height)).sqrt();
        let energy = height + speed * speed / (2.0 * STANDARD_GRAVITY);
        assert!((energy - 20e3).abs() < 0.1);
    }
}
