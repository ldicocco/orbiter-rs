# Chapter 2 · Real Atmospheres

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 1, and Volume 1, Chapter 4. *Orbiter:* `Src/Celbody/Atmosphere/`
> (`EarthAtm2006`, `EarthAtmJ71G`, `EarthAtmNRLMSISE00`, `MarsAtm2006`, `VenusAtm2006`).
> *Programs:* `ch02_atmosphere`.

If you climb a mountain, it gets cold. If you climb on, it gets warm again: at 50 kilometers it
is hardly below freezing. Then it gets colder than anywhere on the ground. A hundred kilometers
higher the air has many hundred degrees and would freeze you anyway, because there is hardly
any of it.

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

In a layer with the gradient $\beta$ the temperature is $T = T_b + \beta (h - h_b)$, and the
equation of Chapter 1 gives a power instead of an exponential:

$$
p = p_b \left(\frac{T}{T_b}\right)^{-g/(R\beta)}, \qquad \beta \neq 0.
$$

Gravity weakens with the altitude. The trick of the tables is to measure the climb in energy:
$h = R_p z/(R_p + z)$ is the **geopotential altitude** for the real altitude $z$ and the radius
$R_p$ of the planet, and with it $g$ stays constant in the formula.

The US Standard Atmosphere of 1976 has seven layers up to 86 kilometers. This is our port of
the original's models from 2006, which work in the same way:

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

## Where the Sun decides

Above 100 kilometers the gases separate by weight, and ultraviolet light heats them. When the
Sun is active, the upper atmosphere swells.

![Density of the air above the Earth. The narrow band is what Orbiter's default model gives between night and day, the wide one what the same model gives between a quiet and an active Sun.](../images/ch02-density.svg)

Models such as Jacchia's (1971) and NRLMSISE-00 are fits to the drag of real satellites. Their
inputs are the place, the time, the solar radio flux F10.7 and the magnetic index. The effect
on an orbit follows from the energy: a circular orbit with the radius $a$ sinks with

$$
\frac{da}{dt} = -\varrho\thinspace  \frac{c_D A}{m} \sqrt{\mu a}.
$$

![A station like the ISS without its engines. The same station falls after eight months or stays up for years, depending on the Sun.](../images/ch02-decay.svg)

In 1979 Skylab fell years before its rescue was ready, because the Sun was more active than
expected.

## In Orbiter

The classic Earth uses `EarthAtmJ71G` up to 2500 kilometers, and Mars `MarsAtm2006`. A file
`Config/Earth/Atmosphere.cfg`, written by the launchpad, chooses another one. To port the J71G
code we compiled it alone and found four peculiarities:

- It sets longitude and latitude to zero, so the whole Earth has the same air at the same time.
- The semiannual variation uses the wrong variable and is constant all year.
- The layers below 90 kilometers use the real altitude where they need the geopotential one: at
  12 kilometers the temperature jumps by almost six kelvins.
- The simulator never passes the solar flux, so it is always 140, a moderately active Sun.

## At work

`ch02_atmosphere` prints a profile of each model and the days that a satellite has left.
Appendix B has the tables, together with the values of the 1976 standard.

## Open questions

- The port reproduces the peculiarities, because scenarios with a sinking station depend on
  them. A corrected model should be a second choice in the list, and the flux an entry in the
  scenario.
- NRLMSISE-00 is about ten times slower than J71G according to the technical reference. Is that
  still worth a thought with one evaluation per ship and step?
- Wind exists in `Planet::WindVelocity`, but it is off by default and the same on all planets.
