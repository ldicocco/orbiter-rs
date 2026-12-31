# What Is a Vessel?

The file `Vessel.cpp` of the original has 11,779 lines. It knows about engines and tanks, wings and
wheels, docking ports, radios, animations, exhaust smoke and the flight recorder. No wonder: in
Orbiter, everything that is not a star, a planet or a moon is a vessel. A glider is one, and so is a
space station, a satellite, or an empty fuel tank that somebody has dropped.

What do all these have in common? Surprisingly little. In this chapter we take the giant apart, and
look at what remains when we put only the necessary pieces together again.

**In this chapter you will learn:**

- which data every ship has, and which only some
- how a text file describes a ship
- how the parts of a ship become entities of their own
- what a ship's module may do, and when it is asked
- in what order forces are collected and used
- why the push of the engines is computed only once per step

## What every ship has

Think about what our simulator already asks of a ship. Volume 1 asked where it is and how fast it
moves. Chapter 1 asked how it points, and Chapter 2 how hard it is to turn. Everything else is
optional. A ship *may* have tanks. It *may* have engines, and if it has some, there may be one or
fifty of them. A station has docking ports and no engine. The empty tank has nothing at all.

So there is a short list of facts that every ship needs, and several lists of parts, which may be
empty. We call the whole description a **design**. Four of its lists belong to the next volume: the
flames and puffs of the engines, and what the air and the ground can touch. The last ones, from
`ramjets` on, are for the large ships of Volume 4, and for ships that other people add:

```rust
{{#include ../../../crates/orbiter-core/src/vessel.rs:design}}
```

A design is not a ship. It is what all ships of one class have in common, such as all Delta-gliders.
A flight has one design for the class `DeltaGlider`, and perhaps five ships that were built from it.
The original has no such type. It makes a ship first, and the ship then describes itself with a
hundred function calls.

The `Default` is worth a look. An author who forgets a line gets a ship that is 10 meters large and
has a mass of 1000 kilograms. If the moments of inertia are missing, the size has to do: twice the
size about the two long axes, and once the size about $z$. The unit is wrong, because meters are not
square meters, so this is no more than a guess. We take over the numbers, because old add-ons rely
on them.

## Tanks and engines

The two most important kinds of parts need only a few numbers:

```rust
{{#include ../../../crates/orbiter-core/src/vessel.rs:propulsion}}
```

An engine has a place, a direction and a largest thrust, and Chapter 2 told us what to do with them:

```rust
{{#include ../../../crates/orbiter-core/src/engine.rs:engine}}
```

What the exhaust speed means, and where the propellant goes, is the subject of the next chapter. For
the moment it is enough that a running engine empties a tank.

Look at the field `tank`. In a design, the parts refer to each other by their number in the list.
This is simple and easy to write down, but it works only as long as nobody removes a part from the
middle of a list. A design never changes, so it is good enough here. In the world of the simulation
we will do better.

Thrusters rarely work alone. To lift the nose, a ShuttlePB fires four of its small thrusters, two in
front that push up and two behind that push down. Such a team is a **group**. The original has 15
kinds of groups with a fixed meaning, and the pilot commands groups, never single thrusters. (We add
two for ships of Volume 4: engines that breathe air, and engines that turn. In the original they are
the private matter of one ship. `Own` is for what a ship that is written as a script adds.)

```rust
{{#include ../../../crates/orbiter-core/src/vessel.rs:group}}
```

A design needs to say only which thrusters belong to which group. A thruster may be in several of
them. The one at the front right that pushes up is in "nose up", in "bank left" and in "up".

## A ship in a text file

LDEF, the satellite from Chapter 2, is described by a text file, `Config/Vessels/LDEF.cfg`. Among
others, it has these lines, with the keys on the left and the values on the right:

```text
Size = 12.0
Mass = 2500
Inertia = 11.7 11.7 2.85
PropellantResource1 = 50
ISP = 97654321
MaxAttitudeThrust = 500
```

The real LDEF had no engines. This one has a tank of 50 kilograms, and an exhaust speed of a third
of the speed of light, so that it can be moved about for a very long time. The file does not say
where its thrusters are. One line about the thrust is enough, and the simulator arranges them by
itself:

```rust
{{#include ../../../crates/orbiter-core/src/vessel.rs:small}}
```

Six thrusters in the center move the ship along its axes. Six pairs, as far away from the center as
the size says, turn it. The two thrusters of a pair push in opposite directions, so their forces
cancel, and their torques add up.

The reader of these files needs nothing new. Chapter 10 of Volume 1 has built the tools, and here
they are asked for one key after the other:

```rust
{{#include ../../../crates/orbiter-core/src/vessel.rs:read}}
```

The first lines and those about modules are for later: a class can also have a file of a new kind,
which says more, or it can belong to a program that somebody has added (Volume 4, Chapter 10).

A class can name another one as its base. Then the file of the base is read first, and the lines of
the class itself come after it and replace what they repeat. A class whose file is missing is an
error, as in the original. A scenario with an unknown ship is not worth starting.

## Ships that are programs

The file of the ShuttlePB is even shorter. It has a name, and the line `Module = ShuttlePB`. The
rest is a program: a library for Windows whose C++ code the simulator calls. The author of a ship
writes functions with fixed names, and four of them matter most:

- `clbkSetClassCaps` is called once and describes the ship: its mass, its tanks, its thrusters.
- `clbkPreStep` and `clbkPostStep` are called in every step, before and after everything has moved.
  Here a ship does what only this ship can do. It moves its landing gear, watches the temperature of
  its hull, or lets something fail.
- `clbkConsumeBufferedKey` is called when somebody presses a key. The ship may take it, and then the
  simulator does not see it.

We cannot call a Windows library from macOS, and we would not want to. But the source code of these
ships is part of the original, and what `clbkSetClassCaps` does is not really a program. It is data
in the clothes of a program. In Rust we write it as data:

```rust
{{#include ../../../crates/orbiter-core/src/ships.rs:pb}}
```

This is the complete ShuttlePB. The four functions `pb_flames`, `pb_jets`, `pb_airframe` and
`pb_gear` describe its fire, its wings and its feet. They have to wait for Volume 3. The closures
`engine` and `small` save us from repeating what all its engines share. The indices are those of the
original, and they must not change: old scenarios store the levels of the engines by their number.

A mistake in such a table is hard to see. If one thruster of "nose up" pushed to the wrong side, the
ship would still fly, and only feel a little odd. So we let a test compare the groups with their
names:

```rust
{{#include ../../../crates/orbiter-core/src/ships.rs:test_groups}}
```

A turning group must have no force, and its torque must point along the right axis. A moving group
must have no torque. (The retro engines have a test of their own.) A ship may have no main engines
or none for hovering, but it must be able to turn to all sides. `fleet` lists all ships that we have
ported, so the Delta-glider is on trial here, too. Its three hover engines are not alike, and the
author of the original has chosen the thrust of the two rear ones so that they balance the one in
front.

## Parts as entities

Now we build ships from designs. In the original, a vessel is one large object with arrays of tanks,
thrusters and ports. We make each part an entity of its own:

![A ship is an entity, and its tanks, thrusters, groups and ports are entities that belong to it. A dashed line is a reference.](../images/ch03-components.svg)

What ties them to their ship is a relationship, the tool that already tied the moons to their
planets in Volume 1:

```rust
{{#include ../../../crates/orbiter-sim/src/vessels.rs:parts}}
```

There is one difference. The relationship between a moon and a planet did not say what happens to
the moon when the planet disappears. A tank without its ship makes no sense, and so `linked_spawn`
tells Bevy to remove the parts together with the ship. The compiler and Bevy now guarantee what the
original does by hand in its destructor, with a dozen calls such as `ClearThrusterDefinitions`.

The parts themselves are small components:

```rust
{{#include ../../../crates/orbiter-sim/src/vessels.rs:tank}}
```

`Thruster` contains the `Engine` that we have seen above. It never changes in flight. `Throttle`
changes all the time, and so it is a component of its own. A system that draws the flames of the
engines will want to read only the throttles, and a system that moves the levers has no business
with the place of an engine.

`FedBy` replaces the number of the tank. An `Entity` keeps its meaning when other parts come and go,
and if the tank itself is gone, the engine finds nothing and stops.

The function `equip` builds all of this from a design:

```rust
{{#include ../../../crates/orbiter-sim/src/vessels.rs:equip}}
```

You need not understand every line yet. Some of the parts belong to later chapters: `Pilot` to
Chapter 5, `Shape` and `AnimationStates` to Chapter 6, and the radios to Chapter 14. `Wings`, `Feet`
and `Fire` belong to Volume 3. The functions `furnish` and `fit` add what only some ships have, such
as a cabin with air or lamps. They are for Volume 4.

The order of the loops matters. The tanks come first, so that the thrusters can refer to them, and
the thrusters come before the groups. Bevy keeps the parts in the order in which they were added, so
thruster 5 of the design is thruster 5 of the ship.

Is this wasteful? A Delta-glider now consists of 40 entities instead of one object. We have measured
it on a laptop, with a hundred gliders and all their main engines running among the planets of the
solar system. We could not see a difference to a hundred ships without parts. The planets need more
time than all the tanks.

And the gain? A station has no thrusters, so no system that deals with thrusters ever sees it. A
window that lists all tanks in the world needs one line, `Query<(&Name, &Tank)>`. A damaged thruster
can get a component `Broken` some day, without a change to any type that exists.

## The module is a plugin

One thing is still missing: the code that only one ship has. In the original it lives in a class
that is derived from `VESSEL2`, `VESSEL3` or `VESSEL4`, and overrides `clbkPreStep`. With Bevy we
need no base class. A module is a plugin, and its functions are systems that ask only for their own
ships:

```rust
{{#include ../../code/examples/ch03_vessel.rs:module}}
```

The empty component `Thrifty` is a **marker**. It holds no data and only says "this ship is one of
ours". The filter `With<Thrifty>` does the rest, and the system never meets another ship.

The module does not touch the thrusters itself. It asks for a `Helm`, which knows how to find the
group of a ship and moves its levers:

```rust
{{#include ../../../crates/orbiter-sim/src/engines.rs:helm}}
```

A `SystemParam` bundles several queries that belong together, so that a system can ask for all of
them with one word. The keyboard in Chapter 5 and the autopilots in Chapter 8 will hold the same
helm. None of them has to know how thrusters are stored.

## One step

When may a module speak? The answer is a matter of order, and it is the same for all who give
commands:

![The order of a step for a ship. In the orange box, everybody may speak who wants to command the ship.](../images/ch03-step.svg)

First the planets move. Then follows the phase `Forces`, which has two halves. In `Thrust::Command`,
keys, autopilots and modules say what the engines shall do. In `Thrust::Burn`, one system does it
for all engines in the world:

```rust
{{#include ../../../crates/orbiter-sim/src/engines.rs:burn}}
```

For every engine, the system adds the force and the torque to the `Push` of Chapter 2, where they
wait for the integrator. It takes the propellant out of the tank, and notes how much it was. In the
original the two sums are called `Flin_add` and `Amom_add`. (`Nearby` is the air around the ship. In
empty space its pressure is zero.)

After that the ships move, and at the very end `weigh` puts them on the scales. (Its lines about the
crew and the cargo are for the ships of Volume 4.)

There is a detail here that is easy to miss. The integrator of Chapter 2 looks at gravity several
times per step, at the places where the ship will be a little later. It does not ask the engines
again. It takes the push that was computed at the beginning, and only turns it with the ship. In a
frame of a sixtieth of a second, a pilot cannot move a lever far, so nothing is lost. But a ship
also becomes lighter while it burns, and at a time warp of 1000 a frame lasts 17 seconds. The next
chapter looks into this.

## At work

The program of this chapter first reads LDEF from its file:

```rust
{{#include ../../code/examples/ch03_vessel.rs:file}}
```

```text
{{#include ../../code/output/ch03_vessel.txt:1}}
```

Then it builds a ShuttlePB in a world of its own and walks through its parts. Here are some of them:

```text
{{#include ../../code/output/ch03_vessel.txt:3}}
{{#include ../../code/output/ch03_vessel.txt:4:8}}
…
{{#include ../../code/output/ch03_vessel.txt:17:24}}
…
{{#include ../../code/output/ch03_vessel.txt:35}}
```

Take thruster 1 with your finger, one meter to the right and three meters in front of the center. It
pushes up. Which way does it turn the ship? The nose goes up, because the thruster is in front, and
the right side goes up as well, because it is on the right. That is why it always works in a team.
The program adds up three of them:

```text
{{#include ../../code/output/ch03_vessel.txt:37:40}}
```

In the first line the forces cancel and the torques do not. The ship turns and stays where it is. In
the second line it is the other way around. The third line is the first one with a failure: thruster
8 does not work. Now the ship not only turns more slowly. It also drifts upward and begins to bank.
If you have ever flown a real or simulated spacecraft with a dead thruster, you know the feeling.
Nothing does only what you asked for.

Finally the ShuttlePB gets the marker `Thrifty`, and its main lever is pushed all the way:

```rust
{{#include ../../code/examples/ch03_vessel.rs:flight}}
```

```text
{{#include ../../code/output/ch03_vessel.txt:42:48}}
```

Every two minutes the tank loses 72 kilograms, and the ship becomes lighter by the same amount.
Between the tenth and the twelfth minute the tank is half empty. Our module pulls the lever back,
and nothing burns any more.

## How we know

For the generic keys, we have a test with the lines of LDEF's file and some more. It checks the
numbers that come out, thruster by thruster:

```rust
{{#include ../../../crates/orbiter-core/src/vessel.rs:test_file}}
```

A second test reads every class file in the folder `Config/Vessels` of the original, and the ships
that are described elsewhere. A third one loads all scenarios of the original, saves them, loads
them again and compares. More than 700 ships in them now have their right mass, their tanks and
their engines, as far as the port knows their classes.

## What it leaves out

- Of the ships with a module, this volume has the ShuttlePB and the two versions of the
  Delta-glider. Volume 4 adds the Shuttle-A, Atlantis and, as files of a new kind, some others, such
  as the Dragonfly. Until then they take part with what their files say, which is not much. They are
  heavier or lighter than they should be, and have no engines.
- Wings, feet and fire do nothing yet (Volume 3). The meshes and the parts that move on them come to
  life in Chapter 6.
- A ship cannot get a new design in flight through a command. The function `equip` is ready for it,
  though, because it removes the old parts first.
- Only we can add a module, because it has to be compiled into the simulator. Volume 4, Chapter 10
  looks for a way out.

## Summary

- Every ship has a place, an attitude, a mass and moments of inertia. All else is a part that it may
  have or not.
- A design describes a class of ships. It comes from a text file, or from a module that we have
  rewritten as data.
- In the world, each part is an entity. A relationship ties it to its ship, and it disappears with
  the ship.
- Thrusters work in groups. In a turning group the forces cancel, and in a moving group the torques
  do.
- A module is a plugin whose systems look for a marker.
- Commands come first, then the engines burn once, then the ships move, and then they are weighed.

## Exercises

1. The ISS file says `Size = 55.0` and `Inertia = 395 559 290`. Suppose that the author had
   forgotten the second line. Which moments of inertia would the station get, and how much faster or
   slower would it turn about each axis with the same torque? *Hint:* look at `Design::body`.
2. Thruster 8 of the ShuttlePB has failed. Which other thruster would you switch off as well, so
   that "nose up" is a clean turn again? What does it cost? *Hint:* the forces must cancel in pairs,
   and the torque about $z$, too.
3. Write a module for a ship with a leak: its first tank loses one gram per second, whether an
   engine runs or not. Where in the step should the system run, and does the ship become lighter at
   the right time? *Hint:* follow the arrows in the figure of the step.
4. LDEF fires "nose up" for ten seconds. How much propellant does it use, and how fast does it turn
   afterward? *Hint:* the flow is the thrust divided by the exhaust speed.
5. A tank is dropped in flight: it shall become a ship of its own that flies beside the old one.
   Which components does it need, and which relationship has to change? *Hint:* what does every ship
   have?
