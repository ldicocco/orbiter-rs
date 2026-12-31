# Vessels as Plugins

For more than twenty years people have written ships for Orbiter: Apollo, Soyuz, whole fictional
fleets. Each of them is a library for Windows, made for the interface of the original. We cannot
load these files, and no trick will change that. But we can make it easy to write the next ones.

This chapter is about the ways to do so. The best one needs no code at all, and we begin with it.
Then two ships of other people move in: a solar sail that the original has, and a small ship of our
own. Both live in crates that use only what the simulator shows to everybody. If something is
missing there, we notice it before a guest does.

**In this chapter you will learn:**

- how to live in a turning wheel
- how far one gets with a file, and how a file says what is wrong with it
- what a plugin may touch, and at which moment of a step
- how light pushes a mirror, and how to steer with it
- why a controller that waits too long makes a ship tumble
- why Rust has no plugins of the kind that C++ has, and what there is instead

## A station that is only a file

Many ships only need numbers and a mesh. The original has a configuration file for them. One of its
best examples is a space station, a wheel with a radius of 250 meters that turns around its axis.
The file says how often: `ZrotFreq = 0.0315` turns in a second. A comment explains the number. The
floor of the wheel pushes the crew toward the center with

$$
a = w^2 r = (2\pi \cdot 0.0315)^2 \cdot 250 \approx 9.8\ \mathrm{m/s^2},
$$

and this feels like the gravity of the Earth.

It is a nice comment, but nobody reads the line. In the source code of the original this word does
not appear. What the station really does is in the scenarios, which all say `VROT 0 0 10`, ten
degrees in a second. `ch10_station` lets it turn:

```text
{{#include ../../code/output/ch10_station.txt:1:8}}
```

So the crew has lost a fifth of its weight. On the way we learn something about files: a reader that
ignores what it does not know is polite, and hides mistakes for decades.

Is gravity in a wheel like that at home? Let a ball fall. From outside, nothing pulls it. It leaves
the hand with the speed of the hand, and flies straight on until the rim comes in its way:

![A ball falls in the turning station from a height of 100 meters. From outside it flies straight on while the floor turns away. The crew sees it bend to the side and land 100 meters beside the place below the hand.](../images/ch10-wheel.svg)

```rust
{{#include ../../code/examples/ch10_station.rs:fall}}
```

The hand is nearer to the center than the floor, so it is slower, and the ball stays behind. From a
tower of 100 meters it lands a hundred meters beside the place below, and from the hand of a person
eleven centimeters. The rate of the wheel cancels out: a faster wheel has a shorter fall, but the
place is the same. Inside, one says that a *Coriolis acceleration* $-2\,\mathbf{w}\times\mathbf{v}$
bends the path. It is large in small and fast wheels, and this is why such stations are large.
Exercise 1 looks for the smallest one.

## A ship in a file

A configuration file of the original can have a mesh, a mass and docking ports, but no engine and no
door. For these its ships need a program. If you look into such a program, though, most of it is a
list: an engine here, with so much thrust, a door there, with a hinge. A list belongs in a file.

Our ship files can say all of this. They are written in TOML, the format in which Cargo describes a
crate. This is the beginning of one, for a small ship that we will meet again:

```toml
{{#include ../../../templates/cricket/add-on/Config/Vessels/Cricket.toml:1:30}}
```

An engine names the groups to which it listens. This is all that the autopilots need: they ask for a
torque, and find the engines that make it. A door has a number, which is its key, and says which
parts of the mesh move:

```toml
{{#include ../../../templates/cricket/add-on/Config/Vessels/Cricket.toml:107:}}
```

### Reading it

The crate `serde` turns a file into structures. We write down what a file can contain, and get the
reader as a gift. An engine is this:

```rust
{{#include ../../../crates/orbiter-core/src/blueprint.rs:engine}}
```

Two details decide whether people like such files or hate them.

The first is `deny_unknown_fields`. Whoever writes `trhust` gets an error, and not a ship with a
weak engine. The line `ZrotFreq` would not have survived for a day.

The second is that the types know what is possible. A mass is not an `f64`. It is a `Positive`, and
the only way to get one is through a check:

```rust
{{#include ../../../crates/orbiter-core/src/blueprint.rs:values}}
```

After the reader has finished, nobody has to ask any more whether a direction has a length. Some
mistakes are only visible when one compares two parts of the file, for example an engine that wants
to use a tank that does not exist. These checks come later, when the ship is put together. For this
the reader remembers the place of each name in the file, in a `Spanned<String>`, so that this
complaint, too, has a line:

```rust
{{#include ../../../crates/orbiter-core/src/blueprint.rs:flaw}}
```

`ch10_ship` makes some typical mistakes on purpose:

```text
{{#include ../../code/output/ch10_ship.txt:16}}
{{#include ../../code/output/ch10_ship.txt:18}}
{{#include ../../code/output/ch10_ship.txt:20:21}}
```

It also adds up what the engines of this ship do together. All the small ones are alike, and each
listens to two commands. The sums are clean:

```text
{{#include ../../code/output/ch10_ship.txt:3:14}}
```

A command to turn does not push the ship away, and a command to move does not turn it. Whoever puts
one engine at a wrong place sees it in this table at once.

> [!NOTE]
> **Different from the original.** Three of its ships with a program are only a file here: the *Hubble
> Space Telescope*, the tug *Dragonfly* and a ball of half a ton for experiments. The files are in
> `crates/orbiter-core/ships`. The Dragonfly can do less than in the original, where it has fuel
> cells and a supply of air. The file says so in its line `missing`, and the Launchpad shows it.

### Folders of other people

A ship also needs a mesh, perhaps a scenario, perhaps textures. In the original one unpacks them
into the folder of the program, and they mix with its files. Whoever wants to get rid of an add-on a
year later has a problem.

Here each add-on stays in a folder of its own, with the same folders inside: `Config`, `Meshes`,
`Textures`, `Scenarios`. All of them lie on a shelf, the folder `Add-ons`. The part of our program
that finds files looks there first:

```rust
{{#include ../../../crates/orbiter-core/src/files.rs:installation}}
```

Since Volume 1, everything asks this structure for its files. So one change is enough, and an add-on
can replace the texture of the Moon as well as bring a ship. The page *Files* of the Launchpad has a
switch for each add-on. To take one away, delete its folder.

## What code can do

Some ships do things that are in no list. For them there are plugins.

You know them already. A plugin in Bevy is a function that adds components, systems and resources to
a program, and every chapter of this book has written some. There is no second interface for guests.
What a guest needs in addition is small: a way to say "this ship is mine".

```rust
{{#include ../../../crates/orbiter-sim/src/modules.rs:module}}
```

In the original a ship is an object of a class derived from `VESSEL4`, with some thirty virtual
functions. Here it is a name and three functions. The first says what the ship is made of, if no
file does. The second gives a new ship what only this ship has. The third writes this into a saved
scenario. All the other virtual functions are places in our schedule, and Appendix A translates
them.

![One step, from the planets to the new states. A plugin steers before the engines and pushes after them, or looks at the result at the end.](../images/ch10-moments.svg)

Three of these places have names, because almost every ship needs one of them:

```rust
{{#include ../../../crates/orbiter-sim/src/modules.rs:moments}}
```

The structure below them, `LongestStep`, has a story. We come to it soon.

There is one more thing that a guest must not do: stop the flight. If a scenario has a line that a
plugin cannot read, its ship comes without it, and the program prints what was wrong.

## The sail

The ship of the original that we want to move into a crate of its own has no engine and no tank. It
is a mirror with a diameter of a kilometer, and light pushes it.

### Light has momentum

A photon carries energy $E$ and momentum $E/c$. At the distance of the Earth, 1361 watts of sunlight
arrive on each square meter. Divided by the speed of light this is a pressure:

$$
p = \frac{1361\ \mathrm{W/m^2}}{299\,792\,458\ \mathrm{m/s}} \approx 4.5\ \mathrm{\mu Pa}.
$$

A black square takes this momentum. A mirror sends the light back, and takes it twice. If it is
tilted by an angle $\theta$, two things happen. It catches less light, by a factor $\cos\theta$. And
of the momentum, only the part along its normal turns around, which is a second $\cos\theta$. So the
push is $2 p A \cos^2\theta$, and it always goes along the normal, away from the lit side:

```rust
{{#include ../../../crates/orbiter-core/src/radiation.rs:mirror}}
```

> [!NOTE]
> **Different from the original.** The original counts the cosine only once. It takes the part of
> the flux along the normal, and forgets that a tilted mirror also is a smaller one. Near a tilt of
> zero nobody notices. At 60° its sail has twice the push that it should have.

Why would one tilt a sail? Because the push straight away from the Sun is not the interesting one.
Light and gravity both fall with the square of the distance. So a sail that faces the Sun flies as
if the Sun had less mass. To go somewhere, one has to push along the orbit, or against it. That is
the part to the side, $\cos^2\theta \sin\theta$:

![The push away from the Sun falls from one to zero between 0 and 90 degrees. The push to the side is largest at a tilt of 35.3 degrees, where it is 38 percent of the greatest push.](../images/ch10-tilt.svg)

It is largest at 35.3°, and we will meet this angle in the instrument. `ch10_sail` prints the
numbers for the sail of the original:

```text
{{#include ../../code/output/ch10_sail.txt}}
```

Seven newtons for 100 kilograms! After a hundred days the ship is beyond the orbit of Jupiter, and
more than seven times as fast as Voyager 1 is now. The reason is in the line above the table: a
square meter of this ship weighs 0.13 grams. The Japanese probe IKAROS, which flew with a real sail
in 2010, had a film of 7.5 micrometers. A square meter of it weighs about ten grams, without the
ship. The *Flying Dutchman* of the original is a fine name for a ship that cannot exist. Exercise 4
computes the real one.

### Four paddles

![The solar sail over a cloudy continent. At the ends of its four masts it has paddles, and each is askew by twenty degrees.](../images/screens/ch10-sail.png)

At the end of each mast there is a paddle of 7812 square meters, which can turn around the mast.
These numbers and the mesh are from the original, and the function that makes the design looks like
that of every other ship. New is the light on each paddle:

```rust
{{#include ../../../crates/orbiter-extras/src/sail.rs:push}}
```

A test compares the normal of each paddle with the picture on the screen. In the original the two do
not agree. The pictures of its paddles turn one way, and the force follows a paddle that turns the
other way. In twenty years nobody has seen it, because only a script can move these paddles, and one
has to compare a picture with a motion that takes minutes. We keep the forces and correct the
picture.

We also want to fly with the stick. The pilot gives a rate, the difference to the present rate gives
a torque, and somebody has to find four angles for three torques. There is no formula for the
inverse, since every paddle does a bit of everything. But it is easy to compute what a small change
of each angle would do. So we take a step in the best direction, look again, and repeat:

```rust
{{#include ../../../crates/orbiter-extras/src/sail.rs:aim}}
```

This is *Newton's method* for more unknowns than equations. Among the many ways to get the torque it
takes the one with the smallest changes. The matrix `work` is only 3×3, however many paddles there
are. After twelve rounds the torque is right to a thousandth of what a paddle can do, for light from
any direction. The place from where the search begins is worth a look, too. Four paddles that lie
flat can do nothing for small wishes, because there the cosine is at its summit. At 20° each small
change has an effect. This is how a helicopter with four rotors holds its heading: two blades push
one way around, and two the other way.

### Too late

The first version of the autopilot flew well. Then the program let it fly for a hundred days, in
steps of ten minutes, and it tumbled like a leaf.

The reason is worth knowing, because every controller has it. In each step the system looks at the
rate, and decides how the paddles have to be. But the rate that it sees is that of the beginning of
the step, and the paddles act until its end. In between, the ship has turned, the light comes from
another side, and the light has a firm grip on a sail with an inertia of 300,000 kg·m². A small tilt
turns it further within a minute. Whoever looks once in ten minutes always reacts to something that
is long gone.

There are two cures, and we need both. The controller does not try to correct a mistake at once, but
over at least four steps. And the ship says how often it needs to be asked:

```rust
{{#include ../../../crates/orbiter-extras/src/sail.rs:steer}}
```

(In the original, only a script can move the paddles. If one does it here, `is_held` keeps them
where they are until the next touch of the stick. Chapter 11 is about scripts.)

The component `LongestStep(10.0)` comes with the ship. If time runs 1000 times faster, a frame is
longer than this, and the world takes several steps for it. The computer of the Space Shuttle in
Chapter 5 had the same problem. Its solution was hidden inside of our simulator, and only the guest
showed us that others need it as well.

## An instrument of its own

The sail brings a page for the multifunction displays. Since Volume 2 an instrument is a structure
with a trait, and the displays do not know which ones there are. So a guest can offer another one:

```rust
{{#include ../../../crates/orbiter-extras/src/sail_mode.rs:mode}}
```

![The page of the sail in the right display. The Sun is behind the sail and to the right. The green circle shows the tilt for the greatest push to the side.](../images/screens/ch10-sail-mode.png)

The function `is_for` keeps it out of the menus of all other ships. The circle in the middle is the
tilt of 35.3°. If you keep the yellow mark on it, in front of you or behind you along the orbit, the
sail climbs or sinks as fast as it can.

## Your own ship

Now the ship of the file above. It lives in the folder `templates/cricket`, and you are meant to
copy it. The Cricket has an engine, a hatch and an air lock, and all of it is in its file. Only one
thing is not, and this is what the program is for. If somebody opens the hatch in space, the air
rushes out, and it pushes the ship.

This happened to the most famous ship of all. When the *Eagle* separated from the *Columbia* in
1969, it got a velocity of 0.4 feet per second. An orbit later it was about 20,000 feet ahead of the
place that its computer had in mind, and it landed almost seven kilometers beyond the planned point.
One often reads that air in the tunnel between the ships was to blame. The mission report is more
careful. It lists firings of the thrusters, the push of the separation, flying in formation, a
cooler that blew off steam, and "possibly tunnel and cabin venting".

How hard does air push? A gas that streams from a tank into empty space through a hole reaches the
speed of sound in the hole, and not more. For air this gives two numbers: the flow and the push for
each square meter of the hole. The rest is a system:

```rust
{{#include ../../../templates/cricket/src/main.rs:leak}}
```

The part of the air that leaves in a step is computed with an exponential function, because the
pressure falls all the time. With `rate * step` alone, a long step could take out more air than
there is. The force is what leaves, times its effective speed of 537 m/s. The lock itself is a
component, and the scenario can say how much is in it:

```rust
{{#include ../../../templates/cricket/src/main.rs:lock}}
```

Every ship wants to show something. A window needs a title and a function that gets the world:

```rust
{{#include ../../../templates/cricket/src/main.rs:window}}
```

It appears in the list of the window *Functions* (`Ctrl`+`F4`), next to those of the program. And
this is the whole rest:

```rust
{{#include ../../../templates/cricket/src/main.rs:main}}
```

Our program has become a library for this. Its own `main` has a single line, which adds the sail in
the same way. `cargo run --release -p cricket` starts the simulator with one more ship:

![The Cricket over the ocean, with its orange hatch open. The window of the air lock shows a pressure of zero.](../images/screens/ch10-hatch.png)

The mesh is a program, too. `shape.rs` lets a line turn around an axis, as a potter does, and writes
the result as a file of the original. A ship like this needs no drawing program.

A plugin also needs a test. `Trial` is a world that is as small as possible: a star, and one ship
far away from it. It needs none of the original's files, so your tests run everywhere:

```rust
{{#include ../../../templates/cricket/src/main.rs:test_leak}}
```

Two flights are compared, one with air in the lock and one without. What gravity and light do is the
same for both, and cancels out.

## Four ways to add code

A crate that is compiled into the program is a good answer for people who write Rust, and a bad one
for people who only want to install something. What else is there?

| | Compiled in | Dynamic library | WebAssembly | Lua |
|---|---|---|---|---|
| speed | full | full | a call costs some 50 ns | enough for logic |
| users need | a Rust compiler, or a build made by somebody | a file | a file | a file |
| the same file on all systems | no | no | yes | yes |
| a mistake in it | often found by the compiler, else a panic | can crash the program | stops the guest | stops the script |
| can read your files | yes | yes | only if allowed | only if allowed |
| access to the world | everything | everything, in theory | what the interface offers | what the interface offers |

**A dynamic library** would be nearest to the original. But Rust does not promise how a structure
lies in memory. A plugin and the program must be built with the same compiler, the same versions of
all libraries and the same options, or a `Transform` in one is not a `Transform` in the other, and
nobody notices before it is too late. Bevy had a loader for such plugins, and removed it in version
0.15 because it was unsound. An interface of plain C functions would work. This is what the original
has, and with it we would get its fate: `VESSEL`, `VESSEL2`, `VESSEL3` and `VESSEL4` exist because
the old class could never change.

**WebAssembly** is the most interesting candidate. A guest is one file for all systems. It can be
written in several languages, and it lives in a cage: it sees its own memory and the functions that
we give to it, and nothing else. `ch10_cage` tries this with the interpreter `wasmi`. The list of
what a guest may use is empty, and it has fuel for ten thousand instructions:

```rust
{{#include ../../code/examples/ch10_cage.rs:cage}}
```

The first guest is a little autopilot. After it come three that do not behave. The first of these
never returns. The second wants to read a file, and the third looks behind the end of its memory:

```text
{{#include ../../code/output/ch10_cage.txt}}
```

None of them harms us, and a call is cheap: 44 nanoseconds on the computer on which this book was
written. So speed is not the problem, and neither is safety. The work is. A guest can only use what
we offer in a list of functions, with numbers in and numbers out. Such a list for a whole ship is as
long as that of the original, and has to be kept stable for years.

The next chapter needs exactly such a list, for Lua. It makes sense to write it once, learn from it
what people need, and offer it to WebAssembly later. So our decision is: not in version 1.0.

![How to choose. Most wishes end at a file or a script.](../images/ch10-options.svg)

And so we recommend: a file first, then a script, then a crate.

## In Orbiter

A module exports `InitModule` and `ExitModule`, a ship `ovcInit` and `ovcExit`. The simulator loads
the library when the first ship of its class appears, and calls the virtual functions of the object
that `ovcInit` returns. A plugin can do whatever a Windows program can do. This freedom made Orbiter
great. It is also why most of these plugins need exactly the version for which they were made.

We have the opposite problem. Our interface consists of all public components, and it changes with
every version of Bevy. A plugin names the version for which it was written, like every crate, and
the compiler finds what has changed. We do not promise more than this yet.

May a plugin change the physics? Yes. In the original there is `AddForce`, and here a system can
write whatever it can see. Our tests with golden numbers hold for the simulator without guests.

## At work

`cargo run --release -- --scenario "Navigation/Space Physics/Solar sail"` starts near the sail, and
in the same orbit a Delta-glider is waiting with which you can look at it. Open the page of the sail
with `Shift`+`F1` and `Shift`+`W`. Then turn the sail with the stick, slowly. A fifth of a degree in
a second is the fastest that the paddles allow, and light needs one or two minutes to get there. The
scenario asks you to enable the pressure of light in the settings. For the sail this is not
necessary here: a ship that is made for light always feels it. The setting is for all others, on
which light pushes as on a square half black and half a mirror. Ships that touch the ground are left
out, because a ship that something pushes never comes to rest. In the original only engines keep it
awake.

Near the Earth, a sail that never turns gains nothing. On one half of the orbit it is pushed ahead,
and on the other half back. Turn it so that it is edge-on when it flies toward the Sun, and tilted
when it flies away. The satellite LightSail 2 did this from 2019 to 2022, twice in each orbit.

## How we know

- `a_mistake_has_a_line` makes ten mistakes in a ship file and compares the lines and the words of
  the complaints.
- `a_class_can_be_a_file_a_program_or_both` tests every way in which a class can get its design.
- `a_plugin_brings_a_ship_that_the_simulation_does_not_know` flies a balloon that exists only in the
  test.
- `a_paddle_points_where_its_picture_points` found the mistake in the original.
- `the_paddles_find_the_torque_in_slanted_light` asks for 288 torques in light from 24 directions.
- `the_stick_turns_the_sail_and_it_stops_again` flies around each axis, with the Sun behind the sail
  and in front of it.
- `every_triangle_shows_its_front_to_the_outside` looks at the mesh of the Cricket. In its first
  version all normals pointed inward.
- The pressure of light agrees with the measured 1361 W/m² to better than one percent.
- IKAROS felt 1.12 mN, as its orbit showed. A perfect mirror of its size, 14 by 14 meters, would
  feel 1.79 mN near the Earth.

## What it leaves out

- A ship file cannot have parts that hang on other parts, lamps, cabins or panels. Ships with these
  things still need a program.
- The sail is stiff. That of the original bends in the light, in a "poor man's finite element code",
  as a comment there calls it.
- Real mirrors swallow a part of the light, and reflect another part in all directions. Both make
  the push smaller, and turn it a little away from the normal.
- The air that leaves the Cricket is not subtracted from its mass. It is 2.4 kilograms.
- Nobody checks an add-on. A ship file can do no harm, but a crate can do everything that your
  account can do. Read what you compile.

## Summary

- In a wheel, gravity is $w^2 r$, and falling things go to the side.
- Most of a ship is a list, and lists belong in files.
- Refuse what you do not know, and give every complaint a line.
- Let types say what is possible: a `Positive` need not be checked twice.
- A plugin has no interface of its own. It has components, and places in the schedule.
- Light pushes a mirror with $2pA\cos^2\theta$ along its normal. The best tilt is 35.3°.
- A controller that looks too rarely makes things worse. Correct slowly, or look more often.
- A guest in a cage can do no harm, but someone has to build the cage.

## Exercises

1. **Small wheels.** Nobody wants to turn around more than twice in a minute. How large must a wheel
   be so that its rim has the gravity of the Earth, of Mars or of the Moon? By how much is one
   lighter at the head than at the feet, if one is 1.8 meters tall?
   *Hint:* $a = w^2 r$ holds for the head, too.
2. **The best tilt.** Find the tilt with the greatest push to the side, for our sail and for that of
   the original, first with a program and then with a derivative.
   *Hint:* for a function with one hill, compare two places and throw away the third of the interval
   that cannot have the summit.
3. **The hatch on the ground.** On the Earth the Cricket should stay where it is when the hatch
   opens. Write a function for the push if there is a pressure outside.
   *Hint:* as long as the pressure outside is less than 0.528 of that inside, the stream in the hole
   does not notice it. Above that, the pressure in the hole is that outside.
4. **A sail that existed.** IKAROS had a mass of 310 kilograms at its launch. Compare the measured
   push with that on a perfect mirror. How long did it take to gain 400 m/s?
   *Hint:* 196 square meters, and the pressure of `momentum_flux`.
5. **A Cricket for the Moon.** Give the Cricket a hover engine with which it can land on the Moon,
   without touching the program. At which level does it hover with full tanks?
   *Hint:* the gravity there is 1.62 m/s², and engines should not push harder than necessary. Twice
   the weight is a good start.
