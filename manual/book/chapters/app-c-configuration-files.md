# Appendix C · Configuration Files

> [!NOTE]
> **The files of ships, planets and bases** are the same as in Orbiter. The file with the settings
> has a new format, and not every setting of the original has a place in it.

You can fly for years without opening one of these files, because the launchpad changes the settings
for you (Chapter 4). This appendix is for people who like to look behind the panel: who want to
change something that has no switch, or to find out what a strange line means. Volume 4, Appendix C
explains every setting of Orbiter from the programmer's side, and Volume 1, Appendix F describes the
files of planets.

![Four places are yours to change, and four belong to the program.](../images/appc-files.svg)

## The rules

- Make a copy before you change a file.
- One setting per line: `Name = value`.
- A semicolon begins a comment.
- A switch is `TRUE` or `FALSE`.
- Upper and lower case do not matter.
- Close the program first. It writes its settings when it ends, and your changes would be gone.

If the program does not start after a change, rename the file. Without a file, it uses its normal
settings.

## Where the files are

Orbiter keeps everything in one folder, its own. Modern systems do not like programs that write into
their own folder. So orbiter-rs separates what belongs to the program from what belongs to you:

| | Settings and keys | Saved flights |
|---|---|---|
| macOS | `~/Library/Application Support/orbiter-rs/` | the same folder |
| Linux | `~/.config/orbiter-rs/` | `~/.local/share/orbiter-rs/` |
| Windows | `%APPDATA%\orbiter-rs\config\` | `%APPDATA%\orbiter-rs\data\` |

The page *Files* on the launchpad shows the two folders of your computer. If you want everything in
one folder of your choice, for example on a stick, set the variable `ORBITER_HOME` to it before you
start the program.

## The settings of orbiter-rs: `settings.toml`

The launchpad writes this file, with a line only for what you have changed. It looks like this:

```toml
[rules]
damage = true

[view]
names = false
```

If the file does not exist, everything has its normal value. A name that the program does not know
is ignored, and it says so in the terminal. If there is a mistake in the file, the launchpad shows
it in red.

| Section | Setting | Normal value | Meaning |
|---|---|---|---|
| `rules` | `flight-model` | `"complex"` | `"easy"`: stronger engines that do not mind the air |
| | `damage` | `false` | ships can break |
| | `unlimited-fuel` | `false` | the tanks stay full |
| | `refuel-on-pad` | `true` | a landing pad fills them |
| | `strict-docking` | `false` | ports catch only what comes slowly and straight |
| | `start-paused` | `false` | every flight begins with a pause |
| `physics` | `uneven-gravity` | `false` | planets are a little flat and lumpy |
| | `tides` | `false` | gravity turns long ships |
| | `collisions` | `true` | ships collide with each other and with buildings |
| | `cargo-in-place` | `false` | cargo pulls where it hangs |
| | `radiation` | `false` | sunlight pushes every ship, and not only solar sails |
| | `long-steps` | `"ellipse"` | how ships move at high time warp; also `"encke"` and `"integrate"` (Volume 1, Chapter 18) |
| `view` | `orbits`, `names` | `true` | lines and names around you |
| | `planetarium` | `false` | lines and names in the sky |
| | `places` | `false` | names of cities, craters and bases |
| | `forces`, `axes` | `false` | arrows for forces and axes |
| | `head-up-color` | 0 | color of the head-up display: 0 to 3 |
| `controller` | `enabled` | `true` | listen to joysticks |
| | `dead-zone` | 0.25 | the part of the way that does nothing |
| | `throttle-waits` | `true` | the lever counts only after it has been moved |
| `controller.axes` | the name of an axis | | what it does: `"roll"`, `"pitch"`, `"yaw"`, `"throttle"` or `"nothing"`, with `-` in front of it if it works the other way round |
| `recorder` | `over-ground` | `true` | places are written over the ground, not among the stars |
| | `against-horizon` | `true` | the same for the attitude |
| | `real-time` | `true` | pauses between two lines are in real time |
| | `warp`, `focus` | `true` | also the time warp and changes to another ship are written |
| | `replay-warp`, `replay-focus`, `replay-camera` | `true` | a film decides about the time warp, your ship and the camera |
| | `notes` | `true` | the notes of a film are on the screen |
| `picture` | `shadows` | `true` | ships and buildings throw shadows |
| | `smooth-edges` | `true` | edges have no steps |
| `sound` | `enabled` | `true` | the program makes sounds |
| | `volume` | 1.0 | the volume of everything, from 0 to 1 |
| | `ships`, `cabin`, `voice`, `radio` | 1.0 | those of single groups |
| | `music` | 0.7 | that of the music |
| | `silent-space` | `true` | a camera in space hears nothing |
| | `takes-time` | `true` | sound needs time for its way |
| | `fading` | `"nature"` | `"square"`: sounds get quieter faster, as in the original |
| `window` | `full-screen` | `false` | the window fills the screen |
| | `width`, `height` | 1280, 720 | its size at the start |
| | `vsync` | `true` | pictures wait for the screen |
| `folders` | `data` | | the folder with the original's files |
| | `without` | `[]` | add-ons that stay switched off, such as `["Brighton Harbor"]` |

`cargo run --release -- --print-config` prints all of them as they are now.

If you have used Orbiter, the button *Take over from Orbiter.cfg* on the launchpad reads your old
file once. It takes what has a place in the table above, and leaves the rest.

## The settings of the original: `Orbiter.cfg`

The tables name each setting as Orbiter does, because these are the names that you find in forums
and old guides. Orbiter writes only the settings that differ from the normal value. If you want to
see all of them, add the line `EchoAllParams = TRUE`, start a flight and leave it.

### How the flight behaves

| Setting | Normal value | Meaning |
|---|---|---|
| `StartPaused` | `FALSE` | every flight begins in a pause |
| `FlightModel` | 1 | 1 is the full behavior in air and engines that lose thrust in air; 0 is easier, with stronger engines |
| `DamageModel` | 0 | 1: ships can break |
| `UnlimitedFuel` | `FALSE` | the tanks never get empty |
| `RefuelOnPad` | `TRUE` | tanks are filled on a landing pad |
| `BaseCollision` | `TRUE` | ships collide with buildings |
| `VesselCollision` | `TRUE` | ships collide with each other |

### Physics

| Setting | Normal value | Meaning |
|---|---|---|
| `NonsphericalGravitySources` | `FALSE` | planets are a little flat and lumpy. The orbit of the ISS turns by five degrees per day, and a low orbit around the Moon can come down by itself |
| `DistributedVesselMass` | `FALSE` | gravity turns long ships upright |
| `RadiationPressure` | `FALSE` | sunlight pushes |
| `AtmosphericWind` | `FALSE` | wind |
| `StabiliseOrbits` | `TRUE` | keeps orbits stable at high time warp (Chapter 5). Leave it on |

There are more, such as `PropStage0` and `StabilisePLimit`. They control how exactly the computer
calculates. Do not touch them unless you have read Volume 1, Chapters 9 and 18.

### What you see

| Setting | Normal value | Meaning |
|---|---|---|
| `EnableClouds`, `EnableCloudShadows` | `TRUE`, `FALSE` | clouds, and their shadows on the ground |
| `EnableNightlights`, `NightlightBrightness` | `TRUE`, 0.5 | lights of cities |
| `EnableShadows`, `EnableVesselShadows` | `TRUE` | shadows of buildings, and of ships |
| `EnableWaterReflection`, `EnableSpecularRipples` | `TRUE`, `FALSE` | sunlight on water; waves in it |
| `EnableHorizonHaze`, `EnableDistanceFog` | `TRUE` | haze of the air |
| `EnableReentryFlames`, `EnableParticleStreams` | `TRUE` | glow during reentry; exhaust and smoke |
| `EnableLocalLights`, `MaxLights` | `FALSE`, 32 | lamps and engines light up their surroundings |
| `AmbientLevel` | 2 | how bright the shadow side is, 0 to 255. More is unreal, but you can read the switches |
| `PlanetMaxPatchLevel` | 21 | finest level of the surface pictures. A lower number is faster |
| `PlanetPatchRes` | 1.0 | how early finer pictures are used |
| `ElevationMode` | 2 | 0: planets are smooth balls; 1 or 2: with mountains |
| `StarPrm` | `2 8 0.1 1` | the brightest and the faintest stars that are drawn, and how |
| `CSphereBgIntensity` | 0.3 | brightness of the Milky Way |

If the picture of the original stutters, change `PlanetMaxPatchLevel` first, then the shadows, then
the clouds. For orbiter-rs, see Appendix D.

### Cockpit and screens

| Setting | Normal value | Meaning |
|---|---|---|
| `GenericMFDSize` | 6 | size of the screens in the glass cockpit, 1 to 10 |
| `MFDTransparent` | `FALSE` | the screens have no background |
| `CompactGlasspit` | `TRUE` | arrangement for wide monitors |
| `InstrumentUpdateInterval` | 0.5 | seconds between two pictures of a screen. A smaller value is smoother and needs more computing time |
| `VCMfdSize` | 512 | sharpness of the screens in the virtual cockpit: 256, 512 or 1024 |
| `PanelScale` | 1.0 | size of the 2D panel |
| `PanelScrollSpeed` | 300 | how fast the arrow keys move it |
| `HUDColIdx` | 0 | color of the head-up display: 0 green, 1 red, 2 yellow, 3 blue |

### Menu and info boxes

| Setting | Normal value | Meaning |
|---|---|---|
| `MenubarMode` | 2 | 0 always visible, 1 hidden, 2 appears when the mouse is near |
| `InfobarMode` | 0 | the same for the two boxes in the corners |
| `ShowWarpAlways` | `TRUE` | time warp is shown even if the boxes are hidden |
| `MenubarOpacity`, `InfobarOpacity` | 2 | 0 clear to 10 solid |
| `FPS` | 0 | pictures per second: 0 off, 1 on the left, 2 on the right |
| `MouseFocusMode` | 1 | whether windows react to a click, or already to the mouse above them |

### Joystick and camera

| Setting | Normal value | Meaning |
|---|---|---|
| `JoystickIndex` | 0 | which joystick; 0 is none |
| `JoystickThrottleAxis` | 1 | which part is the throttle: 0 none, 1 the Z axis, 2 and 3 the sliders |
| `JoystickDeadzone` | 2500 | part of the way in which nothing happens, out of 10,000 |
| `JoystickThrottleSaturation` | 9500 | full thrust from here on, out of 10,000 |
| `IgnoreThrottleOnStart` | `TRUE` | the lever counts only after it has been moved |
| `CameraPanspeed` | 100 | how fast the camera on the ground walks |
| `CameraTerrainLimit` | 50 | below this height, in meters, it follows the hills |

### Pictures and recordings

| Setting | Normal value | Meaning |
|---|---|---|
| `CaptureTarget` | 0 | 0 copies pictures to the clipboard, 1 writes files |
| `CaptureFile` | `capture\images\0000` | name of the next file |
| `CaptureImageFormat` | 2 | 0 BMP, 1 PNG, 2 JPG, 3 TIF |
| `CaptureImageQuality` | 7 | for JPG, 1 to 10 |
| `SystimeSampling` | `TRUE` | recordings count your seconds and not simulated ones, so they stay small at high time warp |
| `RecordTimewarp`, `RecordFocusEvent` | `TRUE` | changes of time warp and of the ship are recorded |
| `ReplayTimewarp`, `ReplayFocusEvent`, `ReplayCameraEvent` | `TRUE` | and are repeated in a playback |
| `PlaybackNotes` | `TRUE` | notes appear on the screen |

### Window and folders

| Setting | Normal value | Meaning |
|---|---|---|
| `Fullscreen` | `FALSE` | the whole monitor |
| `WindowWidth`, `WindowHeight` | – | size of the window |
| `NoVSync` | `FALSE` | do not wait for the monitor |
| `ConfigDir`, `MeshDir`, `TextureDir`, `ScenarioDir` | folders beside the program | where these files are |
| `PlanetTexDir` | `.\Textures\` | pictures of planets. They are large, and can be on another disk |

Exhibitions use `DemoMode`, `MaxDemoTime` and `MaxLaunchpadIdleTime`: the program then starts
scenarios by itself and changes to the next one after some time.

The lines between `ACTIVE_MODULES` and `END_MODULES` name the extensions that are switched on.
Orbiter-rs cannot use them, and has no page *Modules*. Its add-ons are folders, and each has a
switch on the page *Files* of the launchpad (Chapter 4).

## The keys: `keymap.cfg`

One line for each function, such as `Pause = P CTRL`. The program reads the file in the folder with
the original's files, and after it the one beside your settings. Chapter 10 shows how to change it,
and Appendix A has all names. Delete the file to return to the normal keys.

## The menu: `MenuInfoBar.cfg`

In the original: the order of the buttons in the menu bar, and which of them are visible. Orbiter-rs
does not read this file. Its menu bar always looks the same (Chapter 8).

## Ships: `Config/Vessels`

There is one file for each class of ship. For simple objects, such as satellites and stations, it
contains everything. This is the station *Wheel*:

```text
Meshname = Wheel
Mass = 1e6
Size = 250.0
Inertia = 26000 26000 52800
EnableFocus = FALSE
EnableXPDR = TRUE
XPDR = 494

BEGIN_DOCKLIST
0 0 -1.6  0 0 -1    0 1 0    560
0 0 1.6   0 0  1    0 1 0    564
END_DOCKLIST
```

| Line | Meaning |
|---|---|
| `Meshname` | the file with the shape, in `Meshes` |
| `Mass` | mass without fuel, in kilograms |
| `Size` | radius in meters; the camera uses it for its distance |
| `Inertia` | how hard it is to turn, about three axes |
| `EnableFocus` | whether you can take the controls |
| `EnableXPDR`, `XPDR` | a radio beacon and its channel (Appendix B explains channels) |
| `BEGIN_DOCKLIST` | the docking ports: place, direction, which way is up, and channel |

A class with engines may have `MaxFuel`, `Isp` (speed of the exhaust, in meters per second),
`MaxMainThrust`, `MaxHoverThrust` and others. You can build a simple ship of your own with nothing
but such a file and a shape from another ship. The big ships, such as the Delta-glider, have a line
`Module`: they are programs of their own, and most of their numbers are not in the file. Those
cannot be taken over from Orbiter; they have to be written again for orbiter-rs.

There is one exception. With `Module = ScriptVessel` the program is a script in Lua, and it works
here. The line `Script = <name>` says which one, or the script itself stands in the file, between
`<SCRIPT>` and `</SCRIPT>`. `ScriptPB.cfg` is such a ship.

## Ships of your own

A `.cfg` file cannot say everything: it knows no wings, no doors and no single thrusters. For these
things orbiter-rs reads a second kind of file, with the ending `.toml`. It stands in the same
folder, and its name is the class of the ship. This is a small tug:

```toml
size = 4
mass = 2000
module = "Tug"

[[mesh]]
name = "tug"

[[tank]]
capacity = 1500

[[engine]]
groups = ["main"]
at = [0, 0, -3]
push = [0, 0, 1]
thrust = 20000
exhaust-speed = 3000
```

Lengths are in meters, masses in kilograms, forces in newtons. A place or a direction is a list of
three numbers: to the right, up, and forward, as seen by the pilot, from the center of mass. The
word `module` names a program for things that no file can say. Leave it out, and the ship needs
none.

If there is a mistake, the launchpad says in which line. A key that the program does not know is a
mistake, too.

| Key | Meaning |
|---|---|
| `size`, `mass` | the radius, and the mass with empty tanks. Only these two are necessary |
| `inertia` | how hard it is to turn, about three axes, for each kilogram |
| `eyes` | where the pilot looks out |
| `pilot` | `false` if nobody can take the controls |
| `transponder`, `receivers` | the channel of the radio beacon; the number of radio receivers, 255 at most |
| `exhaust-speed` | for all engines that do not say anything else, in meters per second |
| `tidal-damping` | how fast a long ship stops swinging when gravity turns it |
| `offered` | `false` hides it from the list of the scenario editor |
| `missing` | words that the launchpad shows: what this ship should have and does not |

These blocks can be there several times, each time with its name in double brackets:

| Block | Keys |
|---|---|
| `[[mesh]]` | `name`, a file in `Meshes`; `at` |
| `[[tank]]` | `name`, `capacity`, `efficiency` |
| `[[engine]]` | `groups`, the commands to which it listens; `at`; `push`, to where it pushes the ship; `thrust` in a vacuum; `thrust-at-sea-level`; `exhaust-speed`; `tank`, a name; `flames` and `puffs`, what one sees |
| `[[port]]` | a docking port: `at`, `direction` away from the ship, `up`, `channel` |
| `[[hold]]` | a place for cargo: `at`, `direction`, `up`; `mark`, what fits; `hangs = true` on the cargo itself |
| `[[device]]` | a door or something else that moves; see below |
| `[[beacon]]` | a lamp: `lamp`, one of `navigation`, `collision`, `strobe`, `port`, `docking` and `landing`; `at`, `color`, `size`, `falloff`; `flash`, three numbers of seconds: the time between two flashes, the length of one, and when the first one comes |

The groups are `main`, `retro` and `hover`; `pitch-up`, `pitch-down`, `yaw-left`, `yaw-right`,
`bank-left` and `bank-right` for turning; and `right`, `left`, `up`, `down`, `forward` and `back`
for moving. An engine can be in several of them.

Two blocks can be there once:

| Block | Keys |
|---|---|
| `[ground]` | `feet`, three places: the nose, the left and the right wheel or foot; `hull`, places that scrape; `stiffness`, `damping`; `grip`, the friction to the side; `roll`, that of a rolling wheel |
| `[air]` | `cross-sections`, in square meters: from the side, from above and from the front; `turning-drag`; `drag`, for a ship without wings; the blocks `[[air.wing]]` and `[[air.rudder]]` |

The keys of wings and rudders need more explanation than fits here. In the source code of the
program, the file `crates/orbiter-core/ships/dragonfly.toml` is a ship with many thrusters, and
Volume 3 explains what the numbers of a wing mean.

### Something that opens

```toml
flames = [{ length = 0.4, width = 0.05 }]

# The key is Ctrl+1. The hatch is the second part of the mesh, and its hinge is in front.
[[device]]
title = "hatch"
number = 1
speed = 0.2
word = "HATCH"

[[device.moves]]
groups = [1]
turn = { hinge = [1.02, 0, 0.6], axis = [0, -1, 0], degrees = 110 }
```

This is the hatch of the Cricket, an example in the source code of the program (folder `templates`).

- `number` puts it on the key `Ctrl`+`1`, up to `9`. Instead there can be a `kind` that many ships
  have, such as `gear`, `nose-cone`, `air-brake` or `hatch`, with the usual key.
- `speed` is the part of the way that it goes in a second: 0.2 means five seconds.
- `word` is its name in a scenario. A line has two numbers behind it: first 0 for closed, 1 for
  open, 2 for closing or 3 for opening, and then how far open it is, from 0 to 1. So `HATCH 1 1` is
  an open hatch, and `HATCH 3 0.5` is one that is on its way.
- `start` is how far a new ship has it open, and `drawn` how far the drawing has it open.
- Each `[[device.moves]]` says what some `groups` of a mesh do: `turn` around a hinge, `shift` by a
  way, or `grow`. With `during = [0, 0.5]` they do it only in the first half of the time.

### Where to put it

Make a folder for it with the inside of an add-on, as Chapter 4 shows, and put the whole folder into
the folder `Add-ons`. It is beside your folder `Scenarios`, and the page *Files* shows where. The
scenario editor then offers your ship in its list. Volume 4, Chapter 10 builds a ship step by step.

## Planets, moons and bases

`Config/Sol.cfg` lists the bodies of our system, and each has a file: `Earth.cfg`, `Moon.cfg` and so
on. They contain the mass, the size, the rotation, the air, and how the path is calculated.
Volume 1, Appendix F explains them. If you change the mass of the Earth, all orbits in all scenarios
change with it. Try it with a copy; it is an instructive hour.

Bases are more useful to know. They are in a folder for each body, such as
`Config/Moon/Base/Brighton.cfg`:

```text
BASE-V2.0
Name = Brighton Beach
Location = -33.4375 +41.125
Size = 500

BEGIN_NAVBEACON
VOR LBB -33.4375 +41.125 116.30 500
END_NAVBEACON

BEGIN_OBJECTLIST
TANK
    POS 0 0 0
    SCALE 25 12 25
END
...
END_OBJECTLIST
```

- `Name` is what a scenario uses after `BASE`.
- `Location` is the longitude and the latitude in degrees. West and south are negative.
- `Size` is a radius in meters.
- A beacon has a type, a short name, a place, a frequency in megahertz and a range in kilometers.
  You tune your radio to it (Chapter 20).
- The objects are the buildings, tanks, roads and landing pads. Their positions are in meters from
  the center of the base: the first number to the south, the second up, and the third to the east.

## The command line

For people who start the program from a terminal. If you have built it yourself,
`cargo run --release --` starts it, and everything behind the two dashes goes to the simulator. If
you have a package, the name of the program takes the place of these words:

| Package | Name of the program |
|---|---|
| macOS | `/Applications/orbiter-rs.app/Contents/MacOS/orbiter` |
| Debian and Ubuntu | `orbiter` |
| the `.tar.gz` for Linux | `bin/orbiter` in its folder |
| Windows | `orbiter.exe` in its folder. The file `orbiter-rs.exe` is the same program, but it writes nothing into the terminal |

An option of the first table begins a flight at once, without the launchpad:

| Option | Meaning |
|---|---|
| `--scenario <name>`, `-S` | start this scenario |
| `-s <name>` | the same, and end the program with the flight |
| `--date <date>` | begin at this date in universal time, such as `2026-08-12` or `2026-08-12T17:46` |
| `--script <name>` | start a script with the flight: a file in the folder `Script`, without its ending (Chapter 8) |
| `--warp <factor>` | begin with this time warp, from 0.1 to 100,000 |
| `--paused`, `-P` | begin with a pause |
| `--unpaused`, `-R` | begin without one, whatever the settings say |
| `--look-at <name>` | look at a planet, a moon or a ship |
| `--from <name>` | ... from the direction of another body: the mode *target from* |
| `--distance <radii>` | ... from this distance, in radii of the body, counted from its center |
| `--direction <a>,<b>` | ... in this direction, two angles in degrees; in a cockpit, how far the head is turned to the left and up |
| `--cockpit` | sit in the cockpit of the ship, whatever the scenario says |
| `--panel <number>` | ... behind an instrument panel of the ship; the first one is 0 |
| `--seat <number>` | ... in its virtual cockpit; the pilot has seat 0 |
| `--lift <pixels>` | ... and the panel is pulled up so far |
| `--hud <mode>` | ... with the head-up display for `orbit`, `surface` or `docking` |
| `--fov <degrees>` | the field of view, from 10 to 90 |
| `--exposure <steps>` | open the camera more, or less with a minus; every step doubles the brightness |
| `--planetarium` | show the lines and names in the sky |
| `--bare` | show no panels, names and orbits, for pictures of the landscape |

These say how a flight ends:

| Option | Meaning |
|---|---|
| `--max-time <s>`, `-t` | after so many simulated seconds |
| `--max-real-time <s>`, `-T` | after so many of your seconds |
| `--max-frames <n>` | after so many pictures |
| `--fixed-step <s>`, `-f` | every step has this length, however long it takes, so that a flight can be repeated exactly |
| `--save <file>` | write the world into a scenario at the end |
| `--exit` | end the program with the flight |
| `--times` | say at the end how long the frames took (Chapter 8) |
| `--headless`, `-G` | fly without a window, as fast as possible; this needs one of the first three |

These change settings, for this one time:

| Option | Meaning |
|---|---|
| `--easy` | ships with the stronger engines of the easy flight model |
| `--damage` | ships can break |
| `--cargo-in-place` | cargo pulls where it hangs, and not in the center of the ship (Chapter 26) |
| `--strict-docking` | ports catch only what comes slowly and straight (Chapter 17) |
| `--set <key>=<value>` | any setting of `settings.toml`, such as `physics.tides=true` |
| `--config <file>`, `-n` | take the settings from another file |
| `--config-read-only`, `-o` | do not write settings |
| `--print-config` | print all settings |

And the rest:

| Option | Meaning |
|---|---|
| `--data <folder>` | where the original's files are |
| `--add-on <folder>` | an add-on that is somewhere else, for this one time; it can stand there several times |
| `--log <level>` | tell more or less in the terminal: `error`, `warn`, `info`, `debug` or `trace` |
| `--keys` | print the keys as they can stand in the file `keymap.cfg` (Chapter 10) |
| `--version`, `-V` | say which version this is |
| `--help`, `-h` | list the options |

A value stands behind a space or behind `=`. A name with spaces needs quotation marks. For example,
this starts a flight in a pause:

```sh
cargo run --release -- --scenario "Delta-glider/Docked at ISS" --paused
```

And this shows Saturn as it looks with the Sun behind you:

```sh
cargo run --release -- --look-at Saturn --from Sun
```

If you know Orbiter, this is what has become of its options:

| Orbiter | Short | Meaning | orbiter-rs |
|---|---|---|---|
| `--help` | `-h` | list the options | the same |
| `--scenario=<name>` | `-S` | start this scenario without the launchpad | `--scenario <name>` |
| `--scenariox=<name>` | `-s` | the same, and end the program after it | the same |
| `--paused` | `-P` | begin with a pause | the same |
| `--unpaused` | `-R` | begin without one, whatever the settings say | the same |
| `--fixedstep=<s>` | `-f` | every step has this length, for exact repetitions | `--fixed-step <s>` |
| `--maxsystime=<s>` | `-T` | end after so many of your seconds | `--max-real-time <s>` |
| `--maxsimtime=<s>` | `-t` | end after so many simulated seconds | `--max-time <s>` |
| `--maxframes=<n>` | – | end after so many pictures | `--max-frames <n>` |
| `--nographics` | `-G` | calculate without a picture | `--headless` |
| `--openvideotab` | `-v` | open the launchpad with the page *Video* | – |
| `--cfgname=<file>` | `-n` | use another file with settings | `--config <file>` |
| `--cfgreadonly` | `-o` | do not write the settings at the end | `--config-read-only` |
| `--cfgcinadd`, `--cfgcinonly` | `-i`, `-I` | read settings from the terminal, in addition or alone | `--set <key>=<value>` |
| `--cfgcoutonly` | `-O` | print the settings instead of writing them | `--print-config` |
| `--plugin=<name>` | `-p` | switch on an extension for this time | – |
| `--keeplog` | `-l` | continue the log file and do not begin a new one | – |
| `--fastexit` | `-x` | end quickly after a flight | – |

## The log

When something goes wrong, the program writes down what happened. In Orbiter, the file is
`Orbiter.log` in the program's folder. Orbiter-rs has no such file: messages appear in the terminal
from which you started the program. The last lines are the interesting ones, and Appendix D says
what to do with them.
