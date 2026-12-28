# Appendix D · A Refresher in Mathematics and Physics

Everything that the four volumes take for granted, in a few pages. If you nod at every
paragraph, you are ready.

## Vectors

A vector has a length and a direction. In a frame it is three numbers,
$\mathbf{a} = (a_x, a_y, a_z)$. Vectors are added number by number, and that is what happens
when you walk along one and then along the other. The length is

$$
\lvert\mathbf{a}\rvert = \sqrt{a_x^2 + a_y^2 + a_z^2}.
$$

A **unit vector** has the length 1. $\mathbf{a}/\lvert\mathbf{a}\rvert$ is the direction of
$\mathbf{a}$ without its length.

![The dot product measures how far one vector reaches along the other. The cross product measures the area between them.](../images/appd-products.svg)

The **dot product** is a number:

$$
\mathbf{a}\cdot\mathbf{b} = a_x b_x + a_y b_y + a_z b_z = \lvert\mathbf{a}\rvert\thinspace \lvert\mathbf{b}\rvert\cos\varphi.
$$

It is zero if the vectors are perpendicular, and $\mathbf{a}\cdot\mathbf{u}$ is the part of
$\mathbf{a}$ along a unit vector $\mathbf{u}$.

The **cross product** is a vector, perpendicular to both, as long as the area between them:

$$
\mathbf{a}\times\mathbf{b} = (a_y b_z - a_z b_y,\enspace  a_z b_x - a_x b_z,\enspace  a_x b_y - a_y b_x).
$$

It is zero if the vectors are parallel, and $\mathbf{b}\times\mathbf{a} = -\mathbf{a}\times\mathbf{b}$.
On which side it points depends on the hand of the frame (Appendix C).

In code: `a.dot(b)`, `a.cross(b)`, `a.length()`, `a.normalize()`.

## Angles

A radian is the angle whose arc is as long as the radius. A full turn is $2\pi$, and
$1° = \pi/180$. For small angles, $\sin x \approx x \approx \tan x$ and
$\cos x \approx 1 - x^2/2$.

`atan2(y, x)` is the angle of the point $(x, y)$ in the right quadrant. Use it instead of the
arc tangent of $y/x$, which cannot tell left from right.

One **arcsecond** is 1/3600 of a degree. At the distance of the Moon it is 1.9 kilometers.

## Derivatives

The derivative of a quantity is the speed of its change. A dot means the derivative with
respect to time: $\dot{\mathbf{r}} = \mathbf{v}$, $\ddot{\mathbf{r}} = \dot{\mathbf{v}} = \mathbf{a}$. In a program a derivative is a difference divided by a short time.

Three rules are enough for this book:

$$
(x^n)' = n x^{n-1}, \qquad (\sin x)' = \cos x, \qquad (f(g(x)))' = f'(g(x))\thinspace  g'(x).
$$

An **integral** is a sum of many small parts. The distance is the integral of the speed.

A **partial derivative** $\partial f/\partial x$ is the derivative when only $x$ changes. The
**gradient** $\nabla f$ collects the three partial derivatives and points to where $f$ grows
fastest. A force that comes from a potential is minus its gradient: things roll downhill.

## Differential equations

An equation such as

$$
\ddot{\mathbf{r}} = -\frac{\mu}{r^3}\thinspace \mathbf{r}
$$

does not say where the ship is. It says how its motion changes, depending on where it is.
Together with a start it determines everything that follows. Some of these equations have
solutions in formulas. For the others there are steps (Chapter 8).

## Matrices and rotations

A matrix with three rows and columns turns a vector into another:

$$
(R\mathbf{x})_i = \sum_j R_{ij} x_j.
$$

Its *columns* are the images of the three axes. $AB$ does $B$ first. A rotation matrix keeps
lengths and angles, and its inverse is its transpose, $R^{-1} = R^T$.

A turn by the angle $\varphi$ in the plane is

$$
x' = x\cos\varphi - y\sin\varphi, \qquad y' = x\sin\varphi + y\cos\varphi.
$$

## Quaternions

A quaternion is a rotation in four numbers. For a turn by $\varphi$ about the unit vector
$\mathbf{u}$,

$$
q = \left(\mathbf{u}\sin\frac{\varphi}{2},\enspace  \cos\frac{\varphi}{2}\right).
$$

$q$ and $-q$ are the same rotation. Quaternions are multiplied like matrices, the right one
first. They need fewer numbers, they are easy to repair when rounding has made them a little
too long (divide by the length), and one can glide evenly from one to another (`slerp`).

## Newton's laws

1. A body on which no force acts keeps its velocity. In space, you see it.
2. $\mathbf{F} = m\mathbf{a}$: a force changes the velocity, slowly if the mass is large.
3. A force always comes with an equal one in the opposite direction, on another body. A rocket
   pushes its exhaust, not the air.

Gravity between two masses is $F = G m_1 m_2 / r^2$. The mass of the falling body cancels,
which is why everything falls equally.

## Energy, momentum, angular momentum

| Quantity | Formula | Does not change if |
|---|---|---|
| momentum | $m\mathbf{v}$ | no force acts from outside |
| angular momentum | $m\thinspace \mathbf{r}\times\mathbf{v}$ | no torque acts, for example if all forces point to the center |
| kinetic energy | $\frac12 m v^2$ | |
| potential energy in the field of a planet | $-\mu m / r$ | |
| the sum of both | | only gravity acts |

The potential energy is negative because zero is defined at infinite distance. It is what is
missing for an escape.

The book usually divides by the mass of the ship: energy per kilogram is in m²/s², the square
of a speed.

## Numbers in a computer

| | `f32` | `f64` |
|---|---|---|
| significant bits | 24 | 53 |
| decimal digits | about 7 | about 16 |
| next number after 1 | $1 + 1.2 \cdot 10^{-7}$ | $1 + 2.2 \cdot 10^{-16}$ |
| next number after 1 AU in meters | + 16 384 m | + 0.03 mm |

Two rules of thumb. *Rounding* is relative: large numbers have large errors. *Cancellation*:
the difference of two nearly equal numbers keeps their absolute errors and loses their size.
If $a$ and $b$ are 150 million kilometers and known to 0.03 millimeters, $a - b$ is known to
0.03 millimeters, even if it is only a meter long. In `f32` nothing would be left of it.
