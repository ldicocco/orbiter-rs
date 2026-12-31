# Real Atmospheres

If you climb a mountain, it gets cold. If you climb on, it gets warm again: at 50 kilometers it is
hardly below freezing. Then it gets colder than anywhere on the ground. A hundred kilometers higher
the air has many hundred degrees and would freeze you anyway, because there is hardly any of it.

The simple law of Chapter 1 misses all of this. For a landing that does not matter much. For a
station that shall stay up for a year it is everything.

**In this chapter you will learn:**

- how to integrate the law of the column when the temperature changes with the altitude
- what "geopotential altitude" is and why tables use it
- why the air above 200 kilometers depends on the Sun, the hour and the season
- how long a satellite stays up
- how to port a model that has mistakes

## Layers

![Three atmospheres made of layers. In each layer the temperature is constant or changes evenly.](../images/ch02-temperature.svg)

Sunlight passes through the air and warms the ground, and the ground warms the air. So the lowest
layer, in which we live, is warmest at its foot. The second maximum at 50 kilometers comes from
ozone, which catches ultraviolet light. Above 100 kilometers, the light of the Sun splits the
molecules themselves, and the temperature climbs to about a thousand kelvins. (The model of 2006 in
the figure knows nothing of this and stops at 226.)

A standard atmosphere describes this with a few straight lines. In a layer that begins at the
altitude $h_b$ with the temperature $T_b$, the temperature is $T = T_b + \beta (h - h_b)$. The
gradient $\beta$ is negative in the lowest layer: 6.5 kelvins less for each kilometer. Put this into
the law of the column from Chapter 1, together with the ideal gas law, and divide by $p$:

$$
\frac{dp}{p} = -\frac{g}{R}\,\frac{dh}{T} = -\frac{g}{R\beta}\,\frac{dT}{T}.
$$

In the second step we have used $dT = \beta\,dh$. On both sides stands the derivative of a
logarithm, and so the pressure is a power of the temperature:

$$
p = p_b \left(\frac{T}{T_b}\right)^{-g/(R\beta)}, \qquad \beta \neq 0.
$$

If the temperature does not change, we are back at the exponential law. For the Earth, $g/R$ is
34.16 kelvins per kilometer. With this number the exponent in the lowest layer is 5.26, and you
could compute the pressure on a mountain with a pocket calculator.

## Altitude measured in energy

There is a small trap. Gravity gets weaker with the altitude, and we have treated it as a constant.
The people who make the tables have a nice trick for this. They do not measure the climb in meters
but in the energy that it costs. The energy per kilogram from the ground up to the altitude $z$ is,
with the radius $R_p$ of the planet,

$$
\int_0^z g_0 \left(\frac{R_p}{R_p + z'}\right)^2 dz' = g_0\,\frac{R_p\,z}{R_p + z}.
$$

If we call the fraction $h$, the energy is $g_0\,h$, as if gravity had stayed the same. $h$ is the **geopotential
altitude**. With it, all formulas above are exact with a constant $g$. An airliner at 11 kilometers
is at 10.98 geopotential kilometers, which nobody notices. At 86 kilometers the difference is
already more than one kilometer.

The US Standard Atmosphere of 1976 has seven layers. This is all of it, up to 86 kilometers:

```rust
{{#include ../../../crates/orbiter-core/src/atmosphere.rs:standard}}
```

And this evaluates it, and every other atmosphere made of layers:

```rust
{{#include ../../../crates/orbiter-core/src/atmosphere.rs:layered}}
```

The method `at` climbs through the layers from the ground, until it is at the right altitude. The
original stores the pressure at the foot of every layer in its tables, rounded to a few digits. We
compute it, because the feet follow from the layers below them. A table that can contradict itself
sooner or later does.

## Where the Sun decides

Up to 100 kilometers the winds mix the air, and it has the same composition everywhere. Above, a
molecule can fly for meters, then for kilometers, before it hits another one. Nobody mixes any more,
and each gas follows its own scale height. The heavy ones stay below. At 400 kilometers there is
mostly atomic oxygen, and at 1000 kilometers there is mostly helium and hydrogen.

What heats this thin air is the ultraviolet light of the Sun, and that changes a lot. The Sun has a
cycle of eleven years. When it is active, the upper atmosphere becomes hotter, its scale height
grows, and the air swells like dough. The same happens every day: in the early afternoon, the air
above you bulges outward, and at night it sinks back.

![Density of the air above the Earth. The narrow band is what Orbiter's default model gives between night and day, the wide one what the same model gives between a quiet and an active Sun.](../images/ch02-density.svg)

Nobody can compute this from first principles in a millisecond. The models are fits: large formulas
whose coefficients were adjusted until they agreed with the drag of real satellites. The model of
Luigi Jacchia from 1971 is one of them. Eberhard Gill later replaced its slow integrals by
polynomials. That is the `J71G` in the name of Orbiter's model, and this is what it wants to know:

```rust
{{#include ../../../crates/orbiter-core/src/jacchia.rs:model}}
```

The **solar flux** F10.7 is the radio noise of the Sun at a wavelength of 10.7 centimeters. Radio
waves come through every cloud, so it has been measured each day since 1947, and it goes up and down
together with the ultraviolet light, which never reaches the ground. The magnetic index says how
much the solar wind shakes the magnetic field of the Earth.

From these numbers follows a temperature, the one that the air approaches far out:

```rust
{{#include ../../../crates/orbiter-core/src/jacchia.rs:limit}}
```

Read it as a small story. The coldest hour of the night depends on the flux. The day adds up to
three tenths, but the warmest place is not below the Sun: the air needs until two in the afternoon
to get warm. And a disturbed magnetic field adds some kelvins on top. All densities follow from this
temperature and the altitude, by polynomials that you can find in the file `fits.rs`. They are as
beautiful as a phone book.

Here is the same noon in five models, with the temperature in kelvins and the density:

```text
{{#include ../../code/output/ch02_atmosphere.txt:2:12}}
```

Up to 50 kilometers, all models agree within ten percent, except for the exponential law. Now look
at 200 kilometers. `EarthAtm2006` has two thousand times less air than J71G there, because its last
layer goes on with an even temperature. It is a good model for airplanes and for the landing of a
Shuttle. For a satellite it is a vacuum.

## How long does a station stay up?

A satellite in a circular orbit has the energy $-\mu/2a$ per kilogram, with the radius $a$ and the
gravitational parameter $\mu$ (Volume 1, Chapter 5). The drag takes a power away, force times speed:
$\frac{1}{2}\varrho v^3 c_D A/m$ per kilogram. The orbit loses energy, so it shrinks:

$$
\frac{\mu}{2a^2}\,\frac{da}{dt} = -\frac{1}{2}\varrho v^3\,\frac{c_D A}{m}.
$$

In a circular orbit $v^2 = \mu/a$, and what remains is short:

$$
\frac{da}{dt} = -\varrho\, \frac{c_D A}{m} \sqrt{\mu a}.
$$

The satellite does not become slower, by the way. It sinks, and lower orbits are *faster*. The drag
of the air speeds it up.

In space the air does not flow around a body. Its molecules hit it one by one, and for this a drag
coefficient of 2.2 is a good value. The ISS has about 420 tonnes and a mean cross section of 1000
square meters. To find out how long it stays up, cut the way down into thin layers and add up the
times:

```rust
{{#include ../../code/examples/ch02_atmosphere.rs:station}}
```

```text
{{#include ../../code/output/ch02_atmosphere.txt:29:33}}
```

![A station like the ISS without its engines. In the day air of an active Sun it falls after eight months, and in the night air of a quiet one it stays up for years. The table above uses the mean of a day.](../images/ch02-decay.svg)

From 420 kilometers, a station without engines falls after eleven months or after six years. It
depends on the Sun, and nobody can predict the Sun for years. This is not a weakness of our model.
The last American crew left the space station Skylab in February 1974 in an orbit that should have
lasted into the 1980s. The Sun became more active than expected, and Skylab fell in July 1979. The
Space Shuttle that was to push it up again did not fly before 1981.

Look at the last column as well. Below 200 kilometers it is a matter of days, whatever the Sun does.
There the air thins so fast that the last hundred kilometers take almost no time.

## A model with mistakes

To port J71G, we have compiled the C++ file `EarthAtmJ71G.cpp` alone and called it with many places
and dates. The numbers of our port agreed, and they were odd. The file has five peculiarities:

- It gets the longitude and the latitude, and the next line sets both to zero. So all of the Earth
  has the same air at the same moment, namely that above the Gulf of Guinea.
- The densities should have a wave with two maxima in the year. The formula for it gets a
  temperature where it needs a date, and so the wave stands still.
- The density of helium changes with the season. The change is computed with a "minus one" inside of
  the exponent instead of behind it, and at least a tenth is always added.
- Below 90 kilometers there are layers. The file looks for the layer with a rounded, wrong altitude,
  and near 12 kilometers it extrapolates the lowest one too far. In flight the temperature jumps by
  six kelvins:

  ```text
  {{#include ../../code/output/ch02_atmosphere.txt:15:18}}
  ```

- The simulator never tells the model the solar flux. It is always 140, a moderately active Sun.

What should a port do with this? If it repairs everything silently, a ship in a scenario sinks
differently from the original, and nobody can tell a repair from a new mistake. If it keeps
everything silently, we have written a wrong model on purpose.

We do both, and we do it visibly. The struct has a field `repaired`. With `false` it computes what
the original computes, and the golden vectors can check each number. With `true` the first four
mistakes are gone. This is the difference at 400 kilometers:

```text
{{#include ../../code/output/ch02_atmosphere.txt:20:27}}
```

The third line of numbers is the repaired model for a place with a longitude of 90 degrees, at the
same moments. It is six hours ahead of the others, as it should be. In the original, this place
would have the first line, too. In the lower half you see the two waves of the year, with more air
in April and in October. Why the year has these two waves is still not completely clear.

## In Orbiter

The original has five models for three planets. Each is a library that can be exchanged:

| Module | Planet | Up to |
|---|---|---|
| `EarthAtmJ71G` | Earth | 2500 km |
| `EarthAtm2006` | Earth | 200 km |
| `EarthAtmNRLMSISE00` | Earth | 2500 km |
| `MarsAtm2006` | Mars | 100 km, but 280 km in its planet file |
| `VenusAtm2006` | Venus | 200 km, but 600 km in its planet file |

The planet file names one of them with `Module_Atm`. The launchpad has a dialog with the others, and
if you choose one there, it writes the file `Config/Earth/Atmosphere.cfg`, which goes first. The
planet file, however, has the last word about the gas constant, $\gamma$ and the limit.

There is a second reason why a station in Orbiter behaves differently from ours in the table above:
the ISS does not sink at all. The original computes drag only for ships that have wings, or a line
`CW` with drag coefficients in their file. The files of the ISS and of Mir have none. The station
flies through the air at 350 kilometers as if it were not there. This may be a mercy, because nobody
in the simulator brings it propellant.

## In Rust

The files of a planet turn into a struct with six optional entries, and that builds the atmosphere:

```rust
{{#include ../../../crates/orbiter-core/src/atmosphere.rs:source}}
```

The method `build` reads like the rules from the last section. If the name of a module is known,
take this model. If not, two numbers are enough for the simple one. If there are no numbers either,
the answer is `None`, and the planet has no air. The question marks inside of the closure do this
work.

The table `NAMES` has one name that the original does not know. If you write

```text
MODULE_ATM = EarthAtmJ71G-repaired
```

into the file `Config/Earth/Atmosphere.cfg` of your data folder, the whole simulator flies with the
repaired model.

## At work

The formula for the sinking orbit is a small derivation with a circular orbit, and the simulator
integrates forces along a path. Both should agree. We need a satellite with drag, and there is one:
Carina, a small European capsule that never got beyond a design. Its file has the line
`CW = 10 10 5`. We put it into a circular orbit above the equator, 250 kilometers high, once in a
solar system without air and once in the real one:

```rust
{{#include ../../code/examples/ch02_atmosphere.rs:day}}
```

For the formula we need its drag area. Carina keeps its attitude, and in the course of a turn the
flow comes from all sides, so we take the mean over a turn. We also have to think of the wind. The
air turns with the Earth, in the same direction as the satellite, and that takes six percent off its
speed through the air and twelve percent off the drag:

```rust
{{#include ../../code/examples/ch02_atmosphere.rs:expected}}
```

```text
{{#include ../../code/output/ch02_atmosphere.txt:35:38}}
```

The two differ by less than one percent. In the simulator, Carina sinks a little faster at the end
of the day than at its beginning, because it is already in denser air. The formula in this form does
not know this.

## How we know

- The standard atmosphere is compared with the published pressures at the feet of its six upper
  layers. They agree to five digits.
- `EarthAtm2006`, `MarsAtm2006` and `VenusAtm2006` are compared with the original's own code at many
  altitudes. The tolerance is 0.3 percent, because the original's tables are rounded and ours are
  computed.
- J71G is compared with the original's code for two days and two moods of the Sun:

```rust
{{#include ../../../crates/orbiter-core/src/jacchia.rs:test}}
```

The comment about the six digits is worth a thought. The polynomials have terms of the size of a
million, whose sum is a number near ten. Six of the sixteen digits of an `f64` are lost on the way.
The result is still good to nine digits, but two compilers do not lose exactly the same ones.

## What it leaves out

- `EarthAtmNRLMSISE00` is not ported. It is a newer model than Jacchia's and knows the single gases,
  but it has more than two thousand lines and is ten times slower, according to the original's
  technical reference. If you choose it, the planet keeps the model of its own file.
- The solar flux is a constant, as in the original. The field exists. What is missing is a scenario
  that can set it, and a table with the past.
- There is no wind. The original has a function `WindVelocity` with a pattern that is the same on
  all planets, and it is switched off.
- Weather is not in any of the models. The pressure on the ground changes by three percent from one
  week to the next, and no standard atmosphere knows this.

## Summary

- Standard atmospheres are made of layers with even gradients. In each layer the pressure is a power
  of the temperature, or an exponential.
- The geopotential altitude measures a climb by its energy, so that the formulas can use a constant
  gravity.
- Above 100 kilometers the air depends on the Sun. At the altitude of the ISS its density changes by
  a factor of twenty between a quiet night and an active day.
- A circular orbit sinks with $\varrho\,(c_D A/m)\sqrt{\mu a}$. Below 200 kilometers, a satellite
  has only days.
- The original's model of the Earth has mistakes. The port reproduces them, and offers a repaired
  model next to it.

## Exercises

1. Compute the pressure at 5 kilometers with a pocket calculator, from the lowest layer of the
   standard atmosphere. Which part of the air is below you on Mont Blanc? *Hint:* at 5 kilometers it
   is 255.65 K, and the exponent is 5.26.
2. At which altitudes has the density fallen to a half, a tenth and a hundredth of that on the
   ground? *Hint:* the density always falls, so you can search with bisection.
3. How much propellant does the ISS need in a year to stay at 400 kilometers, when the Sun is quiet,
   normal and active? Its engines have an exhaust speed of 3000 m/s. *Hint:* first compute how far
   it would sink in a year without falling. To lift an orbit by $\Delta a$ costs
   $\frac{v}{2a}\,\Delta a$.
4. Compare the repaired model with the original one, in the mean over a year. At which altitudes do
   the mistakes matter? *Hint:* the Sun wanders between the latitudes $-23.4$ and $23.4$ degrees.
5. A probe arrives at Mars and brakes in its upper air, in many passages, without a heat shield. It
   has 0.05 square meters of drag area per kilogram and a speed of 4.8 km/s, and its solar panels
   can stand 0.5 pascals of dynamic pressure. How deep may it dive? *Hint:* `MARS_2006.at`.
