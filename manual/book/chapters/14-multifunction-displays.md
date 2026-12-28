# Chapter 14 · Multifunction Displays

> [!NOTE]
> **Status.** Planned for milestone M3; the modes for flight in air and for radio navigation
> on the ground follow with milestone M4. Today none of it works. The pictures are drawings of
> the displays as they will look, not screenshots.

A **multifunction display**, MFD for short, is a square screen with buttons around it. One
screen can show your orbit now, the runway in a minute and the docking port an hour later.
You decide what it shows by choosing a *mode*. All ships have the same modes, and all MFDs
work the same way, so what you learn here is good for the whole fleet.

The simple cockpit that every ship has shows two MFDs, one on the left and one on the right.
Panels and virtual cockpits may have more (Chapter 7).

## The parts

![An MFD with its buttons, as it will look: six function buttons on each side, and three fixed buttons at the bottom.](../images/ch14-parts.svg)

| | Part | What it does |
|---|---|---|
| 1 | the screen | begins with the name of the mode in grey |
| 2, 3 | twelve function buttons | belong to the mode. Their labels change with it; a button without a label does nothing |
| 4 | `PWR` | switches the display off and on |
| 5 | `SEL` | opens the page on which you choose a mode |
| 6 | `MNU` | opens a page that explains the function buttons |

Click a button with the left mouse button. Some buttons, such as those that move a line or
tune a radio, repeat while you hold them down.

## With the keyboard

Every button has a key, and all of them work together with `Shift`. **Which of the two Shift
keys you hold decides which display listens**: the left one speaks to the left MFD, the right
one to the right MFD.

![The keys of the MFDs on an American keyboard: the left Shift key is for the left display, the right Shift key for the right one.](../images/ch14-keyboard.svg)

| Key | Button | What it does |
|---|---|---|
| `Shift`+`Esc` | `PWR` | off and on |
| `Shift`+`F1` | `SEL` | the mode page; pressed again, the next page of modes |
| `Shift`+`F2` | | the next page of function buttons, if the mode has more than twelve |
| `Shift`+the key under `Esc` | `MNU` | the menu of the functions |
| `Shift`+a letter or sign | a function button | whatever the mode uses it for |

The key under `Esc` is the backquote on an American keyboard. In this book, a key in the
table of a mode is always meant together with `Shift`.

If a panel has three or more MFDs, only two of them listen to the keyboard. Use the mouse for
the others.

## Choosing a mode

![The mode page of the left MFD as it will look: the names of the ten modes beside the buttons, with their keys below them.](../images/ch14-selection.svg)

1. Press `SEL`, or `Shift`+`F1`. The page lists the modes, and the buttons beside them show
   the first three letters of each name.
2. Press the button beside a mode, or `Shift` and the letter that stands in grey below its
   name. `LShift` on the page means the left Shift key, `RShift` the right one.

The letters choose a mode *only while this page is open*. When it is closed, the same letters
are the functions of the current mode: `Shift`+`T` in the Orbit MFD asks for a target.

If add-ons bring more than twelve modes, press `SEL` again for the next page. After the last
page you are back where you were.

These are the built-in modes:

| Mode | Key | What it is for | Explained in |
|---|---|---|---|
| Orbit | `O` | the shape, size and position of your orbit and of a target's | Chapter 15 |
| Surface | `S` | flight near the ground: attitude, speeds, altitude, air | Chapter 16 |
| Map | `M` | the ground track on a map of the planet | Chapter 16 |
| HSI | `H` | flying toward a beacon or down to a runway | Chapter 16 |
| VOR/VTOL | `L` | hovering down to a landing pad | Chapter 17 |
| Docking | `D` | the last kilometers to a docking port | Chapter 17 |
| Align Planes | `A` | turning your orbit into the plane of a target's | Chapter 18 |
| Sync Orbit | `Y` | arriving at a point at the same time as the target | Chapter 18 |
| Transfer | `X` | the way to a moon or to another planet | Chapter 19 |
| COM/NAV | `C` | tuning the radio receivers | Chapter 20 |

## The menu

![The menu of the Orbit MFD as it will look: beside each button stands what it does, and below it the key.](../images/ch14-menu.svg)

Press `MNU` whenever you have forgotten what a button means. The page shows a line or two for
each button, and its key in grey. It closes when you press a function or `MNU` again.

![The ways between the pages of an MFD: SEL and MNU open their pages, and the choice of a mode or a function leads back.](../images/ch14-pages.svg)

The Transfer MFD has fourteen functions, two more than there are buttons. `Shift`+`F2` turns to
the second page of buttons; the keys of all fourteen work at any time.

## Choosing a target or a planet

Many modes have a button `TGT` for the target and `REF` for the *reference*, the body in the
center of the orbit. A target is a list with three entries:

- **By name …** opens a line in which you type the name. Capital and small letters are the
  same.
- **Spacecraft** lists the ships and stations that go around the same reference as you. Those
  elsewhere are under *More spacecraft*. A ship that stands on the ground is not listed.
- **Celestial bodies** lists the moons and planets that qualify.

The reference is chosen from a list of planets, whose moons are in a second list. Most modes
have a button `AR`, *auto reference*, which takes the body whose gravity is the strongest at
your place.

## Numbers and colors

An MFD has little space, so all of them write numbers in the same short form: four digits
and a letter.

| On the screen | Means | As a distance | As a time |
|---|---|---|---|
| 306.8 | 306.8 | 306.8 m | 5 min 7 s |
| 5.273k | 5,273 | 5.273 km | 1 h 27 min 53 s |
| 6.745M | 6,745,000 | 6,745 km | 78 days |
| 384.4G | 384,400,000,000 | 384.4 million km | 12,180 years |

The unit is never written: distances are in **meters**, speeds in **meters per second**, times
in **seconds**, angles in degrees. To turn thousands of seconds into hours, multiply by 0.28:
one hour is 3.6k. From 1,000 G on, the letters AU for the distance from the Earth to the Sun
take over.

The colors have the same meaning in most modes. Titles are light grey. **Green** is for your ship,
**yellow** for the target. White and grey are for scales and helping lines. **Red** warns: the
number is right, but the situation is not.

> [!TIP]
> The colors are not fixed. The original keeps them in a configuration file, and so will
> Orbiter-rs (Appendix C). This is useful if you find red and green hard to tell apart.

## How often they change

The displays are not drawn with every picture of the simulation, but every half second. You
can change this interval in the Launchpad; a longer one helps a slow computer. The Surface
MFD and the HSI are drawn at least four times per second, because an artificial horizon that
jumps is of no use. The interval is real time: under time warp the numbers make larger steps.

## What stays and what goes

Each mode remembers its settings: its target, its reference, its display options. You can
switch from Orbit to Docking and back, and the target is still there. A saved scenario keeps
the mode of each display with its settings, and the MFDs come up just as you left them.

But the modes do not share a target. If you choose the ISS in the Orbit MFD, the Align Planes
MFD does not know. Choose it again there.

## More modes

The original comes with two more modes as add-ons: *TransX*, a planner for flights between
planets that goes far beyond the Transfer MFD, and an *Attitude* mode written as a script. Many
others were made by its users. Orbiter-rs will have a way to add modes too. An added mode appears
on the mode page behind the built-in ones. If the key that it asks for is taken, it gets a
digit instead.

## Using it: two displays for each phase

You have two screens and ten modes. These pairs have proved themselves:

| Phase | Left | Right |
|---|---|---|
| on the runway and in the climb | Surface | Orbit |
| reaching orbit | Orbit | Map |
| turning the plane of the orbit | Align Planes | Orbit |
| catching up with a station | Sync Orbit | Orbit |
| docking | Docking | COM/NAV, then Orbit |
| leaving for the Moon | Transfer | Orbit |
| gliding to a runway | HSI | Surface |
| landing on a pad | VOR/VTOL | Surface |

Try it on the ground, before anything moves. Hold the left Shift key and press `F1`, then `S`:
the left display shows the Surface MFD. Hold the right Shift key and press `F1`, then `O`: the
right one shows the orbit. While your ship stands on a runway, this orbit is a thin ellipse
that nearly goes through the center of the planet. It is the path that you would follow if
the ground suddenly disappeared.

## Common mistakes

- **The wrong Shift key.** If the other display reacts, you have found it.
- **A letter without the mode page.** `Shift`+`S` in the Orbit MFD does nothing, because no
  function there has this key. Press `Shift`+`F1` first.
- **Forgetting Shift.** `H` alone switches the mode of the HUD, and `A` starts an autopilot
  that holds the altitude (Chapter 11).
- **Reading 5.273k as five seconds.** The small letter at the end is a factor of a thousand.
- **Changing the target in one mode only.** Each mode has its own.
- **Looking for a lost display.** If a screen is dark, it may only be switched off: `PWR`.
