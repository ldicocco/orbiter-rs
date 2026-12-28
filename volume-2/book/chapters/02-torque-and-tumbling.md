# Chapter 2 · Torque and Tumbling

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 1. *Orbiter:* `Src/Orbiter/Rigidbody.cpp` (`EulerInv_full`,
> `GetTorque`), `BodyIntegrator.cpp`. *Programs:* `ch02_tumble`.

In 1985 the cosmonaut Vladimir Dzhanibekov unscrewed a wing nut in orbit. It flew off its bolt,
spinning, and after a few seconds it turned over by itself, spun on, and turned over again. No
force had touched it. The same happens to a Delta-glider that is left alone in a pitching
turn, and our simulator shows it without a line of code that mentions it.

**In this chapter you will learn:**

- why a push beside the center of mass both moves and turns a ship
- what the moment of inertia is, and why a ship has three of them
- how Euler's equations follow from the conservation of angular momentum
- why a turn about the middle axis is unstable
- how the Earth itself turns a long ship

## Torque

![One engine of two has failed. The other still accelerates the ship as before, and turns it.](../images/ch02-lever.svg)

A force $\mathbf{F}$ at the place $\mathbf{r}$ accelerates the center of mass by $\mathbf{F}/m$,
wherever it acts. In addition it turns the ship. The size of the torque is the force times the
lever arm. As a vector it is $\mathbf{r}\times\mathbf{F}$ in textbooks, and
$\mathbf{F}\times\mathbf{r}$ in the original, to fit its sign of $\mathbf{w}$.

## Three moments of inertia

What mass is for a push, the moment of inertia is for a turn: $\sum m_i d_i^2$, with the
distances from the axis. For every body there are three axes at right angles, the principal
axes, about which torque and turn have the same direction. The original assumes that they are
the ship's $x$, $y$ and $z$, and it stores the three moments *per kilogram*, in square meters:

| Ship | $J_x$ (pitch) | $J_y$ (yaw) | $J_z$ (bank) |
|---|---|---|---|
| ShuttlePB | 2.28 | 2.31 | 0.79 |
| Delta-glider | 15.5 | 22.1 | 7.7 |
| ISS | 385 | 719 | 508 |

## Euler's equations

Seen from outside, the angular momentum of a free ship is constant. Seen from the ship, which
turns, the constant vector seems to turn the other way. That is all that Euler's equations say.
In the original's convention, with the torque $\mathbf{T}$ per kilogram,

$$
J_x \dot w_x = T_x - (J_y - J_z)\thinspace  w_y w_z,
$$

$$
J_y \dot w_y = T_y - (J_z - J_x)\thinspace  w_z w_x,
$$

$$
J_z \dot w_z = T_z - (J_x - J_y)\thinspace  w_x w_y.
$$

In a textbook the brackets have the opposite sign, because $\mathbf{w}$ has.

## Tumbling

![A Delta-glider pitching with 10 degrees per second and a hundredth of that in yaw, without any torque. It turns over again and again.](../images/ch02-tumble.svg)

A small disturbance of a turn about the $x$ axis grows with the rate

$$
\lambda = w \sqrt{\frac{(J_y - J_x)(J_x - J_z)}{J_y J_z}}
$$

if $J_x$ lies between the other two, as it does for the Delta-glider. At 10 degrees per second
it doubles every 7 seconds. About the axes with the largest or the smallest moment, a small
disturbance stays small.

![Every curve is a free tumble of a Delta-glider, drawn as the path of its angular momentum in the ship's own frame. Around two axes the paths are closed loops. Through the third they part.](../images/ch02-sphere.svg)

The length of the angular momentum and the energy are both conserved. The paths are the
intersections of a sphere with an ellipsoid, and the picture explains the wing nut at a glance.

## The Earth turns a ship

The lower end of a long ship is pulled a little more than the upper one. The torque per
kilogram, with the unit vector $\mathbf{e}$ toward the center of the Earth, is

$$
\mathbf{T} = \frac{3\mu}{r^3}\thinspace  (\mathbf{J}\mathbf{e}) \times \mathbf{e}
$$

in the original's convention.

![The long axis of the station swings about the vertical like a very slow pendulum. A large swing takes longer than a small one.](../images/ch02-gradient.svg)

## In Orbiter

`EulerInv_full` is the function above. The integrators of Volume 1, Chapter 8 treat
$\mathbf{w}$ together with the velocity, stage by stage. Thrust and torque are computed once per
step and stay fixed during the stages; only gravity and its torque are evaluated again. The
gravity torque can be switched off, and it is left out when a step covers more than a tenth
of an orbit. As a last resort, the spin is limited to $100\pi$ radians per second. The comment
in the source calls this 100 Hz, but it is 50 revolutions per second.

## At work

`ch02_tumble` leaves three ships alone with a small disturbance and prints the times at which
they turn over, and the energy and the angular momentum, which must not change.

## Open questions

- With large time steps a fast tumble no longer keeps its energy. At which angle per step do we
  divide the step, and at which time warp do we give up and freeze the rotation?
