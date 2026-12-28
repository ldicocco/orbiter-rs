# Chapter 1 · The Delta-glider

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Volume 2, Chapters 3 and 5; Volume 3, Chapters 3 and 4. *Orbiter:*
> `Src/Vessel/DeltaGlider/DeltaGlider.cpp`, `ScramSubsys.cpp`, `FailureSubsys.cpp`,
> `Src/Vessel/Common/Instrument.h`. *Programs:* `ch01_ramjet`.

The Delta-glider is Orbiter's ship for everything. It takes off from a runway, flies to orbit,
docks, goes to the Moon and hovers down onto a pad. No real ship can do that, because its engines
throw out their gas ten times faster than any chemical rocket. But apart from the fuel it obeys
all the rules, and it has more parts than any other ship in the original: 55 files with 18,700
lines.

This chapter ports it, but not line by line: most of these lines move switches, and the next two
chapters find a shorter way to say that. Here we want the machine and its engines.

**In this chapter you will learn:**

- how to divide a complicated ship into small systems that do not know each other
- how a jet engine without moving parts works, and why it needs speed
- where the numbers of the ship come from, and which are fantasy
- how parts move, and how they break

## A ship in numbers

| | Delta-glider | with ramjets (DG-S) |
|---|---|---|
| empty mass | 11,000 kg | 13,000 kg |
| fuel for the main engines | 12,900 kg | 10,400 kg |
| fuel for the ramjets | – | 2,500 kg |
| fuel for the attitude thrusters | 600 kg | 600 kg |
| main engines | 2 × 160 kN | 2 × 160 kN |
| exhaust velocity in a vacuum | 40 km/s | 40 km/s |

The engines are those of the "complex" flight model, the default; with the "easy" one they have
200 kN each. With the rocket equation of Volume 2, Chapter 4, the first ship has a $\Delta v$ of
30 km/s. The best chemical engines, with their 4.4 km/s of exhaust velocity, would give it 3.3.

## An engine that breathes

A rocket carries its oxygen along. A *ramjet* takes it from the air, and it needs no compressor
for it: at three times the speed of sound, the air compresses itself when the intake slows it
down. For a flow without losses, temperature and pressure rise by

$$
\frac{T_d}{T_0} = 1 + \frac{\gamma-1}{2}\thinspace M^2,
\qquad
\frac{p_d}{p_0} = \left(\frac{T_d}{T_0}\right)^{\gamma/(\gamma-1)}.
$$

At Mach 6 that is a factor of 8 in temperature and 1600 in pressure. Fuel burns in this hot,
dense air, and the gas expands through the nozzle back to the pressure outside. The thrust is
what the air has gained in momentum. With a fuel fraction $D$,

$$
F = \dot m_\text{air}\thinspace \bigl[(1 + D)\thinspace v_e - v_0\bigr].
$$

The formula also shows the end of the road. The faster the ship, the hotter the air is before
any fuel burns. When it reaches the temperature the engine can bear, there is no room left for
the fuel. And a real intake does not compress without losses: in the original's model, the part
of the pressure that survives falls with the Mach number and is zero at Mach 7.8.

![Thrust of one ramjet of the Delta-glider at four altitudes, computed with the original's formulas. Each curve begins slowly, because the engine needs speed, and all of them end at Mach 7.8.](../images/ch01-scramjet.svg)

The original calls the engine a scramjet, a ramjet whose air stays supersonic while it burns.
Its formulas slow the air down completely, which describes a ramjet. The chapter will compare
the two, and say what the real X-43A and X-51A reached.

## A corridor in the sky

More air means more thrust, but also more force on the wings. Above a dynamic pressure of 300
kilopascals the ship begins to lose parts of itself.

![Where the ramjets work. Along each upper curve an engine still gives the thrust written on it. In the shaded area below, the dynamic pressure damages the ship.](../images/ch01-corridor.svg)

An ascent climbs along this corridor, and the rockets take over at its upper right end.

## Small systems

The original already divides the ship into *subsystems* for gear, docking, lights, cooling and
eleven more. Each has its own state, its switches and its part of the scenario file. In an entity
component system this is the natural shape.

![The parts of the ship as components. Systems change them, the physics and the picture read them.](../images/ch01-subsystems.svg)

A door is a number between 0 and 1 and a speed: the gear takes 6.7 seconds, the nose cone 20.
Such a number exists once and drives the drag, the picture and the lamp on the panel.

## Breaking

With damage switched on, the original computes a rate $\alpha$ from the overload in each step and
lets a part fail with probability $1 - e^{-\alpha\thinspace \Delta t}$. This is the law of radioactive
decay, and it has the right property: the danger does not depend on the frame rate.

## In Orbiter

The two ships are one library with two configuration files; `Scramjet = TRUE` makes the
difference. One detail to report upstream: `ScramSubsys.cpp` attaches both exhaust flames to the
first of the two ramjets.

## At work

`ch01_ramjet` prints the thrust for a speed and an altitude and marks what limits it.

## Open questions

- Ship numbers belong into a data file, behavior into Rust. Where exactly is the border?
- The original has an "easy" and a "complex" flight model with different engines. One ship with
  two sets of numbers, or two ships?
