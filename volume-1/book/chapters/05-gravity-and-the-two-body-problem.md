# Chapter 5 · Gravity and the Two-Body Problem

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 1 and 2. *Orbiter:* `Src/Orbiter/Psys.cpp` (`SingleGacc`), `Element.cpp`.
> *Programs:* `ch05_energy`.

The Moon does not go around the Earth. Both go around a point that lies between their centers,
1700 kilometers below the ground under your feet when the Moon is overhead. And yet we may
compute the Moon's path as if the Earth stood still. This chapter shows why, and then finds two
numbers that never change along an orbit. They decide what the orbit looks like before we have
computed a single point of it.

**In this chapter you will learn:**

- how two moving bodies become one body around a fixed center
- why angular momentum keeps an orbit in a plane
- why the total energy decides between ellipse, parabola and hyperbola
- where the factor $\sqrt 2$ between circular and escape speed comes from
- how these quantities check an integrator

## From two bodies to one

Newton's law gives each body an acceleration toward the other. Subtract the two, and the
relative position $\mathbf{r} = \mathbf{r}_2 - \mathbf{r}_1$ obeys

$$
\ddot{\mathbf{r}} = -\frac{\mu}{r^3}\thinspace \mathbf{r}, \qquad \mu = G\thinspace (m_1 + m_2).
$$

![The Earth and the Moon turn around their common center of mass, which lies inside the Earth.](../images/ch05-barycenter.svg)

For a ship, its own mass in $\mu$ does not matter. For the Moon it is 1.2 percent, and the
month would be wrong by four hours without it.

## What stays: angular momentum

$\mathbf{h} = \mathbf{r} \times \mathbf{v}$ does not change, because gravity pulls along
$\mathbf{r}$ and has no lever. So $\mathbf{r}$ always stays perpendicular to $\mathbf{h}$, and
the orbit lies in a plane.

## What stays: energy

The energy per kilogram is

$$
\varepsilon = \frac{v^2}{2} - \frac{\mu}{r}.
$$

Split the speed into a part along $\mathbf{r}$ and a part across it. The second is $h/r$, so

$$
\varepsilon = \frac{v_r^2}{2} + \left(\frac{h^2}{2r^2} - \frac{\mu}{r}\right).
$$

The bracket is a valley with a steep wall on the inside. The ship moves in it like a ball.

![The effective potential. The energy, a horizontal line, decides whether the distance stays between two limits or not.](../images/ch05-wells.svg)

Below zero the ship is caught between two distances. At zero it just escapes. Setting
$\varepsilon = 0$ gives the escape speed $v = \sqrt{2\mu/r}$, the circular speed times
$\sqrt 2$.

## In Orbiter

`SingleGacc` computes the pull of one body, `Gacc` the sum of all. Orbiter never uses
$\varepsilon$, but its Orbit MFD shows what follows from it. We use both invariants in tests:
an integrator that changes them is lying.

## At work

`ch05_energy` flies the orbits of Chapter 1 and prints energy and angular momentum at every
quarter of the way.

## Open questions

- Is this the place for the proof that a sphere attracts like a point? Newton needed years
  for it. A box in Chapter 15 may be better, where it stops being true.
