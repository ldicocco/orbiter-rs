# Chapter 10 · The Keyboard and the Joystick

> [!NOTE]
> **About joysticks.** We could test them only with a program that plays the part of a stick. If
> yours does something strange, please tell us.

You can fly everything in this manual with a keyboard. A joystick is pleasant in air and unnecessary
in space. This chapter explains how the keys are arranged, how to change them, what to do without a
numeric keypad, and how to set up a stick. The complete list of keys is in Appendix A.

## The idea behind the keys

You do not have to learn 100 keys. You have to learn how they are grouped.

| Group | Where | Examples |
|---|---|---|
| Flying the ship | numeric keypad | `Numpad 5` stop turning |
| Autopilots | right end of the letter rows | `[` prograde, `L` level |
| Looking | function keys and arrows | `F1` inside and outside |
| Time | `T`, `R` | faster, slower |
| Parts of the ship | letters | `G` landing gear |
| Instruments | `Shift` with a letter | left `Shift` for the left screen |
| The program | `Ctrl` with a letter | `Ctrl`+`S` save, `Ctrl`+`P` pause |

Two rules help you to guess:

- **`Ctrl` makes flying finer.** With a key for turning it means a tenth of the force. With the
  engine keys it means *set and keep* instead of *full while pressed*.
- **`Shift` is for the screens.** The left `Shift` key speaks to the left multifunction display, the
  right one to the right. Chapter 14 has more.

The combination must match exactly. `Ctrl`+`Shift`+`P` is not `Ctrl`+`P`, and does nothing.

## The numeric keypad

![The numeric keypad in rotation mode, in translation mode, and its keys for the engines.](../images/ch10-keypads.svg)

Put your right hand on it with the middle finger on the `5`. Then the fingers find everything:

1. **Up and down** are `8` and `2`. They work like a stick that you push forward and pull back: `8`
   pushes the nose down, `2` pulls it up.
2. **Left and right** beside the `5` roll the ship: `4` and `6`.
3. **The lower corners** turn the nose left and right, like pedals: `1` and `3`.
4. **The right edge** is the throttle: `+` for forward, `-` for backward.
5. **The bottom row** carries the ship: `0` for more hover thrust, `.` for less.
6. **The top row** has the switch between turning and moving, `/`, and the emergency stop for the
   engines, `*`.

The left hand stays free for the letters, `Ctrl` and `Shift`.

`Num Lock` does not matter. The simulator looks at the key and not at the digit.

## Without a numeric keypad

Most laptops have no keypad, and neither do the small keyboards that come with many Macs. You have
three possibilities.

**A keypad to plug in.** They cost little and are the best solution if you want to fly regularly.
The program does not care whether the keypad is part of the keyboard.

**The compact layout.** Orbiter does not have it. While you hold the space bar with your left thumb,
a block of letters on the right side becomes the keypad.

![The layout for keyboards without a numeric keypad: a block of letter keys stands in for it.](../images/ch10-laptop.svg)

Old laptops had this block printed on their keys, so some hands still know it. The block has the
same shape as a keypad: `I` is the `5` in the middle, and around it lie the others. When you release
the space bar, the letters are letters again. A short tap on the space bar locks the keypad, and
another tap releases it, so that your thumb can rest. While it is locked, `;` is the main engine and
`L` turns the nose to the right. So release it before you press a key for an autopilot.

**Your own keys.** You can assign every function to another key, as the next section shows. This is
also the way for people who can only use one hand, or who have a keyboard with an unusual shape.

## Changing the keys

The keys are listed in a text file, `keymap.cfg`. One line gives one key:

```text
Pause = P CTRL
IncSimSpeed = T
RCSPitchUp = NUMPAD2
HUDColour = H ALT
```

To the left stands the name of the function, to the right the name of the key, and behind it the
keys that must be held: `SHIFT`, `CTRL` or `ALT`. The original can ask for one side only, such as
`LSHIFT` or `RCTRL`. Here either side will do.

1. Quit the program. It reads the file when it starts.
2. Let the program write a file with all keys: `cargo run --release -- --keys > keymap.cfg`. Move it
   into the folder of your settings, which the launchpad shows on its page *Files*. If there is one
   already, make a copy of it first.
3. Change the line that you want, and save.
4. Start the program and try the key.

A function that is missing from the file has its normal key. A function whose key the program cannot
read has none. If you give one key to two functions, it does both, which is rarely what you want.
And if nothing works anymore, delete the file. The program then returns to the normal keys. Appendix
A has the names of all functions and keys.

The keys of the multifunction displays are fixed and not in the file. Those that belong to a ship,
such as `G` for the landing gear, are in it; in the original they are fixed, too. A file
`keymap.cfg` in the folder with the original's files works as well. If both are there, yours has the
last word.

> [!NOTE]
> The simulator goes by the **place** of a key. On a German keyboard, the key for the normal
> direction, `;`, is the one with the Ö, and `Z` for a narrower view is the one with the Y. The
> names in the file are those of an American keyboard.

## The joystick

Plug it in, open the page *Settings* on the launchpad (Chapter 4), and move the stick. Its axes
appear in the section *Joystick*, each with a bar that shows where it is, and with a choice for what
it does. The usual ones are set already. If an axis works the wrong way round, mark it as *reversed*.
You can use two devices together, such as a stick and a separate throttle.

![What the axes of a joystick do in rotation mode.](../images/ch10-joystick.svg)

| Movement | Turning (`ROT`) | Moving (`LIN`) |
|---|---|---|
| back, forward | nose up, nose down | up, down |
| left, right | roll left, roll right | – |
| twist, or pedals | nose left, nose right | left, right |
| throttle | main engines | main engines |
| hat | look around, or turn the outside camera | the same |

If your stick cannot be twisted and you have no pedals, use the keys `Numpad 1` and `Numpad 3` for
turning the nose. In the original, while you hold button 2, left and right turn the nose, and the
hat moves the panel. Here the buttons do nothing.

In air the stick also moves the flaps and rudders (Chapter 12). In space it fires the thrusters, and
the further you push, the harder they fire. But remember: when you let go, the ship keeps turning.
The stick returns to the middle, and the ship does not. `Numpad 5` is as important with a stick as
without one.

There is no axis for moving forward and backward. For docking, keep a finger near `Numpad 6` and
`Numpad 9`.

## Dead zone and saturation

A stick never rests exactly in the middle. In an aircraft you would not notice. In space, the
smallest signal fires a thruster all the time, and the ship turns faster and faster while your fuel
disappears. That is why the middle is switched off:

![The dead zone of the stick, and the range of the throttle.](../images/ch10-dead-zone.svg)

- **Dead zone:** the part around the middle in which the stick does nothing. The normal value is a
  quarter of the way, which is generous. If your stick is good, make it smaller, and fine movements
  become easier. If the ship turns without your touching anything, make it larger.
- **Throttle saturation:** full thrust is reached a little before the end of the lever, and zero a
  little after the start. So you can be sure that *closed* means closed. This cuts off five percent.

There is one trap at the start. If the throttle of the stick stands at half when you begin a flight,
should the engines run at once? Normally not: the program ignores the lever until you move it. If
your engines do not react to the lever, move it once. You can switch this off with *The engines wait
until you move the lever*.

## Practice

Ten minutes that are worth it. Take a scenario in which the ship is in free space, such as
`Delta-glider/Glass cockpit`.

1. Press `Numpad 5` and wait until nothing moves.
2. Tap `Numpad 2` for a moment. Watch the horizon. Stop with `Numpad 8`, by feeling. Then press
   `Numpad 5` to see how good you were.
3. Do the same with `Numpad 1` and `Numpad 4`.
4. Turn the ship around completely, so that you look back along your path, with as few key presses
   as possible.
5. Press `Numpad /`, look for `Thrusters move` in the box with your ship, and move forward for two
   seconds. Now stop. What shows you that you have stopped?

The last question has no answer from the window. Without something nearby, you cannot see whether
you drift. You need an instrument, or a station. That is what Part IV is about.
