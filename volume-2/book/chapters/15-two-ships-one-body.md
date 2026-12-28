# Chapter 15 · Two Ships, One Body

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 2, 3 and 14. *Orbiter:* `Src/Orbiter/SuperVessel.cpp`.
> *Programs:* `ch15_composite`.

A moment ago there were two ships, each with thirteen numbers for its state. Now there is one body
with thirteen. It has a mass that is the sum, a center of mass that lies in neither ship, and
if one pilot fires a thruster, both ships move. When the pilots separate again, everything must
be taken apart without a jump. Orbiter calls this body a "supervessel".

**In this chapter you will learn:**

- how to find the common center, velocity and spin at the moment of docking
- how to add moments of inertia about different points
- how the original approximates it with six points
- why the same thruster suddenly does something else
- how a relation between entities replaces a class

## The moment of docking

Momentum and angular momentum do not change. With the masses $m_i$, the places $\mathbf{r}_i$ and
the velocities $\mathbf{v}_i$,

$$
\mathbf{R} = \frac{\sum m_i \mathbf{r}_i}{\sum m_i}, \qquad \mathbf{V} = \frac{\sum m_i \mathbf{v}_i}{\sum m_i}.
$$

The angular momentum about the common center has two parts, the spin of each ship and its flight
past the center. Divided by the common moment of inertia it gives the new spin. So a
ship that docks off the axis sets the station turning, a little. Energy is lost, as in every
collision where things stick together.

## Inertia from six points

![A Delta-glider and the six equal masses that the original puts in its place. They have the same three moments of inertia.](../images/ch15-points.svg)

A body with the moments $J_x$, $J_y$, $J_z$ per kilogram behaves in any rotation like six
points, each with a sixth of the mass, on the axes at the distances

$$
\pm\sqrt{\frac{3}{2}\left(J_y + J_z - J_x\right)}
$$

on the $x$ axis, and in the same way on the others. For a composite the original places six points
for every ship and adds $m d^2$ over all of them. That is a neat way to avoid matrices. It gives
the three numbers on the diagonal of the inertia tensor exactly.

![A ShuttlePB on the nose of a Delta-glider. The true principal axes are not those of the glider.](../images/ch15-axes.svg)

But a composite is rarely symmetric. Its tensor also has numbers beside the diagonal, and the
original leaves them out. Here the true axes are turned by a bit more than two degrees, which
nobody notices. For a station with a ship hanging at its side it can be much more. The exact way
is the parallel axis theorem with a full matrix,

$$
\mathbf{I} = \sum_i R_i \mathbf{I}_i R_i^T + m_i\left(d_i^2\thinspace \mathbf{1} - \mathbf{d}_i \mathbf{d}_i^T\right).
$$

## Forces

Each ship still computes its own forces in its own frame. The composite turns them into the
common frame and adds, for the torque, the lever arm from the common center. A main engine that
pushed through the center of its own ship now pushes beside the center of the pair. The Shuttle
at the ISS has to be careful with its thrusters for this reason.

The autopilots do not all know this. In the original only "kill rotation" uses the inertia of the
composite (Chapter 8).

## In Orbiter

A `SuperVessel` has the list of its ships with their relative places and attitudes. It uses the
frame of the first ship, and its position is the center of mass. When a pair separates, the
list is searched for ships that are still connected, and one or two smaller composites or
single ships remain. The mass of every ship can change in each step because engines burn fuel,
and then the center moves.

## In Rust

`DockedTo` is a relation between two ports. The composite is an entity with the state of a
rigid body, and the ships in it are its children that no longer have a motion of their own. A
system rebuilds the composite when a relation appears or disappears.

## At work

`ch15_composite` docks two ships that spin and drift, checks the conservation of momentum and
angular momentum, separates them again and checks once more.

## Open questions

- Full tensor or three numbers? The full tensor is right, and it needs a different form of Euler's
  equations or a turn to the principal axes. The original's result stays available for the golden
  vectors.
