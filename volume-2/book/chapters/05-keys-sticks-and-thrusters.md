# Chapter 5 · Keys, Sticks and Thrusters

A ShuttlePB has fourteen small thrusters, and you have two hands. When you press "nose up", four of
them must fire, two at the front that push up and two at the back that push down. Press "up", and it
is a different four. Somewhere between the key and the nozzle, somebody has to know this.

In Chapter 3 the simulator learned to fire a group of thrusters. In this chapter we put a pilot in
front of it. The way from a finger to a force is short, but it has several stations, and each of
them should know as little as possible about the others.

**In this chapter you will learn:**

- how a group of thrusters turns a ship, or moves it
- the difference between a lever that stays and a key that is held
- why the simulation must not know about keys
- how to read the original's key files
- how to fly on a keyboard without a numeric pad

## Turning and moving

![Six of the twelve groups of small thrusters on the ShuttlePB. The arrows show the force on the ship.](../images/ch05-thrusters.svg)

Look at the arrows for "nose up". The two in front push up, and the two behind push down. The forces
cancel, and the torques add up. For "up", all four push in the same direction, and now it is the
torques that cancel. The same eight thrusters do both, and "nose down", "down" and the two banks as
well.

The program of this chapter lets each group of the ShuttlePB fire with full thrust and adds up its
forces and torques:

```text
group       thrusters         force, N         torque, N m
main                1    [0, 0, 30000]           [0, 0, 0]
hover               1    [0, 15000, 0]           [0, 0, 0]
nose up             4        [0, 0, 0]        [2400, 0, 0]
nose down           4        [0, 0, 0]       [-2400, 0, 0]
bank left           4        [0, 0, 0]        [0, 0, -800]
bank right          4        [0, 0, 0]         [0, 0, 800]
up                  4      [0, 800, 0]           [0, 0, 0]
down                4     [0, -800, 0]           [0, 0, 0]
nose left           2        [0, 0, 0]        [0, 1200, 0]
nose right          2        [0, 0, 0]       [0, -1200, 0]
left                2     [-400, 0, 0]           [0, 0, 0]
right               2      [400, 0, 0]           [0, 0, 0]
forward             1      [0, 0, 200]           [0, 0, 0]
back                1     [0, 0, -200]           [0, 0, 0]
```

Every line has a zero in one of the two columns. This is what makes a ship easy to fly: a hand on
the stick does one thing at a time.

The numbers also say how the ship will feel. To raise the nose, four thrusters of 200 newtons push
with an arm of 3 meters, which makes 2400 newton meters. A full ShuttlePB has a moment of inertia of
$1250 \cdot 2.28 = 2850$ kg m² about this axis, so in one second it gets a spin of 48 degrees per
second. That is a lot. If you hold the key for a second, the ship makes a full turn every seven and
a half seconds from then on, until somebody stops it. Beginners always press too long. In space, a
tap is a command, and it has to be taken back with an equal tap to the other side.

## Two kinds of commands

There are two ways to tell an engine what to do.

A **lever** stays where you put it. You raise the main lever a little, take your hand away, and the
engine burns on. This is right for long burns.

A **key** counts as long as you hold it. When you let go, the engine stops. This is right for short
pushes, and for everything that must not be forgotten.

The simulator has both, in the two fields of the `Throttle` from Chapter 3. The level of an engine
is the lever plus the key, and never more than 1:

![The level of the main engine. A lever is moved and stays. A key gives full thrust as long as it is held.](../images/ch05-levers.svg)

The main engines can be commanded in both ways: `Ctrl` with `+` moves the lever, and `+` alone is
full thrust. The small thrusters have no lever. If a small thruster could stay on, the ship would
spin faster and faster while you look out of the window.

Now, what can a pilot do with the hands? We write it down:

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

There are only a few kinds of things. You can fire a group, raise a lever, lower it, or cut the main
engines at once. (The brakes of the wheels and the trim have their use in Volume 3. The last four
levers belong to ships of Volume 4, and `Throttle` to joysticks, which come there, too.) `Pilot` is
a component of the ship. Before each step, somebody notes in it what the hands do, and how strongly.

Notice what is *not* there. The word "key" does not appear in the code. This module belongs to
`orbiter-sim`, which runs without a window. A test can be a pilot, or a script, a joystick, or
somebody on the other side of a network. The simulation cannot tell the difference, and this is a
promise that we will use often: in the last chapter of this volume, a program flies a whole mission.

## One key, two meanings

The numeric pad has not enough keys for twelve groups. So the original gives the small thrusters a
mode. In one mode the keys turn the ship, and in the other they move it, and `Num /` changes between
them:

```rust
/// What the small thrusters are for at the moment. C++: `Vessel::attmode`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SmallThrusters {
    /// They do not work.
    Off,
    /// They turn the ship.
    #[default]
    Turn,
    /// They move the ship.
    Move,
}

impl SmallThrusters {
    /// Whether a pilot can fire a group in this mode. C++: `ApplyUserAttitudeControls`.
    fn allow(self, group: Group) -> bool {
        match self {
            Self::Off => !group.turns() && !group.moves(),
            Self::Turn => !group.moves(),
            Self::Move => !group.turns(),
        }
    }

    /// From turning to moving, or back. C++: `Vessel::ToggleAttMode`.
    pub fn change(&mut self) {
        *self = match self {
            Self::Off => Self::Off,
            Self::Turn => Self::Move,
            Self::Move => Self::Turn,
        };
    }

    /// Off, or on again.
    pub fn switch(&mut self) {
        *self = match self {
            Self::Off => Self::Turn,
            Self::Turn | Self::Move => Self::Off,
        };
    }

    /// Reads the notes of a ship.
    pub fn read(notes: &Notes) -> Result<Self, Mistake> {
        let mode = notes.read("RCSMODE", |line| line.number())?;
        Ok(match mode {
            Some(0.0) => Self::Off,
            Some(2.0) => Self::Move,
            _ => Self::Turn,
        })
    }

    /// Writes into the notes what has changed.
    pub fn write(self, notes: &mut Notes) {
        match self {
            Self::Off => notes.set("RCSMODE", 0),
            Self::Turn => notes.remove("RCSMODE"),
            Self::Move => notes.set("RCSMODE", 2),
        }
    }
}
```

The key `Num 2` asks for both, "nose up" and "up". The mode decides which wish is heard:

```rust
for mode in [
    SmallThrusters::Turn,
    SmallThrusters::Move,
    SmallThrusters::Off,
] {
    world.entity_mut(ship).insert((mode, Attitude::default()));
    for _ in 0..50 {
        let mut pilot = world.get_mut::<Pilot>(ship).ok_or("a pilot")?;
        // On the keyboard, one key asks for both.
        pilot.hold(Control::Fire(Group::PitchUp), 1.0);
        pilot.hold(Control::Fire(Group::Up), 1.0);
        advance(world, 0.02);
    }
    let LastPush(push) = world.resource::<LastPush>();
    let mode = format!("{mode:?}");
    println!(
        "  {mode:<6}{:>5} N up{:>6} N m",
        push.force.y, push.torque.x
    );
}
```

```text
the key for nose up, held for a second in each mode
  Turn      0 N up  2400 N m
  Move    800 N up     0 N m
  Off       0 N up     0 N m
```

The numbers in the table are those of the `Push` during the last step, of which the program keeps a
copy. The main engines do not care about the mode. The scenario files store it as `RCSMODE`, where
RCS stands for *reaction control system*, the usual name for all small thrusters of a ship together.

## The ship obeys

Now the ship has to do what its pilot wants:

```rust
/// A ship with a pilot, and what the hands can reach.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct Flown {
    ship: Entity,
    pilot: &'static mut Pilot,
    small: &'static SmallThrusters,
    rudders: Option<&'static mut Rudders>,
    brakes: Option<&'static mut Brakes>,
    pods: Option<(&'static Pods, &'static mut AnimationStates)>,
    shuttle: Option<&'static mut Shuttle>,
    arm: Option<&'static mut Arm>,
    is_playing: Has<Playing>,
}

impl FlownItem<'_, '_> {
    /// Moves a joint of the arm, if there is one.
    fn bend(&mut self, joint: Joint, way: f64) {
        if let Some(arm) = &mut self.arm {
            arm.push(joint, way);
        }
    }
}

/// Turns pods for some seconds, ahead or back.
fn tilt(
    pods: &mut Option<(&Pods, Mut<AnimationStates>)>,
    which: Option<usize>,
    seconds: f64,
) {
    if let Some((pods, states)) = pods {
        pods.push(states, which, seconds);
    }
}

/// Lets every ship do what its pilot wants. C++: `Orbiter::KbdInputImmediate_OnRunning`.
pub(crate) fn obey(clock: Res<Clock>, mut helm: Helm, mut ships: Query<Flown>) {
    /// How far a lever moves in a second, as a part of its way.
    const SPEED: f64 = 0.2;
    /// The same for the wheel of the trim, whose way is from −1 to 1.
    const TRIM_SPEED: f64 = 0.25;
    for mut flown in &mut ships {
        let ship = flown.ship;
        let hands = mem::take(&mut flown.pilot.hands);
        if flown.is_playing {
            // Another pilot has flown this flight already.
            continue;
        }
        for (control, strength) in hands {
            let way = SPEED * strength * clock.step();
            if let Some(rudders) = &mut flown.rudders {
                let way = TRIM_SPEED * strength * clock.step();
                match control {
                    Control::Fire(group) => rudders.hold(group, strength),
                    Control::Raise(Lever::Trim) => rudders.trim(way),
                    Control::Lower(Lever::Trim) => rudders.trim(-way),
                    _ => {}
                }
            }
            if let (Some(shuttle), Control::Fire(group)) = (&mut flown.shuttle, control)
            {
                shuttle.hold(group, strength);
            }
            match control {
                Control::Fire(group) if flown.small.allow(group) => {
                    helm.hold(ship, group, strength);
                    // Main and retro engines never work against each other.
                    match group {
                        Group::Main => helm.hold(ship, Group::Retro, -1.0),
                        Group::Retro => helm.hold(ship, Group::Main, -1.0),
                        _ => {}
                    }
                }
                Control::Fire(_) => {}
                Control::Raise(Lever::Main) => helm.shift_main(ship, way),
                Control::Lower(Lever::Main) => helm.shift_main(ship, -way),
                Control::Raise(Lever::Hover) => helm.shift(ship, Group::Hover, way),
                Control::Lower(Lever::Hover) => helm.shift(ship, Group::Hover, -way),
                Control::Raise(Lever::Trim) | Control::Lower(Lever::Trim) => {}
                Control::Raise(Lever::Joint(joint)) => flown.bend(joint, strength),
                Control::Lower(Lever::Joint(joint)) => flown.bend(joint, -strength),
                Control::Raise(Lever::Pods) => helm.shift(ship, Group::Pods, way),
                Control::Lower(Lever::Pods) => helm.shift(ship, Group::Pods, -way),
                Control::Raise(Lever::Tilt(which)) => {
                    tilt(&mut flown.pods, which, strength * clock.step());
                }
                Control::Lower(Lever::Tilt(which)) => {
                    tilt(&mut flown.pods, which, -strength * clock.step());
                }
                Control::Raise(Lever::Ramjet) => {
                    helm.shift(ship, Group::Ramjet, 1.5 * way);
                }
                Control::Lower(Lever::Ramjet) => {
                    helm.shift(ship, Group::Ramjet, -1.5 * way);
                }
                Control::Throttle => {
                    helm.set(ship, Group::Main, strength);
                    helm.set(ship, Group::Retro, 0.0);
                }
                Control::Cut => {
                    helm.set(ship, Group::Main, 0.0);
                    helm.set(ship, Group::Retro, 0.0);
                }
                Control::Brake(wheel) => {
                    if let Some(brakes) = &mut flown.brakes {
                        brakes.hold(wheel, strength);
                    }
                }
            }
        }
    }
}
```

The lines about rudders and brakes are for the runway and the air of Volume 3, and those about pods,
ramjets and the joints of an arm for ships of Volume 4. A ship without them goes past. A ship with
the marker `Playing` repeats a recorded flight, and nobody may disturb it.

This system runs in the phase `Thrust::Command`, before the engines burn. The call of `mem::take`
leaves an empty list behind, so nothing that was held once is held forever.

A lever needs 5 seconds from zero to full thrust. These are seconds of the *simulated* time, because
`clock.step()` is the length of the step. At a time warp of 10, the lever is ten times as fast:

```text
a lever at a time warp of 10
  frame 1 of 0.1 s: 0.2
  frame 2 of 0.1 s: 0.4
  frame 3 of 0.1 s: 0.6
```

The original does it in the same way, and every pilot is surprised by it once. It is not wrong: at a
time warp of 10, a burn is over ten times as fast as well.

The main lever has a peculiarity. It is one lever for two groups of engines. Push it forward, and
the main engines burn. Pull it back beyond the middle, and it is the turn of the retro engines:

```rust
impl Helm<'_, '_> {
    /// The mean value of something in the throttles of a group.
    fn mean(&self, ship: Entity, group: Group, value: fn(&Throttle) -> f64) -> f64 {
        let parts = self.ships.get(ship).into_iter().flat_map(Parts::iter);
        let mut groups = parts.filter_map(|part| self.groups.get(part).ok());
        let Some(members) = groups.find(|other| other.kind == group) else {
            return 0.0;
        };
        let throttles = members.thrusters.iter().map(|&one| self.throttles.get(one));
        let values: Vec<_> = throttles.flatten().map(value).collect();
        values.iter().sum::<f64>() / values.len().max(1) as f64
    }

    /// Where the lever of a group is, from 0 to 1.
    pub fn lever(&self, ship: Entity, group: Group) -> f64 {
        self.mean(ship, group, |throttle| throttle.lever)
    }

    /// Moves the lever of a group.
    pub fn shift(&mut self, ship: Entity, group: Group, way: f64) {
        let lever = self.lever(ship, group);
        self.set(ship, group, lever + way);
    }

    /// Moves the lever that the main and the retro engines share. It stops in the middle.
    /// It begins at what the engines do now, even if a key does it and not the lever.
    /// C++: `Vessel::IncMainRetroLevel`.
    pub fn shift_main(&mut self, ship: Entity, way: f64) {
        let [ahead, behind] = if way > 0.0 {
            [Group::Main, Group::Retro]
        } else {
            [Group::Retro, Group::Main]
        };
        let thrust = |helm: &Self, group| {
            helm.mean(ship, group, |throttle| throttle.lever.max(throttle.level))
        };
        let open = thrust(self, behind);
        if open > 0.0 {
            self.set(ship, behind, open - way.abs());
            self.set(ship, ahead, 0.0);
        } else {
            self.set(ship, ahead, thrust(self, ahead) + way.abs());
        }
    }
}
```

If one side is still open, `shift_main` closes it first. It never goes through the middle in one
step. That is a kindness for the pilot, who can pull the lever back without looking and finds the
engines off.

The lever begins at what the engines do now, even if a key does it. Hold the key for full thrust,
touch the key of the lever, and let go of both: The lever stands at the front, and the engines stay
on. This works in the original, too, and it saves the pilot five seconds.

The example flies with these commands, for 12 seconds:

```rust
/// What the hands do, and for how many seconds.
const FLIGHT: [(&str, Option<Control>, u32); 8] = [
    ("main lever up", Some(Control::Raise(Lever::Main)), 3),
    ("nothing", None, 1),
    ("main key", Some(Control::Fire(Group::Main)), 1),
    ("nothing", None, 1),
    ("nose up", Some(Control::Fire(Group::PitchUp)), 2),
    ("nothing", None, 1),
    ("nose down", Some(Control::Fire(Group::PitchDown)), 2),
    ("engines off", Some(Control::Cut), 1),
];
```

```text
hands            time  lever  force, N  torque, N m
main lever up     3 s   0.60     18000            0
nothing           4 s   0.60     18000            0
main key          5 s   0.60     30000            0
nothing           6 s   0.60     18000            0
nose up           8 s   0.60     18000         2400
nothing           9 s   0.60     18000            0
nose down        11 s   0.60     18000        -2400
engines off      12 s   0.00         0            0
```

The key "nose up" does not disturb the main engine, and "main key" does not move the lever, which
stands at 0.6 all the time. The key adds a full level, but the engine cannot do more than 30
kilonewtons. When it is released, 18 are left, as before.

## From keys to actions

Everything that is about keys belongs to `orbiter-view`, on the other side of the border. Volume 1
needed a keymap for the camera, a list of actions and their keys. Now it becomes longer. A key is
held, alone or together with others:

```rust
/// A key, together with the keys that have to be held with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    /// The key, by its place on the keyboard.
    pub key: KeyCode,
    /// Whether `Shift` belongs to it.
    pub shift: bool,
    /// Whether `Ctrl` belongs to it.
    pub ctrl: bool,
    /// Whether `Alt` belongs to it.
    pub alt: bool,
}

impl Chord {
    /// Whether exactly the right modifiers are held.
    fn fits(self, keys: &ButtonInput<KeyCode>) -> bool {
        use KeyCode::*;
        self.shift == keys.any_pressed([ShiftLeft, ShiftRight])
            && self.ctrl == keys.any_pressed([ControlLeft, ControlRight])
            && self.alt == keys.any_pressed([AltLeft, AltRight])
    }
}
```

The original has the same idea. It calls the actions *logical keys*, and there are 105 of them. The
file `keymap.cfg` connects them with the 95 real keys that it knows, one line for each action:

```text
RCSPitchUp = NUMPAD2
LPRCSPitchUp = NUMPAD2 CTRL
```

`LPRCS` is for *low power*: with `Ctrl`, the small thrusters push with a tenth of their force. Our
keymap uses the same names and the same format, so pilots who have their own file can bring it
along. This is how a line is read. The function `key_named` looks a name up in the table of the 95
names and their keys:

```rust
/// Reads a key such as `NUMPAD2 CTRL`. C++: `Keymap::ScanStr`.
// DIVERGES: the original can ask for one of two modifiers, as in `LCTRL`. Here both do.
fn chord(text: &str) -> Option<Chord> {
    let mut words = text.split_whitespace();
    let mut chord = Chord {
        key: key_named(words.next()?)?,
        shift: false,
        ctrl: false,
        alt: false,
    };
    for word in words {
        match word.to_ascii_uppercase().as_str() {
            "SHIFT" | "LSHIFT" | "RSHIFT" => chord.shift = true,
            "CTRL" | "LCTRL" | "RCTRL" => chord.ctrl = true,
            "ALT" | "LALT" | "RALT" => chord.alt = true,
            _ => {}
        }
    }
    Some(chord)
}
```

What a held key means for the ship is a question of a few lines:

```rust
/// What the hands of a pilot do at the moment, with the strength of each hand.
fn hands(
    &self,
    keys: &ButtonInput<KeyCode>,
) -> impl Iterator<Item = (Control, f64)> {
    let held = self.0.iter().filter(|binding| binding.is_held(keys));
    held.filter_map(|binding| match binding.action {
        Action::Hold(control) => Some((control, 1.0)),
        Action::HoldGently(control) => Some((control, 0.1)),
        _ => None,
    })
}
```

And in the program, one small system carries the message over the border:

```rust
/// Tells the pilot of the ship what the hands on the keyboard do.
fn fly(controls: Controls, focus: Res<Focus>, mut pilots: Query<&mut Pilot>) {
    for mut pilot in &mut pilots {
        // The time may stand still, and then nobody has asked the pilot since the last
        // frame.
        pilot.let_go();
    }
    let pilot = focus.0.and_then(|ship| pilots.get_mut(ship).ok());
    if let Some(mut pilot) = pilot {
        for (control, strength) in controls.hands() {
            pilot.hold(control, strength);
        }
    }
}
```

The resource `Focus` says which ship the person at the keyboard flies. A scenario names it, and `F3`
shows a list of the others. The system first takes the hands of *all* pilots off everything. When
you change the ship while you hold a key, the old ship must not fly on with it.

## Without a numeric pad

Nearly every key for flying is on the numeric pad, and a small laptop has none. The first Orbiter
came out in 2000, when a computer was a box under a desk with a large keyboard. But already the
laptops of that time had to do without the pad, and they hid it under the right hand: the keys `7`,
`8`, `9`, `U`, `I`, `O`, `J`, `K`, `L` and `M` lie nearly like the numbers of a pad, and a special
key turned them into it.

We do the same. As long as the left thumb holds the **space bar**, the keys under the right hand are
the pad:

![The pad for keyboards that have none. While the space bar is held, the colored keys are the pad.](../images/appd-compact.svg)

A short tap on the space bar locks the pad, and another one releases it. Behind this is a table and
a system that copies the keyboard:

```rust
/// The keys under the right hand, and the keys of the pad that they are while the space
/// bar is held. Laptops of the 1990s had the pad in the same place.
const LAYER: [(KeyCode, KeyCode); 15] = [
    (KeyCode::Digit7, KeyCode::Numpad7),
    (KeyCode::Digit8, KeyCode::Numpad8),
    (KeyCode::Digit9, KeyCode::Numpad9),
    (KeyCode::KeyU, KeyCode::Numpad4),
    (KeyCode::KeyI, KeyCode::Numpad5),
    (KeyCode::KeyO, KeyCode::Numpad6),
    (KeyCode::KeyJ, KeyCode::Numpad1),
    (KeyCode::KeyK, KeyCode::Numpad2),
    (KeyCode::KeyL, KeyCode::Numpad3),
    (KeyCode::KeyM, KeyCode::Numpad0),
    (KeyCode::Period, KeyCode::NumpadDecimal),
    (KeyCode::Semicolon, KeyCode::NumpadAdd),
    (KeyCode::KeyP, KeyCode::NumpadSubtract),
    (KeyCode::Digit0, KeyCode::NumpadMultiply),
    (KeyCode::Slash, KeyCode::NumpadDivide),
];

/// The keyboard as the keymap sees it: with a numeric pad, even if there is none.
#[derive(Resource, Clone, Debug, Default)]
pub struct Keyboard(pub ButtonInput<KeyCode>);

/// Whether the letters are the pad.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pad {
    /// A short tap on the space bar holds it until the next tap.
    pub locked: bool,
    /// Since when the space bar is held, unless it has been used for something already.
    tapped: Option<Duration>,
}
```

```rust
/// Whether somebody types in a window, so that no key is meant for the ship.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeysAreTaken(pub bool);

/// Copies the keys, and exchanges those of the pad.
fn translate(
    time: Res<Time<Real>>,
    raw: Res<ButtonInput<KeyCode>>,
    taken: Res<KeysAreTaken>,
    ghost: Res<Ghost>,
    mut pad: ResMut<Pad>,
    mut keyboard: ResMut<Keyboard>,
) {
    /// A longer press is no tap.
    const TAP: Duration = Duration::from_millis(300);
    let now = time.elapsed();
    let ctrl = [KeyCode::ControlLeft, KeyCode::ControlRight];
    // Together with `Ctrl` it is a key like all others.
    if raw.just_pressed(KeyCode::Space) && !raw.any_pressed(ctrl) && !taken.0 {
        pad.tapped = Some(now);
    } else if raw.get_just_pressed().next().is_some() {
        pad.tapped = None;
    }
    if raw.just_released(KeyCode::Space)
        && let Some(since) = pad.tapped.take()
        && now - since < TAP
    {
        pad.locked = !pad.locked;
    }

    let is_pad = pad.locked || raw.pressed(KeyCode::Space);
    let meant = |key: KeyCode| {
        let other = LAYER.iter().find(|(letter, _)| is_pad && *letter == key);
        other.map_or(key, |(_, other)| *other)
    };
    let held = raw.get_pressed().filter(|_| !taken.0);
    let held = held.filter(|key| !ghost.held.contains(key));
    let held = held.map(|&key| meant(key));
    let held: Vec<_> = held.chain(ghost.held.iter().copied()).collect();
    let Keyboard(keys) = &mut *keyboard;
    keys.clear();
    let old: Vec<_> = keys.get_pressed().copied().collect();
    let is_over = |key: &KeyCode| ghost.held.contains(key) || !held.contains(key);
    for key in old.into_iter().filter(is_over) {
        keys.release(key);
    }
    for key in held {
        keys.press(key);
    }
}
```

Two of the resources are for Volume 4. While somebody types text into a window, `KeysAreTaken` says
that no key is meant for the ship. And a `Ghost` holds keys that a program presses, and no hand.

The keymap looks only at the copy. It cannot know whether a `Num 2` was a real one, and it does not
have to. So the compact pad works with every keymap, also with one that somebody brings along.

## In Orbiter

Two functions of `Orbiter.cpp` read the keyboard while the time runs. `KbdInputImmediate_OnRunning`
looks at the keys that are held, and `KbdInputBuffered_OnRunning` at those that have been pressed.
Open dialogs and plugins may take a key away before them. The first thing that both functions do is
to offer the keys to the module of the ship. Keys with `Shift` go to the displays. In our port, the
kind is a part of the action: `Action::Hold` is asked for in every frame, and
`Action::ChangeThrusterMode` once.

The original also reads a joystick. Forward and back is the pitch, left and right is the bank, or
the yaw if a third button is held, and the throttle moves the main lever.

> [!NOTE]
> **Different from the original.** In Orbiter, a key acts in the frame after the one in which it was
> read, because the keyboard is asked at the end of a frame. Here it acts at once. The original can
> also tell the left `Ctrl` from the right one in a keymap. We read `LCTRL` and `RCTRL`, and mean
> both.

## How we know

We have compared all keys of our keymap with the table in `Keymap.cpp` once. That is a check for the
day on which we wrote it. A test looks for something that can happen every day, when somebody adds
an action: two actions on the same key.

```rust
#[test]
fn no_ship_does_two_things_with_one_key() {
    /// Whether some ship has both things.
    fn are_together(one: Action, two: Action) -> bool {
        let [
            Action::Ship(Order::Operate(one, _)),
            Action::Ship(Order::Operate(two, _)),
        ] = [one, two]
        else {
            return true;
        };
        let ships = [delta_glider(true), shuttle_a(), orbiter()];
        ships.iter().any(|ship| {
            let has = |device| ship.switches.iter().any(|s| s.device == device);
            has(one) && has(two)
        })
    }
    /// Whether an action turns the ship (true) or moves it (false).
    fn turns(action: Action) -> Option<bool> {
        let (Action::Hold(control) | Action::HoldGently(control)) = action else {
            return None;
        };
        match control {
            Control::Fire(group) if group.turns() => Some(true),
            Control::Fire(group) if group.moves() => Some(false),
            _ => None,
        }
    }
    /// The arrows move a camera outside, or a panel inside. Both are never there.
    fn is_elsewhere(action: Action) -> bool {
        use Action::*;
        let around = [RotateLeft, RotateRight, RotateUp, RotateDown];
        let tilt = [TiltLeft, TiltRight, TiltUp, TiltDown];
        around.contains(&action) || tilt.contains(&action)
    }
    let Keymap(bindings) = Keymap::default();
    assert!(bindings.iter().all(|binding| binding.chord.is_some()));
    for (index, one) in bindings.iter().enumerate() {
        for two in bindings[..index]
            .iter()
            .filter(|two| two.chord == one.chord && !is_elsewhere(two.action))
        {
            let modes = [one, two].map(|binding| turns(binding.action));
            let differ = matches!(modes, [Some(a), Some(b)] if a != b);
            let clash = !differ && are_together(one.action, two.action);
            assert!(!clash, "{} and {}", one.name, two.name);
        }
    }
}
```

There are three good reasons for sharing a key, and the test knows all of them. One action turns the
ship, and the other one moves it. Or one action belongs to a camera outside, and the other one to
the instrument panel inside (Volume 4, Chapter 2): nobody can be at both places. Or the two actions
move parts that no ship has together. `K` opens the nose cone of a Delta-glider and the doors of the
payload bay of a space shuttle. For this reason the test looks through all ships.

The common lever is tested with a Delta-glider, because the ShuttlePB has no retro engines:

```rust
#[test]
fn one_lever_moves_two_engines() {
    let (mut app, ship) = glider();
    for (control, seconds, expected) in [
        (Control::Raise(Lever::Main), 2, [0.4, 0.0, 0.0]),
        // Back to the middle, and not beyond it in the same step.
        (Control::Lower(Lever::Main), 2, [0.0, 0.0, 0.0]),
        (Control::Lower(Lever::Main), 1, [0.0, 0.2, 0.0]),
        (Control::Raise(Lever::Hover), 9, [0.0, 0.2, 1.0]),
        (Control::Cut, 1, [0.0, 0.0, 1.0]),
    ] {
        hold(&mut app, ship, control, seconds);
        assert_eq!(levers(&mut app, ship), expected, "{control:?}");
    }
}
```

And a test types on a keyboard that does not exist, to see whether the space bar does its work:

```rust
#[test]
fn the_space_bar_turns_letters_into_a_pad() {
    use KeyCode::{KeyK, Numpad2, Space};
    let mut app = keyboard();
    frame(&mut app, |keys| keys.press(KeyK));
    assert!(holds(&app, KeyK) && !holds(&app, Numpad2));
    frame(&mut app, |keys| keys.press(Space));
    assert!(!holds(&app, KeyK) && holds(&app, Numpad2));
    frame(&mut app, |keys| keys.release(Space));
    // This was a tap, and the pad stays until the next one.
    assert!(holds(&app, Numpad2));
    frame(&mut app, |keys| keys.press(Space));
    frame(&mut app, |keys| keys.release(Space));
    assert!(holds(&app, KeyK) && !holds(&app, Numpad2));
}
```

## What it leaves out

- Joysticks and gamepads. Exercise 5 shows how little is missing, and Volume 4, Chapter 6, adds
  them.
- Rudders, trim and wheel brakes need the air and the ground of Volume 3.
- The program reads a keymap, but you cannot change it with the mouse. The option `--keys` prints
  all keys in the format of the file. Change the lines that you do not like, and save them as
  `keymap.cfg` in the folder with the original's files, or in that of your settings
  (Volume 4, Appendix C).
- The keys for the parts of a ship, such as `G` for the landing gear, come in Volumes 3 and 4.

## Summary

- A turning group has a torque and no force. A moving group has a force and no torque.
- A lever stays, and a key counts as long as it is held. Their sum is the level, from 0 to 1.
- The simulation knows `Control` and `Pilot`. Only the program with the window knows keys.
- One mode decides whether the small thrusters turn or move the ship.
- Levers move in simulated time.
- The space bar turns the letters under the right hand into a numeric pad.

## Exercises

1. A full ShuttlePB drifts in space without any spin. You tap "nose up" for a tenth of a second,
   wait, and tap "nose down" for a tenth of a second. How long do you have to wait until the nose
   has risen by 90 degrees? *Hint:* the spin between the taps is constant.
2. Hold `Num 2` and `Num 4` together. Which thrusters of the ShuttlePB fire, and with which level?
   What is the torque? *Hint:* thruster 1 is in both groups, and a level is never more than 1. What
   do the four thrusters do that get a wish from only one group?
3. The main lever of a Delta-glider stands at 0.7, and you hold the key for full retro thrust. Which
   engines burn while you hold it, and which ones when you let it go? *Hint:* find the lines in
   `obey` that say so. How can an engine be held at $-1$?
4. At a time warp of 100 and 60 frames per second, by how much does a lever move in one frame? What
   does this mean for a pilot who wants half thrust? *Hint:* the lever moves by 0.2 per simulated
   second.
5. Write a system for a gamepad: the left stick turns the nose, and the right trigger is the key for
   the main engines. *Hint:* `Query<&Gamepad>` gives you the gamepads, and `Pilot::hold` wants a
   strength from 0 to 1. A stick never comes to rest exactly in the middle.
