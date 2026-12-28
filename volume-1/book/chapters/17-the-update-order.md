# Chapter 17 · The Update Order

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
/// The schedule that computes one step of the simulation.
///
/// It is not one of Bevy's: its length is that of a frame multiplied by the time warp,
/// and a program without frames runs it as often as it likes. See [`advance`].
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SimStep;

/// The phases of a step, in the order of the original's `PlanetarySystem::Update`.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepPhase {
    /// Stars, planets and moons move to the end of the step.
    Celestials,
    /// Engines, air and ground act on every vessel.
    Forces,
    /// Vessels docked to each other move as one body.
    Composites,
    /// Single vessels move.
    Vessels,
    /// The new states become the current ones.
    Publish,
}
```

Planets come first, because their paths do not depend on ships, and ships need to know where the
planets will be at the end of the step and in the middle of it. Forces come before motion.
Docked ships move as one body (Volume 2, Chapter 15), and single ships last.

## One step

```rust
/// Computes one step, for a frame that took `frame` seconds of real time.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`].
pub fn advance(world: &mut World, frame: f64) {
    world.resource_mut::<Clock>().begin_step(frame);
    world.run_schedule(SimStep);
    world.resource_mut::<Clock>().end_step();
}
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
