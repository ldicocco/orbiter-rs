# Chapter 7 · First Flight: The ShuttlePB

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 1 to 6. *Orbiter:* `Src/Vessel/ShuttlePB/ShuttlePB.cpp`,
> `Src/Vessel/ShuttlePB/Config/ShuttlePB.cfg`. *Programs:* the simulator, with a scenario of its own.

The ShuttlePB is the smallest ship of the original, and its source code is the one that
everybody reads who wants to write a ship. It has one main engine, one hover engine,
fourteen thrusters, one docking port and one seat. This chapter puts together what the last six
have built, and then there is nothing left to do but to sit down and fly.

**In this chapter you will learn:**

- how to write a complete ship
- how to turn, stop turning, and move by a few meters
- what a burn forward, backward, inward or outward does to an orbit
- why flying in space consists mostly of waiting
- how to test a ship without a pilot

## The ship

![The ShuttlePB from the right, from behind and from above, drawn from its mesh and the numbers in its source code.](../images/ch07-views.svg)

The original describes the ship in one function, `clbkSetClassCaps`, with calls such as
`SetEmptyMass` and `CreateThruster`. Our version is data as far as possible: a table that
builds the entities of Chapter 3. What remains is code for the three flaps, which only matter
in air.

With an exhaust speed of 50 kilometers per second the ShuttlePB is a ship from the far future.
A full tank is worth 45.8 kilometers per second, enough to stop in its orbit and start again,
several times. The full main engine pushes with 24 m/s² at the start and with 60 m/s² at the end.
That is right for a first flight: nothing you do wrong is expensive.

## Four experiments

![Four burns of 1000 m/s from the same place on a circular orbit 2000 km high, computed. The dashed circle is the orbit without a burn.](../images/ch07-burns.svg)

You start in a circular orbit, 2000 kilometers high, and burn at the point at the bottom of the
picture. Load the scenario again after each experiment.

1. **Forward.** The orbit rises everywhere except where you are. The opposite side rises most.
2. **Backward.** The opposite side sinks, here into the ground.
3. **Outward**, away from the Earth. You rise at first, and you come down on the other
   side of the orbit. The orbit has moved sideways, and its period has hardly changed.
4. **Inward.** The mirror image of number 3.

Of the four, only the first two change the energy much. A push at right angles to the
velocity changes the speed only by a second-order amount,

$$
\sqrt{v^2 + \Delta v^2} - v \approx \frac{\Delta v^2}{2v}.
$$

This is the reason for a rule that the following chapters use all the time: *to change the size
of an orbit, push along it.*

## Flying

The first lesson is about turning. Press a key for one second and let go: the ship keeps
turning, because nothing stops it. You have to push the other way for exactly as long, or
let the "kill rotation" autopilot do it (Chapter 8). The second lesson is about moving, with
the small thrusters in the other mode, near an object that you can look at. The third is the
four experiments.

The User Manual, Chapter 3 leads a pilot through the same flight without the theory.

## In Orbiter

The only callback is `clbkSetClassCaps`. The ship has a docking port on its back, which is
unusual and makes for interesting approaches (Chapter 14), and the pilot's eye is 80 centimeters
above the center of mass.

## At work

The simulator starts with `first_flight.scn`: a ShuttlePB, 2000 kilometers high, and a
station 200 meters away to look at. A test without a window flies the four experiments with
recorded commands and compares the final elements with the ones computed from two-body motion.

## Open questions

- What does a beginner see before there is a head-up display? A line of text with speed and
  altitude may be enough for one chapter.
- The comparison with the original needs a flight with the same commands in both programs. The
  original's own recorder could provide one.
