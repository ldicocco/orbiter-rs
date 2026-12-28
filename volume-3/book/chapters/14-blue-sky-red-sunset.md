# Chapter 14 · Blue Sky, Red Sunset

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 1, and Volume 1, Chapter 21. *Orbiter:* only the parameters of the
> planet files (`AtmColor0`, `AtmHazeColor` and others, `Src/Orbiter/Planet.cpp`). *Programs:*
> `ch14_sky`.

Look at the sky away from the Sun. There is nothing there but air, and air has no color. The
light that reaches your eye from there came from the Sun, was on its way to somebody else, and
was turned toward you by a molecule. Blue light is turned almost six times as often as red
light. This is all.

And in the evening, when the light has come through 900 kilometers of air, the blue has been
turned toward somebody else, and you see what is left.

**In this chapter you will learn:**

- how molecules and haze scatter light, and in which directions
- how to compute the light along a line of sight
- how tables make this fast enough for sixty pictures per second
- how the same air looks from the ground, from a cockpit at 20 kilometers, and from orbit
- why the Moon turns red in an eclipse, and why it must not turn red at other times

## Turned away

![How strongly the air on the ground scatters light of different colors. The numbers say how often a ray is scattered, on average, on a way of 100 kilometers.](../images/ch14-rayleigh.svg)

Particles much smaller than the wavelength $\lambda$ scatter with $1/\lambda^4$ (Rayleigh,
1871). Drops of haze are larger. They scatter all colors alike, but mostly forward: that is the
white glow around the Sun.

![In which direction light is scattered. The scale is logarithmic: haze sends fifty times as much light straight on as it would if it were even-handed.](../images/ch14-phase.svg)

The curves are called **phase functions**. For molecules and for haze they are

$$
P_R = \frac{3}{16\pi}\thinspace (1 + \cos^2\theta),
$$

$$
P_M = \frac{3}{8\pi}\thinspace \frac{(1-g^2)(1+\cos^2\theta)}{(2+g^2)(1+g^2-2g\cos\theta)^{3/2}},
$$

with $g \approx 0.8$ for haze.

## The long way through the evening

![Through 60 kilometers of air at noon, and through 880 at sunset.](../images/ch14-path.svg)

On the way from $A$ to $B$ the part of the light that survives is

$$
T = \exp\left(-\int_A^B \beta(h)\thinspace  ds\right),
$$

where $\beta$ falls with the altitude like the density.

![The part of the Sun's light that reaches the ground, for three colors. On the horizon red has the best chance.](../images/ch14-sunset.svg)

The color of a pixel is the sum of all light that was scattered toward the eye along its line
of sight:

$$
L = \int_0^d T(\text{eye}, s)\enspace  T(s, \text{Sun})\enspace  \beta(h)\thinspace  P(\theta)\thinspace  E\enspace  ds,
$$

with the Sun's irradiance $E$. For light that has been scattered twice or more, the formula
contains itself.

## Fast enough

An integral in an integral, for two million pixels, sixty times per second: too much. But most
of it depends on two numbers only, the altitude and the angle of the Sun. Eric Bruneton and
Fabrice Neyret showed in 2008 how to store the results in tables. Sébastien Hillaire found
smaller tables in 2020 that can be computed anew in each frame, so that the air may change.
Bevy's `Atmosphere` is built after his paper.

From orbit the tables for the sky no longer fit, and the line of sight has to be followed step
by step. Between the two there must not be a visible jump.

## Light on ships

The Sun's light on a ship at sunset is as red as on the ground. In orbit it is white until the
ship enters the penumbra, and then it is red for a few seconds. Bevy computes the color of the
direct light for *each* surface as if it were inside the atmosphere, the Moon included, which
turns dark red in our first experiments. So the port gives each body its own light: the
transmittance $T$ along the straight line from the Sun to the ship, through the air of
whichever planet is in between. In a real eclipse of the Moon this gives the red Moon for free,
if the bending of light in the air is added.

## In Orbiter

The planet file describes colors, not physics: a base color, a color and extent of the haze on
the horizon, a density of the fog. They were tuned by eye. The port needs coefficients. For the
Earth they are published; for Mars we need dust, which makes the day brown and the sunset blue;
for Venus and Titan the old colors are the best starting point.

## At work

`ch14_sky` prints the color of the sky for a list of directions and heights of the Sun, and
compares the transmittance with an integral computed to ten digits.

## Open questions

- Bevy's implementation or our own? Bevy's knows one atmosphere, and near Titan there are two
  in view, with Saturn's. To be tested.
- How is exposure handled when the Sun, the night side and the cockpit are in one picture?
