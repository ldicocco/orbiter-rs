# Chapter 15 · Lumpy Planets

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 7 and 14. *Orbiter:* `Src/Orbiter/PinesGrav.cpp`, `Psys.cpp` (`SingleGacc_perturbation`), `Doc/Orbiter Technical Reference/gravity.tex`.
> *Programs:* `ch15_nodes`.

The Earth is not a ball. It turns, and its waist is 21 kilometers thicker than its height
suggests. For an orbit that is a permanent, gentle pull to the side, and a gyroscope that is
pulled to the side does what gyroscopes do. The plane of the ISS turns by five degrees every
day. Whole families of satellites live from this effect: they take their pictures at the same
local time every day, for years, without fuel.

**In this chapter you will learn:**

- how a bulge turns the plane of an orbit
- what the coefficient J2 means, and the ones that follow it
- why sun-synchronous orbits have an inclination of about 98 degrees
- how a gravity field with thousands of coefficients is evaluated without a singularity at the poles
- what the original computes by default, and what it does not

## The bulge

![The bulge pulls the ship toward the equator. The torque tilts the angular momentum sideways, and the plane of the orbit turns.](../images/ch15-bulge.svg)

The potential of a flattened planet is

$$
U = -\frac{\mu}{r}\left[1 - J_2\left(\frac{R}{r}\right)^2 \frac{3\sin^2\phi - 1}{2} - \dots\right],
$$

with $J_2 = 1.0826 \cdot 10^{-3}$ for the Earth. Averaged over a revolution, the node moves with

$$
\dot\Omega = -\frac{3}{2} J_2 \left(\frac{R}{p}\right)^2 n \cos i.
$$

![How fast the plane of a circular orbit turns. Where the curves cross the dashed line, the orbit keeps its angle to the Sun.](../images/ch15-nodes.svg)

The periapsis moves, too, except at an inclination of 63.4 degrees. Communication satellites
for the far north use this (Molniya orbits).

## Beyond J2

Orbiter knows three levels: a perfect ball; a few coefficients `JCoeff` in the planet's file;
and since 2024 complete models such as EGM96 for the Earth, with hundreds of thousands of
coefficients, read from `GravityModels/`. `Earth.cfg` asks for the first 10 degrees of it. The usual formulas for these divide by the cosine of
the latitude. Samuel Pines found a form in 1973 that does not, and `PinesGrav.cpp` uses it.

## In Orbiter

Non-spherical gravity is switched *off* by default, and it is suppressed when a step is longer
than a certain part of an orbit, because the averages would come out wrong. The golden vectors
have a section `pines`.

## At work

`ch15_nodes` lets the ISS fly for ten days with a ball, with J2 and with EGM96, and compares
the drift of the node with the formula.

## Open questions

- Should the port switch it on by default? It costs little today, but it changes every
  scenario. Proposal: follow the original, and make it one click.
