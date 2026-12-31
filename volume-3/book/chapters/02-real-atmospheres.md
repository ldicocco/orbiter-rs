# Chapter 2 · Real Atmospheres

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
\frac{dp}{p} = -\frac{g}{R}\thinspace \frac{dh}{T} = -\frac{g}{R\beta}\thinspace \frac{dT}{T}.
$$

In the second step we have used $dT = \beta\thinspace dh$. On both sides stands the derivative of a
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
\int_0^z g_0 \left(\frac{R_p}{R_p + z'}\right)^2 dz' = g_0\thinspace \frac{R_p\thinspace z}{R_p + z}.
$$

If we call the fraction $h$, the energy is $g_0\thinspace h$, as if gravity had stayed the same. $h$ is the **geopotential
altitude**. With it, all formulas above are exact with a constant $g$. An airliner at 11 kilometers
is at 10.98 geopotential kilometers, which nobody notices. At 86 kilometers the difference is
already more than one kilometer.

The US Standard Atmosphere of 1976 has seven layers. This is all of it, up to 86 kilometers:

```rust
/// The US Standard Atmosphere of 1976, up to 86 kilometers.
pub const US_STANDARD_1976: Layered = Layered {
    radius: 6.356_766e6,
    gravity_over_gas_constant: 9.806_65 / 287.052_87,
    gas_constant: 287.052_87,
    gamma: 1.4,
    pressure: 101_325.0,
    density: 1.225,
    layers: &[
        layer(0.0, 288.15, -6.5),
        layer(11.0, 216.65, 0.0),
        layer(20.0, 216.65, 1.0),
        layer(32.0, 228.65, 2.8),
        layer(47.0, 270.65, 0.0),
        layer(51.0, 270.65, -2.8),
        layer(71.0, 214.65, -2.0),
    ],
};
```

And this evaluates it, and every other atmosphere made of layers:

```rust
impl Layered {
    /// The altitude in a world in which gravity does not get weaker, in meters.
    pub fn geopotential(&self, altitude: f64) -> f64 {
        self.radius * altitude / (self.radius + altitude)
    }

    /// The air at an altitude in meters.
    pub fn at(&self, altitude: f64) -> Air {
        let height = self.geopotential(altitude);
        let ground = self.layers[0];
        let mut pressure = self.pressure;
        let mut temperature = ground.temperature;
        let feet = self.layers.iter().skip(1).map(|layer| layer.base);
        let heads = feet.chain([f64::INFINITY]);
        let below = |layer: &Layer| layer.base <= height.max(ground.base);
        for (layer, head) in self.layers.iter().zip(heads).take_while(|(l, _)| below(l))
        {
            let climb = height.min(head) - layer.base;
            temperature = layer.temperature + layer.gradient * climb;
            pressure *= if layer.gradient == 0.0 {
                (-self.gravity_over_gas_constant * climb / layer.temperature).exp()
            } else {
                (temperature / layer.temperature)
                    .powf(-self.gravity_over_gas_constant / layer.gradient)
            };
        }
        let density = self.density
            * (pressure / self.pressure)
            * (ground.temperature / temperature);
        Air {
            temperature,
            pressure,
            density,
        }
    }

    /// The speed of sound at an altitude, in meters per second.
    pub fn speed_of_sound(&self, altitude: f64) -> f64 {
        (self.gamma * self.gas_constant * self.at(altitude).temperature).sqrt()
    }
}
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
/// The model of Jacchia and Gill, and what it wants to know about the Sun.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JacchiaGill {
    /// The radio noise of the Sun at a wavelength of 10.7 cm, a mean of some months: from
    /// 70 when the Sun is quiet to 250 when it is very active.
    pub solar_flux: f64,
    /// How disturbed the magnetic field of the Earth is, from 0 to 9.
    pub magnetic_index: f64,
    /// Whether the mistakes of the original are repaired.
    pub repaired: bool,
}

impl JacchiaGill {
    /// The Earth of the original, on every day of every year.
    pub const ORIGINAL: Self = Self {
        solar_flux: 140.0,
        magnetic_index: 3.0,
        repaired: false,
    };
}
```

The **solar flux** F10.7 is the radio noise of the Sun at a wavelength of 10.7 centimeters. Radio
waves come through every cloud, so it has been measured each day since 1947, and it goes up and down
together with the ultraviolet light, which never reaches the ground. The magnetic index says how
much the solar wind shakes the magnetic field of the Earth.

From these numbers follows a temperature, the one that the air approaches far out:

```rust
/// The temperature that the air approaches far above the ground, in kelvins.
fn limit_temperature(
    &self,
    km: f64,
    [longitude, latitude]: [f64; 2],
    daylight: &Daylight,
) -> f64 {
    let [sun_longitude, sun_latitude] = daylight.sun;
    let coldest = 379.0 + 3.24 * self.solar_flux;
    // The warmest place is not below the Sun, but where it is two in the afternoon.
    let hour = longitude - sun_longitude;
    let hour = hour - 0.64577 + 0.10472 * (hour + 0.7505).sin();
    let hour = (hour + 3.0 * PI) % TAU - PI;
    let night = (0.5 * (1.0 - (sun_latitude + latitude).cos())).powf(1.1);
    let day = (0.5 * (1.0 + (sun_latitude - latitude).cos())).powf(1.1);
    let bulge = night + (day - night) * (0.5 * hour).cos().powi(3);

    let index = self.magnetic_index;
    let low = 14.0 * index + 0.02 * index.exp();
    let high = 28.0 * index + 0.03 * index.exp();
    let part = high_part(km);
    coldest * (1.0 + 0.3 * bulge) + low * (1.0 - part) + high * part
}
```

Read it as a small story. The coldest hour of the night depends on the flux. The day adds up to
three tenths, but the warmest place is not below the Sun: the air needs until two in the afternoon
to get warm. And a disturbed magnetic field adds some kelvins on top. All densities follow from this
temperature and the altitude, by polynomials that you can find in the file `fits.rs`. They are as
beautiful as a phone book.

Here is the same noon in five models, with the temperature in kelvins and the density:

```text
  km   exponential   standard 1976            2006            J71G        repaired
   0         1.29e0  288.1   1.23e0  288.2   1.23e0  288.1   1.22e0  288.1   1.22e0
   5        6.91e-1  255.7  7.36e-1  255.7  7.36e-1  255.7  7.36e-1  255.7  7.36e-1
11.5        3.06e-1  216.7  3.37e-1  216.7  3.37e-1  213.5  3.37e-1  216.7  3.37e-1
  20        1.05e-1  216.7  8.89e-2  216.7  8.89e-2  216.7  8.89e-2  216.7  8.89e-2
  50        2.46e-3  270.6  1.03e-3  282.7  1.08e-3  270.6  1.03e-3  270.6  1.03e-3
  80        5.72e-5  198.6  1.85e-5  165.7  2.12e-5  198.6  1.84e-5  198.6  1.84e-5
 100        4.67e-6               –  199.5  3.73e-7  194.0  5.55e-7  194.0  5.74e-7
 200       1.69e-11               –  225.7 1.64e-13  953.1 3.02e-10  953.1 3.19e-10
 400       2.20e-22               –               – 1125.6 4.92e-12 1125.6 5.52e-12
1000       4.88e-55               –               – 1137.1 4.50e-15 1137.1 4.85e-15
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
\frac{\mu}{2a^2}\thinspace \frac{da}{dt} = -\frac{1}{2}\varrho v^3\thinspace \frac{c_D A}{m}.
$$

In a circular orbit $v^2 = \mu/a$, and what remains is short:

$$
\frac{da}{dt} = -\varrho\thinspace  \frac{c_D A}{m} \sqrt{\mu a}.
$$

The satellite does not become slower, by the way. It sinks, and lower orbits are *faster*. The drag
of the air speeds it up.

In space the air does not flow around a body. Its molecules hit it one by one, and for this a drag
coefficient of 2.2 is a good value. The ISS has about 420 tonnes and a mean cross section of 1000
square meters. To find out how long it stays up, cut the way down into thin layers and add up the
times:

```rust
/// A station: its drag area over its mass, in m²/kg.
#[derive(Clone, Copy)]
struct Station {
    drag_area_per_mass: f64,
}

impl Station {
    /// Like the International Space Station: 1000 m² with a drag coefficient of 2.2, and
    /// 420 tonnes.
    const ISS: Self = Self {
        drag_area_per_mass: 2.2 * 1000.0 / 420e3,
    };

    /// How fast a circular orbit sinks, in meters per second.
    fn sinks(self, earth: &Body, radius: f64, density: f64) -> f64 {
        density * self.drag_area_per_mass * (earth.mu() * radius).sqrt()
    }

    /// The days until the station is only 120 kilometers high.
    fn days_left(self, altitude: f64, density: impl Fn(f64) -> f64) -> f64 {
        /// The station sinks by so much in one step, in meters.
        const LAYER: f64 = 100.0;
        let earth = find("Earth").expect("a body of the catalogue");
        let layers = ((altitude - 120e3) / LAYER) as u32;
        let middles = (0..layers).map(|layer| 120e3 + (f64::from(layer) + 0.5) * LAYER);
        let times = middles.map(|middle| {
            LAYER / self.sinks(earth, earth.radius + middle, density(middle))
        });
        times.sum::<f64>() / DAY
    }
}
```

```text
days until a station like the ISS falls
  solar flux   from 420 km   400 km   350 km   300 km   250 km   200 km
          70        2130.8   1398.9    471.3    133.3     30.3      4.6
         140         972.8    671.4    252.1     82.8     22.2      4.0
         250         337.5    248.4    109.0     42.9     13.9      3.0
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
     11 km  216.77 K instead of 216.77 K
  11.99 km  210.36 K instead of 216.65 K
     12 km  216.65 K instead of 216.65 K
     13 km  216.65 K instead of 216.65 K
  ```

- The simulator never tells the model the solar flux. It is always 140, a moderately active Sun.

What should a port do with this? If it repairs everything silently, a ship in a scenario sinks
differently from the original, and nobody can tell a repair from a new mistake. If it keeps
everything silently, we have written a wrong model on purpose.

We do both, and we do it visibly. The struct has a field `repaired`. With `false` it computes what
the original computes, and the golden vectors can check each number. With `true` the first four
mistakes are gone. This is the difference at 400 kilometers:

```text
density at 400 km over the equator, in 10⁻¹² kg/m³
  hour        0     4     8    12    16    20
  original     2.21  2.11  2.86  4.92  5.01  3.25
  repaired     2.48  2.36  3.20  5.52  5.63  3.64
  at 90° east  2.55  4.35  6.02  4.67  2.88  2.36
  month     Jan   Apr   Jul   Oct
  original  4.92  4.92  4.92  4.92
  repaired  5.52  7.25  4.71  6.99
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
/// What the files of a planet say about its air.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AirSource {
    /// The model by its name, which in the original is a DLL.
    pub module: Option<String>,
    /// The pressure at the mean radius, in pascals.
    pub pressure: Option<f64>,
    /// The density there, in kilograms per cubic meter.
    pub density: Option<f64>,
    /// The specific gas constant, in J/(kg K).
    pub gas_constant: Option<f64>,
    /// The ratio of specific heats, without unit.
    pub gamma: Option<f64>,
    /// The altitude above which there is no air, in meters.
    pub limit: Option<f64>,
}

impl AirSource {
    /// Reads the entries `Module_Atm`, `AtmPressure0` and so on.
    pub fn from_config(config: &Config) -> Result<Self, Mistake> {
        Ok(Self {
            module: config.get("Module_Atm").map(|item| item.value.to_owned()),
            pressure: config.number("AtmPressure0")?,
            density: config.number("AtmDensity0")?,
            gas_constant: config.number("AtmGasConstant")?,
            gamma: config.number("AtmGamma")?,
            limit: config.number("AtmAltLimit")?,
        })
    }

    /// Builds the air of a planet with this gravity at its mean radius. A planet
    /// without a known module needs a pressure and a density; without them it has no
    /// air.
    /// C++: the constructor of `Planet`.
    pub fn build(&self, gravity: f64) -> Option<Atmosphere> {
        let known = self.module.as_deref().and_then(Atmosphere::by_name);
        let atmosphere = known.or_else(|| {
            let model = Exponential {
                pressure: self.pressure?,
                density: self.density?,
                gravity,
            };
            Some(Atmosphere {
                gas_constant: 286.91,
                gamma: 1.4,
                limit: 200e3,
                model: Model::Exponential(model),
            })
        })?;
        // The file of the planet is right, not the module.
        Some(Atmosphere {
            gas_constant: self.gas_constant.unwrap_or(atmosphere.gas_constant),
            gamma: self.gamma.unwrap_or(atmosphere.gamma),
            limit: self.limit.unwrap_or(atmosphere.limit),
            ..atmosphere
        })
    }
}

impl Atmosphere {
    /// The names of all models of this crate, as `Module_Atm` has them. The last is new.
    pub const NAMES: [&str; 5] = [
        "EarthAtmJ71G",
        "EarthAtm2006",
        "MarsAtm2006",
        "VenusAtm2006",
        "EarthAtmJ71G-repaired",
    ];

    /// The model with the name of its module.
    pub fn by_name(name: &str) -> Option<Self> {
        let number = Self::NAMES
            .iter()
            .position(|known| known.eq_ignore_ascii_case(name))?;
        let layered = |model: Layered, limit| Self {
            gas_constant: model.gas_constant,
            gamma: model.gamma,
            limit,
            model: Model::Layered(model),
        };
        let earth = |model| Self {
            gas_constant: 286.91,
            gamma: 1.4,
            limit: 2500e3,
            model: Model::JacchiaGill(model),
        };
        Some(match number {
            0 => earth(JacchiaGill::ORIGINAL),
            1 => layered(EARTH_2006, 200e3),
            2 => layered(MARS_2006, 100e3),
            3 => layered(VENUS_2006, 200e3),
            _ => earth(JacchiaGill {
                repaired: true,
                ..JacchiaGill::ORIGINAL
            }),
        })
    }
}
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
/// How much higher it is after a day in the simulator, in meters.
fn fly_for_a_day(
    &self,
    orbiter: &Installation,
    has_air: bool,
) -> Result<f64, Failure> {
    let mut flight = Flight::begin_in(orbiter, &self.scenario, |system| {
        if has_air {
            system
        } else {
            system.without_air()
        }
    })?;
    // The bulge of the Earth and the Moon disturb the orbit in every turn, so we take
    // the mean altitude of a turn.
    let mean = |flight: &mut Flight| {
        let altitudes = (0..90).map(|_| {
            flight.wait(60.0, 10.0);
            flight.around().altitude
        });
        altitudes.sum::<f64>() / 90.0
    };
    let before = mean(&mut flight);
    flight.wait(DAY - 5400.0, 10.0);
    Ok(mean(&mut flight) - before)
}
```

For the formula we need its drag area. Carina keeps its attitude, and in the course of a turn the
flow comes from all sides, so we take the mean over a turn. We also have to think of the wind. The
air turns with the Earth, in the same direction as the satellite, and that takes six percent off its
speed through the air and twelve percent off the drag:

```rust
/// The same with the formula of this chapter.
fn expected(&self) -> f64 {
    // Areas and coefficients from the file of the ship, for the flow along each axis.
    // The original takes half of them, and the dynamic pressure has another half.
    let areas = DVec3::new(5.0 * 2.45, 0.3 * 6.25, 10.0 * 2.45) / 2.0;
    // Its attitude stays, and so the flow comes from all sides during a turn.
    let sides = (0..360).map(|degrees| {
        let (sine, cosine) = f64::from(degrees).to_radians().sin_cos();
        (self.axes * DVec3::new(sine, 0.0, cosine)).abs().dot(areas)
    });
    let satellite = Station {
        drag_area_per_mass: sides.sum::<f64>() / 360.0 / 5000.0,
    };
    let radius = self.earth.radius + Self::ALTITUDE;
    // The air turns with the Earth, and so it meets the satellite more slowly.
    let speed = (self.earth.mu() / radius).sqrt();
    let wind = TAU / self.earth.rotation * radius;
    let density = mean_of_a_day(JacchiaGill::ORIGINAL, Self::ALTITUDE)
        * (1.0 - wind / speed).powi(2);
    -satellite.sinks(self.earth, radius, density) * DAY
}
```

```text
Carina at 250 km over the equator, in the simulator
  without air       0.0 m
  with air       -586.6 m
  the formula    -582.2 m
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
/// The original's own numbers, for two days and two moods of the Sun.
#[test]
fn as_the_original() {
    let golden = section("dynamics", "atmosphere");
    let quiet = JacchiaGill::ORIGINAL;
    let active = JacchiaGill {
        solar_flux: 190.0,
        magnetic_index: 5.0,
        ..quiet
    };
    for (name, model) in [("j71g_case1", quiet), ("j71g_case3", active)] {
        let case = &golden[name];
        let daylight = Daylight {
            date: number(&case["mjd"]),
            sun: ["slng", "slat"].map(|key| number(&case[key])),
        };
        for sample in cases(&case["samples"]) {
            let altitude = number(&sample["alt"]);
            // The place must not matter.
            let air = model.at(altitude, [0.7, -0.3], &daylight);
            assert_close(air.temperature, number(&sample["T"]), 1e-12);
            // High up, the terms of the polynomials reach a million and nearly
            // cancel. Both programs lose six digits there, each in its own way.
            let limit = if altitude < 90e3 { 1e-12 } else { 4e-10 };
            assert_close(air.density, number(&sample["rho"]), limit);
            assert_close(air.pressure, number(&sample["p"]), limit);
        }
    }
}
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
- A circular orbit sinks with $\varrho\thinspace (c_D A/m)\sqrt{\mu a}$. Below 200 kilometers, a satellite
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
   $\frac{v}{2a}\thinspace \Delta a$.
4. Compare the repaired model with the original one, in the mean over a year. At which altitudes do
   the mistakes matter? *Hint:* the Sun wanders between the latitudes $-23.4$ and $23.4$ degrees.
5. A probe arrives at Mars and brakes in its upper air, in many passages, without a heat shield. It
   has 0.05 square meters of drag area per kilogram and a speed of 4.8 km/s, and its solar panels
   can stand 0.5 pascals of dynamic pressure. How deep may it dive? *Hint:* `MARS_2006.at`.
