# Appendix C · Command Line and Configuration

What can be set in Orbiter, where, and what our port does with it. The first half is about options
on the command line, the second about the file `Orbiter.cfg`. The options come from
`Src/Orbiter/cmdline.cpp`, the settings with their defaults from `Src/Orbiter/Config.cpp`, at the
commit named in `upstream.toml`.

The columns for the port are a plan. Chapter 6 will make it true.

## The command line

In the original, a long option takes its value after `=`, and a short one after a space. Short
options without a value can be written together: `-Px` is `-P -x`.

| Long | Short | In the original | Port |
|---|---|---|---|
| `--help` | `-h` | list the options | yes |
| `--scenario=<name>` | `-S` | start this scenario without the Launchpad | yes |
| `--scenariox=<name>` | `-s` | the same, and end the program with the flight | `--scenario <name> --exit` |
| `--fastexit` | `-x` | end without cleaning up | not needed |
| `--paused` | `-P` | start paused | yes |
| `--unpaused` | `-R` | start running | yes |
| `--openvideotab` | `-v` | open the Launchpad with the page for the display | no |
| `--nographics` | `-G` | run without a renderer, with a console | `--headless` |
| `--keeplog` | `-l` | append to the log file | yes |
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

The port adds `--data <folder>` for Orbiter's data, and `--log <level>`.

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
| settings, keys | `~/Library/Application Support/orbiter-rs/` | `~/.config/orbiter-rs/` | `%APPDATA%\orbiter-rs\` |
| saved flights, recordings, pictures | the same folder | `~/.local/share/orbiter-rs/` | the same folder |
| computed tiles and other things that can be deleted | `~/Library/Caches/orbiter-rs/` | `~/.cache/orbiter-rs/` | `%LOCALAPPDATA%\orbiter-rs\` |
| log | `~/Library/Logs/orbiter-rs/` | `~/.local/state/orbiter-rs/` | `%LOCALAPPDATA%\orbiter-rs\` |

On Linux, the variables `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` and
`XDG_STATE_HOME` change these places, as usual.

Orbiter's data, which is textures, meshes, configurations and scenarios, is searched in this order:

1. the folder after `--data`,
2. the folder in the environment variable `ORBITER_DATA`,
3. the folder in the settings,
4. the folder `data` beside the program, or in the working directory,
5. the folder of an installed original (on Windows).

The first that contains `Config` and `Textures` wins. The data is only read, never changed. If
none is found, the Launchpad asks.

## The settings file

`Orbiter.cfg` is a text file with lines `Key = value`. The original writes it when the program ends,
and leaves out every setting that has its default value, unless the file says `EchoAllParams =
TRUE`. A switch is `TRUE` or `FALSE`.

Our file is `settings.toml` and follows the same rule. It has sections, and names in the style of
Rust. An existing `Orbiter.cfg` can be imported once, on the Launchpad.

In the tables below, **yes** means the same setting exists in the port. *Italics* name what takes its
place.

### Folders

| Key | Default | Port |
|---|---|---|
| `ConfigDir` | `.\Config\` | *`data`*, one folder for all |
| `MeshDir` | `.\Meshes\` | *`data`* |
| `TextureDir` | `.\Textures\` | *`data`* |
| `HightexDir` | `.\Textures2\` | *`data`* |
| `PlanetTexDir` | `.\Textures\` | yes: large planets may be on another disk |
| `ScenarioDir` | `.\Scenarios\` | *`data`*, and the folder of saved flights |

### Rules of the game

| Key | Default | Meaning | Port |
|---|---|---|---|
| `StartPaused` | `FALSE` | every flight begins paused | yes |
| `FlightModel` | 1 | 0: easy, 1: realistic | yes |
| `DamageModel` | 0 | 1: ships can break | yes |
| `UnlimitedFuel` | `FALSE` | tanks stay full | yes |
| `RefuelOnPad` | `TRUE` | fill the tanks on a landing pad | yes |

### Physics

| Key | Default | Meaning | Port |
|---|---|---|---|
| `DistributedVesselMass` | `FALSE` | gravity turns long ships (Volume 2, Chapter 2) | yes |
| `NonsphericalGravitySources` | `FALSE` | flattened planets and gravity fields | yes, on |
| `RadiationPressure` | `FALSE` | sunlight pushes | yes |
| `AtmosphericWind` | `FALSE` | wind | yes |
| `BaseCollision`, `VesselCollision` | `TRUE` | ships collide with buildings and with each other | yes |
| `StabiliseOrbits` | `TRUE` | Encke's method at high warp (Volume 1, Chapter 18) | yes |
| `StabilisePLimit` | 0.05 | it needs disturbances smaller than this part of gravity | yes |
| `StabiliseSLimit` | 0.01 | and steps longer than this part of a revolution | yes |
| `PertPropSubsampling` | 10 0.02 | substeps for the disturbances, and their length as a part of a revolution | yes |
| `PertPropNonsphericalLimit` | 0.05 | flattened planets are ignored for longer steps than this | yes |
| `PropStages` | 4 | number of the following lines in use | yes |
| `PropStage0` … | see below | integration method for a length of the step | yes |
| `PropSubsampling` | 10 | greatest number of substeps | yes |
| `AngPropSubsampling`, `AngPropLimits` | – | left over from an older version; not read any more | no |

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
| `InstrumentUpdateInterval` | 0.5 | seconds between two pictures of an MFD | yes, 0.1 |
| `MFDTransparent` | `FALSE` | MFDs of the simple cockpit without a background | yes |
| `CompactGlasspit` | `TRUE` | arrangement of the simple cockpit | yes |
| `GenericMFDSize` | 6 | size of its MFDs, from 1 to 10 | *a part of the window* |
| `MFDMapVersion` | 1 | which Map MFD | no: only the newer one |
| `PanelScale` | 1 | size of panels | yes |
| `PanelScrollSpeed` | 300 | speed of moving a panel with the keys | yes |
| `HUDColIdx` | 0 | color of the HUD | yes, by name |
| `ForceMfdPow2` | `AUTO` | sizes of textures for old graphics cards | no |
| `MfdHiresThreshold` | 384 | with sizes in powers of two: from here on 512 | *scales with the display* |
| `PanelMfdHudSize`, `VCMfdSize` | 512 | size of the MFD textures | *scales with the display* |

### What is drawn

| Key | Default | Port |
|---|---|---|
| `EnableShadows`, `EnableVesselShadows` | `TRUE` | *one setting for the quality of shadows* |
| `EnableClouds` | `TRUE` | yes |
| `EnableCloudShadows` | `FALSE` | yes, on |
| `EnableNightlights` | `TRUE` | yes |
| `NightlightBrightness` | 0.5 | yes |
| `EnableWaterReflection`, `EnableSpecularReflection` | `TRUE` | always |
| `EnableSpecularRipples` | `FALSE` | always |
| `EnableHorizonHaze`, `EnableDistanceFog` | `TRUE` | *the atmosphere of Volume 3, Chapter 14* |
| `EnableReentryFlames`, `EnableParticleStreams` | `TRUE` | yes |
| `EnableLocalLights` | `FALSE` | always |
| `MaxLights` | 32 | no |
| `AmbientLevel` | 2 | yes: light in the shadow, as a help for the pilot |
| `PlanetMaxPatchLevel` | 21 | yes |
| `PlanetPatchRes` | 1 | yes: detail of planets |
| `ElevationMode` | 2: cubic between the samples | always: mountains |
| `EnableBackgroundStars`, `StarPrm` | `TRUE`, 2 8 0.1 1 | *brightness of the faintest star* |
| `EnableBackgroundStarmap`, `CSphereStarPath` | `TRUE`, `csphere\hiptyc_2020` | yes |
| `EnableBackgroundImage`, `CSphereBgPath` | `TRUE`, `csphere\milkyway_2020` | yes |
| `CSphereBgIntensity` | 0.3 | yes |

### Planets on the disk and in memory

| Key | Default | Meaning | Port |
|---|---|---|---|
| `PlanetPreloadMode` | 0 | 0: load tiles when they are needed | always while flying |
| `TileCacheSize` | 40 | number of tiles kept in memory | yes, larger |
| `TileLoadThread` | `TRUE` | load in the background | always |
| `PlanetTexLoadFreq` | 50 | tiles per second | no |
| `PlanetAnisoMode` | 3 | sharpness of slanted surfaces | yes |
| `PlanetMipmapMode`, `PlanetMipmapBias` | 1, 0 | choice of smaller textures | no |
| `PlanetPatchGrid` | 5 | fineness of the mesh of a tile, as a power of 2 | no: fixed |
| `PlanetResolutionBias` | 0 | finer or coarser everywhere | *`PlanetPatchRes`* |
| `TileLoadFlags` | 3 | 1: from single files, 2: from archives | always both |

### Helpers in space

| Key | Meaning | Port |
|---|---|---|
| `Planetarium` | lines and labels of the sky (Volume 1, Chapter 23) | yes |
| `SurfMarkers` | labels on the ground | yes |
| `Bodyforces` | arrows for the forces, with scale and opacity | yes |
| `CoordinateAxes` | axes of ships and planets, with scale and opacity | yes |

Each is a sum of flags in the original, and a list of names in the port.

### Pictures and films

| Key | Default | Port |
|---|---|---|
| `CaptureTarget` | 0: the clipboard | yes, a file |
| `CaptureFile` | `capture\images\0000` | *a name with the date* |
| `CaptureSequenceDir` | `capture\frames` | yes |
| `CaptureImageFormat`, `CaptureImageQuality` | 2 (JPG), 7 | PNG or JPG |
| `CaptureSequenceStart`, `CaptureSequenceSkip` | 0, 0 | yes |

### Recorder

| Key | Default | Meaning | Port |
|---|---|---|---|
| `RecordPosFrame`, `RecordAttFrame` | 1, 1 | 0: ecliptic; 1: equator, or horizon for attitudes | *always as in the default* |
| `RecordTimewarp`, `RecordFocusEvent` | `TRUE` | write these events | always |
| `ReplayTimewarp`, `ReplayFocusEvent`, `ReplayCameraEvent` | `TRUE` | follow these events | yes |
| `SystimeSampling` | `TRUE` | sample by real time | yes, off for tests |
| `PlaybackNotes` | `TRUE` | show the notes on the screen | yes |

### Camera, mouse and controller

| Key | Default | Meaning | Port |
|---|---|---|---|
| `CameraPanspeed` | 100 | speed of the camera on the ground | yes |
| `CameraTerrainLimit` | 50 | a camera below this altitude, in meters, stays above the hills | yes |
| `MouseFocusMode` | 1 | whether a window needs a click | no |
| `JoystickIndex` | 0 | which controller, 0 for none | *assignments for each device* |
| `JoystickThrottleAxis`, `JoystickThrottleSaturation` | 1, 9500 | its throttle | *assignments* |
| `JoystickDeadzone` | 2500 | of 10,000 | yes, for each axis |
| `IgnoreThrottleOnStart` | `TRUE` | wait until the lever is moved | yes |

### Window and graphics card

| Key | Default | Port |
|---|---|---|
| `Fullscreen` | `FALSE` | yes |
| `WindowWidth`, `WindowHeight` | – | yes |
| `NoVSync` | `FALSE` | yes |
| `DeviceIndex` | – | yes, by name |
| `ModeIndex`, `OutputIndex`, `Style`, `DeviceForceEnum`, `StencilBuffer`, `FullscreenPageflip`, `Stereo` | – | no |

### Menu, fonts and places of windows

| Key | Default | Port |
|---|---|---|
| `MenubarMode`, `InfobarMode` | 2, 0 | yes: hidden, shown, or shown when the mouse is near |
| `MenubarLabelAlways`, `MenuButtonSize`, `MenuButtonHoverSize`, `MenuButtonSpacing`, `MenubarOpacity`, `InfobarOpacity`, `MenubarSpeed` | – | *one setting for the size of the interface* |
| `ShowWarpAlways` | `TRUE` | yes |
| `FPS` | 0 | yes: show the frames per second |
| `DialogFont_Scale`, `DialogFont1_Face`, `ImGui_FontSize` | 1, Arial, 14 | *size of the interface* |
| `ImGui_DefaultFontFile`, `ImGui_ConsoleFontFile`, `ImGui_MonospacedFontFile`, `ImGui_ManuscriptFontFile` | in `Fonts/` | no |
| `SelVesselTab`, `SelVesselRange`, `SelVesselFlat` | 0, 4, `FALSE` | remembered with the windows |
| `MapDlgFlag` | – | remembered with the windows |
| `DlgMapPos`, `DlgInfoPos`, `DlgCamPos`, `DlgFocusPos`, `DlgTaccPos`, `DlgOptionsPos`, `DlgVhelperPos` | – | remembered, in a file of its own |
| `LPadRect`, `LpadScnListWidth`, `LpadModListWidth`, `LpadExtListWidth` | – | remembered, in a file of its own |

### For developers and exhibitions

| Key | Default | Meaning | Port |
|---|---|---|---|
| `EchoAllParams` | `FALSE` | write all settings | `--print-config` |
| `ShutdownMode` | 0 | how memory is freed at the end of a flight | no: always back to the Launchpad |
| `FixedStep` | 0 | length of every step in seconds | `--fixed-step` |
| `HtmlScnDesc` | 2 | how descriptions are shown | no |
| `SaveExitScreen` | `TRUE` | a picture of the last moment of a flight | yes |
| `WireframeMode` | `FALSE` | draw edges only | yes |
| `NormaliseNormals` | `FALSE` | correct scaled meshes | always |
| `VerboseLog` | `FALSE` | a longer log file | `--log debug` |
| `DisableFontSmoothing`, `ForceReenableFontSmoothing` | `FALSE` | a setting of Windows | no |
| `DemoMode`, `BackgroundImage`, `BlockExit` | `FALSE` | for a computer in a museum | later |
| `MaxDemoTime`, `MaxLaunchpadIdleTime` | 300, 15 | seconds until the next scenario | later |

### Modules

Between `ACTIVE_MODULES` and `END_MODULES` stand the names of the plugins that the original loads.
In the port, plugins are part of the program, and the settings have a list of those that are
switched *off*.

## Keys

The assignment of keys is in a file of its own in both programs, `keymap.cfg` in the original and
`keys.toml` in the port. Volume 2, Appendix D and the User Manual list all keys.
