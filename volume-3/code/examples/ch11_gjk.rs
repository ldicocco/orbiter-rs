// harness: run data timeout=60
//! Two bodies in the plane and what is left of their distance, the hulls of real ships,
//! ships that bump into each other, and a wall that a fast one does not see.

use std::env::args;

use orbiter_core::collision::{Convex, Overlap};
use orbiter_core::files::Installation;
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::hull::{Hull, Piece, Placed};
use orbiter_core::vessel::Design;
use orbiter_sim::advance;
use volume_3::flight::Failure;
use volume_3::pair::Pair;

fn main() -> Result<(), Failure> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);

    // ANCHOR: plane
    let a = [(-1.2, -0.8), (1.1, -1.0), (1.4, 0.6), (-0.4, 1.2)].map(DVec2::from);
    let b = [(-1.1, -0.9), (1.2, -0.2), (-0.4, 1.1)].map(DVec2::from);
    for shift in [(3.1, 0.6), (1.35, 0.35)] {
        println!("B is moved by {shift:?}");
        let b = b.map(|corner| corner + DVec2::from(shift));
        println!("  they touch: {}", touch(&a, &b));
    }
    // ANCHOR_END: plane

    // ANCHOR: cubes
    println!("\ntwo cubes with sides of 2 m");
    println!("between the centers   depth   way out for the first one");
    let cube = cuboid(DVec3::ONE);
    for way in [[2.1, 0.0, 0.0], [1.9, 0.0, 0.0], [1.9, 1.8, 0.3]] {
        let moved: Vec<_> = cube
            .iter()
            .map(|corner| corner + DVec3::from(way))
            .collect();
        let bodies = [&cube[..], &moved[..]].map(Convex::from);
        let hit = Overlap::find(bodies).and_then(|overlap| overlap.hit(bodies));
        let [x, y, z] = way;
        let result = match hit {
            Some(hit) => {
                // Without the sign of a zero.
                let out = DVec3::ZERO - hit.normal * hit.depth;
                format!("{:.2} m   {out:.2}", hit.depth)
            }
            None => "none".to_owned(),
        };
        println!("{x:.1} {y:.1} {z:.1}           {result}");
    }
    // ANCHOR_END: cubes

    // ANCHOR: hulls
    println!("\nthe hulls of some ships");
    println!("               pieces   corners   reach");
    for class in ["ShuttlePB", "DeltaGlider", "HST", "ISS", "Mir"] {
        let hull = Hull::read(&orbiter, &Design::read(&orbiter, class)?);
        let corners: usize = hull.pieces.iter().map(|piece| piece.points.len()).sum();
        println!(
            "{class:<14}{:7}{corners:10}{:6.1} m",
            hull.pieces.len(),
            hull.reach()
        );
    }
    // ANCHOR_END: hulls

    // ANCHOR: bumps
    println!("\nsomething hits a Delta-glider in orbit");
    println!(
        "                          before          after   spin of both     energy"
    );
    let bumps = [
        (
            "glider, wing tips",
            "DeltaGlider",
            [25.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
        ),
        (
            "glider, from above",
            "DeltaGlider",
            [0.0, 12.0, 0.0],
            [0.0, -1.0, 0.0],
        ),
        (
            "PB, from above",
            "ShuttlePB",
            [0.0, 12.0, 0.0],
            [0.0, -1.0, 0.0],
        ),
        (
            "PB, at the nose",
            "ShuttlePB",
            [0.0, 12.0, 8.0],
            [0.0, -1.0, 0.0],
        ),
        (
            "PB, ten times faster",
            "ShuttlePB",
            [0.0, 12.0, 0.0],
            [0.0, -10.0, 0.0],
        ),
    ];
    for (name, class, away, velocity) in bumps {
        let mut pair = Pair::new(
            &orbiter,
            ["DeltaGlider", class],
            away.into(),
            velocity.into(),
        )?;
        let start = pair.sums();
        let time = 13.0 / DVec3::from(velocity).length();
        for _ in 0..1000 {
            advance(pair.flight.app.world_mut(), time / 1000.0);
        }
        let end = pair.sums();
        // Along the old way. Whoever bounces back has a negative speed.
        let along = end.velocity.dot(start.velocity.normalize());
        let [one, other] = end.spins.map(|spin| spin.length().to_degrees());
        println!(
            "{name:<22}{:6.2} m/s{along:9.2} m/s{one:7.1} {other:5.1} °/s{:7.0} %",
            start.velocity.length(),
            100.0 * end.energy / start.energy,
        );
    }
    // ANCHOR_END: bumps

    // ANCHOR: wall
    println!("\na ship of 4 m and a wall of 20 cm, at 50 steps per second");
    println!("   speed   way per step   seen at the end of a step   seen on the way");
    let [ship, wall] =
        [DVec3::new(1.0, 1.0, 2.0), DVec3::new(5.0, 5.0, 0.1)].map(|half| {
            let points = cuboid(half);
            let piece = Piece {
                group: [0, 0],
                points,
            };
            Hull {
                pieces: vec![piece],
            }
        });
    let wall = Placed::new(&wall, None, DQuat::IDENTITY, DVec3::ZERO);
    for speed in [10.0, 100.0, 300.0, 1000.0, 10_000.0] {
        const STARTS: u32 = 1000;
        let way = DVec3::Z * speed / 50.0;
        // How many of a thousand flights find the wall.
        let count = |looks_back: bool| {
            let flights = (0..STARTS).filter(|&start| {
                let begin = -3.0 - way.z * f64::from(start) / f64::from(STARTS);
                let mut places = (1..=2 + (10.0 / way.z) as u32)
                    .map(|step| DVec3::Z * begin + way * f64::from(step));
                places.any(|place| {
                    let ship = Placed::new(&ship, None, DQuat::IDENTITY, place);
                    let way = if looks_back { way } else { DVec3::ZERO };
                    ship.meet(&wall, way, |_| true).is_some()
                })
            });
            100.0 * flights.count() as f64 / f64::from(STARTS)
        };
        let [end, way_] = [false, true].map(count);
        println!("{speed:6.0} m/s{:9.1} m{end:20.1} %{way_:19.1} %", way.z);
    }
    // ANCHOR_END: wall
    Ok(())
}

// ANCHOR: touch
/// The corner of a body that is farthest in a direction.
fn farthest(body: &[DVec2], direction: DVec2) -> DVec2 {
    let along = |corner: &DVec2| corner.dot(direction);
    let corners = body.iter().copied();
    corners
        .max_by(|one, other| along(one).total_cmp(&along(other)))
        .expect("a body has corners")
}

/// Whether two convex bodies in the plane have a point in common.
fn touch(a: &[DVec2], b: &[DVec2]) -> bool {
    // The farthest corner of A - B.
    let corner = |direction| farthest(a, direction) - farthest(b, -direction);
    let mut simplex = vec![corner(DVec2::X)];
    println!("  begin at {:5.2}", simplex[0]);
    let mut direction = -simplex[0];
    loop {
        let next = corner(direction);
        println!("  look along {direction:5.2}: {next:5.2}");
        if next.dot(direction) <= 0.0 {
            // Nothing of A - B is on the other side of the origin.
            return false;
        }
        simplex.push(next);
        if let [c, b, a] = simplex[..] {
            // The new corner has two sides. Is the origin beyond one of them?
            let (ab, ac, to_origin) = (b - a, c - a, -a);
            if beside(ab, -ac).dot(to_origin) > 0.0 {
                simplex = vec![b, a];
            } else if beside(ac, -ab).dot(to_origin) > 0.0 {
                simplex = vec![c, a];
            } else {
                return true;
            }
        }
        if let [b, a] = simplex[..] {
            direction = beside(b - a, -a);
        }
    }
}

/// The direction at a right angle to an edge, on the side of `to`.
fn beside(edge: DVec2, to: DVec2) -> DVec2 {
    let side = edge.perp();
    if side.dot(to) < 0.0 { -side } else { side }
}
// ANCHOR_END: touch

/// The corners of a box around the origin.
fn cuboid(half: DVec3) -> Vec<DVec3> {
    let corner = |i: u8| {
        let sign = |bit: u8| if i & bit == 0 { -1.0 } else { 1.0 };
        half * DVec3::new(sign(1), sign(2), sign(4))
    };
    (0..8).map(corner).collect()
}
