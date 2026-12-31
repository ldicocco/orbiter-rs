# Constants and Bodies

These are the numbers that the simulator uses. They come from Orbiter's sources and
configuration files, and some of them are older than the best values of today. They stay as
they are, because the paths of ships and the scenarios made for Orbiter depend on them.

## Constants

```rust
{{#include ../../../crates/orbiter-core/src/constants.rs:constants}}
```

Two remarks for people who check numbers:

- Only the product $\mu = GM$ can be measured well: for the Earth it is known to about ten
  digits, $G$ alone only to about five. Orbiter stores masses, so it divides $\mu$ by its value
  of $G$ and multiplies later by the same value. The old $G$ does no harm.
- Orbiter's astronomical unit, the speed of light times 499.004783806 seconds, is 149 597 870
  691 meters. In 2012 the unit was *defined* as 149 597 870 700 meters. The difference of 9
  meters matters to nobody.

Other constants, useful for exercises:

| Quantity | Value |
|---|---|
| standard gravity $g_0$ (for specific impulse) | 9.80665 m/s² |
| sidereal day of the Earth | 86 164.1 s |
| tropical year | 365.2422 days |
| obliquity of the ecliptic at J2000 | 23.4393° |
| $J_2$ of the Earth | 1.0826 · 10⁻³ |
| equatorial radius of the Earth | 6378.137 km |
| solar irradiance at 1 AU | 1361 W/m² |
| Stefan–Boltzmann constant | 5.6704 · 10⁻⁸ W m⁻² K⁻⁴ |

## The bodies

![The planets at the same scale. The four inner ones are the dots on the left.](../images/appb-sizes.svg)

The table is the output of `appb_bodies`. Masses, radii and rotations are those of Orbiter's
classic configuration files, and a test compares them with the files. The orbits are mean
values: the real ones change all the time, and the simulator computes them from the theories of
Chapters 11 and 12.

```text
{{#include ../../code/output/appb_bodies.txt}}
```

- **Gravity** and **escape speed** are those at the mean radius, without rotation.
- A **negative rotation** goes backward (Venus, Uranus) or belongs to a moon with a backward
  orbit (Triton).
- **Jupiter** turns in 9.92 hours. The 3.75 hours are what Orbiter's file says, with the comment
  "NOT 9.92425 hours", and without an explanation. The newer files for SPICE have the true
  value.
- The **sphere of influence** is $a\,(m/M)^{2/5}$ (Chapter 14).
- The **period** follows from Kepler's third law with both masses. For the Moon it gives 27.29
  days instead of the 27.32 of the calendar. The Sun pulls, too, and on average it weakens the hold
  of the Earth on the Moon a little.

Ganymede and Titan are larger than Mercury. Titan has more air per square meter than the
Earth, and a person with wings could fly there.
