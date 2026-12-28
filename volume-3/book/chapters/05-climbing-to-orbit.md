# Chapter 5 · Climbing to Orbit

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 1 and 3, and Volume 2, Chapter 5. *Orbiter:*
> `Src/Vessel/Atlantis/Atlantis/AscentAP.cpp`, `Src/Orbiter/MfdSurface.cpp`. *Programs:*
> `ch05_ascent`.

An orbit 200 kilometers high needs 7.8 kilometers per second. A rocket that starts at Cape
Canaveral gets 0.4 of them from the turning Earth, and still has to be able to do about 9.4.
Where do the missing two go?

They go to gravity, mostly. As long as a rocket stands on its flame, the engine works to keep
it from falling, and that work leaves nothing behind. The faster it leans over, the less is
lost, but down there is the air. Every launch is a compromise between these two.

**In this chapter you will learn:**

- where the losses come from, and how large they are
- how a gravity turn bends the path without any steering
- what "max q" is and why engines are throttled for it
- how a second stage aims at an altitude and arrives with no vertical speed
- in which direction to launch for a given orbit

## The bill

Along the path, the speed changes with

$$
\frac{dv}{dt} = \frac{F\cos\alpha}{m} - \frac{D}{m} - g\sin\gamma,
$$

where $\gamma$ is the angle of the path above the horizon. Integrated over the flight, the
engine's $\Delta v$ splits into four parts: what the ship has at the end, and the losses to
steering, air and gravity.

![A launch of a rocket with two stages, 300 tonnes at the start, computed without the turning of the Earth.](../images/ch05-ascent.svg)

![The same launch: what the engines gave, and where it went, in kilometers per second. The losses to steering and to the air are the thin lines at the top.](../images/ch05-losses.svg)

This rocket pays 1.7 kilometers per second to gravity and only 40 meters per second to the air.
A small rocket pays more for the air, because its area shrinks more slowly than its mass.

## A turn for free

If the thrust points along the path, only gravity turns the path:

$$
\frac{d\gamma}{dt} = -\left(\frac{g}{v} - \frac{v}{r}\right)\cos\gamma.
$$

A small push to the side after the start is enough, and the rest follows. The angle of attack
is zero all the time, which spares the structure. In the example the push is two degrees; with
five the rocket would hit the sea.

![The dynamic pressure during the launch. It has its maximum soon after the rocket has passed the speed of sound.](../images/ch05-max-q.svg)

## Arriving

Above the air the second stage steers toward a goal: altitude $h_t$ with vertical speed zero
after the remaining time $t$. The vertical acceleration that does this, if it changes evenly,
is

$$
a = \frac{6\thinspace (h_t - h)}{t^2} - \frac{4\thinspace \dot h}{t}.
$$

Added to what gravity takes and the curvature gives, it determines the angle of the engine.
Real guidance (the Shuttle's PEG) refines this idea.

## Which way

An orbit with the inclination $i$ that passes over the latitude $\phi$ crosses it with the
azimuth $A$, where

$$
\sin A = \frac{\cos i}{\cos\phi}.
$$

![The direction of an orbit over the launch site. No orbit has a smaller inclination than the latitude of the place from which it is reached directly.](../images/ch05-azimuth.svg)

The rocket has to subtract the speed of the turning ground, so it heads a little more to the
north: from Cape Canaveral 42.8 instead of 45 degrees for the ISS. Appendix A has the formula
and a table.

## In Orbiter

The original has no launch autopilot in its core. Atlantis brings one, and many pilots fly by
hand after a table of angles (User Manual, Chapter 21). The Surface MFD shows what is needed:
altitude, speeds, angles and accelerations.

## At work

`ch05_ascent` flies the rocket of the figures and prints the bill. A second run launches the
Delta-glider from its runway with wings and engines, which is a very different path.

## Open questions

- Which autopilot belongs into the port: one for each ship as in the original, or a general one
  that reads thrust and mass from the ship?
