# Chapter 1 · Turning in Space

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 1, Chapters 2 and 8. *Orbiter:* `Src/Orbiter/Vecmat.cpp`
> (`Quaternion`, `Matrix`), `Rigidbody.cpp`. *Programs:* `ch01_attitude`.

Hold a book in front of you. Turn it away from you by a quarter, then to the left by a quarter.
Put it back and do the same two turns in the other order. The book ends up in two different
positions. Moves in space can be added in any order, turns cannot, and that is why the
attitude of a ship is a harder subject than its place.

**In this chapter you will learn:**

- how three axes describe where a ship points
- why three angles are a good display and a bad memory
- what a quaternion is, without mystery
- how an angular velocity changes an attitude, step by step
- which signs the original uses, and why they feel right to a pilot

## Three axes and their signs

![The axes of a ship and the sense of a positive turn about each of them.](../images/ch01-axes.svg)

The ship's frame has $x$ to the right, $y$ up and $z$ forward. The attitude is the matrix $R$
that takes a vector from the ship's frame to the global one,

$$
\mathbf{r}_\text{global} = R\thinspace \mathbf{r}_\text{ship},
$$

and its columns are simply the ship's right, up and forward, seen from outside. The angular
velocity $\mathbf{w}$ is measured in the ship's frame. In the original a point of the ship moves
with $\mathbf{r}\times\mathbf{w}$, not with $\mathbf{w}\times\mathbf{r}$ (Volume 1, Appendix C).
A positive $w_x$ lifts the nose, a positive $w_y$ turns it to the left, and a positive $w_z$
lowers the right wing.

## Order matters

![The same two turns in different order. Each turn is about an axis of the ship itself.](../images/ch01-order.svg)

A turn about the ship's own axis is multiplied from the right, a turn about an axis of the world
from the left. Most errors with attitudes are a product in the wrong order.

## Why not three angles

![Heading, pitch and bank during a loop with one wing six degrees low. The ship turns evenly, but heading and bank jump by half a turn when the nose passes near the vertical.](../images/ch01-loop.svg)

Heading, pitch and bank are what a pilot wants to read. As a memory they fail near the vertical:
heading and bank then mean the same thing, and their rates grow without limit. Every set of
three angles has such a place. Nine numbers of a matrix have none, but rounding slowly makes the
axes crooked. Four numbers are the compromise.

A turn by the angle $\theta$ about the unit vector $\mathbf{n}$ is the quaternion

$$
q = \left(\cos\frac{\theta}{2},\enspace  \mathbf{n}\thinspace \sin\frac{\theta}{2}\right).
$$

The product of two quaternions is one turn after the other, and a quaternion that has drifted
is repaired by dividing it by its length.

## Turning with time

In a short step the ship turns by the angle $w\thinspace \Delta t$ about the direction of $\mathbf{w}$.
The exact new attitude is a product with the quaternion of that turn. The original uses the
derivative instead,

$$
\Delta q = \frac{1}{2}\thinspace  q \circ (0, \mathbf{w}\thinspace \Delta t),
$$

adds it and normalizes the sum. This turns by $2\arctan(w\Delta t/2)$ instead of $w\Delta t$,
always a little too little.

![The error of the original's step after one full turn. It matters only for fast turns at high time warp.](../images/ch01-steps.svg)

For a ship under the control of a pilot the error is far below what anybody can see. But it is
of second order, whatever integrator the simulation uses for the rest, and it is one of the
places where the port has to choose between "exact" and "like the original".

## In Orbiter

`StateVectors` keeps the attitude twice, as a quaternion `Q` and as a matrix `R`, and converts
after every change. Scenario files store three angles, `AROT`, in degrees. The matrix is the
product of a turn about $z$, one about $y$ and one about $x$, applied in this order. For a ship
on the ground there are other angles.

In the port, `glam::DQuat` does the work. Its products follow the textbook, so the sign of the
convention above has to be put in at one single place, and golden vectors from the original
decide whether it is right.

## At work

`ch01_attitude` turns a ship by 360 degrees in 10, 100 and 1000 steps with both methods and
prints the errors, and it reads an `AROT` line and says in words where the ship points.

## Open questions

- Do we use the exact turn, and accept that long flights differ from the original in the last
  digits? The golden vectors for single steps would then need a compatibility switch.
- Is it worth storing the matrix, or is it cheap enough to compute it whenever it is needed?
