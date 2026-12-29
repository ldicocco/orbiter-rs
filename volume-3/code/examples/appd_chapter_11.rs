// harness: run data timeout=60
//! Appendix D: the numbers in the answers to the exercises of Chapter 11.

use std::env::args;

use orbiter_core::collision::{Grip, Hit, Solid, bounce};
use orbiter_core::files::Installation;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::Turning;
use orbiter_core::ships::delta_glider;
use orbiter_sim::advance;
use orbiter_sim::collisions::Collisions;
use volume_3::flight::Failure;
use volume_3::pair::Pair;

fn main() -> Result<(), Failure> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);

    println!("Exercise 1");
    for ratio in [1.0, 1000.0] {
        // The first ship has one kilogram and stands still, the other one comes with 1
        // m/s.
        let reduced: f64 = ratio / (1.0 + ratio);
        let push = 1.2 * reduced;
        let [one, other] = [push, 1.0 - push / ratio];
        let common = ratio / (1.0 + ratio);
        let before = common.powi(2) + ratio * (1.0 - common).powi(2);
        let after = (one - common).powi(2) + ratio * (other - common).powi(2);
        println!(
            "  masses 1:{ratio}: {one:.4} and {other:.4} m/s, {:.1} % of the energy",
            100.0 * after / before
        );
    }

    println!("Exercise 2");
    let inertia = delta_glider(false).inertia.ok_or("moments of inertia")?;
    let tail = -10.0;
    let hit_at = -inertia.x / tail;
    println!("  k² = {} m², hit {hit_at:.2} m ahead", inertia.x);
    // ANCHOR: percussion
    // A heavy stone comes down on the glider.
    let glider = Solid {
        mass: 24_500.0,
        inertia,
        state: StateVector::default(),
        turning: Turning::default(),
    };
    for ahead in [0.0, hit_at, 5.0] {
        let place = DVec3::Z * ahead;
        let stone = Solid {
            mass: 1000.0,
            state: StateVector {
                position: place + DVec3::Y,
                velocity: DVec3::NEG_Y,
            },
            ..glider
        };
        let hit = Hit {
            normal: DVec3::Y,
            depth: 0.0,
            place,
        };
        let [kick, _] = bounce([&glider, &stone], &hit, Grip::HULLS, 0.01);
        let speed = |z: f64| (kick.velocity + (DVec3::Z * z).cross(kick.spin)).y;
        println!(
            "  {ahead:.2} m: the nose gets {:6.3} m/s, the tail {:6.3} m/s",
            speed(-tail),
            speed(tail)
        );
    }
    // ANCHOR_END: percussion

    println!("Exercise 3");
    // ANCHOR: return
    for ghosts in [true, false] {
        let (away, push) = (DVec3::Y * 3.1, DVec3::Y * 0.1);
        let mut pair = Pair::new(&orbiter, ["ShuttlePB", "Carina"], away, push)?;
        let world = pair.flight.app.world_mut();
        world.resource_mut::<Collisions>().enabled = !ghosts;
        let mut touched = false;
        println!("  ghosts: {ghosts}");
        for second in 1..=5820 {
            let before = pair.sums().velocity;
            advance(pair.flight.app.world_mut(), 1.0);
            let now = pair.sums();
            let jump = now.velocity.distance(before);
            if jump > 0.01 && !touched {
                touched = true;
                println!(
                    "    {:.1} minutes: they touch, {:.2} m away, {:.3} -> {:.3} m/s",
                    f64::from(second) / 60.0,
                    now.away.length(),
                    before.y,
                    now.velocity.y
                );
            }
            if second == 5820 {
                println!("    after 97 minutes: {:.0} m away", now.away.length());
            }
        }
    }
    // ANCHOR_END: return

    println!("Exercise 4");
    let a = [(-1.2, -0.8), (1.1, -1.0), (1.4, 0.6), (-0.4, 1.2)].map(DVec2::from);
    let b = [(-1.1, -0.9), (1.2, -0.2), (-0.4, 1.1)]
        .map(|(x, y)| DVec2::new(x + 1.35, y + 0.35));
    let out = way_out(&a, &b).ok_or("two bodies that touch")?;
    println!("  B has to go {out:.3}, {:.3} m", out.length());
    for part in [0.99, 1.01] {
        let moved = b.map(|corner| corner + out * part);
        println!(
            "  {part} of it: they touch: {}",
            way_out(&a, &moved).is_some()
        );
    }

    println!("Exercise 5");
    let speed = 2.0 * 7.7e3;
    let longest = 2.0 * 10.0 / speed;
    println!(
        "  {:.2} ms, {:.0} steps per second",
        longest * 1e3,
        1.0 / longest
    );
    Ok(())
}

// ANCHOR: polygon
/// The corner of `a - b` that is farthest in a direction.
fn farthest(a: &[DVec2], b: &[DVec2], direction: DVec2) -> DVec2 {
    let end = |body: &[DVec2], direction: DVec2| {
        let along = |corner: &DVec2| corner.dot(direction);
        let corners = body.iter().copied();
        corners.max_by(|one, other| along(one).total_cmp(&along(other)))
    };
    end(a, direction).unwrap_or_default() - end(b, -direction).unwrap_or_default()
}

/// How `b` can leave `a` on the shortest way, or `None` if they do not touch.
fn way_out(a: &[DVec2], b: &[DVec2]) -> Option<DVec2> {
    // Begin with two corners at opposite ends, and give the polygon both of its sides.
    let mut corners = vec![farthest(a, b, DVec2::X), farthest(a, b, DVec2::NEG_X)];
    loop {
        // The nearest side, with its normal to the outside. The corners go around to the
        // left, so the outside is on the right.
        let next = corners.iter().cycle().skip(1);
        let sides = corners.iter().zip(next).map(|(&from, &to)| {
            let normal = -(to - from).perp().normalize();
            (normal, normal.dot(from))
        });
        let (index, (normal, distance)) = sides
            .enumerate()
            .min_by(|(_, (_, one)), (_, (_, other))| one.total_cmp(other))?;
        let corner = farthest(a, b, normal);
        if corner.dot(normal) < distance + 1e-9 {
            // Nothing is beyond this side. If the origin is, they are apart.
            return (distance >= 0.0).then_some(normal * distance);
        }
        corners.insert(index + 1, corner);
    }
}
// ANCHOR_END: polygon
