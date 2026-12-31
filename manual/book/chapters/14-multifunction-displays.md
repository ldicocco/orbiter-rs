# Chapter 14 · Multifunction Displays

> [!NOTE]
> **About the pictures.** The simulator's own code has drawn the displays in this chapter, only in
> other colors and letters.

A **multifunction display**, MFD for short, is a square screen with buttons around it. One screen
can show your orbit now, the runway in a minute and the docking port an hour later. You decide what
it shows by choosing a *mode*. All ships have the same modes, and all MFDs work the same way, so
what you learn here is good for the whole fleet.

The simple cockpit that every ship has shows two MFDs, one on the left and one on the right. You see
them only from the cockpit, not from outside. Panels and virtual cockpits may have more (Chapter 7).

## The parts

![An MFD with its buttons: six function buttons on each side, and three fixed buttons at the bottom.](../images/ch14-parts.svg)

| | Part | What it does |
|---|---|---|
| 1 | the screen | begins with the name of the mode |
| 2, 3 | twelve function buttons | belong to the mode. Their labels change with it; a button without a label does nothing |
| 4 | `PWR` | switches the display off and on |
| 5 | `SEL` | opens the page on which you choose a mode |
| 6 | `MNU` | opens a page that explains the function buttons |

Click a button with the left mouse button. Some buttons, such as those that move a line or tune a
radio, repeat while you hold them down. Some of these, such as the two that change a planned burn,
become ten times as fast after a second.

## With the keyboard

Every button has a key, and all of them work together with `Shift`. **Which of the two Shift keys
you hold decides which display listens**: the left one speaks to the left MFD, the right one to the
right MFD.

![The keys of the MFDs on an American keyboard: the left Shift key is for the left display, the right Shift key for the right one.](../images/ch14-keyboard.svg)

| Key | Button | What it does |
|---|---|---|
| `Shift`+`Esc` | `PWR` | off and on |
| `Shift`+`F1` | `SEL` | the page with all modes; pressed again, back to the mode |
| `Shift`+the key under `Esc` | `MNU` | the menu of the functions; pressed again, back to the mode |
| `Shift`+a letter or sign | a function button | whatever the mode uses it for |

The key under `Esc` is the backquote on an American keyboard. In this book, a key in the table of a
mode is always meant together with `Shift`.

If a panel has three or more MFDs, only two of them listen to the keyboard. Use the mouse for the
others.

## Choosing a mode

![The mode page of the left MFD: the names of the modes beside the buttons, with their keys below them.](../images/ch14-selection.svg)

1. Press `SEL`, or `Shift`+`F1`. The page lists the modes, each beside a button.
2. Press the button beside a mode, or `Shift` and the letter that stands in gray below its name.
   `LShift` on the page means the left Shift key, `RShift` the right one.

The letters choose a mode *only while this page is open*. When it is closed, the same letters are
the functions of the current mode: `Shift`+`T` in the Orbit MFD asks for a target.

If you do not want to change the mode, press `SEL` again.

These are the modes:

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

![The menu of the Orbit MFD: beside each button stands what it does, and below it the key.](../images/ch14-menu.svg)

Press `MNU` whenever you have forgotten what a button means. The page shows a line or two for each
button, and its key below them. It closes when you press a function or `MNU` again.

![The ways between the pages of an MFD: SEL and MNU open their pages, and the choice of a mode or a function leads back.](../images/ch14-pages.svg)

## Choosing a target or a planet

Many modes have a button `TGT` for the target and `REF` for the *reference*, the body in the center
of the orbit. Both open a page with names. The nearest ship or body is the first one.

1. Press `TGT`, or its key `Shift`+`T`.
2. Press the button beside a name, or `Shift` and the digit below it. After the 9 come `0`, `-` and
   `=`, the next keys on an American keyboard.
3. If there are more than twelve names, the last button turns to the next page.

As a target you can choose only what goes around the same reference as you: ships, stations and
moons around a planet, planets around the Sun. The Docking MFD lists all ships.

At the beginning, the reference follows the body whose gravity is the strongest at your place. When
you choose one with `REF`, it stays. The button `AR`, *auto reference*, makes it follow again.

> [!NOTE]
> **Different from the original.** In Orbiter these lists are menus, and one of their lines lets you
> type a name. Here you can only choose. If there is nothing to choose, no page opens.

Two buttons ask for a number instead, `ELS` of the Align Planes MFD and `LEN` of the Sync Orbit MFD
(Chapter 18). A small window opens in the middle. Type the answer and press `Enter`. If the display
does not understand it, the window stays. `Esc`, or any other button of the display, takes it away.

## Numbers and colors

An MFD has little space, so all of them write numbers in the same short form: four digits and a
letter.

| On the screen | Means | As a distance | As a time |
|---|---|---|---|
| 306.8 | 306.8 | 306.8 m | 5 min 7 s |
| 5.273k | 5,273 | 5.273 km | 1 h 27 min 53 s |
| 6.745M | 6,745,000 | 6,745 km | 78 days |
| 384.4G | 384,400,000,000 | 384.4 million km | 12,180 years |

The unit is never written: distances are in **meters**, speeds in **meters per second**, times in **seconds**,
angles in degrees. To turn thousands of seconds into hours, multiply by 0.28: one hour is 3.6k. From
1,000 G on, the letters AU for the distance from the Earth to the Sun take over.

The colors have the same meaning in most modes. Titles are white. **Green** is for your ship, **yellow**
for the target. White and gray are for scales and helping lines. **Red** warns: the number is right,
but the situation is not.

> [!TIP]
> In the original, the colors stand in a configuration file (Appendix C). Orbiter-rs does not read
> this file.

## How often they change

The displays are not drawn with every picture of the simulation, but every half second, and the
Surface MFD every quarter. This is simulated time. In time warp they are drawn more often, though
never more than ten times in a real second, because nobody can read faster. So under a high time
warp the numbers jump. While the simulation is paused, they stand still, but the buttons work.

## What stays and what goes

Each mode remembers its settings: its target, its reference, its display options. You can switch
from Orbit to Docking and back, and the target is still there. If you move to another ship, the
displays come with you. A scenario can say which mode each display shows, and with which target
(Appendix B), and a saved flight does.

But the modes do not share a target. If you choose the ISS in the Orbit MFD, the Align Planes MFD
does not know. Choose it again there. And the two displays do not share anything either: the Orbit
MFD on the left does not know the target of the one on the right.

## More modes

The original comes with two more modes as add-ons: *TransX*, a planner for flights between planets
that goes far beyond the Transfer MFD, and an *Attitude* mode written as a script. Many others were
made by its users. None of them runs here, but people who write a plugin for orbiter-rs can add
modes of their own (Volume 4, Chapter 10).

Two ships bring a mode that no other ship has. On the solar sail it is *Solar sail*, with the letter
`W`, which shows from where the light comes and how much it pushes. On Atlantis it is *Ascent*, with
the letter `B`, the page of the autopilot for the launch. Chapter 26 has both.

## Using it: two displays for each phase

You have two screens and ten modes. These pairs are a good beginning:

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

Try it before you need it. Start the scenario `Delta-glider/DG Mk4 in orbit`, and press `Ctrl`+`P`
for a pause. Hold the left Shift key and press `F1`, then `C`: the left display shows the radio
receivers. Press `F1` and `O` with it, and you have the orbit back. The right display shows the
Surface MFD. Hold the right Shift key and press `F1`, then `A`: it shows the Align Planes MFD, which
has no target yet. Press `T`, still with Shift, and choose one.

## Common mistakes

- **The wrong Shift key.** If the other display reacts, you have found it.
- **A letter without the mode page.** `Shift`+`C` in the Orbit MFD does nothing, because no function
  there has this key. Press `Shift`+`F1` first.
- **Forgetting Shift.** `H` alone switches the mode of the HUD, and `A` starts an autopilot that
  holds the altitude (Chapter 11).
- **Reading 5.273k as five seconds.** The letter k at the end is a factor of a thousand.
- **Changing the target in one mode only.** Each mode has its own.
- **Looking for a lost display.** If a screen is dark, it is switched off, and no button but `PWR`
  works. A scenario that asks for a mode of an add-on that you do not have leaves the display dark,
  too.
