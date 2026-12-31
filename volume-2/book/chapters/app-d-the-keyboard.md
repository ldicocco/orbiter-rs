# Appendix D · The Keyboard

These are the actions of the original with their default keys, from `Src/Orbiter/Keymap.cpp`. The
port has them all, and some more for the doors and arms of the ships. The table for pilots, with all
explanations, is in the User Manual, Appendix A. `Num` means a key of the numeric pad.

## How it works

The original separates *logical* keys, which are actions like `RCSPitchUp`, from the physical ones.
There are 105 logical keys and 95 physical ones, and the file `keymap.cfg` connects them, one line
for each action:

```text
RCSPitchUp = NUMPAD2
LPRCSPitchUp = NUMPAD2 CTRL
HUDTarget = R CTRL ALT
```

- The modifiers are `SHIFT`, `CTRL` and `ALT`, and with a letter in front only the left or the right
  key: `LSHIFT`, `RCTRL`.
- The keys are *places*, not letters. On a German keyboard the action on `Z` is on the key with the
  Y. Bevy's `KeyCode` works the same way. The names, here and in the port, are those of an American
  keyboard.
- Some actions work as long as the key is held, others once when it is pressed. In the original they
  are asked in different functions of `Orbiter.cpp` (`KbdInputImmediate_…` and
  `KbdInputBuffered_…`). In the port the kind is part of the action.
- The same key may have several actions, if only one of them can be meant at a time: the arrows move
  the panel, the camera on the ground, or nothing.
- MFD keys are not in the file. They are the left or right Shift key and a letter (Appendix C).
- A module gets every key before or after the simulator, depending on the function. The keys for
  landing gear, doors and so on belong to the ships.

## Engines

![The numeric pad in its two modes. The key with the slash changes between them.](../images/appd-pad.svg)

| Action | Key | Kind |
|---|---|---|
| main engine more, less | `Ctrl`+`Num +`, `Ctrl`+`Num −` | held |
| main engine full while held | `Num +` | held |
| retro engine full while held | `Num −` | held |
| main and retro off | `Num ∗` | held |
| hover engine more, less | `Num 0`, `Num .` | held |
| thruster mode: turn or move | `Num /` | pressed |
| thrusters off and on | `Ctrl`+`Num /` | pressed |

| Pad key | Turning | Moving |
|---|---|---|
| `Num 2`, `Num 8` | nose up, nose down | up, down |
| `Num 1`, `Num 3` | nose left, nose right | left, right |
| `Num 4`, `Num 6` | bank left, bank right | (none), forward |
| `Num 9` | | back |

With `Ctrl` the same keys push with a tenth of the force. The engine lever moves by 20 percent of
its way per second of simulated time.

## Autopilots and ship

| Action | Key |
|---|---|
| stop the rotation | `Num 5` |
| prograde, retrograde | `[`, `]` |
| normal, antinormal | `;`, `'` |
| level with the horizon | `L` |
| hold the altitude | `A` |
| undock | `Ctrl`+`D` |
| elevator trim up, down | `Delete`, `Insert` |
| wheel brakes left, right | `,` and `.` (held) |

Pressing the key of an active autopilot switches it off.

## Instruments, time and view

| Action | Key |
|---|---|
| HUD on and off, next mode, color | `Ctrl`+`H`, `H`, `Alt`+`H` |
| HUD reference, target | `Ctrl`+`R`, `Ctrl`+`Alt`+`R` |
| time faster, slower | `T`, `R` |
| pause | `Ctrl`+`P` |
| field of view wider, narrower | `X`, `Z` (held), in steps with `Ctrl` |
| inside, outside | `F1` |
| next kind of outside camera | `F2` |
| next kind of cockpit | `F8` |
| look around in the cockpit | `Alt`+arrows, back with `Home` |
| lean left, right, forward, back to normal | `Ctrl`+`Alt`+arrows |
| move the panel, change to the next | arrows, `Ctrl`+arrows |
| outside camera around the target | `Ctrl`+arrows |
| outside camera nearer, farther | `Page Down`, `Page Up` |
| camera on the ground: tilt | arrows |
| planetarium, labels on the ground | `F9`, `Alt`+`F9` |

## Program

| Action | Key |
|---|---|
| choose a ship, previous ship | `F3`, `Ctrl`+`F3` |
| main menu, options | `F4`, `F6` |
| help, camera, time, ship commands | `Alt`+`F1`, `Ctrl`+`F1`, `Ctrl`+`F2`, `Ctrl`+`F4` |
| visual helpers, recorder | `Ctrl`+`F9`, `Ctrl`+`F5` |
| object information, map | `Ctrl`+`I`, `Ctrl`+`M` |
| record or play | `Ctrl`+`C` |
| save now, quit | `Ctrl`+`S`, `Ctrl`+`Q` |
| picture of the screen | `Ctrl`+`Print` |

## What has to change

The defaults are from 2000 and for a big keyboard under Windows. Three things do not fit any more:

- **macOS** takes `Ctrl` with the arrows to switch between desktops, uses the F keys for brightness
  and sound, and has `Cmd` where Windows has `Ctrl`. The port keeps `Ctrl` for flying, and from
  outside the arrow keys turn the camera without it. The shortcuts of the program are those with
  `Ctrl` on all systems.
- **Two actions on one key.** `Ctrl`+`C` starts the recorder, and in the original a vessel also uses
  it to ask for the clearance to land. In the port it only starts and stops the recorder.
- **No numeric pad.** Most portable computers have none, and the pad is where the ship is flown.

## The compact layout

Laptops of the 1990s had a pad hidden under the right hand, and its keys lie nearly like the real
ones. The port uses the same place. The pad is active while the left thumb holds the **space bar**.
A short tap on the space bar locks it, and another one releases it.

![The pad for keyboards that have none. While the space bar is held, the colored keys are the pad.](../images/appd-compact.svg)

| Pad | Compact | Pad | Compact |
|---|---|---|---|
| `Num 7` `8` `9` | `7` `8` `9` | `Num +` | `;` |
| `Num 4` `5` `6` | `U` `I` `O` | `Num −` | `P` |
| `Num 1` `2` `3` | `J` `K` `L` | `Num ∗` | `0` |
| `Num 0` | `M` | `Num /` | `/` |
| `Num .` | `.` | | |

`Ctrl` has the same meaning as with the pad.

A layout without a switch would be one key less to hold, but it does not work. The block has the
keys of the autopilots, and the Delta-glider uses `U`, `O` and `K` for its doors. Other ships use
others, and we do not know which. The original gives the space bar a meaning only together with
`Ctrl`.

Not every keyboard reports four keys at once. If a combination does not arrive, lock the pad with a
tap, and you need one key less.

## In the port

Chapter 5 explains the code. The keys come into the program in `orbiter-view`, in the module `pad`,
which exchanges the letters if the space bar says so, and in the module `input`, which has the
keymap. The simulation sees only what the hands of a pilot do:

```rust
/// Something that a pilot does with a hand, as long as it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    /// Fires a group of thrusters.
    Fire(Group),
    /// Moves a lever up.
    Raise(Lever),
    /// Moves a lever down.
    Lower(Lever),
    /// Puts the levers of the main and the retro engines to zero.
    Cut,
    /// Pulls the brake of a wheel.
    Brake(Wheel),
    /// Puts the lever of the main engines where that of a joystick is.
    Throttle,
}

/// The wheels that have a brake.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "the names say it")]
pub enum Wheel {
    Left,
    Right,
}

/// The levers in the cockpit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lever {
    /// One lever for two groups of engines: the main engines in front of the middle, and
    /// the retro engines behind it.
    Main,
    /// The engines that carry the ship.
    Hover,
    /// The wheel that trims the elevator.
    Trim,
    /// The engines that breathe. C++: `ScramSubsystem::clbkConsumeDirectKey`.
    Ramjet,
    /// The engines that turn. C++: `ShuttleA::clbkConsumeDirectKey`.
    Pods,
    /// The angle of one of them, or of all: up is ahead.
    Tilt(Option<usize>),
    /// A joint of the arm of a shuttle. C++: `RMSDialog::OnDraw`.
    Joint(Joint),
}

/// The pilot of a ship. A ship without this component listens to nobody.
#[derive(Component, Clone, Debug, Default, PartialEq)]
#[require(SmallThrusters)]
pub struct Pilot {
    /// What the hands do during the next step, and how much, from 0 to 1.
    hands: Vec<(Control, f64)>,
}

impl Pilot {
    /// Does something during the next step, with a strength from 0 to 1.
    pub fn hold(&mut self, control: Control, strength: f64) {
        self.hands.push((control, strength.clamp(0.0, 1.0)));
    }

    /// Where the hands hold the stick for the next step: the nose up, to the left, and
    /// the right wing down, each from −1 to 1. A module that steers in its own way asks
    /// for this at the moment [`Steer`](crate::modules::Moment::Steer).
    pub fn stick(&self) -> DVec3 {
        let ways = self.hands.iter().map(|&(control, strength)| match control {
            Control::Fire(Group::PitchUp) => DVec3::X * strength,
            Control::Fire(Group::PitchDown) => DVec3::NEG_X * strength,
            Control::Fire(Group::YawLeft) => DVec3::Y * strength,
            Control::Fire(Group::YawRight) => DVec3::NEG_Y * strength,
            Control::Fire(Group::BankRight) => DVec3::Z * strength,
            Control::Fire(Group::BankLeft) => DVec3::NEG_Z * strength,
            _ => DVec3::ZERO,
        });
        ways.sum::<DVec3>().clamp(DVec3::NEG_ONE, DVec3::ONE)
    }

    /// Takes the hands off everything.
    pub fn let_go(&mut self) {
        self.hands.clear();
    }
}
```

`cargo run --release -- --keys` prints all actions that the port knows, with their keys. If you save
the lines as `keymap.cfg` in the folder with the original's files or in that of your settings
(Volume 4, Appendix C), you can change them there.
