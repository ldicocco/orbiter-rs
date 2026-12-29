# Tables of the Atmospheres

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
{{#include ../../code/output/appb_atmospheres.txt}}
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
\varrho = \varrho_0\, e^{-z/H}, \qquad H = \frac{p_0}{\varrho_0\, g}, \qquad T = 288.16\ \text{K}.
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
