// harness: run data
//! Chapter 15: two ships that become one body, what it is like to fly it, and what the
//! original leaves out.

use bevy::prelude::Entity;
use orbiter_core::composite::{Composite, Member, Together};
use orbiter_core::docking::mated;
use orbiter_core::files::Installation;
use orbiter_core::frames::Frame;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::{RigidBody, Turning};
use orbiter_core::ships::{delta_glider, shuttle_pb};
use orbiter_core::vessel::{Design, Group};
use orbiter_sim::composites::{company_of, lead_of};
use orbiter_sim::docking::undock_first;
use orbiter_sim::turning::{Attitude, Rigid};
use volume_2::flight::{Failure, Flight};

const SCENARIO: &str = include_str!("../scenarios/two-ships.scn");

// ANCHOR: sum
/// The mass, the body, the motion around the Earth and the turn of a ship.
type Moving = (f64, RigidBody, StateVector, Turning);

fn moving(flight: &Flight, ship: Entity) -> Option<Moving> {
    let world = flight.app.world();
    let &Rigid(body) = world.get(ship)?;
    let &Attitude(turning) = world.get(ship)?;
    let (motion, _) = flight.motion(ship);
    Some((flight.cockpit().mass(ship)?, body, motion, turning))
}

/// The energy of ships as seen from their common center, in joules.
fn energy(ships: &[Moving], center: StateVector) -> f64 {
    let energy = ships.iter().map(|(mass, body, state, turning)| {
        let velocity = state.velocity - center.velocity;
        mass * (velocity.length_squared() / 2.0 + body.energy(turning.spin))
    });
    energy.sum()
}
// ANCHOR_END: sum

/// Prints what both ships have together.
fn report(flight: &Flight, when: &str) -> Result<Together, Failure> {
    let ships = [flight.ship, flight.station].map(|ship| moving(flight, ship));
    let [Some(shuttle), Some(glider)] = ships else {
        return Err("two ships".into());
    };
    let ships = [shuttle, glider];
    let sum = Together::new(&ships);
    let apart = shuttle.2 - glider.2;
    let spin = |(.., turning): Moving| turning.spin.length().to_degrees();
    println!(
        "{when:<10} {:>7.2} {:>7.2} {:>8.2} {:>8.1} {:>8.1}",
        apart.velocity.length(),
        spin(shuttle),
        spin(glider),
        sum.momentum.length(),
        energy(&ships, sum.center),
    );
    Ok(sum)
}

// ANCHOR: pair
/// A Delta-glider with some fuel and a ShuttlePB on its nose.
fn pair() -> ([Design; 2], [Member; 2]) {
    let designs = [delta_glider(false), shuttle_pb()];
    let small = mated(&designs[0].ports[0], &designs[1].ports[0]);
    let member = |design: &Design, frame, mass| Member {
        frame,
        mass,
        body: RigidBody {
            inertia: design.inertia.unwrap_or(DVec3::ONE),
            damping: 0.0,
        },
    };
    let members = [
        member(&designs[0], Frame::default(), 16_760.0),
        member(&designs[1], small, 1_250.0),
    ];
    (designs, members)
}
// ANCHOR_END: pair

// ANCHOR: thrusters
/// The acceleration in m/s² and the angular acceleration in °/s² that a group of thrusters
/// of a member gives to a whole.
fn effect(
    design: &Design,
    member: &Member,
    group: Group,
    whole: &Composite,
) -> [f64; 2] {
    let members = design.groups.iter().find(|(kind, _)| *kind == group);
    let engines = members
        .into_iter()
        .flat_map(|(_, members)| members)
        .map(|&number| design.thrusters[number].engine);
    let (force, torque) = engines.fold((DVec3::ZERO, DVec3::ZERO), |sum, engine| {
        let force = member.frame.rotation * engine.direction * engine.thrust;
        let place = member.frame.point_to_parent(engine.place) - whole.center;
        (sum.0 + force, sum.1 + force.cross(place))
    });
    let turn = whole.tensor.inverse() * torque / whole.mass;
    [force.length() / whole.mass, turn.length().to_degrees()]
}
// ANCHOR_END: thrusters

// ANCHOR: tumble
/// The attitude of a free body after some seconds, whose principal axes lie like this in
/// those of its first ship.
fn free(body: RigidBody, axes: DQuat, spin: DVec3, time: f64) -> DQuat {
    let start = Turning {
        attitude: axes,
        spin: axes.inverse() * spin,
    };
    body.spun(start, time).attitude * axes.inverse()
}
// ANCHOR_END: tumble

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let mut flight = Flight::begin(&Installation::new(folder), SCENARIO)?;

    println!("            apart     spin, °/s    momentum   energy");
    println!("              m/s  shuttle   glider   kg·m²/s        J");
    let before = report(&flight, "before")?;
    while lead_of(flight.app.world(), flight.ship) == flight.ship {
        flight.wait(0.02);
    }
    let docked = report(&flight, "docked")?;
    let lost = (docked.momentum - before.momentum).length() / before.momentum.length();
    assert!(lost < 1e-3, "{lost}");
    let company = company_of(flight.app.world(), flight.station).len();
    println!("ships in the composite: {company}");
    flight.wait(60.0);
    report(&flight, "a minute")?;
    undock_first(flight.app.world_mut(), flight.ship);
    report(&flight, "undocked")?;

    let (designs, members) = pair();
    let whole = Composite::new(&members);
    println!("\nthe center: {:.3} m", whole.center);
    println!("the inertia per kilogram, in m²:");
    for row in whole.tensor.transpose().to_cols_array_2d() {
        println!("{:>8.2} {:>8.2} {:>8.2}", row[0], row[1], row[2]);
    }
    println!("about the principal axes: {:.2}", whole.body.inertia);
    let tilt = (whole.principal * DVec3::Z).angle_between(DVec3::Z);
    println!("they are turned by {:.2}°", tilt.to_degrees());

    println!("\n                       alone            together");
    println!("                   m/s²    °/s²      m/s²    °/s²");
    for (number, group) in [
        (0, Group::Main),
        (0, Group::Hover),
        (0, Group::Up),
        (0, Group::PitchUp),
        (0, Group::BankLeft),
        (1, Group::Main),
        (1, Group::Up),
    ] {
        let (design, member) = (&designs[number], &members[number]);
        let single = Member {
            frame: Frame::default(),
            ..*member
        };
        let [push, turn] = effect(design, &single, group, &Composite::new(&[single]));
        let [whole_push, whole_turn] = effect(design, member, group, &whole);
        let name = ["glider", "shuttle"][number];
        println!(
            "{name:<8}{group:<8} {push:>6.2} {turn:>7.2} {whole_push:>9.2} {whole_turn:>7.2}"
        );
    }

    // ANCHOR: compare
    println!("\nseconds  three numbers, °");
    // The original drops what is beside the diagonal.
    let tensor = whole.tensor;
    let diagonal = RigidBody {
        inertia: DVec3::new(tensor.x_axis.x, tensor.y_axis.y, tensor.z_axis.z),
        ..whole.body
    };
    let spin = DVec3::new(0.0, 0.0, 10_f64.to_radians());
    for time in [10.0, 60.0, 300.0] {
        let right = free(whole.body, whole.principal, spin, time);
        let simple = free(diagonal, DQuat::IDENTITY, spin, time);
        println!(
            "{time:>7} {:>17.1}",
            right.angle_between(simple).to_degrees()
        );
    }
    // ANCHOR_END: compare
    Ok(())
}
