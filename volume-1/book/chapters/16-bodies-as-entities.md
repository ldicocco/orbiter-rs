# Chapter 16 · Bodies as Entities

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 11 and 14. *Orbiter:* `Src/Orbiter/Body.h`, `Celbody.h`, `Psys.h`.
> *Programs:* `ch16_world`.

In Orbiter, a planet is a `Planet`, which is a `CelestialBody`, which is a `RigidBody`, which is
a `Body`, and a ship is a `Vessel`, which is a `VesselBase`, which is a `RigidBody`. Each layer
adds data and virtual functions, and a file of eleven thousand lines at the end of the chain
knows everything about everything. This chapter cuts the tree into pieces and lets each body
pick the ones it needs.

**In this chapter you will learn:**

- how a class hierarchy becomes a set of components
- what Bevy's ECS offers without a window
- how bodies refer to each other, and what happens when one disappears
- how to keep the order of bodies deterministic
- why the simulation has a schedule of its own

## From classes to components

![Bodies are entities with components. What a class hierarchy would inherit, an entity collects.](../images/ch16-entities.svg)

| Original | Component |
|---|---|
| `Body::s0`, `Body::s1` | `State`, `NextState` |
| `Body::mass`, `size` | `Mass`, `Radius` |
| `CelestialBody::cbody` | `Orbits(Entity)`, a relation |
| `CelestialBody` ephemeris functions | the `Almanac` of Chapter 12 as a resource, or a component for each body |
| `CelestialBody` rotation | `Spin` |
| `RigidBody::gfielddata` | nothing: every ship feels all bodies (Chapter 14) |

`State` and `NextState` exist, in `orbiter-sim`:

```rust
/// Where a body is and how fast it moves, in the global frame of the original
/// (left-handed, in meters, with the center of the solar system as its origin).
///
/// During a step this is the state at its beginning, and nobody changes it: all systems
/// see the same instant. C++: `S0`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
#[require(NextState)]
pub struct State {
    /// The position, in meters.
    pub position: DVec3,
    /// The velocity, in meters per second.
    pub velocity: DVec3,
}

/// The state at the end of the step, written by the system that moves the body.
/// C++: `S1`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct NextState(pub State);
```

Because `State` *requires* `NextState`, no body can have one without the other.

## Relations

"The Moon orbits the Earth" is a relationship between entities. Bevy keeps both directions in
step, and despawning the Earth can take the Moon along or leave it alone, as we choose.

## Order

An ECS does not promise an order of iteration. Sums of rounded numbers depend on the order, and
a simulation should give the same result twice. So the bodies keep their index in the `System` of
Chapter 10, and all sums follow it.

## A world without a window

`orbiter-sim` uses `bevy` without default features: entities, systems, schedules and
resources, but no renderer. A test creates an `App`, adds the plugin, and calls `advance`. The
chapter fills this world with the solar system from the configuration files.

## At work

`ch16_world` builds the solar system for a date and prints its tree.

## Open questions

- One `Almanac` for all bodies computes the barycenters easily, because it sees the whole family of a
  planet. A component for each body is easier to inspect and to replace by a plugin (Volume 4,
  Chapter 10). With at most 50 celestial bodies, speed does not decide.
