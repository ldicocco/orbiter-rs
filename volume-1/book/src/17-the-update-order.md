# The Update Order

> [!NOTE]
> **Sketch.** This chapter is planned, not written. The schedule exists.
> *Builds on:* Chapters 3 and 16. *Orbiter:* `Src/Orbiter/Psys.cpp` (`PlanetarySystem::Update`, `FinaliseUpdate`), `Orbiter.cpp` (`BeginTimeStep`).
> *Programs:* `ch17_order`.

Two ships fly in formation, each looking at the other. In one frame, the program moves the
first ship and then the second. The second sees the first where it is *now*, the first saw the
second where it *was*. At eight kilometers per second and 60 frames per second the difference is
128 meters. Every simulation of moving things has to answer the question of who moves first.
Orbiter's answer is: nobody.

**In this chapter you will learn:**

- why every body has two states, and who may read which
- the phases of a step and the reason for their order
- how to express phases with system sets in a custom schedule
- what parallel systems may and may not do
- how to test an order

## Two states

During a step the current state $S_0$ does not change. Everything new goes into $S_1$. At the end
all bodies change over at once. It is the same idea as double buffering in graphics.

## Phases

![One step of the simulation. Each phase needs the results of the one before.](../images/ch17-order.svg)

```rust
{{#include ../../../crates/orbiter-sim/src/lib.rs:schedule}}
```

Planets come first, because their paths do not depend on ships, and ships need to know where the
planets will be at the end of the step and in the middle of it. Forces come before motion.
Docked ships move as one body (Volume 2, Chapter 15), and single ships last.

## One step

```rust
{{#include ../../../crates/orbiter-sim/src/lib.rs:advance}}
```

It is not in Bevy's `FixedUpdate`. Orbiter's step has the length of the frame multiplied by
the time warp, so there is exactly one step per frame, however long it is. A fixed step at a
warp of 100,000 would need a hundred thousand steps per frame.

The price: a flight depends on the frame rate, in the last digits. Tests and recordings
therefore set a fixed step through the clock.

## In Orbiter

`PlanetarySystem::Update` is a function of 15 lines, one loop per phase, and our enum has the
same order. The chapter goes through it line by line.

## At work

`ch17_order` shows the 128 meters: two ships in formation, updated the wrong way and the
right way.

## Open questions

- Bevy runs systems of a phase in parallel if they do not touch the same data. For how many
  ships does that pay? Orbiter's largest scenarios have a few dozen.
