//! What the program at the controls can do: turn a plane (Chapter 12), come near to a
//! station (Chapter 13) and dock (Chapter 14). Chapter 19 puts these parts together.

use bevy::prelude::*;
use orbiter_core::autopilot::Direction;
use orbiter_core::docking::Approach;
use orbiter_core::glam::DVec3;
use orbiter_core::mfd::align::{Burn, Facts, Phase, Plan, Side};
use orbiter_core::mfd::docking::corridor;
use orbiter_core::rendezvous::{Relative, orbit_axes};
use orbiter_core::vessel::Group;
use orbiter_sim::advance;
use orbiter_sim::docking::Guide;
use orbiter_sim::pilot::{Control, Pilot, SmallThrusters};

use crate::flight::{Failure, Flight};

/// The numbers of the Align Planes MFD.
pub fn plan(flight: &Flight) -> Plan {
    let cockpit = flight.cockpit();
    let ((ship, mu), (target, _)) =
        (flight.motion(flight.ship), flight.motion(flight.station));
    let facts = Facts {
        reference: "Earth",
        radius: 6.371e6,
        mu,
        time: cockpit.clock().now(),
        ship,
        mass: flight.mass(),
        thrust: cockpit.thrust(Group::Main),
        target: Some(("ISS", target)),
        phase: Phase::Orbit,
        is_auto: true,
        pole: DVec3::Y,
    };
    Plan::new(&facts, None).expect("a target")
}

// ANCHOR: align
/// Which node comes first, and the burn there.
pub fn next_node(flight: &Flight) -> Option<(Side, Burn)> {
    let [ascending, descending] = plan(flight).burns;
    let burns = [(Side::Ascending, ascending), (Side::Descending, descending)];
    let burns = burns
        .into_iter()
        .filter_map(|(side, burn)| Some((side, burn?)));
    burns.min_by(|(_, one), (_, other)| one.start().total_cmp(&other.start()))
}

/// Turns the plane of the orbit into that of the station, at this node. Returns what the
/// fuel was worth, in m/s, and the seconds of the burn.
pub fn align(flight: &mut Flight, (side, burn): (Side, Burn)) -> [f64; 2] {
    flight.point(match side {
        Side::Ascending => Direction::Antinormal,
        _ => Direction::Normal,
    });
    flight.wait(burn.start());
    // The tilt becomes smaller until it would begin to grow again.
    let last = std::cell::Cell::new(f64::INFINITY);
    flight.burn(1.0, |flight| {
        let tilt = plan(flight).tilt;
        last.replace(tilt) < tilt
    })
}
// ANCHOR_END: align

// ANCHOR: relative
/// The ship as the station sees it.
pub fn relative(flight: &Flight) -> Relative {
    let (ship, _) = flight.motion(flight.ship);
    let (station, _) = flight.motion(flight.station);
    Relative::new(station, ship)
}
// ANCHOR_END: relative

// ANCHOR: approach
/// Flies to a place near the station in so many seconds, with a correction on the way.
pub fn approach(flight: &mut Flight, goal: DVec3, seconds: f64) {
    for rest in [seconds, seconds / 2.0] {
        let now = relative(flight);
        let velocity = now.velocity_to(goal, rate(flight), rest);
        push(flight, velocity - now.velocity);
        flight.wait(seconds / 2.0);
    }
}

/// Changes the velocity by a vector in the axes of the station.
pub fn push(flight: &mut Flight, change: DVec3) {
    let (station, _) = flight.motion(flight.station);
    flight.push(orbit_axes(station) * change);
}

/// How fast the station goes around, in radians per second.
pub fn rate(flight: &Flight) -> f64 {
    let (station, _) = flight.motion(flight.station);
    station.angular_momentum().length() / station.position.length_squared()
}
// ANCHOR_END: approach

// ANCHOR: pilot
/// The groups of thrusters for one of the six errors: the first one pushes to the positive
/// side.
type Pair = [Group; 2];

/// Fires one of two groups. The strength is 1 where the push has to be as large as
/// possible.
fn fire(pilot: &mut Pilot, [plus, minus]: Pair, strength: f64) {
    let group = if strength < 0.0 { minus } else { plus };
    pilot.hold(Control::Fire(group), strength.abs());
}

/// Turns the ship to the path: right, up, and around the nose.
fn turn(pilot: &mut Pilot, approach: &Approach) {
    let Approach {
        aim, roll, spin, ..
    } = *approach;
    // The errors and how fast they become smaller.
    let errors = [
        (aim.x, -spin.y, [Group::YawRight, Group::YawLeft]),
        (aim.y, spin.x, [Group::PitchUp, Group::PitchDown]),
        (roll, spin.z, [Group::BankRight, Group::BankLeft]),
    ];
    for (error, rate, pair) in errors {
        // A tenth of the error in a second, but never more than two degrees.
        let wanted = (0.1 * error).clamp(-0.035, 0.035);
        fire(pilot, pair, 10.0 * (wanted - rate));
    }
}

/// Moves the ship to the path and along it.
fn shift(pilot: &mut Pilot, approach: &Approach, push: f64) {
    let Approach {
        way,
        offset,
        velocity,
        ..
    } = *approach;
    let sideways = 0.02 * offset;
    let sideways = sideways.clamp_length_max(0.3);
    // A hundredth of the distance in a second, if the ship is in the corridor.
    let is_inside = offset.length() < corridor(approach.distance());
    let ahead = if is_inside {
        (0.01 * way.z).max(0.05)
    } else {
        0.0
    };
    let missing = sideways.extend(ahead) - velocity;
    for (missing, pair) in missing.to_array().into_iter().zip([
        [Group::Right, Group::Left],
        [Group::Up, Group::Down],
        [Group::Forward, Group::Back],
    ]) {
        fire(pilot, pair, missing / push);
    }
}
// ANCHOR_END: pilot

// ANCHOR: dock
/// Flies along the beam of the first receiver until the ship is docked. `watch` sees every
/// step: the seconds since the beginning, and the way that is left.
pub fn dock(
    flight: &mut Flight,
    mut watch: impl FnMut(f64, &Approach),
) -> Result<(), Failure> {
    /// The length of a step, in seconds.
    const STEP: f64 = 0.1;
    /// So many steps are an hour.
    const LAST: u32 = 36_000;
    let cockpit = flight.cockpit();
    let own = cockpit.ports(flight.ship).next().ok_or("a port")?;
    let goal = Guide::Receiver(0).goal(cockpit, Some(own));
    let other = goal.and_then(|goal| goal.port).ok_or("a radio beam")?;
    // The change of velocity in a second with full thrust.
    let push = cockpit.thrust(Group::Forward) / flight.mass();

    let mut seen = cockpit.approach(own, other).ok_or("two ports")?;
    for step in 0..LAST {
        let time = STEP * f64::from(step);
        watch(time, &seen);
        let is_turned = seen.tilt().max(seen.roll.abs()) < 0.02;
        let is_calm = seen.spin.length() < 0.001;
        let mode = if is_turned && is_calm {
            SmallThrusters::Move
        } else {
            SmallThrusters::Turn
        };
        let mut ship = flight.app.world_mut().entity_mut(flight.ship);
        ship.insert(mode);
        let mut pilot = ship.get_mut::<Pilot>().ok_or("a pilot")?;
        match mode {
            SmallThrusters::Move => shift(&mut pilot, &seen, push),
            _ => turn(&mut pilot, &seen),
        }
        advance(flight.app.world_mut(), STEP);

        let cockpit = flight.cockpit();
        if cockpit.docked_to(own) == Some(other) {
            watch(time + STEP, &seen);
            return Ok(());
        }
        seen = cockpit.approach(own, other).ok_or("two ports")?;
    }
    Err("an hour is over, and the ship is not docked".into())
}
// ANCHOR_END: dock
