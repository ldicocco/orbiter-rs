# Appendix B · Tables of the Atmospheres

All tables on these pages are the output of the program `appb_atmospheres`. It uses the code of
Chapter 2, and a test compares it with published values.

## How to read them

- **Altitude** is the real one, above the mean radius. Many printed tables use the geopotential
  altitude, which is a little smaller: 20 kilometers are 19.94.
- **`1.013e5`** means $1.013 \cdot 10^5$.
- **Sound** is the speed of sound, $\sqrt{\gamma R T}$. Divide the speed of a ship by it and you
  have the Mach number.
- 101,325 pascals are 1013.25 hectopascals, the pressure of a weather map.

```text
Earth, US Standard Atmosphere 1976
altitude  temperature  pressure    density     sound
      km            K        Pa      kg/m³       m/s
       0       288.15   1.013e5    1.225e0     340.3
       1       281.65   8.988e4    1.112e0     336.4
       2       275.15   7.950e4    1.007e0     332.5
       3       268.66   7.012e4   9.093e-1     328.6
       4       262.17   6.166e4   8.193e-1     324.6
       5       255.68   5.405e4   7.364e-1     320.5
       6       249.19   4.722e4   6.601e-1     316.5
       8       236.22   3.565e4   5.258e-1     308.1
      10       223.25   2.650e4   4.135e-1     299.5
      11       216.77   2.270e4   3.648e-1     295.2
      12       216.65   1.940e4   3.119e-1     295.1
      15       216.65   1.211e4   1.948e-1     295.1
      20       216.65   5.529e3   8.891e-2     295.1
      25       221.55   2.549e3   4.008e-2     298.4
      30       226.51   1.197e3   1.841e-2     301.7
      35       236.51   5.746e2   8.463e-3     308.3
      40       250.35   2.871e2   3.996e-3     317.2
      45       264.16   1.491e2   1.966e-3     325.8
      50       270.65   7.978e1   1.027e-3     329.8
      60       247.02   2.196e1   3.097e-4     315.1
      70       219.58   5.221e0   8.283e-5     297.1
      80       198.64   1.052e0   1.846e-5     282.5
      86       186.95  3.734e-1   6.958e-6     274.1

Earth, above 100 km, in kg/m³ (J71G); the ISS would sink, in m per day
altitude     night       day     quiet    active      night      day
     100   5.55e-7   5.59e-7   6.36e-7   5.69e-7      falls     falls
     150   1.94e-9   2.20e-9   1.86e-9   2.61e-9      falls     falls
     200  2.31e-10  3.10e-10  1.74e-10  4.30e-10    5347.66   7185.27
     250  5.26e-11  8.47e-11  3.15e-11  1.43e-10    1223.58   1969.85
     300  1.57e-11  3.03e-11  7.54e-12  6.29e-11     366.38    706.67
     350  5.48e-12  1.23e-11  2.26e-12  3.03e-11     128.34    287.17
     400  2.10e-12  5.37e-12  7.60e-13  1.56e-11      49.30    126.20
     450  8.15e-13  2.46e-12  2.46e-13  8.55e-12      19.22     58.14
     500  3.32e-13  1.18e-12  8.68e-14  4.92e-12       7.87     28.04
     550  1.40e-13  5.80e-13  3.55e-14  2.88e-12       3.32     13.79
     600  6.19e-14  2.92e-13  1.75e-14  1.72e-12       1.48      6.96
     650  2.97e-14  1.50e-13  1.01e-14  1.05e-12       0.71      3.60
     700  1.57e-14  8.01e-14  6.64e-15  6.48e-13       0.38      1.92
     750  9.09e-15  4.43e-14  4.79e-15  4.07e-13       0.22      1.07
     800  5.78e-15  2.57e-14  3.68e-15  2.60e-13       0.14      0.62
     850  3.98e-15  1.57e-14  2.91e-15  1.68e-13       0.10      0.38
     900  2.93e-15  1.02e-14  2.33e-15  1.10e-13       0.07      0.25
     950  2.27e-15  7.04e-15  1.87e-15  7.27e-14       0.06      0.17
    1000  1.82e-15  5.13e-15  1.51e-15  4.91e-14       0.04      0.13

Mars, as in Orbiter
altitude  temperature  pressure    density     sound
      km            K        Pa      kg/m³       m/s
      -8       174.95   1.436e3   5.247e-2     206.8
       0       195.00   6.100e2   2.000e-2     218.3
       2       200.00   4.996e2   1.597e-2     221.1
       5       198.01   3.717e2   1.200e-2     220.0
      10       188.06   2.234e2   7.596e-3     214.4
      15       180.00   1.309e2   4.651e-3     209.8
      20       180.00   7.613e1   2.704e-3     209.8
      30       165.39   2.470e1   9.546e-4     201.1
      40       165.00   7.655e0   2.966e-4     200.8
      50       165.00   2.389e0   9.257e-5     200.8
      70       165.00  2.374e-1   9.200e-6     200.8
     100       165.00  7.817e-3   3.029e-7     200.8

Venus, module VenusAtm2006
altitude  temperature  pressure    density     sound
      km            K        Pa      kg/m³       m/s
       0       750.00   9.200e6    6.500e1     426.8
      10       660.15   4.728e6    3.795e1     400.4
      20       570.59   2.210e6    2.052e1     372.3
      30       481.33   9.098e5    1.002e1     341.9
      40       398.89   3.159e5    4.197e0     311.3
      50       316.81   8.623e4    1.442e0     277.4
      60       235.01   1.601e4   3.611e-1     238.9
      70       230.00   2.174e3   5.009e-2     236.4
      80       207.61   2.697e2   6.885e-3     224.6
      90       183.30   2.601e1   7.519e-4     211.0
     120       180.00  1.358e-2   3.998e-7     209.1
     150       180.00  7.608e-6  2.240e-10     209.1

Simple atmospheres of the planet files, at the mean radius
          pressure   density  gravity  scale height    limit   sound
                Pa     kg/m³     m/s²            km       km     m/s
Venus      9.200e6   6.500e1     8.87        15.957      600     265
Mars       6.100e2  2.000e-2     3.73         8.184      280     265
Jupiter    2.014e6   1.329e0    25.92        58.452     3200     274
Saturn     7.540e5  7.293e-1    11.19        92.426     2900     259
Uranus     4.540e5  5.293e-1     9.01        95.224     2600     274
Neptune    4.140e5  5.093e-1    11.28        72.096     1800     236
Io        1.000e-4  1.000e-4     1.80         0.001       20      14
Titan      1.460e5   6.131e0     1.36        17.529      600     339
Triton     1.450e0  1.000e-4     0.78        18.575       20     346
Earth      1.013e5   1.293e0     9.82         7.980      200     340
```

## The Earth up to 86 kilometers

The US Standard Atmosphere of 1976 is a convention, not a measurement. It describes a mean day in
the middle latitudes. Its seven layers are:

| Geopotential altitude | Temperature at the foot | Change per km | Pressure at the foot |
|---|---|---|---|
| 0 km | 288.15 K | −6.5 K | 101,325 Pa |
| 11 km | 216.65 K | 0 | 22,632 Pa |
| 20 km | 216.65 K | +1.0 K | 5,474.9 Pa |
| 32 km | 228.65 K | +2.8 K | 868.02 Pa |
| 47 km | 270.65 K | 0 | 110.91 Pa |
| 51 km | 270.65 K | −2.8 K | 66.939 Pa |
| 71 km | 214.65 K | −2.0 K | 3.9564 Pa |

The test `standard_atmosphere` computes the last column from the first three and agrees with the
published numbers to five digits. Above 80 kilometers the standard changes the molecular weight of
the air slightly. Our code does not, so the last row is 0.08 kelvins warmer than the printed one.

The original does not use this standard. Its models are:

| Model | Reaches | Used by |
|---|---|---|
| `EarthAtmJ71G` | 2500 km | the classic `Earth.cfg` |
| `EarthAtm2006` | 200 km | choice |
| `EarthAtmNRLMSISE00` | 2500 km | choice, not ported |

Up to 20 kilometers `EarthAtm2006` agrees with the table. Between 50 and 80 kilometers, where ships
brake, its air is up to 20 percent denser. Chapter 2 explains what is special about `EarthAtmJ71G`.

## The Earth above 100 kilometers

The densities were computed with the original's file `EarthAtmJ71G.cpp`, compiled without changes,
for 1 January 2000 and the magnetic index 3. The columns are:

- **night** and **day**: the smallest and the largest value of a day, for the solar flux of 140 that
  Orbiter always uses
- **quiet**: the night with the flux 70, near the minimum of the Sun's cycle
- **active**: the day with the flux 250, near a strong maximum

The last two columns say how many meters per day a circular orbit sinks, for a station with 420
tonnes, an area of 1000 square meters and a drag coefficient of 2.2. In rough numbers that is the
ISS. "Falls" means more than 10 kilometers per day.

For another satellite, multiply by the ratio of $c_D A/m$; the station has 0.0052 square meters per
kilogram. A compact satellite of 500 kilograms with one square meter has nearly the same value.

## Mars

Orbiter's Mars is `MarsAtm2006`: a cold atmosphere of carbon dioxide with a pressure of 6
hectopascals on the mean radius, as much as the Earth has at 35 kilometers. Hellas, the deepest
basin, is 8 kilometers lower, and there the pressure is more than twice as high.

A detail for people who check numbers: 610 pascals and 195 kelvins give a density of 0.0166 with the
gas constant of the file. The file says 0.02, which is 21 percent more. The original uses the file's
number, so ships brake a little better on its Mars.

A row of the table is easy to remember: **10 kilometers above Mars the air is as thin as 36
kilometers above the Earth.** That is why parachutes alone do not land anything heavy there.

## Venus

The table is for the module `VenusAtm2006`. The original comes with a file
`Config/Venus/Atmosphere.cfg` that chooses it. Without this file it uses the simple atmosphere of
the next section: the same pressure on the ground, but 288 kelvins instead of 750, and one scale
height of 16 kilometers for all altitudes.

At 50 kilometers Venus is almost pleasant: 317 kelvins, 0.85 atmospheres. Air for people would be a
lifting gas there.

## Simple atmospheres

For a body without a module the original needs only `AtmPressure0` and `AtmDensity0`:

$$
\varrho = \varrho_0\thinspace  e^{-z/H}, \qquad H = \frac{p_0}{\varrho_0\thinspace  g}, \qquad T = 288.16\ \text{K}.
$$

The **limit** is `AtmAltLimit`: above it there is vacuum. Remarks to single rows:

- **Venus**, **Mars** and the **Earth** have better models; the simple one is used only if the
  module is missing.
- **Io**: pressure and density of the file give a scale height of half a meter. It is an atmosphere
  in name only, and the entries for the gas constant (1.92) and $\gamma$ (0.3333) look like slips.
- **Triton** has 1.45 pascals. A lander will not notice it, a satellite in a very low orbit will.
- **Jupiter** and the other giants have no ground. Their altitude zero is the mean radius of the
  file, at a pressure between 4 and 20 atmospheres.
- **Titan** has a density of 6.1 kilograms per cubic meter, five times that of the Earth. With a
  gravity of 1.35 meters per second squared, it is the easiest place for wings in the solar system.
- The speed of sound of this section follows from 288 kelvins everywhere. On Titan it is really
  about 195 meters per second, because it is cold there.
