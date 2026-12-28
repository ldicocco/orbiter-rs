# Chapter 11 · Where the Planets Are

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 7 and 10. *Orbiter:* `Src/Celbody/Vsop87/Vsop87.cpp` and its data files, `Src/Orbiter/CelBody.cpp`.
> *Programs:* `ch11_planets`.

Mars does not follow an ellipse. Jupiter pulls it back and forth, and the other planets help. In
1988 Pierre Bretagnon and Gérard Francou in Paris published a solution for all of these
disturbances: for every planet and every coordinate, a sum of hundreds of cosines. VSOP87 is
accurate to about an arcsecond over thousands of years. It has no idea of gravity left in it.
It is a list of numbers, 50,000 lines long, and it is right.

**In this chapter you will learn:**

- why the real orbits of planets are sums of oscillations
- how to evaluate a series, and how to know where to stop
- how to get velocities without computing the series twice
- why the original evaluates a planet every few minutes and interpolates in between
- how to compare with JPL's ephemeris

## A sum of clocks

Every coordinate is a polynomial in time, whose coefficients are sums:

$$
L(T) = \sum_{k=0}^{5} T^k \sum_j A_{kj} \cos\left(B_{kj} + C_{kj} T\right),
$$

with $T$ in thousands of Julian years since J2000. Each $C$ is a frequency of the solar
system: a multiple of one planet's motion plus a multiple of another's.

![The 63 largest terms of the Earth's longitude. The first is the ellipse, the others are pulls of the Moon and the planets. After J. Meeus.](../images/ch11-series.svg)

## Cutting it off

The terms are sorted by size. If the last one kept is $A_N$ and there are $N$ of them, the error
is about $2\sqrt{N} A_N$. Orbiter reads the wanted precision (`ErrorLimit`) from the
planet's configuration file and keeps as many terms as it needs.

## Sampling

Even a short series has hundreds of cosines per planet. Orbiter evaluates it only every
`SamplingInterval` seconds, several minutes apart, together with the velocity, and puts a
polynomial through the samples. We do the same, with a cubic Hermite interpolation that
reproduces positions and velocities at both ends, and test the error in between.

## In Orbiter

Every planet is a DLL derived from `CELBODY2`, and a function `clbkEphemeris` returns positions
and velocities in a frame that flags describe. In Rust an ephemeris is a trait with one method
from a date to a state, and VSOP87 one of its implementations. The data files are read, not
compiled in.

![The inner planets at J2000, computed from mean elements. Dots on the orbits mark the perihelia.](../images/ch11-planets.svg)

## At work

`ch11_planets` prints the planets for a date, and compares with JPL Horizons values stored in
the repository.

## Open questions

- Which frame do `Vsop87B` and `Vsop87E` files use exactly, and why does Orbiter take B for
  the inner planets and E for Jupiter? (check: Jupiter has moons, so its barycenter matters)
