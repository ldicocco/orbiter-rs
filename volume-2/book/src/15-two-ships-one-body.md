# Two Ships, One Body

On March 16, 1966, Neil Armstrong and David Scott docked their Gemini 8 to an Agena, a rocket stage
without a crew. Nobody had docked in space before. Less than half an hour later the pair began to
roll and to yaw, and nobody touched the controls. The crew suspected the Agena, and let it go.

Now the Gemini rolled much faster than before, until it made about one turn per second. The fault
was on their own side: one of the small thrusters did not close anymore. As long as it had to turn
two ships, it was slow. Alone, there was only one ship to turn.

A docked ship is not a ship with a visitor. It is a new body, with another mass, another center and
another inertia, and the same thruster does something else on it. This chapter computes this body.

**In this chapter you will learn:**

- what happens to momentum and energy at the moment of docking
- how to add moments of inertia about different points
- why the axes of a composite are not those of its ships, and how to find them
- what a thruster does when another ship hangs on the nose
- how a relationship between entities replaces a class
- what the original loses when a third ship arrives

## The moment of docking

A moment ago there were two ships, each with thirteen numbers for its state: three for the place,
three for the velocity, four for the attitude and three for the spin. Now there is one body with
thirteen numbers. Where do they come from?

Between the ships act forces that we do not know, for a time that we do not know. But the forces
come in pairs. What one ship gets, the other one loses, and so two sums do not change. The first is
the **momentum**. With the masses $m_i$, the places $\mathbf{r}_i$ and the velocities
$\mathbf{v}_i$, the common center and its velocity are

$$
\mathbf{R} = \frac{\sum m_i \mathbf{r}_i}{\sum m_i}, \qquad \mathbf{V} = \frac{\sum m_i \mathbf{v}_i}{\sum m_i}.
$$

The velocity $\mathbf{V}$ is the same before and after. The second sum is the **angular momentum**
about the common center. Every ship has two parts of it: its own spin, and its flight past the
center. The second part is easy to forget. A ship that does not spin at all still has angular
momentum if it does not fly exactly toward the center, just like a skater who grabs the end of a
rope in passing.

```rust
{{#include ../../../crates/orbiter-core/src/composite.rs:together}}
```

The method `turning` goes the other way. It divides the angular momentum by the inertia of the new
body, and the result is the new spin. That is why a ship that docks off the center sets a station
turning, a little.

There is a third sum that does change: the energy. If two things stick together after they meet, a
part of their energy of motion becomes heat in the metal. This is always so, and a real port has
dampers for it.

## A body made of bodies

What is the inertia of the pair? Chapter 2 gave each ship three numbers $J_x$, $J_y$ and $J_z$, the
moments of inertia per kilogram about its three axes. For two ships that is not enough, for two
reasons.

First, the ships do not turn about their own centers anymore. A small mass that is far away from the
axis is harder to turn than one on the axis, and its share grows with the square of the distance. If
the center of a ship is at $\mathbf{d}$ from the common center, this adds its mass times
$d_y^2 + d_z^2$ to the moment about $x$, and in the same way for the other axes. This rule is called
the parallel axis theorem, or Steiner's theorem.

Second, the axes of the ships point in different directions. The ShuttlePB has its port on its back,
so it hangs on the nose of a Delta-glider like a flag on a pole.

And a third thing is new. If you push such a pair so that it should turn about the $y$ axis, it also
begins to turn a little about $z$. Three numbers cannot describe this. The full description has
nine, in a symmetric matrix, the **inertia tensor**:

$$
\mathbf{J} = \frac{1}{\sum m_i} \sum_i m_i \left( \mathbf{A}_i\, \mathbf{J}_i\, \mathbf{A}_i^T + d_i^2\,\mathbf{1} - \mathbf{d}_i \mathbf{d}_i^T \right).
$$

Do not be afraid of it. $\mathbf{A}_i$ is the rotation of the ship $i$ in the pair. Read from right
to left, $\mathbf{A}_i\,\mathbf{J}_i\,\mathbf{A}_i^T$ says: take the spin into the axes of the ship,
multiply by its three numbers there, and take the result back. The other two terms are Steiner's
rule for all axes at once, where $\mathbf{d}\mathbf{d}^T$ is the matrix of all products $d_x d_x$,
$d_x d_y$ and so on. In Rust it looks like this:

```rust
{{#include ../../../crates/orbiter-core/src/composite.rs:new}}
```

For a Delta-glider with some fuel in its tanks and a ShuttlePB on its nose, the result is

```text
{{#include ../../code/output/ch15_composite.txt:9:13}}
```

The common center is 79 centimeters before the center of the glider and ten below it. The glider
alone has 15.5, 22.1 and 7.7. So the small ship, with only 7 percent of the mass, raises the first
number by a half and the second one by a third, because it is eleven meters away. And there is a
number beside the diagonal.

## The axes of the pair

Chapter 2 needed the axes for which nothing stands beside the diagonal. Only for them do Euler's
equations have the short form. Every rigid body has such axes, however crooked it is. They are
called the **principal axes**, and we have to find them.

![A ShuttlePB on the nose of a Delta-glider. The principal axes of the pair are not those of the glider.](../images/ch15-axes.svg)

Look at two axes, $x$ and $y$, and the number $J_{xy}$ between them. If we turn both axes by an
angle $\alpha$ about the third one, the number changes, and it becomes zero for

$$
\tan 2\alpha = \frac{2 J_{xy}}{J_{xx} - J_{yy}}.
$$

So we do this for one pair of axes after the other. Unfortunately, the turn for the second pair
brings back a little of what the first one had removed. But it is less than before, and in the next
round it is much less. After a few rounds nothing is left:

```rust
{{#include ../../../crates/orbiter-core/src/composite.rs:principal}}
```

Carl Jacobi published this method in 1846, for the motion of the planets. For three axes there is
also a formula with the roots of a cubic equation. But it loses digits when two of the moments are
almost the same, and Jacobi's method does not.

```text
{{#include ../../code/output/ch15_composite.txt:14:15}}
```

### Six points

The original does it without a matrix, and in a pretty way. A body with the moments $J_x$, $J_y$ and
$J_z$ turns like six points, each with a sixth of its mass, which lie on the axes. Those on the $x$
axis are at the distance

$$
\pm\sqrt{\frac{3}{2}\left(J_y + J_z - J_x\right)}
$$

from the center, and the others in the same way.

![A Delta-glider and the six equal masses that the original puts in its place. They have the same three moments of inertia.](../images/ch15-points.svg)

For a composite, the original places six points for every ship and adds $m\,d^2$ for all of them.
This gives the three numbers on the diagonal of the tensor, and they are exact. What stands beside
the diagonal it never sees. It turns the pair about the axes of its first ship.

Is this bad? The angle is only three degrees. The last table of the program lets the pair roll about
the long axis of the glider with ten degrees per second, once with the full tensor and once with
three numbers, and compares:

```text
{{#include ../../code/output/ch15_composite.txt:27:30}}
```

After a minute the attitudes differ by 19 degrees. With three numbers the pair rolls forever, as
quietly as a wheel. With the full tensor it wobbles, because it rolls about an axis that is not its
own.

> [!NOTE]
> **Different from the original.** We compute with the full tensor. The diagonal is still there, and
> a golden vector compares it with the original.

## The same thruster on another body

Each ship still computes its own forces, in its own axes, as if it were alone. The composite
collects them. It turns each force into the common axes, and gives it the lever arm from the common
center. (`loaded` are the ships with their cargo, for one that wants to feel it. That is a subject
of Volume 4.)

```rust
{{#include ../../../crates/orbiter-sim/src/composites.rs:forces}}
```

Then the push goes into the principal axes, the integrator of Chapter 2 does its work, and the
result comes back. `Formation` collects what the air and the ground do to every ship of the
composite. In space it is empty:

```rust
{{#include ../../../crates/orbiter-sim/src/composites.rs:axes}}
```

What does this mean for a pilot? The program computes the acceleration and the angular acceleration
for some groups of thrusters, first for the ship alone and then for the pair:

```text
{{#include ../../code/output/ch15_composite.txt:17:25}}
```

Alone, the main engines and the hover engines push through the center and do not turn the ship. That
is how a ship is built. For the pair the center is somewhere else, so every engine is beside it. The
hover engines turn the pair by 20 degrees per second in every second. Even the main engines, with
their ten centimeters of lever arm, make it spin so fast after some seconds that you will regret it.
And the pilot of the ShuttlePB, eleven meters away from the center, should not touch the main engine
at all.

Real pilots know this. The Space Shuttle had strong small thrusters and weak ones. When it was
docked to a station it used the weak ones, if possible.

The autopilots of Chapter 8 divide a torque by the inertia to know how strongly they must fire. If
they took the inertia of their own ship, they would be too weak. In the original only one of them,
"kill rotation", knows the pair. In our program all of them ask the composite.

## A third ship

In the original a composite is an object of the class `SuperVessel`, with a list of ships. If two
single ships dock, a new object is made, with the right momentum and the right angular momentum. If
a third ship comes, it is added to the list, and there something is missing. The method `Add`
computes the new spin, but not the new velocity. The composite flies on as if nobody had bumped into
it, and the ship that has just arrived takes over its velocity. The method `Merge`, for two
composites, corrects neither of the two.

Nobody notices this after a careful docking with five centimeters per second, and even less at a
station with 450 tons. But the momentum of the newcomer is gone, and one of the exercises asks how
far this moves an orbit.

> [!NOTE]
> **Different from the original.** Momentum and angular momentum do not change when ships dock,
> however many there are. And the lighter part moves into its place at the heavier one. In the
> original the ship that notices the contact first stays where it is. This can be the small one, and
> then the station jumps.

## In Orbiter

`SuperVessel` is a class beside `Vessel`, and both come from `VesselBase`. Each ship of a composite
has a pointer to it, and at many places in the code a function asks first whether there is one: for
the mass, for the forces, for the state. When a pair separates, `Detach` searches the list for ships
that are still connected, and leaves one or two smaller composites or single ships.

The mass of each ship changes while engines burn, and then the center moves inside of the composite.
`ResetMassAndCG` computes it again and shifts the state, so that the ships do not jump.

## In Rust

We have no class for the composite, and not even an entity. One of the ships is the *lead*, and the
others fly with it:

```rust
{{#include ../../../crates/orbiter-sim/src/composites.rs:company}}
```

This is a **relationship**, a feature of Bevy that we have used for the parts of a ship as well. We
only write one side, `FliesWith`, on the ship that follows. Bevy keeps the other side, the list
`Company` on the lead. If a ship disappears, it leaves the list by itself.

The systems do not have to ask whether there is a composite. A ship alone matches one query, and a
lead another one, because the type of the query says so: `Without<Company>, Without<FliesWith>` for
the first system, and `&Company` for the second. No ship is moved twice, and none is forgotten.

Who belongs together? This follows from the ports alone. If a port closes or opens, `regroup` begins
at one ship and goes from port to port until it finds nobody new:

```rust
{{#include ../../../crates/orbiter-sim/src/composites.rs:regroup}}
```

This is a breadth-first search, the same as in a program that looks for a way through a maze. It
works for two ships, for a chain, and for a station with visitors at all five ports. On its way it
multiplies the frames, so at the end every ship has its place in the axes of the lead. One function
replaces `Add`, `Merge`, `Detach` and `TransferAllDocked` of the original. If the pair breaks in the
middle, it runs once for each half.

## At work

The scenario `two-ships.scn` shows a ShuttlePB, 30 centimeters before the nose of a Delta-glider. It
comes with 30 centimeters per second, and drifts to the side as well. The program `ch15_composite`
lets them dock, waits for a minute, and separates them again:

```text
{{#include ../../code/output/ch15_composite.txt:1:7}}
```

The columns for momentum and energy are measured from the common center. At the moment of docking
the angular momentum stays the same, up to the last digit. The pair turns with 0.15 degrees per
second, because the small ship was drifting to the side. It is eleven meters away from the glider,
so it still has a velocity relative to it. Of the 59.6 joules, 1.7 are left. The rest has gone into
the port.

Then the pair flies on for a minute, and nothing changes.

The last line shows something odd. The energy grows, of course, because a spring in the port has
pushed the ships apart. But the angular momentum changes too, by six percent, and a spring between
two bodies cannot do that. The reason is a simplification of the original that we have kept. The
ships get their velocities, but the spring pushes at the port, beside their centers, and it should
also give each of them a spin. An exercise computes it.

![The pair in the simulator, some seconds after docking.](../images/screens/ch15-pair.png)

You can try this yourself:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/two-ships.scn
```

You are the pilot of the small ship. Wait for a moment until the ships are docked. Then touch the
key `+` on the number pad for a tenth of a second, and use `5` on the number pad to stop what you
have done. The program for this knows how heavy the pair is. With `Ctrl` and `D` you are free again.

## How we know

**The numbers of the original.** The oracle builds thirty composites of two to five ships with the
code of the original, and prints mass, center and moments. Ours have the same diagonal, and the same
place for every ship.

**The axes.** A test takes a body with known moments and turns it into a crooked position.
`principal_axes` must find the same three moments again. And for each axis that it finds, the tensor
times the axis must be the axis times its moment. Two of the bodies have equal moments, because this
is where such methods often fail.

**Momentum.** In the same thirty cases every ship has a spin and a velocity of its own. The test
adds up momentum and angular momentum, lets the ships become one body, and adds up again from the
new states of all ships. The sums are equal, and the spin is that of the original if one divides by
the diagonal:

```rust
{{#include ../../../crates/orbiter-core/src/composite.rs:test_momentum}}
```

**Tumbling.** A pair tumbles for five minutes. Its angular momentum must stay the same, and the
ships must stay where they are on each other. This test would fail if the composite moved its ships
with two different spins, or if it forgot to turn the axes back:

```rust
{{#include ../../../crates/orbiter-sim/src/composites.rs:test_free}}
```

**The engine.** The ShuttlePB fires its engine for a tenth of a second. The common center gets just
the velocity that the thrust gives to the mass of both ships, and the pair turns about one axis
only, because everything else is symmetric.

## What it leaves out

- The joint is stiff. Real stations bend and swing, and an autopilot that fires in the wrong rhythm
  makes it worse.
- Ports do not break. You can push as hard as you like.
- Fuel does not flow from ship to ship. Whoever needs some has to fly to a place where it is sold.
- Landed composites are treated as if the ground were soft. Volume 3 has more about contact with the
  ground.

## Summary

- Docking changes neither momentum nor angular momentum. Energy is lost.
- The angular momentum of a ship about a point has two parts: its spin, and its flight past the
  point.
- The inertia of a composite is a symmetric matrix. Each ship adds its own tensor, turned into the
  common axes, and its mass times the square of its distance.
- Every body has three principal axes. Jacobi's method finds them, one turn after the other.
- An engine that pushed through the center of its ship pushes beside the center of the pair, and
  turns it.
- One search from port to port finds out who flies together. Nothing else has to remember it.

## Exercises

1. A ShuttlePB with 1250 kilograms docks with 10 centimeters per second to a station of 450 tons.
   How fast does the station move afterward, and which part of the energy is lost? *Hint: only the
   momentum stays.*
2. Show that the six points of the original have the right moments of inertia. *Hint: two points on
   the $y$ axis and two on the $z$ axis count for $J_x$, each with a sixth of the mass.*
3. When the ports open, a spring pushes both ships where their ports are. Which spin does each of
   them get, if they part with 0.2 m/s? What is the angular momentum of both together after that?
   *Hint: the change of the angular momentum is the lever arm times the change of the momentum.*
4. A Delta-glider wants to tow a ShuttlePB on its nose to another orbit, with its main engines. How
   strongly do the small thrusters have to work against the turn? *Hint: look for two lines in the
   table of the thrusters.*
5. A Delta-glider docks with 10 centimeters per second to a pair like that of this chapter. In the
   original the velocity of the pair does not change. How large is the mistake? The glider came from
   behind, in the direction of the flight. How far is the pair from its right place after one
   revolution? *Hint: Chapter 13 has a formula for a push along the orbit.*
