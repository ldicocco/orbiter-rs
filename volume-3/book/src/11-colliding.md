# Colliding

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
d^2(t) = (\mathbf{r} + \mathbf{v}t)^2 = r^2 + 2\,\mathbf{r}\cdot\mathbf{v}\,t + v^2 t^2.
$$

This is a parabola. Its lowest point is where the derivative is zero:

$$
t^* = -\frac{\mathbf{r}\cdot\mathbf{v}}{v^2}.
$$

If $t^*$ is outside the step, the nearer end of the step decides. Our program looks at the ships
when they have moved already. So it starts at the end of the step and goes *back*, and it does not
count seconds but parts of the step:

```rust
{{#include ../../../crates/orbiter-sim/src/collisions.rs:near}}
```

For most pairs of ships this is all. The others are now less than five meters away from a contact of
their spheres, and we have to look at them more closely.

## Do they touch?

Let us begin with the simplest kind of body. A body is **convex** if the straight line between any
two of its points is inside of it. A ball, a box and an egg are convex, a cup and a banana are not.
A convex body with flat sides is given by its corners alone, in any order. We need no faces and no
edges:

```rust
{{#include ../../../crates/orbiter-core/src/collision.rs:convex}}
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
{{#include ../../../crates/orbiter-core/src/collision.rs:corner}}
```

So we have a body that we cannot see, but we may ask it for its farthest point in any direction.
Does it contain the origin? Elmer Gilbert, Daniel Johnson and Sathiya Keerthi found in 1988 how to
answer this with a handful of questions. After their initials, the method is called **GJK**.

### A walk toward the origin

It is easier to follow in the plane. This is the whole algorithm for flat bodies, from the program
`ch11_gjk`:

```rust
{{#include ../../code/examples/ch11_gjk.rs:touch}}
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
{{#include ../../code/output/ch11_gjk.txt:1:10}}
```

In the first case, the triangle would need a point below and to the right of the origin, and the
farthest one in this direction is $(-0.9, -0.7)$. In the second case, three corners are enough. Of
the twelve differences between four corners and three, the program has looked at three.

In space, the triangle becomes a tetrahedron with four corners, and there are more cases, but the
idea is the same:

```rust
{{#include ../../../crates/orbiter-core/src/collision.rs:overlap}}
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
{{#include ../../../crates/orbiter-core/src/collision.rs:depth}}
```

This is the **expanding polytope algorithm**, EPA, which Gino van den Bergen published in 2001. A
polytope is a body with flat sides. Ours has more of them after every round, and it stops when one
centimeter does not matter any more.

Here is the result for two cubes that we can check by hand:

```text
{{#include ../../code/output/ch11_gjk.txt:12:16}}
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
{{#include ../../../crates/orbiter-core/src/hull.rs:connected}}
```

The algorithm is known as **union-find**. Every corner begins as the leader of a group of one. A
triangle makes its three corners one group, so the leaders of the three groups choose one of
themselves. In the end, corners with the same leader belong together. The function `leader` also
makes the way to the leader shorter while it walks along, and that keeps it fast.

These are the hulls of some ships from the original's files:

```text
{{#include ../../code/output/ch11_gjk.txt:18:24}}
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
$(1 + e)\,v$, and so

$$
J = \frac{(1 + e)\, v}{\dfrac{1}{m_1} + \dfrac{1}{m_2}}.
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
{{#include ../../../crates/orbiter-core/src/collision.rs:away}}
```

If the ships move apart already, nothing happens. That is important: after a collision they may
still overlap a little for some steps, and must not be pushed a second time.

The four lines before `pushed` are the original's caution. A ship that spins fast touches the other
one with a fast corner, and this speed counts only as far as the push can change it by turning the
ships.

Then there is friction, as in Chapter 10. The surfaces rub along each other, and this gives an
impulse across the normal. It can stop the sliding, but it is never larger than $\mu J$:

```rust
{{#include ../../../crates/orbiter-core/src/collision.rs:along}}
```

The original uses $e = 0.2$ and $\mu = 0.15$ for all ships. Restitution is not a constant of nature.
It depends on the material, on the shape and on the speed. But a ship is closer to a car than to a
ball, and the bumpers of a car that hits a wall do not throw it back with much speed.

### Together

In orbit, the numbers become these:

```text
{{#include ../../code/output/ch11_gjk.txt:26:32}}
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
{{#include ../../../crates/orbiter-core/src/hull.rs:sweep}}
```

> [!NOTE]
> **Different from the original.** The original looks for contacts only at the end of each step. It
> reduces the time warp to 1 when two ships are near, and most pairs that meet by chance are slow
> enough. A ship that comes with several hundred meters per second can pass through another one
> there. Here it hits.

The example lets a ship of four meters fly at a wall of 20 centimeters a thousand times, each time
from a slightly different start:

```text
{{#include ../../code/output/ch11_gjk.txt:34:40}}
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
{{#include ../../../crates/orbiter-sim/src/collisions.rs:shell}}
```

The system `collide` runs at the end of a step. All ships are at their new places then, those that
are docked and those that are carried, too. `near` makes a list of all pairs of ships that could
have met. They are in a fixed order, because the result of three ships in one heap depends on who
comes first. How to find these pairs among a thousand ships without trying all is a story for
Volume 4, Chapter 13:

```rust
{{#include ../../../crates/orbiter-sim/src/collisions.rs:collide}}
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
{{#include ../../../crates/orbiter-sim/src/collisions.rs:docking}}
```

> [!NOTE]
> **Different from the original.** The original cuts the hull around each port, and leaves the
> pieces there out while two ports are near. After undocking it waits for five seconds before the
> ships can collide again. Here the rule for ghosts is enough, and it needs no clock.

**Composites.** A push at one ship moves everything that is docked to it. So `part` treats each
group as one body, with the mass and the moments of inertia from Volume 2, Chapter 15, and puts all
ships into their new places:

```rust
{{#include ../../../crates/orbiter-sim/src/collisions.rs:part}}
```

`Side::release` also calls `let_go` from Chapter 10. A ship that sleeps on the runway wakes up when
somebody hits it.

What becomes of the pilot if the ship is destroyed? The person at the keyboard changes to another
ship:

```rust
{{#include ../../../crates/orbiter-sim/src/collisions.rs:destroy}}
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
{{#include ../../../crates/orbiter-core/src/collision.rs:test_golden}}
```

**The impulse.** The original's function for the impulse is not one that a test could call, because
it is in the middle of a method with more than 700 lines. The harness cuts these lines out of the
source file and compiles them alone. All 60 cases agree.

**The laws of physics.** Whatever the formula is, momentum must not change, and energy must not
grow:

```rust
{{#include ../../../crates/orbiter-core/src/collision.rs:test_momentum}}
```

**In the world.** Two ships that hit each other beside their centers begin to spin, and the angular
momentum of both together stays the same:

```rust
{{#include ../../../crates/orbiter-sim/src/collisions.rs:test_bump}}
```

**Tunnels.** A ship comes with 400 meters per second, or 40 meters per step. It must not come out on
the other side:

```rust
{{#include ../../../crates/orbiter-sim/src/collisions.rs:test_bullet}}
```

**Docking.** Two ships whose hulls overlap by a meter at their ports still dock, and part again with
the 0.2 meters per second of the springs:

```rust
{{#include ../../../crates/orbiter-sim/src/collisions.rs:test_port}}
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
  $t^* = -\mathbf{r}\cdot\mathbf{v}/v^2$.
- Two convex bodies overlap if their Minkowski difference contains the origin. GJK decides it with a
  few questions for the farthest corner, and EPA finds the shortest way out.
- Ships are cut into convex pieces: the parts of their meshes that hang together.
- One impulse $J = (1 + e)\,v / (1/m_1 + 1/m_2 + k_1 + k_2)$ changes both velocities and both spins.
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
