# Chapter 15 · Shadows, Clouds and Rings

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 14, and Volume 1, Chapter 21. *Orbiter:*
> `Doc/Orbiter Technical Reference/lighting.tex`, `Src/Orbiter/Planet.cpp`. *Programs:*
> `ch15_eclipse`.

Every ninety minutes the space station flies into the night. It takes eight seconds: the Sun
flattens, turns orange, then red, and is gone. For these eight seconds a simulator has to know
how much of a disc is behind another disc.

This chapter is about everything that stands in the way of light: planets, clouds, rings, and
the ship itself, which would like to see its own shadow on the runway.

**In this chapter you will learn:**

- how to compute umbra and penumbra from three angles
- how good the simple formula of the original is
- how a layer of clouds is drawn from above, from below, and from inside
- how rings and planets cast shadows on each other
- how the shadow of a ship reaches the ground in a world that is 12,000 kilometers wide

## Three angles

![The shadow of a planet. In the umbra the Sun is hidden completely, in the penumbra partly, and behind the tip a ring of the Sun remains.](../images/ch15-umbra.svg)

Seen from the ship, the Sun and the planet are discs with the angular radii

$$
\alpha_s = \arcsin\frac{R_s}{d_s}, \qquad \alpha_p = \arcsin\frac{R_p}{d_p},
$$

and their centers are the angle $\theta$ apart. There is full light for
$\theta \geq \alpha_p + \alpha_s$ and none for $\theta \leq \alpha_p - \alpha_s$. In between,
the original draws a straight line:

$$
f = \frac{\theta + \alpha_s - \alpha_p}{2\alpha_s}.
$$

The exact area of two overlapping discs needs two arccosines more:

![The part of the Sun that is visible during an eclipse: the straight line of the original, the Sun behind the edge of a planet, and the Sun behind a Moon that looks as large.](../images/ch15-overlap.svg)

The largest error behind a planet is six percent of the full light, and it lasts a second. The
port uses the exact formula, because it costs nothing today. If the planet is the smaller disc,
it can be completely in front of the Sun, and $1 - (\alpha_p/\alpha_s)^2$ of the light remains:
an annular eclipse.

## Clouds

A cloud layer is a second sphere, for the Earth at 7 kilometers, with tiles of its own
(Appendix C). It rotates a little faster than the planet if the file says so. Its shadow on the
ground lies at $h \tan z$ beside it, with the zenith angle $z$ of the Sun. From above this is
enough. From below, near the layer, a picture on a sphere looks like a painted ceiling, so
small structure is mixed in. A flight through it is a few seconds of white.

Real volumes of clouds are not a goal of version 1.

## Rings

![A planet with rings like Saturn's, lit from the front left. The planet's shadow falls on the far half of the rings, and the rings draw a dark band on the planet.](../images/ch15-rings.svg)

Both shadows are one line of geometry each. A point $\mathbf{p}$ of the rings is dark if the
planet is between it and the Sun:

$$
\mathbf{p}\cdot\mathbf{s} < 0 \quad\text{and}\quad \lvert\mathbf{p}\times\mathbf{s}\rvert < R,
$$

with the direction $\mathbf{s}$ to the Sun. A point of the planet is in the shadow of the rings
if the way from it to the Sun crosses the plane of the rings between the inner and the outer
radius.

## Shadows of ships

A shadow map has a limited number of pixels. Bevy's cascades of maps cover some hundred meters
around the camera, which is what we need for a ship on a runway and for its own wings. They
need the scene in ordinary numbers, and the camera is at the origin anyway (Volume 1, Chapter
20).

## In Orbiter

The note on lighting describes the formulas above, and one more rule: near the ground the light
is reduced for a Sun lower than about 10 degrees. How dark a shadow on the ground is, follows
from the density of the air: $e^{-0.6\varrho_0}$, but at most 0.8 and at least 0.1. The
documentation has a slightly different formula. Saturn's rings reach from 1.278 to 2.407 radii,
those of Uranus from 1.335 to 2.005.

## At work

`ch15_eclipse` follows the ISS through an entry into the shadow and prints the light every
second, with both formulas.

## Open questions

- May a shadow of a cloud fall on a ship that flies below it?
- Rings from close up are not a surface but pieces of ice. Particles near the camera?
