# Chapter 11 · Colliding

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 10, and Volume 2, Chapters 1 and 13. *Orbiter:*
> `Src/Orbiter/CollisionCore.cpp`, `Doc/Orbiter Technical Reference/collision.tex`. *Programs:*
> `ch11_gjk`.

For twenty-five years ships in Orbiter flew through each other like ghosts. In June 2026 the
original learned to collide: ships with ships, and ships with the buildings of a base. It is
the youngest part of its physics, and it brought some of the most elegant algorithms of
computational geometry with it.

A collision asks three questions. Could these two touch at all? Do they touch, and where? And
what happens then? Each has its own method, and the first one has to be the fastest.

**In this chapter you will learn:**

- how to rule out nearly all pairs with spheres and a formula for the closest approach
- how to decide if two convex bodies overlap by looking at a single point
- how an impulse changes velocity and rotation
- why fast ships fall through walls, and how to prevent it
- why docking ports need an exception

## Could they touch?

![Two ships as spheres. If the spheres stay apart at the closest approach, nothing else has to be computed.](../images/ch11-approach.svg)

With the relative position $\mathbf{r}$ and velocity $\mathbf{v}$, the distance is smallest at

$$
t^* = -\frac{\mathbf{r}\cdot\mathbf{v}}{v^2}.
$$

If $t^\ast$ is outside the step, the ends of the step decide. This is also what the original does
before it allows time warp.

## Do they touch?

![Subtract every point of one body from every point of the other. The two overlap if the result contains the origin, and the way to its edge is the way out.](../images/ch11-minkowski.svg)

The set of all differences $B - A$ is convex if both bodies are. It has too many corners to
compute, but that is not necessary: for a direction $\mathbf{d}$, its farthest corner is the
farthest corner of $B$ minus the farthest corner of $A$ in the direction $-\mathbf{d}$.
Gilbert, Johnson and Keerthi (1988) found how to walk with this function toward the origin in a
few steps (**GJK**). If the origin is inside, a second method (**EPA**, the expanding polytope)
finds the nearest edge: the direction and depth of the contact.

Ships are not convex. They are cut into convex pieces before the simulation starts.

## What happens then?

An impulse $J$ along the normal $\mathbf{n}$ at the contact point changes both ships at once.
With the closing speed $v_n$ and the restitution $e$ (0 for clay, 1 for a perfect ball),

$$
J = \frac{(1 + e)\thinspace  v_n}{\dfrac{1}{m_1} + \dfrac{1}{m_2} + k_1 + k_2},
$$

where $k_1$ and $k_2$ say how easily the impulse turns each ship:
$k = \mathbf{n}\cdot\left[(I^{-1}(\mathbf{s}\times\mathbf{n}))\times\mathbf{s}\right]$ with the
lever $\mathbf{s}$. Friction adds an impulse across the normal.

## Too fast to see

![A ship that moves farther in one step than the wall is thick is never seen inside the wall. The volume that it sweeps is.](../images/ch11-tunnel.svg)

At 100 meters per second and 100 steps per second a ship moves a meter per step. In orbit two
ships can meet with 10 kilometers per second.

## In Orbiter

The original cuts each mesh into connected parts and takes the convex hull of each. GJK and EPA
run with at most 64 iterations and a tolerance of one centimeter. Pairs that are close reduce
the time warp to 1. Impacts on a base have a restitution of 0.1, or zero below half a meter per
second. Objects of a base take part if their entry has the word `COLLISION`. The surroundings
of docking ports are left out, and two ships that overlap at the start of a scenario ignore
each other until they are a quarter of a meter apart. Both kinds of collision are switched on
by default.

## At work

`ch11_gjk` runs the algorithm on simple bodies with known distances and prints its steps.

## Open questions

- Use the crate `parry3d` instead of a port? It has GJK, EPA and swept tests in 64 bits. The
  rules around them would remain ours. Golden vectors decide if the differences matter.
- What did the oldest scenarios assume? Some of them start with ships inside hangars that have
  become solid.
