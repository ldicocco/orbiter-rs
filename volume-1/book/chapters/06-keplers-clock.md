# Chapter 6 · Kepler's Clock

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 5. *Orbiter:* `Src/Orbiter/Element.cpp` (`Elements::EccAnomaly`).
> *Programs:* `ch06_kepler`.

When will the station be over your head? The ellipse says *where* it can be, but not *when*. On
an ellipse a ship is fast near the planet and slow far away, and there is no formula that
gives its place as a function of time. There cannot be one: Kepler's equation has no solution
in terms of ordinary functions. For four hundred years people have solved it by guessing
well and improving the guess, and so does every simulator, thousands of times per second.

**In this chapter you will learn:**

- why equal areas are swept in equal times
- the three anomalies, and which of them is a clock
- how to derive Kepler's equation from a circle and an area
- how Newton's method solves it, and when it fails
- how the original chooses its first guess

## Equal areas

![An orbit with eccentricity 0.6, divided into twelve equal times. All sectors have the same area.](../images/ch06-areas.svg)

In a short time the line to the ship sweeps a thin triangle of area
$\frac12 \lvert \mathbf{r} \times \mathbf{v} \rvert \Delta t = \frac12 h \Delta t$. Since $h$ is
constant, so is the rate. This is the conservation of angular momentum in Kepler's words. The
whole ellipse has the area $\pi a b$, which gives the third law,

$$
T = 2\pi\sqrt{\frac{a^3}{\mu}}.
$$

## Three anomalies

![The true anomaly is where the ship is. The mean anomaly is a clock hand that turns evenly. The eccentric anomaly connects the two.](../images/ch06-anomalies.svg)

The mean anomaly $M = n\thinspace (t - t_p)$, with $n = 2\pi / T$, is time written as an angle. Stretch
the ellipse into a circle, compare areas, and Kepler's equation appears:

$$
M = E - e \sin E.
$$

From $E$ to the true anomaly there is a formula:

$$
\tan\frac{\nu}{2} = \sqrt{\frac{1+e}{1-e}}\enspace \tan\frac{E}{2}.
$$

![Kepler's equation for four eccentricities. Close to the periapsis a comet moves through a large angle in a short time.](../images/ch06-equation.svg)

## Solving it

$$
E_{k+1} = E_k - \frac{E_k - e\sin E_k - M}{1 - e\cos E_k}
$$

![Newton's method doubles the number of correct digits with every iteration, once it is close. For a very long ellipse it first moves away.](../images/ch06-newton.svg)

For $e > 1$ the same steps with hyperbolic functions lead to $M = e\sinh E - E$.

## In Orbiter

`Elements::EccAnomaly` remembers the last solution and starts from it when the mean anomaly
has changed by less than 0.01, which is almost always. It takes at most 16 steps, none longer
than one radian, and stops when Kepler's equation is satisfied to $10^{-14}$. The ellipse and
the hyperbola have separate branches. The golden vectors in the section `element` cover both.

The memory of the last solution makes the function depend on its history: asked twice, it may
answer differently in the last digit. In Rust the guess becomes a visible argument.

## At work

`ch06_kepler` prints where the ISS and Halley's comet are at equal intervals of time.

## Open questions

- Orbiter has no universal variables, so $e = 1$ is a special case everywhere. Do we want
  them for the Lambert problem in Volume 2, Chapter 18?
