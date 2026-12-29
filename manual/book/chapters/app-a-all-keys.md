# Appendix A · All Keys

> [!NOTE]
> **Status.** Most of these keys work today. The section "What does not work yet" at the end lists
> the others. They are those of Orbiter and arrive with the functions that they belong to.

These are the normal settings. Most of them can be changed, as Chapter 10 explains. The names in the right column
are the ones to use in the file `keymap.cfg`. Where there is a dash, the key is fixed.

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

Press `Ctrl` in addition while you hold `Numpad +` or `Numpad -`, and let go of both: the thrust stays.

## Turning and moving

`Numpad /` changes between the two modes (name `RCSMode`), and `Ctrl`+`Numpad /` switches the thrusters off and on
(`RCSEnable`).

| Key | Turning (`ROT`) | Name | Moving (`LIN`) | Name |
|---|---|---|---|---|
| `Numpad 2` | nose up | `RCSPitchUp` | up | `RCSUp` |
| `Numpad 8` | nose down | `RCSPitchDown` | down | `RCSDown` |
| `Numpad 1` | nose left | `RCSYawLeft` | left | `RCSLeft` |
| `Numpad 3` | nose right | `RCSYawRight` | right | `RCSRight` |
| `Numpad 4` | roll left | `RCSBankLeft` | – | |
| `Numpad 6` | roll right | `RCSBankRight` | forward | `RCSForward` |
| `Numpad 9` | – | | back | `RCSBack` |

The same keys with `Ctrl` use a tenth of the force. Their names have `LP`, for *low power*, in front:
`LPRCSPitchUp` and so on.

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
| `Alt`+`Numpad /` | control surfaces on or off | – |
| `,` | left wheel brake | `WheelbrakeLeft` |
| `.` | right wheel brake | `WheelbrakeRight` |

## Docking, HUD and MFDs

| Key | What it does | Name |
|---|---|---|
| `Ctrl`+`D` | undock | `Undock` |
| `H` | next mode of the head-up display | `HUDMode` |
| `Ctrl`+`H` | head-up display on or off | `HUD` |
| `Alt`+`H` | its color | `HUDColour` |
| `Ctrl`+`R` | its reference body, or the docking port | `HUDReference` |
| `Ctrl`+`Alt`+`R` | its target for docking | `HUDTarget` |

The multifunction displays are operated with `Shift`: the left `Shift` key for the left screen, the right one for the right
screen.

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
| `Alt` with an arrow | turn your head | `CockpitCamRotateLeft`, `...Right`, `...Up`, `...Down` |
| `Home` | look straight ahead | `CockpitResetCam` |
| arrows | move the 2D panel | `PanelShiftLeft`, `...Right`, `...Up`, `...Down` |
| `Ctrl` with an arrow | neighboring panel or seat | `PanelSwitchLeft`, `...Right`, `...Up`, `...Down` |
| `Ctrl`+`Alt`+`↑`, `←`, `→` | lean forward, left, right | `CockpitCamLeanForward`, `...Left`, `...Right` |
| `Ctrl`+`Alt`+`↓` | sit straight | `CockpitCamDontLean` |

The arrow keys do something different on the ground, outside and in the cockpit. They have a name for each,
so you can also give them different keys for each.

## Time, program and dialogs

| Key | What it does | Name |
|---|---|---|
| `T` | time ten times faster | `IncSimSpeed` |
| `R` | time ten times slower | `DecSimSpeed` |
| `Ctrl`+`P` | pause | `Pause` |
| `Ctrl`+`S` | save quickly | `Quicksave` |
| `Ctrl`+`C` | start or stop recording; stop a playback | `ToggleRecPlay` |
| `Ctrl`+`Q` | end the flight | `Quit` |
| `F3` | choose a ship | `DlgSelectVessel` |
| `Ctrl`+`F3` | back to the ship before | `SelectPrevVessel` |
| `F4` | menu bar | `MainMenu` |
| `F6` | options | `DlgOptions` |
| `F9` | planetarium: lines and names in the sky | `TogglePlanetarium` |
| `Alt`+`F9` | names on the surface | `ToggleSurfaceLabels` |
| `Alt`+`F1` | help | `DlgHelp` |
| `Ctrl`+`F1` | camera dialog | `DlgCamera` |
| `Ctrl`+`F2` | time dialog | `DlgSimspeed` |
| `Ctrl`+`F4` | additional functions | `DlgCustomCmd` |
| `Ctrl`+`F5` | recorder | `DlgRecorder` |
| `Ctrl`+`F9` | visual helpers | `DlgVisualHelpers` |
| `Ctrl`+`I` | information about ships, bases, planets | `DlgInfo` |
| `Ctrl`+`M` | map | `DlgMap` |
| `Ctrl`+`PrtSc` | save a picture or a film | `DlgCapture` |

In lists, the arrow keys choose, `Enter` accepts and `Esc` closes. `→` opens a list inside the list.

**In a pause** the keys for cameras, dialogs, saving and the pause itself work. All that fly the ship, and `T` and `R`, wait until
time goes on.

## Keys of the ships

Each ship may have its own keys, and they are fixed. A ship looks at a key first. What it does not
use goes on to the general functions.

### Delta-glider

| Key | What it does |
|---|---|
| `G` | landing gear |
| `B`, `Ctrl`+`B` | airbrake out, in; half each time |
| `K` | nose cone, over the docking port |
| `O`, `Ctrl`+`O` | outer, inner airlock |
| `U` | hatch in the roof |
| `D` | radiator |
| `Ctrl`+`Space` | dialog with all of these |
| `Alt`+`Numpad +`, `Alt`+`Numpad -` | scramjets, in the version that has them |

### Shuttle-A

| Key | What it does |
|---|---|
| `G` | landing gear |
| `K` | docking port |
| `O`, `Ctrl`+`O` | outer, inner airlock |
| `Ctrl`+`Numpad 0`, `Ctrl`+`Numpad .` | thrust of the engine pods |

### Atlantis

| Key | What it does |
|---|---|
| `J` | drop the boosters, then the tank |
| `G` | landing gear |
| `K` | doors of the cargo bay |
| `Ctrl`+`B` | speedbrake |
| `Ctrl`+`U` | antenna in the cargo bay |
| `Ctrl`+`Space` | dialog for the robot arm |
| `8`, `9` | the arm: grab or release a satellite; move back to its rest position |
| `E` | an astronaut leaves the ship |

### Hubble Space Telescope

| Key | What it does |
|---|---|
| `Ctrl`+`1` | antennas |
| `Ctrl`+`2` | cover of the telescope |
| `Ctrl`+`3` | solar panels |

Chapter 26 presents the ships.

## Mouse

| Action | What it does |
|---|---|
| left button | operate switches, buttons, dialogs |
| right button, held | turn the camera |
| wheel | outside: distance; in the cockpit: field of view |
| `Ctrl` with the wheel | size of the 2D panel |

## Joystick

| Movement | What it does |
|---|---|
| back, forward | nose up, down |
| left, right | roll; with button 2 held: nose left, right |
| twist or pedals | nose left, right |
| throttle | main engines |
| hat | look around, or turn the camera |
| hat with button 2 | move the 2D panel, or turn the camera on the ground |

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
- **`control` with `F1` to `F8`** moves the keyboard focus to the menu bar, the Dock and other places. Here it opens dialogs.

To free them, open *System Settings*, *Keyboard*, *Keyboard Shortcuts*, and switch off the ones that you do not need, under *Mission
Control* and *Keyboard*. The menu bar of the simulator (`F4`) reaches all dialogs as well.

If your keyboard has no keypad, use the compact layout with the space bar (Chapter 10). It is
planned that the usual shortcuts with `Cmd` work in addition to those with `Ctrl`.

## Names of the keys

For `keymap.cfg`. Names of letters, digits and function keys are the obvious ones: `A`, `7`, `F5`.

| Group | Names |
|---|---|
| Keypad | `NUMPAD0` to `NUMPAD9`, `ADD`, `SUBTRACT`, `MULTIPLY`, `DIVIDE`, `DECIMAL`, `NUMPADENTER` |
| Moving about | `UP`, `DOWN`, `LEFT`, `RIGHT`, `HOME`, `END`, `PGUP`, `PGDOWN`, `INSERT`, `DELETE` |
| Punctuation | `MINUS`, `EQUALS`, `LBRACKET`, `RBRACKET`, `SEMICOLON`, `APOSTROPHE`, `GRAVE`, `BACKSLASH`, `COMMA`, `PERIOD`, `SLASH` |
| Others | `ESC`, `TAB`, `BACK`, `RETURN`, `SPACE`, `CAPITAL`, `NUMLOCK`, `SCROLL`, `SYSRQ` (`PrtSc`), `OEM_102` (the extra key next to the left `Shift` in Europe) |
| Held keys | `SHIFT`, `CTRL`, `ALT`; one side only: `LSHIFT`, `RSHIFT`, `LCTRL`, `RCTRL`, `LALT`, `RALT` |

The names on the left of the `=` must be written as in the tables above.

## What does not work yet

| Keys | They wait for |
|---|---|
| `O`, `U` and `D` of the Delta-glider, and `Ctrl`+`Space` | its airlocks, hatch and radiator, and the dialog for them (M5) |
| the keys of Shuttle-A, Atlantis and the Hubble Telescope | these ships (M5) |
| `Alt`+`Numpad +`, `Alt`+`Numpad -` | the scramjets of the DG-S (M5) |
| `F8`, the arrows that move a panel or change the seat, `Ctrl`+`Alt` with an arrow | panels and virtual cockpits (M5) |
| `Ctrl`+`Alt`+`R` | a field for typing names (M5) |
| `Ctrl`+`S`, `Ctrl`+`C`, `Ctrl`+`Q` | saving, recording and the launchpad (M5); until then, close the window to end the flight |
| `F4`, `F6`, `Alt`+`F9`, and all other keys for dialogs | the menu and its dialogs (M5) |
| the joystick | M5 |

Two keys do something simpler than in the original. `F3` goes to the next ship, without a dialog,
and `Ctrl`+`F3` to the ship before. `Ctrl`+`R` changes only the receiver of the docking mode.
