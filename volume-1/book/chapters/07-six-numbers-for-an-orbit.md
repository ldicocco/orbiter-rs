# Chapter 7 · Six Numbers for an Orbit

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 5 and 6. *Orbiter:* `Src/Orbiter/Element.cpp`, `Element.h`.
> *Programs:* `ch07_elements`.

A state is six numbers: three for the position, three for the velocity. They change every
instant and tell you nothing. An orbit is six numbers, too, and they stay. Five of them
describe an ellipse in space, and the sixth says where the ship was at a certain time. Pilots
think in these six, and scenario files are written in them. This chapter translates in both
directions.

**In this chapter you will learn:**

- the shape of a conic from its semi-major axis and eccentricity
- how three angles place an orbit in space
- how to get from position and velocity to elements and back
- what happens to the angles when an orbit is circular or lies in the equator
- how the original's left-handed frame changes the formulas

## The shape

![The parts of an ellipse. The planet is in one focus, not in the center.](../images/ch07-ellipse.svg)

$$
r = \frac{p}{1 + e\cos\nu}, \qquad p = a(1 - e^2) = \frac{h^2}{\mu}.
$$

The semi-major axis depends on the energy alone,

$$
a = -\frac{\mu}{2\varepsilon},
$$

and from this follows the *vis-viva equation*, the most useful formula of the book:

$$
v^2 = \mu\left(\frac{2}{r} - \frac{1}{a}\right).
$$

![Orbits with the same periapsis. Below an eccentricity of 1 they are closed, above it they are not.](../images/ch07-conics.svg)

## The place in space

![The six elements. The orbit crosses the reference plane at the ascending node and is tilted by the inclination.](../images/ch07-elements.svg)

- $\Omega$, the longitude of the ascending node: where the orbit crosses the reference plane
  upward.
- $i$, the inclination: how steeply it crosses.
- $\omega$, the argument of periapsis: how far from the node the lowest point is.

Orbiter uses the *longitude of periapsis* $\varpi = \Omega + \omega$ and the *mean longitude*
$L = \varpi + M$ at an epoch, because these stay meaningful when an orbit is nearly flat.

## From state to elements

With the eccentricity vector, which points to the periapsis,

$$
\mathbf{e} = \frac{1}{\mu}\left[\left(v^2 - \frac{\mu}{r}\right)\mathbf{r} - (\mathbf{r}\cdot\mathbf{v})\thinspace \mathbf{v}\right],
$$

all elements follow from dot products. In a circular orbit $\mathbf{e} = 0$ and has no
direction, and in an orbit in the reference plane there is no node. Orbiter replaces the
missing direction by a fixed one below a small threshold, and the port must use the same.

## In Orbiter

`Elements::Calculate(R, V, t)` does it all and stores 20 intermediate results, because the
instruments ask for them. `Update(pos, vel)` moves along the orbit without solving anything
again. In Rust we separate `Elements` (six numbers and an epoch) from `Conic` (what follows
from them), and make the kind of conic an `enum`.

## At work

`ch07_elements` reads the `ELEMENTS` line of the ISS from a scenario, computes its state, and
turns it back.

## Open questions

- An `enum` for ellipse and hyperbola, or one struct with a signed $a$ as in the original?
  The second is shorter and hides mistakes.
