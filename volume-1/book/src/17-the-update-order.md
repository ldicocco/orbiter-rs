# The Update Order

Two ships fly in formation, one behind the other, and each pilot looks at the other ship. In one
frame, the program moves the first ship and then the second one. The second pilot sees the first
ship where it is *now*. The first one saw the second where it *was*. At eight kilometers per second
and 60 frames per second, a ship moves 128 meters between two frames, and this is the size of the
disagreement.

Every simulation of moving things has to decide who moves first. Orbiter's answer is: nobody. In
this chapter ships come into our world and fall among the planets, and we look at the order in which
everything happens.

**In this chapter you will learn:**

- why every body has two states, and who may read which
- the phases of a step and the reasons for their order
- how a ship falls among bodies that move while it falls
- what a ship must remember so that no digits are lost
- how to prove that no two systems of a schedule race each other

## Nobody goes first

The disagreement sounds like a matter of beauty, so let us make it hurt. We tie the two ships
together with a rubber band. It is 100 meters long at rest, and it pulls when it is longer and
pushes when it is shorter:

```rust
{{#include ../../code/examples/ch17_order.rs:tether}}
```

The ships begin 100 meters apart and equally fast. Nothing pulls, nothing should happen. Now we move
them one after the other, as many first programs do:

```rust
{{#include ../../code/examples/ch17_order.rs:wrong}}
```

```text
{{#include ../../code/output/ch17_order.txt:1:4}}
```

The ship behind moves first, and overtakes the other one. When the ship in front looks for it, it
sees it 27.8 meters *ahead*:

![Above, ship A has moved when B looks at it. Below, both look at the places from the beginning of the step.](../images/ch17-race.svg)

So the band seems to be much too short, and it pushes. After ten seconds the pair is 3.6 meters per
second slower, although nobody has an engine. Newton's third law says that two bodies pull each
other with equal and opposite forces, and that is why a closed system cannot push itself. In our
program the two forces belong to two different moments. They are not equal any more, and the law is
broken. The faster the ships are, the more it is broken, and it does not help that both have the
same speed.

The cure is to let nobody see a half-finished world:

```rust
{{#include ../../code/examples/ch17_order.rs:right}}
```

```text
{{#include ../../code/output/ch17_order.txt:5:8}}
```

During a step, `State` is what everybody can read and nobody may change. All results go into
`NextState`. At the end, all bodies change over at once. If you know computer graphics, you know the
idea as **double buffering**: draw into a hidden picture, then exchange the two.

Compare the two functions once more. The wrong one was harder to write. A system that changes the
state of one ship while it reads the state of another needs `get_many_mut`, which checks that the
two are not the same, and it has to keep a list of ships on the side, because a query that is being
changed cannot be iterated. Rust does not know anything about physics, but it dislikes shared data
that change. Here this is the same thing.

## In Orbiter

The update of the original's world fits on half a page. This is `PlanetarySystem::Update`, without
its counters:

```cpp
for (i...) bodies      [i]->BeginStateUpdate();
for (i...) supervessels[i]->BeginStateUpdate();
for (i...) stars       [i]->RelTrueAndBaryState();
for (i...) stars       [i]->AbsTrueState();
for (i...) celestials  [i]->Update (force);
for (i...) vessels     [i]->UpdateBodyForces();
for (i...) supervessels[i]->Update(force);
for (i...) vessels     [i]->Update(force);
```

Line by line:

- `BeginStateUpdate` should prepare the second state. In the present version there is nothing to
  prepare, and the function is empty.
- `RelTrueAndBaryState` and `AbsTrueState` are our `Almanac::states_at`: the first goes from the
  moons to the stars and finds the barycenters, the second goes back down and adds up the positions.
- `Update` of the celestial bodies turns them and keeps their precession up to date.
- `UpdateBodyForces` adds up engines, air and wheels for every ship.
- A **supervessel** is what ships become when they are docked to each other. It falls as one body.
- `Update` of the vessels moves all others.

After that, plugins may look at the new states and correct them. Then `FinaliseUpdate` calls
`EndStateUpdate` for every body, and there we find the change-over: `S0` becomes a copy of `S1`.

The rule that nobody reads an unfinished state is only a habit in C++. A comment in `Vesselbase.h`
admits it: "Access is restricted to class instance during update phase to avoid race conditions.
(NOT ENFORCED YET)". In our port the signature of a system tells whether it sees `State` or
`NextState`, and in the next section the schedule says when.

## The phases of a step

We give the loops names:

```rust
{{#include ../../../crates/orbiter-sim/src/lib.rs:schedule}}
```

A **system set** is a name for a group of systems. When the plugin sets up the world, it chains the
five sets, so that each one waits until the one before has finished. A system then only has to say
to which phase it belongs.

![One step of the simulation. Each phase needs the results of the one before.](../images/ch17-order.svg)

Why this order and not another?

- **Celestials first.** Planets and moons do not care about ships, so nothing is missing when they
  move. And ships need to know where they will be. A method like RK8 looks at the pull of the Moon
  at 13 moments of the step. That is only possible if the end is known.
- **Forces before motion.** The push of an engine is a part of the acceleration. In this volume the
  phase is empty.
- **Composites before vessels.** A docked ship does not fall by itself. It goes where the whole
  structure goes.
- **Publish last,** when everybody is ready.

## Falling among moving bodies

After the planets have moved, a system in the first phase makes a note of everything that pulls in
this step:

```rust
{{#include ../../../crates/orbiter-core/src/flight.rs:field}}
```

An `Attractor` has the two states of its body, at the beginning and at the end. `lumps` is the field
of Chapter 15. A body gets one if its entity has the component `Uneven`, and without it, it is a
ball. This is how the original's option *Nonspherical gravity sources* looks in an ECS: not a flag
that everybody has to ask, but a component that is there or not.

Between the two ends we need a path. Our cubic curve from Chapter 11 is made for this, because it
uses the velocities as well:

```rust
{{#include ../../../crates/orbiter-core/src/flight.rs:seen}}
```

The original does it differently. It knows that bodies move on circles, more or less. So it averages
the *directions* at the two ends and the *distances* of the two ends, each on its own, and gets a
good guess for the middle of the step. It then takes the half in which the wanted moment lies, and
repeats. After less than one hundredth of the step is left, it goes straight on. `ch17_inside`
compares both with the theory, for the longest step that Orbiter knows, one frame at a warp of
100,000:

```text
{{#include ../../code/output/ch17_inside.txt}}
```

For planets and large moons the curve is far better. For Phobos, which covers 22 degrees of its
circle in this one frame, halving wins. Neither matters much, and the reason is in the next
function:

```rust
{{#include ../../../crates/orbiter-core/src/flight.rs:acceleration}}
```

A ship near Phobos describes its flight relative to Phobos. If the curve puts Phobos 500 meters
beside its true place, the ship moves along with it and notices nothing. Only the others are seen
from a slightly wrong place, and all that remains of them is a tide.

## What a ship remembers

There is one more reason to describe a flight relative to the nearest body. The global frame has its
origin at the center of the solar system. At the distance of the Earth, two neighboring `f64`
numbers are 0.03 millimeters apart. At normal speed, a ship in a low orbit moves 128 meters per
frame, and its *velocity* changes by 14 centimeters per second. Each addition is rounded to 0.03
millimeters, 60 times per second, for hours. Chapter 3 showed what happens then: the errors march.

The original meets the problem as it does with time. A position has a base and an increment, and
after 100,000 small steps the increment moves to the base. We choose the other way out. A ship
remembers its state relative to the body that it orbits, and there the grain of an `f64` is a
nanometer:

```rust
{{#include ../../../crates/orbiter-sim/src/ships.rs:ship}}
```

The global `State` is what all others see, and it is computed anew in every step. Its rounding error
never gets back into the flight.

`Flight` in `orbiter-core` does the physics. It is Chapter 14 in a few lines, with the choice of a
method from Chapter 9:

```rust
{{#include ../../../crates/orbiter-core/src/flight.rs:flight}}
```

`from_strongest` looks which body pulls the most at the end of the step. When a ship leaves the
Earth for the Moon, this answer changes on the way, and the ship then describes the same flight as
seen from the Moon. The path has no bend there. The change is a change of words.

The rest is the part that knows the ECS. What a ship and its flight look like there is written once,
and every system that moves ships can use it. Volume 2 will have a second one:

```rust
{{#include ../../../crates/orbiter-sim/src/ships.rs:voyage}}
```

```rust
{{#include ../../../crates/orbiter-sim/src/ships.rs:fall}}
```

A new ship has no `Orbits`. Neither has a ship whose planet has been removed, because Bevy took the
component away. For both, `Flight::new` looks for the strongest body, and the flight goes on. If the
reference has changed, `end` does not write into the world but into a list of `Commands`. Bevy
executes them before the next phase begins. `begin` calls `flight_of`. If the ship hits the ground
in this step, it also turns it into one that stands there. That is why it can answer `None`, and the
ground comes in Chapter 19. (`neighborhood` is a question of ships that feel air or stand on the
ground. It belongs to Volume 3. And `flight_around` is for the ships of recorded flights, in Volume
4.) `Without<Attitude>` leaves out all ships that can turn. There are none in this volume. The
system calls `after_any` and not `after`, which makes a difference only for very long steps. They
have a chapter of their own, the next one.

And to put a ship into the world:

```rust
{{#include ../../../crates/orbiter-sim/src/ships.rs:launch}}
```

## One step per frame

In Chapter 16 we saw `advance`. It runs `SimStep` once per frame. Readers who know Bevy may ask why
it is not in `FixedUpdate`, the schedule made for physics. `FixedUpdate` runs in steps of equal
length, as often as they fit into a frame. For a jumping plumber this is right. But at a time warp
of 100,000, one frame covers 28 minutes, and 60 frames 28 hours. Steps of a sixtieth of a second
would mean a hundred thousand of them per frame. So Orbiter makes the step as long as the frame, and
leaves the rest to the integrators.

The price is that a flight depends on the frame rate. One revolution at a warp of 100, on computers
of different speed, compared with the one at 60 frames per second:

```rust
{{#include ../../code/examples/ch17_order.rs:flight}}
```

```text
{{#include ../../code/output/ch17_order.txt:10:17}}
```

The same steps give the same flight, to the last bit. Other steps give another one. Mostly the
difference is a few hundredths of a millimeter after 42,000 kilometers. The exception is funny: the *fastest*
computer has the largest error. Its steps are shorter than half a second, and for those the
original's table chooses RK2 with substeps of a tenth of a second (Chapter 9). For the way of 22
centimeters per revolution nobody will complain. But whoever compares two flights should know about
it, and tests and recordings should set a fixed step.

## Two systems at once

Bevy looks at the parameters of all systems and runs two of them at the same time if they do not
disturb each other: many may read the same component, but only one may write. Two systems that would
disturb each other run one after the other. But in *which* order, if nobody has said so? Bevy takes
any. Today it may be the right one, and tomorrow, after an unrelated change, the other.

Such a pair is called **ambiguous**, and it is the most unpleasant kind of error: a race without a
crash. In the first phase we have two systems. One moves the planets and writes `NextState`, the
other one reads it for the attractors. If the second one runs first, all ships fly through the
planets of the previous step, and nothing looks wrong.

Bevy can find these pairs, but one has to ask. We do it in a test:

```rust
{{#include ../../../crates/orbiter-sim/src/ships.rs:test_order}}
```

Remove the line `.after(move_celestials)` from the plugin, and the test fails with the words
"conflicting data access" and "indeterminate execution order". This test does not run the physics.
It checks the *plan*, and it finds the error also on a day when the order happens to be right.

What about running many ships in parallel? `fall` could do it, because no ship writes what another
one reads. But is it worth it? On the Mac on which this book is written, one ship among 33 bodies
needs 2 microseconds per frame at normal speed, and 92 at the highest warp. Orbiter's largest
scenario has ten ships. We keep one simple loop, and remember where the door is.

## At work

All numbers in this chapter come from two programs:

```sh
cargo run --release -p volume-1 --example ch17_order
cargo run --release -p volume-1 --example ch17_inside
```

In the first one, the flight takes place in the complete solar system: 33 bodies move, all of them
pull at the ship, and the ship describes everything relative to the Earth. The program contains no
physics at all. It fills the world, launches a ship and calls `advance`.

## How we know

- **Alone with one body** a `Flight` must follow Kepler. After 100 minutes in steps of 20 seconds,
  it is less than a centimeter away.
- **It does not matter to whom a flight refers.** A ship goes around the Moon for two hours, once
  described relative to the Moon and once relative to the Earth, while both move through space at 30
  kilometers per second. The two paths agree within a centimeter:

  ```rust
  {{#include ../../../crates/orbiter-core/src/flight.rs:test_center}}
  ```

- **In the world** of the ECS, a ship that goes around a planet with a moon and a star is, after 100
  minutes, between 0.1 and 20 meters from Kepler's orbit. The upper limit tests the ship, the lower
  one tests that the others pull at all.
- **Orphans.** When the planet is removed, the ship falls around the star from the next step on.
- **Order.** One test writes down the phases as they run, one lets Bevy search for ambiguous pairs,
  and one repeats a flight with irregular steps and compares every bit.

## What it leaves out

- **The change of the original's reference.** It changes at the same places as ours, but it
  integrates in the global frame, so there it only matters for the instruments.
- **Forces of the ships themselves.** The phases `Forces` and `Composites` are empty until Volume 2.
- **Very long steps.** At a warp of 100,000 a low orbit has three steps per revolution. The
  integrators divide each of them by ten at most. Is that enough? This is the question of the next
  chapter.

## Summary

- Whoever moves bodies one after the other breaks Newton's third law. During a step, everybody reads
  `State` and writes `NextState`.
- The phases of a step are those of the original: planets and moons, forces, composites, ships,
  publish. Each one needs the one before.
- Inside a step, bodies move on cubic curves between their two states.
- A ship remembers its state relative to the body that pulls the most. There the numbers are small
  and their digits fine. The global state follows from it.
- There is one step per frame, however long it is. The same steps give the same flight, bit by bit.
- Ambiguous pairs of systems are races. Bevy finds them if a test asks.

## Exercises

1. The world asks the almanac for a *date*, a number near 61,000 in days. How many seconds is the
   distance to the next `f64`? How far does the Earth move in this time, and how far does the Moon
   relative to the Earth? Why does a ship near the Earth notice nothing? *Hint:* `f64::next_up`
   gives the neighbor.
2. Change `one_after_the_other` so that the two ships take turns in going first. Does the pair still
   accelerate by itself? What do you see if you look at the distance? *Hint:* the parity of a frame
   counter is enough.
3. A black box should write down the time and the height of a ship in every step. In which phase
   must it run, and must it note `clock.now()` or `clock.next()`? Write it both ways, and compare
   with Kepler. *Hint:* there are two right answers and two wrong ones.
4. Take the comet from Exercise 4 of Chapter 16 and add it to the test for races. What does Bevy
   say? Repair it in two ways: with an order, and with a filter. *Hint:* two queries for
   `&mut NextState` do not disturb each other if no entity can be in both.
5. The Earth has the component `Uneven` if you give it one. Launch two ships into the same orbit in
   two worlds, one with it and one without. How far apart are they after one revolution at normal
   gravity? *Hint:* `Harmonics::zonal` with only $J_2$ is enough, and its size is in Chapter 15.
