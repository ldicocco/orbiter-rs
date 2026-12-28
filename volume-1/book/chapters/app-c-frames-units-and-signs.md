# Appendix C · Frames, Units and Signs

When a result has the right size and the wrong sign, look here first.

## Units

The simulation uses SI units without exceptions: meters, seconds, kilograms, newtons, pascals,
kelvins. Angles are in radians. Dates are Modified Julian Dates in days.

| Where | Unit that differs |
|---|---|
| angles in scenario files (`AROT`, `ELEMENTS`, `HEADING`) | degrees |
| angular velocity in scenario files (`VROT`) | degrees per second |
| angles in planet files (`Obliquity`, `LAN`, ...) | radians |
| instruments | km, degrees, and prefixes: `k`, `M`, `G` |
| radio frequencies | MHz, 108.00 to 140.00 |

## The hands

Orbiter's frames are **left-handed**. Bevy's, and those of textbooks, are right-handed.

| | Right-handed | Left-handed |
|---|---|---|
| with $x$ to the right and $y$ up, $z$ points | toward you | away from you |
| $\mathbf{x} \times \mathbf{y}$, by the component formula | $\mathbf{z}$ | $\mathbf{z}$ |
| a positive turn by the textbook's formula, about an axis pointing at you, is | counterclockwise | clockwise |
| a positive turn by Orbiter's formula is | – | counterclockwise |
| speed of a point of a rigid body | $\mathbf{w} \times \mathbf{r}$ | $\mathbf{r} \times \mathbf{w}$ in Orbiter's convention |
| $\mathbf{r} \times \mathbf{v}$ of the Earth's motion points | north | south |

The third row does not mean that the matrices differ. The matrix that turns $x$ toward $y$ is the
same. What changes is how the turn looks when you draw the axes.

The fourth row is a choice of the original. Its formulas for a turn about an axis have all sines with
the opposite sign, so that positive turns follow the **right** hand, as in a textbook (Chapter 2).
For the same reason the factors in the fifth row are exchanged. Its documentation of rigid bodies and
collisions uses this throughout.

| A positive turn about | does this to a ship |
|---|---|
| $x$, to the right | lifts the nose |
| $y$, up | takes the nose to the left |
| $z$, forward | lowers the right wing |

A quaternion of the original becomes one of `glam` when $x$, $y$ and $z$ change their signs, and the
order of the factors in a product stays the same. New turns come from `frames::turn`, never from
`DQuat::from_axis_angle`.

## The frames of the simulation

| Frame | Origin | $x$ | $y$ | $z$ |
|---|---|---|---|---|
| global | barycenter of the solar system | vernal equinox of J2000 | north pole of the ecliptic | completes the left-handed system |
| planet, turning | center of the body | longitude 0 on the equator | north pole | longitude 90° east |
| horizon | the ship's place above the ground | east | up | north |
| ship | center of mass | right | up | forward |
| camera | the eye | right | up | the direction of view |

From the coordinates of a textbook (right-handed, $z$ to the north) to Orbiter's: *swap y and
z*. Swapping two axes changes the hand.

$$
(x, y, z)_\text{Orbiter} = (x, z, y)_\text{textbook}
$$

## Longitude, latitude, altitude

In a planet's turning frame, with the longitude $\lambda$ positive to the east and the latitude
$\phi$ positive to the north,

$$
x = r\cos\phi\cos\lambda, \qquad y = r\sin\phi, \qquad z = r\cos\phi\sin\lambda.
$$

The altitude is $r - R$ with the mean radius $R$ of the configuration file. Orbiter's planets
are spheres. Mountains are added on top of that (Volume 3, Chapter 8).

## To Bevy's frame and back

`orbiter_view::frame` is the only place where this happens (Chapter 20). With the eye at
$\mathbf{c}$:

| Quantity | Simulation (`f64`) | Bevy (`f32`) |
|---|---|---|
| position | $(x, y, z)$ | $(x - c_x,\enspace  y - c_y,\enspace  -(z - c_z))$ |
| direction, velocity | $(x, y, z)$ | $(x, y, -z)$ |
| axis of a rotation, angular velocity | $(x, y, z)$ | $(-x, -y, z)$ |
| quaternion | $(x, y, z, w)$ | $(-x, -y, z, w)$ |
| rotation matrix | $R$ | $M R M$, $M = \mathrm{diag}(1, 1, -1)$ |
| triangle of a mesh | corners 1, 2, 3 | corners 1, 3, 2 |

The last row is easily forgotten. A mirror turns the front of every triangle into its back.

Bevy's camera looks along $-z$, Orbiter's along $+z$. After the mirror both look the same way,
so no further turn is needed.

## Angles of a ship

| Angle | Zero | Positive |
|---|---|---|
| heading | north | clockwise from above (east is 90°) |
| pitch | horizon | nose up |
| bank | wings level | left wing down |
| slip | the ship flies where its nose points | the air comes from the left |
| angle of attack | air comes from ahead | air comes from below |
| flight-path angle $\gamma$ | level | climbing |

## Times

| Time | Is ahead of UTC by | Used for |
|---|---|---|
| UTC | 0 | the clock on the wall; what a pilot reads |
| TAI | 37 s since 2017 | atomic clocks |
| TT | 69.184 s since 2017 | all dates in scenario files and in the simulation |

The other differences between TT and UTC are in `dates::LEAP_SECONDS`. There will be no new ones
(Chapter 3).

## Elements

Orbiter's six numbers, in the order of the scenario files, are

$$
a, \quad e, \quad i, \quad \Omega, \quad \varpi = \Omega + \omega, \quad L = \varpi + M,
$$

followed by the date to which $L$ belongs. The textbooks' $\omega$ and $M$ are differences of
them. The reference plane is the ecliptic, or the equator of the central body if a program asks
for it. Instruments let the pilot choose (`Frm Ecl`, `Frm Equ`).
