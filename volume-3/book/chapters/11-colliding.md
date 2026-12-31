# Chapter 11 · Colliding

On June 25, 1997, a freighter without a crew flew toward the space station Mir. A cosmonaut in the
station steered it with joysticks and a television picture. It sailed past the port, hit a solar
array and bounced into the module *Spektr*. Air began to escape through a hole in the wall. The crew
closed the hatch in time, and *Spektr* stayed without air until the end of the station.

In Orbiter, nothing would have happened. For twenty-five years its ships flew through each other
like ghosts. In October 2026 the original learned to collide. It is the youngest part of its
physics, and it brought some of the most elegant algorithms of computational geometry with it.

**In this chapter you will learn:**

- how to rule out nearly all pairs of ships with a formula for the closest approach
- how to decide if two convex bodies overlap by looking at a single point
- how deep they are in each other, and which way leads out
- how one push changes two velocities and two rotations
- why fast ships fall through walls, and how to prevent it
- why ports and payloads need an exception

A collision asks three questions. Could these two touch at all? Do they touch, and where? And what
happens then? Each has its own method, and the first one has to be the fastest.

## Could they touch?

![Two ships as spheres. If the spheres stay apart at the closest approach, nothing else has to be computed.](../images/ch11-approach.svg)

Put a sphere around each ship that is large enough for all of it. As long as the spheres do not
touch, the ships do not either, and the distance of two spheres is easy to compute.

But we have to look at the whole step and not only at its end. Let $\mathbf{r}$ be the way from one
ship to the other, and $\mathbf{v}$ how fast this way changes. If both fly straight on, the square
of their distance after the time $t$ is

$$
d^2(t) = (\mathbf{r} + \mathbf{v}t)^2 = r^2 + 2\thinspace \mathbf{r}\cdot\mathbf{v}\thinspace t + v^2 t^2.
$$

This is a parabola. Its lowest point is where the derivative is zero:

$$
t^* = -\frac{\mathbf{r}\cdot\mathbf{v}}{v^2}.
$$

If $t^\ast$ is outside the step, the nearer end of the step decides. Our program looks at the ships
when they have moved already. So it starts at the end of the step and goes *back*, and it does not
count seconds but parts of the step:

```rust
/// The way from the first ship to the second one, and how it has changed during the step.
fn between(world: &World, [one, other]: [Entity; 2]) -> Option<(DVec3, DVec3)> {
    let center = world.get::<Orbits>(one)?.0;
    let motions = motions(world, &[one, other], center);
    let [(_, _, one, _), (_, _, other, _)] = motions[..] else {
        return None;
    };
    let step = world.resource::<Clock>().step();
    let away = other.position - one.position;
    Some((away, (other.velocity - one.velocity) * step))
}

/// The smallest distance during a step that ends at `away`, after a straight way.
fn nearest(away: DVec3, way: DVec3) -> f64 {
    let back = away.dot(way) / way.length_squared();
    // Without a way, this is no number, and the end is as good as every other moment.
    let back = if back.is_nan() {
        0.0
    } else {
        back.clamp(0.0, 1.0)
    };
    (away - way * back).length()
}

/// The hull of a ship with an attitude, at a place.
fn placed(
    world: &World,
    ship: Entity,
    attitude: DQuat,
    position: DVec3,
) -> Option<Placed> {
    let shell = world.get::<Shell>(ship)?;
    let states = world
        .get::<AnimationStates>(ship)
        .map(AnimationStates::states);
    let shape = world.get::<Shape>(ship).zip(states.as_deref());
    let moving = shape.map(|(shape, states)| (&shape.animations, states));
    Some(Placed::new(&shell.hull, moving, attitude, position))
}
```

For most pairs of ships this is all. The others are now less than five meters away from a contact of
their spheres, and we have to look at them more closely.

## Do they touch?

Let us begin with the simplest kind of body. A body is **convex** if the straight line between any
two of its points is inside of it. A ball, a box and an egg are convex, a cup and a banana are not.
A convex body with flat sides is given by its corners alone, in any order. We need no faces and no
edges:

```rust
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
```

`margin` and `trail` will be useful later. The method `farthest` is the only question that anybody
will ask such a body: which of your points is the farthest in this direction? It takes one dot
product for each corner.

Two bodies $A$ and $B$ overlap if they have a point in common: some point $\mathbf{a}$ of the one is
some point $\mathbf{b}$ of the other, so $\mathbf{a} - \mathbf{b} = \mathbf{0}$. Now take *all*
differences $\mathbf{a} - \mathbf{b}$, for every point of $A$ and every point of $B$. They form a
new body, the **Minkowski difference** $A - B$. The two bodies overlap if the new one contains the
origin.

![Subtract every point of one body from every point of the other. The two overlap if the result contains the origin, and the way to its edge is the way out for B.](../images/ch11-minkowski.svg)

What have we won? We had a question about two bodies, and now we have a question about one body and
one point. If $A$ and $B$ are convex, $A - B$ is convex, too. The bad news is that it has a lot of
corners: two hulls with 100 corners each have 10,000 differences. The good news is that we do not
have to compute them. The farthest point of $A - B$ in a direction is the farthest point of $A$ in
this direction, minus the point of $B$ that is farthest in the *opposite* direction:

```rust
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
```

So we have a body that we cannot see, but we may ask it for its farthest point in any direction.
Does it contain the origin? Elmer Gilbert, Daniel Johnson and Sathiya Keerthi found in 1988 how to
answer this with a handful of questions. After their initials, the method is called **GJK**.

### A walk toward the origin

It is easier to follow in the plane. This is the whole algorithm for flat bodies, from the program
`ch11_gjk`:

```rust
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
```

Take any corner of $A - B$. The origin is somewhere else, so look from the corner toward the origin
and ask for the farthest point in this direction. There are two cases.

- The new point has not reached the origin. The test for this is `next.dot(direction) <= 0`. It was
  the farthest one, so nothing of $A - B$ is beyond it, and the origin is outside. We are done.
- It is beyond the origin. Then the origin may be inside, and we keep the point.

With three points we have a triangle, and the origin is in it or not. If not, it is beyond one of
the two sides that the last point has brought. (It cannot be beyond the oldest side, because from
there we came.) We drop the point that is not on this side, look from the side toward the origin,
and ask again.

The program does it with the two bodies of the picture, first apart, then overlapping:

```text
B is moved by (3.1, 0.6)
  begin at [-0.60, 0.90]
  look along [0.60, -0.90]: [-1.60, -2.70]
  look along [3.60, -1.00]: [-0.90, -0.70]
  they touch: false
B is moved by (1.35, 0.35)
  begin at [1.15, 1.15]
  look along [-1.15, -1.15]: [-3.75, -0.95]
  look along [2.10, -4.90]: [0.15, -2.45]
  they touch: true
```

In the first case, the triangle would need a point below and to the right of the origin, and the
farthest one in this direction is $(-0.9, -0.7)$. In the second case, three corners are enough. Of
the twelve differences between four corners and three, the program has looked at three.

In space, the triangle becomes a tetrahedron with four corners, and there are more cases, but the
idea is the same:

```rust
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
```

The function `nearer` does what the example does with its triangle: it keeps the part of the simplex
that is nearest to the origin, which can be a point, an edge or a triangle, and says where to look
next. **Simplex** is the common name of all these: the simplest body with one, two, three or four
corners.

### Which way is out?

If two ships overlap, we want to know more. How deep are they in each other, and in which direction
do they have to go to be free again?

The picture has the answer already. Moving $B$ by some way moves all of $A - B$ by the same way
backward. The ships are free as soon as the origin is no longer inside. So the shortest way out for
$B$ is the way from the origin to the nearest side of $A - B$, and $A$ can go the same way backward
instead. Its length is the **depth**, and its direction is at a right angle to that side. This is
the **normal** of the contact.

We do not know the sides of $A - B$. But GJK has left a tetrahedron with the origin inside, and that
is a beginning. Its nearest side is perhaps a side of $A - B$, perhaps not. Ask for the farthest
point in the direction of this side. If it is not farther away than the side itself, there is
nothing beyond, and we have found it. If it is, the tetrahedron grows: the new corner replaces all
sides that it can see. Then ask again:

```rust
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

/// Whether two edges are the same, in one direction or the other.
/// C++: `Edge::operator==`.
fn is_same([a, b]: &[Corner; 2], [c, d]: &[Corner; 2]) -> bool {
    let near =
        |one: &Corner, other: &Corner| one.place.distance_squared(other.place) < 1e-6;
    (near(a, c) && near(b, d)) || (near(a, d) && near(b, c))
}
```

This is the **expanding polytope algorithm**, EPA, which Gino van den Bergen published in 2001. A
polytope is a body with flat sides. Ours has more of them after every round, and it stops when one
centimeter does not matter any more.

Here is the result for two cubes that we can check by hand:

```text
two cubes with sides of 2 m
between the centers   depth   way out for the first one
2.1 0.0 0.0           none
1.9 0.0 0.0           0.10 m   [-0.10, 0.00, 0.00]
1.9 1.8 0.3           0.10 m   [-0.10, 0.00, 0.00]
```

The third pair is remarkable. The cubes touch only at an edge, they overlap by 10 centimeters in
$x$, by 20 in $y$ and by 1.7 meters in $z$. The shortest way out is the first one.

## Ships are not convex

A Delta-glider has wings, and a station has arms. If we took the convex body around the whole of the
International Space Station, a ship could not come nearer than its solar arrays, and nobody could
dock.

The solution is to cut the ships into pieces, and nature helps. A designer does not build a ship out
of one surface. There is a hull, and beside it a wheel, a hatch, a tank and an antenna, each of them
a closed surface of its own. The triangles of one part share their corners, and those of different
parts do not. So we collect triangles that hang together, and take the convex body around each
group:

```rust
/// The corners of all parts of a group that hang together.
fn connected(group: &MeshGroup) -> Vec<Vec<DVec3>> {
    // Two corners at the same place are one, even if they have different pictures.
    let mut places = BTreeMap::new();
    let corners: Vec<usize> = group
        .corners
        .iter()
        .map(|corner| {
            let next = places.len();
            *places.entry(key(corner.place)).or_insert(next)
        })
        .collect();

    // Every place names another one of its part, or itself if it speaks for the part.
    let mut leaders: Vec<usize> = (0..places.len()).collect();
    fn leader(leaders: &mut [usize], mut place: usize) -> usize {
        while leaders[place] != place {
            leaders[place] = leaders[leaders[place]];
            place = leaders[place];
        }
        place
    }
    let triangles = group.triangles.iter().filter_map(|triangle| {
        let [a, b, c] =
            triangle.map(|corner| corners.get(usize::from(corner)).copied());
        Some([a?, b?, c?])
    });
    let triangles: Vec<_> = triangles.collect();
    for &[a, b, c] in &triangles {
        for other in [b, c] {
            let [one, other] = [a, other].map(|place| leader(&mut leaders, place));
            leaders[one.max(other)] = one.min(other);
        }
    }

    let used: BTreeSet<usize> = triangles.iter().flatten().copied().collect();
    let mut parts: BTreeMap<usize, BTreeMap<[i64; 3], DVec3>> = BTreeMap::new();
    for (corner, &place) in group.corners.iter().zip(&corners) {
        if used.contains(&place) {
            let part = parts.entry(leader(&mut leaders, place)).or_default();
            part.entry(key(corner.place)).or_insert(corner.place);
        }
    }
    let parts = parts.into_values().map(|part| {
        let mut points: Vec<_> = part.into_values().collect();
        if let [a, b, c] = points[..] {
            // A single triangle gets a little body.
            let normal = (b - a).cross(c - a).try_normalize().unwrap_or(DVec3::Y);
            points.push((a + b + c) / 3.0 + normal * SAME);
        }
        points
    });
    parts.collect()
}
```

The algorithm is known as **union-find**. Every corner begins as the leader of a group of one. A
triangle makes its three corners one group, so the leaders of the three groups choose one of
themselves. In the end, corners with the same leader belong together. The function `leader` also
makes the way to the leader shorter while it walks along, and that keeps it fast.

These are the hulls of some ships from the original's files:

```text
the hulls of some ships
               pieces   corners   reach
ShuttlePB          11       138   3.9 m
DeltaGlider       215      6522  11.6 m
HST               125      2623   9.8 m
ISS               266      2822  67.0 m
Mir               110      4635  23.0 m
```

Each piece belongs to a group of a mesh, and it moves with this group. When the wheels of a glider
come out, their pieces come out, too. Two hulls with 200 pieces have 40,000 pairs, but GJK sees few
of them. Each piece also has a box around it whose sides are parallel to the axes. Two such boxes
are compared with six numbers, and only if they touch, somebody asks for a farthest corner.

## What happens then?

We know where the ships touch, and in which direction they have to part. Now they should bounce. A
real collision takes a few milliseconds, with huge forces, and metal bends. For our purpose only the
sum counts: the force multiplied by the time, which is called the **impulse**. It changes the
momentum of one ship by $\mathbf{J}$, and that of the other one by $-\mathbf{J}$, whatever happens
in between.

Take two ships that do not turn and that come toward each other along one line with the closing
speed $v$. The impulse $J$ changes their velocities by $J/m_1$ and $J/m_2$. How large is it? We have
to say how much of the closing speed is left when they fly apart. This part is called the **restitution**
$e$: 1 for a perfect rubber ball, 0 for a lump of clay. The speeds before and after differ by
$(1 + e)\thinspace v$, and so

$$
J = \frac{(1 + e)\thinspace  v}{\dfrac{1}{m_1} + \dfrac{1}{m_2}}.
$$

Ships do turn, and they rarely meet head-on. An impulse at a lever $\mathbf{s}$ from the center of
mass also turns the ship, as in Volume 2, Chapter 1. This makes the contact point *softer*: it gives
way more easily than the center would. The point of a ship gets the additional velocity

$$
k = \mathbf{n}\cdot\left[\left(I^{-1}(\mathbf{s}\times\mathbf{n})\right)\times\mathbf{s}\right]
$$

in the direction of the normal $\mathbf{n}$ for an impulse of one newton second along $\mathbf{n}$.
(Both products change their order in our left-handed world, and that changes nothing.) The $k$ of
both ships go into the denominator, beside $1/m_1$ and $1/m_2$. In the program, `ease` computes
these four numbers, and the impulse follows:

```rust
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
```

If the ships move apart already, nothing happens. That is important: after a collision they may
still overlap a little for some steps, and must not be pushed a second time.

The four lines before `pushed` are the original's caution. A ship that spins fast touches the other
one with a fast corner, and this speed counts only as far as the push can change it by turning the
ships.

Then there is friction, as in Chapter 10. The surfaces rub along each other, and this gives an
impulse across the normal. It can stop the sliding, but it is never larger than $\mu J$:

```rust
// Along each other.
let sliding = speed(&kicks).reject_from_normalized(normal);
let slip = sliding.length();
if slip > 1e-4 {
    let along = sliding / slip;
    let rub = (slip / ease(along)[0]).min(grip.friction * pushed);
    push(&mut kicks, -along * rub);
}
```

The original uses $e = 0.2$ and $\mu = 0.15$ for all ships. Restitution is not a constant of nature.
It depends on the material, on the shape and on the speed. But a ship is closer to a car than to a
ball, and the bumpers of a car that hits a wall do not throw it back with much speed.

### Together

In orbit, the numbers become these:

```text
something hits a Delta-glider in orbit
                          before          after   spin of both     energy
glider, wing tips       1.00 m/s     0.63 m/s    3.9   4.2 °/s     66 %
glider, from above      1.00 m/s    -0.32 m/s    1.1   1.4 °/s     13 %
PB, from above          1.00 m/s    -0.19 m/s    0.1   3.2 °/s      5 %
PB, at the nose         1.00 m/s     0.07 m/s    1.1   6.6 °/s     32 %
PB, ten times faster   10.00 m/s    -1.89 m/s    0.7  32.3 °/s      5 %
```

The speed is that of the other ship, as the glider sees it, along its old way. A ship that bounces
back has a negative speed.

- *Wing tips.* The gliders touch only with the fins at the ends of their wings, far behind their
  centers. Most of the impulse goes into the turn. Both ships begin to spin with four degrees per
  second, and go on past each other.
- *From above.* The third line is the simplest one. The ShuttlePB comes down on the back of the
  glider, almost in the middle, and goes up again with a fifth of its speed. Of its energy,
  $e^2 = 4$ percent are left, and a little spin. The glider hardly notices it, because it has about
  twenty times the mass.
- *Glider from above.* The upper glider hits the lower one with the nose first, then with the belly,
  and at last with its wings on the two fins, on one side and on the other. These six pushes happen
  within a second. Every one of them takes energy away, and yet the ships part faster than after a
  single one. The first push has turned them, and the later ones change this turn into speed again.
- *At the nose.* The same ShuttlePB hits the glider six meters ahead of its center with its own
  tail. Both give way there and begin to turn. One and a half seconds later the ShuttlePB touches
  the nose of the glider again, is pushed up and forward, and slides off.
- *Ten times faster.* Everything is ten times faster afterwards, too, and the energy that is left is
  the same part. The formula is linear, and it knows no speed at which metal breaks.

## Too fast to see

A computer sees the world only at the end of a step. At 50 steps per second, a ship with 100 meters
per second moves two meters per step. If it is longer than that, it cannot miss a wall. At 1,000
meters per second it moves 20 meters. It is before the wall in one step and behind it in the next
one, and nobody has ever seen it inside. The ship has **tunneled**.

![A ship that moves farther in one step than the wall is thick is never seen inside the wall. The volume that it sweeps is.](../images/ch11-tunnel.svg)

Here the difference of Minkowski has a present for us. We do not ask for the ship, but for
everything that it has swept over during the step. This is again a convex body: the sum of the ship
and a line, its way. The farthest point of a sum is the sum of the farthest points, and the farthest
point of a line is one of its two ends. That is the field `trail` of `Convex`. It costs one more dot
product.

If the swept body does not touch the wall, neither did the ship at any time. If it does, we want to
know when. Take half of the way: does this part touch? If yes, take half of it, if not, add the half
of the rest, and so on. After twenty questions, a kilometer has become a millimeter:

```rust
impl Placed {
    /// The first contact on the way.
    // DIVERGES: the original looks only at the end of the step, where a fast ship can
    // be on the other side already.
    fn meet_on_the_way(
        &self,
        other: &Self,
        way: DVec3,
        counts: impl Fn(&Hit) -> bool,
    ) -> Option<Meeting> {
        /// After so many halves, a kilometer is less than a millimeter.
        const HALVES: usize = 20;
        /// In meters. The depth has the same error.
        const INTO: f64 = 0.02;
        let meetings = self.near(other, way, 0.0).filter_map(|[own, points]| {
            let start: Vec<_> = own.iter().map(|point| point - way).collect();
            // The body with the trail of a part of the way.
            let bodies = |part: f64| {
                let own = Convex {
                    trail: way * part,
                    ..start.as_slice().into()
                };
                [own, points.into()]
            };
            let touches = |part: f64| Overlap::find(bodies(part)).is_some();
            if !touches(1.0) {
                return None;
            }
            let touches_at_once = touches(0.0);
            let first = if touches_at_once {
                0.0
            } else {
                let [_, first] = (0..HALVES).fold([0.0, 1.0], |[free, touching], _| {
                    let middle = (free + touching) / 2.0;
                    if touches(middle) {
                        [free, middle]
                    } else {
                        [middle, touching]
                    }
                });
                (first + INTO / way.length()).min(1.0)
            };
            let there: Vec<_> = start.iter().map(|point| point + way * first).collect();
            let bodies = [Convex::from(&there[..]), points.into()];
            let hit = Overlap::find(bodies)?.hit(bodies)?;
            if touches_at_once && hit.normal.dot(way) <= 0.0 {
                // They are on their way out.
                return None;
            }
            // Seen from the end of the step, everything is a little farther.
            let place = hit.place + way * (1.0 - first);
            let hit = Hit { place, ..hit };
            counts(&hit).then_some(Meeting {
                hit,
                rest: 1.0 - first,
            })
        });
        meetings.max_by(|one, other| one.rest.total_cmp(&other.rest))
    }
}
```

> [!NOTE]
> **Different from the original.** The original looks for contacts only at the end of each step. It
> reduces the time warp to 1 when two ships are near, and most pairs that meet by chance are slow
> enough. A ship that comes with several hundred meters per second can pass through another one
> there. Here it hits.

The example lets a ship of four meters fly at a wall of 20 centimeters a thousand times, each time
from a slightly different start:

```text
a ship of 4 m and a wall of 20 cm, at 50 steps per second
   speed   way per step   seen at the end of a step   seen on the way
    10 m/s      0.2 m               100.0 %              100.0 %
   100 m/s      2.0 m               100.0 %              100.0 %
   300 m/s      6.0 m                70.0 %              100.0 %
  1000 m/s     20.0 m                20.9 %              100.0 %
 10000 m/s    200.0 m                 2.1 %              100.0 %
```

At 300 meters per second and more, the chance to be seen is the length of the ship and the wall
together, 4.2 meters, divided by the way in one step. With the sweep, it is always certain.

On February 10, 2009, two satellites met over Siberia with almost 12 kilometers per second, one of
them in use and one long out of service. It was the first time that two whole satellites hit each
other, and more than 2,000 pieces of them were large enough to be tracked. No bounce describes this.
Whoever hits something with more than 500 meters per second does not survive it, and both ships
disappear from the world.

## In Orbiter

`CollisionCore.cpp` contains GJK and EPA, and it knows nothing of ships. It is the work of a
contributor with the name EvESpirit, who also wrote the description in the technical reference of
the original. Everything else is in `Vessel.cpp`: the hulls, the pairs, the impulse, and many rules
for special cases. Our normal, our depth and our impulse are the same as those of the original, but
some of the rules around them are our own.

The original looks at a pair of ships only if both fly near the same planet, and not if both have
landed or belong to the same composite. Ships are cut into pieces as here. An addon can say that its
ship is not convex. Then the original tests single points against single triangles, which our
program does not do. The option *Vessel collision* of the Launchpad switches all of this off.

There are also collisions with the buildings of a base. They need bases, and we have none before the
next chapter.

## In the simulation

A ship gets its hull when it is loaded:

```rust
/// The shape of a ship for everybody who hits it. A ship without it is a ghost.
#[derive(Component, Clone, Debug)]
#[component(immutable)]
pub struct Shell {
    hull: Arc<Hull>,
    /// How far it reaches from the center, in meters.
    reach: f64,
}

impl Shell {
    /// The shell of a ship with this hull.
    pub fn new(hull: Hull) -> Self {
        Self {
            reach: hull.reach(),
            hull: Arc::new(hull),
        }
    }
}

/// So near do ships have to be before anybody looks closer, in meters.
const NEAR: f64 = 5.0;

/// So far do ghosts have to part, in meters.
const PARTED: f64 = 0.25;

/// Nobody survives a collision with this speed, in m/s.
const DEADLY: f64 = 500.0;

/// How two ships feel each other that are not connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pair {
    /// They cannot fly through each other.
    Solid,
    /// They were in each other when they became a pair. Until they have parted, nothing
    /// happens. C++: `s_disabledCollisionPairs`.
    Ghosts,
}

/// What the world knows about collisions.
#[derive(Resource, Debug)]
pub struct Collisions {
    /// Whether there are any. C++: `CfgPhysicsPrm.bVesselCollision`.
    pub enabled: bool,
    /// All pairs that were near each other in the last step.
    pairs: BTreeMap<[Entity; 2], Pair>,
}

impl Default for Collisions {
    fn default() -> Self {
        Self {
            enabled: true,
            pairs: BTreeMap::new(),
        }
    }
}

impl Collisions {
    /// A world of ghosts.
    pub fn none() -> Self {
        Self {
            enabled: false,
            ..Self::default()
        }
    }

    /// After a jump, any two ships can be in each other.
    pub(crate) fn forget(&mut self) {
        self.pairs.clear();
    }
}
```

The system `collide` runs at the end of a step. All ships are at their new places then, those that
are docked and those that are carried, too. `near` makes a list of all pairs of ships that could
have met. They are in a fixed order, because the result of three ships in one heap depends on who
comes first. How to find these pairs among a thousand ships without trying all is a story for
Volume 4, Chapter 13:

```rust
/// Finds all ships that have hit each other or a building in this step, and lets them
/// bounce.
/// C++: `Vessel::PostUpdate`.
pub(crate) fn collide(
    world: &mut World,
    ships: &mut QueryState<Entity, (With<Ship>, With<Shell>)>,
    bases: &mut QueryState<Entity, With<Walls>>,
) {
    let mut collisions = world.resource_mut::<Collisions>();
    let before = take(&mut collisions.pairs);
    if !collisions.enabled {
        return;
    }
    let mut ships: Vec<_> = ships.iter(world).collect();
    let mut bases: Vec<_> = bases.iter(world).collect();
    // A query promises no order.
    ships.sort_unstable();
    bases.sort_unstable();
    let mut pairs = BTreeMap::new();
    for pair in near(world, &ships) {
        if let Some(now) = meet(world, pair, before.get(&pair).copied()) {
            pairs.insert(pair, now);
        }
    }
    for pair in ships
        .iter()
        .flat_map(|&ship| bases.iter().map(move |&it| [ship, it]))
    {
        if let Some(now) = meet_walls(world, pair, before.get(&pair).copied()) {
            pairs.insert(pair, now);
        }
    }
    world.resource_mut::<Collisions>().pairs = pairs;
}

/// All pairs of ships that were perhaps near each other during the step, in order.
fn near(world: &World, ships: &[Entity]) -> Vec<[Entity; 2]> {
    let step = world.resource::<Clock>().step();
    let state = |ship: Entity| world.get::<State>(ship).copied();
    let Some(first) = ships.iter().copied().find_map(state) else {
        return Vec::new();
    };
    let spans = ships.iter().map(|&ship| {
        // Seen from the first ship. As seen from the Sun, all of them fly far in a step.
        let State { position, velocity } = state(ship).unwrap_or_default();
        let way = (velocity - first.velocity) * step;
        let reach = world.get::<Shell>(ship).map_or(0.0, |shell| shell.reach);
        Span::new(position - first.position, way, reach + NEAR)
    });
    let pairs = neighbors(&spans.collect::<Vec<_>>());
    pairs
        .into_iter()
        .map(|pair| pair.map(|place| ships[place]))
        .collect()
}

/// Looks at one pair, and says what it is from now on. Ships that are connected, or that
/// both stand on the ground, are none. C++: `Vessel::ResolveCollisionWith`.
fn meet(world: &mut World, pair: [Entity; 2], before: Option<Pair>) -> Option<Pair> {
    let leads = pair.map(|ship| lead_of(world, first_carrier(world, ship)));
    let stand = leads
        .iter()
        .all(|&lead| world.get::<Landed>(lead).is_some());
    // A film goes on as it was recorded.
    let is_shown = leads.iter().any(|&lead| is_playing(world, lead));
    if leads[0] == leads[1] || stand || is_shown {
        return None;
    }
    let (away, way) = between(world, pair)?;
    let [own, other] = pair.map(|ship| world.get::<Shell>(ship));
    if nearest(away, way) > own?.reach + other?.reach + NEAR {
        return None;
    }

    // In axes that do not turn.
    let attitudes = pair.map(|ship| world.get::<Attitude>(ship));
    let own = placed(world, pair[0], attitudes[0]?.0.attitude, DVec3::ZERO)?;
    let there = |place| placed(world, pair[1], attitudes[1]?.0.attitude, place);
    let other = there(away)?;
    let is_ghost = match before {
        // Whoever comes from far away was not in the other when the step began.
        None => own.touches(&there(away - way)?, 0.0),
        Some(Pair::Ghosts) => own.touches(&other, PARTED),
        Some(Pair::Solid) => false,
    };
    if is_ghost {
        return Some(Pair::Ghosts);
    }
    // From here on, a long step could hide too much.
    let mut clock = world.resource_mut::<Clock>();
    if clock.warp() > 1.0 {
        clock.set_warp(1.0, 0.0);
    }
    let ports = meeting_ports(world, pair);
    if let Some(meeting) = own.meet(&other, -way, |hit| !is_docking(&ports, hit)) {
        part(world, pair[0], leads, &meeting);
    }
    Some(Pair::Solid)
}
```

Here you find the three questions again: `nearest` for the first one, `Placed::meet` for the second
one, and `part` for the third. Everything else is about ships that touch and must not bounce. There
are more of them than one would think.

**Ghosts.** Some scenarios begin with a ship in a hangar, or with two ships at the same place. These
files are older than collisions, and nobody has seen a problem in them. A satellite in the payload
bay of a shuttle touches the walls when it is let go. And when two ships undock, they still touch at
their ports. All these cases have something in common: the two overlap already at the beginning of
the step in which they *become* a pair. Such ships are ghosts to each other, until they have been 25
centimeters apart for the first time. Here the field `margin` of `Convex` is useful, because it
makes the hull of one ship thicker by this length.

**Ports.** Ships that dock have to touch. If two free ports look at each other from less than five
meters away, a contact near one of these ports does not count. Everywhere else the ships stay hard.
Who misses the port hits the station:

```rust
/// The places of free ports that look at each other, seen from the first ship.
/// C++: `Vessel::ComputeDockApproachMasks`.
fn meeting_ports(world: &World, [one, other]: [Entity; 2]) -> Vec<DVec3> {
    /// In meters.
    const NEAR: f64 = 5.0;
    const TOUCHING: f64 = 0.5;
    let cockpit = Cockpit { world, ship: one };
    let ports = |ship| {
        let free = cockpit
            .ports(ship)
            .filter(|&port| world.get::<DockedTo>(port).is_none());
        let frames = free.filter_map(|port| cockpit.port_from_here(port));
        frames.collect::<Vec<Frame>>()
    };
    let others = ports(other);
    let pairs = ports(one).into_iter().flat_map(|own| {
        let others = others.iter().filter(move |other| {
            let [out, back] = [&own, other].map(|port| port.rotation * DVec3::Z);
            let way = other.origin - own.origin;
            let distance = way.length();
            let ahead = way / distance;
            let faces = ahead.dot(out) > 0.5 && ahead.dot(back) < -0.5;
            distance < NEAR && out.dot(back) < -0.8 && (distance < TOUCHING || faces)
        });
        others.flat_map(move |other| [own.origin, other.origin])
    });
    pairs.collect()
}

/// Ships that dock have to touch, there and nowhere else.
// DIVERGES: the original cuts a hole into the hull around each port. Here a hull is
// complete, and a contact near a port is forgiven.
fn is_docking(ports: &[DVec3], hit: &Hit) -> bool {
    /// In meters.
    const AROUND: f64 = 3.0;
    ports.iter().any(|port| port.distance(hit.place) < AROUND)
}
```

> [!NOTE]
> **Different from the original.** The original cuts the hull around each port, and leaves the
> pieces there out while two ports are near. After undocking it waits for five seconds before the
> ships can collide again. Here the rule for ghosts is enough, and it needs no clock.

**Composites.** A push at one ship moves everything that is docked to it. So `part` treats each
group as one body, with the mass and the moments of inertia from Volume 2, Chapter 15, and puts all
ships into their new places:

```rust
/// Everything that is connected to a ship, as one body.
struct Side {
    lead: Entity,
    center: Orbits,
    ships: Vec<(Entity, Frame)>,
    whole: Composite,
    /// The body with its own axes.
    solid: Solid,
}

impl Side {
    fn new(world: &World, lead: Entity) -> Option<Self> {
        let ships = frames(world, lead);
        let whole = whole(world, &ships);
        let &center = world.get::<Orbits>(lead)?;
        let &(.., state, turning) = motions(world, &[lead], center.0).first()?;
        let (state, turning) = whole.from_first((state, turning));
        Some(Self {
            lead,
            center,
            solid: Solid {
                mass: whole.mass,
                inertia: whole.body.inertia,
                state,
                turning: Turning {
                    attitude: turning.attitude * whole.principal,
                    spin: whole.principal.inverse() * turning.spin,
                },
            },
            ships,
            whole,
        })
    }

    /// Lets the ships fly on from here.
    fn release(self, world: &mut World) {
        let Solid { state, turning, .. } = self.solid;
        let turning = Turning {
            attitude: turning.attitude * self.whole.principal.inverse(),
            spin: self.whole.principal * turning.spin,
        };
        let_go(world, self.lead);
        place(world, &self.ships, self.center, |frame| {
            self.whole.ship((state, turning), frame)
        });
        for (ship, _) in self.ships {
            carry(world, ship);
        }
    }
}

/// Lets two groups of ships bounce off each other. The meeting is seen from `one`.
fn part(
    world: &mut World,
    one: Entity,
    leads: [Entity; 2],
    meeting: &Meeting,
) -> Option<()> {
    let [Some(mut own), Some(mut other)] = leads.map(|lead| Side::new(world, lead))
    else {
        return None;
    };
    // Both have to be seen from the same body, and from the place of the first ship.
    let &(.., here, _) = motions(world, &[one], own.center.0).first()?;
    let &(.., there, _) = motions(world, &[other.lead], own.center.0).first()?;
    let &(.., seen, _) = motions(world, &[other.lead], other.center.0).first()?;
    let shift = |state: StateVector, origin: StateVector| StateVector {
        position: state.position - origin.position,
        velocity: state.velocity - origin.velocity,
    };
    let origin = StateVector {
        position: here.position,
        velocity: DVec3::ZERO,
    };
    let from_other = shift(seen, shift(there, origin));
    let mut bodies = [own.solid, other.solid];
    bodies[0].state = shift(bodies[0].state, origin);
    bodies[1].state = shift(bodies[1].state, from_other);

    if meeting.hit.closing([&bodies[0], &bodies[1]]) > DEADLY {
        for lead in leads {
            destroy(world, lead);
        }
        return None;
    }
    let step = world.resource::<Clock>().step();
    let kicks = bounce([&bodies[0], &bodies[1]], &meeting.hit, Grip::HULLS, step);
    let momentum = |body: &Solid| body.state.velocity * body.mass;
    let common = (momentum(&bodies[0]) + momentum(&bodies[1]))
        / (bodies[0].mass + bodies[1].mass);
    let sides = [&mut own, &mut other].into_iter().zip(&bodies).zip(kicks);
    for ((side, body), kick) in sides {
        let Solid { state, turning, .. } = &mut side.solid;
        // They have flown on without knowing of the collision. Instead, they stay
        // together for the rest of the step.
        let back = (common - body.state.velocity) * (meeting.rest * step);
        state.position += kick.shift + back;
        state.velocity += kick.velocity;
        turning.spin += kick.spin;
    }
    own.release(world);
    other.release(world);
    Some(())
}
```

`Side::release` also calls `let_go` from Chapter 10. A ship that sleeps on the runway wakes up when
somebody hits it.

What becomes of the pilot if the ship is destroyed? The person at the keyboard changes to another
ship:

```rust
/// Takes a ship out of the world. Whoever was docked to it flies on alone, whoever carried
/// it gets lighter, and its pilot changes to another ship.
/// C++: `Vessel::RequestDestruct`, `PlanetarySystem::DelVessel`.
pub fn destroy(world: &mut World, ship: Entity) {
    let carrier = Cockpit { world, ship }.carrier_of(ship);
    world.despawn(ship);
    world.flush();
    if let Some(carrier) = carrier {
        stow_again(world, carrier);
    }
    if world.resource::<Focus>().0 == Some(ship) {
        let mut pilots = world.query_filtered::<Entity, With<Pilot>>();
        let next = pilots.iter(world).min();
        world.insert_resource(Focus(next));
    }
}
```

In the ECS this is a short function. The parts of the ship go with it, its ports free their
partners, and the picture disappears with the components from which it is drawn. The original has to
tell each of them. (`stow_again` weighs a ship that has lost its cargo in this way. Cargo comes in
Volume 4, Chapter 4.)

## At work

The scenario `bump.scn` puts two Delta-gliders into one orbit, one of them 14 meters above the
other. They come together with two meters per second:

```sh
cargo run --release -- --scenario volume-3/code/scenarios/bump.scn
```

![Two gliders two seconds after a bump in a low orbit. Both have begun to turn.](../images/screens/ch11-bump.png)

You can also try it by hand. Undock from a station, turn around, and fly against a solar array. The
station has a much greater mass than your ship, so it hardly moves, but it begins to turn, very
slowly.

## How we know

**The algorithms.** The test harness calls the original's own `Intersect` and `Penetration` with 80
pairs of random bodies, some far apart, some just touching, some deep in each other. Our program
gives the same answers, with the same normals and depths to twelve digits:

```rust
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
```

**The impulse.** The original's function for the impulse is not one that a test could call, because
it is in the middle of a method with more than 700 lines. The harness cuts these lines out of the
source file and compiles them alone. All 60 cases agree.

**The laws of physics.** Whatever the formula is, momentum must not change, and energy must not
grow:

```rust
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
```

**In the world.** Two ships that hit each other beside their centers begin to spin, and the angular
momentum of both together stays the same:

```rust
#[test]
fn two_ships_bump_into_each_other() {
    // Ten meters away, and not quite in the middle.
    let away = DVec3::new(10.0, 0.5, 1.0);
    let (mut app, planet, ships) = boxes(away, DVec3::NEG_X * 2.0);
    let sum = |app: &App| Together::new(&motions(app.world(), &ships, planet));
    let start = sum(&app);
    // In short steps, because a ship is moved out of the other one by hand.
    fly(&mut app, 2500, 0.002);
    let end = sum(&app);
    // After five seconds, they would be in each other without a collision.
    let apart = seen(&app, ships[1], ships[0]);
    assert!(apart.position.x > 4.0, "{}", apart.position);
    // What is left of 2 m/s has gone into the turn, too.
    assert!((0.0..0.4).contains(&apart.velocity.x), "{}", apart.velocity);
    for ship in ships {
        let Attitude(turning) = app.world().get(ship).expect("a ship");
        assert!(turning.spin.length() > 0.05, "{}", turning.spin);
    }
    // Both together have the same angular momentum as before.
    let error = end.momentum.distance(start.momentum) / start.momentum.length();
    assert!(error < 1e-3, "{error}");
}
```

**Tunnels.** A ship comes with 400 meters per second, or 40 meters per step. It must not come out on
the other side:

```rust
#[test]
fn nobody_flies_through_a_ship() {
    // In one step of a tenth of a second, 40 meters. They hit each other several
    // times, and spin, but nobody comes out on the other side.
    let (mut app, _, ships) = boxes(DVec3::X * 100.0, DVec3::NEG_X * 400.0);
    for _ in 0..10 {
        fly(&mut app, 1, 0.1);
        let apart = seen(&app, ships[1], ships[0]);
        assert!(apart.position.x > 1.0, "{}", apart.position);
    }
    let apart = seen(&app, ships[1], ships[0]);
    assert!(apart.velocity.x > -40.0, "{}", apart.velocity);
}

#[test]
fn a_very_fast_collision_destroys_both() {
    let (mut app, _, ships) = boxes(DVec3::X * 100.0, DVec3::NEG_X * 600.0);
    let third = app.world_mut().spawn(Pilot::default()).id();
    fly(&mut app, 10, 0.1);
    assert!(
        ships
            .iter()
            .all(|&ship| app.world().get_entity(ship).is_err())
    );
    // And the person at the keyboard flies another ship.
    assert_eq!(*app.world().resource::<Focus>(), Focus(Some(third)));
}
```

**Docking.** Two ships whose hulls overlap by a meter at their ports still dock, and part again with
the 0.2 meters per second of the springs:

```rust
#[test]
fn a_ship_can_still_dock_and_leave() {
    let (mut app, _, glider) = glider();
    let error = DVec3::new(0.05, 0.02, 2.0);
    let ship = before(&mut app, &shuttle_pb(), glider, error, DVec3::NEG_Z * 0.2);
    // Both boxes end half a meter beyond their ports.
    let world = app.world_mut();
    for (ship, design) in [(glider, delta_glider(false)), (ship, shuttle_pb())] {
        let long = design.ports[0].place.length() + 0.5;
        world
            .entity_mut(ship)
            .insert(shell(DVec3::new(1.0, 1.0, long)));
    }
    fly(&mut app, 600, 0.02);
    let is_docked = |app: &App| app.world().get::<FliesWith>(ship).is_some();
    assert!(is_docked(&app));

    undock_first(app.world_mut(), glider);
    fly(&mut app, 500, 0.02);
    assert!(!is_docked(&app));
    let apart = seen(&app, ship, glider);
    let speed = apart.velocity.dot(apart.position.normalize());
    assert!((speed - PARTING).abs() < 0.01, "{speed}");
}

#[test]
fn a_wall_beside_the_port_is_hard() {
    let (mut app, _, glider) = glider();
    // Four meters beside the port, a ship can only hit the wing.
    let error = DVec3::new(4.0, 0.0, 2.0);
    let ship = before(&mut app, &shuttle_pb(), glider, error, DVec3::NEG_Z);
    let world = app.world_mut();
    for (ship, design) in [(glider, delta_glider(false)), (ship, shuttle_pb())] {
        let long = design.ports[0].place.length();
        world
            .entity_mut(ship)
            .insert(shell(DVec3::new(6.0, 1.0, long)));
    }
    let before = seen(&app, ship, glider);
    fly(&mut app, 200, 0.02);
    let after = seen(&app, ship, glider);
    let way = before.velocity.normalize();
    assert!(after.velocity.dot(way) < 0.5, "{}", after.velocity);
}
```

## What it leaves out

- Nothing bends or breaks below 500 meters per second. No air escapes, and a wing that has hit a
  station flies as before.
- There is one contact point per step. Two flat surfaces that lie on each other touch in many
  points, and with only one of them they wobble. That is why the original brakes the spin of ships
  that lie on each other.
- The hollow side of a piece is filled. A cup is solid up to its rim, and you cannot fly into a
  hangar that was built as one surface.
- Spinning is not swept, only the straight way is. The blade of a fast propeller could pass through
  something.
- A ship that has been destroyed leaves nothing behind. In a real orbit the debris would be the
  greater problem.

## Summary

- Most pairs are ruled out by the distance at the closest approach,
  $t^\ast = -\mathbf{r}\cdot\mathbf{v}/v^2$.
- Two convex bodies overlap if their Minkowski difference contains the origin. GJK decides it with a
  few questions for the farthest corner, and EPA finds the shortest way out.
- Ships are cut into convex pieces: the parts of their meshes that hang together.
- One impulse $J = (1 + e)\thinspace v / (1/m_1 + 1/m_2 + k_1 + k_2)$ changes both velocities and both spins.
  Momentum stays, energy gets lost.
- Whoever moves farther than its length in one step can tunnel. The swept body cannot.
- Ships that overlap when they become a pair are ghosts until they part, and ports that look at each
  other may touch.

## Exercises

1. Two ships of the same mass hit each other head-on with $e = 0.2$, and nothing turns. Which part
   of their energy is left, as seen from the common center? What changes if one of them is a
   thousand times heavier? *Hint:* write the energy with the closing speed and the reduced mass
   $m_1 m_2/(m_1 + m_2)$.
2. At which distance from the center of a long rod does a hit let the other end stay where it is for
   a moment? Every player of tennis knows this point. Compute it for a Delta-glider that is hit from
   above, somewhere along its axis. *Hint:* the other end moves with the velocity of the center
   minus that of the turn. The moment of inertia is in `ships/glider.rs`.
3. In Chapter 16 of the second volume, a lorry pushed a capsule aside with 0.1 m/s, and after one
   revolution it was back. That was in a world of ghosts. What happens with collisions? When? *Hint:*
   aside of an orbit, the capsule swings like a pendulum.
4. Extend the function `touch` of the example by a depth. *Hint:* in the plane, the polytope is a
   polygon. Keep its corners in order, and insert the new one between the two corners of the nearest
   side.
5. How long is one step of the simulator allowed to be, if two ships that come from opposite
   directions in a low orbit should be seen at least once while they overlap? How many steps would
   that be per second? *Hint:* both are ten meters long.
