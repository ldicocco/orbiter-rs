# Appendix A · The Formulas of Flight in Space

This appendix continues Volume 1, Appendix E, which has the formulas of undisturbed orbits. Here are
the engines, the maneuvers, the motion near another ship, and the turning of the ship itself. All
burns are sudden unless the text says otherwise, and $\mu = GM$ belongs to the body in whose field
the ship flies. Appendix B has numbers.

## The rocket

| Quantity | Formula |
|---|---|
| thrust | $F = \dot m\thinspace v_e$ |
| exhaust speed and specific impulse | $v_e = I _{sp}\thinspace g_0$, with $g_0 = 9.80665$ m/s² |
| change of speed | $\Delta v = v_e \ln\frac{m_0}{m_1}$ |
| mass ratio | $\frac{m_0}{m_1} = e^{\Delta v/v_e}$ |
| propellant | $m_0 - m_1 = m_0\left(1 - e^{-\Delta v/v_e}\right)$ |
| burn time | $t_b = \frac{m_0 v_e}{F}\left(1 - e^{-\Delta v/v_e}\right)$ |
| the same, for small burns | $t_b \approx m_0\thinspace \Delta v/F$ |
| several stages | $\Delta v = \sum_i v _{e,i} \ln\frac{m _{0,i}}{m _{1,i}}$ |

Orbiter's configuration files call $v_e$ the "Isp" and give it in meters per second. For values in
seconds multiply by $g_0$.

A thruster that pushes at the point $\mathbf{r}$ (from the center of mass) with the force
$\mathbf{F}$ gives the acceleration $\mathbf{F}/m$ and a torque (see "Turning" below).

## Changing the size of an orbit

Any burn along the velocity at the distance $r$, from the vis-viva equation:

$$
\Delta v = \sqrt{\mu\left(\frac{2}{r} - \frac{1}{a_2}\right)} - \sqrt{\mu\left(\frac{2}{r} - \frac{1}{a_1}\right)}
$$

Between two circles, along half an ellipse (Hohmann):

$$
\Delta v_1 = \sqrt{\frac{\mu}{r_1}}\left(\sqrt{\frac{2 r_2}{r_1+r_2}} - 1\right), \qquad \Delta v_2 = \sqrt{\frac{\mu}{r_2}}\left(1 - \sqrt{\frac{2 r_1}{r_1+r_2}}\right)
$$

$$
t = \pi\sqrt{\frac{(r_1+r_2)^3}{8\mu}}
$$

Small changes of a nearly circular orbit with the angular speed $n = v/r$:

| A push of $\Delta v$ | changes |
|---|---|
| forward | the opposite side by $4\thinspace \Delta v/n$ |
| forward | the semi-major axis by $2\thinspace \Delta v/n$ |
| forward | the period by $3 T\thinspace \Delta v/v$ |
| outward | the heights a quarter of a revolution before and after by $\mp\Delta v/n$ |
| normal to the orbit | the plane by the angle $\Delta v/v$ |

## Turning the plane

For the angle $i$ between the planes, at a node, without and with a change of speed:

$$
\Delta v = 2 v \sin\frac{i}{2}, \qquad \Delta v = \sqrt{v_1^2 + v_2^2 - 2 v_1 v_2 \cos i}
$$

![Both changes in one burn: the third side of a triangle is always shorter than the two others together.](../images/appa-burn.svg)

If the ship stays normal to its changing orbit during the burn, $\Delta v = v\thinspace i$, with $i$ in
radians. The angle between two orbits with the unit normals $\hat{\mathbf{h}}_1$ and
$\hat{\mathbf{h}}_2$, and the direction of the line on which they meet:

$$
\cos i = \hat{\mathbf{h}}_1\cdot\hat{\mathbf{h}}_2, \qquad \mathbf{k} = \mathbf{h}_1\times\mathbf{h}_2
$$

$$
\cos i = \cos i_1 \cos i_2 + \sin i_1 \sin i_2 \cos(\Omega_1 - \Omega_2)
$$

A launch site at the latitude $\varphi$ can reach every inclination $i \ge \lvert\varphi\rvert$
directly. The direction of flight at the launch, from north toward east, without the rotation of the
Earth:

$$
\sin\beta = \frac{\cos i}{\cos\varphi}
$$

## Burns take time

Start half a burn time before the point. In an orbit with the angular speed $n$, a ship that keeps
its attitude in space during the burn loses about

$$
\frac{\Delta v\thinspace (n\thinspace t_b)^2}{24}
$$

compared with a sudden push. A ship that follows its velocity loses less, for small burns much less
(Chapter 12).

## Leaving and arriving

With $v _\infty$, the speed that remains far away, for a burn at the distance $r_p$ from a circular
orbit:

$$
\Delta v = \sqrt{v_\infty^2 + \frac{2\mu}{r_p}} - \sqrt{\frac{\mu}{r_p}}
$$

The same formula gives the burn that catches a ship into the circle. To enter only an ellipse with
the semi-major axis $a$:

$$
\Delta v = \sqrt{v_\infty^2 + \frac{2\mu}{r_p}} - \sqrt{\mu\left(\frac{2}{r_p} - \frac{1}{a}\right)}
$$

| Quantity | Formula |
|---|---|
| eccentricity of the hyperbola | $e = 1 + \frac{r_p v _\infty^2}{\mu}$ |
| angle from the burn to the final direction | $\nu _\infty = \arccos\left(-\frac{1}{e}\right)$ |
| turn of the velocity in a flyby | $\delta = 2\arcsin\frac{1}{e}$ |
| offset to aim at, for a given $r_p$ | $b = r_p\sqrt{1 + \frac{2\mu}{r_p v _\infty^2}}$ |
| sphere of influence of a planet | $r _\text{SOI} = a\left(\frac{m}{M}\right)^{2/5}$ |

## Meeting a moving target

With circular orbits around the same body and angular speeds $n_1$ and $n_2$. A negative angle means
"behind".

| Quantity | Formula |
|---|---|
| lead angle of the target at the start of a transfer | $\theta = \pi - n_2 t$ |
| the same, from the radii | $\theta = \pi\left(1 - \left(\frac{r_1+r_2}{2 r_2}\right)^{3/2}\right)$ |
| time between two chances | $T_s = \frac{2\pi}{\lvert n_1 - n_2 \rvert}$ |
| period to catch up $\theta$ in $k$ revolutions | $T' = T\left(1 - \frac{\theta}{2\pi k}\right)$ |
| gain per revolution, lower by $\Delta a$ | $\Delta s = 3\pi\thinspace \Delta a$ |

## Near the target

![The frame of the station: x forward, y away from the planet, z to complete the axes.](../images/appa-frame.svg)

The equations of Clohessy and Wiltshire (or Hill) hold for a target on a circular orbit, for
distances small against its radius:

$$
\ddot x = -2n\dot y + a_x, \qquad \ddot y = 3n^2 y + 2n\dot x + a_y, \qquad \ddot z = -n^2 z + a_z
$$

Without engines, from the place $x_0, y_0, z_0$ and the velocity $u_0, v_0, w_0$, with $\tau = nt$:

$$
x = x_0 - 6(\tau - \sin\tau)\thinspace y_0 + \frac{4\sin\tau - 3\tau}{n}\thinspace u_0 - \frac{2(1-\cos\tau)}{n}\thinspace v_0
$$

$$
y = (4 - 3\cos\tau)\thinspace y_0 + \frac{2(1-\cos\tau)}{n}\thinspace u_0 + \frac{\sin\tau}{n}\thinspace v_0
$$

$$
z = z_0\cos\tau + \frac{\sin\tau}{n}\thinspace w_0
$$

The velocities are the derivatives:

$$
\dot x = -6n(1 - \cos\tau)\thinspace y_0 + (4\cos\tau - 3)\thinspace u_0 - 2\sin\tau\thinspace v_0
$$

$$
\dot y = 3n\sin\tau\thinspace y_0 + 2\sin\tau\thinspace u_0 + \cos\tau\thinspace v_0
$$

Three ways from a point at the distance $d$ behind the target, on its orbit, to the target:

| Way | First push | Sum of both | Time |
|---|---|---|---|
| push backward | $\frac{d}{3T}$ | $\frac{2d}{3T}$ | $T$ |
| push inward | $\frac{n d}{4}$ | $\frac{n d}{2}$ | $\frac{T}{2}$ |
| straight with the speed $u$ | $u$ | $2u + 2nd$ | $\frac{d}{u}$ |

The $2nd$ in the last line are for holding the ship on the straight line.

## The last meters

| Quantity | Formula |
|---|---|
| highest speed from which one can stop | $v = \sqrt{2 a d}$ |
| speed in proportion to the distance, $v = d/k$: time from $d_1$ to $d_2$ | $k \ln\frac{d_1}{d_2}$ |
| brake needed for it | $a = \frac{d}{k^2}$ |

For two docking ports, $A$ on the ship and $B$ on the target, with the points $\mathbf{p}$, the
approach directions $\mathbf{d}$ and the up directions $\mathbf{u}$, all in one frame:

| Error | Formula |
|---|---|
| distance along the axis | $(\mathbf{p}_A - \mathbf{p}_B)\cdot\mathbf{d}_B$ |
| sideways offset | the rest of $\mathbf{p}_A - \mathbf{p}_B$ |
| angle between the axes | $\arccos(-\mathbf{d}_A\cdot\mathbf{d}_B)$ |
| roll, when the axes agree | $\arccos(\mathbf{u}_A\cdot\mathbf{u}_B)$, positive or negative by the side to which $\mathbf{u}_A$ leans |

## Attitude

A turn by $\theta$ about the unit vector $\mathbf{n}$, in the usual convention:

$$
q = \left(\cos\frac{\theta}{2},\enspace  \mathbf{n}\sin\frac{\theta}{2}\right), \qquad \mathbf{v}' = q\thinspace (0,\mathbf{v})\thinspace q^{*}
$$

| Task | Formula |
|---|---|
| first $q_1$, then $q_2$, both about fixed axes | $q = q_2 q_1$ |
| first $q_1$, then $q_2$ about the ship's own axes | $q = q_1 q_2$ |
| the turn from attitude $q_1$ to $q_2$, in the ship's axes | $q_1^{\ast} q_2$ |
| the angle of a turn | $\theta = 2\operatorname{atan2}\left(\lvert \mathbf{q}_v \rvert, \lvert q_0 \rvert\right)$ |
| exact step with a constant $\mathbf{w}$ | the turn by $w\thinspace \Delta t$ about $\mathbf{w}/w$ |
| from the ship to the world | $\mathbf{r} _\text{world} = \mathbf{r} _\text{ship} + R\thinspace \mathbf{r}$ |

## Turning

These are in the convention of the original, in the ship's frame with $x$ right, $y$ up and
$z$ forward, a left-handed system. A positive $w_x$ lifts the nose, a positive $w_y$ turns it to
the left, a positive $w_z$ lowers the right wing. The vector product is the usual formula for the
components. The textbook has the factors of every product the other way around.

| Quantity | Original | Textbook |
|---|---|---|
| velocity of a point of the ship | $\mathbf{r}\times\mathbf{w}$ | $\mathbf{w}\times\mathbf{r}$ |
| torque of a force | $\mathbf{F}\times\mathbf{r}$ | $\mathbf{r}\times\mathbf{F}$ |
| Euler's equations | $J\dot{\mathbf{w}} + (J\mathbf{w})\times\mathbf{w} = \mathbf{T}$ | $J\dot{\mathbf{w}} + \mathbf{w}\times(J\mathbf{w}) = \mathbf{T}$ |

Here $J$ are the moments of inertia per kilogram, which Orbiter calls PMI, in m², and $\mathbf{T}$
is the torque per kilogram. In components, for the original:

$$
J_x\dot w_x = T_x - (J_y - J_z)\thinspace w_y w_z
$$

$$
J_y\dot w_y = T_y - (J_z - J_x)\thinspace w_z w_x
$$

$$
J_z\dot w_z = T_z - (J_x - J_y)\thinspace w_x w_y
$$

Without a torque two numbers stay constant, and make good tests:

$$
2E = J_x w_x^2 + J_y w_y^2 + J_z w_z^2, \qquad L^2 = J_x^2 w_x^2 + J_y^2 w_y^2 + J_z^2 w_z^2
$$

A turn about the axis with the middle moment is unstable. With $J_1 < J_2 < J_3$ and the spin $w$,
a small error grows as $e^{\lambda t}$:

$$
\lambda = w\sqrt{\frac{(J_3 - J_2)(J_2 - J_1)}{J_1 J_3}}
$$

The torque of gravity at the distance $r$ from the planet, with the unit vector $\mathbf{e}$
toward it in the ship's frame, in the original's convention:

$$
\mathbf{T} = \frac{3\mu}{r^3}\thinspace (J\mathbf{e})\times\mathbf{e}
$$

## Moments of inertia

Per kilogram, about axes through the center. Lengths are whole lengths, $R$ is a radius.

| Body | About its axis or about $x$ | About the others |
|---|---|---|
| solid ball | $\frac{2}{5}R^2$ | the same |
| hollow ball, thin | $\frac{2}{3}R^2$ | the same |
| solid cylinder, length $l$ | $\frac{1}{2}R^2$ | $\frac{1}{12}(3R^2 + l^2)$ |
| tube, thin, length $l$ | $R^2$ | $\frac{1}{12}(6R^2 + l^2)$ |
| box $a\times b\times c$ | $\frac{1}{12}(b^2 + c^2)$ | in the same way |

Shifted by the vector $\mathbf{d}$ from the center of mass, for the mass $m$:

$$
I' = I + m\left(d^2\thinspace \mathbf{1} - \mathbf{d}\mathbf{d}^T\right)
$$

A body with the moments $J_x, J_y, J_z$ can be replaced by six points with a sixth of the mass each,
at $\pm s_x$, $\pm s_y$ and $\pm s_z$ on the axes:

$$
s_x = \sqrt{\frac{3}{2}(J_y + J_z - J_x)}
$$

and in the same way for $s_y$ and $s_z$.

## Two ships that become one

$$
\mathbf{V} = \frac{m_1\mathbf{v}_1 + m_2\mathbf{v}_2}{m_1 + m_2}, \qquad \mathbf{r}_c = \frac{m_1\mathbf{r}_1 + m_2\mathbf{r}_2}{m_1 + m_2}
$$

In the textbook's convention the angular momentum about the common center is

$$
\mathbf{L} = \sum_i \left( I_i\mathbf{w}_i + m_i(\mathbf{r}_i - \mathbf{r}_c)\times(\mathbf{v}_i - \mathbf{V}) \right) = I\thinspace \mathbf{w}
$$

When they separate with the relative speed $v$, the first gets $v\thinspace m_2/(m_1+m_2)$ and the second
$v\thinspace m_1/(m_1+m_2)$, in opposite directions. The points at which they were attached move on with the
velocity that they had in the turning body.

## Autopilots

| Task | Formula |
|---|---|
| angular acceleration by a pair of thrusters $F$ at the arms $\pm l$ | $\alpha = \frac{2 F l}{m J}$ |
| shortest time to turn by $\theta$ from rest to rest | $t = 2\sqrt{\theta/\alpha}$ |
| highest rate from which one can still stop within $\theta$ | $w = \sqrt{2\alpha\theta}$ |
| torque per kilogram that stops the turn in one step | $T = -J w/\Delta t$, limited |
| thrust share for hovering at the gravity $g$ | $\frac{m g}{F _\text{max}}$, divided by the cosine of the tilt |

The original's rules, with their numbers, are in Chapter 8.

## Lambert's problem

Given $\mathbf{r}_1$, $\mathbf{r}_2$, the time $t$ and the angle $\Delta\nu$ between the places,
for less than a whole revolution. With the Stumpff functions

$$
C(z) = \frac{1 - \cos\sqrt z}{z}, \qquad S(z) = \frac{\sqrt z - \sin\sqrt z}{\sqrt{z^3}}
$$

for $z > 0$ (for $z < 0$ with cosh and sinh of $\sqrt{-z}$, and $C(0) = \frac12$, $S(0) = \frac16$),
compute

$$
A = \sin\Delta\nu\thinspace \sqrt{\frac{r_1 r_2}{1 - \cos\Delta\nu}}, \qquad y(z) = r_1 + r_2 + A\thinspace \frac{z S(z) - 1}{\sqrt{C(z)}}
$$

and find the $z$ for which

$$
\sqrt\mu\enspace  t = \left(\frac{y}{C}\right)^{3/2} S + A\sqrt{y}.
$$

The left side is given, the right side grows with $z$ from the smallest $z$ with $y > 0$ to
$z = 4\pi^2$, so halving always finds it. Then

$$
f = 1 - \frac{y}{r_1}, \qquad g = A\sqrt{\frac{y}{\mu}}, \qquad \dot g = 1 - \frac{y}{r_2}
$$

$$
\mathbf{v}_1 = \frac{\mathbf{r}_2 - f\thinspace \mathbf{r}_1}{g}, \qquad \mathbf{v}_2 = \frac{\dot g\thinspace \mathbf{r}_2 - \mathbf{r}_1}{g}
$$

The method fails for $\Delta\nu = 180°$, where every plane through the two places is possible. A
positive $z$ belongs to an ellipse, $z = 0$ to a parabola, a negative $z$ to a hyperbola.
