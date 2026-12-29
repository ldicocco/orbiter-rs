# Chapter 8 · Menus, Dialogs and Recordings

> [!NOTE]
> **Status.** The boxes in the upper corners work, and there is a bar at the bottom with the time
> warp, a pause, jumps to other dates, and switches for orbits, names and the lines in the sky
> (`F9`). A list on the left shows all planets, moons and ships. The bar and the list are not in the
> original. The menu, its dialogs and the recorder are planned for milestone M5. The drawings show
> the plan, and it follows the current version of the original.

Everything that is not flying is in this chapter: the bars at the edges of the screen, the menu, the
windows behind it, and the recorder that turns a flight into a film.

## The screen

![A drawing of the planned screen: the numbers are explained in the text.](../images/ch08-screen.svg)

1. **What the camera looks at**, how, from how far, and with which field of view.
2. **The menu**, which hides until you need it.
3. **The time**, as Chapter 5 explains it.
4. **A dialog.** Any number of them can be open. Drag them by their title, and close them with the
   button in it.
5. **Notes** that belong to a tutorial or a recorded flight.

The small box on the left deserves a second look, because it answers the question "where am I?" faster than
anything else.

![The box in the upper left corner, enlarged, and the signs that can appear next to the time.](../images/ch08-info-bars.svg)

## The menu

Move the mouse to the upper edge of the screen, and the menu slides in. `F4` keeps it there, and `F4`
again lets it hide.

![The twelve entries of the menu with their keys.](../images/ch08-menu.svg)

| Entry | Key | What it opens |
|---|---|---|
| Ship | `F3` | the list of ships; choose the one that you want to control |
| Camera | `Ctrl`+`F1` | the camera dialog (Chapter 6) |
| Speed | `Ctrl`+`F2` | time warp (Chapter 5) |
| Pause | `Ctrl`+`P` | nothing: it pauses, or goes on |
| Function | `Ctrl`+`F4` | the list of what extensions offer |
| Info | `Ctrl`+`I` | data about ships, bases and planets |
| Options | `F6` | settings that can change during the flight |
| Map | `Ctrl`+`M` | a map of the planet with orbits and bases |
| Record | `Ctrl`+`F5` | the recorder |
| Help | `Alt`+`F1` | help, and the instructions of the scenario |
| Save | `Ctrl`+`S` | nothing: it saves (Chapter 4) |
| Exit | `Ctrl`+`Q` | ends the flight and returns to the launchpad |

The entries can be dragged into another order, and those that you never use can be dragged out. How opaque the
bars are is an option.

## The info window

`Ctrl`+`I` opens a window that knows everything that a pilot could look up. Choose an object on the
left, and read on the right.

- **For a ship:** mass, fuel, the thrust of its engines, its orbit, altitude and speed, forces in air, docking
  ports and what is docked to them, and the frequencies of its radio beacons.
- **For a base:** its place, the landing pads with who stands on them, the runways with their directions,
  lengths and the frequencies of their landing systems.
- **For a planet:** size, mass, length of the day, atmosphere, orbit.

You need it before every approach, because the radio frequencies are listed there. Chapter 20 shows what
to do with them.

## The map

`Ctrl`+`M` shows the whole planet with bases, radio beacons, the line between day and night, and the path of
your ship over the ground. Drag the map to move it, and turn the wheel to zoom. Click an object to select it; its
path is then drawn as well. The Map MFD in the cockpit shows the same things in little (Chapter 16),
while this window is the one for planning.

## Things that nobody sees in reality

`F9` switches on **planetarium mode**. Lines and names appear in the sky: the grid of the celestial
sphere, the ecliptic on which the planets travel, the constellations, and labels for planets, ships and bases. It is a
simple way to find Mars. `Alt`+`F9` switches the labels of places on the surface.

`Ctrl`+`F9` chooses what is shown, and it has two more pages. One draws the **axes** of ships and
planets. The other draws **forces**.

![A drawing of the forces on a climbing Delta-glider, in the colors that the simulator uses.](../images/ch08-forces.svg)

| Letter | Force | Color |
|---|---|---|
| `G` | weight: gravity | yellow |
| `T` | thrust of all engines | blue |
| `L` | lift | green |
| `D` | drag | red |
| `SF` | side force of the air | blue-green |
| `F` | the sum of all | white |

Turn it on when a flight in air behaves strangely, and look from outside. The white arrow is the truth: the
speed of the ship changes in its direction, whatever the nose does. In a circular orbit you see only two arrows,
`G` and `F`, and they are the same. That picture explains weightlessness better than a page of
text. Nothing pushes against gravity up there, so you fall, and everything in the ship falls with you.

## Options during the flight

`F6` opens the options without going back to the launchpad: limited fuel, the flight model, damage, visual
effects, the size of the instruments, the joystick. They take effect at once.

## Recording a flight

The recorder writes down what all ships do, and plays it back.

![The recorder stores the path in samples and everything that happens as events; after the playback you fly on.](../images/ch08-recording.svg)

**To record:**

1. Press `Ctrl`+`F5` and type a name, or accept the one that is proposed.
2. Press *REC*. Next to the time a red point blinks. `Ctrl`+`C` does the same without the dialog.
3. Fly.
4. Press *STOP*, or `Ctrl`+`C` again.

**To play it back:** on the launchpad, choose the flight in the folder *Playback* and launch it. A yellow
triangle appears next to the time.

During the playback the ships follow the recording, and the engine keys have no effect. The camera, the
instruments and the time warp are yours, unless you ask for the recorded ones. So you can film the same
docking from five sides. When the recording ends, or when you stop it with `Ctrl`+`C`, the ship is **handed to you**
as it is at this moment. That makes a recording a good exercise: let it fly the boring part, and take over for
the landing.

The dialog has some choices worth knowing:

| Setting | Meaning |
|---|---|
| Record Time Acceleration | the time warp of the flight is stored too |
| Record Focus Events | the change to another ship is stored too |
| Sampling in System Time Steps | samples follow your clock, so that fast time does not make huge files |
| Show Inflight Notes | texts appear at their moments |
| Play at Recording Speed | time runs as fast as it did in the flight |
| Use Recorded Camera Settings | the camera follows its script |
| Use Recorded Focus Events | you change ships when the recorded pilot did |

Notes, camera moves and changes of warp can be added to a recording afterward with an editor. The
tutorials of the original are made like that.

> [!NOTE]
> A recording is not a video file. It contains paths and events, a few kilobytes for a minute, and the
> simulator draws the pictures again each time. For a real video use the screen recorder of your
> computer.

## Pictures

`Ctrl`+`PrtSc` opens a dialog for saving the picture on the screen, once or as a series, as a file or to the
clipboard. A Mac has no such key. The dialog will be reachable from the menu, and the system's own
`Cmd`+`Shift`+`3` works in any case.

## Extensions

The entry *Function* lists what the loaded extensions offer. With the original come, among others, the scenario
editor (Chapter 4), MFDs in windows of their own (Chapter 14), a remote control for the engines of other
ships, graphs of flight data, a console for scripts in the language Lua, and the sound.

In orbiter-rs extensions are planned for version 1.0, rebuilt one by one, because those of the original are
programs for Windows. Sound is planned as a part of the program. Volume 4 describes both.
