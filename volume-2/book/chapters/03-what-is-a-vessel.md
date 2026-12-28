# Chapter 3 · What Is a Vessel?

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 2 and Volume 1, Chapters 16 and 17. *Orbiter:* `Src/Orbiter/Vessel.cpp`,
> `Vesselbase.cpp`, `Orbitersdk/include/VesselAPI.h`. *Programs:* `ch03_vessel`.

`Vessel.cpp` has 11,779 lines. It knows about thrusters and tanks, wings and wheels, docking
ports, radios, animations, exhaust smoke, the flight recorder and collisions. Everything in Orbiter that is not a planet is a vessel: a glider, a station, a
satellite, a fuel tank that has been dropped, a flag on the Moon. In this chapter we take the
giant apart.

**In this chapter you will learn:**

- which data every ship has, and which only some
- how the parts of a ship become entities of their own
- what a ship's module may do, and when it is asked
- in what order forces are collected and used
- why all forces of a step are computed only once

## A list of parts

![A ship is an entity, and its tanks, thrusters and ports are entities that belong to it. A dashed line is a reference.](../images/ch03-components.svg)

What the original keeps in arrays inside one object becomes small entities with a relation to
the ship:

| Original | Port |
|---|---|
| `mass`, `emass`, `pmi`, `cs` | `MassProperties`, computed from the empty mass and the tanks |
| `TankSpec` | `Tank`, an entity |
| `ThrustSpec` | `Thruster`, an entity that refers to a tank |
| `ThrustGroupSpec` | `ThrusterGroup`, an entity that refers to thrusters |
| `PortSpec` | `DockingPort` |
| `AttachmentSpec` | `Attachment` |
| `navmode` | `Autopilot` (Chapter 8) |

A station has no thrusters, and then it simply has no such entities. A system that burns
fuel never sees it. The price is that a ship is no longer one block in memory. With a few
dozen ships that costs nothing that we could measure.

## Defaults

A vessel that says nothing about itself is 10 meters large, weighs 1000 kilograms without
propellant, and its engines have an exhaust speed of 50 kilometers per second. The values come
from `Vessel.cpp`, and an add-on that forgets a line gets them.

## The module

Most of a ship is data in a configuration file. The rest is code: a DLL with a class derived
from `VESSEL2`, `VESSEL3` or `VESSEL4`, whose functions the simulator calls. The most
important ones are `clbkSetClassCaps`, which describes the ship, `clbkPreStep` and
`clbkPostStep`, which run in every step, and `clbkConsumeBufferedKey`, which may take a key
before the simulator sees it.

In the port a module is a Bevy plugin with systems that filter for a marker component, such as
`With<DeltaGlider>`. Volume 4 returns to the question how somebody else can add a ship without
compiling the simulator (Volume 4, Chapter 10).

## One step

![The order of a step for a ship. The two orange boxes belong to the ship's own module.](../images/ch03-step.svg)

Forces come from many sources, and each adds its part to two sums, the force and the torque in
the ship's frame. In the original these are `Flin_add` and `Amom_add`. They are filled once per
step by `UpdateBodyForces`: thrust, wings, drag, radiation. The integrator then uses the sums in
every one of its stages, and only turns the force with the ship. This is an approximation of
first order in a method of higher order. It is harmless while a frame is short, and it
becomes visible when engines fire at high time warp.

Ships on the ground do not run through the integrator at all. As long as nothing pushes hard
enough, they have a "landed" state and turn with the planet (Volume 3, Chapter 10).

## In Orbiter

`PlanetarySystem::Update` first asks every vessel for its body forces, then moves the
composites of docked ships (Chapter 15), and then the single ships. The masses are brought up to
date after the step, so the acceleration of a step uses the mass at its beginning.

## At work

`ch03_vessel` builds a ShuttlePB from its data, prints its tree of entities, and then the
forces and torques of three combinations of thrusters.

## Open questions

- Are thrusters entities, or a `Vec<Thruster>` in a component? Entities are easy to inspect and
  to animate. A list is easier to copy into a snapshot. The chapter tries both with the
  thrusters of the Delta-glider.
- Which numbers may a module change while the ship flies? The original allows nearly all of
  them, and add-ons use it.
