# Keys, Sticks and Thrusters

A ShuttlePB has fourteen small thrusters, and you have two hands. When you press "nose up", four of
them must fire, two at the front that push up and two at the back that push down. Press "up", and it
is a different four. Somewhere between the key and the nozzle, somebody has to know this.

In Chapter 3 the simulator learned to fire a group of thrusters. In this chapter we put a pilot in
front of it. The way from a finger to a force is short, but it has several stations, and each of
them should know as little as possible about the others.

**In this chapter you will learn:**

- how a group of thrusters turns a ship, or moves it
- the difference between a lever that stays and a key that is held
- why the simulation must not know about keys
- how to read the original's key files
- how to fly on a keyboard without a numeric pad

## Turning and moving

![Six of the twelve groups of small thrusters on the ShuttlePB. The arrows show the force on the ship.](../images/ch05-thrusters.svg)

Look at the arrows for "nose up". The two in front push up, and the two behind push down. The forces
cancel, and the torques add up. For "up", all four push in the same direction, and now it is the
torques that cancel. The same eight thrusters do both, and "nose down", "down" and the two banks as
well.

The program of this chapter lets each group of the ShuttlePB fire with full thrust and adds up its
forces and torques:

```text
{{#include ../../code/output/ch05_controls.txt:1:15}}
```

Every line has a zero in one of the two columns. This is what makes a ship easy to fly: a hand on
the stick does one thing at a time.

The numbers also say how the ship will feel. To raise the nose, four thrusters of 200 newtons push
with an arm of 3 meters, which makes 2400 newton meters. A full ShuttlePB has a moment of inertia of
$1250 \cdot 2.28 = 2850$ kg m² about this axis, so in one second it gets a spin of 48 degrees per
second. That is a lot. If you hold the key for a second, the ship makes a full turn every seven and
a half seconds from then on, until somebody stops it. Beginners always press too long. In space, a
tap is a command, and it has to be taken back with an equal tap to the other side.

## Two kinds of commands

There are two ways to tell an engine what to do.

A **lever** stays where you put it. You raise the main lever a little, take your hand away, and the
engine burns on. This is right for long burns.

A **key** counts as long as you hold it. When you let go, the engine stops. This is right for short
pushes, and for everything that must not be forgotten.

The simulator has both, in the two fields of the `Throttle` from Chapter 3. The level of an engine
is the lever plus the key, and never more than 1:

![The level of the main engine. A lever is moved and stays. A key gives full thrust as long as it is held.](../images/ch05-levers.svg)

The main engines can be commanded in both ways: `Ctrl` with `+` moves the lever, and `+` alone is
full thrust. The small thrusters have no lever. If a small thruster could stay on, the ship would
spin faster and faster while you look out of the window.

Now, what can a pilot do with the hands? We write it down:

```rust
{{#include ../../../crates/orbiter-sim/src/pilot.rs:control}}
```

There are only a few kinds of things. You can fire a group, raise a lever, lower it, or cut the main
engines at once. (The brakes of the wheels and the trim have their use in Volume 3. The last four
levers belong to ships of Volume 4, and `Throttle` to joysticks, which come there, too.) `Pilot` is
a component of the ship. Before each step, somebody notes in it what the hands do, and how strongly.

Notice what is *not* there. The word "key" does not appear in the code. This module belongs to
`orbiter-sim`, which runs without a window. A test can be a pilot, or a script, a joystick, or
somebody on the other side of a network. The simulation cannot tell the difference, and this is a
promise that we will use often: in the last chapter of this volume, a program flies a whole mission.

## One key, two meanings

The numeric pad has not enough keys for twelve groups. So the original gives the small thrusters a
mode. In one mode the keys turn the ship, and in the other they move it, and `Num /` changes between
them:

```rust
{{#include ../../../crates/orbiter-sim/src/pilot.rs:mode}}
```

The key `Num 2` asks for both, "nose up" and "up". The mode decides which wish is heard:

```rust
{{#include ../../code/examples/ch05_controls.rs:modes}}
```

```text
{{#include ../../code/output/ch05_controls.txt:27:30}}
```

The numbers in the table are those of the `Push` during the last step, of which the program keeps a
copy. The main engines do not care about the mode. The scenario files store it as `RCSMODE`, where
RCS stands for *reaction control system*, the usual name for all small thrusters of a ship together.

## The ship obeys

Now the ship has to do what its pilot wants:

```rust
{{#include ../../../crates/orbiter-sim/src/pilot.rs:obey}}
```

The lines about rudders and brakes are for the runway and the air of Volume 3, and those about pods,
ramjets and the joints of an arm for ships of Volume 4. A ship without them goes past. A ship with
the marker `Playing` repeats a recorded flight, and nobody may disturb it.

This system runs in the phase `Thrust::Command`, before the engines burn. The call of `mem::take`
leaves an empty list behind, so nothing that was held once is held forever.

A lever needs 5 seconds from zero to full thrust. These are seconds of the *simulated* time, because
`clock.step()` is the length of the step. At a time warp of 10, the lever is ten times as fast:

```text
{{#include ../../code/output/ch05_controls.txt:32:35}}
```

The original does it in the same way, and every pilot is surprised by it once. It is not wrong: at a
time warp of 10, a burn is over ten times as fast as well.

The main lever has a peculiarity. It is one lever for two groups of engines. Push it forward, and
the main engines burn. Pull it back beyond the middle, and it is the turn of the retro engines:

```rust
{{#include ../../../crates/orbiter-sim/src/engines.rs:levers}}
```

If one side is still open, `shift_main` closes it first. It never goes through the middle in one
step. That is a kindness for the pilot, who can pull the lever back without looking and finds the
engines off.

The lever begins at what the engines do now, even if a key does it. Hold the key for full thrust,
touch the key of the lever, and let go of both: The lever stands at the front, and the engines stay
on. This works in the original, too, and it saves the pilot five seconds.

The example flies with these commands, for 12 seconds:

```rust
{{#include ../../code/examples/ch05_controls.rs:program}}
```

```text
{{#include ../../code/output/ch05_controls.txt:17:25}}
```

The key "nose up" does not disturb the main engine, and "main key" does not move the lever, which
stands at 0.6 all the time. The key adds a full level, but the engine cannot do more than 30
kilonewtons. When it is released, 18 are left, as before.

## From keys to actions

Everything that is about keys belongs to `orbiter-view`, on the other side of the border. Volume 1
needed a keymap for the camera, a list of actions and their keys. Now it becomes longer. A key is
held, alone or together with others:

```rust
{{#include ../../../crates/orbiter-view/src/input.rs:chord}}
```

The original has the same idea. It calls the actions *logical keys*, and there are 105 of them. The
file `keymap.cfg` connects them with the 95 real keys that it knows, one line for each action:

```text
RCSPitchUp = NUMPAD2
LPRCSPitchUp = NUMPAD2 CTRL
```

`LPRCS` is for *low power*: with `Ctrl`, the small thrusters push with a tenth of their force. Our
keymap uses the same names and the same format, so pilots who have their own file can bring it
along. This is how a line is read. The function `key_named` looks a name up in the table of the 95
names and their keys:

```rust
{{#include ../../../crates/orbiter-view/src/input.rs:read_chord}}
```

What a held key means for the ship is a question of a few lines:

```rust
{{#include ../../../crates/orbiter-view/src/input.rs:hands}}
```

And in the program, one small system carries the message over the border:

```rust
{{#include ../../../crates/orbiter-app/src/control.rs:fly}}
```

The resource `Focus` says which ship the person at the keyboard flies. A scenario names it, and `F3`
shows a list of the others. The system first takes the hands of *all* pilots off everything. When
you change the ship while you hold a key, the old ship must not fly on with it.

## Without a numeric pad

Nearly every key for flying is on the numeric pad, and a small laptop has none. The first Orbiter
came out in 2000, when a computer was a box under a desk with a large keyboard. But already the
laptops of that time had to do without the pad, and they hid it under the right hand: the keys `7`,
`8`, `9`, `U`, `I`, `O`, `J`, `K`, `L` and `M` lie nearly like the numbers of a pad, and a special
key turned them into it.

We do the same. As long as the left thumb holds the **space bar**, the keys under the right hand are
the pad:

![The pad for keyboards that have none. While the space bar is held, the colored keys are the pad.](../images/appd-compact.svg)

A short tap on the space bar locks the pad, and another one releases it. Behind this is a table and
a system that copies the keyboard:

```rust
{{#include ../../../crates/orbiter-view/src/pad.rs:layer}}
```

```rust
{{#include ../../../crates/orbiter-view/src/pad.rs:translate}}
```

Two of the resources are for Volume 4. While somebody types text into a window, `KeysAreTaken` says
that no key is meant for the ship. And a `Ghost` holds keys that a program presses, and no hand.

The keymap looks only at the copy. It cannot know whether a `Num 2` was a real one, and it does not
have to. So the compact pad works with every keymap, also with one that somebody brings along.

## In Orbiter

Two functions of `Orbiter.cpp` read the keyboard while the time runs. `KbdInputImmediate_OnRunning`
looks at the keys that are held, and `KbdInputBuffered_OnRunning` at those that have been pressed.
Open dialogs and plugins may take a key away before them. The first thing that both functions do is
to offer the keys to the module of the ship. Keys with `Shift` go to the displays. In our port, the
kind is a part of the action: `Action::Hold` is asked for in every frame, and
`Action::ChangeThrusterMode` once.

The original also reads a joystick. Forward and back is the pitch, left and right is the bank, or
the yaw if a third button is held, and the throttle moves the main lever.

> [!NOTE]
> **Different from the original.** In Orbiter, a key acts in the frame after the one in which it was
> read, because the keyboard is asked at the end of a frame. Here it acts at once. The original can
> also tell the left `Ctrl` from the right one in a keymap. We read `LCTRL` and `RCTRL`, and mean
> both.

## How we know

We have compared all keys of our keymap with the table in `Keymap.cpp` once. That is a check for the
day on which we wrote it. A test looks for something that can happen every day, when somebody adds
an action: two actions on the same key.

```rust
{{#include ../../../crates/orbiter-view/src/input.rs:test_keys}}
```

There are three good reasons for sharing a key, and the test knows all of them. One action turns the
ship, and the other one moves it. Or one action belongs to a camera outside, and the other one to
the instrument panel inside (Volume 4, Chapter 2): nobody can be at both places. Or the two actions
move parts that no ship has together. `K` opens the nose cone of a Delta-glider and the doors of the
payload bay of a space shuttle. For this reason the test looks through all ships.

The common lever is tested with a Delta-glider, because the ShuttlePB has no retro engines:

```rust
{{#include ../../../crates/orbiter-sim/src/pilot.rs:test_lever}}
```

And a test types on a keyboard that does not exist, to see whether the space bar does its work:

```rust
{{#include ../../../crates/orbiter-view/src/pad.rs:test_pad}}
```

## What it leaves out

- Joysticks and gamepads. Exercise 5 shows how little is missing, and Volume 4, Chapter 6, adds
  them.
- Rudders, trim and wheel brakes need the air and the ground of Volume 3.
- The program reads a keymap, but you cannot change it with the mouse. The option `--keys` prints
  all keys in the format of the file. Change the lines that you do not like, and save them as
  `keymap.cfg` in the folder with the original's files, or in that of your settings
  (Volume 4, Appendix C).
- The keys for the parts of a ship, such as `G` for the landing gear, come in Volumes 3 and 4.

## Summary

- A turning group has a torque and no force. A moving group has a force and no torque.
- A lever stays, and a key counts as long as it is held. Their sum is the level, from 0 to 1.
- The simulation knows `Control` and `Pilot`. Only the program with the window knows keys.
- One mode decides whether the small thrusters turn or move the ship.
- Levers move in simulated time.
- The space bar turns the letters under the right hand into a numeric pad.

## Exercises

1. A full ShuttlePB drifts in space without any spin. You tap "nose up" for a tenth of a second,
   wait, and tap "nose down" for a tenth of a second. How long do you have to wait until the nose
   has risen by 90 degrees? *Hint:* the spin between the taps is constant.
2. Hold `Num 2` and `Num 4` together. Which thrusters of the ShuttlePB fire, and with which level?
   What is the torque? *Hint:* thruster 1 is in both groups, and a level is never more than 1. What
   do the four thrusters do that get a wish from only one group?
3. The main lever of a Delta-glider stands at 0.7, and you hold the key for full retro thrust. Which
   engines burn while you hold it, and which ones when you let it go? *Hint:* find the lines in
   `obey` that say so. How can an engine be held at $-1$?
4. At a time warp of 100 and 60 frames per second, by how much does a lever move in one frame? What
   does this mean for a pilot who wants half thrust? *Hint:* the lever moves by 0.2 per simulated
   second.
5. Write a system for a gamepad: the left stick turns the nose, and the right trigger is the key for
   the main engines. *Hint:* `Query<&Gamepad>` gives you the gamepads, and `Pilot::hold` wants a
   strength from 0 to 1. A stick never comes to rest exactly in the middle.
