# Appendix B · Constants and Bodies

These are the numbers that the simulator uses. They come from Orbiter's sources and
configuration files, and some of them are older than the best values of today. They stay as
they are, because the paths of ships and the scenarios made for Orbiter depend on them.

## Constants

```rust
/// Newton's gravitational constant, in m³ kg⁻¹ s⁻². C++: `Ggrav`.
///
/// The CODATA value of 1986. Newer ones differ in the fourth digit (6.674 30e-11), but
/// only the product with a mass matters, and Orbiter's masses are chosen to fit.
pub const GRAVITATIONAL_CONSTANT: f64 = 6.672_59e-11;

/// The speed of light, in m/s. C++: `C0`.
pub const SPEED_OF_LIGHT: f64 = 299_792_458.0;

/// The time light takes for one astronomical unit, in seconds. C++: `TAUA`.
pub const LIGHT_TIME_AU: f64 = 499.004_783_806;

/// The astronomical unit, in meters. C++: `AU`.
pub const ASTRONOMICAL_UNIT: f64 = SPEED_OF_LIGHT * LIGHT_TIME_AU;

/// The epoch J2000, noon on 1 January 2000, as a Modified Julian Date. C++: `MJD2000`.
pub const MJD_J2000: f64 = 51_544.5;

/// The seconds of a day.
pub const DAY: f64 = 86_400.0;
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
            Mass       Mu          Radius  Gravity Escape  Rotation
            kg         m³/s²       km      m/s²    km/s    hours
Sun         1.9889e30  1.32712e20  696000.0 273.96  617.54          -
Mercury     3.3019e23  2.20321e13   2439.4   3.70    4.25   1407.510
Venus       4.8686e24  3.24859e14   6051.8   8.87   10.36  -5832.444
Earth       5.9737e24  3.98600e14   6371.0   9.82   11.19     23.934
Mars        6.4185e23  4.28283e13   3390.0   3.73    5.03     24.623
Jupiter     1.8986e27  1.26687e17  69911.0  25.92   60.20      3.750
Saturn      5.6846e26  3.79312e16  58232.0  11.19   36.09     10.656
Uranus      8.6832e25  5.79395e15  25362.0   9.01   21.38    -17.240
Neptune     1.0246e26  6.83653e15  24624.0  11.28   23.56     16.110
Moon        7.3477e22  4.90280e12   1738.0   1.62    2.38    655.719
Io          8.9330e22  5.96062e12   1821.0   1.80    2.56     42.459
Europa      4.7970e22  3.20084e12   1565.0   1.31    2.02     85.228
Ganymede    1.4820e23  9.88878e12   2634.0   1.43    2.74    171.709
Callisto    1.0760e23  7.17971e12   2403.0   1.24    2.44    400.536
Titan       1.3500e23  9.00800e12   2575.0   1.36    2.65    382.691
Triton      2.1400e22  1.42793e12   1352.5   0.78    1.45   -141.044

            Around    Semi-major axis     Eccentricity  Period    Influence
                      10⁶ km    AU                      days      10⁶ km
Mercury     Sun        57.9092   0.38710    0.2056       87.969    0.1124
Venus       Sun       108.2095   0.72334    0.0068      224.702    0.6163
Earth       Sun       149.5983   1.00000    0.0167      365.258    0.9246
Mars        Sun       227.9438   1.52371    0.0934      686.992    0.5772
Jupiter     Sun       778.3408   5.20289    0.0484     4332.692   48.2056
Saturn      Sun      1426.6664   9.53668    0.0539    10755.532   54.5452
Uranus      Sun      2870.6582  19.18916    0.0473    30702.451   51.7615
Neptune     Sun      4498.3964  30.06992    0.0086    60226.234   86.6617
Moon        Earth       0.3844   0.00257    0.0549       27.285    0.0662
Io          Jupiter     0.4218   0.00282    0.0040        1.770    0.0078
Europa      Jupiter     0.6711   0.00449    0.0090        3.552    0.0097
Ganymede    Jupiter     1.0704   0.00716    0.0010        7.155    0.0244
Callisto    Jupiter     1.8827   0.01259    0.0070       16.690    0.0377
Titan       Saturn      1.2219   0.00817    0.0290       15.947    0.0434
Triton      Neptune     0.3550   0.00237    0.0004        5.882    0.0120
```

- **Gravity** and **escape speed** are those at the mean radius, without rotation.
- A **negative rotation** goes backward (Venus, Uranus) or belongs to a moon with a backward
  orbit (Triton).
- **Jupiter** turns in 9.92 hours. The 3.75 hours are what Orbiter's file says, with the comment
  "NOT 9.92425 hours", and without an explanation. The newer files for SPICE have the true
  value.
- The **sphere of influence** is $a\thinspace (m/M)^{2/5}$ (Chapter 14).
- The **period** follows from Kepler's third law with both masses. For the Moon it gives 27.29
  days instead of the 27.32 of the calendar. The Sun pulls, too, and on average it weakens the hold
  of the Earth on the Moon a little.

Ganymede and Titan are larger than Mercury. Titan has more air per square meter than the
Earth, and a person with wings could fly there.
