# Chapter 4 · The Launchpad and Scenarios

> [!NOTE]
> **Status.** The program opens Orbiter's scenarios from the command line; see the end of this
> chapter. It reads the places of the ships, their fuel and engines, gear and nose cones, what is
> docked to what, the camera, the head-up display and the instruments. You can fly the Delta-glider
> and the ShuttlePB. Other ships are there to look at. Without a scenario the program shows the solar
> system at this moment. The launchpad with its pages is planned for M5, and so is saving from the
> program. The drawings show the plan, and it follows the original.

Every flight begins on the **launchpad**, the window in which you choose what to do before the
simulation starts. In the original it is a window of its own. In orbiter-rs it is planned as the
first screen of the program, with the same pages and the same words.

![A drawing of the planned launchpad with the page Scenarios open; the numbers are explained in the text.](../images/ch04-launchpad.svg)

1. **The pages.** *Scenarios* is the one that you need every time. The others hold settings.
2. **The scenarios**, in folders. Open a folder with a click, and choose a scenario with another.
3. **The description** of the chosen scenario: where you are, what you can do there, sometimes with
   instructions for the flight.
4. **Start paused.** With this mark the simulation waits for you at the beginning, until you press
   `Ctrl`+`P`. It is a good idea when a scenario starts in the middle of something.
5. **Save current** keeps the flight that you have just ended under a name of your own.
   **Clear quicksaves** deletes all quick saves.
6. **Launch** starts the simulation. A double click on the scenario does the same.

## What a scenario is

A scenario is a **moment**: a date, a list of ships with their places and speeds, and the choice of
which one you sit in. It contains no story and no goal. When it starts, physics takes over.

![A scenario file holds the date, your ship, the camera, the instruments, and every ship on the ground or in orbit.](../images/ch04-scenario.svg)

This has a pleasant consequence. A saved flight and a scenario are the same thing. Whatever you
save, you can start again, give to a friend, or open in a text editor and change. Appendix B
explains the file line by line.

The date matters more than you might think. The planets stand where they really were at that moment.
A flight to Mars that works in July 2020 does not work half a year later, because Mars has moved. A
scenario **without** a date uses the clock of your computer: the sky over your ship is then the
one over your house.

## The folders of the original

Orbiter comes with about 150 scenarios. These are the folders in which to look first:

| Folder | What is in it |
|---|---|
| (Current state) | the end of your last flight; written anew each time |
| Tutorials | flights with instructions, some of which fly by themselves while you watch |
| Checklists | *Quickstart* and a mission in three parts: to the station, to a second one, and home |
| Delta-glider | the ship for beginners at many places: on runways, docked, on the Moon |
| Shuttle-A | the freighter |
| Space Shuttle Atlantis | launches, a visit to Hubble, landings |
| Space Stations | visits to the stations |
| Navigation | situations made for one instrument or one autopilot |
| The Solar System | views of planets and moons |
| Playback | recorded flights; they start as a film (Chapter 8) |
| Quicksave | what you saved with `Ctrl`+`S` |

Good places to begin are *Delta-glider: Docked at ISS* for the first minutes (Chapter 3),
*Checklists: Quickstart* for a first take-off and landing, and *Delta-glider: Brighton Beach* for
a start from the Moon, where little weight and no air forgive a lot.

## Saving

There are three ways, and all of them write scenarios.

![A quick save, the state at the end of a flight and a saved copy are all scenarios, and each can be started again.](../images/ch04-saving.svg)

**While you fly:** `Ctrl`+`S` saves this moment into the folder *Quicksave*, under the name of the
scenario with a number: `Docked at ISS 0001`, then `0002`, and so on. The flight goes on. Do it before
every burn that matters.

> [!WARNING]
> In the original the numbers begin again at `0001` in every session, and the files of the last
> session are overwritten. If a quick save is dear to you, copy it under another name before the
> next flight. Orbiter-rs is meant to continue counting instead.

**When you leave** (`Ctrl`+`Q`): the last state goes to *(Current state)*. Choose it and press *Launch*
to continue. There is only one, and the next flight replaces it.

**On the launchpad:** *Save current* asks for a name and a description. This is the way for keeping
something.

What is saved? The date, all ships with position, speed, rotation, fuel, engines and gear; which
ships are docked; the camera; the head-up display and what is on the instruments. What is *not*
saved is time warp. Every flight starts at normal speed.

## The other pages

| Page | What you find there |
|---|---|
| Options | how the simulation behaves and looks, see below |
| Modules | extensions; a check mark loads one (Chapter 8) |
| Video | full screen or window, its size, and whether it waits for the monitor |
| Extra | rarely used settings of the physics, of debugging and of some extensions |
| About | version, license, and the people |

**Options** is the page to visit once before the first flight. Most of its entries can also be
changed during the flight with `F6`. These matter for a pilot:

| Setting | At first | What it does |
|---|---|---|
| Limited fuel | on | off means that the tanks never get empty |
| Auto-refuel on pad | on | fills the tanks of a ship that stands on a landing pad |
| Complex flight model | on | the full behavior in air; off makes ships tamer |
| Damage and failure | off | too much load or heat breaks the ship |
| Nonspherical gravity | off | the Earth is a little flat, so orbits turn slowly |
| Radiation pressure | off | sunlight pushes, very weakly |
| Gravity-gradient torque | off | long ships turn upright by themselves |
| Atmospheric wind | off | the air moves over the ground |
| Focus | click | whether windows react to a click or already to the mouse above them |

For the first weeks leave everything as it is. If running out of fuel annoys you, switch off *Limited
fuel*. It is your spacecraft.

The four settings in the middle make the flight more realistic and harder to predict. Turn them on
when you wonder why a real satellite needs engines to stay where it is. Volume 1, Chapter 15
explains the first one.

## Starting without the launchpad

From a terminal, a scenario can be started directly. This works today, before there is a launchpad at all:

```sh
cargo run --release -- --scenario "Delta-glider/Docked at ISS"
```

The name is that of the file in the folder *Scenarios*, without its ending. You can also give the path
of a file of your own. `--paused` starts with a pause, as in the original. Appendix C lists the other
options.

## Making your own

The easiest way is to fly somewhere and save. If you want a ship in a place that is hard to reach, there
are two others:

- **The scenario editor**, an extension that comes with the original. It opens with `Ctrl`+`F4` during a
  flight and can create, move, fuel, dock and delete ships. For orbiter-rs it is planned with the
  other extensions.
- **A text editor.** Copy a scenario, open the copy, and change a line. After reading Appendix B you
  will be able to put a ship on any pad of any base in two minutes.
