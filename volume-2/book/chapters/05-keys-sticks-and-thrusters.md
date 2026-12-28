# Chapter 5 · Keys, Sticks and Thrusters

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapters 3 and 4. *Orbiter:* `Src/Orbiter/Keymap.cpp`, `Orbiter.cpp`
> (`UserInput`), `Vessel.cpp` (thruster groups). *Programs:* `ch05_controls`.

A ship has fourteen thrusters, and you have two hands. When you press "nose up", four
thrusters must fire, two at the front pushing up and two at the back pushing down. Press
"up", and it is a different four. Between the key and the nozzle there is a small translation,
and it has to work for a keyboard with a numeric pad, for a joystick, and for a laptop that
has neither.

**In this chapter you will learn:**

- how thrusters are combined into groups that turn or move the ship
- the difference between a lever that stays and a key that is held
- how keys become actions, and why the simulation must not know about keys
- how to read the original's key files
- how to fly on a keyboard without a numeric pad

## Groups

![Six of the twelve groups of small thrusters on the ShuttlePB. The arrows show the force on the ship.](../images/ch05-thrusters.svg)

A group is a list of thrusters that get the same command. The original has 15 groups with a
fixed meaning: main, retro and hover engines, six for turning and six for moving. The arrows of
a turning group cancel as forces and add up as torques; for a moving group it is the other way
around. For the ShuttlePB with thrusters of 200 newtons:

| Group | Thrusters | Force | Torque |
|---|---|---|---|
| nose up, nose down | 4, lever arm 3 m | 0 | 2400 N m |
| nose left, nose right | 2, lever arm 3 m | 0 | 1200 N m |
| bank left, bank right | 4, lever arm 1 m | 0 | 800 N m |
| up, down | 4 | 800 N | 0 |
| left, right | 2 | 400 N | 0 |
| forward, back | 1 | 200 N | 0 |

One thruster can belong to several groups. Its level is the sum of what they ask for, and it
never exceeds one.

## Levers and keys

![The level of the main engine. A lever is moved and stays. A key gives full thrust as long as it is held.](../images/ch05-levers.svg)

The level of a thruster has two parts. The *permanent* part is a lever: `Ctrl` with `+` on the
numeric pad moves it by 0.2 per second. The *override* is a key that is held, and it is set to
zero after every step. Their sum is cut off at 0 and 1. The small thrusters have only the
override, with full thrust, or a tenth of it while `Ctrl` is held.

The main and the retro engines share a lever: whoever pushes the main engine up first takes
back the retro engine. The speed of the lever counts in *simulated* time, so at a time warp of
10 it moves ten times as fast. That is a detail of the original that every pilot notices once.

## Actions

The core of the design is an enum. The simulation receives `Action::PitchUp` with a strength
between 0 and 1 and never learns whether a key, a stick, a script or a test sent it. A second,
separate table connects actions with keys. The original does the same with "logical keys" in
`Keymap.cpp`, 105 of them, stored as lines of text like this:

```text
RCSPitchUp = NUMPAD2
LPRCSPitchUp = NUMPAD2 CTRL
```

The names in the file and the rule for modifiers are those of the original, so a pilot can
bring along a changed keymap. Its keys are places on the keyboard, not letters, and Bevy's
`KeyCode` means the same. On a German keyboard the prograde key `[` is therefore `Ü`.

## Without a numeric pad

Nearly every flying key of the original is on the numeric pad, and a MacBook has none. Appendix D
has a plan: while the left thumb holds the space bar, the letters under the right hand are the pad,
as they were on the laptops of the 1990s.

## In Orbiter

Two functions read the keyboard: `KbdInputImmediate_OnRunning` looks at keys that are held,
and `KbdInputBuffered_OnRunning` at keys that were pressed. In between, dialogs, the displays, and the
ship's module may take a key. All this happens at the end of a frame, so a command acts in the
next one. The joystick has a dead zone and its own axes: bank and pitch on the stick, yaw on
the twist or with the third button, and the throttle for the main engine.

## At work

`ch05_controls` flies a short program of actions without a window and prints levels, torques
and the resulting spin. With a window, the simulator shows the active thrusters as arrows.

## Open questions

- Is the layout of Appendix D good? It has to be flown, not discussed.
- Gamepads: Bevy supports them, the original does not know them. A default mapping would be a
  gift to beginners.
