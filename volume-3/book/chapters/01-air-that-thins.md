# Chapter 1 · Air That Thins

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 2, Chapter 3. *Orbiter:* `Src/Orbiter/Planet.cpp` (`GetAtmParam`).
> *Programs:* `ch01_fall`.

On 14 October 2012 Felix Baumgartner stepped out of a capsule under a balloon, 39 kilometers
above New Mexico. After fifty seconds the fall was faster than sound. Then something happened
that no falling stone in a schoolbook does: the fall became slower and slower, although gravity
pulled as before.

The reason stands above every point of the ground: a column of air, ten tonnes for each square
meter. It carries itself, and from this one fact follows how it thins with the altitude.

**In this chapter you will learn:**

- why pressure is the weight of the air above
- what a scale height is, and how large it is on other planets
- how density turns into a force that grows with the square of the speed
- what terminal speed is, and why it changes during a fall
- how a planet gets air in the simulator, and where that air ends

## A column that carries itself

![A slice of air is carried by the pressure below it, which must be larger than the pressure above it by the weight of the slice.](../images/ch01-column.svg)

The slice in the figure does not fall, so the forces on it cancel:

$$
\frac{dp}{dh} = -\varrho\thinspace  g.
$$

Pressure and density are connected by the ideal gas law, $p = \varrho R T$, where $R$ is the
gas constant of this mixture (287 J/(kg K) for the Earth's air). If the temperature is the same
everywhere, the equation has a famous solution:

$$
p(h) = p_0\thinspace  e^{-h/H}, \qquad H = \frac{R T}{g} = \frac{p_0}{\varrho_0\thinspace  g}.
$$

$H$ is the **scale height**. Every climb by $H$ leaves 37 percent of the pressure, and every
climb by $0.69\thinspace H$ leaves half of it.

![Density in simple atmospheres, from the original's planet files. A straight line on this scale is an exponential law, and a flat line is a small scale height.](../images/ch01-planets.svg)

Titan is the surprise: it is small and cold, but its weak gravity keeps a deep, dense
atmosphere. Venus has 50 times the Earth's density on the ground, and Mars has a sixtieth.

## A force that grows with the square

A body that moves with the speed $v$ meets a mass $\varrho v A$ of air per second and gives it
a part of its own speed. That is the reason for the form

$$
D = \frac{1}{2}\varrho v^2\thinspace  c_D\thinspace  A = q_\infty\thinspace  c_D\thinspace  A.
$$

The combination $q _\infty = \frac{1}{2}\varrho v^2$, the **dynamic pressure**, is the most
important number of this volume. A fall is steady when the drag equals the weight:

$$
v_t = \sqrt{\frac{2 m g}{\varrho\thinspace  c_D A}}.
$$

![A jump from 39 kilometers, computed for a person of 130 kilograms with a suit. The dashed line is the speed of sound in the standard atmosphere.](../images/ch01-fall.svg)

High up the terminal speed is enormous, and the person never reaches it. After fifty seconds
the air has become dense enough, and from there on the fall follows the terminal speed
downward: it halves about every ten kilometers.

## In Orbiter

A planet file with `AtmPressure0` and `AtmDensity0` has exactly this exponential atmosphere,
and nothing else is needed: `Planet::GetAtmParam` computes $H$ from the two numbers and gives
the whole planet a temperature of 288 K, even Venus. The other entries are `AtmGasConstant`,
`AtmGamma` and `AtmAltLimit`, above which there is vacuum. Venus is still computed this way,
unless you choose a module (Chapter 2). The altitude is measured from the mean radius, not from
the ground, so there is more air in a valley than on a mountain, as there should be.

## At work

`ch01_fall` lets a person, a hammer and a feather fall on Earth, on Mars and on the Moon, and
prints a table of the speeds. Appendix B has the atmospheres of all bodies.

## Open questions

- The temperature of 288 K everywhere gives the wrong speed of sound on Venus and Titan. The
  Mach number is shown by an instrument, so the port keeps it, and says so (check whether
  scenarios depend on it).
- Where the atmosphere ends, the density jumps to zero. Is that visible in an orbit that
  crosses the limit?
