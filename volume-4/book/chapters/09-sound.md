# Chapter 9 · Sound

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 2, Chapter 3; Volume 3, Chapters 1 and 16. *Orbiter:*
> `Sound/XRSound/` by Douglas Beachy. *Programs:* `ch09_loudness`.

Space is silent, and films have been wrong about it for decades. A simulator that is right
about gravity should be right here too. But a cockpit is not silent: fans hum, relays click, and
the engine behind the wall is loud, because its noise comes through the *ship*. Sound tells a
pilot more than one would think. You notice that the gear is down without looking.

**In this chapter you will learn:**

- how sound spreads, fades and stops
- why a fast aircraft is heard only after it has passed
- how to mix many sounds without thinking about each of them
- how to be silent at the right time

## Two ways to the ear

Outside, a sound needs air. Inside, the hull carries it.

![From an event to the loudspeaker. Outside the ship, loudness depends on the distance and on the air. Inside, neither matters.](../images/ch09-sources.svg)

The systems of the ship know nothing about sound. They change components and send messages, and
one plugin listens and looks up what belongs to them: `Gear` moving plays the pump, a level
above zero of a `Thruster` sets the loudness of a loop. Without this plugin, everything else
works as before. That is how it is tested.

## Loudness

The energy of a sound spreads over a growing sphere, so its *intensity* falls with $1/d^2$. The
*pressure*, which is what a loudspeaker makes, is the square root of that and falls with $1/d$.
In decibels,

$$
L = L_0 - 20\thinspace \log_{10}\frac{d}{d_0},
$$

six decibels less for every doubling of the distance.

![Loudness over distance. The solid curves are those of XRSound for its three classes of sounds, which are at full volume up to 20, 50 and 125 meters. The dashed one is the law of nature for the last of them.](../images/ch09-fading.svg)

The original multiplies the volume by $(d_0/d)^2$. Since its audio library takes the volume as a
factor for the *pressure*, a sound fades by twelve decibels per doubling, twice as fast as in
nature. It may well be on purpose: a world where every launch is heard for a hundred kilometers
is tiring. We will make it a setting.

Then comes the air. The original multiplies by the ratio of the pressure to a tenth of the
pressure at sea level, up to 1. Sound begins to fade at an altitude of about 16 kilometers, and
at 60 hardly anything is left. The same formula makes it silent on the Moon and faint on Mars.

## Too fast to be heard

Sound travels with 340 meters per second. A ship at Mach 2 is ahead of all the noise it has
made. The waves add up along a cone with the half angle

$$
\sin\mu = \frac{1}{M},
$$

30 degrees at Mach 2, and whoever stands outside of it hears nothing.

![Waves from a source that is slower than its sound, and from one that is twice as fast. The circles were sent out at equal intervals.](../images/ch09-cone.svg)

When the cone sweeps over the listener there is a bang, and it does so all the time the ship
flies, not only when it "breaks the barrier". A listener who is not moving also hears the sound
late, by $d/c$. For a launch seen from five kilometers that is 15 seconds. Few simulators
do it. It costs a queue with times, and the chapter builds it.

## Mixing

All sounds go through four buses: ship, outside, radio, music. Each has a volume in the
settings. A sound that starts or stops at once clicks, so each fades over a few milliseconds.

## In Orbiter

The original had no sound of its own for twenty years. An add-on filled the gap, and later
XRSound did, which is now part of the repository, under the MIT license. It has about fifty
default sounds in groups, from the hum of the cabin to spoken distances while docking. The
*code* is free to port. For the sound files we need to know where each of them comes from
(check), and we will record or make our own where we do not know.

## At work

`ch09_loudness` prints a table of what a listener hears of a launch, second by second.

## Open questions

- Which library: Bevy's own audio, or `bevy_kira_audio` with its finer control of fades and
  loops? A trial with an engine that is throttled continuously will show it.
- The Doppler effect changes the pitch by $c/(c \mp v)$. It is easy, except at $v = c$.
