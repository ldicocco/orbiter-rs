# The Formulas of Orbital Mechanics

All formulas are for one body around another, with $\mu = GM$ and the distance $r$ measured from the
*center* of the planet. Volume 2, Appendix A continues with maneuvers.

## Circular orbits

| Quantity | Formula |
|---|---|
| speed | $v = \sqrt{\mu/r}$ |
| period | $T = 2\pi\sqrt{r^3/\mu}$ |
| angular speed | $n = \sqrt{\mu/r^3}$ |
| escape speed | $v_\text{esc} = \sqrt{2\mu/r}$ |

![Circular speed and escape speed above the Earth.](../images/appe-speeds.svg)

```text
{{#include ../../code/output/appe_circular.txt}}
```

The first table ends with the geostationary orbit: 1436.1 minutes are the 23 hours and 56 minutes of
a sidereal day. An orbit with the period of the Martian day is 17,038 kilometers high. (Both heights
are those above the mean radius. Tables that count from the equator have 35,786 and 17,032.)

## Any orbit

Energy, angular momentum, and what follows from them:

$$
\varepsilon = \frac{v^2}{2} - \frac{\mu}{r} = -\frac{\mu}{2a}
$$

$$
\mathbf{h} = \mathbf{r}\times\mathbf{v}, \qquad h = r v \cos\gamma = \sqrt{\mu p}
$$

$$
p = a(1-e^2), \qquad e = \sqrt{1 + \frac{2\varepsilon h^2}{\mu^2}}
$$

The equation of the path and the vis-viva equation:

$$
r = \frac{p}{1 + e\cos\nu}, \qquad v^2 = \mu\left(\frac{2}{r} - \frac{1}{a}\right)
$$

| Shape | $e$ | $a$ | $\varepsilon$ |
|---|---|---|---|
| circle | 0 | $r$ | negative |
| ellipse | between 0 and 1 | positive | negative |
| parabola | 1 | infinite | 0 |
| hyperbola | above 1 | negative | positive |

## The ends of an ellipse

$$
r_p = a(1-e), \qquad r_a = a(1+e)
$$

$$
a = \frac{r_p + r_a}{2}, \qquad e = \frac{r_a - r_p}{r_a + r_p}
$$

$$
v_p = \sqrt{\frac{\mu}{a}\,\frac{1+e}{1-e}}, \qquad v_a = \sqrt{\frac{\mu}{a}\,\frac{1-e}{1+e}}, \qquad r_p v_p = r_a v_a
$$

## Velocity and its direction

![The flight-path angle is the angle between the velocity and the local horizon.](../images/appe-flight-path.svg)

$$
v_r = \sqrt{\frac{\mu}{p}}\,e\sin\nu, \qquad v_h = \sqrt{\frac{\mu}{p}}\,(1 + e\cos\nu), \qquad \tan\gamma = \frac{e\sin\nu}{1 + e\cos\nu}
$$

## Time

$$
n = \sqrt{\frac{\mu}{\lvert a \rvert^3}}, \qquad T = \frac{2\pi}{n}, \qquad M = n\,(t - t_p)
$$

| | Ellipse | Hyperbola |
|---|---|---|
| Kepler's equation | $M = E - e\sin E$ | $M = e\sinh E - E$ |
| true anomaly | $\tan\frac{\nu}{2} = \sqrt{\frac{1+e}{1-e}}\tan\frac{E}{2}$ | $\tan\frac{\nu}{2} = \sqrt{\frac{e+1}{e-1}}\tanh\frac{E}{2}$ |
| distance | $r = a(1 - e\cos E)$ | $r = a(1 - e\cosh E)$ |

For a nearly circular orbit, $\nu \approx M + 2e\sin M$.

## From a state to the elements

This is the textbook version, right-handed with $z$ to the north. Orbiter's has $y$ and $z$
exchanged, and the signs that go with it.

$$
\mathbf{h} = \mathbf{r}\times\mathbf{v}, \qquad \mathbf{n} = \mathbf{z}\times\mathbf{h}, \qquad \mathbf{e} = \frac{\mathbf{v}\times\mathbf{h}}{\mu} - \frac{\mathbf{r}}{r}
$$

$$
\cos i = \frac{h_z}{h}, \qquad \Omega = \operatorname{atan2}(n_y, n_x)
$$

$$
\cos\omega = \frac{\mathbf{n}\cdot\mathbf{e}}{n e} \;\text{ (and } \omega \to 2\pi - \omega \text{ if } e_z < 0\text{)}
$$

$$
\cos\nu = \frac{\mathbf{e}\cdot\mathbf{r}}{e r} \;\text{ (and } \nu \to 2\pi - \nu \text{ if } \mathbf{r}\cdot\mathbf{v} < 0\text{)}
$$

## From the elements to a state

In the plane of the orbit, with the first axis toward the periapsis,

$$
\mathbf{r} = r\,(\cos\nu, \sin\nu, 0), \qquad \mathbf{v} = \sqrt{\frac{\mu}{p}}\,(-\sin\nu,\; e + \cos\nu,\; 0),
$$

and then a turn by $\omega$ about $z$, by $i$ about $x$, and by $\Omega$ about $z$, in this order.

## Hyperbolas

With the speed $v_\infty$ far away and the distance $b$ at which the ship would pass if there were
no gravity,

$$
a = -\frac{\mu}{v_\infty^2}, \qquad e = 1 + \frac{r_p v_\infty^2}{\mu}, \qquad b = \lvert a \rvert \sqrt{e^2-1}.
$$

The path is turned by the angle $\delta$, with

$$
\sin\frac{\delta}{2} = \frac{1}{e}.
$$

At the periapsis the speed is $v_p = \sqrt{v_\infty^2 + v_\text{esc}^2}$.

## Disturbances

| Effect | Formula |
|---|---|
| drift of the node by the bulge | $\dot\Omega = -\frac32 J_2 (R/p)^2\, n \cos i$ |
| drift of the periapsis by the bulge | $\dot\omega = \frac34 J_2 (R/p)^2\, n\,(5\cos^2 i - 1)$ |
| sun-synchronous | $\dot\Omega = 360°/365.24$ per day |
| tide of a distant body | about $\mu_3\,r/d^3$ sideways, and twice that along the line to it |
| sphere of influence | $r_\text{SOI} = a\,(m/M)^{2/5}$ |
| Hill sphere; L1 and L2 are near its edge | $r_H = a\,(m/3M)^{1/3}$ |
| Jacobi's constant; $v$ is the speed in the turning frame, $\varrho$ the distance from its axis | $C = \frac12 v^2 - \mu_1/r_1 - \mu_2/r_2 - \frac12\,(\omega\,\varrho)^2$ |
| loss of altitude by drag, circular orbit | $\dot a = -\varrho\,v\,a\,c_D A/m$ |

## On the ground

| Quantity | Formula |
|---|---|
| shift of the ground track per revolution | $\Delta\lambda = -360°\;T/T_\text{sidereal}$ |
| highest latitude | $i$, or $180° - i$ for backward orbits |
| heading of a launch from latitude $\phi$ | $\sin\beta = \cos i / \cos\phi$ |
| distance to the horizon from altitude $h$ | $\sqrt{2Rh + h^2}$ |
| time in shadow, circular orbit with the Sun in its plane | $\frac{T}{\pi}\arcsin\frac{R}{r}$ |
| synodic period of two orbits | $1/T_s = \lvert 1/T_1 - 1/T_2 \rvert$ |
