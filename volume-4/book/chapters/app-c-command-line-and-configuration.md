# Appendix C · Command Line and Configuration

What can be set in Orbiter, where, and what our port does with it. The first half is about options
on the command line, the second about the file `Orbiter.cfg`. The options come from
`Src/Orbiter/cmdline.cpp`, the settings with their defaults from `Src/Orbiter/Config.cpp`, at the
commit named in `upstream.toml`.

The code of the port for both is in Chapter 6: `options.rs` in `orbiter-app`, and `settings.rs` in
`orbiter-core`.

## The command line

In the original, a long option takes its value after `=`, and a short one after a space. Short
options without a value can be written together: `-Px` is `-P -x`. The port accepts a space or `=`
after every option, and no options written together. It also understands the letters and the long
names of the original for what it has itself, except `--cfgcinadd` and `--cfgcoutonly`.

| Long | Short | In the original | Port |
|---|---|---|---|
| `--help` | `-h` | list the options | yes |
| `--scenario=<name>` | `-S` | start this scenario without the Launchpad | yes |
| `--scenariox=<name>` | `-s` | the same, and end the program with the flight | `--scenario <name> --exit` |
| `--fastexit` | `-x` | end without cleaning up | no |
| `--paused` | `-P` | start paused | yes |
| `--unpaused` | `-R` | start running | yes |
| `--openvideotab` | `-v` | open the Launchpad with the page for the display | no |
| `--nographics` | `-G` | run without a renderer, with a console | `--headless` |
| `--keeplog` | `-l` | append to the log file | not needed: there is no log file |
| `--fixedstep=<s>` | `-f` | every step has this length, in seconds | `--fixed-step <s>` |
| `--maxsystime=<s>` | `-T` | end after this much real time | `--max-real-time <s>` |
| `--maxsimtime=<s>` | `-t` | end after this much simulated time; starts running | `--max-time <s>` |
| `--maxframes=<n>` | – | end after this many frames; starts running | `--max-frames <n>` |
| `--plugin=<name>` | `-p` | load a module in addition | no: plugins are compiled in (Chapter 10) |
| `--cfgname=<file>` | `-n` | use another file than `Orbiter.cfg` | `--config <file>` |
| `--cfgreadonly` | `-o` | do not write the settings at the end | `--config-read-only` |
| `--cfgcinonly` | `-I` | read the settings from the standard input only | no |
| `--cfgcinadd` | `-i` | read more settings from the standard input | `--set <key>=<value>` |
| `--cfgcoutonly` | `-O` | write the settings to the standard output | `--print-config` |

The port adds `--data <folder>` for Orbiter's data, `--add-on <folder>` for files that go before
them, and `--log <level>` for how much it tells in the terminal. `--script <name>` runs a script
(Chapter 11). `--set physics.tides=true` changes any setting for one start of the program, `--save
<file>` writes the end of a flight into a scenario, and `--times` says how long the frames took
(Chapter 13). More options say where the camera looks and what is around the pilot; `--help` shows
them, and the User Manual explains them in its Appendix C.

An option about a flight begins this flight at once. Without one, the Launchpad opens.

Together, `--headless`, `--fixed-step` and `--max-time` make a test out of any scenario: the same
steps, no window, and an end.

A warning about the original, from reading the code: its parser stops at a word that does not begin
with a minus sign, and does not move on, so that the program would hang. Write the name of a
scenario with an option in front of it.

## Where files are

The original lives in one folder and writes into it. Systems of today do not allow this for
installed programs, so the port separates what it reads from what it writes.

| | macOS | Linux | Windows |
|---|---|---|---|
| settings, keys | `~/Library/Application Support/orbiter-rs/` | `~/.config/orbiter-rs/` | `%APPDATA%\orbiter-rs\config\` |
| saved flights | the same folder | `~/.local/share/orbiter-rs/` | `%APPDATA%\orbiter-rs\data\` |

On Linux, the variables `XDG_CONFIG_HOME` and `XDG_DATA_HOME` change these places, as usual. On
every system, `ORBITER_HOME` names one folder for everything. Messages go to the terminal, and there
is no log file.

Orbiter's data, which is textures, meshes, configurations and scenarios, is searched in this order:

1. the folder after `--data`,
2. the folder in the environment variable `ORBITER_DATA`,
3. the folder in the settings,
4. the folder `data` beside the program, or in the working directory.

The first that contains `Config/Sol.cfg` and `Textures` wins. Only the option is different: if the
folder after `--data` is the wrong one, no other is tried. The data is only read, never changed. If
none is found, the Launchpad asks.

## The settings file

`Orbiter.cfg` is a text file with lines `Key = value`. The original writes it when the program ends,
and leaves out every setting that has its default value, unless the file says
`EchoAllParams = TRUE`. A switch is `TRUE` or `FALSE`.

Our file is `settings.toml` and follows the same rule. It has sections, and names in the style of
Rust. An existing `Orbiter.cfg` can be imported once, on the Launchpad.

In the tables below, the last column names our setting. *Always* means that the port does it and has
no switch for it, *fixed* that a number stands in the code, and *no* that the thing itself is
missing. The button *Take over from Orbiter.cfg* reads those that have a name of ours.

### Folders

| Key | Default | Port |
|---|---|---|
| `ConfigDir`, `MeshDir`, `TextureDir`, `HightexDir`, `PlanetTexDir` | `.\Config\` and so on | `folders.data`, one folder for all |
| `ScenarioDir` | `.\Scenarios\` | the same, and the folder of saved flights |

### Rules of the game

| Key | Default | Meaning | Port |
|---|---|---|---|
| `StartPaused` | `FALSE` | every flight begins paused | `rules.start-paused` |
| `FlightModel` | 1 | 0: easy, 1: realistic | `rules.flight-model` |
| `DamageModel` | 0 | 1: ships can break | `rules.damage` |
| `UnlimitedFuel` | `FALSE` | tanks stay full | `rules.unlimited-fuel` |
| `RefuelOnPad` | `TRUE` | fill the tanks on a landing pad | `rules.refuel-on-pad` |

`rules.strict-docking` is ours alone.

### Physics

| Key | Default | Meaning | Port |
|---|---|---|---|
| `DistributedVesselMass` | `FALSE` | gravity turns long ships (Volume 2, Chapter 2) | `physics.tides` |
| `NonsphericalGravitySources` | `FALSE` | flattened planets and gravity fields | `physics.uneven-gravity` |
| `RadiationPressure` | `FALSE` | sunlight pushes | `physics.radiation` |
| `AtmosphericWind` | `FALSE` | wind | no |
| `VesselCollision`, `BaseCollision` | `TRUE` | ships collide with each other and with buildings | `physics.collisions`, for both |
| `StabiliseOrbits` | `TRUE` | the ellipse at high warp (Volume 1, Chapter 18) | `physics.long-steps` |
| `StabilisePLimit` | 0.05 | it needs disturbances smaller than this part of gravity | fixed |
| `StabiliseSLimit` | 0.01 | and steps longer than this part of a revolution | fixed |
| `PertPropSubsampling`, `PertPropNonsphericalLimit` | 10 0.02, 0.05 | limits for the disturbances in long steps; the original has a page for them, but its simulation never reads them | no |
| `PropStages`, `PropStage0` … | see below | integration method for a length of the step | fixed |
| `PropSubsampling` | 10 | greatest number of substeps | fixed |
| `AngPropSubsampling`, `AngPropLimits` | – | left over from an older version; not read any more | no |

`physics.cargo-in-place` is ours alone.

The lines `PropStage0` to `PropStage4` have five numbers: the method, the length of a substep and
the turning angle in a substep that it aims for, and the limits for both. Beyond a limit, the next
line applies. The angles are in radians in the file, and in degrees here.

| Line | Method | Aims for | Up to |
|---|---|---|---|
| 0 | RK2 | 0.1 s, 0.2° | 0.5 s, 1° |
| 1 | RK4 | 2 s, 2° | 10 s, 4° |
| 2 | RK6 | 20 s, 5° | 100 s, 10° |
| 3 | RK8 | 200 s, 20° | no limit |
| 4 | RK8 | 500 s, 50° | not used with four stages |

### Instruments

| Key | Default | Meaning | Port |
|---|---|---|---|
| `InstrumentUpdateInterval` | 0.5 | seconds between two pictures of an MFD | fixed, for each kind of display |
| `HUDColIdx` | 0 | color of the HUD | `view.head-up-color` |
| `PanelScrollSpeed` | 300 | speed of moving a panel with the keys | fixed |
| `PanelScale` | 1 | size of panels | the mouse wheel |
| `MFDTransparent`, `CompactGlasspit`, `GenericMFDSize` | `FALSE`, `TRUE`, 6 | look of the simple cockpit | fixed |
| `MFDMapVersion` | 1 | which Map MFD | only the newer one |
| `ForceMfdPow2`, `MfdHiresThreshold`, `PanelMfdHudSize`, `VCMfdSize` | `AUTO`, 384, 512, 512 | size of the textures of MFDs | fixed |

### What is drawn

| Key | Default | Port |
|---|---|---|
| `EnableShadows`, `EnableVesselShadows` | `TRUE` | `picture.shadows`, for both |
| `EnableClouds`, `EnableCloudShadows`, `EnableNightlights` | `TRUE`, `FALSE`, `TRUE` | always |
| `EnableWaterReflection`, `EnableSpecularReflection`, `EnableSpecularRipples` | `TRUE`, `TRUE`, `FALSE` | always |
| `EnableHorizonHaze`, `EnableDistanceFog` | `TRUE` | always: the atmosphere of Volume 3, Chapter 14 |
| `EnableReentryFlames`, `EnableParticleStreams`, `EnableLocalLights` | `TRUE`, `TRUE`, `FALSE` | always |
| `EnableBackgroundStars`, `EnableBackgroundStarmap`, `EnableBackgroundImage` | `TRUE` | always |
| `NightlightBrightness`, `CSphereBgIntensity`, `StarPrm`, `CSphereStarPath`, `CSphereBgPath` | see `Config.cpp` | fixed |
| `MaxLights` | 32 | no |
| `AmbientLevel` | 2 | no: `--exposure` opens the camera |
| `ElevationMode` | 2: cubic between the samples | always: mountains |
| `PlanetMaxPatchLevel`, `PlanetPatchRes` | 21, 1 | as fine as the files are |

`picture.smooth-edges` is ours alone.

### Planets on the disk and in memory

| Key | Default | Meaning | Port |
|---|---|---|---|
| `PlanetPreloadMode` | 0 | 0: load tiles when they are needed | always so |
| `TileLoadThread` | `TRUE` | load in the background | always |
| `TileCacheSize` | 40 | number of tiles kept in memory | fixed |
| `TileLoadFlags` | 3 | 1: from single files, 2: from archives | always both |
| `PlanetAnisoMode`, `PlanetMipmapMode`, `PlanetMipmapBias` | 3, 1, 0 | sharpness of slanted surfaces | fixed: the best |
| `PlanetTexLoadFreq`, `PlanetPatchGrid`, `PlanetResolutionBias` | 50, 5, 0 | tiles per second, fineness of a tile, and of all | fixed |

### Helpers in space

| Key | Meaning | Port |
|---|---|---|
| `Planetarium` | lines and labels of the sky (Volume 1, Chapter 23) | `view.planetarium` |
| `SurfMarkers` | labels on the ground | `view.places` |
| `Bodyforces` | arrows for the forces, with scale and opacity | `view.forces` |
| `CoordinateAxes` | axes of ships and planets, with scale and opacity | `view.axes` |

Each is a sum of flags in the original. Here the settings have one switch for all of a kind, and the
window *Helpers* has the single ones. `view.orbits` and `view.names` are ours.

### Pictures and films

| Key | Default | Port |
|---|---|---|
| `CaptureTarget` | 0: the clipboard | always a file |
| `CaptureFile`, `CaptureSequenceDir` | `capture\images\0000`, `capture\frames` | a folder beside the saved flights; the name has the date |
| `CaptureImageFormat`, `CaptureImageQuality` | 2 (JPG), 7 | always PNG |
| `CaptureSequenceStart`, `CaptureSequenceSkip` | 0, 0 | no: the window *Pictures* asks for pictures per second |

### Recorder

| Key | Default | Meaning | Port |
|---|---|---|---|
| `RecordPosFrame`, `RecordAttFrame` | 1, 1 | 0: ecliptic; 1: equator, or horizon for attitudes | `recorder.over-ground`, `against-horizon` |
| `RecordTimewarp`, `RecordFocusEvent` | `TRUE` | write these events | `recorder.warp`, `focus` |
| `ReplayTimewarp`, `ReplayFocusEvent`, `ReplayCameraEvent` | `TRUE` | follow these events | `recorder.replay-warp`, `replay-focus`, `replay-camera` |
| `SystimeSampling` | `TRUE` | sample by real time | `recorder.real-time` |
| `PlaybackNotes` | `TRUE` | show the notes on the screen | `recorder.notes` |

### Camera, mouse and controller

| Key | Default | Meaning | Port |
|---|---|---|---|
| `CameraPanspeed` | 100 | speed of the camera on the ground | fixed |
| `CameraTerrainLimit` | 50 | a camera below this altitude, in meters, stays above the hills | always above |
| `MouseFocusMode` | 1 | whether a window needs a click | no |
| `JoystickIndex` | 0 | which controller, 0 for none | `controller.enabled`, for all |
| `JoystickThrottleAxis`, `JoystickThrottleSaturation` | 1, 9500 | its throttle | `controller.axes` |
| `JoystickDeadzone` | 2500 | of 10,000 | `controller.dead-zone`, a part of 1 |
| `IgnoreThrottleOnStart` | `TRUE` | wait until the lever is moved | `controller.throttle-waits` |

### Sound

Sound has no place in `Orbiter.cfg`: the module XRSound has files of its own (Chapter 9). Ours are
in the section `sound`: `enabled`, `volume`, `ships`, `cabin`, `voice`, `radio`, `music`,
`silent-space`, `takes-time` and `fading`.

### Window and graphics card

| Key | Default | Port |
|---|---|---|
| `Fullscreen` | `FALSE` | `window.full-screen` |
| `WindowWidth`, `WindowHeight` | – | `window.width`, `window.height` |
| `NoVSync` | `FALSE` | `window.vsync`, the other way round |
| `DeviceIndex`, `ModeIndex`, `OutputIndex`, `Style`, `DeviceForceEnum`, `StencilBuffer`, `FullscreenPageflip`, `Stereo` | – | no |

### Menu, fonts and places of windows

| Key | Default | Port |
|---|---|---|
| `MenubarMode`, `InfobarMode` | 2, 0 | the menu hides by itself, and `F4` calls it |
| `MenubarLabelAlways`, `MenuButtonSize`, `MenuButtonHoverSize`, `MenuButtonSpacing`, `MenubarOpacity`, `InfobarOpacity`, `MenubarSpeed` | – | fixed |
| `ShowWarpAlways` | `TRUE` | always |
| `FPS` | 0 | the performance meter (Chapter 13) |
| `DialogFont_Scale`, `DialogFont1_Face`, `ImGui_FontSize`, `ImGui_DefaultFontFile` and three more fonts | 1, Arial, 14 | fixed |
| `SelVesselTab`, `SelVesselRange`, `SelVesselFlat`, `MapDlgFlag` | 0, 4, `FALSE`, – | no: every session begins the same |
| `DlgMapPos`, `DlgInfoPos`, `DlgCamPos`, `DlgFocusPos`, `DlgTaccPos`, `DlgOptionsPos`, `DlgVhelperPos` | – | the same |
| `LPadRect`, `LpadScnListWidth`, `LpadModListWidth`, `LpadExtListWidth` | – | the same |

### For developers and exhibitions

| Key | Default | Meaning | Port |
|---|---|---|---|
| `EchoAllParams` | `FALSE` | write all settings | `--print-config` |
| `FixedStep` | 0 | length of every step in seconds | `--fixed-step` |
| `VerboseLog` | `FALSE` | a longer log file | `--log debug` |
| `ShutdownMode` | 0 | how memory is freed at the end of a flight | no: always back to the Launchpad |
| `HtmlScnDesc` | 2 | how descriptions are shown | always formatted |
| `NormaliseNormals` | `FALSE` | correct scaled meshes | always |
| `SaveExitScreen` | `TRUE` | a picture of the last moment of a flight | no |
| `WireframeMode` | `FALSE` | draw edges only | no |
| `DisableFontSmoothing`, `ForceReenableFontSmoothing` | `FALSE` | a setting of Windows | no |
| `DemoMode`, `BackgroundImage`, `BlockExit`, `MaxDemoTime`, `MaxLaunchpadIdleTime` | `FALSE`, 300, 15 | for a computer in a museum | no |

### Modules

Between `ACTIVE_MODULES` and `END_MODULES` stand the names of the plugins that the original loads.
In the port, plugins are part of the program. What can be switched off are add-ons with files:
`folders.without` has their names.

## Keys

The assignment of keys is in a file of its own, `keymap.cfg`, in both programs, and its lines look
the same. The port reads one in the folder with Orbiter's data, and after it one beside its
settings. Volume 2, Appendix D and the User Manual list all keys.
