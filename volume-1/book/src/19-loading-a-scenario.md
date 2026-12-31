# Loading a Scenario

A scenario is the snapshot of a world: a date, a list of ships, a camera, the settings of the
instruments. Orbiter writes one when you leave and offers it as "(Current state)" the next time.
Since it is text, people have written thousands of them with an editor.

In this chapter the port loads its first complete flight of the original. Then it saves one, and
that is harder than it sounds. The file says that the third seat of a glider is taken and that its
left door is half open. We do not know yet what a seat is. How can a program save something that it
does not understand?

**In this chapter you will learn:**

- how to find the place of a ship from what a file says, or from what it does not say
- why reading a flight and beginning it are two steps
- how ships stand on a planet that turns
- how to notice that a ship has flown through the ground between two frames
- how to change a file without damaging what you do not understand

## Where is the ship?

Chapter 10 has read the blocks of a file and the state of ships in space. The 712 ships of the
original's 152 scenarios say where they are in five ways:

- **`RPOS` and `RVEL`**: position and velocity relative to a body. This is our `StateVector`.
- **`ELEMENTS`**: an orbit and a date. The ship has moved on since then, and Chapter 7 tells how
  far.
- **`POS` and `HEADING`**: the ship stands on the ground, at a longitude and a latitude.
- **`BASE Brighton Beach:4`**: it stands on the fourth pad of a surface base.
- **Nothing at all.** 27 ships have no place of their own. They are docked to another ship, or they
  lie in its cargo bay.

The second way becomes a state as soon as we know the date and the mass of the body:

```text
STATUS Orbiting Earth
ELEMENTS 6734914.2 0.00090 74.51300 169.03397 328.28777 438.61137 51985.24000440
```

For the ground there is a new type next to those of Chapter 10. Its angles are in degrees, against
our habit. This is on purpose, and we will see the reason when we write them back.

```rust
{{#include ../../../crates/orbiter-core/src/scenario.rs:spot}}
```

A base needs one more file. `Config/Moon/Base/Brighton.cfg` has the name of the base, its location,
and a list of its buildings and pads. Every body has a folder with such files, or it names other
folders in a list. Some of them count only for a while: a base of 1969 looks different in 1981. If
two folders have a base with the same name, the first one counts.

```rust
{{#include ../../../crates/orbiter-core/src/base.rs:files}}
```

`Base::read` is the subject of Volume 3, Chapter 12. Here we need only one answer from it: where
is the pad with this number?

```rust
{{#include ../../../crates/orbiter-core/src/base.rs:berth}}
```

## Two steps

The original reads the file and creates the ships at the same time. If the ninth ship is at a planet
that does not exist, eight others are already flying. We do it in two steps:

![Text becomes a checked structure, and the structure becomes entities. Saving goes the other way.](../images/ch19-loading.svg)

The first one reads everything and touches no world. Its result is a value of the type `Loaded`. If
you have one, then every file was there and every ship has a place. (An `Outfit` is what a ship gets
besides its place, such as fuel. The pilot's instruments also come from the file. All of this is for
Volume 2, and you can read over it here. So are the bases, except for the places of their pads, and
`atlases`, the maps for an instrument. They wait for Volume 3. The rules, the recorded flight and
the fields of bodies that are no balls belong to Volume 4.)

```rust
{{#include ../../../crates/orbiter-sim/src/loading.rs:loaded}}
```

`start` answers for each ship how it begins. For a ship without a place, it asks its partners. A
module may be in the cargo bay of a shuttle that is docked to a station, and so it must be possible
to ask the partner of a partner:

```rust
{{#include ../../../crates/orbiter-sim/src/loading.rs:start}}
```

`berth` is the place of a pad, or the center of the base if the scenario names none. `host` goes
through the ships like a wave: first the ship itself, then all its partners, then theirs. The check
`old != new` keeps two docked ships from asking each other forever. This is called a **breadth-first
search**.

Whatever goes wrong here has a name:

```rust
{{#include ../../../crates/orbiter-sim/src/loading.rs:error}}
```

The second step fills the world, and nothing can go wrong any more. It uses what we have,
`spawn_system` from Chapter 16 and `launch` from Chapter 17. `Focus` is the ship of the pilot, and
`connect` belongs to the outfit. `settle`, `chart` and `look_around` prepare the bases, the maps and
the air of Volume 3. What you see about a film and about the `Shipyard`, from which more ships can
come during the flight, belongs to Volume 4:

```rust
{{#include ../../../crates/orbiter-sim/src/loading.rs:spawn}}
```

`spawn` takes `self`, not `&self`. A flight is used up when it begins. The compiler makes sure that
nobody starts the same one twice.

## Standing still at 1700 kilometers per hour

A ship on the ground does not fall. It does not rest either: at the equator, the ground moves by 465
meters per second. What does not change is the place in the axes of the planet, and this is what a
component remembers:

```rust
{{#include ../../../crates/orbiter-sim/src/ground.rs:landed}}
```

The ground has a height, which is zero everywhere in this volume.

`state_at` is Chapter 13. The attitude of the body turns the place into the axes of space, and the
rotation gives the speed. Then the system that moves the ships on the ground is short:

```rust
{{#include ../../../crates/orbiter-sim/src/ground.rs:stand}}
```

It writes `NextState` for ships, and so does `fall` from the last chapter. Our test for races would
complain. But the query of `fall` now contains `Without<Landed>`, and so no ship can be in both.
Bevy sees this and is content. It may even run the two at the same time. `With<Ship>` seems to be
unnecessary, because `Landed` requires a `Ship`. But Bevy does not draw this conclusion. Without the
filter, a system that moves only comets would seem to be in a race with `stand`.

Note that `stand` also keeps the `Course` up to date. On the day when the ship gets engines, it
takes off by losing a component. Its state relative to the body is there, including the push of 465
meters per second for which people build launch sites near the equator.

## Through the ground

What if a ship comes down? In the original, it touches the ground with its wheels or legs. These are
springs, and they push it up. If the pilot was too fast, they push too hard, and the ship jumps.
That is a subject for Volume 3. But already now ships may have an orbit that meets the ground, and
we cannot let them fly through the planet.

To look at the height once per frame is not enough:

![A ship whose next frame is on the other side of the planet. The program has to look at the way between, not only at its ends.](../images/ch19-touchdown.svg)

At a warp of 100,000 a step is 28 minutes. In this time a ship can go in on one side, pass the
lowest point of its orbit deep in the rock, and come out on the other side. Both ends of the step
are in good order. This is a well-known mistake in games, where bullets fly through thin walls. It
is called **tunneling**.

We can do better, because we know the orbit. If its periapsis is above the ground, nothing can
happen. If not, the ship is above the ground now and below it at the time of the periapsis. The
moment of the impact is somewhere in between. We look at the middle. If the ship is still above the
ground, the moment is in the second half, and else in the first. `begin` from Chapter 17 asks this
question for every ship and every step:

```rust
{{#include ../../../crates/orbiter-core/src/ground.rs:touchdown}}
```

This is **bisection**, the simplest way to solve an equation. Newton's method from Chapter 6 needs
far fewer rounds than fifty. But this one cannot fail, and it runs only for ships that are about to
crash.

A ship that falls straight down needs a detour. Its orbit is a line with an eccentricity of 1, and
the elements do not know which way is up. A thousandth of the speed of a circular orbit, to the
side, makes it an ellipse. At the end we take it away again.

What happens to the ship? It stands. It gets the component `Landed` and turns with the planet, with
its nose in the direction of the flight. That it may have arrived with seven kilometers per second
does not matter in this volume. This is not realistic, and Volume 3 has more to say about hard
landings.

## Saving what you do not understand

Now to the glider with the seats. The original asks every class of ship to write its own lines. The
code is in the DLL of the ship. We do not have it, and the port does not even know most of the
words. In the original's scenarios there are 92 different ones about ships, and 10 of them are about
places.

There are two bad solutions. One writes only what it understands, and the seats are lost. The other
one collects unknown lines in a list and writes them at the end, and then comments and the order are
lost, and so are the blocks for the camera and the instruments.

A good solution is to look at it from the other side. We do not write a new file. We *change the old
one*. The world remembers the text from which it was made. When it is saved, we compare what the
text says with what is true now, and exchange only the lines that are wrong:

```rust
{{#include ../../../crates/orbiter-core/src/scenario.rs:write}}
```

This was cheap, because Chapter 10 kept the number of every line for the messages about mistakes.
Now the same number tells where to write.

How do we know that this is right? Two sentences describe it completely:

1. If you write what you have read, the text does not change. Not a space.
2. If you read what you have written, you get what you wrote.

There is one exception to the first law. If a file breaks off in the middle of a ship, that ship
gets its missing `END`, because nothing new could follow it otherwise.

```rust
{{#include ../../../crates/orbiter-core/src/scenario.rs:test_laws}}
```

People who study such pairs of functions call them **lenses**, and the two sentences are the *laws*
of a lens. A lens looks at a small part of something large, and it can exchange this part without
touching the rest. Whenever a program edits a file that belongs to somebody else, these laws are
good tests.

For the second law, no digit may get lost. The original writes positions in millimeters. This sounds
like plenty, but Exercise 1 shows what becomes of it after a day. An `f64` has up to 17 digits, and
most numbers need fewer. Rust's `{}` finds the shortest text that is read as the same number again.
The standard library of C++ has been able to do this only since 2017.

```rust
{{#include ../../../crates/orbiter-core/src/scenario.rs:display}}
```

And this is why the angles of a `Spot` are in degrees. If we made radians of 48.1 degrees and then
degrees again, the result might be 48.10000000000001, and the line would be "changed" although the
ship has not moved.

What is left is to ask the world. The date and the places of the ships are compared by `write_into`.
For everything else that a scenario says about a ship, its `ShipNotes` do: each part of the outfit
has a function that writes its lines. If a part would write the same as at the beginning of the
flight, its old lines stay.

```rust
{{#include ../../../crates/orbiter-sim/src/loading.rs:current}}
```

And with this, saving is a comparison and nothing else:

```rust
{{#include ../../../crates/orbiter-sim/src/loading.rs:save}}
```

`with_displays` does the same for the instruments of the pilot: it exchanges their blocks if they
show something else now.

## At work

*Delta-glider/Brighton Beach* has ships on the Earth, the Moon and Mars, and three stations in
orbit:

```sh
cargo run --release -p volume-1 --example ch19_scenario -- data
```

```text
{{#include ../../code/output/ch19_scenario.txt:1:10}}
```

A negative longitude is west. The program lets an hour go by and saves:

```rust
{{#include ../../code/examples/ch19_scenario.rs:hour}}
```

These are all lines that have changed, the old ones first:

```text
{{#include ../../code/output/ch19_scenario.txt:12:29}}
```

The date, a radio and the three stations. The line `NAV 0` belongs to the display on the left
(Volume 2, Chapter 14): it now says to which of the receivers it listens. Five ships stand where
they stood. The elements became states, because after an hour under the pull of Sun and Moon the old
ellipse is not right any more. `Luna-OB1` is a wheel that turns by ten degrees per second. In an
hour it has turned exactly a hundred times, so its `AROT` is the same again, except for the eighth
digit behind the point. (How ships turn is the beginning of Volume 2.) The last line is the one that
counts.

Then a stone is thrown at a height of 400 kilometers, with a quarter of the necessary speed. Ten
minutes later it is a line in a file:

```text
{{#include ../../code/output/ch19_scenario.txt:31:36}}
```

And four broken files:

```text
{{#include ../../code/output/ch19_scenario.txt:38:42}}
```

## How we know

- **All flights.** One test loads each of the 152 scenarios, lets it fly for three steps, saves it,
  loads the saved text and compares the states of all ships. They are equal, bit by bit:

  ```rust
  {{#include ../../../crates/orbiter-sim/tests/scenarios.rs:every}}
  ```

- **The two laws** hold for texts from Windows and from Linux, for an empty file, and for one that
  is no scenario at all.
- **Falling.** A stone falls from 20 meters in the time that Galileo's law gives. Ellipses and
  hyperbolas end at the surface with the energy with which they began. Whoever flies past does not
  land.
- **Tunneling.** A ship falls onto a planet that turns in an hour. Once we watch it in steps of a
  second, and once in a single step of 20 minutes. Both times it lies at the same place and moves
  with the ground:

  ```rust
  {{#include ../../../crates/orbiter-sim/src/ground.rs:test_down}}
  ```

## What it leaves out

- **Docking.** Docked ships are two entities that fall side by side, at the same place. In Volume 2
  they become one body, and get the right distance.
- **Hills, legs and buildings.** In this volume all ground is a smooth ball, a ship is a point, and
  a pad is only a place. Volume 3 changes that.
- **How a ship is turned.** Behind `AROT` and `VROT` stand an attitude and a spin. They are the
  first thing in Volume 2.
- **The other blocks.** Focus and camera come with the picture in Chapter 23. The instruments wait
  for Volume 2. Their lines are safe until then.
- **Bases for certain stories.** A folder with bases can also be marked with the word `CONTEXT`. It
  counts only for scenarios that say the same word. We ignore these folders.

## Summary

- A scenario gives the place of a ship as a state, an orbit, a point on the ground or a base. If it
  says nothing, the ship is where its partner is.
- Loading has two steps. The first one reads and checks everything and touches no world. The second
  one cannot fail.
- A landed ship is a component with a place in the axes of the planet. The planet turns it.
- Between two frames, a ship can fly through a planet. Its orbit tells when it reaches the ground,
  and bisection finds the moment.
- Saving changes the old text and only where it is wrong. Its two laws are: writing what was read
  changes nothing, and reading what was written gives the same.

## Exercises

1. Round the numbers after `RPOS` to three decimals and those after `RVEL` to four, as the original
   does. Load this and the exact text, and let both fly for a day. How far apart are the stations?
   Which of the two lines is to blame? *Hint:* an error of the speed changes the period.
2. Let the scenario fly for two hours. Then do it again, but save after an hour, load, and fly the
   second hour. Is the ISS at the same place? And as seen from the Earth? *Hint:* the new clock
   begins at a date with a fraction, and Exercise 1 of Chapter 17 tells how fine a date is.
3. Count the first words of all lines about ships in all scenarios. How many are about places, and
   what part of a file does the port understand? *Hint:* a `BTreeMap` counts and sorts at the same
   time.
4. Which ship does the pilot sit in? The block `FOCUS` has a line `Ship GL-NT`. Read it and find the
   class of this ship, without the field `focus` of our `Scenario`. *Hint:* `Config::list`, and
   everything from Chapter 10.
5. Drop a stone from a tower at the equator, 100 meters high. The top of the tower moves faster than
   its foot. How far to the east does the stone land? Compare with the formula
   $\frac{1}{3}\omega g t^3$. *Hint:* `touchdown` gives the place in the axes that do not turn. The
   foot of the tower has moved, too.
