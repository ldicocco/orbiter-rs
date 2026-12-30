// harness: run data timeout=60
//! Chapter 5: the arm of a Space Shuttle takes a satellite out of the payload bay. The
//! angles of its joints are searched before.

use orbiter_core::animation::Motion;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::ships::atlantis::{ARM, CLAMP, HAND, orbiter};
use orbiter_core::vessel::Design;
use orbiter_sim::advance;
use orbiter_sim::animations::AnimationStates;
use orbiter_sim::arm::Joint;
use orbiter_sim::orders::{Order, obey};
use orbiter_sim::pilot::{Control, Lever, Pilot};
use volume_3::flight::{Failure, Flight};
use volume_4::arm::{FOLDED, Found, hand, search};

/// A satellite of the European Space Agency lies in the bay.
const SCENARIO: &str = "Scenarios/Space Shuttle Atlantis/Atlantis cockpit.scn";

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let scenario = orbiter.read(SCENARIO)?;
    let mut flight = Flight::begin(&orbiter, &scenario.text)?;
    // The points of the satellite: one for the clamp in the bay, one for the hand.
    let satellite = Design::read(&orbiter, "Carina")?;
    let [foot, handle] = &satellite.attachments[..] else {
        return Err("two points".into());
    };
    let handle = handle.place - foot.place;

    println!("the joints, and how far the hand moves if one of them turns by a degree");
    reach();
    let goal = find(handle);

    println!("\nthe arm moves, one joint after the other");
    let folded = FOLDED.into_iter().zip(goal).zip(Joint::ALL);
    for ((_, goal), joint) in folded.filter(|((now, goal), _)| now != goal) {
        let time = turn(&mut flight, joint, goal);
        let away = hand(&joints(&flight)).place.distance(handle);
        let joint = format!("{joint:?}");
        println!("  {joint:<14} {time:>4.0} s {away:>6.2} m to the handle");
    }
    let ship = flight.ship;
    let load = |flight: &Flight| {
        let cockpit = flight.cockpit();
        let holds = [("the clamp", CLAMP), ("the hand", HAND)];
        let mut holds = holds.into_iter().filter(|(_, hold)| {
            let hold = cockpit.holds(ship).nth(*hold);
            hold.is_some_and(|hold| cockpit.load_at(hold).is_some())
        });
        holds.next().map_or("nobody", |(name, _)| name)
    };
    println!("  {} has the satellite", load(&flight));
    obey(flight.app.world_mut(), ship, Order::Grapple);
    println!("  now {} has it", load(&flight));

    let lifted = joints(&flight)[1] + 0.1;
    let time = turn(&mut flight, Joint::ShoulderPitch, lifted);
    let up = hand(&joints(&flight)).place.y - handle.y;
    println!("  after {time:.0} s more, it is {up:.1} m higher");
    obey(flight.app.world_mut(), ship, Order::Grapple);
    println!("  now {} has it", load(&flight));
    Ok(())
}

fn reach() {
    let design = orbiter();
    let angles = design.animations.parts.iter().filter_map(|part| {
        let joint = ARM.iter().position(|joint| *joint == part.animation)?;
        match part.motion {
            Motion::Turn { angle, .. } => Some((joint, angle)),
            _ => None,
        }
    });
    for (joint, angle) in angles {
        let mut moved = FOLDED;
        moved[joint] += 1.0 / angle.to_degrees().abs();
        let way = hand(&moved).place.distance(hand(&FOLDED).place);
        println!(
            "  {:<14} {:>4.0}° {:>5.0} mm",
            format!("{:?}", Joint::ALL[joint]),
            angle.to_degrees().abs(),
            1000.0 * way
        );
    }
}

/// Prints what the search has found.
fn find(goal: DVec3) -> [f64; 6] {
    let Found { joints, tries } = search(goal, 4.0);
    let hand = hand(&joints);
    println!("\nafter {tries} tries, the hand would be");
    println!(
        "  {:.0} mm from the handle, {:.1}° away from straight down",
        1000.0 * hand.place.distance(goal),
        hand.direction.angle_between(DVec3::NEG_Y).to_degrees()
    );
    println!(
        "  joints{}",
        joints.map(|state| format!(" {state:.4}")).concat()
    );
    joints
}

fn joints(flight: &Flight) -> [f64; 6] {
    let states = flight.app.world().get::<AnimationStates>(flight.ship);
    let states = states.map(AnimationStates::states).unwrap_or_default();
    ARM.map(|joint| states[joint])
}

/// Holds the button of a joint until it is there, and returns how long that took.
fn turn(flight: &mut Flight, joint: Joint, goal: f64) -> f64 {
    const STEP: f64 = 0.1;
    let now = joints(flight)[joint as usize];
    let lever = Lever::Joint(joint);
    let control = if goal > now {
        Control::Raise(lever)
    } else {
        Control::Lower(lever)
    };
    let mut time = 0.0;
    while (joints(flight)[joint as usize] < goal) == (now < goal) {
        let ship = flight.ship;
        let world = flight.app.world_mut();
        if let Some(mut pilot) = world.get_mut::<Pilot>(ship) {
            pilot.hold(control, 1.0);
        }
        advance(world, STEP);
        time += STEP;
    }
    time
}
