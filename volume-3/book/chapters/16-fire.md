# Chapter 16 · Fire

An engine in space is a disappointment. There is a pale, wide veil, hardly visible in front of a
bright planet, and no sound. On the ground the same engine makes a white column that one can see
from the next town. The engine does not do anything different there. The difference is the air.

Fire does not change where a ship goes. The computer could leave it out, and every orbit in this
book would stay the same. But it tells the eye that the engine runs, how strongly, and in which
direction. Without it nobody would believe the instruments. And once in every flight, on the way
home, there is fire that no engine makes.

**In this chapter you will learn:**

- how the original describes a stream of smoke with a handful of numbers
- how a flame and a trail differ, and why one of them exists only in air
- how thin puffs add up to a thick trail, and what happens if there are too few
- when a ship starts to glow, and why its speed counts more than the air
- how to draw smoke and glowing gas that have no surface

![A Delta-glider at an altitude of 30 kilometers, with both main engines at full thrust.](../images/screens/ch16-climb.png)

## A stream of puffs

Smoke has no surface and no shape. A simulator cannot store it as a model. The usual trick is as old
as computer graphics itself: make many small round pictures, let each of them fly, grow and
disappear, and hope that the eye sees one cloud. Such a picture is called a **particle**. We say *puff*.

Each puff is born at the nozzle. It has the speed of the ship plus the speed of the stream, and then
the air stops it. The slower it is, the less the air slows it down. This is the simplest law that
one can write, and its solution is an exponential function:

$$
\mathbf{v}(t) = \mathbf{v}_0\thinspace  e^{-kt}, \qquad
\mathbf{x}(t) = \mathbf{x}_0 + \mathbf{v}_0\thinspace \frac{1 - e^{-kt}}{k}.
$$

Here $\mathbf{v}_0$ is the velocity *against the air* at the beginning. The puff grows with a
constant rate and becomes fainter until its life ends. A ship describes all this with a record. In
the original it is `PARTICLESTREAMSPEC`, with 16 values. Ours needs ten, because a mapping and its
limits belong together:

```rust
/// What the puffs of a jet are like. C++: `PARTICLESTREAMSPEC`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puffs {
    /// How large a new puff is, in meters. C++: `srcsize`.
    pub size: f64,
    /// How many begin in a second. C++: `srcrate`.
    pub rate: f64,
    /// How fast they leave the ship, in m/s. C++: `v0`.
    pub speed: f64,
    /// How much their speeds differ, as a part of `speed`. C++: `srcspread`.
    pub spread: f64,
    /// How long one lasts, in seconds. C++: `lifetime`.
    pub life: f64,
    /// By how much it grows in a second, in meters. C++: `growthrate`.
    pub growth: f64,
    /// How the air slows it down: the part of its speed that it loses in a second, at
    /// the beginning. C++: `atmslowdown`.
    pub slowdown: f64,
    /// Whether it glows. Otherwise it is lit by the Sun. C++: `ltype`.
    pub glows: bool,
    /// The opacity for the thrust, as a part of the largest thrust.
    pub by_level: Scale,
    /// The opacity for the density of the air, in kg/m³.
    pub by_air: Scale,
}

impl Puffs {
    /// How opaque a new puff is.
    pub fn opacity(&self, level: f64, density: f64) -> f64 {
        self.by_level.of(level) * self.by_air.of(density)
    }

    /// How opaque it still is at an age, as a part of its first opacity.
    pub fn fade(&self, age: f64) -> f64 {
        (1.0 - age / self.life).clamp(0.0, 1.0)
    }

    /// How large it is at an age.
    pub fn diameter(&self, age: f64) -> f64 {
        self.size + self.growth * age
    }

    /// How far a puff gets that begins with this velocity against the air.
    pub fn drift(&self, velocity: DVec3, age: f64) -> DVec3 {
        if self.slowdown == 0.0 {
            return velocity * age;
        }
        velocity * -(-self.slowdown * age).exp_m1() / self.slowdown
    }
}
```

The Delta-glider has two such streams behind each of its main engines, and these are the numbers
that Martin Schweiger gave them:

| Value | Trail | Fire |
|---|---|---|
| size at the nozzle | 8 m | 2 m |
| puffs per second | 4 | 13 |
| speed | 150 m/s | 150 m/s |
| spread of the speeds | 0.25 | 0.1 |
| life | 3 s | 0.2 s |
| growth | 4 m/s | 16 m/s |
| slowdown $k$ | 2 per second | 1 per second |
| light | lit by the Sun | glows |

What happens to a puff of the trail when the ship flies at 200 meters per second?

```text
a puff that leaves the glider at 200 m/s
   age    speed   behind the ship   diameter   opacity of the trail
  0.0 s   50 m/s             0 m          8 m           0.71
  0.5 s   18 m/s            84 m         10 m           0.59
  1.0 s    7 m/s           178 m         12 m           0.47
  1.5 s    2 m/s           276 m         14 m           0.35
  2.0 s    1 m/s           375 m         16 m           0.24
  2.5 s    0 m/s           475 m         18 m           0.12
  3.0 s    0 m/s           575 m         20 m           0.00
```

The engine blows it out backward with 150 meters per second, and so it still flies forward, with 50.
After a second it stands still. The ship leaves it behind, half a kilometer in three seconds.

## Pearls on a string

There is a problem in the first table, in its second line. Four puffs per second behind a ship that
flies at 200 meters per second are 50 meters apart, and each is 8 meters large. This is no trail. It
is a string of pearls.

![The trail of a Delta-glider that flies at 200 meters per second, to scale. With four puffs per second there are holes. With a hundred it is one trail.](../images/ch16-exhaust.svg)

At low speeds nobody notices. At 1,600 meters per second the pearls are 400 meters apart.

More puffs would fill the holes. But 25 times as many puffs also hide much more of what is behind
them, and a light haze would become a white wall. So we have to say more exactly what the opacity
belongs to. In the original it belongs to a puff. Here it belongs to the *trail*. If $n$ puffs lie
over a place and each lets the part $1-a$ of the light through, all together let $(1-a)^n$ through.
For a trail with the opacity $A$, each of them needs

$$
a = 1 - (1 - A)^{1/n}.
$$

The number $n$ is the diameter of a puff divided by the distance to the next one:

```rust
/// How to make a trail without holes from puffs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trail {
    /// How many puffs begin in a second.
    pub rate: f64,
    /// How far one is behind the other, in meters.
    pub spacing: f64,
}

impl Trail {
    /// The trail behind a ship with this speed against the air.
    // DIVERGES: the original always makes `rate` puffs per second. At 200 m/s there are
    // holes of 40 meters between them.
    pub fn new(puffs: &Puffs, speed: f64) -> Self {
        /// How many puffs lie over each other at the beginning.
        const LAYERS: f64 = 4.0;
        /// No trail has more puffs than this.
        const MOST: f64 = 900.0;
        let fastest = speed.max(puffs.speed);
        let dense = LAYERS * fastest / puffs.size;
        let rate = dense.min(MOST / puffs.life).max(puffs.rate);
        Self {
            rate,
            spacing: fastest / rate,
        }
    }

    /// How opaque a single puff has to be, so that all puffs over a place are together as
    /// opaque as they shall be.
    pub fn share(&self, opacity: f64, diameter: f64) -> f64 {
        1.0 - (1.0 - opacity).powf((self.spacing / diameter).min(1.0))
    }
}
```

```text
how many puffs a trail needs
              original                 here
     speed    a puff every     every   per second   alive   opacity of one
     0 m/s           38 m       2.0 m        75        225        0.26
   100 m/s           38 m       2.0 m        75        225        0.26
   200 m/s           50 m       2.0 m       100        300        0.26
   400 m/s          100 m       2.0 m       200        600        0.26
   800 m/s          200 m       2.7 m       300        900        0.34
  1600 m/s          400 m       5.3 m       300        900        0.56
  Delta-glider: 8 jets, 1220 puffs with all engines at 200 m/s
  ShuttlePB: 6 jets, 560 puffs with all engines at 200 m/s
```

Up to 600 meters per second there is a puff every two meters. Above that the limit of 900 puffs
stops us, and the trail becomes a little coarser. In the example a single puff has an opacity of
0.26, and four of them, one behind the other, have the 0.71 that the trail shall have.

The word "every" hides the last trick. A picture is drawn 60 times per second, and in that time the
ship flies three meters. If all new puffs began where the ship is at that moment, there would be
pearls again. So every puff has its own birthday, and it begins where the ship *was* then:

```rust
while *next <= now {
    let mixed = direction + kind.spread * dice.vector();
    puffs.push(Puff {
        kind,
        trail,
        opacity,
        planet: ship.orbits.0,
        born: *next,
        place: place + from - velocity * (now - *next),
        velocity: velocity + kind.speed * (to_ground * mixed),
        room: height + from.dot(up),
        aside: up.cross(dice.vector()).normalize_or_zero(),
        light,
        looks: dice.roll(),
    });
    *next += 1.0 / trail.rate;
}
```

This also works if the time runs ten times as fast. The numbers of `dice` look like chance, but they
are the same in every run, so that a picture for this book can be taken twice.

## How thick

An engine at half thrust makes a thinner trail, and in thin air there is none. For both the original
has the same kind of rule: a number goes in, and an opacity from 0 to 1 comes out.

```rust
/// How a number becomes an opacity. C++: `LEVELMAP` and `ATMSMAP`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// Always opaque.
    Flat,
    /// From nothing to everything on a straight line between two numbers.
    Linear([f64; 2]),
    /// The square root of the same.
    Root([f64; 2]),
    /// Every factor of ten counts the same.
    Logarithm([f64; 2]),
}

impl Scale {
    /// The opacity for a number.
    pub fn of(self, number: f64) -> f64 {
        let between = |[least, most]: [f64; 2], number: f64| {
            ((number - least) / (most - least)).clamp(0.0, 1.0)
        };
        match self {
            Self::Flat => 1.0,
            Self::Linear(ends) => between(ends, number),
            Self::Root(ends) => between(ends, number).sqrt(),
            Self::Logarithm(ends) if number > 0.0 => {
                between(ends.map(f64::ln), number.ln())
            }
            Self::Logarithm(_) => 0.0,
        }
    }
}
```

For the thrust, the glider uses the square root. An engine at a tenth of its thrust still has a
third of the opacity. For the air it uses the logarithm of the density $\varrho$:

$$
\text{opacity} = \frac{\ln(\varrho/\varrho_\text{min})}{\ln(\varrho_\text{max}/\varrho_\text{min})}.
$$

![The opacity for the density of the air, from 0.0001 to 1 kilogram per cubic meter. The logarithmic rule keeps the trail up to almost 70 kilometers.](../images/ch16-opacity.svg)

Density falls by the same factor every few kilometers (Chapter 1), so its logarithm falls on a
straight line. The trail becomes thinner with every kilometer, and at 69 it has gone. In space there
are no trails, and no line of the program says so.

```text
the opacity of new puffs behind a Delta-glider
                          trail with             fire with
  altitude    density   full   half   10 %     full   10 % thrust
      0 km     1.23e0   0.71   0.50   0.22     1.00   0.32
      5 km    7.36e-1   0.68   0.48   0.22     1.00   0.32
     10 km    4.14e-1   0.64   0.45   0.20     1.00   0.32
     20 km    8.89e-2   0.52   0.37   0.16     0.99   0.31
     30 km    1.84e-2   0.40   0.28   0.13     0.82   0.26
     40 km    4.00e-3   0.28   0.20   0.09     0.65   0.21
     50 km    1.03e-3   0.18   0.13   0.06     0.50   0.16
     60 km    3.10e-4   0.09   0.06   0.03     0.37   0.12
     70 km    8.28e-5   0.00   0.00   0.00     0.23   0.07
     80 km    1.85e-5   0.00   0.00   0.00     0.07   0.02
```

At full thrust and in the densest air the opacity is only 0.71. The scale for the thrust goes from 0
to 2, and full thrust is 1. The square root of one half is what remains.

A white trail in reality is mostly water. The gas of the engine contains steam, and in cold air it
condenses. Whether it does and for how long depends on temperature and humidity. That is why some
airliners draw lines across the whole sky and others draw none. Our rule knows nothing about this.
It is a picture of a trail and not its physics.

## The flame

What is left in space is the flame, the gas itself while it is still hot. In the original it is a
picture, stretched to the size that the ship asks for:

```rust
/// The fire behind an engine. C++: `EXHAUSTSPEC`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flame {
    /// The engine, as an index.
    pub thruster: usize,
    /// Where it begins, in the axes of the ship.
    pub place: DVec3,
    /// Where the fire goes. This is against the force on the ship.
    pub direction: DVec3,
    /// How long it is at full thrust, in meters. C++: `lsize`.
    pub length: f64,
    /// How wide it is, in meters. C++: `wsize`.
    pub width: f64,
    /// How much it flickers, from 0 to 1. C++: `modulate`.
    pub flicker: f64,
}

/// Puffs that an engine blows out one after the other. C++: the arguments of
/// `VESSEL::AddExhaustStream`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jet {
    /// The engine, as an index.
    pub thruster: usize,
    /// Where the puffs begin.
    pub place: DVec3,
    /// Where they go.
    pub direction: DVec3,
    /// What they are like.
    pub puffs: Puffs,
}
```

Every ship file can have such flames, and the smallest jet for turning has one, too. We keep the
numbers. But we do not stretch a picture. We ask the air how the flame looks.

The gas leaves the nozzle with some pressure of its own. If the air outside has the same pressure,
the jet goes on as a narrow column. If there is no air, nothing holds it together, and it spreads in
all directions that the nozzle allows. And if the air presses *more* than the gas, it squeezes the
jet, the jet springs back, and is squeezed again. The result is a row of bright knots, the **shock
diamonds** that one sees behind fighter planes:

```rust
/// How the gas behind a nozzle looks. The original always shows the same picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plume {
    /// By how many meters its radius grows on a meter of its way.
    pub widening: f64,
    /// How clear the bright knots in it are, from 0 to 1.
    pub knots: f64,
}

impl Plume {
    /// The gas in air of this pressure, in pascals.
    ///
    /// It leaves the nozzle with a pressure of its own. Thin air does not hold it
    /// together. Thick air presses it back again and again.
    pub fn at(pressure: f64) -> Self {
        /// The angle of a jet in dense air, and in space, as a slope.
        const SLOPES: [f64; 2] = [0.04, 0.4];
        /// The pressure of the gas at the end of the nozzle, in pascals.
        const OWN: f64 = 1e4;
        let outside = pressure / (pressure + OWN);
        Self {
            widening: SLOPES[1] + (SLOPES[0] - SLOPES[1]) * outside,
            knots: outside.powi(2),
        }
    }
}
```

```text
a flame in the air
  altitude     pressure   half angle   knots
      0 km    101325 Pa          4°     0.83
     10 km     26500 Pa          8°     0.53
     20 km      5529 Pa         15°     0.13
     30 km      1197 Pa         20°     0.01
     40 km       287 Pa         21°     0.00
     50 km        80 Pa         22°     0.00
     80 km         1 Pa         22°     0.00
```

The two angles and the pressure of 0.1 bar are chosen by eye. In a real engine this pressure follows
from the size of the nozzle. But the way the flame depends on the air is right, and the pilot can
see it: during the climb the flame opens like a flower.

![The same engines in an orbit. There is no trail. The gas spreads and becomes thin after a few meters.](../images/screens/ch16-space.png)

## When a ship glows

A ship that comes home from an orbit is in front of a wall of air that cannot get out of its way in
time. In Chapter 6 we computed the heat that arrives at the nose. For the eye, the question is a
different one: how much power does the air deliver at all? On every square meter in its way arrives
the mass $\varrho v$ per second, and each kilogram has the energy $\frac{1}{2}v^2$:

$$
P = \frac{1}{2}\varrho v^3.
$$

It is the dynamic pressure times the speed. The original draws flames around a ship if $P$ is above
60 megawatts per square meter, and a trail of glowing puffs above 200. A ship can set other numbers,
but none of ours does. Let us see who gets there:

![The power of the air during three entries, from right to left. No ship from a low orbit that has wings reaches the limit of the original.](../images/ch16-plasma.svg)

```text
the power of the air
                                 most        at               glow   seconds
                                MW/m²   altitude    speed   0 to 1   glow  original
  a glider from a low orbit       23.5      61 km  5545 m/s     0.77   1023         0
  a capsule from there, 1°       110.1      43 km  4438 m/s     1.00    264        80
  a capsule from there, 3°       167.9      43 km  5132 m/s     1.00    144        74
  a capsule from the Moon, 5.6°  178.4      57 km  9270 m/s     1.00    213       164
  an airliner                      2.9      11 km   250 m/s     0.00      0         0
  a jet at Mach 2                 12.5      18 km   590 m/s     0.00      0         0
  a jet at Mach 2 near the sea   192.6       0 km   680 m/s     0.00      0         0
```

This is a surprise in two ways. A glider from a low orbit never sees flames, although the crews of
the Space Shuttle flew home for a quarter of an hour in an orange light. And a jet that flies at
twice the speed of sound close to the sea would be on fire. Its power is as high as that of a
capsule from the Moon, because the air down there is so dense.

But a jet does not glow, and the reason is not its power. It is the *energy of a single molecule*.
If air is stopped, all of its motion becomes heat. It becomes warmer by

$$
\Delta T = \frac{v^2}{2c_p},
$$

with the 1,005 joules that one kilogram of air needs for a kelvin. The density is not in this
formula. More air means more hot gas, but not hotter gas:

```text
air that is stopped
     250 m/s      31 K warmer
     680 m/s     230 K warmer
    2000 m/s    1990 K warmer
    4000 m/s    7960 K warmer
    7800 m/s   30269 K warmer
   11000 m/s   60199 K warmer
```

At Mach 2, air becomes as hot as an oven. It does not glow at all. From some thousand degrees on it
does. In reality it does not get as hot as in the last lines, because from 2,500 degrees on the
energy also breaks molecules into atoms, and later tears electrons away. But the order is right: a
ship from an orbit has more than enough, and no airplane has.

So our rule has two conditions. There must be enough power, and the ship must be fast:

```rust
/// The power that the air delivers to every square meter that is in its way, in W/m².
pub fn friction(density: f64, speed: f64) -> f64 {
    0.5 * density * speed.powi(3)
}

/// The glow around a ship that is too fast for the air. C++: `ReentryRenderSpec`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plasma {
    /// The power of the air from which on there are flames, in W/m². C++: `plimit`.
    pub limit: f64,
    /// The length and the width of the flames, in sizes of the ship.
    pub length: f64,
    /// See `length`.
    pub width: f64,
}

impl Default for Plasma {
    fn default() -> Self {
        Self {
            limit: 6e7,
            length: 9.0,
            width: 2.0,
        }
    }
}

impl Plasma {
    /// How strong the glow is at a density and a speed, from 0 to 1.
    // DIVERGES: the original draws flames above `limit` and nothing below. No ship with
    // wings that comes home from a low orbit reaches it, but every fast jet near the
    // ground does. Here the glow begins at a sixtieth, and only air that a shock heats
    // to some thousand degrees can glow.
    pub fn strength(&self, density: f64, speed: f64) -> f64 {
        let power = Scale::Logarithm([self.limit / 60.0, self.limit]);
        let hot = Scale::Linear([2e3, 4e3]);
        power.of(friction(density, speed)) * hot.of(speed)
    }

    /// The glowing trail behind a ship of this size. Its opacity depends on the power and
    /// not on the density. C++: `Vessel::SetDefaultReentryStream`.
    pub fn trail(size: f64) -> Puffs {
        Puffs {
            size: 1.5 * size,
            rate: 15.0,
            speed: 0.0,
            spread: 0.01,
            life: 0.5,
            growth: 3.0,
            slowdown: 3.0,
            glows: true,
            by_level: Scale::Flat,
            by_air: Scale::Logarithm([2e8, 1e11]),
        }
    }
}
```

The glow begins at a sixtieth of the original's limit and is full where the original begins. With it
the glider glows for 17 minutes, and a capsule that comes from the same orbit for two to four. The
jet stays dark.

![The Delta-glider of Chapter 6 on its way to Florida, at an altitude of 70 kilometers.](../images/screens/ch16-entry.png)

## Drawing without a surface

### Puffs

A puff is a flat square that always looks at the camera. The graphics card knows the camera, so it
turns the square by itself. All it needs is the center, the size, and which corner this is:

```rust
@vertex
fn vertex(in: Corner) -> Spot {
    let radius = in.looks.x;
    let distance = max(length(in.center), 0.01);
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let aside = radius * (in.corner.x * right + in.corner.y * up);
    let place = in.center + aside;
    var position = view.clip_from_world * vec4(place, 1.0);
    // The ground must not cut a puff into halves. So it counts as nearer than it is.
    let nearer = place * max(1.0 - radius / distance, 0.2);
    let front = view.clip_from_world * vec4(nearer, 1.0);
    position.z = front.z / front.w * position.w;

    let air = veil(in.center, vec2(0.0));
    let mist = mist(in.center / distance, distance);
    var looks = in.looks;
    // Nobody sees the edge of a puff that he is flying through.
    looks.y *= smoothstep(0.3, 1.0, distance / radius);
    return Spot(
        position, in.corner, place, looks, in.ray, in.sky,
        air.left * (1.0 - mist.a), on_film(air.light) * (1.0 - mist.a) + mist.rgb,
        (in.ground.w + dot(aside, in.ground.xyz)) / radius,
    );
}
```

Three problems hide in these lines, and everybody who draws smoke meets them.

The first is *order*. Something that one can look through must be drawn after everything behind it.
So the program sorts the puffs in every frame, the farthest first. Sorting two thousand numbers
takes a fraction of a millisecond.

The second is the *edge to the ground*. A flat square and a flat runway meet along a sharp line, and
the illusion is gone. We tell the card that the square is nearer than it is, by one radius. So the
ground does not cut it. And we give every corner its height above the ground, so that the puff
becomes thin before it gets there.

The third is the *camera inside*. A puff that is larger than its distance would cover the whole
picture, and then disappear from one frame to the next. So it fades out before.

A round puff also has a bright side and a dark side, although it is flat. The shader pretends that
the square is a ball and computes the direction of its surface:

```rust
/// The color of glowing gas, in candela per square meter.
const GLOW: vec3<f32> = vec3(7e3, 6e3, 1e4);

@fragment
fn fragment(in: Spot) -> @location(0) vec4<f32> {
    let from_center = dot(in.corner, in.corner);
    if from_center >= 1.0 {
        discard;
    }
    // Every puff takes another piece of the pattern, and turns it.
    let turn = 40.0 * in.looks.w;
    let turned = vec2(
        cos(turn) * in.corner.x - sin(turn) * in.corner.y,
        sin(turn) * in.corner.x + cos(turn) * in.corner.y,
    );
    let spots = textureSample(grain, grain_sampler, 0.12 * turned + in.looks.w).r;
    let thick = clamp(1.6 * (1.0 - from_center) - 0.9 * spots, 0.0, 1.0);
    // It becomes thin toward the ground, which would cut it off along a line.
    let opacity = in.looks.y * thick * smoothstep(0.0, 0.4, in.height);
    if in.looks.z > 0.0 {
        return vec4(on_film(GLOW * opacity) * in.left, 0.0);
    }
    // A puff is round, and the side toward the Sun is the bright one.
    let outward = vec3(in.corner, sqrt(1.0 - from_center));
    let normal = (view.world_from_view * vec4(outward, 0.0)).xyz;
    let facing = clamp(0.55 + 0.45 * dot(normal, sun.xyz), 0.0, 1.0);
    let ahead = phase(vec3(0.6), dot(sun.xyz, normalize(in.way)));
    let light = (in.ray * facing + in.sky) * 0.8 / PI + in.ray * ahead * (1.0 - thick);
    let color = on_film(sun.w * light) * in.left + in.added;
    return vec4(color * opacity, opacity);
}
```

The light comes from Chapter 14, the ray of the Sun and the sky at the place where the puff was
born. A trail in the evening is orange. And `ahead` says that smoke in front of the Sun shines, like
the haze and the clouds. A glowing puff needs none of this. It adds its light and takes nothing
away.

### What the ground does

A hovering ship blows its puffs straight down, and after a tenth of a second they are at the ground.
The original leaves it to the graphics client what happens then. Here they turn to the side and
spread, as water does under a tap:

```rust
/// Where a puff is that cannot go through the ground. What it would be below the ground,
/// it goes along the ground.
///
/// `room` is the way down to the ground from the place where it began, and `aside` a
/// horizontal direction with the length 1.
pub fn spread_out(drift: DVec3, up: DVec3, room: f64, aside: DVec3) -> DVec3 {
    let deep = -(drift.dot(up) + room);
    if deep <= 0.0 {
        return drift;
    }
    drift + deep * (up + aside)
}
```

### Glowing gas

For flames, flat squares are not good enough. A camera can look at a flame from the side or exactly
from behind, and there it is a bright disk. A flame has an inside, and we know the brightness of
every cubic meter:

```rust
/// The light of the gas behind a nozzle, in candela per square meter and meter. `along`
/// is the way from the nozzle, and `aside` the distance from the axis.
fn flame(along: f32, aside: f32, glow: Glow) -> vec3<f32> {
    const BRIGHT: f32 = 1.1e5;
    let width = glow.axis.w;
    let part = clamp(along / glow.begin.w, 0.0, 1.0);
    let radius = 0.5 * width + glow.looks.z * along;
    // The same gas in a wider flame is thinner.
    let thin = 0.25 * width * width / (radius * radius);
    let square = aside * aside / (radius * radius);
    let inside = 0.6 * exp(-2.0 * square) + 0.8 * exp(-10.0 * square);
    // In dense air the flame is pressed together again and again.
    let wave = cos(3.6 * along / width);
    let knots = 1.0 + glow.looks.w * wave * exp(-0.12 * along / width);
    let cool = smoothstep(0.0, 0.5, part);
    let color = mix(vec3(0.75, 0.92, 1.0), vec3(0.55, 0.3, 0.8), cool);
    return BRIGHT / width * color * inside * thin * knots * pow(1.0 - part, 1.5);
}
```

`thin` is the conservation of mass. The same gas in a tube that is twice as wide has a quarter of
the density. So a flame in space is not only wider but also fainter, and nobody had to decide that.

The program draws a box around the flame. For every point of the box the shader goes along the line
of sight in 16 steps and adds up the light. This is the method that Chapter 14 uses for the sky, and
here it is much easier: the gas is so thin that it does not hide what is behind it.

The hot air around a ship is drawn in the same way. It is a bowl in front of the ship and a trail
behind it:

```rust
/// The light of the hot air around a ship. It is a bowl in front of the ship, and a trail
/// behind it. `along` begins at the center of the ship.
fn plasma(along: f32, aside: f32, glow: Glow) -> vec3<f32> {
    const BRIGHT: f32 = 6e4;
    let strength = glow.looks.y;
    let radius = 0.35 * glow.axis.w;
    // The bowl begins in front of the ship, and becomes wider behind.
    let behind = along / radius + 1.6;
    let bowl = aside * aside / (radius * radius) - 1.4 * behind;
    let shell = exp(-bowl * bowl / 0.18) * exp(-max(behind, 0.0) * 0.45);
    let part = clamp(along / glow.begin.w, 0.0, 1.0);
    let core = exp(-2.5 * aside * aside / (radius * radius * (0.4 + part)));
    let begins = smoothstep(-0.2, 1.0, along / radius);
    let trail = 0.35 * begins * core * pow(1.0 - part, 2.0);
    let cool = vec3(1.0, 0.36, 0.16);
    let color = mix(cool, vec3(1.0, 0.8, 0.62), strength * shell);
    return BRIGHT / radius * strength * color * (shell + trail);
}
```

One detail is needed so that the ship is *in* the fire. The box is drawn twice, once for the part
between the camera and the ship, and once for the part behind it. The ship hides the second one.

## In Orbiter

The core describes streams and flames, and the graphics client draws them. It gets every stream with
`clbkCreateExhaustStream` or `clbkCreateReentryStream` and may do with it what it wants. The
settings `EnableParticleStreams` and `EnableReentryFlames` switch both off. A ship may have several
streams per engine. The Delta-glider, the Shuttle-A, the ShuttlePB and the boosters of the Space
Shuttle do this.

A flame is an `EXHAUSTSPEC`, with a place, a direction, a length, a width and a picture. Ships that
exist only as a file have a line `MEngineRef1` for it, and our `Design` reads these lines
(Volume 2, Chapter 3).

> [!NOTE]
> **Different from the original.** A trail has no holes, because the number of puffs follows the
> speed, and the opacity belongs to the trail and not to a puff. The glow around a ship begins at
> one megawatt per square meter and not at sixty, and only above two kilometers per second. How
> flames look is our own work: their width and their knots depend on the air, and the pictures that
> a ship brings along are not used. The scramjets of the Delta-glider come in Volume 4, Chapter 1.
> The thin jets of its air vents are missing.

## At work

The program `ch16_streams` has printed all tables of this chapter. The streams of a ship are part of
its design, and so it needs no window and no graphics card for that.

In the simulator, load a scenario on a runway, look at the ship from outside and give full thrust.
Then stop the time with `Ctrl`+`P` and go around the trail. In a climb, watch it between 40 and 70
kilometers. For the entry you need patience, or the date of a hot moment. The example of Chapter 6
writes one if you give it the name of a file as its second argument.

## How we know

**The motion.** The formula for the way of a puff is tested against 15,000 small steps of the law
behind it. They agree within a micrometer.

**The opacity.** For four speeds a test counts the puffs over a place and multiplies what they let
through. The result is the opacity that the trail shall have.

**The flames belong to the engines.** It is easy to put a flame at the wrong end of a ship. A test
goes through all groups of engines of the glider and the ShuttlePB. For each it computes the turn
that the *flames* would cause if they were jets of gas. It must be the turn of the engines: the jet
that lifts the nose has its flame below the nose, and it points down.

**The glow.** There are no measurements to compare with in this book, only stories: a quarter of an
hour for a Space Shuttle, a few minutes for a capsule, nothing for an airplane. The rule was made to
fit them, and so they do not prove it.

## What it leaves out

- **Light from the fire.** The flame does not light the ship or the ground, not even at night. The
  original has a lamp for that in some ships. Lamps come in Volume 4.
- **Wind.** The trail stands in the air, and the air turns with the ground.
- **Water.** Nobody asks whether the air is cold and humid enough for a trail, and none lasts longer
  than its three seconds.
- **Heat.** The ship glows, but it does not get hot. No tile can fail here.
- **Silence.** On a radio, an entry has a gap of some minutes, because the hot gas stops the waves.
  Our beacons go on.

## Summary

- Smoke is drawn as many round puffs. Each follows a formula, and so the program can say at any
  moment where it is, without small steps.
- The opacity belongs to the trail. If $n$ puffs lie over each other, each needs only
  $1 - (1-A)^{1/n}$.
- Trails need air. The opacity follows the logarithm of the density, which is almost a straight line
  down to zero at 69 kilometers.
- A flame is a volume of glowing gas. In dense air it is narrow, and in space it spreads.
- The air delivers the power $\frac{1}{2}\varrho v^3$, but only the speed decides how hot it gets. A
  ship glows if both are high enough.

## Exercises

1. Compute at which altitude the trail of the glider ends. Take air that becomes thinner by the
   factor $e$ every 7.2 kilometers. *Hint:* The density on the ground is 1.225 and the limit is
   0.0001 kilograms per cubic meter.
2. How far does a puff of the trail fly through the air if one waits long enough? When has it done
   half of this way? *Hint:* What becomes of $e^{-kt}$ after a long time?
3. A trail shall have an opacity of 0.7. How opaque is each puff if 1, 4 or 40 lie over a place? Why
   does the program not take 40? *Hint:* Count the points that the graphics card has to fill.
4. How fast must a ship be at 60, 70, 80, 90 and 100 kilometers to get one megawatt per square
   meter? What does the result say about the altitude at which an entry begins to glow? *Hint:* A
   ship that is much faster than 7.8 kilometers per second does not come from a low orbit.
5. A ship arrives at Mars with 5.5 kilometers per second and has not lost any speed yet. At which
   altitude does it begin to glow? *Hint:* `Atmosphere::by_name("MarsAtm2006")` is the air of Mars.
6. Programming: give the ShuttlePB a trail that lasts for ten seconds, and fly low over a base. What
   happens to the number of puffs, and to the distance between them? *Hint:* `MOST` in `Trail::new`.
