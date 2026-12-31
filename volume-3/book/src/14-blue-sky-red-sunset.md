# Blue Sky, Red Sunset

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
{{#include ../../../crates/orbiter-core/src/skylight.rs:gas}}
```

Nothing here was chosen to make a nice sky. People have measured how much air and carbon dioxide
bend light, and the density of the air is in Chapter 1. The product of area and density is the **scattering
coefficient** $\beta$, the part of the light that is turned away on a meter:

```text
{{#include ../../code/output/ch14_sky.txt:1:8}}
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
{{#include ../../../crates/orbiter-core/src/skylight.rs:part}}
```

Haze stays near the ground. Its density falls by the factor e over 1,200 meters, and that of the gas
over 8,400. Ozone does not scatter at all. It is a layer around 25 kilometers and swallows orange
light. Exercise 5 shows what the evening would be without it.

```rust
{{#include ../../../crates/orbiter-core/src/skylight.rs:haze}}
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
P(\theta) = \frac{3}{8\pi}\,\frac{(1-g^2)(1+\cos^2\theta)}{(2+g^2)(1+g^2-2g\cos\theta)^{3/2}}.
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
T = e^{-\tau}, \qquad \tau = \int_A^B \beta(h)\, ds.
$$

For the integral we need the altitude $h$ after a way $s$. Pythagoras gives it, and the obvious
formula is a bad one again. The altitude would be a small difference of two numbers near the radius
of the Earth, and on a graphics card with its 7 digits it would jump by half a meter. So
`altitude_after` computes with the square of the distance *without* the square of the radius:

```rust
{{#include ../../../crates/orbiter-core/src/skylight.rs:sight}}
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
L = \int_0^d T(\text{eye}, s)\, \beta(h)\, \bigl[\, T(s, \text{Sun})\, P(\theta) + \Psi \,\bigr]\, E\; ds.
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
{{#include ../../../crates/orbiter-core/src/skylight/tables.rs:echoes}}
```

`line` finds out what is in a direction, the ground or space. `echo` looks into 128 directions and
does what the paragraph above says. `dome` adds up the whole sky for somebody who lies on the
ground. We will need it for the shadows.

The walk along the line is the heart of this chapter:

```rust
{{#include ../../../crates/orbiter-core/src/skylight/tables.rs:march}}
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
{{#include ../../../crates/orbiter-core/src/skylight/tables.rs:mapping}}
```

The program for this chapter compares the table with an integral that takes more and more steps
until its first ten digits stand still:

```text
{{#include ../../code/output/ch14_sky.txt:10:17}}
```

The table is wrong by six millionths at most. No screen can show that.

## On the graphics card

The air of a planet does not change while you fly, so the tables are computed once. A thread in the
background does it when the solar system is loaded, and the graphics card gets them as pictures. The
Earth, Mars and Titan have the layers 0, 1 and 2 of the same stack:

```rust
{{#include ../../../crates/orbiter-view/src/air.rs:mix}}
```

What changes in every frame is where the camera is and where the Sun is. This is a short list with
one entry for each planet with air. It is written in `f64`, and the last step is `f32`: above all
the altitude of the camera, which the graphics card could not find out by itself from the distance
to the center.

The rest is a shader. It is `march` once more, with two looks into the tables per step:

```rust
{{#include ../../../crates/orbiter-view/src/air.wesl:march}}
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
{{#include ../../../crates/orbiter-view/src/air.wesl:veil}}
```

The lines with `mist` are for a flight through a cloud, which has to wait for the next chapter.

A piece of ground, a hangar, the Moon and a star all call the same function. It returns two things:
the part of the light that is left, and the light that comes from the air in between. A house at 20
kilometers fades into the haze like the land around it. The setting Moon becomes red like the
setting Sun.

Only the empty sky has no surface that could ask. For it there is a **shell**, a ball around the air
of which we draw the far side:

```rust
{{#include ../../../crates/orbiter-view/src/shell.wesl:fragment}}
```

Its light is added to what is there, to the black space, the stars and the Moon by day. This is why
the far side is the right one. The shell has to be behind the ground, the clouds and the ships, but
in front of everything else in the universe.

For the ships and the buildings, Chapter 12 and Volume 2 use a material of Bevy. It has a door for
such cases: an `ExtendedMaterial` is a finished material and something of our own.

```rust
{{#include ../../../crates/orbiter-view/src/air.rs:in_air}}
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
{{#include ../../code/output/ch14_sky.txt:19:31}}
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
{{#include ../../../crates/orbiter-view/src/camera.rs:expose}}
```

For every halving of the light it opens by 0.4 steps, and a step doubles the brightness of the
picture. High above the ground it does not adapt, because from there you see the bright side of the
planet, too. Lamps, windows and the lights of cities are drawn as bright as before. The number in
`shutter` comes from the option `--exposure`, for those who want to decide themselves.

The stars were always too bright, on purpose (Volume 1, Chapter 21). In a real blue sky they are
still there, but the sky outshines them. So they have to go before the picture itself becomes
bright:

```rust
{{#include ../../../crates/orbiter-view/src/stars.rs:fade}}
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
{{#include ../../code/output/ch14_sky.txt:33:40}}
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
