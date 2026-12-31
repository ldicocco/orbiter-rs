# Chapter 14 · Blue Sky, Red Sunset

Look at the sky away from the Sun. There is nothing there but air, and air has no color. The light
that reaches your eye from there came from the Sun, was on its way to somebody else, and was turned
toward you by a molecule. Blue light is turned almost six times as often as red light. This is all.

In the evening the light comes through 880 kilometers of air. The blue has been turned toward
somebody else, and you see what is left.

On Mars it is the other way around. The first color pictures from its ground, in 1976, surprised
many people: the sky was brown, and the Sun set in blue. The laws are the same there. Something else
floats in the air.

**In this chapter you will learn:**

- how molecules and dust scatter light, and how much of it follows from a table of refractive
  indices
- how much of the sunlight arrives on the ground, at noon and in the evening
- how to add up the light along a line of sight
- how three small tables make this fast enough for a picture
- how the same few lines draw the sky from a runway, from a cockpit and from an orbit
- why the Moon must not turn red when the Sun sets on the Earth

![The Sun sets behind the lagoons of Cape Canaveral. All colors of the sky are computed, and none is painted.](../images/screens/ch14-sunset.png)

## Turned away

A light wave shakes the electrons of a molecule, and the shaken electrons send out light of their
own, in all directions. The faster the wave swings, the better this works. Lord Rayleigh found in
1871 how much better: for things much smaller than the wavelength $\lambda$, the light turned away
grows like $1/\lambda^4$.

![How strongly the air on the ground scatters light of different colors. The numbers say how often a ray is scattered, on average, on a way of 100 kilometers.](../images/ch14-rayleigh.svg)

A screen has three colors, so we follow three wavelengths: 680, 550 and 440 nanometers for red,
green and blue. For each of them a molecule is a small target, and its area is known. The same
shaking also slows the light down, and that is what a refractive index measures. So the index $n$ of
a gas and its number of molecules per cubic meter $N$ give the area $\sigma$:

$$
\sigma = \frac{24\pi^3}{\lambda^4 N^2} \left(\frac{n^2-1}{n^2+2}\right)^2 F.
$$

The last factor $F$ is close to 1. It is there because molecules are not round.

```rust
/// Molecules in a cubic meter at 15 °C and one atmosphere.
const STANDARD_MOLECULES: f64 = 2.546_899e25;
/// In joules per kelvin.
const BOLTZMANN: f64 = 1.380_649e-23;

/// What the molecules of an atmosphere are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gas {
    /// Nitrogen and oxygen. Nitrogen alone scatters almost the same.
    Air,
    /// The air of Venus and Mars.
    CarbonDioxide,
}

impl Gas {
    /// How much slower than in a vacuum light is at 15 °C and one atmosphere: the
    /// refractive index minus 1. The wavelength is in micrometers.
    pub fn refractivity(self, wavelength: f64) -> f64 {
        let inverse = wavelength.powi(-2);
        1e-8 * match self {
            // Peck and Reeder, 1972.
            Self::Air => {
                8060.51
                    + 2_480_990.0 / (132.274 - inverse)
                    + 17_455.7 / (39.329_57 - inverse)
            }
            // Owens, 1967.
            Self::CarbonDioxide => {
                22_822.1
                    + 117.8 * inverse
                    + 2_406_030.0 / (130.0 - inverse)
                    + 15_997.0 / (38.9 - inverse)
            }
        }
    }

    /// The area with which a molecule stands in the way of light, in square meters.
    pub fn cross_section(self, wavelength: f64) -> f64 {
        // Molecules are not round, and those that lie across scatter a little more.
        let not_round = match self {
            Self::Air => 1.049,
            Self::CarbonDioxide => 1.15,
        };
        let square = (1.0 + self.refractivity(wavelength)).powi(2);
        let bending = (square - 1.0) / (square + 2.0);
        let length = wavelength * 1e-6;
        24.0 * PI.powi(3) * not_round * bending.powi(2)
            / (length.powi(4) * STANDARD_MOLECULES.powi(2))
    }
}
```

Nothing here was chosen to make a nice sky. People have measured how much air and carbon dioxide
bend light, and the density of the air is in Chapter 1. The product of area and density is the **scattering
coefficient** $\beta$, the part of the light that is turned away on a meter:

```text
the part of the light that is scattered on 100 km, on the ground
                       red    green     blue
wavelength in nm       680      550      440
Earth, gas           0.485    1.148    2.865
Earth, haze          2.000    2.000    2.000
Mars, gas            0.013    0.032    0.080
Mars, haze           3.067    2.539    2.093
a molecule of carbon dioxide scatters 2.58 times as much as one of air
```

Blue against red is 2.865 to 0.485, almost six times. A molecule of carbon dioxide does more than
one of air, but on Mars there are so few of them that the gas is nearly invisible.

## Drops and dust

The second line of each planet is made of larger things: salt, water and dust. They are as large as
a wavelength or larger, and Rayleigh's law is not for them. Drops of haze scatter all colors alike,
and so distant hills are white and not blue. The dust of Mars even prefers red. Blue light is
swallowed by the rust in it.

Each kind is a `Part` of the air. It scatters some light and swallows some, and its density changes
with the altitude in its own way:

```rust
/// How the density of something in the air changes with the altitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spread {
    /// It thins out: over this height by the factor e.
    Thinning(f64),
    /// A layer, densest in the middle, with nothing left at the distance `half`.
    Layer {
        /// The altitude at which it is densest.
        middle: f64,
        /// Half of its thickness.
        half: f64,
    },
}

impl Spread {
    /// The density as a part of that on the ground, or in the middle of the layer.
    pub fn density(self, altitude: f64) -> f64 {
        match self {
            Self::Thinning(height) => (-altitude / height).exp(),
            Self::Layer { middle, half } => {
                (1.0 - (altitude - middle).abs() / half).max(0.0)
            }
        }
    }
}

/// One of the things of which the air is made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// How much of the light it turns away on a meter, where it is densest.
    pub scattering: Colors,
    /// How much it swallows.
    pub absorption: Colors,
    /// How strongly it prefers to send light straight on: from 0 to 1.
    pub forward: Colors,
    /// Where it is.
    pub spread: Spread,
}

impl Part {
    /// The light that is lost on a meter, for whatever reason.
    pub fn extinction(&self) -> Colors {
        self.scattering + self.absorption
    }
}
```

Haze stays near the ground. Its density falls by the factor e over 1,200 meters, and that of the gas
over 8,400. Ozone does not scatter at all. It is a layer around 25 kilometers and swallows orange
light. Exercise 5 shows what the evening would be without it.

```rust
/// Salt, water and dust over the sea on a clear day. They swallow a tenth of what they
/// stop.
const HAZE: Part = Part {
    scattering: DVec3::splat(20e-6),
    absorption: DVec3::splat(2.2e-6),
    forward: DVec3::splat(0.8),
    spread: Spread::Thinning(1200.0),
};

/// Ozone does not scatter, but it swallows orange light (after Hillaire, 2020).
const OZONE: Part = Part {
    scattering: DVec3::ZERO,
    absorption: DVec3::new(0.650e-6, 1.881e-6, 0.085e-6),
    forward: DVec3::ZERO,
    spread: Spread::Layer {
        middle: 25e3,
        half: 15e3,
    },
};

/// The dust of Mars. How much it scatters and swallows is from Schneegans and others,
/// 2024. Their exact directions need tables; here the preference for blue light ahead
/// is chosen so that the Sun has the blue glow of the photographs.
const DUST: Part = Part {
    scattering: DVec3::new(30.67e-6, 25.39e-6, 20.93e-6),
    absorption: DVec3::new(1.26e-6, 5.25e-6, 9.33e-6),
    forward: DVec3::new(0.62, 0.70, 0.80),
    // As well mixed as the gas.
    spread: Spread::Thinning(11.1e3),
};

/// The smog of Titan, which the Sun makes out of methane. The numbers are chosen: from
/// outside it is orange, and on the ground it is as dark as in a lit room.
const SMOG: Part = Part {
    scattering: DVec3::new(40e-6, 36e-6, 26e-6),
    absorption: DVec3::new(2e-6, 9e-6, 30e-6),
    forward: DVec3::splat(0.6),
    spread: Spread::Thinning(65e3),
};
```

These numbers are softer than those for the gases. There are clear days and hazy days, and our haze
is a clear day by the sea. For the dust of Mars we use values that Simon Schneegans and others
computed in 2024 from its size and its minerals. The haze of Titan is a guess with two conditions,
which the comment names.

It also matters *where* the light goes. Molecules send it forward and backward alike, and half as
much to the sides. Haze sends most of it nearly straight on. This is the white glow around the Sun.

![In which direction light is scattered. The scale is logarithmic: haze sends fifty times as much light straight on as it would if it were even-handed.](../images/ch14-phase.svg)

Such a curve is called a **phase function**, and one formula by William Cornette and Joseph Shanks
is good enough for both. With the angle $\theta$ and a number $g$ that says how much the light
prefers to go forward, it is

$$
P(\theta) = \frac{3}{8\pi}\thinspace \frac{(1-g^2)(1+\cos^2\theta)}{(2+g^2)(1+g^2-2g\cos\theta)^{3/2}}.
$$

For $g = 0$ only $3(1+\cos^2\theta)/16\pi$ remains, and that is Rayleigh's law for molecules. The
haze of the Earth has $g = 0.8$.

And here is the secret of the blue sunset. For Mars, $g$ is larger for blue light than for red. Blue
is rare in the brown sky, but what there is stays near the Sun.

## The long way through the evening

![Through 60 kilometers of air at noon, and through 880 at sunset.](../images/ch14-path.svg)

On its way from $A$ to $B$, light loses the same part on every meter of equal air. The **optical
depth** $\tau$ adds up these parts, scattered and swallowed ones together, and what survives is

$$
T = e^{-\tau}, \qquad \tau = \int_A^B \beta(h)\thinspace  ds.
$$

For the integral we need the altitude $h$ after a way $s$. Pythagoras gives it, and the obvious
formula is a bad one again. The altitude would be a small difference of two numbers near the radius
of the Earth, and on a graphics card with its 7 digits it would jump by half a meter. So
`altitude_after` computes with the square of the distance *without* the square of the radius:

```rust
/// A line of sight in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    /// The altitude of the eye, in meters.
    pub altitude: f64,
    /// The cosine of the angle between the direction and the vertical at the eye: 1 is
    /// up.
    pub up: f64,
}

impl Sight {
    /// The altitude after a way in this direction over a planet with this radius.
    pub fn altitude_after(self, way: f64, radius: f64) -> f64 {
        let from_center = radius + self.altitude;
        // The square of the distance from the center, without that of the radius. So the
        // small altitude does not drown in the large radius.
        let above = self.altitude * (2.0 * radius + self.altitude)
            + way * (2.0 * from_center * self.up + way);
        above / ((radius * radius + above).sqrt() + radius)
    }

    /// The two ways at which the line crosses the ball with this altitude, or `None` if
    /// it misses the ball. A way behind the eye is negative.
    pub fn crossings(self, altitude: f64, radius: f64) -> Option<[f64; 2]> {
        let middle = -(radius + self.altitude) * self.up;
        let above =
            (self.altitude - altitude) * (2.0 * radius + self.altitude + altitude);
        let square = middle * middle - above;
        (square >= 0.0).then(|| {
            // The product of both is `above`. Without a difference of large numbers:
            let far = middle + square.sqrt().copysign(middle);
            let near = if far == 0.0 { 0.0 } else { above / far };
            [far.min(near), far.max(near)]
        })
    }

    /// The way to the ground, or `None` if the line passes by.
    pub fn to_ground(self, radius: f64) -> Option<f64> {
        self.crossings(0.0, radius)
            .map(|[near, _]| near)
            .filter(|way| *way >= 0.0 && self.up < 0.0)
    }
}

impl Mixture {
    /// How much of everything is lost along a line: the optical depth. Light that has
    /// gone through an optical depth of 1 has lost all but one part in e.
    pub fn optical_depth(&self, sight: Sight, way: f64) -> Colors {
        /// More of them change only the sixth digit.
        const STEPS: u32 = 200;
        let lost = |part: f64| {
            // The steps are short at the beginning, where the air is thick.
            let altitude = sight.altitude_after(way * part * part, self.radius);
            let lost = self
                .parts
                .iter()
                .map(|part| part.spread.density(altitude) * part.extinction());
            lost.sum::<DVec3>() * 2.0 * part * way
        };
        // Simpson's rule: the ends once, and the middles four times.
        let width = 1.0 / f64::from(STEPS);
        (0..STEPS)
            .map(|step| {
                let [begin, middle, end] =
                    [0.0, 0.5, 1.0].map(|half| (f64::from(step) + half) * width);
                (lost(begin) + 4.0 * lost(middle) + lost(end)) * (width / 6.0)
            })
            .sum()
    }

    /// The part of the light that is left after a way.
    pub fn left(&self, sight: Sight, way: f64) -> Colors {
        (-self.optical_depth(sight, way)).exp()
    }
}
```

The function `lost` takes short steps at the beginning. Down there the air is thick, and at the end
of the way nothing happens any more.

![The part of the Sun's light that reaches the ground, for three colors. On the horizon red has the best chance.](../images/ch14-sunset.svg)

On the horizon one part in 52 of the red light arrives, and one part in 48,000 of the blue. This is
why you can look at the setting Sun, and why it is red.

## Adding up the sky

Now the sky itself. Imagine a line from your eye into space, and go along it step by step. At every
point some sunlight arrives. The air there turns a part of it toward you, and on the way to your eye
a part of this part is lost.

![A line of sight in steps. At each step the light of the Sun arrives through the air above it, and a part of it is turned toward the eye.](../images/ch14-march.svg)

As a formula, with $E$ for the light of the Sun above the air:

$$
L = \int_0^d T(\text{eye}, s)\thinspace  \beta(h)\thinspace  \bigl[\thinspace  T(s, \text{Sun})\thinspace  P(\theta) + \Psi \thinspace \bigr]\thinspace  E\enspace  ds.
$$

One thing is new, $\Psi$. Light that has been turned once can be turned again. The light at a point
comes from the Sun *and* from the whole sky around it. That sky is what we are computing, so the
formula contains itself.

There is a trick for this, found by Sébastien Hillaire in 2020. After two turns, the light has
forgotten where it came from. Take it as equal from all sides. Compute honestly what arrives after
exactly one more turn. Then ask what part $f$ of an even light would be turned once more and arrive
here again. From the third turn on, each one is the part $f$ of the one before, and we know their
sum:

$$
1 + f + f^2 + f^3 + \dots = \frac{1}{1-f}.
$$

```rust
/// Directions that are spread evenly over a ball: the cosine of the angle from the
/// vertical, and that of the angle around it. The other half of the ball is the same.
fn directions(rings: u32, columns: u32) -> impl Iterator<Item = [f64; 2]> {
    (0..rings).flat_map(move |ring| {
        (0..columns).map(move |column| {
            let up = 1.0 - (f64::from(ring) + 0.5) * 2.0 / f64::from(rings);
            let around = (f64::from(column) + 0.5) * PI / f64::from(columns);
            [up, around.cos()]
        })
    })
}

impl Sky {
    /// What a line of sight in a direction meets, as seen from a place with this height
    /// of the Sun.
    fn line(&self, hour: Sight, [up, around]: [f64; 2]) -> (Sight, f64, SunAt, bool) {
        let Mixture { radius, top, .. } = self.mixture;
        let sight = Sight { up, ..hour };
        let ground = sight.to_ground(radius);
        let way = ground
            .or_else(|| Some(sight.crossings(top, radius)?[1]))
            .unwrap_or(0.0);
        let aside = ((1.0 - up * up) * (1.0 - hour.up * hour.up)).sqrt();
        let sun = SunAt {
            up: hour.up,
            ahead: up * hour.up + aside * around,
        };
        (sight, way, sun, ground.is_some())
    }

    /// The light that arrives at a place after being scattered at least twice (Hillaire,
    /// 2020). It is taken to be the same from all sides, and to scatter as often again as
    /// it did the first time.
    fn echo(&self, hour: Sight) -> Colors {
        const EVEN: f64 = 1.0 / (4.0 * PI);
        let Mixture { radius, ground, .. } = self.mixture;
        let (rings, columns) = (16, 8);
        let mut once = DVec3::ZERO;
        let mut again = DVec3::ZERO;
        for direction in directions(rings, columns) {
            let (sight, way, sun, meets_ground) = self.line(hour, direction);
            let steps = Steps::of(20);
            let first = self.sum(sight, way, sun.up, sun.ahead, steps, |sun, _| {
                [self.ray(sun) * EVEN; 3]
            });
            once += first.light;
            if meets_ground {
                let up = ((radius + hour.altitude) * sun.up + way * sun.ahead) / radius;
                let sun = Sight { altitude: 0.0, up };
                once += first.left * ground * self.ray(sun) * up.max(0.0) / PI;
            }
            // The same for a light that is 1 everywhere.
            again += self
                .sum(sight, way, sun.up, sun.ahead, steps, |_, _| [DVec3::ONE; 3])
                .light;
        }
        let count = f64::from(rings * columns);
        // 1 + f + f² + … = 1 / (1 − f)
        once / count / (DVec3::ONE - again / count)
    }

    /// The light of the whole sky on level ground.
    fn dome(&self, hour: Sight) -> Colors {
        let (rings, columns) = (32, 12);
        let above = directions(rings, columns).filter(|[up, _]| *up > 0.0);
        let light = above.map(|direction| {
            let (sight, way, sun, _) = self.line(hour, direction);
            self.march(sight, way, sun, Steps::of(16)).light * direction[0]
        });
        light.sum::<DVec3>() * 4.0 * PI / f64::from(rings * columns)
    }
}
```

`line` finds out what is in a direction, the ground or space. `echo` looks into 128 directions and
does what the paragraph above says. `dome` adds up the whole sky for somebody who lies on the
ground. We will need it for the shadows.

The walk along the line is the heart of this chapter:

```rust
/// Where the Sun is for somebody who looks along a line of sight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunAt {
    /// The cosine of the angle between the Sun and the vertical at the eye.
    pub up: f64,
    /// The cosine of the angle between the Sun and the direction of the sight.
    pub ahead: f64,
}

/// How a line of sight is cut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steps {
    /// The number of its parts.
    pub count: u32,
    /// How far all borders between the steps move toward the eye, in steps, from 0 to 1.
    pub shift: f64,
}

impl Steps {
    /// Steps whose borders stay in place.
    pub fn of(count: u32) -> Self {
        Self { count, shift: 0.0 }
    }
}

impl Sky {
    /// What the air does along a line of sight, up to a place this way ahead.
    pub fn veil(&self, sight: Sight, way: f64, sun: SunAt) -> Veil {
        self.march(sight, way, sun, Steps::of(64))
    }

    /// The same with a number of steps of your own.
    pub fn march(&self, sight: Sight, way: f64, sun: SunAt, steps: Steps) -> Veil {
        let mixture = &self.mixture;
        let phases = mixture.parts.map(|part| phase(part.forward, sun.ahead));
        self.sum(sight, way, sun.up, sun.ahead, steps, |sun, place| {
            let ray = self.ray(sun);
            let echo = self.echoes.at(place);
            phases.map(|phase| ray * phase + echo)
        })
    }

    /// Adds up the light along a line. `source` says how bright one lost part of the
    /// light makes each of the parts of the air at a place, for a direction to the Sun
    /// there.
    fn sum(
        &self,
        sight: Sight,
        way: f64,
        sun_up: f64,
        sun_ahead: f64,
        steps: Steps,
        source: impl Fn(Sight, [f64; 2]) -> [Colors; 3],
    ) -> Veil {
        let Mixture { radius, parts, .. } = self.mixture;
        let from_center = radius + sight.altitude;
        // Short steps where the air is thick: around the lowest place of the line.
        let lowest = (-from_center * sight.up).clamp(0.0, way);
        let [before, behind] = [lowest.sqrt(), (way - lowest).sqrt()];
        let root = |step: f64| {
            let part = ((step - steps.shift) / f64::from(steps.count)).clamp(0.0, 1.0);
            part * (before + behind) - before
        };
        let after = |root: f64| lowest + root * root.abs();
        let mut veil = Veil {
            light: DVec3::ZERO,
            left: DVec3::ONE,
        };
        for step in (0..=steps.count).map(f64::from) {
            let roots = [step, step + 1.0].map(root);
            let [begin, end] = roots.map(after);
            let middle = after(0.5 * (roots[0] + roots[1]));
            let altitude = sight.altitude_after(middle, radius);
            let sun = Sight {
                altitude,
                up: (from_center * sun_up + middle * sun_ahead) / (radius + altitude),
            };
            let sources = source(sun, self.mixture.place_of_hour(sun));
            let mut lost = DVec3::ZERO;
            let mut light = DVec3::ZERO;
            for (part, source) in parts.iter().zip(sources) {
                let density = part.spread.density(altitude);
                lost += density * part.extinction();
                light += density * part.scattering * source;
            }
            // Within a step the air is the same everywhere, and the sum has an exact
            // value.
            let left = (-lost * (end - begin)).exp();
            let share = (DVec3::ONE - left) / lost.max(DVec3::splat(1e-30));
            veil.light += veil.left * light * share;
            veil.left *= left;
        }
        veil
    }
}
```

Two details save most of the steps. The first is where they are: close together around the lowest
place of the line, because the air is thickest there. The second is the line with `share`. Within
one step the air is taken as equal, and for equal air the integral has an exact solution. So a step
may be so long that it loses most of its light, and still not one ray too many comes out.

## Three tables

An integral in an integral, for a million points of a picture and sixty times per second: too much.
But look at what the inner integral depends on. The air is the same all around the planet. How much
sunlight arrives depends on *two* numbers, the altitude and the height of the Sun. For two numbers
you can make a table. Eric Bruneton and Fabrice Neyret showed in 2008 how far this idea goes.

| Table | Entries | Contents |
|---|---|---|
| `rays` | 256 × 64 | the part of the light from space that arrives |
| `echoes` | 64 × 16 | the light after two and more turns, $\Psi$ |
| `domes` | 64 × 16 | the light of the whole sky on level ground |

The second is made with the first, and the third with both.

What belongs in which column? If all columns had the same angle between them, the whole sunset
would be in two or three of them. Bruneton and Neyret count the *way to the top of the air* instead.
Near the horizon a small angle makes a large difference in this way, so that is where most of the
columns are:

```rust
impl Mixture {
    /// The place in the table of rays. Most entries are for directions near the horizon,
    /// where a small angle makes a large difference (Bruneton and Neyret, 2008).
    fn place_of(&self, sight: Sight) -> [f64; 2] {
        let Self { radius, top, .. } = *self;
        let altitude = sight.altitude.clamp(0.0, top);
        // The way along the horizon from the ground to the altitude, and to the top.
        let [here, all] = [altitude, top]
            .map(|altitude| (altitude * (2.0 * radius + altitude)).sqrt());
        let sight = Sight { altitude, ..sight };
        let way = sight.crossings(top, radius).map_or(0.0, |[_, way]| way);
        let [shortest, longest] = [top - altitude, here + all];
        [(way - shortest) / (longest - shortest), here / all]
    }

    /// The other way round.
    fn sight_of(&self, [u, v]: [f64; 2]) -> Sight {
        let Self { radius, top, .. } = *self;
        let all = (top * (2.0 * radius + top)).sqrt();
        let here = v * all;
        let altitude = here * here / ((here * here + radius * radius).sqrt() + radius);
        let [shortest, longest] = [top - altitude, here + all];
        let way = shortest + u * (longest - shortest);
        let up = if way > 0.0 {
            (all * all - here * here - way * way) / (2.0 * way * (radius + altitude))
        } else {
            1.0
        };
        Sight {
            altitude,
            up: up.clamp(-1.0, 1.0),
        }
    }

    /// The place in the other two tables: by the height of the Sun and the altitude.
    /// Here, too, the entries are close together where the Sun is on the horizon.
    fn place_of_hour(&self, hour: Sight) -> [f64; 2] {
        let sun = hour.up.abs().sqrt().copysign(hour.up);
        let altitude = hour.altitude.clamp(0.0, self.top);
        [0.5 + 0.5 * sun, (altitude / self.top).sqrt()]
    }

    /// The other way round.
    fn hour_of(&self, [u, v]: [f64; 2]) -> Sight {
        let sun = 2.0 * u - 1.0;
        Sight {
            altitude: v * v * self.top,
            up: sun * sun.abs(),
        }
    }
}
```

The program for this chapter compares the table with an integral that takes more and more steps
until its first ten digits stand still:

```text
the part of the sunlight that reaches the ground of the Earth
elevation         red      green       blue   error of the table
    90°    0.925667   0.859347   0.763894   0.000002
    30°    0.857351   0.739537   0.584670   0.000006
    10°    0.651105   0.434378   0.223881   0.000004
     5°    0.453878   0.222331   0.064289   0.000002
     2°    0.215238   0.063029   0.005844   0.000004
     0°    0.019163   0.002252   0.000021   0.000000
```

The table is wrong by six millionths at most. No screen can show that.

## On the graphics card

The air of a planet does not change while you fly, so the tables are computed once. A thread in the
background does it when the solar system is loaded, and the graphics card gets them as pictures. The
Earth, Mars and Titan have the layers 0, 1 and 2 of the same stack:

```rust
/// The planets with air, in the order in which the graphics card has them.
#[derive(Resource, Default)]
pub struct Skies(Vec<(Entity, Sky)>);

/// Tables that are being computed.
#[derive(Resource, Default)]
struct Mixing(Vec<(Entity, Task<Sky>)>);

/// Starts to compute the tables when a system of planets arrives.
fn mix(
    arrivals: Query<(), Added<Celestial>>,
    bodies: Query<(Entity, &Name, &Mass, &Radius, &Envelope)>,
    mut mixing: ResMut<Mixing>,
    mut commands: Commands,
    airs: Res<Airs>,
    mut images: ResMut<Assets<Image>>,
) {
    if arrivals.is_empty() {
        return;
    }
    let mixtures = bodies
        .iter()
        .filter_map(|(entity, name, mass, radius, air)| {
            let gravity = GRAVITATIONAL_CONSTANT * mass.0 / radius.0.powi(2);
            Some((entity, Mixture::of(name, &air.0, radius.0, gravity)?))
        });
    let pool = AsyncComputeTaskPool::get();
    mixing.0 = mixtures
        .map(|(entity, mixture)| (entity, pool.spawn(async move { Sky::new(mixture) })))
        .collect();
    if mixing.0.is_empty() {
        commands.insert_resource(Skies::default());
        for picture_of in [&airs.rays, &airs.glows] {
            // Two layers, because a picture with one is not a stack of pictures.
            let nothing = Table {
                size: [2, 2],
                entries: vec![DVec3::ONE; 4],
            };
            if let Err(error) = images.insert(picture_of, picture(&[&nothing; 2])) {
                error!("{error}");
            }
        }
    }
}

/// Sends the tables to the graphics card, and hangs a shell around every planet with air.
fn serve(
    mut mixing: ResMut<Mixing>,
    mut skies: ResMut<Skies>,
    airs: Res<Airs>,
    shapes: Res<Shapes>,
    mut images: ResMut<Assets<Image>>,
    mut shells: ResMut<Assets<ShellMaterial>>,
    mut commands: Commands,
) {
    if mixing.0.is_empty() || mixing.0.iter().any(|(_, task)| !task.is_finished()) {
        return;
    }
    let ready = std::mem::take(&mut mixing.0).into_iter();
    skies.0 = ready
        .map(|(entity, task)| (entity, block_on(task)))
        .collect();
    let skies = || skies.0.iter().map(|(_, sky)| sky);
    let mut rays: Vec<_> = skies().map(|sky| &sky.rays).collect();
    if let [only] = rays[..] {
        rays.push(only);
    }
    let glows: Vec<_> = skies().flat_map(|sky| [&sky.echoes, &sky.domes]).collect();
    for (handle, tables) in [(&airs.rays, rays), (&airs.glows, glows)] {
        if let Err(error) = images.insert(handle, picture(&tables)) {
            error!("{error}");
        }
    }
    for index in 0..skies().count() as u32 {
        let Airs {
            airs, rays, glows, ..
        } = airs.clone();
        commands.spawn((
            Shell(index as usize),
            Name::new("Air"),
            Mesh3d(shapes.ball.clone()),
            MeshMaterial3d(shells.add(ShellMaterial {
                index,
                airs,
                rays,
                glows,
            })),
            NoFrustumCulling,
            OfFlight,
        ));
    }
}
```

What changes in every frame is where the camera is and where the Sun is. This is a short list with
one entry for each planet with air. It is written in `f64`, and the last step is `f32`: above all
the altitude of the camera, which the graphics card could not find out by itself from the distance
to the center.

The rest is a shader. It is `march` once more, with two looks into the tables per step:

```rust
/// `phase` in `skylight.rs`.
fn phase(forward: vec3<f32>, cosine: f32) -> vec3<f32> {
    let square = forward * forward;
    let ahead = pow(1.0 + square - 2.0 * cosine * forward, vec3(1.5));
    let sides = 3.0 / (8.0 * PI) * (1.0 + cosine * cosine);
    return sides * (1.0 - square) / ((2.0 + square) * ahead);
}

fn density(part: Part, altitude: f32) -> f32 {
    if part.half > 0.0 {
        return max(1.0 - abs(altitude - part.middle) / part.half, 0.0);
    }
    return exp(-altitude / part.middle);
}

/// The fewest steps along a line of sight, and the most.
const STEPS: vec2<f32> = vec2(3.0, 8.0);

/// Adds up the light between two places on a line of sight through one atmosphere:
/// `march` in `tables.rs`. `chance` is a number from 0 to 1, different for neighboring
/// points of the picture. It moves the borders between the steps, so that nobody sees them.
fn march(
    i: u32,
    direction: vec3<f32>,
    begin: f32,
    end: f32,
    chance: f32,
) -> Veil {
    let radius = airs[i].radius;
    let center = airs[i].center;
    let top = airs[i].top;
    let to_sun = airs[i].to_sun;
    let parts = airs[i].parts;
    // The place where the line comes nearest to the center.
    let nearest = dot(center, direction);
    let altitude = select(airs[i].altitude, top, begin > 0.0);
    let from_center = radius + altitude;
    let up = (begin - nearest) / from_center;
    let ahead = dot(to_sun, direction);
    let sun_up = (begin * ahead - dot(center, to_sun)) / from_center;
    let phases = array(
        phase(parts[0].forward, ahead),
        phase(parts[1].forward, ahead),
        phase(parts[2].forward, ahead),
    );
    let all = end - begin;
    // Without the square of the radius, in which the small altitude would drown.
    let above = altitude * (2.0 * radius + altitude);
    // Short steps where the air is thick: around the lowest place of the line.
    let lowest = clamp(-from_center * up, 0.0, all);
    let before = sqrt(lowest);
    let roots = before + sqrt(all - lowest);
    // On a short way the air is everywhere the same. A line that comes down and goes up
    // again gets up to twice as many steps.
    let few = clamp(20.0 * sqrt(all / top), STEPS.x, STEPS.y);
    let steps = ceil(few * roots * roots / all);
    let is_shaded = airs[i].shades[0].w > 0.0;

    var light = vec3(0.0);
    var left = vec3(1.0);
    var begin_root = -before;
    var begin_way = 0.0;
    for (var step = 1.0; step <= steps + 1.0; step += 1.0) {
        let end_root = clamp((step - chance) / steps, 0.0, 1.0) * roots - before;
        let end_way = lowest + end_root * abs(end_root);
        let middle = 0.5 * (begin_root + end_root);
        let way = lowest + middle * abs(middle);
        let square = above + way * (2.0 * from_center * up + way);
        let high = square / (sqrt(radius * radius + square) + radius);
        let sun_here = (from_center * sun_up + way * ahead) / (radius + high);

        var direct = sunlight(i, high, sun_here);
        if is_shaded {
            direct *= uncovered(i, (begin + way) * direction - center);
        }
        let echo = glow(2 * i, high, top, sun_here);
        var lost = vec3(1e-20);
        var source = vec3(0.0);
        for (var part = 0; part < 3; part++) {
            let dense = density(parts[part], high);
            lost += dense * parts[part].extinction;
            source += dense * parts[part].scattering * (direct * phases[part] + echo);
        }
        let through = exp(-lost * (end_way - begin_way));
        light += left * source * (1.0 - through) / lost;
        left *= through;
        begin_root = end_root;
        begin_way = end_way;
    }
    return Veil(light * airs[i].illuminance, left);
}
```

It takes 8 steps from the ground into space, and only 3 to a tree nearby. The steps are short where
the air is thick. That is at the lowest place of the line, and a line from space that only grazes
the Earth has it in its middle. Such a line comes down and goes up again, and gets up to twice as
many steps. With so few steps one could see where they begin, as rings in the sky. So every point of
the picture moves the borders between them a little, by `chance`. Chapter 13 of Volume 4 measures
how exact this is.

## Everything is in the air

Where does this shader run? Bevy has a finished atmosphere, also after Hillaire's paper. It knows
one planet, and it adds the air when the picture is finished. We have several planets with air, and
rings, stars and moons behind it. So we do it differently: *every surface asks the air itself*.

```rust
/// What all atmospheres put between the camera and a place in the scene.
///
/// The shell of a planet adds the light of the air in front of everything that is
/// behind the shell. So such a place loses light here, but gets none.
fn veil(place: vec3<f32>, point: vec2<f32>) -> Veil {
    let distance = length(place);
    let direction = place / distance;
    var all = Veil(vec3(0.0), vec3(1.0));
    for (var i = 0u; i < arrayLength(&airs); i++) {
        let ways = inside(i, direction);
        if ways.y <= ways.x || distance <= ways.x {
            continue;
        }
        if distance >= ways.y {
            all.left *= left_behind(i, direction, ways.x);
        } else {
            let one = march(i, direction, ways.x, distance, chance_at(point));
            all.light += one.light;
            all.left *= one.left;
        }
    }
    return all;
}

/// A light for the picture. What is too bright for it becomes white, and not yellow, as
/// on a film.
fn on_film(light: vec3<f32>) -> vec3<f32> {
    /// Up to here nothing changes.
    const FAITHFUL: f32 = 0.7;
    let color = light * view.exposure;
    let peak = max(color.r, max(color.g, color.b));
    if peak <= FAITHFUL {
        return color;
    }
    let rest = 1.0 - FAITHFUL;
    let bright = 1.0 - rest * rest / (peak - FAITHFUL + rest);
    let faded = (peak - bright) / (peak - bright + 6.0);
    return mix(color * bright / peak, vec3(bright), faded);
}

/// The colors of a surface as the camera sees them through the air.
fn seen(color: vec3<f32>, place: vec3<f32>, point: vec2<f32>) -> vec3<f32> {
    let way = place - view.world_position;
    let veil = veil(way, point);
    let light = color * veil.left + on_film(veil.light);
    let mist = mist(normalize(way), length(way));
    return light * (1.0 - mist.a) + mist.rgb;
}
```

The lines with `mist` are for a flight through a cloud, which has to wait for the next chapter.

A piece of ground, a hangar, the Moon and a star all call the same function. It returns two things:
the part of the light that is left, and the light that comes from the air in between. A house at 20
kilometers fades into the haze like the land around it. The setting Moon becomes red like the
setting Sun.

Only the empty sky has no surface that could ask. For it there is a **shell**, a ball around the air
of which we draw the far side:

```rust
/// The shell is the far side of a ball around the air. Only what is behind it is space.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let direction = normalize(in.world_position.xyz - view.world_position);
    let ways = inside(index, direction);
    if ways.y <= ways.x {
        discard;
    }
    let veil = march(index, direction, ways.x, ways.y, chance_at(in.position.xy));
    let mist = mist(direction, ways.y);
    // Without mist the opacity is 0: the light is added to that of the stars.
    return vec4(on_film(veil.light) * (1.0 - mist.a) + mist.rgb, mist.a);
}
```

Its light is added to what is there, to the black space, the stars and the Moon by day. This is why
the far side is the right one. The shell has to be behind the ground, the clouds and the ships, but
in front of everything else in the universe.

For the ships and the buildings, Chapter 12 and Volume 2 use a material of Bevy. It has a door for
such cases: an `ExtendedMaterial` is a finished material and something of our own.

```rust
/// One of Bevy's materials with the air in front of it: that of ships and buildings.
pub type Coat = ExtendedMaterial<StandardMaterial, InAir>;

/// The air in front of a surface, and the lights of ships.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct InAir {
    #[storage(100, read_only)]
    airs: Handle<ShaderBuffer>,
    #[texture(101, dimension = "2d_array")]
    rays: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    glows: Handle<Image>,
    #[storage(104, read_only)]
    beams: Handle<ShaderBuffer>,
}

impl MaterialExtension for InAir {
    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/in_air.wesl".into()
    }
}

impl Airs {
    /// Puts the air in front of a material.
    pub(crate) fn before(&self, base: StandardMaterial) -> Coat {
        let Self {
            airs,
            rays,
            glows,
            beams,
        } = self.clone();
        Coat {
            base,
            extension: InAir {
                airs,
                rays,
                glows,
                beams,
            },
        }
    }
}
```

(`beams` are the landing lights of ships. They come through the same door in Volume 4, Chapter 1.)

There are no special cases for the ground, for a cockpit at 20 kilometers or for an orbit. The line
of sight begins at the camera, or where it enters the air. That is the whole difference, and on the
way up nothing jumps.

![From 358 kilometers. The blue over the ocean is the same light that makes the sky blue, seen from above. At the edge the line of sight goes the longest way through the air. The clouds belong to the next chapter.](../images/screens/ch14-orbit.png)

## What the light falls on

The Sun's light on the ground is now `rays` times the light in space. In the evening it becomes red
by itself. A mountain peak has thinner air above it and a lower horizon, so it is still in the light
when the valley is not.

And there is a second light. Without air, the shaded side of a mountain is black, as on the Moon.
Here the whole sky shines on it:

![Mount Everest in the morning, with the Sun in the east, 38 degrees high. The slopes in the shadow are blue, because only the sky shines on them.](../images/screens/ch14-himalaya.png)

```text
the light on level ground, in lux
               Earth                 Mars
elevation     Sun      sky        Sun      sky
    90°    112679   9297.3      39844  13099.7
    60°     95473   9253.7      32726  12505.6
    30°     48994   7788.9      14200   8564.5
    10°     10516   5005.1       1576   3364.2
     5°      2955   3399.3        224   1832.9
     0°         0   1033.5          0    609.0
  -0.8°         0    698.6          0    478.1
    -2°         0    344.0          0    322.3
    -4°         0     68.9          0    149.6
    -6°         0      9.7          0     60.5
```

At noon the sky gives a twelfth of the Sun's light. At 5 degrees it gives more than the Sun, and
that is why evening shadows are so soft. On Mars, with its dust, the sky around a high Sun is
brighter than on the Earth, although the Sun is weaker.

A ship gets both lights, too. It has one lamp for the Sun, with the color that `rays` gives for its
place, and an even light for the sky and the ground around it.

> [!IMPORTANT]
> **Whose sunset is it?** Bevy computes the color of a lamp for *each* surface as if it were in the
> one atmosphere. In our first experiments with it, the Moon turned dark red as soon as the Sun set
> on the Earth. But the light on the Moon has not come through the air of the Earth. Here each body
> asks its own air, and a body without air asks nobody. There is one exception, when the Earth is
> really in between: an eclipse. It has the next chapter.

## The camera

At noon we have 122,000 lux, at the end of the evening ten. No picture can show both with the same
exposure. Our eyes adapt over a wide range, and we hardly notice it. The camera does the same, but
not completely. If it did, there would be no night:

```rust
/// Opens or closes the camera until a white surface that faces the Sun here is just
/// white in the picture.
///
/// In the evening the camera opens as our eyes do: by far not enough to make the night as
/// bright as the day.
fn expose(
    eye: Res<Eye>,
    stars: Query<&State, (With<Celestial>, Without<Orbits>)>,
    daylights: Daylights,
    shutter: Res<Shutter>,
    mut camera: Single<&mut Exposure, With<Camera3d>>,
) {
    /// By how many steps the camera opens when there is only half of the light.
    const ADAPTION: f64 = 0.4;
    /// By how many steps it opens because meadows are darker than paper.
    const GREENER: f64 = 0.5;
    /// The part of the sunlight below which it opens no further.
    const DARKEST: f64 = 1e-4;
    let Some(sun) = stars.iter().next() else {
        return;
    };
    let away = sun.position - eye.0;
    let to_sun = away.normalize_or(DVec3::X);
    let light = daylights.at(eye.0, to_sun);
    let up = light.up.dot(to_sun);
    let here = brightness(light.sky + light.ray * up.max(0.0)).clamp(DARKEST, 1.0);
    // High above the ground there is always some sunlit land or cloud in view. Deep in
    // the air there is more gray and green to see than white.
    let steps = (GREENER - ADAPTION * here.log2()) * light.depth;
    let steps = steps + shutter.0;
    camera.ev100 = exposure_value(illuminance(away.length())) - steps as f32;
}

/// The exposure value with which a white surface in this light, in lux, becomes white.
fn exposure_value(illuminance: f64) -> f32 {
    // White paper sends the light back in all directions: one part in π to the camera.
    let luminance = illuminance / PI;
    // Bevy divides by 1.2 · 2^EV.
    (luminance / 1.2).log2() as f32
}
```

For every halving of the light it opens by 0.4 steps, and a step doubles the brightness of the
picture. High above the ground it does not adapt, because from there you see the bright side of the
planet, too. Lamps, windows and the lights of cities are drawn as bright as before. The number in
`shutter` comes from the option `--exposure`, for those who want to decide themselves.

The stars were always too bright, on purpose (Volume 1, Chapter 21). In a real blue sky they are
still there, but the sky outshines them. So they have to go before the picture itself becomes
bright:

```rust
/// Lets the stars fade in the light of the sky, long before the sky itself is bright.
fn fade(
    eye: Res<Eye>,
    suns: Query<&State, (With<Celestial>, Without<Orbits>)>,
    daylights: Daylights,
    stars: Single<&MeshMaterial3d<StarMaterial>, With<Stars>>,
    mut materials: ResMut<Assets<StarMaterial>>,
) {
    /// In a sky like this, in candela per square meter, half of their light is lost for
    /// us.
    const HALF: f64 = 0.01;
    let Some(sun) = suns.iter().next() else {
        return;
    };
    let away = sun.position - eye.0;
    let sky = daylights.at(eye.0, away.normalize_or(DVec3::X)).sky;
    let luminance = brightness(sky) * illuminance(away.length()) / PI;
    let visible = (1.0 / (1.0 + luminance / HALF)) as f32;
    let is_other = |stars: &StarMaterial| (stars.visible - visible).abs() > 1e-3;
    if materials.get(*stars).is_some_and(is_other)
        && let Some(mut stars) = materials.get_mut(*stars)
    {
        stars.visible = visible;
    }
}
```

## In Orbiter

The planet file of the original describes colors and not physics: a base color, a color and an
extent for the haze on the horizon, a density for the fog. Its authors tuned them by eye. The
graphics client blends them over the ground and the horizon. That is fast, and it looked good on the
graphics cards of its time.

> [!NOTE]
> **Different from the original.** We do not read `AtmColor0`, `AtmHazeColor`, `AtmFogParam` and
> their relatives. An atmosphere needs only its pressure, its density and its gas constant, which
> the flight in the air needs anyway. A planet by somebody else gets a sky without any color in its
> file. It is the sky of clean gas, because nothing in the file says what floats in it.

## At work

The last part of the program looks at the sky near the Sun and straight up. The numbers are red,
green and blue, and 1 is a white paper in the Sun:

```text
the sky, if white paper in the Sun is 1
                    toward the Sun, 10° high     straight up
Earth, Sun at 60°    0.0854  0.1468  0.2589    0.0324  0.0513  0.1024
Earth, Sun at 5°     0.7646  0.4365  0.2100    0.0072  0.0114  0.0224
Earth, Sun at 0°     0.1146  0.0414  0.0268    0.0036  0.0037  0.0065
Mars, Sun at 60°     0.3528  0.2222  0.1231    0.2832  0.2113  0.1318
Mars, Sun at 5°      0.5627  0.7664  1.2342    0.0164  0.0108  0.0067
Mars, Sun at 0°      0.1771  0.2214  0.2729    0.0061  0.0041  0.0025
```

Read the lines for a Sun at 5 degrees. On the Earth the sky below the Sun is 0.76 in red and 0.21 in
blue, and high up it is blue all the same. On Mars near the Sun it is 0.56 in red and 1.23 in blue,
and high up it is brown.

![Sunrise at the base Olympus on Mars. The dust sends blue light almost straight on, so it stays around the Sun.](../images/screens/ch14-mars.png)

Try it: load a scenario on the ground, choose the ground camera, and let the time run a hundred
times as fast.

## How we know

**The molecules.** Barry Bodhaine and others published in 1999 how much a molecule of air scatters.
Our three areas agree with their table within 0.2 percent. The whole column of air above the ground
agrees within half a percent.

**The light meter.** On a clear day with a high Sun, one measures about 100,000 lux in the sunlight
and 10,000 to 20,000 in the shade under a blue sky. At sunset, when the last piece of the Sun
disappears, 300 to 400 lux are left, and 3.4 when its center is 6 degrees below the horizon. Then
the evening is officially over, and one needs a lamp. The program says 95,000 and 9,300 for a high
Sun, 700 for the sunset, which is the line at −0.8 degrees, and 9.7 at the end. The day is right.
The evening is too bright, by a factor that grows from two to three. Between noon and the end of the
evening the light changes by a factor of more than 10,000, so the picture is not wrong, but the
numbers are.

**The graphics card.** The shader is written a second time, in another language and with 7 digits.
So we photographed the sky in four directions, at noon, in the evening and after sunset, and
compared the point in the middle of the picture with `Sky::veil`. The colors agree within 2 percent,
which is what the smaller number of steps costs.

**Energy.** A test takes everything away that swallows light, and makes the ground white. Then light
can only leave into space. On the ground arrives what came from the Sun, and in addition what went
up from the white ground and was turned back by the air. If the sum were much less than the light
that came, we would have lost some, and if it were much more, our air would shine by itself. The
test allows 0.9 to 1.3 of it, because the trick with the series is not exact.

## What it leaves out

- **Venus.** Its air is so thick that no ray gets through. Light seeps down from place to place, and
  after a hundred turns `echoes` no longer helps: it asks what is near, and near the ground of Venus
  nothing has any light. The program draws Venus without air.
- **The large planets.** Their pictures show clouds, and there is no ground below them.
- **Bending.** Air bends light a little. On the Earth the Sun stands half a degree too high at
  sunset, and it looks flat. We draw it where it is.
- **Weather.** One haze for all days and places. Clouds come in the next chapter.
- **Shadows in the air.** A mountain at sunset throws its shadow through the haze. Only the planet
  itself and other bodies do this here.

## Summary

- Molecules scatter blue light almost six times as much as red light. How much follows from the
  refractive index of the gas.
- Haze and dust scatter forward, and in their own colors. Mars has a brown sky and a blue sunset
  because of its dust.
- What is left of light is $e^{-\tau}$, and the optical depth $\tau$ adds up what is lost on the
  way.
- The color of the sky is a sum along the line of sight. Light with more than one turn is a
  geometric series.
- Everything that depends on two numbers belongs in a table. The columns are close together where
  the values change fast.
- Every surface asks the air in front of it. So one function draws the sky, the haze and the edge of
  a planet, from every height.

## Exercises

**1.** On a clear day you see a dark mountain until its contrast against the sky has fallen to 2
percent. How far is that on the ground, for the three colors? And how far without haze, and with ten
times as much?
*Hint:* on level ground $\beta$ is the same everywhere, and $e^{-\beta d} = 0.02$.

**2.** Compare the light of the Sun at an elevation of 2 degrees for three people: at the sea, on
Mount Everest, and in an airliner at 11 kilometers. For whom is it orange?
*Hint:* `Mixture::left` with three altitudes.

**3.** On a ship in an orbit at 400 kilometers the Sun rises almost sixteen times a day. For how
long is its light colored?
*Hint:* the ray to the Sun touches a sphere with the radius $R + h_0$. How fast does its lowest
point rise?

**4.** Give the Earth five times and twenty times as much air. What color is the sky at noon?
*Hint:* there are two effects. More light is scattered, and more is lost on the way.

**5.** High above you, the sky is still blue when the Sun is 4 degrees below the horizon. Take the
ozone away and look again.
*Hint:* set the absorption of the third `Part` to zero before you compute the tables.
