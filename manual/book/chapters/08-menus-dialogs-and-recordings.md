# Chapter 8 · Menus, Dialogs and Recordings

> [!NOTE]
> **Different from the original.** The menu has words where the original has pictures, and two bars
> on the screen are new: a list of planets, moons and ships on the left, and a row of buttons at the
> bottom.

Everything that is not flying is in this chapter: the boxes at the edges of the screen, the menu,
the windows behind it, the recorder that turns a flight into a film, and what you hear.

## The screen

![The screen during a flight: the box about the camera, the menu, the box about the time, and a window. Somebody is recording this flight.](../images/screens/ch08-record.png)

- **Upper left:** what the camera looks at, how, from how far, and with which field of view. It
  answers the question "where am I?" faster than anything else.
- **Upper edge, in the middle:** the menu, which hides until you need it.
- **Upper right:** the time, as Chapter 5 explains it. If you record a flight or watch one, there is
  a line more.
- **Left:** all planets, moons and ships. A click moves the camera there. This list and the next one
  are there when you look from outside.
- **Lower edge:** buttons for the time, and for orbits, names and the lines in the sky.
- **Lower right:** altitude, speed, thrust and fuel of your ship, and which autopilot works.
- **Windows.** Any number of them can be open. Drag them by their title. `Esc` closes the one that
  you opened last.

![The box in the upper left corner, enlarged, and the line that a recording adds to the time.](../images/ch08-info-bars.svg)

## The menu

Move the mouse to the upper edge of the screen, and the menu appears. `F4` keeps it there, and `F4`
again lets it hide. If the mouse rests on an entry, you see its key.

| Entry | Key | What it opens |
|---|---|---|
| Ships | `F3` | the list of ships; choose the one that you want to control |
| Camera | `Ctrl`+`F1` | the camera (Chapter 6) |
| Time | `Ctrl`+`F2` | time warp, and jumps to another date (Chapter 5) |
| Info | `Ctrl`+`I` | data about ships, bases and planets |
| Map | `Ctrl`+`M` | a map of the planet with orbits and bases |
| Record | `Ctrl`+`F5` | the recorder |
| Pictures | `Ctrl`+`PrtSc` | pictures and videos |
| Controls | `Ctrl`+`Space` | doors, lamps and autopilots of your ship |
| Helpers | `Ctrl`+`F9` | names, lines, axes and forces |
| Functions | `Ctrl`+`F4` | more tools, such as the scenario editor (Chapter 4) |
| Settings | `F6` | settings that can change during the flight |
| Keys | `Alt`+`F1` | all keys |
| Pause | `Ctrl`+`P` | nothing: it pauses, or goes on |
| Save | `Ctrl`+`S` | a name for the saved flight; the key saves at once (Chapter 4) |
| Leave | `Ctrl`+`Q` | ends the flight and returns to the Launchpad |

On a Mac, the system takes some of these keys for itself, and there is no `PrtSc`. The menu works in
any case.

## The info window

`Ctrl`+`I` opens a window that knows everything that a pilot could look up. Choose an object at the
top, and read below.

- **For a ship:** mass, propellant, its orbit, its place, altitude and speed, the air around it with
  lift and drag, its docking ports and who is there, and the frequencies of its radio beacons.
- **For a base:** its place, its landing aids with their frequencies, and the ships that stand
  there.
- **For a planet or a moon:** size, mass, gravity, escape velocity, length of the day, atmosphere,
  and how far away it is.

You need it before every approach, because the radio frequencies are listed there. Chapter 20 shows
what to do with them.

## The map

`Ctrl`+`M` shows the whole planet with bases, radio beacons, the line between day and night, and the
path of your ship over the ground. Drag the map to move it, and turn the wheel to zoom. The place
under the mouse stays there. Double-click an object to select it, or choose it from the list
"Target"; its path is then drawn as well. The button "Show" has the rest, for example a grid, or how
far one sees from a ship. The Map MFD in the cockpit shows the same things in little (Chapter 16),
while this window is the one for planning.

## Things that nobody sees in reality

`F9` switches on **planetarium mode**. Lines and names appear in the sky: the grid of the celestial
sphere, the ecliptic on which the planets travel, and the constellations. It is a simple way to find
Mars. `Alt`+`F9` switches the names of places on the ground.

`Ctrl`+`F9` opens a window with all these switches, and with two more. One draws the **axes** of the
ship or the planet at which you look. The other draws **forces**.

![The forces on a climbing Delta-glider, and the window that says how large they are.](../images/screens/ch08-forces.png)

| Force | Color |
|---|---|
| weight | yellow |
| thrust of all engines | blue |
| lift | green |
| drag | red |
| the sum of all | white |

The arrows are there when you look from outside, and the window shows the numbers. Turn it on when a
flight in air behaves strangely. The white arrow is the truth: the speed of the ship changes in its
direction, whatever the nose does. In a circular orbit you see only the weight and the sum, and they
are the same. That picture explains weightlessness better than a page of text. Nothing pushes
against gravity up there, so you fall, and everything in the ship falls with you.

## Settings during the flight

`F6` opens the settings without going back to the Launchpad: limited fuel, damage, the instruments,
the joystick, and more (Chapter 4). They take effect at once. Two of them wait for the next flight,
and the window says which.

## Is it fast enough?

If the picture stutters, or if you only want to know, press `Ctrl`+`F4` and choose *Performance
meter*. At the top it says how many frames per second you see. The curves below show the last
frames: a tall point is a frame that took long. And the table says where the time goes:

- *The simulation* is the calculation of the flight. It is nearly always the smallest number.
- *The main world* is everything else that the program prepares for a frame, together with the
  simulation.
- *The renderer* and *the graphics processor* make the picture.

*Typical* is the frame in the middle, *99 %* is the time that only one frame in a hundred exceeds,
and *worst* is the longest one. You see the worst frame as a jerk even if all the others are fast.
What you can do about it is in Appendix D.

## Watching a flight

The recorder writes down what all ships do, and shows it again.

![The recorder stores the path in samples and everything that happens as events; after the playback you fly on.](../images/ch08-recording.svg)

The original comes with 12 recorded flights, most of them with notes that explain what happens. In
the Launchpad you find them in the folders "Tutorials", "Playback" and "2026 Edition". Good ones to
begin with:

| Scenario | Length | What it shows |
|---|---|---|
| 2026 Edition/3 Minute Tour of Kennedy Space Center | 3 minutes | a flight around the launch pads |
| Playback/Mojave to Edwards | 6 minutes | takeoff, a short flight and a landing |
| Tutorials/DG-ISS Sync Dock | 6½ hours, with time warp | a rendezvous, from the first burn to the docking |
| Tutorials/DG to the moon | 3½ days, with time warp | from Cape Canaveral to Brighton Beach |

During the film the ships follow the recording, and the engine keys have no effect. The camera and
the instruments are yours. So you can watch the same docking from five sides. If you prefer the
recorded views and the recorded time warp, leave the switches in the window "Recorder" as they are.
As long as "As fast as recorded" is on, `R` and `T` do nothing.

When the film ends, or when you stop it with `Ctrl`+`C`, the ship is **handed to you** as it is at
this moment. That makes a recording a good exercise: let it fly the boring part, and take over for
the landing. "Space Shuttle final approach" is made for this. A note tells you when to take the
stick.

| Switch | Meaning |
|---|---|
| Notes on the screen | texts appear at their moments |
| As fast as recorded | the time warp of the flight |
| Views of the film | the camera follows its script |
| In the ships of the film | you change ships when the recorded pilot did |

## Recording a flight

1. Press `Ctrl`+`F5` and type a name, or take the one that is proposed.
2. Press "Record". Below the time you see `REC` in red, and how long the recording is. `Ctrl`+`C`
   does the same without the window.
3. Fly.
4. Press "Stop", or `Ctrl`+`C` again.

Your flight is now in the Launchpad, in the folder "Playback". If the name was taken already, the
new one has a number. Nothing is ever overwritten. A recording is written when you stop it, or when
you leave the flight. If the computer loses its power in between, it is lost.

| Switch | Meaning |
|---|---|
| Write down the time warp | the film can run as fast as the flight did |
| Write down changes to another ship | the film knows in which ship you were |
| Measure pauses in real time | fast time does not make huge files; switch it off if you want every detail |
| Places over the ground | a landing stays on the runway, whatever happens to the rest; the other choice is places among the stars |
| Attitudes against the horizon | the same for the direction of the nose |

## Notes and views

You can add notes and camera views to a film afterward. This is how the tutorials of the original
are made. Watch your film, open the window "Recorder", and press "Change the notes and views". You
see a list of everything that happens, with its time in seconds. "Note" and "This view" add
something at the present moment. Pause the time while you write. To change an entry, click it, and
edit its line:

| Line | What it does |
|---|---|
| `NOTE Gear up.` | shows this text; two spaces in it begin a new line |
| `NOTEOFF` | takes the text away |
| `NOTEPOS 0.1 0.1 0.5 0.6` | its left, upper, right and lower edge, as parts of the window |
| `NOTECOL 1 0.8 0.6` | its color: red, green and blue, from 0 to 1 |
| `NOTESIZE 1` | its size; 1 is usual |
| `CAMERA SET …` | a view; the button "This view" writes it for you |
| `CAMERA PRESET 2` | a view from the list of the scenario (Chapter 6), counted from 0 |
| `FOCUS GL-02` | you sit in this ship |
| `TACC 10` | time warp 10 |
| `JUMPTOTIME 3600` | the world jumps to this second of the recording |
| `ENDSESSION` | ends the flight |

"Save" writes the list. If the film came with the original, you get a copy of it in your own folder,
and the original stays as it was.

## Pictures and videos

The window "Pictures" saves what the camera sees, as PNG files in the folder that it shows. "Without
boxes, buttons and windows" makes them clean.

A recording is not a video. It contains paths and events, some kilobytes for a minute, and the
simulator draws the pictures again each time. To make a video that others can watch without the
simulator, choose the number of pictures per second and press "Begin". While the pictures are made,
the time in the simulator goes on evenly, however slow your computer is. So the scene seems to be
slower than usual, but the video will run at the right speed. It ends with `Esc`, with "Stop", or
with the film.

The result is a folder with many pictures and the file `sound.wav`, in which is what you would have
heard. A free program such as [ffmpeg](https://ffmpeg.org) puts them together. In this folder:

```sh
ffmpeg -framerate 25 -i %05d.png -i sound.wav -pix_fmt yuv420p flight.mp4
```

A minute has 1,500 pictures and needs several gigabytes until the video is made. If the sound is
switched off in the settings, there is no `sound.wav`, and you leave out `-i sound.wav`.

## What you hear

In the cockpit you hear your ship through its hull: the fans, the engines, the valves of the small
thrusters, the gear and the doors, and in the air the wind. You need not watch an instrument to know
that the gear is moving. A voice says what a second pilot would say:

| When | What it says |
|---|---|
| on the way down | the altitude: 5000, 4000 … 1000, 900 … 100 meters, and near the ground nearly every meter |
| below 1500 meters | that you may land |
| near the ground without wheels | a warning, again and again until the gear is out |
| on the runway | 100 knots, liftoff, touchdown, and that the wheels stand still |
| near a port to which you have tuned a receiver | the distance, and "contact". A beep gets faster |
| faster than sound | each Mach number |
| after a switch | which small thrusters and which rudders work now |

Outside you hear what the air carries. Far away it gets quieter, and in space there is silence.
Sound is slow, also here: if you watch a launch from some kilometers away, you see the fire first. A
ship that comes toward you faster than sound arrives without a noise, and then with a bang.

During a pause everything is silent. The page *Settings* of the launchpad has a slider for each
group of sounds, and one for everything (Chapter 4).

Without recordings, the program makes its own simple sounds, and nobody speaks. The voice, music and
better engines are recordings from the original. Chapter 2 says how to get them.

## Scripts

A script is a text file with orders for the simulator, in the language *Lua*. It can fly a ship,
move the camera, write on the screen, or explain something to you. Orbiter comes with some, and a
few scenarios start them by themselves:

| Scenario | What the script does |
|---|---|
| `Tutorials/ADI training` | explains the ball in the Shuttle-A |
| `Delta-glider/Atmospheric autopilot` | shows the autopilot of the Delta-glider (Chapter 26) |
| `Demo/Atlantis Ascent AP` | flies Atlantis into orbit |
| `Challenges/Challenge 1` to `Challenge 4` | set you a task, and watch how you solve it |
| `2026 Edition/Solar system` | a tour with the camera |

You can talk to the program in the same language. Press `Ctrl`+`F4` and choose *Terminal*. Type a
line at the bottom of the window and press `Enter`:

```lua
v = vessel.get_focusinterface()
print(v:get_altitude())
```

![The Quadcopter hovers in front of the Vehicle Assembly Building. In the terminal at the left, somebody has typed the height and the heading.](../images/screens/ch08-terminal.png)

- **Tabs** at the top: each script has one, also those that a scenario has started. Three dots
  behind a name mean that it is working.
- **New** opens an empty terminal. **Run** shows the scripts of the original and of your add-ons. **End**
  stops the script whose tab is open.
- `Shift`+`Enter` begins a new line without sending the old one. The arrow keys up and down bring
  back what you have typed before.
- `help()` shows a few words to begin with.

Appendix B of Volume 4 lists all functions, and says which of the original are missing. If a script
needs one of these, it stops with a sentence that says so.

**Your own scripts** belong into the folder `Script` of an add-on (Chapter 4), with the ending
`.lua`. A scenario starts one with a line (Appendix B), and the command line with `--script`
(Appendix C).

> [!TIP]
> You can try the scripts of other people without fear for your computer. A script reads the files
> of the simulator and nothing else. What it writes goes into a folder of its own, *Script files*
> beside your saved flights. It can start no other program, and one that hangs is stopped.

## Extensions

In the original, plugins add more: MFDs in windows of their own, a remote control for the engines of
other ships, and graphs of flight data. Those are programs for Windows, and cannot run here. The
sound is an extension there, too, and so are the scripts. Here both are a part of the program.

Some add-ons for orbiter-rs bring windows. They are at the end of the list of the additional
functions (`Ctrl`+`F4`), each with a few words that say what it is for. Chapter 4 says how to
install add-ons that are only files. Those with a program are programs of their own: they contain
the whole simulator together with the extension, and you start them in its place.
