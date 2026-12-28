# Chapter 18 · Time Warp and Stable Orbits

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 7, 9 and 17. *Orbiter:* `Src/Orbiter/Rigidbody.cpp` (`Update`, `Encke`), `Config.cpp` (defaults).
> *Programs:* `ch18_warp`.

A trip to Mars takes seven months, and nobody wants to sit through it. Orbiter can run a
hundred thousand times faster than real time. At 60 frames per second, one step then covers 28
minutes. The ISS makes a revolution in 92. No integrator can go around the Earth in three and a
half steps, and yet the station stays where it should be. How?

**In this chapter you will learn:**

- what goes wrong at high time warp, and when
- the idea of Encke: integrate only the difference
- when the original switches from one method to the other, and what it gives up
- why a ship should not thrust at high warp
- how to jump over a year without computing it

## The difference is small

![Encke's method. The ellipse is solved exactly, and only the small deviation from it is integrated.](../images/ch18-encke.svg)

In a stable orbit, the planet provides 99.9 percent of all acceleration. For this part we have
the exact solution of Chapters 6 and 7, for any length of step. Write the path as the ellipse
plus a deviation, $\mathbf{r} = \mathbf{r}_K + \mathbf{d}$. The deviation obeys

$$
\ddot{\mathbf{d}} = \mathbf{a}_\text{rest} + \mu\left(\frac{\mathbf{r}_K}{r_K^3} - \frac{\mathbf{r}}{r^3}\right),
$$

and stays small and slow, so that large steps are harmless.

## When

`RigidBody::Update` switches to this *stabilized* mode when a step covers more than 1 percent of
an orbit and one body provides more than 95 percent of the gravity. Both numbers can be
changed in the configuration.

## What it gives up

A comment in the source says that Encke's method "doesn't seem very stable", and
gravitational disturbances are switched off in it altogether. So at high warp, Orbiter's ISS
follows a pure ellipse: its plane does not turn, and the Moon does not pull. We keep this first,
because the port must give the same results, and then look for the reason. If the port finds a
stable version, it becomes an option.

## Time jumps

The scenario editor can jump to a date. Ships are then moved along their ellipse in one step.

## At work

`ch18_warp` flies the ISS for ten days at 1, 100, 10,000 and 100,000 times real time, and
compares where it ends.

## Open questions

- Why is it unstable? A suspect: the reference ellipse is replaced (*rectified*) in every step,
  and the deviation starts from zero with the wrong acceleration. (check, with an experiment)
