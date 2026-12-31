# Chapter 9 · Engines and Thrusters

> [!NOTE]
> **Different from the original.** Levers for the mouse are only in the cockpits with panels. The
> box with your ship says `Thrusters turn`, `move` or `off` instead of `ROT`, `LIN` and `OFF`.

A ship has two kinds of machinery for moving. **Engines** are strong and change where you go. **Thrusters**
are weak and change where you look. This chapter is about both, with the Delta-glider as the
example, because most people learn on it.

## Three groups of engines

![The engines of the Delta-glider; the longer the flame, the stronger the engine.](../images/ch09-engines.svg)

- The **main engines** are at the back and push the ship forward. They do most of the work: launch,
  changes of the orbit, the way to the Moon.
- The **retro engines** point forward and push the ship backward. They are much weaker, a fifth of
  the main engines in the Delta-glider. You use them to brake in front of a station without turning
  around. In the Delta-glider they sit behind two doors in the wings, and nothing happens until
  these are open: `Ctrl`+`K`.
- The **hover engines** point down and carry the ship. You need them for landing where there is no
  air, and for taking off without a runway.

Not every ship has all three. The small ShuttlePB has no retro engines, and the Atlantis has neither
retro nor hover engines. They brake as real spacecraft do: they turn around and use the main
engines.

## The throttle

| Key | What it does |
|---|---|
| `Ctrl`+`Numpad +` | more main thrust; it stays when you let go |
| `Ctrl`+`Numpad -` | less main thrust, then retro thrust |
| `Numpad +` | full main thrust while you hold the key |
| `Numpad -` | full retro thrust while you hold the key |
| `Numpad *` | main and retro engines off |
| `Numpad 0` | more hover thrust; it stays |
| `Numpad .` | less hover thrust |

![Twenty seconds at the throttle: the keys above, and what the engines do.](../images/ch09-throttle.svg)

Main and retro engines are one lever. Its middle is zero, forward is main, backward is retro. The
figure shows a short exercise. `Ctrl`+`Numpad +` for three seconds opens the main engines to 60
percent, a fifth per second, and they stay there. `Numpad +` gives full thrust as long as it is
pressed, and then the old setting returns. `Ctrl`+`Numpad -` closes the engines, passes through zero
and opens the retro engines. `Numpad *` ends everything.

That gives you two ways of flying a burn:

1. **By hand,** for short burns: hold `Numpad +`, watch the instrument, let go.
2. **With a setting,** for long ones: hold `Numpad +`, press `Ctrl` as well, and let go of both. The
   engines stay at full thrust, and your hands are free. `Numpad *` stops them.

You can also move the levers in the cockpit with the mouse, or use the throttle of a joystick
(Chapter 10).

> [!WARNING]
> A setting stays until you change it, and a forgotten one percent of thrust ruins an orbit in a few
> minutes. After every burn, look at the engine display. If it is not at zero, press `Numpad *`. The
> hover engines have their own setting and do not obey that key; close them with `Numpad .`.

## What thrust does

An engine does not give you a speed. It gives you a **change of speed**, every second a bit more. In
space nothing takes it away again, so a ship that burns for ten seconds and stops goes on at the new
speed forever.

How much each second brings depends on the thrust and on the mass. A full Delta-glider gains 13
meters per second in every second at full thrust. That is a third more than what a falling stone
gains, and you would feel it as one and a third times your weight. When the tanks are nearly empty,
the same engines give more than twice as much, because there is less to push.

Because the change of speed is what counts, pilots measure everything in it. They call it **delta-v**,
written Δv. A maneuver costs so many meters per second, and a ship can deliver so many until its
tanks are dry:

| Maneuver | Delta-v |
|---|---|
| Moving around near a station | a few m/s |
| Raising the other side of a low orbit by 100 km | 29 m/s |
| Leaving a low orbit for reentry | 75 to 100 m/s |
| Leaving a low orbit for the Moon | about 3,100 m/s |
| From the ground into orbit | about 9,000 m/s, with losses |

The Delta-glider carries about 30,000 meters per second. This is a ship of the future, whose engines
use their fuel about ten times better than real ones. With the Atlantis you will have to be careful
with every one. Volume 2, Chapter 4 explains the rocket equation behind this, and
Volume 2, Appendix B has a map of what it costs to go where.

**Air costs thrust.** The outside pressure works against an engine. At sea level the Delta-glider's
engines have only four fifths of their thrust. The hover engines cannot carry it there with full
tanks, so on Earth you use a runway. On the Moon, a quarter of the hover thrust is more than enough.

## Fuel

Fuel is limited, unless you say otherwise. The launchpad has a switch *Tanks stay full* on its page
with the settings. Switch it on for your first flights. The engines then run as long as you like,
and the ship keeps its weight.

The Delta-glider has two tanks. The main tank holds 12,900 kilograms for main, retro and hover
engines, and lasts about 27 minutes at full main thrust. A small one holds 600 kilograms for the
thrusters. They are separate. A ship can have plenty of fuel and still be unable to turn, because
someone played with the thrusters. When the ship stands on a landing pad, its tanks are filled again
by themselves, unless you have switched off *Landing pads fill the tanks*.

## Turning: the thrusters

Small thrusters sit at the nose, at the tail and at the wing tips. Together they are the **reaction
control system**, RCS. They always work in pairs that push in opposite directions, so the ship turns
without going anywhere.

![Three ways to turn, and the pair of thrusters that does each of them.](../images/ch09-rotation.svg)

- **Pitch:** the nose goes up (`Numpad 2`) or down (`Numpad 8`). It is the same as with a stick:
  toward you is up.
- **Yaw:** the nose goes to the left (`Numpad 1`) or right (`Numpad 3`).
- **Bank:** the ship rolls about its long axis, to the left (`Numpad 4`) or right (`Numpad 6`).

With `Ctrl` held down the thrusters work at a tenth of their force. Use this near a station, or
whenever you need to be exact.

## Turning does not stop

This is the point at which every beginner loses the ship. In an aircraft, you let go of the stick
and the turning ends, because the air ends it. Here nothing does.

![One second on the key makes the ship turn at six degrees per second, until something stops it.](../images/ch09-coasting.svg)

After one second of `Numpad 2` the Delta-glider turns at six degrees per second, and it will go on
until next year. To stop it you have two ways:

1. Press the opposite key for as long as you pressed the first one. This is good practice.
2. Press `Numpad 5`, *kill rotation*. An autopilot fires the right thrusters until the ship is at
   rest.

The second is the most important key in this book. Whenever you feel lost, press `Numpad 5` first.

The habit to learn is: **tap, wait, stop.** Tap a key, let the ship turn slowly, and stop it when
the nose is where you want it. Ten slow degrees use less fuel than ten fast ones, and you will
arrive at the right place instead of beyond it.

## Moving without turning

The same thrusters can also push in the same direction. Then the ship does not turn; it shifts. This
is called **translation**, and it is made for docking.

![The thrusters in translation mode: up, to the left and forward.](../images/ch09-translation.svg)

`Numpad /` changes between the two modes, and `Ctrl`+`Numpad /` switches the thrusters off. In
translation mode the keys mean:

| Key | Moves the ship |
|---|---|
| `Numpad 2`, `Numpad 8` | up, down |
| `Numpad 1`, `Numpad 3` | to the left, to the right |
| `Numpad 6`, `Numpad 9` | forward, back |

The box with your ship shows the mode, and so does a dial on the panels, with `ROT`, `LIN` and
`OFF`. Learn to look at it before you press anything near a station. Pressing `Numpad 8` in the
wrong mode is how docking ports are bent.

What was true for turning is true for shifting: it goes on. After a second of `Numpad 6` you drift
forward by a fifth of a meter per second, until you press `Numpad 9` for a second.

## Why you do not fly where you look

Imagine that you are in orbit at 7,700 meters per second, and you turn the ship to the right. What
happens to the orbit? Nothing. You now fly sideways. Turn once more, and you fly backward, still at
7,700 meters per second, still along the same line.

Only when an engine fires does the direction of the nose matter, and then it decides in which
direction speed is *added*. If you point to the right and burn for ten seconds, you go 131 meters
per second to the right **and still 7,700 forward**. The path bends by about one degree.

So every maneuver in space has three parts: turn to the right direction, wait for the right moment,
burn for the right time. The autopilots of Chapter 11 do the first for you. The instruments of Part
IV tell you the second and the third.

## In short

- `Numpad +` while you hold it, `Ctrl`+`Numpad +` for a setting, `Numpad *` for off.
- Speed stays. Turning stays. `Numpad 5` stops the turning.
- `Numpad /` changes between turning and moving. Look before you press.
- Count in delta-v.
