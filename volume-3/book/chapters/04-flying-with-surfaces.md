# Chapter 4 · Flying with Surfaces

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 3, and Volume 2, Chapters 1 and 8. *Orbiter:* `Src/Orbiter/Vessel.cpp`
> (`CreateControlSurface`, `UpdateAerodynamicForces`), `Src/Vessel/DeltaGlider/`. *Programs:*
> `ch04_trim`.

In space, a push on the stick makes a ship turn, and it turns until somebody stops it. In air,
a push on the stick makes the nose rise by a few degrees, and there it stays. Nobody programmed
this. It follows from where the wing is and where the center of mass is.

A well-built airplane flies without its pilot, and a badly built one cannot be flown at all.
The difference can be thirty centimeters.

**In this chapter you will learn:**

- why a ship with its lift behind the center of mass returns to its angle
- what elevator, ailerons, rudder and trim do, and what they do not
- how an airplane exchanges height and speed all by itself, in slow waves
- how a computer flies a coordinated turn
- how to pass control from thrusters to surfaces on the way down

## Stable by geometry

Take the torque of all forces about the center of mass and divide it by $q _\infty S c$, where
$c$ is the chord. A ship is stable in pitch if this moment falls when the angle of attack
grows:

$$
\frac{\partial c_M}{\partial \alpha} < 0.
$$

Then a gust that raises the nose produces a torque that lowers it. Where the moment is zero,
the ship is **trimmed**. The elevator, seven meters behind the center, moves this point.

![The pitching moment of the Delta-glider. The elevator does not turn the nose; it chooses the angle at which the nose rests.](../images/ch04-trim.svg)

The steep part of the curves is worth a look: the lift acts only 0.3 meters behind the center,
and still the ship finds its angle within seconds. Beyond the stall the curves turn, and the
ship becomes hard to hold.

## Three axes

![The control surfaces of a Delta-glider, seen from above.](../images/ch04-surfaces.svg)

Each surface is a small wing that adds lift where it is:

$$
\Delta L = \delta\thinspace  q_\infty\thinspace  S_c\thinspace  \Delta c_L, \qquad -1 \leq \delta \leq 1.
$$

The effect grows with the dynamic pressure. In thin air the surfaces are useless and the
thrusters have to help; near the ground at high speed they are strong enough to break
something. The Space Shuttle switched off its pitch thrusters on the way down at a dynamic
pressure of about 1 kilopascal.

## Waves in the sky

![A glider that starts too fast. It climbs, becomes slow, sinks, becomes fast, and climbs again.](../images/ch04-phugoid.svg)

If the angle of attack stays the same and the ship is a little too fast, its lift is larger
than its weight. It climbs, loses speed, and comes back. Frederick Lanchester described this
motion in 1908 and called it **phugoid**. Its period hardly depends on the airplane:

$$
T \approx \sqrt{2}\thinspace \pi\thinspace \frac{v}{g}.
$$

For 107 meters per second that is 49 seconds. In the figure the waves are shorter, because the
air gets denser and the ship slower on its way down.

## In Orbiter

`CreateControlSurface` takes the kind, the area, the change of $c_L$, a reference point and the
axis on which the surface turns. Users choose with a key which surfaces the stick moves: none,
pitch only, or all (User Manual, Chapter 12). The Delta-glider's elevator has 1.4 square meters
and $\Delta c_L = 1.7$, its ailerons 0.3 square meters each, 7.5 meters from the middle. Trim
is a slow elevator that keeps its place. There is no autopilot for the atmosphere in the core;
the Delta-glider brings one of its own, a script (`Script/aap.lua` in its source).

## At work

`ch04_trim` finds the trimmed angle and speed for each position of the elevator, gives the ship
a push, and prints the damped oscillation that follows.

## Open questions

- With long steps the short oscillation of the nose becomes unstable. How does the port limit
  the step in dense air? The original limits the angle per step (check).
- Should the port offer a simple attitude hold for flight in air, as most readers will expect?
