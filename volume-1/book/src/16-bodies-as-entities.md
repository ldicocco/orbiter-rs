# Bodies as Entities

What is a planet, for a program? In Chapter 10 it was a line in a list. In Chapter 11 it was a sum
of oscillations, in Chapter 13 an angle that grows, in Chapter 14 a source of gravity. Every chapter
took the part that it needed and ignored the rest. That worked because nothing had to live longer
than one calculation.

A simulator is different. Its Earth exists as long as the program runs. It has a place now and
another one in a moment. The Moon goes around it, a ship falls toward it, the camera looks at it,
and none of them should have to know what the others do with it. This chapter builds the world in
which the Earth exists: 33 bodies from the files of the original, in a program without a window.

**In this chapter you will learn:**

- why a tree of classes does not fit the things of a simulator, and what replaces it
- what an entity component system stores, and how it finds what you ask for
- how bodies refer to each other, and what happens when one of them disappears
- why the order of a query is not to be trusted, and where we need one
- how to run a world without a window

## A tree of classes

The original answers the question with inheritance. A planet *is a* celestial body, which *is a*
rigid body, which *is a* body:

![The classes of the original. Every arrow points to the class from which another one inherits.](../images/ch16-classes.svg)

At the top this looks natural. Everything has a place and a mass, so `Body` has them. Everything
that gravity moves can be integrated, so `RigidBody` does it. But follow the arrows down, and the
trouble begins. A `CelestialBody` is a `RigidBody`, so the Sun has a method for the integration of
its path, and inertia for its rotation, although a theory moves it. A surface base is a `Body`, so
it has a velocity that somebody must keep up to date. And whatever is true for ships, but not for
all of them, has no place in the tree. It goes into `Vessel`. The file `Vessel.cpp` has 11,779
lines.

The tree has to decide what is most important about a thing, and then everything else must follow
that decision. "Is moved by a theory", "has an atmosphere", "stands on the ground" and "is lit by
the Sun" are four different questions. No tree can have all four at its root.

An **entity component system**, ECS for short, does not decide. Each answer becomes a piece of data
of its own, a **component**. A body is an **entity**: a number, and the components that belong to
it. What a body *is* follows from what it *has*:

![Four entities and their components. Nothing says that the Moon is a moon, except that it orbits something that orbits something.](../images/ch16-entities.svg)

The third word is **system**. It is a function that says which components it wants, and gets all
entities that have them. A system that moves things asks for a state. It does not care whether it
gets a planet or a ship.

This is the vocabulary of Bevy, and you have probably used it to move sprites. There is nothing in
it that is about games, or about pictures.

## The components of a body

Here is what the original's classes become:

| Original | Component |
|---|---|
| `Body::s0`, `Body::s1` | `State`, `NextState` |
| `Body::mass`, `Body::size` | `Mass`, `Radius` |
| `CelestialBody::cbody`, `secondary` | `Orbits`, `Satellites` |
| `CelestialBody::rot_T` and many others | `Rotation`, which holds the `Spin` of Chapter 13 |
| the class itself | `Celestial` |

The first line needs the next chapter to make sense. Here it is enough that a state is a position
and a velocity, and that there are two of them, one for the beginning of a step and one for its end:

```rust
{{#include ../../../crates/orbiter-sim/src/lib.rs:state}}
```

The attribute `#[require(NextState)]` is worth a look. Whoever gives an entity a `State` gives it a
`NextState` too, without doing anything. In the original, a constructor would do that. A component
has no constructor that everybody must call, so it says what it cannot live without.

The other components are as small as they look:

```rust
{{#include ../../../crates/orbiter-sim/src/celestials.rs:components}}
```

Why is `Mass` a type of its own, and not just an `f64`? In a query the type is the name. There is no
other way to say "the mass" than to have a type for it. It also has a pleasant side effect: a mass
can no longer be confused with a radius.

What did *not* become a component? The name of the theory, the error limit, the elements for an
epoch. They are needed once, when the world is built, and then they are inside the theories. A
component is for what somebody asks again and again.

## Who goes around whom

In the original, the Moon has a pointer to the Earth, and the Earth has an array of pointers to its
moons. Each side can be wrong on its own. In Chapter 10 we had an index into a list, in one
direction only. An entity can do better. Bevy has **relationships**: a pair of components of which
you write one, and Bevy keeps the other.

```rust
{{#include ../../../crates/orbiter-sim/src/celestials.rs:relation}}
```

Insert `Orbits(earth)` into the Moon, and the Moon appears in the `Satellites` of the Earth in the
same moment. Change it, and the Moon moves from one list to the other. The field of `Satellites` is
private, so no code outside of this module can write into the list and break the agreement.

A pointer has a second weakness: it does not know when its target dies. The original has a function
for this fear. Before its map uses the body that it remembered, it asks `isObject`, which goes
through the list of all bodies to see whether the pointer is still among them. An `Entity` is not a
pointer but a number with a **generation**. When an entity is removed, its place can be used again,
but with the next generation. An old `Entity` does not find the new inhabitant by mistake. It finds
nothing, and `get` returns `None` or an error that you must handle.

And what should happen to the Moon if the Earth disappears? Bevy can remove all children together
with their parent. For the parts of a ship this is right, and the attribute for it is
`linked_spawn`. For a moon it is not. We leave it out, so the Moon only loses its `Orbits`. We will
try it below.

## The sky

Now somebody has to move the bodies. In Chapter 12 the `Almanac` computed them all in one go, and
there was a reason for it: a theory gives the *barycenter* of a planet and its moons, and to find
the planet itself, one must know where all its moons are. So the theories cannot be split among the
entities. They stay together, in a **resource**. This is Bevy's word for something that exists once
in the world and belongs to nobody in particular:

```rust
{{#include ../../../crates/orbiter-sim/src/celestials.rs:sky}}
```

The almanac returns a list in the order of the catalogue, and `entities` tells to whom the entries
belong. A function fills the world:

```rust
{{#include ../../../crates/orbiter-sim/src/celestials.rs:spawn}}
```

The promise of Chapter 10 pays off for the second time. A parent comes before its children in the
catalogue, so when the Moon arrives, `entities[parent]` is already there. (`Envelope` is the air of
a body and `Terrain` are its mountains. Both belong to Volume 3.)

After that, a single system moves everything in the sky:

```rust
{{#include ../../../crates/orbiter-sim/src/celestials.rs:move}}
```

Read its parameters like a contract. It reads the `Sky` and the `Clock`. It writes `NextState`, but
only of entities that are `Celestial`. It says nothing about `State`, so it cannot even see it. Bevy
uses this contract to decide which systems may run at the same time, and we use it as documentation
that is never out of date.

What is this `Paths`? One call of all theories takes some 55 microseconds on the Mac on which this
book is written. That is less than half a percent of a frame, and for most of this book the function
asked them at every step. The original does not dare to: as we saw in Chapter 11, it computes
samples some minutes apart and lays a curve through them. In the end we do something similar.
`Paths` holds a curve for each body, a polynomial that is good for some hours or days, and the
theory is asked only when a new piece begins. How this works, and why it became worth the trouble,
is told in Volume 4, Chapter 13. You can read on as if `on` were `at`: the difference is a few
centimeters at most.

## In which order?

Where does Bevy store all this? In tables. All entities with the same set of components share one,
with a row for each entity and a column for each component:

![Two of the tables in which Bevy stores the bodies. Mercury and the Moon share one, because both go around something and have no satellites.](../images/ch16-tables.svg)

It is a good layout. A query for `Mass` and `State` finds the tables that have both columns, and
runs down the rows. But look at what decides the place of the Moon: it is in the table of Mercury
and Venus, because nothing goes around it. If the Moon gets a satellite, or a ship in its orbit, it
moves to another table. And if the program marks a body because the user has clicked on it, that
body moves, too.

So the order of a query depends on the history of the world. Bevy does not promise any order, and
says so. Mostly that does not matter. It matters when we add numbers:

```rust
{{#include ../../code/examples/ch16_world.rs:order}}
```

The same sum, once in the order of the query and once in the order of the catalogue. `iter_many`
goes through a list of entities and looks up each one. Then the program gives the Sun a component
`Selected`, as a click of the mouse might do, and adds up again. (It does this with a copy of the
bodies in an empty world. In a world with a library around it, the order would change with every new
version of the library, and then this page would be wrong.)

```text
{{#include ../../code/output/ch16_world.txt:38:45}}
```

The query begins with the Sun. Then comes the table of Mercury, Venus and the moons, and the Earth
has to wait until the end, with the other planets that have moons. The first sum happens to be that
of the catalogue. After the click the Sun is the last to be added, and the last digit has changed,
although the ship is pulled by exactly the same bodies at exactly the same places. Chapter 3
explained why: every sum is rounded, so $(a + b) + c$ is not always $a + (b + c)$. Only the order of
the catalogue is certain to give the same number twice.

One unit in the last digit is nothing for a pilot. It is a disaster for a simulator that wants to
repeat a flight. In Chapter 14 we saw paths on which an error grows by a factor of ten every few
days, and there a click of the mouse would decide where the ship ends. Therefore we have a rule: **whoever
adds up something about all bodies goes through `Sky::entities`.** In the original the order is safe
by itself, because its lists are arrays.

## A world without a window

`orbiter-sim` has this line in its `Cargo.toml`, by way of the workspace:

```toml
bevy = { version = "0.20.1", default-features = false }
```

Without its default features, Bevy is a library for entities, systems and schedules. There is no
window in it, no renderer and no sound, and it runs where no screen is.

```rust
{{#include ../../code/examples/ch16_world.rs:world}}
```

`without_air` takes the atmospheres and the mountains away, because this volume does not need them
yet. There is no call of `app.run()`. In a game, `run` starts a loop that ends with the program. We
do not want a loop. We want a world that takes a step when we say so:

```rust
{{#include ../../../crates/orbiter-sim/src/lib.rs:advance}}
```

`advance` tells the clock how long the frame was and runs one schedule. (`playback::leap` is for
recorded flights, in which the date can jump. It does nothing before Volume 4.) A **schedule** is a
list of systems with an order. Bevy has several, and runs them once per frame: `Update`,
`FixedUpdate` and others. `SimStep` is our own, and nobody runs it except this function. A test
calls it a thousand times in a row, the program with a window calls it once per frame, and a program
that computes a flight to Mars calls it as fast as it can. Which systems are in it, and in which
order, is the subject of the next chapter.

## At work

`ch16_world` builds the solar system for today, the day on which this chapter was written, and
prints it:

```sh
cargo run --release -p volume-1 --example ch16_world
```

```rust
{{#include ../../code/examples/ch16_world.rs:tree}}
```

This is the same tree as in Chapter 10. There, the function had to search the whole list for the
children of a body. Now the body knows them.

```text
{{#include ../../code/output/ch16_world.txt:1:33}}
```

These are not the mean distances from a table. They are the distances at midnight on December 29, 2026.
The Earth is 0.9834 astronomical units from the Sun and moves at 30.28 kilometers per second, faster
than its average of 29.8: in five days it has its perihelion.

Entities can be asked questions for which nobody has prepared a list. Which moons are larger than
the planet Mercury?

```rust
{{#include ../../code/examples/ch16_world.rs:moons}}
```

```text
{{#include ../../code/output/ch16_world.txt:35:36}}
```

There is no component that says "moon". A moon is something that orbits something that orbits
something, and the query `in_orbit` answers the second half of that sentence. In the original,
"planet or moon" is a question of the class, and both are a `Planet`.

At last, the end of the world. Two copies of the solar system run for thirty days. In one of them,
the Earth is gone from the beginning:

```rust
{{#include ../../code/examples/ch16_world.rs:gone}}
```

```text
{{#include ../../code/output/ch16_world.txt:47:49}}
```

The Moon has lost its `Orbits`, and it does not mind. It goes on around an empty place, exactly as
before. This is not an error of the ECS, it is a property of our sky. A theory is a formula for the
date. It does not ask who is there. The original would do the same, if it could remove a planet.
Only ships feel gravity in this simulator, and in the next chapter they will.

## How we know

- **Bodies move with the clock.** A small world with a star, a planet and a moon on circles needs no
  files. After 24 steps of an hour, the moon must be where Kepler's formula says, relative to the
  planet, to 12 digits:

  ```rust
  {{#include ../../../crates/orbiter-sim/src/celestials.rs:test_clock}}
  ```

- **The center of mass rests.** The sum of all positions times their masses must stay zero, within
  ten micrometers. It would not if the world had mixed up the order of the almanac and that of its
  entities.
- **Relations.** The planet knows its moon, and the moon its planet. When the planet is removed, the
  moon has no `Orbits` any more and still arrives at the same place.
- **The numbers** themselves come from the almanac, and Chapters 11 and 12 have tested it against
  the positions of JPL.

## What it leaves out

- **Bodies that gravity moves.** An asteroid without a theory gets a mean orbit from its file. The
  original has the beginning of an integration for celestial bodies, but it does not finish it.
  Exercise 4 adds a comet of your own.
- **Changes while the world runs.** `Mass` and `Radius` are components that a program can change.
  The almanac has its own copy of the masses, for the barycenters, and does not notice.
- **What does not turn.** `Rotation` is a description. The attitude at a date is computed when
  somebody asks for it, because only the picture and the ships on the ground need it.
- **Everything about ships.** They come next.

## Summary

- A tree of classes has to choose one property as the most important. Components do not choose: a
  body is what it has.
- A relationship is a pair of components. We write `Orbits`, and Bevy keeps `Satellites` in
  agreement with it.
- An `Entity` whose body is gone finds nothing. It never finds somebody else.
- The theories of all bodies stay together in the resource `Sky`, because a planet's place depends
  on all its moons.
- A query has no promised order, and a sum of rounded numbers depends on it. Sums over all bodies
  follow the catalogue.
- Bevy without its default features is a world without a window. `advance` moves it by one step.

## Exercises

1. Write a system that prints the chain from Triton up to the Sun, by following `Orbits`. Then find
   the function of Bevy that does it for you. *Hint:* look for "ancestors" in the documentation of
   `Query`.
2. Which bodies have the most satellites, and how much mass goes around each planet, as a part of
   the planet's own? For which planet is this part the largest? *Hint:* a query for
   `(&Name, &Mass, &Satellites)`, and a second one for the mass of a satellite.
3. Give the Moon a satellite and print the order of a query before and after. Which bodies change
   their places? *Hint:* any entity with `Orbits(moon)` will do.
4. Add a comet that the catalogue does not know: Halley, with the elements $a$ = 17.86 AU, $e$ =
   0.9679, and its perihelion on February 9,
   1986. Write a component for its orbit and a system for `SimStep`, without changing the library.
         How far from the Sun is it today? *Hint:* `Orbit::state_at` wants the seconds since the
         time to which the elements belong, and the comet needs a phase of the step.
5. Make a relation with `linked_spawn` and build a ship with two tanks. Show that both tanks are
   gone after the ship is. Why is this right for a tank and wrong for a docked ship? *Hint:* the
   attribute belongs to the side that has the list.
