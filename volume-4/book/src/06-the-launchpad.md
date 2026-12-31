# The Launchpad

Until now, a flight began with a command in a terminal. That is fine for people who write
simulators. Everybody else expects a window with a list, a button to start, and a way back when the
flight is over.

The original has this window, and calls it the *Launchpad*. It shows the scenarios, holds the
settings and switches modules on and off. On a new computer it is also the first thing that can go
wrong. In this chapter our program gets a Launchpad, and with it everything that a program needs
once it does more than one thing: it must know in which state it is, clean up behind itself, find
its files and remember what somebody has chosen.

There is almost no physics in this chapter. The questions are those of ordinary programs, and they
decide whether anybody will ever see the physics.

**In this chapter you will learn:**

- how to give a program several states, and how to prove that a flight leaves nothing behind
- how to read files in the background and show an error where somebody can act on it
- where a program may look for files, and where it may write them
- how to store only those settings that somebody has changed
- how to save a flight, and how to find out what was forgotten
- how a joystick gets a dead zone without getting a jump

![The Launchpad with a flight that is selected. The list comes from the folders of the original, the text from the scenario.](../images/screens/ch06-launchpad.png)

## One program, several states

The original is two programs in one. The first is a Windows dialog. After "Launch" it hides, opens a
second window for the simulation, and comes back when that window closes.

We have one window, and it can be in one of four states:

```rust
{{#include ../../../crates/orbiter-app/src/stage.rs:stage}}
```

![The states of the application. When something cannot be read, the way leads back to the Launchpad, and the reason comes along.](../images/ch06-states.svg)

Bevy knows such states. A system can run only in one of them (`run_if(in_state(…))`), and others run
once when a state begins or ends (`OnEnter`, `OnExit`). So the keys of the pilot do nothing on the
Launchpad, and the Launchpad costs nothing during a flight.

The state `FirstLight` is for people who have the program but not the files of the original. They
can look at the Earth and the Moon as spheres, as in Volume 1, Chapter 1, and at least know that the
window, the graphics card and the program work.

## What belongs to a flight

The way into a flight is easy. The way back is the hard one. Planets, ships, exhaust, landing pads,
the camera and the letters on the instruments all have to go. The original does this in one long
function, `CloseSession`, which knows every part of the program. Whoever adds something to the
beginning of a flight has to remember the end as well.

In a world of entities there is a better way. Everybody who creates something says to whom it
belongs:

```rust
{{#include ../../../crates/orbiter-sim/src/session.rs:labels}}
```

A ship *requires* the component `OfFlight`, and so do a planet and a base. In Bevy this means that
nobody can create a ship without it. Parts of a ship are its children, and children go with their
parents. At the end of the flight, one function removes everything with this mark:

```rust
{{#include ../../../crates/orbiter-sim/src/session.rs:begin}}
```

Resources are the other half. The clock, the focus and the list of failures exist once, and no
flight may see those of the flight before. For them there is a second way to say it:

```rust
{{#include ../../../crates/orbiter-sim/src/session.rs:renew}}
```

A plugin that writes `init_flight_resource` in the place of `init_resource` gets a new one for every
flight. The two schedules, `BeginFlight` and `EndFlight`, are for everything else. The renderer uses
them to build and to forget its camera.

Does it work? That can be counted. `ch06_sessions` flies to the Space Station four times in the same
world, and counts the entities during each flight and after it:

```text
{{#include ../../code/output/ch06_sessions.txt:1:5}}
```

A flight has hundreds of entities. After it there are a few more than in a new world, and this
number stays. In Bevy, resources and systems are entities, too, and some of them are created when
they are needed for the first time. What matters is that the number does not grow.

And if somebody forgets? The example adds two plugins that put a lamp into every flight. The first
one marks it, the second does not:

```text
{{#include ../../code/output/ch06_sessions.txt:6:15}}
```

One entity more with every flight. Nobody would notice it in an evening. But a lamp that is there
twice shines twice as bright, and a forgotten ship would still fly. So there are two tests that fly
twenty times, one for the simulation and one for the whole program with its renderer:

```rust
{{#include ../../../crates/orbiter-app/src/lib.rs:round_trip}}
```

The second one also counts meshes and images, which live on the graphics card and are much larger
than entities. It needs no window and no graphics card. Bevy accepts "none" as an answer to the
question for one, and everything except the drawing runs as usual.

The test in `orbiter-sim` asks for more. The ships must be in the same place after every flight, to
the last digit, and between two flights it flies another one with other rules. If a rule stayed
behind, the next flight would show it.

## Reading in the background

For a flight to the Space Station the program reads the planets, their atmospheres, the gravity
field of the Earth, the elevation around the bases and the ships. This takes a moment, and in this
moment the window should still answer. So the files are read by a *task* on another thread:

```rust
{{#include ../../../crates/orbiter-app/src/stage.rs:depart}}
```

The task gets copies of what it needs, and touches nothing of the world. Its result is a value of
type `Loaded`, which Volume 2, Chapter 19, built for exactly this split: one half reads files and
can fail, the other half fills the world and cannot.

A system asks once per frame whether the task is ready:

```rust
{{#include ../../../crates/orbiter-app/src/stage.rs:wait}}
```

If something is wrong with a file, the error goes into the resource `Trouble`, and the state goes
back. The Launchpad shows it in red above the button: the name of the file, the line and the reason.
A log file would have had the same words, but nobody looks there.

If somebody loses patience and presses "Cancel", the resource with the task is removed. The other
thread perhaps still reads a file to its end, but nobody asks for the result any more. There is
nothing else to clean up, because nothing has been put into the world yet.

## Finding the files

The planets, ships and scenarios belong to the original, and everybody has to install them
(User Manual, Chapter 2). They can be anywhere. The program looks in a fixed order:

```rust
{{#include ../../../crates/orbiter-app/src/places.rs:search}}
```

An option on the command line is different from the rest. Whoever names a folder there means this
one. If it is wrong, it would be no help to take another one silently.

If no folder is the right one, the Launchpad opens on its page "Files". It says where the program
has looked, and what to do. One can type the path or drop the folder onto the window. The program
then checks it and remembers it in the settings.

![The page for the files, on a computer without them. It names the folders in which the program has looked.](../images/screens/ch06-files.png)

Our own files are another question. The original lives in one folder and writes into it. On today's
systems a program is not allowed to change the folder in which it is installed, and several people
may use the same computer. Every system has a place for settings and one for data, and the crate
`directories` knows them. Appendix C lists them.

There is one variable for the opposite wish: if `ORBITER_HOME` names a folder, settings and flights
are in there. The tool that makes the screenshots of this book uses it, so that a picture does not
depend on the settings of whoever makes it.

## The list

The list is a tree of folders with the scenarios in them. To build it, the program needs only names
and opens no file. As soon as somebody selects a flight, it reads this one file:

```rust
{{#include ../../../crates/orbiter-core/src/catalog.rs:preview}}
```

`ch06_catalog` prints what comes out for one of them:

```text
{{#include ../../code/output/ch06_catalog.txt:31:38}}
```

Some descriptions are plain text, others have the tags of a web page. For these the original has a
web browser inside its dialog. We know the few tags that change how a text looks, and forget all
others:

```rust
{{#include ../../../crates/orbiter-core/src/description.rs:tagged}}
```

This is no parser for web pages, and it does not have to be one. The original comes with 152
scenarios, and we can look at all of their descriptions.

The program can fly all planets and most ships of the original, but not all. It would be unkind to
say so only after the start. A flight with such a ship gets a sign in the list and a sentence in its
description. To know this, the program has to look into every scenario:

```text
{{#include ../../code/output/ch06_catalog.txt:22:29}}
```

`Partial` says what is missing. `WithoutModule` means that the ship has a program which is not part
of this port. The sail gets one in Chapter 10, and the quadcopter in Chapter 11.

For this, all 152 files have to be read, and the description of every class of ships as well. So
another task does it while the list is already there, and the signs appear when it is done.

## Windows and buttons

The Launchpad needs lists, switches and text fields. We could draw them ourselves, as we did with
the instruments. But a text field alone, with its cursor, its selection and its clipboard, would
fill a chapter. The library *egui* has all of this. Its idea is unusual: there are no objects for
buttons. In every frame a function says what is to be seen, and gets back what somebody has done
with it. Such a library is called *immediate*.

```rust
{{#include ../../../crates/orbiter-app/src/launchpad/pages.rs:row}}
```

This draws one line of the list. `selectable_label` paints it and answers in the same moment whether
it was clicked. Nobody has to register a function for later, and the picture cannot show anything
else than the data, because it is made from them sixty times per second.

The price is that a function for drawing could also do anything. We do not let it. The pages get
what they show as a reference, and what they answer is one value:

```rust
{{#include ../../../crates/orbiter-app/src/launchpad/pages.rs:request}}
```

Only the caller changes the world. So the pages know nothing of Bevy, and a test can press their
buttons:

```rust
{{#include ../../../crates/orbiter-app/src/launchpad/pages.rs:test_click}}
```

`get_by_label` finds a button by its words, as a person does and as a program that reads the screen
aloud does. A button without a name would be invisible to both, and to the test.

egui draws with a camera of its own that sees no planets and no ships:

```rust
{{#include ../../../crates/orbiter-app/src/launchpad.rs:camera}}
```

It comes after all others (`order: 2`), and it does not clear what they have drawn. During a flight
it is on only while the menu or a window is open.

## Settings

The original knows more than 160 settings. It writes them into a file when the program ends, but
only those that are not as they were in a new installation. That is a good idea. When a later
version improves a default value, everybody gets it who has never touched it.

In Rust, a structure holds the settings, and `Default` says how they begin:

```rust
{{#include ../../../crates/orbiter-core/src/settings.rs:rules}}
```

`#[serde(default)]` makes every line in the file optional. Reading is then one call. To write only
the differences, both the settings and the default values are turned into tables, and what is the
same is left out:

```rust
{{#include ../../../crates/orbiter-core/src/settings.rs:changes}}

{{#include ../../../crates/orbiter-core/src/settings.rs:difference}}
```

The function knows none of our settings. When somebody adds one, there is nothing to do here.

```text
{{#include ../../code/output/ch06_settings.txt:1:16}}
```

Now it gets more difficult. An option on the command line, such as `--damage`, changes a setting
too, but only for this time. If the program wrote everything that is different from the default at
the end, the option would stay forever. So it has to know who has changed what:

![Where a setting comes from. Each step can change what the one before says. Only what somebody changes in the running program goes back into the file.](../images/ch06-settings.svg)

The program remembers how the settings were at the start, with all options. At the end it looks for
the differences between then and now, and puts only those into what was in the file:

```rust
{{#include ../../../crates/orbiter-core/src/settings.rs:updated}}
```

The same function serves a second time. During a flight the pilot can hide the names in the sky with
a key. When the flight ends, the differences between its beginning and its end become settings, and
the next flight begins without the names.

What if the file is broken, because somebody has edited it and made a mistake? The program starts
with the default values, shows the mistake on the Launchpad, and does not write the file. It would
be easy to "repair" it by overwriting. That would also delete everything that was right in it.

Somebody who comes from the original has a file `Orbiter.cfg`. A button reads it once, and takes
over what we have, too.

![The page with the settings. Whatever is changed here works from the next flight on, or at once.](../images/screens/ch06-settings.png)

## Saving a flight

In Volume 2, Chapter 19, we saved a scenario: ships, tanks, docking ports. A flight is more than
that. Where was the camera? Was the pilot behind a panel or in the virtual cockpit? What did the
displays show? All of this stands in the file as *blocks*, from `BEGIN_CAMERA` to `END_CAMERA`. The
original writes a new file from everything that it knows. We exchange blocks in the old one. What we
do not understand stays as it was.

There are three occasions. When a flight ends, it is saved as `(Current state)`, and the first line
of the list is then "Continue the last flight". When the pilot presses `Ctrl`+`S`, the flight is
saved in the folder `Quicksave`, with a number:

```rust
{{#include ../../../crates/orbiter-app/src/logbook.rs:quicksave}}
```

And the option `--save` writes a file wherever somebody wants it. On the Launchpad, a saved flight
can be copied under a name of its own, so that nothing overwrites it.

How good is such a file? There is a simple test. Fly, save, and fly on. Then begin with the file,
and fly for the same time. Both ships should be in the same place:

```rust
{{#include ../../code/examples/ch06_saving.rs:twice}}
```

```text
{{#include ../../code/output/ch06_saving.txt}}
```

For the glider at the Space Station the difference is zero. Not a small number, but zero: every
digit is the same. Our files contain numbers with as many digits as it takes to get exactly the same
number back. In Rust, this is what `{}` prints for an `f64`.

The shuttle is a harder case. When we first ran this program, the shuttle that was saved after 200
seconds was 2.3 kilometers away from its twin a hundred seconds later, and 25 meters per second
slower or faster. Nothing had failed, and no test was red. One number was missing in the file. The
main engines can turn, and the autopilot holds them where the thrust goes through the center of mass
(Chapter 5). The file did not say where that was. So after loading, the engines stood in their
middle, pushed beside the center of mass, and the autopilot needed some time to calm the ship down.

The original has the same gap. We added a line `GIMBAL` to the scenario, and now the difference is
three centimeters.

After 60 seconds, almost ten meters remain. At this time the boosters burn, and their steering is
rough: the nozzles go back and forth between two angles. Both shuttles do this, but not at the same
moments. A number that is rounded once somewhere is enough for that. (On our Linux machine, the same
program says 28 meters.)

Remember this test. It needs no idea of what might be wrong. It finds everything that belongs to the
state of the world and is not in the file.

## A stick

A pilot with a joystick wants to use it. Every system has another way to ask for it, and the crate
`gilrs` knows all three. What arrives is a list of axes with names and values between −1 and 1.
Which one is which? For the usual names we know it, and for all others the page with the settings
shows the values as they move, with a choice beside each.

A stick that nobody touches is never exactly in the middle. If the program obeyed, the ship would
turn slowly all the time. So the first part of the way does nothing. It is called the *dead zone*,
and in the original it is a quarter of the way.

The obvious solution is to ignore small values. But then the stick has a jump. At 24 percent nothing
happens, and at 26 percent the thrusters fire with a quarter of their force. Small corrections, for
which one buys a stick, would be impossible. So the rest of the way is stretched, and begins at
zero:

$$
e = \frac{\lvert x\rvert - z}{1 - z}
$$

Here $x$ is the way of the stick, $z$ the dead zone, and $e$ the effect. At the end of the way both
are 1. With $z = 0.25$, the thrusters fire with one percent of their force at 26 percent of the way.

![The effect of a stick. If small values are only cut off, the effect jumps from nothing to a quarter. With a proper dead zone it begins at zero.](../images/ch06-dead-zone.svg)

```rust
{{#include ../../../crates/orbiter-core/src/stick.rs:dead_zone}}
```

The lever for the engines has a different problem. It has no middle, and it stays where somebody
left it. If it stood at 80 percent from the last flight, a new flight would begin with 80 percent
thrust, while docked to a station. So it does nothing until somebody has moved it by eight percent
of its way:

```rust
{{#include ../../../crates/orbiter-core/src/stick.rs:lever}}
```

After that it speaks only when it moves. This leaves room for the keys. Whoever closes the engines
with a key does not have to argue with a lever that says something else.

We wrote and tested this part without a real joystick. The tests give the program the values that a
device would send. If yours behaves in a strange way, look at the names of its axes on the page with
the settings, and tell us.

## Without a window

The original can fly without graphics, and with this and an end, every scenario becomes a test. With
our architecture there is little to do. `orbiter-sim` never knew that there was a window:

```rust
{{#include ../../../crates/orbiter-app/src/headless.rs:fly}}
```

`--headless` flies as fast as the computer can. A flight without an end would run forever, so the
program asks for one.

> [!NOTE]
> **Different from the original.** One window has several states, and the original opens a second
> one. Without the files of the original our Launchpad opens and explains it. Quicksaves have
> numbers that continue after a new start; the original begins at 1 again and overwrites older
> files. Without a window we fly as fast as we can, while the original waits for the clock on the
> wall unless its steps have a fixed length. Options never come into the file with the settings. The
> axes of a joystick can be assigned freely. A saved shuttle remembers where its engines point.

## In Orbiter

| Here | There |
|---|---|
| `session.rs`, `stage.rs` | `Orbiter::CreateRenderWindow`, `CloseSession` in `Orbiter.cpp` |
| `launchpad.rs`, `pages.rs` | `Launchpad.cpp`, `TabScenario.cpp`, `OptionsPages.cpp` |
| `settings.rs` | `Config.cpp` |
| `options.rs` | `cmdline.cpp` |
| `description.rs` | `Html2Text` in `TabScenario.cpp` |
| `stick.rs` | `UserJoyInput_OnRunning` in `Orbiter.cpp`, `DInput.cpp` |

The Launchpad of the original is made of Windows dialogs, with one class for each tab. We could port
what it does, but none of its code.

## At work

Without options the program opens the Launchpad:

```sh
cargo run --release
```

Type a part of a name, and press `Enter` to fly. `Ctrl`+`Q` ends the flight and brings you back, and
the flight that you left is the first in the list. An option about a flight skips the Launchpad:

```sh
cargo run --release -- --scenario "Delta-glider/Docked at ISS"
```

And this flies for ten minutes in a few seconds, and writes the end into a file:

```sh
cargo run --release -- --headless --scenario "Delta-glider/Docked at ISS" \
    --max-time 600 --save later.scn
```

```text
Wed Mar 14 00:50:41 2001 UT: 600.0 seconds in 36001 steps
```

Why not 36,000? A sixtieth of a second is no round number for a computer. After 36,000 steps their
sum is 599.9999999998, and this is not yet ten minutes.

## How we know

- `twenty_flights_leave_nothing_behind` flies the whole program from the Launchpad into a flight and
  back, and `the_same_flight_twenty_times` compares the ships to the last digit.
- The tests of the pages press buttons, type words and open folders.
- `options_do_not_come_into_the_file` checks what is written, and that a broken file is not touched.
- `every_scenario_survives_being_saved` reads all scenarios of the original, saves each and reads it
  again.
- The dead zone and the lever have the numbers of the original in their tests.

## What it leaves out

- The Launchpad has no page for modules. Chapter 10 decides what a module is here.
- The original keeps a picture of the last moment of a flight and shows it beside the description.
- Some descriptions of the original are pages in help files of Windows. We show the plain text.
- During a flight without a window, the original accepts commands in the terminal.
- A button on the stick can make it a rudder in the original.

## Summary

- States say what the program does. `OfFlight` says what belongs to a flight, and one function
  removes it. Counting shows whether anything was forgotten.
- Tasks read files in the background. Errors go back to the Launchpad, with the name of the file and
  the line.
- The program looks for files in a fixed order, and writes only where the system expects it.
- Only settings that somebody has changed are stored. Options of the command line are not.
- A saved flight is complete if it goes on as if nobody had interrupted it. This test found a number
  that the original forgets, too.
- A dead zone has to begin at zero, and a lever has to wait until it is touched.

## Exercises

1. **Half a stick.** The dead zone is a quarter of the way. How far do you have to push the stick
   for half of the effect? Then look at a stick that is pushed to 0.3 in both directions at once.
   How far from the middle is it, and what do two separate dead zones make of it? Write a dead zone
   that is round.
   *Hint:* $\sqrt{0.3^2 + 0.3^2}$. Keep the direction, and change only the length.
2. **Four digits.** The original writes velocities with four digits after the point, in meters per
   second. How large can the error be, and how far away is the ship after one day in orbit because
   of it?
   *Hint:* Volume 2, Chapter 13: a ship that is lower by $\Delta a$ gains $3\pi\,\Delta a$ per
   revolution. A change of the speed along the orbit by $\delta v$ changes $a$ by $2a\,\delta v/v$.
3. **Who wins?** The file says `damage = false`. Somebody starts the program with `--damage`, and
   switches damage off on the Launchpad. What is in the file afterward? What if the file said
   `true`, the option `--set rules.damage=false`, and somebody switches it on?
   *Hint:* `updated` compares with the start, not with the file.
4. **The culprit.** The test with twenty flights says that there is one entity too much. It does not
   say which. Write a function that gives the names of everything that a flight has left behind.
   *Hint:* two sets of entities, and `Name`.
5. **Only the last three.** Let the program save the flight every ten minutes, but keep only the
   last three files of every flight. Which files can go?
   *Hint:* sort by the name of the flight and by the number, not by the text of the number.
6. **Typing errors.** Somebody types `dokced at iss` into the search field and finds nothing. How
   many letters are different from the right name? Write a search that forgives a few of them.
   *Hint:* the *edit distance*. The distance between two words follows from those between the words
   without their last letters.
