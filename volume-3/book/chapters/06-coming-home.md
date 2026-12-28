# Chapter 6 · Coming Home

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 2 to 5, and Volume 2, Chapter 12. *Orbiter:* `Src/Orbiter/Vessel.cpp`,
> `MfdMap.cpp`, `MfdSurface.cpp`. *Programs:* `ch06_entry`.

Each kilogram of a ship in a low orbit carries 30 megajoules, about as much as a kilogram of
coal. To land, the ship has to give all of it away. Engines could do it, with as much fuel as
the launch took. The air does it for nothing, if you let it take the energy slowly.

If you come in too steeply, you are crushed. If you come in too shallowly from the Moon, you
fly through the air and out again. In between is a corridor that is less than two degrees wide.

**In this chapter you will learn:**

- how large the deceleration becomes, and why it does not depend on the shape of the ship
- why a blunt nose stays cooler than a sharp one
- what lift changes: less load, more time, more heat in total
- how banking steers a ship that must keep its angle of attack
- how to plan the burn that ends an orbit

## The corridor

![Three returns from the Moon with 11 kilometers per second, for a capsule without lift. The numbers are the angle at 120 kilometers and the largest deceleration.](../images/ch06-corridor.svg)

Below 5.5 degrees this capsule leaves the air again, and it comes back hours or days later. At
7.5 degrees it is pressed down with 25 $g$. Apollo aimed for 6.5 degrees and used some lift to
widen the corridor.

From a low orbit it is easier. A burn of 100 meters per second against the motion, 400 kilometers
high, lowers the opposite side of the orbit to 50 kilometers, and the ship enters the air at 1.3
degrees with 7.9 kilometers per second.

## How hard

For a body without lift on a straight path through exponential air, H. Julian Allen and Alfred
Eggers found in the 1950s

$$
a_\text{max} = \frac{v_E^2 \sin\gamma_E}{2 e H},
$$

with the entry speed $v_E$ and angle $\gamma_E$. Mass and shape do not appear: a heavy ship
only brakes deeper in the air. The speed at this moment is always $v_E/\sqrt{e}$, 61 percent of
the first one.

![Deceleration of a capsule from a low orbit for three angles, and the values of the formula at the bottom. At 2 degrees the path is not straight, and the formula fails.](../images/ch06-deceleration.svg)

## How hot

The heat that reaches the nose per second and square meter follows about

$$
\dot q = k \sqrt{\frac{\varrho}{r_n}}\enspace  v^3, \qquad k = 1.74 \cdot 10^{-4}
$$

in SI units for the Earth (Sutton and Graves, 1971). A large nose radius $r_n$ makes less heat:
this is why capsules are blunt.

![Heating of a falling capsule and of a glider that stays high. The glider's nose stays cooler, but it is hot for twenty minutes.](../images/ch06-heating.svg)

A glider stays where the air just carries it. From the balance of lift, weight and curvature,

$$
\frac{1}{2}\varrho v^2 c_L S = m\left(g - \frac{v^2}{r}\right),
$$

each speed has its altitude, and the range grows with $L/D$.

## Steering by leaning

![A ship that must keep its nose high cannot use the angle of attack to choose its lift. It leans to the side.](../images/ch06-bank.svg)

Only $L\cos\varphi$ carries the ship. The rest pulls it to the side, so it changes sides from
time to time. The Shuttle flew four such S-turns.

## In Orbiter

Orbiter computes the forces but no temperature: a ship that comes in too fast glows (Chapter
16), and nothing breaks, unless the ship itself checks. The Delta-glider does, if the damage
model is switched on: more than 300 kilopascals of dynamic pressure, or too much load on its
wing, damages it. The Map MFD shows the ground track, but no instrument of the original
predicts where an entry ends (User Manual, Chapter 25).

## At work

`ch06_entry` flies the paths of the figures and prints load, heat and range for a list of
angles and bank angles. Appendix A has a table after Allen and Eggers.

## Open questions

- Should the port have an MFD that predicts the entry? It needs the ship's own coefficients at
  future speeds, and the integrator of Volume 1, Chapter 9.
- Heating as an option: a limit per ship, off by default.
