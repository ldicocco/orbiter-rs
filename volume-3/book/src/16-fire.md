# Fire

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
\mathbf{v}(t) = \mathbf{v}_0\, e^{-kt}, \qquad
\mathbf{x}(t) = \mathbf{x}_0 + \mathbf{v}_0\,\frac{1 - e^{-kt}}{k}.
$$

Here $\mathbf{v}_0$ is the velocity *against the air* at the beginning. The puff grows with a
constant rate and becomes fainter until its life ends. A ship describes all this with a record. In
the original it is `PARTICLESTREAMSPEC`, with 16 values. Ours needs ten, because a mapping and its
limits belong together:

```rust
{{#include ../../../crates/orbiter-core/src/exhaust.rs:puffs}}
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
{{#include ../../code/output/ch16_streams.txt:15:23}}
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
{{#include ../../../crates/orbiter-core/src/exhaust.rs:trail}}
```

```text
{{#include ../../code/output/ch16_streams.txt:25:35}}
```

Up to 600 meters per second there is a puff every two meters. Above that the limit of 900 puffs
stops us, and the trail becomes a little coarser. In the example a single puff has an opacity of
0.26, and four of them, one behind the other, have the 0.71 that the trail shall have.

The word "every" hides the last trick. A picture is drawn 60 times per second, and in that time the
ship flies three meters. If all new puffs began where the ship is at that moment, there would be
pearls again. So every puff has its own birthday, and it begins where the ship *was* then:

```rust
{{#include ../../../crates/orbiter-view/src/fire.rs:births}}
```

This also works if the time runs ten times as fast. The numbers of `dice` look like chance, but they
are the same in every run, so that a picture for this book can be taken twice.

## How thick

An engine at half thrust makes a thinner trail, and in thin air there is none. For both the original
has the same kind of rule: a number goes in, and an opacity from 0 to 1 comes out.

```rust
{{#include ../../../crates/orbiter-core/src/exhaust.rs:scale}}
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
{{#include ../../code/output/ch16_streams.txt:1:13}}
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
{{#include ../../../crates/orbiter-core/src/exhaust.rs:flame}}
```

Every ship file can have such flames, and the smallest jet for turning has one, too. We keep the
numbers. But we do not stretch a picture. We ask the air how the flame looks.

The gas leaves the nozzle with some pressure of its own. If the air outside has the same pressure,
the jet goes on as a narrow column. If there is no air, nothing holds it together, and it spreads in
all directions that the nozzle allows. And if the air presses *more* than the gas, it squeezes the
jet, the jet springs back, and is squeezed again. The result is a row of bright knots, the **shock
diamonds** that one sees behind fighter planes:

```rust
{{#include ../../../crates/orbiter-core/src/exhaust.rs:nozzle}}
```

```text
{{#include ../../code/output/ch16_streams.txt:37:45}}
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
{{#include ../../code/output/ch16_streams.txt:47:56}}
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
{{#include ../../code/output/ch16_streams.txt:58:64}}
```

At Mach 2, air becomes as hot as an oven. It does not glow at all. From some thousand degrees on it
does. In reality it does not get as hot as in the last lines, because from 2,500 degrees on the
energy also breaks molecules into atoms, and later tears electrons away. But the order is right: a
ship from an orbit has more than enough, and no airplane has.

So our rule has two conditions. There must be enough power, and the ship must be fast:

```rust
{{#include ../../../crates/orbiter-core/src/exhaust.rs:plasma}}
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
{{#include ../../../crates/orbiter-view/src/smoke.wesl:vertex}}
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
{{#include ../../../crates/orbiter-view/src/smoke.wesl:fragment}}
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
{{#include ../../../crates/orbiter-core/src/exhaust.rs:spread_out}}
```

### Glowing gas

For flames, flat squares are not good enough. A camera can look at a flame from the side or exactly
from behind, and there it is a bright disk. A flame has an inside, and we know the brightness of
every cubic meter:

```rust
{{#include ../../../crates/orbiter-view/src/flame.wesl:flame}}
```

`thin` is the conservation of mass. The same gas in a tube that is twice as wide has a quarter of
the density. So a flame in space is not only wider but also fainter, and nobody had to decide that.

The program draws a box around the flame. For every point of the box the shader goes along the line
of sight in 16 steps and adds up the light. This is the method that Chapter 14 uses for the sky, and
here it is much easier: the gas is so thin that it does not hide what is behind it.

The hot air around a ship is drawn in the same way. It is a bowl in front of the ship and a trail
behind it:

```rust
{{#include ../../../crates/orbiter-view/src/flame.wesl:plasma}}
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
