# Chapter 4 · The Launchpad and Scenarios

Every flight begins on the **launchpad**, the page on which you choose what to do before the
simulation starts. In the original it is a window of its own. In orbiter-rs it is the first screen
of the program, and you come back to it at the end of every flight.

![The launchpad with a flight that is selected: the list on the left, the description on the right, and the button for the start below.](../images/screens/ch04-launchpad.png)

- **The pages** at the top. *Flights* is the one that you need every time. *Settings* and *Files*
  come later in this chapter.
- **The field for searching.** Type a few letters, such as `iss` or `moon dg`, and the list shows
  only the flights that have all these words in their names. `Enter` starts the first of them.
- **The list**, in folders. A click on a folder opens it and tells what it is about. A click on a
  flight selects it.
- **The description** of the flight: when it begins, in which ship you sit, and what you can do
  there.
- **Launch** starts the simulation. A double click on the flight does the same, and so does `Enter`.

The sign ⚠ behind a name means that a ship in this flight cannot do everything here. The description
says which one.

The first line of the list is *Continue the last flight*, as soon as there was one. The second one
shows the planets without any ship, as they are at this moment.

If something is wrong with a file, the reason appears in red above the button. The launchpad stays
open, and you can choose something else.

## What a scenario is

A scenario is a **moment**: a date, a list of ships with their places and speeds, and the choice of
which one you sit in. It contains no story and no goal. When it starts, physics takes over.

![A scenario file holds the date, your ship, the camera, the instruments, and every ship on the ground or in orbit.](../images/ch04-scenario.svg)

This has a pleasant consequence. A saved flight and a scenario are the same thing. Whatever you
save, you can start again, give to a friend, or open in a text editor and change. Appendix B
explains the file line by line.

The date matters more than you might think. The planets stand where they really were at that moment.
A flight to Mars that works in July 2020 does not work half a year later, because Mars has moved. A
scenario **without** a date uses the clock of your computer: the sky over your ship is then the one
over your house.

## The folders of the original

Orbiter comes with about 150 scenarios. These are the folders in which to look first:

| Folder | What is in it |
|---|---|
| Tutorials | flights with instructions, some of which fly by themselves while you watch |
| Checklists | *Quickstart* and a mission in three parts: to the station, to a second one, and home |
| Delta-glider | the ship for beginners at many places: on runways, docked, on the Moon |
| Shuttle-A | the freighter |
| Space Shuttle Atlantis | launches, a visit to Hubble, landings |
| Space Stations | visits to the stations |
| Navigation | situations made for one instrument or one autopilot |
| The Solar System | views of planets and moons |
| Playback | recorded flights (Chapter 8) |

Good places to begin are *Delta-glider: Docked at ISS* for the first minutes (Chapter 3), *Checklists:
Quickstart* for a first take-off and landing, and *Delta-glider: Brighton Beach* for a start from
the Moon, where little weight and no air forgive a lot.

## Saving

There are three ways, and all of them write scenarios.

![A quick save, the state at the end of a flight and a saved copy are all scenarios, and each can be started again.](../images/ch04-saving.svg)

**While you fly:** `Ctrl`+`S` saves this moment. For a few seconds a line on the screen says under
which name: that of the scenario with a number, such as `Docked at ISS 0001`, then `0002`, and so
on. The flight goes on. Do it before every burn that matters. On the launchpad you find these
flights in *Saved flights*, in the folder *Quicksave*. A button there deletes all of them at once,
and asks you before it does.

**When you leave** (`Ctrl`+`Q`): the last moment is saved, too. *Continue the last flight* brings
you back to it. There is only one, and the next flight replaces it.

**On the launchpad:** select a saved flight, type a name below its description, and press *Keep a
copy*. Nothing will overwrite this one.

What is saved? The date, all ships with position, speed, rotation, fuel, engines and gear; which
ships are docked; the camera; the cockpit in which you sit; the head-up display and what is on the
instruments. What is *not* saved is time warp. Every flight starts at normal speed.

> [!TIP]
> In the original the numbers of quick saves begin again at `0001` in every session, and the files
> of the last session are overwritten. Here the numbers go on.

## The settings

![The page with the settings.](../images/screens/ch04-settings.png)

Visit this page once before the first flight. Whatever you change is stored when you leave it, and
works from the next flight on.

| Setting | At first | What it does |
|---|---|---|
| Realistic ships, easy ones | realistic | easy ships have stronger engines that do not mind the air |
| Ships can break | off | too much load or heat breaks the ship |
| Tanks stay full | off | on means that you never run out of fuel |
| Landing pads fill the tanks | on | a ship that stands on a landing pad gets new fuel |
| Ports catch only what comes slowly and straight | off | docking needs more care |
| Every flight begins with a pause | off | the simulation waits until you press `Ctrl`+`P` |
| Planets pull as they are | off | the Earth is a little flat, so orbits turn slowly |
| Gravity turns long ships | off | long ships turn upright by themselves |
| Ships collide | on | off lets them fly through each other |
| Cargo pulls where it hangs | off | a container on one side pulls the ship to this side |
| Sunlight pushes every ship | off | a push of some millionths of a newton for each square meter; solar sails always feel it |
| Long steps | along an ellipse | how ships move at high time warp |
| Orbits, names, lines in the sky | names and orbits | what you see around you; during the flight there are buttons for it |
| Names of places on the ground | off | names of towns, bases and craters |
| Shadows of ships and buildings | on | off is faster on a slow computer |
| Smooth edges | on | off: edges and thin lines have steps |
| Sound | on | off makes the program silent |
| Everything, ships, cabin … | 100 %, music 70 % | how loud each group of sounds is (Chapter 8) |
| Space is silent | on | off lets you hear engines also from outside, where there is no air |
| Sound needs time for its way | on | off: you hear at once what happens far away |
| With the distance it fades | as in nature | "faster" is the rule of the original: engines end after 600 meters |
| Joystick | | see Chapter 10 |
| It fills the screen | off | the window has no frame and covers everything |
| Pictures wait for the screen | on | off gives more pictures per second and more heat |

For the first weeks leave everything as it is. If running out of fuel annoys you, let the tanks stay
full. It is your spacecraft.

The settings under *Physics* make the flight more realistic and harder to predict. Turn them on when
you wonder why a real satellite needs engines to stay where it is. Volume 1, Chapter 15, explains
the first one.

*Default values* brings everything back to how it was. If you have used the original, *Take over
from Orbiter.cfg* reads your old settings. This button is there only if there is such a file in the
folder of the original.

## The files

The page *Files* says where the program has found the planets, ships and scenarios of the original.
If it has found none, it opens by itself and lists the folders in which it has looked. Drop the
right folder onto the window, or type where it is. The program remembers it.

The same page shows where your own files are: the settings and the saved flights. This is also the
place for flights that a friend has sent you: put the file into the folder *Scenarios* there. A
recorded flight (Chapter 8) also needs its folder in *Flights*.

### Add-ons

An add-on is a folder with files that somebody has made: scenarios, bases, textures, or ships
without a program of their own. Put the whole folder into the folder *Add-ons* and press *Look
again*. The page lists all add-ons, each with a switch. The names of the folders are the names on
this list.

```text
Add-ons
└── Brighton Harbor
    ├── Config
    ├── Meshes
    ├── Scenarios
    └── Textures
```

Inside, an add-on looks like the folder of the original. If the same file is in both, that of the
add-on counts. Nothing is ever copied into the folder of the original, and so you can get rid of an
add-on by removing its switch or its folder. Many add-ons for the original are packed in this way.
Those with a program, a file that ends with `.dll`, cannot work here (Appendix F).

One add-on comes from our own script: planets and moons at the places that NASA has for them
(Chapter 2). It is in the folder `data/Add-ons/SPICE`. Put it here as well if you want a switch for
it.

Do you want to make a ship? Appendix C describes the file that you need.

## Starting without the launchpad

From a terminal, a scenario can be started directly:

```sh
cargo run --release -- --scenario "Delta-glider/Docked at ISS"
```

The name is that of the file in the folder *Scenarios*, without its ending. You can also give the
path of a file of your own. `--paused` starts with a pause, as in the original. Appendix C lists the
other options.

## Making your own

The easiest way is to fly somewhere and save. If you want a ship in a place that is hard to reach,
there are two others:

- **The scenario editor.** It works during a flight, and the next section is about it.
- **A text editor.** Copy a scenario, open the copy, and change a line. After reading Appendix B you
  will be able to put a ship on any pad of any base in two minutes.

### The scenario editor

Press `Ctrl`+`F4` for the additional functions, and choose *Scenario editor*. First press *Pause*:
while you type, a ship in orbit moves by eight kilometers every second.

![The scenario editor with the page for the orbit.](../images/screens/ch04-editor.png)

Choose the ship at the top. Then every page changes something about it:

| Page | What it does |
|---|---|
| *Orbit* | The orbit as numbers. For a round orbit type the same height as the lowest and the highest point. The *true anomaly* says where on the orbit the ship is, counted from the lowest point. |
| *Motion* | The same as position and speed. With *ground*, the page has longitude, latitude, height, and the speeds to the east, to the north and up. |
| *Ground* | Puts the ship down: on a pad of a base, or at any longitude and latitude. |
| *Attitude* | Where the nose points, over the horizon below the ship, and how fast the ship turns. |
| *Tanks* | How full they are. |
| *Docking* | Docks the ship to another one, however far away it is. The other ship does not move. |
| *New ship* | Makes a ship. It begins on a round orbit, and you can put it where you want. |

*Attitude* and *Tanks* act while you change them. On the other pages nothing happens before you
press the button: *Put it there*, *Set it down*, *Dock*, *Make it*. *Or like* on the page *Orbit*
copies the orbit of another ship, and then you only change the true anomaly by a small number to be
near it.

*Delete the ship* asks once more before it does it. The last ship with a pilot cannot be deleted.
There is no way to take a change back. So save before you begin. When everything is as you want it, *Save…*
stores it under a new name, and the launchpad has it under *Saved flights*.
