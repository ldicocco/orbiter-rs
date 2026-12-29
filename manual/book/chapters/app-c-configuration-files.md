# Appendix C · Configuration Files

> [!NOTE]
> **Status.** The program reads the original's files of planets and moons and the options of the
> command line that are marked below. It has no file with settings yet; most settings will arrive
> with the launchpad in M5. The files of ships, planets and bases are the same as in Orbiter; the
> file with the settings gets a new format.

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
their own folder. So orbiter-rs will separate what belongs to the program from what belongs to you:

| | Settings and keys | Saved flights, recordings, pictures |
|---|---|---|
| macOS | `~/Library/Application Support/orbiter-rs/` | the same folder |
| Linux | `~/.config/orbiter-rs/` | `~/.local/share/orbiter-rs/` |
| Windows | `%APPDATA%\orbiter-rs\` | the same folder |

The files are called `settings.toml` and `keys.toml`. If you have used Orbiter, the launchpad can
take over your `Orbiter.cfg` once.

## The settings: `Orbiter.cfg`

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

If the picture stutters, change `PlanetMaxPatchLevel` first, then the shadows, then the clouds.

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
| `RecordTimeWarp`, `RecordFocusEvent` | `TRUE` | changes of time warp and of the ship are recorded |
| `ReplayTimeWarp`, `ReplayFocusEvent`, `ReplayCameraEvent` | `TRUE` | and are repeated in a playback |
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

The lines between `ACTIVE_MODULES` and `END_MODULES` name the extensions that are switched on. Use
the page *Modules* on the launchpad for them.

## The keys: `keymap.cfg`

One line for each function, such as `Pause = P CTRL`. Chapter 10 shows how to change it, and
Appendix A has all names. Delete the file to return to the normal keys.

## The menu: `MenuInfoBar.cfg`

The order of the buttons in the menu bar, and which of them are visible. You do not have to edit it:
drag the buttons with the mouse, or use the dialog for the menu bar (Chapter 8).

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

## Planets, moons and bases

`Config/Sol.cfg` lists the bodies of our system, and each has a file: `Earth.cfg`, `Moon.cfg` and so
on. They contain the mass, the size, the rotation, the air, and how the path is calculated. Volume
1, Appendix F explains them. If you change the mass of the Earth, all orbits in all scenarios change
with it. Try it with a copy; it is an instructive hour.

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

For people who start the program from a terminal. `cargo run --release --` starts it, and everything
behind the two dashes goes to the simulator. These options work today:

| Option | Meaning |
|---|---|
| `--data <folder>` | where the original's files are; without it, `data` in the current folder |
| `--scenario <name>`, `-S` | start this scenario |
| `--date <date>` | begin at this date in universal time, such as `2026-08-12` or `2026-08-12T17:46` |
| `--warp <factor>` | begin with this time warp, from 0.1 to 100,000 |
| `--paused`, `-P` | begin with a pause |
| `--look-at <name>` | look at a planet, a moon or a ship |
| `--from <name>` | ... from the direction of another body: the mode *target from* |
| `--distance <radii>` | ... from this distance, in radii of the body, counted from its center |
| `--direction <a>,<b>` | ... in this direction, two angles in degrees |
| `--cockpit` | sit in the cockpit of the ship, whatever the scenario says |
| `--hud <mode>` | ... with the head-up display for `orbit`, `surface` or `docking` |
| `--strict-docking` | ports catch only what comes slowly and straight (Chapter 17) |
| `--fov <degrees>` | the field of view, from 10 to 90 |
| `--exposure <steps>` | open the camera more, or less with a minus; every step doubles the brightness |
| `--planetarium` | show the lines and names in the sky |
| `--bare` | show no panels, names and orbits, for pictures of the landscape |
| `--keys` | print the keys as they can stand in the file `keymap.cfg` (Chapter 10) |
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

If you know Orbiter, this is what happens to its options. The last column is the plan for those that
do not work yet.

| Orbiter | Short | Meaning | orbiter-rs |
|---|---|---|---|
| `--help` | `-h` | list the options | the same |
| `--scenario=<name>` | `-S` | start this scenario without the launchpad | `--scenario <name>` |
| `--scenariox=<name>` | `-s` | the same, and end the program after it | with `--exit` |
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
| `--keeplog` | `-l` | continue the log file and do not begin a new one | the same |
| `--fastexit` | `-x` | end quickly after a flight | not needed |

## The log

When something goes wrong, the program writes down what happened. In Orbiter, the file is
`Orbiter.log` in the program's folder. For orbiter-rs, it is planned at `~/Library/Logs/orbiter-rs/`
on a Mac, `~/.local/state/orbiter-rs/` on Linux, and `%LOCALAPPDATA%\orbiter-rs\` on Windows. Today,
messages appear in the terminal from which you started the program. The last lines are the
interesting ones, and Appendix D says what to do with them.
