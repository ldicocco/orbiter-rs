//! Whether two bodies touch, how deep they are in each other, and what follows from it.
//!
//! Port of: Src/Orbiter/CollisionCore.cpp, Src/Orbiter/Vessel.cpp
//! Not ported: ships that are not cut into convex pieces, of which the original tests single
//!   points against triangles
//!
//! The first of the two files is by EvESpirit, and has the MIT license like the rest.

use glam::DVec3;

use crate::gravity::StateVector;
use crate::rigid::Turning;

// ANCHOR: convex
/// A convex body: everything between some points. It can be thicker than that, and it can
/// leave a trail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Convex<'a> {
    /// The points, in meters. Some of them may be inside.
    pub points: &'a [DVec3],
    /// How far the body reaches beyond them, in meters.
    pub margin: f64,
    /// The way that it has made. The body is everywhere along it.
    pub trail: DVec3,
}

impl<'a> From<&'a [DVec3]> for Convex<'a> {
    fn from(points: &'a [DVec3]) -> Self {
        Self {
            points,
            margin: 0.0,
            trail: DVec3::ZERO,
        }
    }
}

impl Convex<'_> {
    /// The point that is farthest in a direction. C++: `GetFarthestPointInDirection`.
    fn farthest(&self, direction: DVec3) -> DVec3 {
        let mut best = (f64::NEG_INFINITY, DVec3::ZERO);
        for &point in self.points {
            let along = point.dot(direction);
            if along > best.0 {
                best = (along, point);
            }
        }
        let ahead = self.trail.dot(direction) > 0.0;
        best.1 + if ahead { self.trail } else { DVec3::ZERO }
    }
}
// ANCHOR_END: convex

// ANCHOR: corner
/// A corner of the difference of two bodies, and the point of the first one behind it.
/// C++: `Support`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Corner {
    place: DVec3,
    own: DVec3,
}

impl Corner {
    /// The corner that is farthest in a direction. C++: `GetMinkowskiSupport`.
    fn farthest([own, other]: [Convex; 2], direction: DVec3) -> Self {
        let point = own.farthest(direction);
        let mut place = point - other.farthest(-direction);
        let margin = own.margin + other.margin;
        let length = direction.length();
        if margin > 0.0 && length > 1e-12 {
            place += direction * (margin / length);
        }
        Self { place, own: point }
    }
}
// ANCHOR_END: corner

/// How often a search may go on. C++: `MaxIterations`.
const MOST_STEPS: usize = 64;

// ANCHOR: overlap
/// A tetrahedron of corners with the origin inside.
#[derive(Clone, Copy, Debug)]
pub struct Overlap([Corner; 4]);

impl Overlap {
    /// Looks whether two bodies have a point in common. This is the algorithm of Gilbert,
    /// Johnson and Keerthi. C++: `CollisionCore::Intersect`.
    pub fn find(bodies: [Convex; 2]) -> Option<Self> {
        if bodies.iter().any(|body| body.points.is_empty()) {
            return None;
        }
        // The newest corner is always the last one.
        let mut simplex = vec![Corner::farthest(bodies, DVec3::X)];
        let mut direction = -simplex[0].place;
        for _ in 0..MOST_STEPS {
            let corner = Corner::farthest(bodies, direction);
            if corner.place.dot(direction) <= 0.0 {
                // Even the farthest one does not reach the origin.
                return None;
            }
            simplex.push(corner);
            match nearer(&simplex) {
                Search::Found(corners) => return Some(Self(corners)),
                Search::Go(rest, next) => (simplex, direction) = (rest, next),
            }
        }
        None
    }
}

/// What to do after a new corner.
enum Search {
    /// The origin is inside.
    Found([Corner; 4]),
    /// Which corners are still useful, and in which direction the next one should be.
    Go(Vec<Corner>, DVec3),
}
// ANCHOR_END: overlap

// ANCHOR: nearer
/// Keeps the part of the simplex that is nearest to the origin. C++: `NextSimplex`.
fn nearer(simplex: &[Corner]) -> Search {
    match *simplex {
        [b, a] => line(b, a),
        [c, b, a] => triangle(c, b, a),
        [d, c, b, a] => tetrahedron(d, c, b, a),
        _ => unreachable!("a simplex has two to four corners"),
    }
}

/// The origin is beside the line, or beyond its new end `a`. C++: `Line`.
fn line(b: Corner, a: Corner) -> Search {
    let (ab, to_origin) = (b.place - a.place, -a.place);
    if ab.dot(to_origin) > 0.0 {
        Search::Go(vec![b, a], beside(ab, to_origin))
    } else {
        Search::Go(vec![a], to_origin)
    }
}

/// The direction from an edge to the origin, at a right angle to the edge. If the
/// origin is on the edge, every such direction is as good. C++: `EdgeSearchDirection`.
fn beside(edge: DVec3, to_origin: DVec3) -> DVec3 {
    let direction = edge.cross(to_origin).cross(edge);
    let length = edge.length_squared();
    if direction.length_squared() > 1e-12 * length * length * to_origin.length_squared()
    {
        return direction;
    }
    let [x, y, z] = edge.abs().to_array();
    let axis = if y <= x && y <= z {
        DVec3::Y
    } else if z <= x && z <= y {
        DVec3::Z
    } else {
        DVec3::X
    };
    edge.cross(axis)
}

/// The origin is beyond an edge at `a`, or above or below the triangle. C++: `Triangle`.
fn triangle(c: Corner, b: Corner, a: Corner) -> Search {
    let [ab, ac, to_origin] = [b.place - a.place, c.place - a.place, -a.place];
    let normal = ab.cross(ac);
    if normal.cross(ac).dot(to_origin) > 0.0 {
        if ac.dot(to_origin) > 0.0 {
            Search::Go(vec![c, a], beside(ac, to_origin))
        } else {
            line(b, a)
        }
    } else if ab.cross(normal).dot(to_origin) > 0.0 {
        line(b, a)
    } else if normal.dot(to_origin) > 0.0 {
        Search::Go(vec![c, b, a], normal)
    } else {
        Search::Go(vec![b, c, a], -normal)
    }
}

/// The origin is outside of one of the three new faces, or inside. C++: `Tetrahedron`.
fn tetrahedron(d: Corner, c: Corner, b: Corner, a: Corner) -> Search {
    let [ab, ac, ad] = [b, c, d].map(|corner| corner.place - a.place);
    let is_outside = |normal: DVec3| normal.dot(-a.place) > 0.0;
    if is_outside(ab.cross(ac)) {
        triangle(c, b, a)
    } else if is_outside(ac.cross(ad)) {
        triangle(d, c, a)
    } else if is_outside(ad.cross(ab)) {
        triangle(b, d, a)
    } else {
        Search::Found([d, c, b, a])
    }
}
// ANCHOR_END: nearer

// ANCHOR: hit
/// Where two bodies touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// The shortest way out: the first body has to go against this direction.
    pub normal: DVec3,
    /// How far it has to go, in meters.
    pub depth: f64,
    /// The point of the first body that is deepest in the other one.
    pub place: DVec3,
}

/// A side of the polytope that grows inside of the difference. C++: `Face`.
#[derive(Clone, Copy)]
struct Face {
    corners: [Corner; 3],
    normal: DVec3,
    distance: f64,
    /// A side without an area looks nowhere.
    is_flat: bool,
}

impl Face {
    fn new([a, b, c]: [Corner; 3], inside: DVec3) -> Self {
        let normal = (b.place - a.place).cross(c.place - a.place);
        let length = normal.length();
        let is_flat = length <= 1e-8;
        let normal = if is_flat { normal } else { normal / length };
        let looks_in = normal.dot(a.place - inside) < 0.0;
        let normal = if looks_in { -normal } else { normal };
        Self {
            corners: if looks_in { [a, c, b] } else { [a, b, c] },
            normal,
            distance: normal.dot(a.place).max(0.0),
            is_flat,
        }
    }

    /// The point of the first body behind the point of this side that is nearest to the
    /// origin.
    fn own_point(&self) -> DVec3 {
        let [a, b, c] = self.corners;
        let [e0, e1] = [b, c].map(|corner| corner.place - a.place);
        let e2 = self.normal * self.distance - a.place;
        let [d00, d01, d11] = [e0.dot(e0), e0.dot(e1), e1.dot(e1)];
        let [d20, d21] = [e2.dot(e0), e2.dot(e1)];
        let determinant = d00 * d11 - d01 * d01;
        if determinant.abs() < 1e-12 {
            return a.own;
        }
        let v = (d11 * d20 - d01 * d21) / determinant;
        let w = (d00 * d21 - d01 * d20) / determinant;
        a.own * (1.0 - v - w) + b.own * v + c.own * w
    }
}
// ANCHOR_END: hit

// ANCHOR: depth
impl Overlap {
    /// How deep the bodies are in each other. This is the expanding polytope algorithm of
    /// van den Bergen. `None` if it does not come to an end.
    /// C++: `CollisionCore::Penetration`.
    pub fn hit(self, bodies: [Convex; 2]) -> Option<Hit> {
        /// In meters.
        const EXACT_ENOUGH: f64 = 0.01;
        let Self([a, b, c, d]) = self;
        let inside = (a.place + b.place + c.place + d.place) * 0.25;
        let mut faces = [[a, b, c], [a, c, d], [a, d, b], [b, d, c]]
            .map(|corners| Face::new(corners, inside))
            .to_vec();
        for _ in 0..MOST_STEPS {
            let sides = faces.iter().filter(|face| !face.is_flat);
            let nearest =
                *sides.min_by(|one, other| one.distance.total_cmp(&other.distance))?;
            let corner = Corner::farthest(bodies, nearest.normal);
            let beyond = nearest.normal.dot(corner.place) - nearest.distance;
            if beyond < EXACT_ENOUGH {
                return Some(Hit {
                    normal: nearest.normal,
                    depth: nearest.distance,
                    place: nearest.own_point(),
                });
            }
            // The new corner sees some of the sides. They go, and what remains is a hole.
            let mut rim: Vec<[Corner; 2]> = Vec::new();
            faces.retain(|face| {
                let sees = face.normal.dot(corner.place - face.corners[0].place) > 0.0;
                if face.is_flat || sees {
                    let [a, b, c] = face.corners;
                    for edge in [[a, b], [b, c], [c, a]] {
                        // An edge between two of them is not a part of the rim.
                        match rim.iter().position(|other| is_same(other, &edge)) {
                            Some(index) => {
                                rim.remove(index);
                            }
                            None => rim.push(edge),
                        }
                    }
                    return false;
                }
                true
            });
            let cap = rim.into_iter();
            faces.extend(cap.map(|[a, b]| Face::new([a, b, corner], inside)));
        }
        None
    }
}

/// Whether two edges are the same, in one direction or the other. C++:
/// `Edge::operator==`.
fn is_same([a, b]: &[Corner; 2], [c, d]: &[Corner; 2]) -> bool {
    let near =
        |one: &Corner, other: &Corner| one.place.distance_squared(other.place) < 1e-6;
    (near(a, c) && near(b, d)) || (near(a, d) && near(b, c))
}
// ANCHOR_END: depth

// ANCHOR: solid
/// A body that can be hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    /// The mass, in kilograms.
    pub mass: f64,
    /// The moments of inertia per kilogram, in m², about the axes of `turning`.
    pub inertia: DVec3,
    /// Where its center is, and how it moves.
    pub state: StateVector,
    /// How it points and turns.
    pub turning: Turning,
}

/// What a collision changes at once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kick {
    /// The way out of the other body, in meters.
    pub shift: DVec3,
    /// The change of the velocity, in m/s.
    pub velocity: DVec3,
    /// The change of the spin, along the axes of the body, in rad/s.
    pub spin: DVec3,
}

impl Solid {
    /// The velocity of a point. `lever` goes to it from the center.
    fn velocity_at(&self, lever: DVec3, kick: &Kick) -> DVec3 {
        let spin = self.turning.attitude * (self.turning.spin + kick.spin);
        self.state.velocity + kick.velocity + lever.cross(spin)
    }

    /// The change of the spin, along its own axes, for a push of one newton second.
    // The original turns no body faster than one with a quarter of the largest moment.
    fn turned(&self, lever: DVec3, push: DVec3) -> DVec3 {
        let least = DVec3::splat(0.25 * self.inertia.max_element());
        let inertia = self.inertia.max(least) * self.mass;
        (self.turning.attitude.inverse() * push.cross(lever)) / inertia
    }

    /// How easily a push at the end of a lever moves this point: the velocity in the
    /// direction of the push, for one newton second.
    fn ease(&self, lever: DVec3, push: DVec3) -> [f64; 2] {
        let spin = self.turning.attitude * self.turned(lever, push);
        [1.0 / self.mass, lever.cross(spin).dot(push)]
    }

    fn add(&self, kick: &mut Kick, lever: DVec3, push: DVec3) {
        kick.velocity += push / self.mass;
        kick.spin += self.turned(lever, push);
    }
}

impl Hit {
    /// How fast two bodies come together there, in m/s.
    pub fn closing(&self, bodies: [&Solid; 2]) -> f64 {
        let [own, other] = bodies.map(|body| {
            let lever = self.place - body.state.position;
            body.velocity_at(lever, &Kick::default())
        });
        (own - other).dot(self.normal)
    }
}
// ANCHOR_END: solid

// ANCHOR: bounce
/// What the surfaces of two bodies do to each other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    /// The part of the speed that is left after the collision.
    pub restitution: f64,
    /// The coefficient of friction.
    pub friction: f64,
}

impl Grip {
    /// Between two ships.
    pub const HULLS: Self = Self {
        restitution: 0.2,
        friction: 0.15,
    };
}

/// What a hit does to two bodies. `step` is the length of the time step, in seconds.
/// C++: `Vessel::ResolveCollisionWith`.
pub fn bounce(bodies: [&Solid; 2], hit: &Hit, grip: Grip, step: f64) -> [Kick; 2] {
    /// The deepest point counts only up to here, in meters.
    const DEEPEST: f64 = 2.0;
    /// So much faster can a body spin after it, in rad/s.
    const MOST_SPIN: f64 = 10.0;
    let [own, other] = bodies;
    let mut kicks = [Kick::default(); 2];
    // From here on, the normal points from the other body to this one.
    let normal = -hit.normal;
    let levers = bodies.map(|body| hit.place - body.state.position);
    let speed = |kicks: &[Kick; 2]| {
        own.velocity_at(levers[0], &kicks[0]) - other.velocity_at(levers[1], &kicks[1])
    };
    // How easily a push along a direction changes this speed: by the masses, and by
    // turning.
    let ease = |direction: DVec3| {
        let [a, b] = [
            own.ease(levers[0], direction),
            other.ease(levers[1], direction),
        ];
        [(a[0] + b[0] + a[1] + b[1]).max(1e-8), a[1] + b[1]]
    };
    let push = |kicks: &mut [Kick; 2], push: DVec3| {
        own.add(&mut kicks[0], levers[0], push);
        other.add(&mut kicks[1], levers[1], -push);
    };

    // ANCHOR: away
    // Away from each other.
    let closing = speed(&kicks).dot(normal);
    let [whole, turning] = ease(normal);
    let mut pushed = 0.0;
    if closing < 0.0 {
        // The part that comes from the spin counts only as far as the push can turn them.
        let straight = (own.state.velocity - other.state.velocity).dot(normal);
        let straight = straight.min(0.0);
        let turned = (closing - straight).min(0.0);
        let closing = (straight + turning / whole * turned).max(closing);
        pushed = -(1.0 + grip.restitution) * closing / whole;
        push(&mut kicks, normal * pushed);
    }
    // ANCHOR_END: away

    // ANCHOR: along
    // Along each other.
    let sliding = speed(&kicks).reject_from_normalized(normal);
    let slip = sliding.length();
    if slip > 1e-4 {
        let along = sliding / slip;
        let rub = (slip / ease(along)[0]).min(grip.friction * pushed);
        push(&mut kicks, -along * rub);
    }
    // ANCHOR_END: along

    // Bodies that lie on each other stop spinning on the spot.
    if closing > -0.5 && closing <= 0.0 {
        let axes = bodies.map(|body| body.turning.attitude.inverse() * normal);
        let inverse = bodies.map(|body| {
            let least = DVec3::splat(0.25 * body.inertia.max_element());
            (body.inertia.max(least) * body.mass).recip()
        });
        let ease: f64 = (0..2).map(|i| (axes[i] * inverse[i]).dot(axes[i])).sum();
        let spins = bodies.map(|body| body.turning.attitude * body.turning.spin);
        let twist = (spins[0] - spins[1]).dot(normal);
        let brake = twist * (3.0 * step).min(0.3) / ease;
        kicks[0].spin -= axes[0] * inverse[0] * brake;
        kicks[1].spin += axes[1] * inverse[1] * brake;
    }

    // No collision makes a body spin wildly.
    for (body, kick) in bodies.iter().zip(&mut kicks) {
        let spin = body.turning.spin + kick.spin;
        let most = body.turning.spin.length() + MOST_SPIN;
        kick.spin = spin.clamp_length_max(most) - body.turning.spin;
    }

    // Out of each other: the lighter one moves more. A wall, whose mass is infinite,
    // stays.
    let out = normal * hit.depth.min(DEEPEST) * 1.01;
    let share = if other.mass.is_finite() {
        other.mass / (own.mass + other.mass)
    } else {
        1.0
    };
    kicks[0].shift = out * share;
    kicks[1].shift = -out * (1.0 - share);
    kicks
}
// ANCHOR_END: bounce

#[cfg(test)]
mod tests {
    use glam::{DMat3, DQuat};
    use orbiter_golden::{Value, assert_near, cases, number, numbers, section};

    use super::*;

    fn vector(value: &Value) -> DVec3 {
        numbers::<3>(value).into()
    }

    fn cloud(value: &Value) -> Vec<DVec3> {
        cases(value).iter().map(vector).collect()
    }

    // ANCHOR: test_golden
    #[test]
    fn bodies_touch_as_in_the_original() {
        for case in cases(&section("collision", "hulls")) {
            let clouds = [cloud(&case["a"]), cloud(&case["b"])];
            let [mut a, b] =
                [&clouds[0], &clouds[1]].map(|cloud| Convex::from(&cloud[..]));
            a.margin = number(&case["margin"]);
            let overlap = Overlap::find([a, b]);
            assert_eq!(overlap.is_some(), case["hit"] == true);
            if let Some(normal) = case.get("normal") {
                let hit = overlap.and_then(|overlap| overlap.hit([a, b]));
                let hit = hit.expect("a depth");
                assert_near(hit.normal, numbers(normal), 1e-12);
                assert_near([hit.depth], [number(&case["depth"])], 1e-12);
                assert_near(hit.place, numbers(&case["place"]), 1e-12);
            }
        }
    }
    // ANCHOR_END: test_golden

    fn solid(value: &Value) -> Solid {
        let [x, y, z] = ["x", "y", "z"].map(|axis| vector(&value[axis]));
        Solid {
            mass: number(&value["mass"]),
            inertia: vector(&value["pmi"]),
            state: StateVector {
                position: vector(&value["position"]),
                velocity: vector(&value["velocity"]),
            },
            turning: Turning {
                attitude: DQuat::from_mat3(&DMat3::from_cols(x, y, z)),
                spin: vector(&value["spin"]),
            },
        }
    }

    // ANCHOR: test_impulse
    #[test]
    fn they_push_each_other_as_in_the_original() {
        for case in cases(&section("collision", "impulse")) {
            let [a, b] = ["a", "b"].map(|ship| solid(&case[ship]));
            let hit = Hit {
                normal: -vector(&case["normal"]),
                depth: number(&case["depth"]),
                place: vector(&case["place"]),
            };
            let kicks = bounce([&a, &b], &hit, Grip::HULLS, number(&case["step"]));
            for (kick, ship) in kicks.iter().zip(["A", "B"]) {
                let golden =
                    |key: &str| numbers(&case[format!("{key}{ship}").as_str()]);
                assert_near(kick.shift, golden("shift"), 1e-12);
                assert_near(kick.velocity, golden("vel"), 1e-10);
                assert_near(kick.spin, golden("spin"), 1e-10);
            }
        }
    }
    // ANCHOR_END: test_impulse

    // ANCHOR: test_momentum
    #[test]
    fn nothing_is_lost_but_energy() {
        for case in cases(&section("collision", "impulse")) {
            let bodies = ["a", "b"].map(|ship| solid(&case[ship]));
            let hit = Hit {
                normal: -vector(&case["normal"]),
                depth: 0.0,
                place: vector(&case["place"]),
            };
            let kicks = bounce([&bodies[0], &bodies[1]], &hit, Grip::HULLS, 0.01);
            let momentum = |body: &Solid, kick: &Kick| body.mass * kick.velocity;
            let [own, other] = [0, 1].map(|i| momentum(&bodies[i], &kicks[i]));
            assert!((own + other).length() < 1e-9 * own.length().max(1e-9));

            let energy = |body: &Solid, kick: &Kick| {
                let velocity = body.state.velocity + kick.velocity;
                let spin = body.turning.spin + kick.spin;
                // The same moments that the push has turned.
                let least = DVec3::splat(0.25 * body.inertia.max_element());
                let turning = (body.inertia.max(least) * spin).dot(spin);
                body.mass * (velocity.length_squared() + turning) / 2.0
            };
            let sum = |kicks: [Kick; 2]| {
                energy(&bodies[0], &kicks[0]) + energy(&bodies[1], &kicks[1])
            };
            assert!(sum(kicks) <= sum([Kick::default(); 2]) * (1.0 + 1e-12));
        }
    }
    // ANCHOR_END: test_momentum
}
