# Appendix A · All Keys

These are the normal settings. Most of them can be changed, as Chapter 10 explains. The names in the
right column are the ones to use in the file `keymap.cfg`. Where a table has no names, its keys are
fixed.

## Two keyboards to print

![All keys that work alone, on an American keyboard.](../images/appa-keyboard.svg)

![All keys that work together with Ctrl.](../images/appa-keyboard-ctrl.svg)

## The ten to begin with

| Key | What it does |
|---|---|
| `F1` | inside, outside |
| `Ctrl`+`P` | pause |
| `T`, `R` | time faster, slower |
| `Numpad 5` | stop turning |
| `Numpad +` | main engines, while pressed |
| `Numpad *` | main and retro engines off |
| `[`, `]` | turn the nose forward, backward along the orbit |
| `H` | the next head-up display |
| `Ctrl`+`S` | save |
| `F4` | show the menu bar |

## Engines

| Key | What it does | Name |
|---|---|---|
| `Ctrl`+`Numpad +` | more main thrust, or less retro thrust | `IncMainThrust` |
| `Ctrl`+`Numpad -` | less main thrust, or more retro thrust | `DecMainThrust` |
| `Numpad +` | full main thrust while pressed | `OverrideFullMainThrust` |
| `Numpad -` | full retro thrust while pressed | `OverrideFullRetroThrust` |
| `Numpad *` | main and retro engines off | `KillMainRetroThrust` |
| `Numpad 0` | more hover thrust | `IncHoverThrust` |
| `Numpad .` | less hover thrust | `DecHoverThrust` |

The thrust that you set with `Ctrl` stays when you let go. Press `Ctrl` in addition while you hold
`Numpad +` or `Numpad -`, and let go of both: Full thrust stays.

## Turning and moving

`Numpad /` changes between the two modes (name `RCSMode`), and `Ctrl`+`Numpad /` switches the
thrusters off and on (`RCSEnable`).

| Key | Turning (`ROT`) | Name | Moving (`LIN`) | Name |
|---|---|---|---|---|
| `Numpad 2` | nose up | `RCSPitchUp` | up | `RCSUp` |
| `Numpad 8` | nose down | `RCSPitchDown` | down | `RCSDown` |
| `Numpad 1` | nose left | `RCSYawLeft` | left | `RCSLeft` |
| `Numpad 3` | nose right | `RCSYawRight` | right | `RCSRight` |
| `Numpad 4` | roll left | `RCSBankLeft` | – | |
| `Numpad 6` | roll right | `RCSBankRight` | forward | `RCSForward` |
| `Numpad 9` | – | | back | `RCSBack` |

The same keys with `Ctrl` use a tenth of the force. Their names have `LP`, for *low power*, in
front: `LPRCSPitchUp` and so on.

## Autopilots

| Key | What it does | Name |
|---|---|---|
| `Numpad 5` | stop turning | `NMKillrot` |
| `[` | prograde | `NMPrograde` |
| `]` | retrograde | `NMRetrograde` |
| `;` | normal | `NMNormal` |
| `'` | antinormal | `NMAntinormal` |
| `L` | level with the horizon | `NMHLevel` |
| `A` | hold altitude | `NMHoldAltitude` |

## Air and ground

| Key | What it does | Name |
|---|---|---|
| `Delete` | trim: nose up | `IncElevatorTrim` |
| `Insert` | trim: nose down | `DecElevatorTrim` |
| `Alt`+`Numpad /` | control surfaces on or off | `ControlSurfaces` (new) |
| `,` | left wheel brake | `WheelbrakeLeft` |
| `.` | right wheel brake | `WheelbrakeRight` |

## Docking, HUD and MFDs

| Key | What it does | Name |
|---|---|---|
| `Ctrl`+`D` | undock | `Undock` |
| `H` | next mode of the head-up display | `HUDMode` |
| `Ctrl`+`H` | head-up display on or off | `HUD` |
| `Alt`+`H` | its color | `HUDColour` |
| `Ctrl`+`R` | orbit mode: another reference body; docking mode: the next receiver | `HUDReference` |
| `Ctrl`+`Alt`+`R` | docking mode: the name of a target | `HUDTarget` |

The multifunction displays are operated with `Shift`: the left `Shift` key for the left screen, the
right one for the right screen.

| Key | What it does |
|---|---|
| `Shift`+`Esc` | screen on or off |
| `Shift`+`F1` | the list of modes; press again for the next page |
| `Shift`+`F2` | the next page of buttons |
| `Shift`+`` ` `` | what the buttons do |
| `Shift` with a letter | in the list of modes: choose a mode; otherwise: a function of the mode |

The letters for each mode are in Chapters 14 to 20.

## Cameras

| Key | What it does | Name |
|---|---|---|
| `F1` | cockpit or outside | `ToggleCamInternal` |
| `F2` | next way of following, outside | `ToggleTrackMode` |
| `Z`, `X` | narrower, wider | `DecFOV`, `IncFOV` |
| `Ctrl`+`Z`, `Ctrl`+`X` | the same in steps of ten degrees | `StepDecFOV`, `StepIncFOV` |
| `PgDn` | outside: closer; on the ground: lower | `TrackCamAdvance` |
| `PgUp` | outside: farther; on the ground: higher | `TrackCamRetreat` |
| `Ctrl` with an arrow | outside: around the target (here also without `Ctrl`); on the ground: walk | `TrackCamRotateLeft`, `...Right`, `...Up`, `...Down` |
| arrows | on the ground: turn the camera | `GroundCamTiltLeft`, `...Right`, `...Up`, `...Down` |

## In the cockpit

| Key | What it does | Name |
|---|---|---|
| `F8` | next kind of cockpit | `TogglePanelMode` |
| `Alt` with an arrow | turn your head (in the glass cockpit also without `Alt`) | `CockpitCamRotateLeft`, `...Right`, `...Up`, `...Down` |
| `Home` | look straight ahead | `CockpitResetCam` |
| arrows | move the 2D panel | `PanelShiftLeft`, `...Right`, `...Up`, `...Down` |
| `Ctrl` with an arrow | neighboring panel or seat | `PanelSwitchLeft`, `...Right`, `...Up`, `...Down` |
| `Ctrl`+`Alt`+`↑`, `←`, `→` | lean forward, left, right | `CockpitCamLeanForward`, `...Left`, `...Right` |
| `Ctrl`+`Alt`+`↓` | sit straight | `CockpitCamDontLean` |

The arrow keys do something different on the ground, outside and in the cockpit. They have a name
for each, so you can also give them different keys for each.

## Time, program and dialogs

| Key | What it does | Name |
|---|---|---|
| `T` | time ten times faster | `IncSimSpeed` |
| `R` | time ten times slower | `DecSimSpeed` |
| `Ctrl`+`P` | pause | `Pause` |
| `Ctrl`+`S` | save quickly | `Quicksave` |
| `Ctrl`+`C` | start or stop recording; stop a playback | `ToggleRecPlay` |
| `Ctrl`+`Q` | end the flight | `Quit` |
| `F3` | the list of the ships | `DlgSelectVessel` |
| `Ctrl`+`F3` | back to the ship before | `SelectPrevVessel` |
| `F4` | the menu | `MainMenu` |
| `F6` | settings | `DlgOptions` |
| `F9` | planetarium: lines and names in the sky | `TogglePlanetarium` |
| `Alt`+`F9` | names on the surface | `ToggleSurfaceLabels` |
| `Alt`+`F1` | the list of the keys | `DlgHelp` |
| `Ctrl`+`F1` | the camera | `DlgCamera` |
| `Ctrl`+`F2` | the time and the date | `DlgSimspeed` |
| `Ctrl`+`F4` | additional functions, with the scenario editor | `DlgCustomCmd` |
| `Ctrl`+`F5` | recorder | `DlgRecorder` |
| `Ctrl`+`F9` | visual helpers | `DlgVisualHelpers` |
| `Ctrl`+`I` | information about ships, bases, planets | `DlgInfo` |
| `Ctrl`+`M` | map | `DlgMap` |
| `Ctrl`+`Space` | the controls of the ship: doors, lamps, autopilots | `ShipControls` (new) |
| `Ctrl`+`PrtSc` | save a picture or a film | `DlgCapture` |

A key that opens a window also closes it. `Esc` closes the window that was opened last. While you
type into a field, the keys do not fly the ship.

**In a pause** the keys for cameras, dialogs, saving and the pause itself work. All that fly the
ship, and `T` and `R`, wait until time goes on.

## Keys of the ships

Each ship may have its own keys. They have names, too, so that you can change them. In the original
they are fixed.

### Delta-glider

| Key | What it does | Name |
|---|---|---|
| `G` | landing gear | `Gear` |
| `B`, `Ctrl`+`B` | airbrake out, in; half each time | `AirBrakeOpen`, `AirBrakeClose` |
| `K` | nose cone, over the docking port | `NoseCone` |
| `O`, `Ctrl`+`O` | outer, inner airlock | `OuterAirlock`, `InnerAirlock` |
| `U` | hatch in the roof | `TopHatch` |
| `D` | radiator | `Radiator` |
| `Ctrl`+`K` | doors of the retro engines (new) | `RetroDoors` |
| `Alt`+`K` | ladder; the nose cone has to be open (new) | `Ladder` |
| `Ctrl`+`L` | beacons (new) | `Beacons` |
| `Alt`+`L` | the next search light: docking, landing, none (new) | `SearchLight` |
| `Ctrl`+`Space` | a window with all of these | `ShipControls` |
| `Alt`+`Numpad +`, `Alt`+`Numpad -` | ramjets, in the version that has them | `IncScramThrust`, `DecScramThrust` |

### Shuttle-A

| Key | What it does | Name |
|---|---|---|
| `G` | landing gear | `Gear` |
| `K` | docking port | `NoseCone` |
| `O`, `Ctrl`+`O` | outer, inner airlock | `OuterAirlock`, `InnerAirlock` |
| `Ctrl`+`Numpad 0`, `Ctrl`+`Numpad .` | thrust of the engine pods | `IncPodThrust`, `DecPodThrust` |
| `Alt`+`Numpad 0`, `Alt`+`Numpad .` | turn the engine pods ahead, back (new) | `PodsAhead`, `PodsBack` |
| `Alt`+`C` | safety of the clamps for the cargo (new) | `ArmClamps` |
| `Alt`+`1` to `Alt`+`6` | open or close a clamp (new) | `Clamp1` to `Clamp6` |

### Atlantis

| Key | What it does | Name |
|---|---|---|
| `J` | drop the boosters, then the tank, then the load in the bay | `Jettison` |
| `G` | landing gear | `Gear` |
| `K` | doors of the cargo bay | `CargoDoors` |
| `Ctrl`+`B` | speedbrake | `Speedbrake` |
| `Ctrl`+`U` | antenna in the cargo bay | `Antenna` |
| `Ctrl`+`Space` | a window with the doors, the lamps and the robot arm | `ShipControls` |
| `8`, `9` | the arm: grab or release a satellite; fold it | `Grapple`, `FoldArm` |
| `E` | an astronaut leaves the ship, or comes back from the port | `Walk` |

### Hubble Space Telescope

| Key | What it does | Name |
|---|---|---|
| `Ctrl`+`1` | antennas | `Device1` |
| `Ctrl`+`2` | cover of the telescope | `Device2` |
| `Ctrl`+`3` | solar panels | `Device3` |

The keys `Ctrl`+`1` to `Ctrl`+`9` are free for the doors and other moving parts of ships that people
add (Appendix C).

Chapter 26 presents the ships.

## Mouse

| Action | What it does |
|---|---|
| left button | operate switches, buttons, dialogs; elsewhere like the right button |
| right button, held | turn the camera |
| wheel | outside: distance |
| `Ctrl` with the wheel | size of the 2D panel |

## Joystick

| Movement | What it does |
|---|---|
| back, forward | nose up, down |
| left, right | roll |
| twist or pedals | nose left, right |
| throttle | main engines |
| hat | look around, or turn the camera |

## On a Mac

| In this manual | On a Mac |
|---|---|
| `Ctrl` | `control`, not `command` |
| `Alt` | `option` |
| `F1` ... `F12` | with `fn`, unless the settings of the keyboard use them as function keys |
| `Home` | `fn`+`←` |
| `PgUp`, `PgDn` | `fn`+`↑`, `fn`+`↓` |
| `Delete` (trim) | `fn`+`delete`; the plain `delete` key is a different one, called `BACK` |
| `Insert` (trim) | does not exist on Apple's keyboards; assign `DecElevatorTrim` to another key |
| `PrtSc` | does not exist either; `Shift`+`Cmd`+`3` saves a picture of the screen |
| numeric keypad | see Chapter 10, *Without a numeric keypad* |

macOS keeps some combinations for itself, and the simulator never sees them:

- **`control` with the arrow keys** switches between desktops. Here it turns the camera.
- **`control` with `F1` to `F8`** moves the keyboard focus to the menu bar, the Dock and other
  places. Here it opens dialogs.

To free them, open *System Settings*, *Keyboard*, *Keyboard Shortcuts*, and switch off the ones that
you do not need, under *Mission Control* and *Keyboard*. The menu bar of the simulator (`F4`)
reaches all dialogs as well.

If your keyboard has no keypad, use the compact layout with the space bar (Chapter 10). The
shortcuts are those with `Ctrl`, as on the other systems, and not with `Cmd`.

## Names of the keys

For `keymap.cfg`. Names of letters, digits and function keys are the obvious ones: `A`, `7`, `F5`.

| Group | Names |
|---|---|
| Keypad | `NUMPAD0` to `NUMPAD9`, `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `DECIMAL`, `NUMPADENTER` |
| Moving about | `UP`, `DOWN`, `LEFT`, `RIGHT`, `HOME`, `END`, `PGUP`, `PGDOWN`, `INSERT`, `DELETE` |
| Punctuation | `MINUS`, `EQUALS`, `LBRACKET`, `RBRACKET`, `SEMICOLON`, `APOSTROPHE`, `GRAVE`, `BACKSLASH`, `COMMA`, `PERIOD`, `SLASH` |
| Others | `ESC`, `TAB`, `BACK`, `RETURN`, `SPACE`, `CAPITAL`, `NUMLOCK`, `SCROLL`, `SYSRQ` (`PrtSc`), `OEM_102` (the extra key next to the left `Shift` in Europe) |
| Held keys | `SHIFT`, `CTRL`, `ALT`; the original can ask for one side with `LSHIFT`, `RSHIFT` and so on, and here either side counts |

The names on the left of the `=` must be written as in the tables above.
