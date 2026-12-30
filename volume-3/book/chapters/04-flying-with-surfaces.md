# Chapter 4 · Flying with Surfaces

In space, a push on the stick makes a ship turn, and it turns until somebody stops it. In air, a
push on the stick makes the nose rise by a few degrees, and there it stays. Nobody programmed this.
It follows from where the wing is and where the center of mass is.

A well-built airplane flies without its pilot, and a badly built one cannot be flown at all. The
difference can be thirty centimeters.

**In this chapter you will learn:**

- why a ship with its lift behind the center of mass returns to its angle
- what elevator, ailerons, rudder and trim do, and what they do not
- how an airplane exchanges height and speed all by itself, in slow waves
- how to integrate a stiff motion with long steps
- how a computer flies a coordinated turn
- how to pass control from thrusters to surfaces on the way down

## Stable by geometry

Imagine the Delta-glider on a string at its center of mass, in a wind from ahead. The wing pushes a
little behind the string, 0.3 meters. A gust raises the nose. The angle of attack grows, the lift
grows with it, and because it attacks *behind* the center, it lifts the tail and pushes the nose
down again. The ship behaves like a weather vane.

To say it in numbers, take the torque of all forces about the center of mass and divide it by
$q _\infty S c$, where $c$ is the length of the wing in the direction of flight. This is the moment
coefficient $c_M$. A ship is stable in pitch if it falls when the angle of attack grows:

$$
\frac{\partial c_M}{\partial \alpha} < 0.
$$

If the lift attacked ahead of the center, every gust would grow by itself, and the ship would turn
over within a few seconds. Some modern fighters are built like this on purpose, to be nimble, and
only their computers can fly them.

![The pitching moment of the Delta-glider. The elevator does not turn the nose; it chooses the angle at which the nose rests.](../images/ch04-trim.svg)

Where the curve goes through zero, the air does not turn the ship at all. The ship is **trimmed**.
If you leave it alone, it finds this angle and stays there.

Now we can say what the **elevator** does. It is a small wing far behind, seven meters from the
center. When the pilot pulls the stick, it pushes the tail down with a constant force, and the whole
curve in the figure moves up. The nose rises to the new zero and rests there. So the stick does not
command a turn, as in space. It commands an angle of attack.

To find this angle, a program needs only one property of the curve: it is positive before the zero,
and negative after it.

```rust
/// The angle of attack in radians at which the air does not turn the ship.
fn trimmed(glider: &Design, controls: [f64; 2]) -> f64 {
    let torque = |angle| load(glider, stream(angle, 150.0), 0.0, controls).torque.x;
    let [mut low, mut high] = [-10f64, 20.0].map(f64::to_radians);
    // Below the right angle the nose is pushed up, and above it down.
    while high - low > 1e-9 {
        let middle = (low + high) / 2.0;
        if torque(middle) > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low + high) / 2.0
}
```

```text
where the nose comes to rest, and the speed at 5 km with full tanks
  elevator   trim    angle     speed   lift/drag
      -0.1      0   -1.91°  1078 m/s         0.2
         0      0   -0.71°   370 m/s         1.0
         0    0.5    0.60°   264 m/s         2.9
         0      1    1.86°   217 m/s         5.3
      0.25      1    4.67°   166 m/s         5.2
       0.5      1    7.27°   141 m/s         4.6
      0.75      1    9.66°   126 m/s         4.0
         1      1   11.85°   116 m/s         3.5
```

Read this table as a pilot. With everything neutral, the glider rests at $-0.7$ degrees. The wing
has very little lift there, so the ship dives until it does 370 meters per second. If you pull the **trim**
all the way, it glides with 217 meters per second, and now you can let go of the stick. The trim is
a second, small elevator that stays where you put it. And if you pull the stick as well, the angle
grows and the speed falls.

This is the most surprising lesson for people who begin to fly. *The stick is the speed.* If you
want to fly more slowly, pull. If you want to climb, you need the engine.

## Three axes

![The control surfaces of a Delta-glider, seen from above.](../images/ch04-surfaces.svg)

Each surface is a small wing whose lift you can choose:

$$
\Delta L = \delta\thinspace  q_\infty\thinspace  S_c\thinspace  \Delta c_L, \qquad -1 \leq \delta \leq 1.
$$

The **elevator** turns the ship about its $x$-axis. The two **ailerons** are at the ends of the
wing. One goes up when the other goes down, and the ship rolls. The **rudder** stands at the fin and
turns the nose to the side. Beginners think that it makes a curve. It does not. It only makes the
ship fly sideways, and all that you get is drag. The curve comes from the wing, as we shall see.

You have met the code in Chapter 3: a loop over all surfaces in the method `load`, with the sign
from the axis on which the surface turns. What is missing are the levels $\delta$. They are six
numbers, from $-1$ to $1$:

```rust
/// How far all controls are turned, each from −1 to 1. C++: `ctrlsurf_level`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AirControls([f64; 6]);

impl AirControls {
    /// How far one of them is turned.
    pub fn level(&self, control: AirControl) -> f64 {
        self.0[control as usize]
    }

    /// Turns one of them.
    pub fn set(&mut self, control: AirControl, level: f64) {
        self.0[control as usize] = level.clamp(-1.0, 1.0);
    }

    /// Moves all of them toward their targets, each by not more than `most`.
    /// C++: `Vessel::ApplyControlSurfaceLevels`.
    pub fn follow(&mut self, targets: &Self, most: f64) {
        for (level, target) in self.0.iter_mut().zip(targets.0) {
            *level += (target - *level).clamp(-most, most);
        }
    }
}
/// Two hands on the same rudder.
impl Add for AirControls {
    type Output = Self;

    fn add(mut self, other: Self) -> Self {
        for (level, more) in self.0.iter_mut().zip(other.0) {
            *level = (*level + more).clamp(-1.0, 1.0);
        }
        self
    }
}
```

A real rudder needs a moment to move, and so does this one. The method `follow` moves it by a small
part of its way in each step. In the Delta-glider it takes a second from the middle to the end.

The effect of all surfaces grows with the dynamic pressure. In thin air they are useless, and near
the ground at high speed they are strong enough to break something.

## Who moves what

The same keys turn a ship in space with its thrusters and in air with its rudders. In the original,
a mode decides which of the surfaces listen: none of them, or the elevator alone, or all. The keys
`Alt`+`Numpad /` switch between none and all. The thrusters go on listening as well, unless you
switch them off.

In the simulator the rudders are a component of the ship, next to its wings:

```rust
/// The rudders of a ship, and who moves them.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Rudders {
    /// Whether the elevator, the rudder and the ailerons listen to the pilot.
    /// C++: `Vessel::ctrlsurfmode`.
    pub listening: [bool; 3],
    /// Where they stay when nobody touches them, such as a trim. C++: `ptgt`.
    pub set: AirControls,
    /// What the hands do during this step. C++: `ttgt`.
    held: AirControls,
    /// Where they are. C++: `curr`.
    levels: AirControls,
}

impl Rudders {
    /// The three controls that the stick and the pedals move, in the order of the
    /// original's bits.
    const STICK: [AirControl; 3] = [
        AirControl::Elevator,
        AirControl::Rudder,
        AirControl::Aileron,
    ];
    const BITS: [u8; 3] = [1, 2, 4];

    /// Where a control is, from −1 to 1.
    pub fn level(&self, control: AirControl) -> f64 {
        self.levels.level(control)
    }

    /// Where all of them are.
    pub fn levels(&self) -> AirControls {
        self.levels
    }

    /// The controls that listen, as a number with a bit for each.
    pub fn mode_of(listening: [bool; 3]) -> u8 {
        let bits = listening.iter().zip(Self::BITS);
        bits.map(|(&listens, bit)| u8::from(listens) * bit).sum()
    }

    /// The way back.
    pub fn listening_in(mode: u8) -> [bool; 3] {
        Self::BITS.map(|bit| mode & bit != 0)
    }

    /// Connects all of them with the stick, or none. C++: `Vessel::ToggleADCtrlMode`.
    pub fn switch(&mut self) {
        let is_on = self.listening.contains(&true);
        self.listening = [!is_on; 3];
    }

    /// Moves the stick or the pedals during the next step, to where a group of thrusters
    /// turns the ship, too. C++: `Vessel::ApplyUserAttitudeControls`.
    pub fn hold(&mut self, group: Group, strength: f64) {
        let (axis, way) = match group {
            Group::PitchUp => (0, 1.0),
            Group::PitchDown => (0, -1.0),
            Group::YawRight => (1, 1.0),
            Group::YawLeft => (1, -1.0),
            Group::BankRight => (2, 1.0),
            Group::BankLeft => (2, -1.0),
            _ => return,
        };
        if self.listening[axis] {
            let control = Self::STICK[axis];
            self.held
                .set(control, self.held.level(control) + way * strength);
        }
    }

    /// Turns the wheel of the trim a little. C++: `Vessel::IncTrim`.
    pub fn trim(&mut self, way: f64) {
        let trim = AirControl::ElevatorTrim;
        self.set.set(trim, self.set.level(trim) + way);
    }
}

/// Moves the rudders toward where they shall be, and the pictures of their flaps.
/// C++: `Vessel::ApplyControlSurfaceLevels`.
pub(crate) fn steer(
    clock: Res<Clock>,
    mut ships: Query<(&Wings, &mut Rudders, Option<&mut AnimationStates>)>,
) {
    for (Wings(frame), mut rudders, states) in &mut ships {
        let Rudders {
            set, held, levels, ..
        } = *rudders;
        let targets = set + held;
        let mut next = levels;
        next.follow(&targets, clock.step() / frame.delay);
        if next == levels && held == AirControls::default() {
            continue;
        }
        rudders.levels = next;
        rudders.held = AirControls::default();
        let Some(mut states) = states else { continue };
        for surface in &frame.surfaces {
            let flap = surface.animation.and_then(|flap| states.0.get_mut(flap));
            if let Some(flap) = flap {
                flap.state = (next.level(surface.control) + 1.0) / 2.0;
            }
        }
    }
}
```

There are three layers. `set` is where a rudder stays when nobody touches it. The trim lives there.
`held` is what the keys say during this step, and it is forgotten after the step. `levels` is where
the rudders really are. The system `steer` moves the levels toward the sum of the first two.

It also moves the picture. The Delta-glider has an animation for every surface, and its state
follows from the level, so you can see from outside what the pilot does. The other way around, some
animations have an effect in the air. The landing gear, the nose cone and the air brakes are devices
with a switch:

```rust
/// Something on a ship that a pilot can open and close.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Device {
    /// The landing gear.
    Gear,
    /// What covers a docking port: the cone of a glider, the hatch of a Shuttle-A.
    NoseCone,
    /// Flaps that only brake.
    AirBrake,
    /// The doors in front of the engines that brake.
    RetroDoors,
    /// The door between the airlock and the docking port.
    OuterLock,
    /// The door between the airlock and the cabin.
    InnerLock,
    /// The hatch on top of the cabin.
    Hatch,
    /// A radiator, which gives the heat of the ship to space.
    Radiator,
    /// The ladder at the nose.
    Ladder,
    /// The doors of the payload bay.
    CargoDoors,
    /// What holds the radiators on the doors.
    RadiatorLatches,
    /// The antenna beside the payload bay.
    Antenna,
    /// The rudder of a shuttle, which splits into two halves and brakes.
    Speedbrake,
    /// Something that only this ship has, by its number. The first one is 1. What it is
    /// called is in [`Switch::title`].
    Own(u8),
}

/// How a device moves. C++: `AnimState2`.
#[derive(Clone, Debug, PartialEq)]
pub struct Switch {
    /// The device.
    pub device: Device,
    /// Its animation, as an index.
    pub animation: usize,
    /// The part of its way that it covers in a second.
    pub speed: f64,
    /// Where it can rest, from the closed to the open state.
    pub rests: Vec<f64>,
    /// What must be true of other devices before it moves.
    pub needs: Vec<Need>,
    /// What people call it, if the kind of the device does not say it.
    pub title: Option<String>,
}

impl Switch {
    /// A device with two states, which moves whenever somebody wants it.
    pub fn new(device: Device, animation: usize, speed: f64) -> Self {
        Self {
            device,
            animation,
            speed,
            rests: vec![0.0, 1.0],
            needs: Vec::new(),
            title: None,
        }
    }

    /// A name for the screen.
    pub fn name(&self) -> String {
        let title = self.title.clone();
        title.unwrap_or_else(|| self.device.to_string())
    }
}

/// What must be true of another device before a device moves. A device that is on its
/// way is neither open nor closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Need {
    /// The other one must be open before this one opens, and takes this one along when it
    /// closes.
    Follow(Device),
    /// The other one must be open.
    Open(Device),
    /// The other one must be closed.
    Closed(Device),
    /// The other one must be open before this one leaves its closed state.
    OpenToLeave(Device),
}

impl Need {
    /// The other device.
    pub fn device(self) -> Device {
        match self {
            Self::Follow(device)
            | Self::Open(device)
            | Self::Closed(device)
            | Self::OpenToLeave(device) => device,
        }
    }
}
```

A switch is a speed and a list of places at which the device can rest. The gear and the nose cone
have two. The air brakes have three, so one press of the key opens them halfway, and the second one
completely. Both the drag and the picture depend on the state of the animation, and in this way they
can never disagree. (The other devices, and what `needs` means, are for Volume 4.)

This is the way down of a real ship: high up, the thrusters do everything. At a dynamic pressure of
about 1 kilopascal the surfaces begin to work, and the Space Shuttle switched off its thrusters one
group after the other. In our simulator, you decide when to press the key.

## Two motions

A ship that is not trimmed yet makes two motions at once, a fast one and a slow one.

**The nose swings.** The air pulls the nose back to its angle like a spring, and the swing is braked
by the damping of Chapter 3. For small angles, the torque is proportional to the error. The factor
is the stiffness of the spring. With the moment of inertia $J$, the period is

$$
T = 2\pi \sqrt{\frac{J}{-\partial M/\partial\alpha}}.
$$

`ch04_trim` lets a glider begin with its nose five degrees too high:

```text
the nose, 5 degrees too high at the start
  0.5 s  3.96°  1.0 s  1.36°  1.5 s  0.64°  2.0 s  1.17°
  2.5 s  1.88°  3.0 s  2.19°  3.5 s  2.14°  4.0 s  1.98°
  4.5 s  1.87°  5.0 s  1.86°  5.5 s  1.90°  6.0 s  1.95°
  back at its highest point after 3.14 s
  as a spring without friction: 3.23 s
```

It swings once, and a little, and after five seconds it is quiet. This is a well-behaved ship.

**The path swings.** Now give the glider the right angle but too much speed. Its lift is larger than
its weight, so it climbs. Climbing costs speed, the lift falls below the weight, it sinks and
becomes faster again. During all this the angle of attack hardly changes.

![A glider that starts too fast. It climbs, becomes slow, sinks, becomes fast, and climbs again.](../images/ch04-phugoid.svg)

Frederick Lanchester described this motion in 1908 and called it **phugoid**. He thought that this
was Greek for flying, but the word means fleeing. Its period follows from a short calculation. If
the speed is $v$ in steady flight, and the ship is lower by the height $h$, it is faster by
$\Delta v = g h/v$. The lift grows with the square of the speed, so there is an additional
acceleration upward of $2 g\thinspace \Delta v/v = 2 g^2 h/v^2$. This is a spring again, whose stiffness per
mass is $2g^2/v^2$, and its period is

$$
T = \sqrt{2}\thinspace \pi\thinspace \frac{v}{g}.
$$

Neither the ship nor the air appears in it. All airplanes with the same speed have the same phugoid:

```text
the path, 35 % too fast at the start
   15 s   5401 m  225 m/s,  +38.1 m/s upward
   30 s   5819 m  183 m/s,  +10.5 m/s upward
   45 s   5611 m  177 m/s,  -38.5 m/s upward
   60 s   4742 m  201 m/s,  -72.2 m/s upward
   75 s   3648 m  222 m/s,  -66.5 m/s upward
   90 s   2903 m  221 m/s,  -31.1 m/s upward
  105 s   2659 m  199 m/s,   -5.9 m/s upward
  120 s   2575 m  177 m/s,   -9.7 m/s upward
  135 s   2287 m  170 m/s,  -29.4 m/s upward
  150 s   1724 m  178 m/s,  -43.2 m/s upward
  165 s   1082 m  184 m/s,  -39.6 m/s upward
  180 s    589 m  181 m/s,  -25.9 m/s upward
  96 s from the fastest climb to the next
  Lanchester: 98 s for 217 m/s
```

In the simulator it takes 96 seconds from one wave to the next, and the formula says 98. A phugoid
is slow enough for every pilot to stop it without thinking. But an airplane that has lost its
rudders, and there have been a few, flies in these waves until somebody finds another way to steer.

## A stiff problem

A computer has more trouble with the fast swing than a pilot has with the slow one. The original
computes the force of the air once per step and lets it act until the end of the step. Let us try
this with the nose that is five degrees too high:

```rust
/// The angle of attack after some seconds, if the torque is computed once per step.
fn once_per_step(glider: &Design, start: Trimmed, seconds: f64, step: f64) -> f64 {
    let inertia = glider.inertia.unwrap_or(DVec3::ONE).x * MASS;
    let mut angle = start.angle + PUSH;
    let mut spin = 0.0;
    for _ in 0..(seconds / step).round() as u32 {
        let stream = stream(angle, start.speed);
        let torque = load(glider, stream, spin, start.controls).torque.x;
        let acceleration = torque / inertia;
        angle += (spin + acceleration * step / 2.0) * step;
        spin += acceleration * step;
    }
    angle
}
```

The left half of this table shows how wrong the angle is after 4 and after 20 seconds, for steps
from a fiftieth of a second to two seconds:

```text
the angle of the swinging nose with long steps: errors in degrees
          once per step          in pieces
  step   after 4 s     20 s   after 4 s     20 s
  0.02     0.014     0.000       0.000     0.000
  0.05     0.041     0.000       0.000     0.000
   0.1     0.102     0.000       0.000     0.000
   0.2     0.298     0.001       0.000     0.000
   0.5     1.539     0.737       0.000     0.000
     1     4.128     4.991       0.000     0.000
     2    89.957    75.482       0.000     0.000
```

At 60 frames per second all is well. At half a second, the nose goes on swinging and never comes to
rest. At one second it swings more and more, and at two seconds the ship turns over in the air. At
the start of the step the spring says "back!", and it goes on saying so for two seconds, when the
nose has long been on the other side. The original knows this. A comment in its source warns that
this "may cause catastrophic instabilities at high time acceleration".

Such a motion is called **stiff**: something fast that nobody is interested in dictates the length
of the steps for something slow. There are clever methods for it. We choose the simple one. A `Load`
says how long a piece of the step may be:

$$
\Delta t \leq \frac{0.3}{w}, \qquad w = \sqrt{\frac{-\partial M/\partial\alpha}{J}},
$$

or, if the damping is faster than the spring, the rate of the damping instead of $w$. Then the
integrator cuts the step into such pieces, and asks again after each of them:

```rust
/// The same step in as many pieces as a load needs. After each piece it is asked again,
/// because a ship may fall into thick air, or touch the ground.
fn follow(
    load: &dyn Load,
    start: Moving,
    [begin, length]: [f64; 2],
    method: Method,
    rate: impl Fn(f64, Moving) -> MovingRate,
) -> Moving {
    /// The most pieces of a step. With a higher time warp, no method can follow a wing.
    const MOST_PIECES: u32 = 4000;
    // Fast oscillations grow in the method of second order.
    let method = match method {
        Method::Rk2 => Method::Rk4,
        other => other,
    };
    let mut state = start;
    let mut done = 0.0;
    for _ in 0..MOST_PIECES {
        let (course, turning) = state;
        let rest = length - done;
        let longest = load.longest_part(begin + done, course, turning);
        // Whoever hits the ground turns faster than at the beginning of the step.
        let longest = longest.min(WIDEST / turning.spin.length());
        // The last pieces are equal, so that none is too short.
        let piece = rest / (rest / longest).ceil().max(1.0);
        state = step_of(method, state, piece, |time, state| rate(done + time, state));
        done += piece;
        if done >= length * (1.0 - 1e-12) {
            return state;
        }
    }
    // On the ground it stops.
    let (course, turning) = state;
    let rest = [begin + done, begin + length];
    if let Some(state) = load.resting(rest, course, turning) {
        return state;
    }
    // In the air it flies on as an arrow would: it points where it pointed, and does not
    // turn.
    let still = |(course, turning): Moving| {
        let spin = DVec3::ZERO;
        (course, Turning { spin, ..turning })
    };
    let piece = ((length - done) / f64::from(MOST_PIECES)).max(0.0);
    (0..MOST_PIECES).fold(still(state), |state, number| {
        let time = done + f64::from(number) * piece;
        step_of(method, state, piece, |after, state| {
            let (fall, _) = rate(time + after, state);
            let attitude = DQuat::from_xyzw(0.0, 0.0, 0.0, 0.0);
            let acceleration = DVec3::ZERO;
            (
                fall,
                TurnRate {
                    attitude,
                    acceleration,
                },
            )
        })
    })
}
```

A step of two seconds in dense air becomes some forty pieces, and the same step in space stays a
single one. The right half of the table is the simulator. It has no errors that we could print. If
somebody flies through dense air with a time warp of 1000, the pieces run out at 4000. Then the ship
keeps its attitude until the end of the step. This is wrong, but it is not chaos.

> [!NOTE]
> **Different from the original.** With short steps, both give the same flight. With long steps the
> original trembles, and the port does not. You can use time warp in the air.

## A computer at the stick

Now let somebody fly who never gets tired. Later chapters need such a pilot, for a climb into orbit
and for the way back. The original has none in its core. The Delta-glider brings a script for it.
Ours is a program outside of the simulator. It sees the instruments and moves the controls, like a
human.

What should it be told? A heading and a pitch would do for a flight in the clouds, but not for an
entry from orbit. What the air sees is the angle of attack, and what makes a curve is the bank. So
we give it these two:

```rust
/// How a ship shall lie in the air.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wish {
    /// The angle of attack, in degrees.
    pub attack: f64,
    /// The bank about the path, in degrees. Positive with the left wing down.
    pub bank: f64,
}

impl Flight {
    /// The attitude for a wish, in the frame of the horizon: along the path, then banked,
    /// then with the nose above the path. There is no slip.
    pub fn along_the_path(&self, wish: Wish) -> DQuat {
        let velocity = self.around().velocity;
        let path = Leveled {
            heading: velocity.x.atan2(velocity.z),
            pitch: (velocity.y / velocity.length()).asin(),
            bank: wish.bank.to_radians(),
        };
        DQuat::from(path) * turn(DVec3::X * wish.attack.to_radians())
    }
}
```

From the wish follows an attitude: the nose along the path, then rolled about the path, then raised
by the angle of attack. The program has to turn the ship there. First it asks which torque it needs:

```rust
/// The torque that the ship needs to reach an attitude which turns itself with this
/// spin, along its own axes, in N·m.
fn wanted(&self, target: DQuat, leading: DVec3) -> DVec3 {
    /// The seconds in which an error shall shrink to 37 percent.
    const PATIENCE: f64 = 1.5;
    /// The same for a wrong spin.
    const REACTION: f64 = 0.4;
    /// The fastest turn, in radians per second.
    const FASTEST: f64 = 0.15;
    let world = self.app.world();
    let Attitude(now) = world.get(self.ship).expect("a ship");
    let Rigid(body) = world.get(self.ship).expect("a ship");
    // The horizon turns while the ship flies around the Earth.
    let horizon = now.attitude * DQuat::from(self.around().angles).inverse();
    let error = now.attitude.inverse() * horizon * target;
    // The shorter way, with the sign of our spins.
    let error = -(error * error.w.signum()).to_scaled_axis();
    let spin = (error / PATIENCE + leading).clamp_length_max(FASTEST);
    body.inertia * self.mass() * (spin - now.spin) / REACTION
}

/// What the ship offers to the air.
pub fn airframe(&self) -> &Airframe {
    let Wings(frame) = self.app.world().get(self.ship).expect("wings");
    frame
}

/// What the air does to the ship, for these positions of the rudders.
pub fn load_of_air(&self, controls: AirControls) -> AirLoad {
    let world = self.app.world();
    let frame = self.airframe();
    let Attitude(now) = world.get(self.ship).expect("a ship");
    let states = world.get::<AnimationStates>(self.ship);
    frame.load(&Posture {
        stream: self.around().stream,
        spin: now.spin,
        controls,
        states: &states.map_or_else(Vec::new, AnimationStates::states),
        stopping: DVec3::INFINITY,
        bulk: 0.0,
    })
}
```

The function `wanted` thinks in two stages. The error of the attitude should shrink within a second
or two, and that gives a spin. The difference between this spin and the present one should disappear
within 0.4 seconds, and that gives a torque. `load_of_air` asks the wing of Chapter 3 what the air
is doing at this moment. The rest is division:

```rust
/// Turns the ship toward an attitude during the next step. The attitude itself may
/// turn.
pub fn steer_to(&mut self, target: DQuat, leading: DVec3, step: f64) {
    let world = self.app.world();
    let rudders = *world.get::<Rudders>(self.ship).expect("a ship with wings");
    // The trim stays as it is.
    let mut straight = AirControls::default();
    let trim = AirControl::ElevatorTrim;
    straight.set(trim, rudders.level(trim));
    // What is left to do when all other rudders are straight.
    let still = self.load_of_air(straight).torque;
    let task = self.wanted(target, leading) - still;
    let mut set = rudders.set;
    let mut orders = [(Group::Main, 0.0); 3];
    for (axis, (control, groups)) in HANDS.into_iter().enumerate() {
        // The air is asked what a whole turn of this rudder would do.
        let mut one = straight;
        one.set(control, 1.0);
        let strength = (self.load_of_air(one).torque - still)[axis];
        let level = (task[axis] / strength).clamp(-1.0, 1.0);
        let level = if strength.abs() < 1.0 { 0.0 } else { level };
        set.set(control, level);
        // A rudder needs its time. The thrusters do what it cannot do yet.
        let now = rudders.level(control);
        let soon = now + (level - now).clamp(-step, step);
        let rest = task[axis] - soon * strength;
        let group = groups[usize::from(rest < 0.0)];
        let strongest = self.torque_of(group)[axis].abs();
        orders[axis] = (group, (rest.abs() / strongest).min(1.0));
    }
    let world = self.app.world_mut();
    world
        .get_mut::<Rudders>(self.ship)
        .expect("a ship with wings")
        .set = set;
    let mut state = SystemState::<Helm>::new(world);
    let mut helm = state.get_mut(world).expect("a valid world");
    for (group, level) in orders {
        helm.hold(self.ship, group, level);
    }
}

/// Flies for some seconds and turns the ship toward an attitude in the frame of the
/// horizon, which may change in every step. Ends early if there is none.
pub fn fly_as(
    &mut self,
    seconds: f64,
    mut target: impl FnMut(&mut Self) -> Option<DQuat>,
) {
    const STEP: f64 = 0.1;
    let mut last: Option<DQuat> = None;
    for _ in 0..(seconds / STEP).round() as u32 {
        let Some(target) = target(self) else { break };
        // In a curve the path turns, and the ship has to turn with it.
        let turned = last.map_or(DQuat::IDENTITY, |last| last.inverse() * target);
        last = Some(target);
        let leading = -turned.to_scaled_axis() / STEP;
        self.steer_to(target, leading, STEP);
        advance(self.app.world_mut(), STEP);
    }
}

/// The same with a wish.
pub fn fly(&mut self, seconds: f64, mut wish: impl FnMut(&Self) -> Option<Wish>) {
    self.fly_as(seconds, |flight| {
        wish(flight).map(|wish| flight.along_the_path(wish))
    });
}
```

The air is asked twice, once with straight rudders and once with one rudder pulled all the way. The
difference is what this rudder can do now. Near the ground this is a lot, and a small movement is
enough. High up it is nearly nothing, so the program pulls the rudder to its end and gives the rest
of the task to the thrusters. Nobody has to say when the air is thick enough. The change from
thrusters to surfaces happens by itself, as a matter of arithmetic.

The best use of this program is a **coordinated turn**. A ship that is banked by the angle $\phi$
has its lift tilted. The vertical part must carry the weight, and the rest pulls the ship around the
curve:

$$
L\cos\phi = mg, \qquad L\sin\phi = m\thinspace v\thinspace \dot\psi \quad\Rightarrow\quad \dot\psi = \frac{g\tan\phi}{v}.
$$

$\dot\psi$ is the rate at which the course changes. The program chooses the angle of attack from the
lift that is needed:

```rust
/// A level turn with a bank in degrees.
fn turn(orbiter: &Installation, glider: &Design, bank: f64) -> Result<(), Failure> {
    let start = Start {
        speed: 180.0,
        attack: 3.0,
        ..Start::default()
    };
    let mut flight = start.begin(orbiter)?;
    let wing = &glider.airframe.airfoils[0];
    let level = |flight: &Flight| {
        let around = flight.around();
        let pressure = around.stream.dynamic_pressure();
        // The lift carries the ship and stops every climb.
        let up = STANDARD_GRAVITY - 0.3 * around.velocity.y;
        let lift = flight.mass() * up / f64::to_radians(bank).cos();
        let needed = lift / (pressure * wing.area);
        let angles = (0..200).map(|tenth| f64::from(tenth) / 10.0);
        let mut enough = angles.filter(|degrees| {
            wing.profile
                .at(degrees.to_radians(), around.stream.mach)
                .lift
                > needed
        });
        Some(Wish {
            attack: enough.next().unwrap_or(20.0),
            bank,
        })
    };
    // More lift costs more drag, and that needs more thrust.
    let part = 0.1 + 0.06 * f64::to_radians(bank).cos().powi(-2);
    flight.throttle(Group::Main, part);
    flight.fly(20.0, level);
    let before = flight.around();
    flight.fly(10.0, level);
    let after = flight.around();
    let course =
        |around: &Surroundings| around.velocity.x.atan2(around.velocity.z).to_degrees();
    let turned = (course(&before) - course(&after)).rem_euclid(360.0) / 10.0;
```

```text
turns at 5 km with 180 m/s, flown by a program
  bank      speed   angle of attack   degrees per second   formula    radius
   15°    182 m/s              3.6°                 0.80      0.83   13049 m
   30°    180 m/s              4.4°                 1.76      1.80    5888 m
   45°    179 m/s              6.0°                 3.08      3.14    3330 m
   60°    184 m/s              8.8°                 5.16      5.28    2050 m
```

The turns agree with the formula to a few percent. The engines push a little into the curve as well,
and nobody asked them. With 60 degrees of bank, the pilot has twice their weight, because
$1/\cos 60° = 2$. At 184 meters per second, the circle has a diameter of four kilometers. The radius
grows with the square of the speed, so at 2000 meters per second it would be nearly 500 kilometers.
This is why ships do not fly curves in space, and only wide ones on their way home.

## In Orbiter

`CreateControlSurface` takes the kind of a surface, its area, its change of $c_L$, a place and the
axis on which it turns. The Delta-glider's elevator has 1.4 square meters and $\Delta c_L = 1.7$.
Its ailerons have 0.3 square meters each, 7.5 meters from the middle, and the trim has 0.3 square
meters.

The mode is a number with one bit for each surface, and a scenario has it in the line `AFCMODE`. It
is 0 by default: a ship comes into the world without a connection between its stick and its rudders.
If your glider does not listen in the air, look there first. The same line exists in our scenarios,
and a line `TRIM` of the Delta-glider, too.

The Delta-glider's autopilot for the atmosphere is a script, `Script/DG/aap.lua`. It holds an
altitude, a speed or a heading with exactly these surfaces. Chapter 11 of Volume 4 lets it fly.

## How we know

The surfaces are a part of the sixty golden cases of Chapter 3, each of them in several positions.
The way from a key to a rudder has a test of its own:

```rust
#[test]
fn rudders_listen_only_if_they_are_connected() {
    let (mut app, ship) = flight(5e3, 200.0);
    let level = |app: &App| {
        let rudders = app.world().get::<Rudders>(ship).expect("a ship with wings");
        rudders.level(AirControl::Elevator)
    };
    let pull = |app: &mut App, control| {
        let mut pilot = app.world_mut().get_mut::<Pilot>(ship).expect("a pilot");
        pilot.hold(control, 1.0);
        advance(app.world_mut(), 0.25);
    };
    let pitch = Control::Fire(Group::PitchUp);
    pull(&mut app, pitch);
    assert_eq!(level(&app), 0.0);
    app.world_mut()
        .get_mut::<Rudders>(ship)
        .expect("wings")
        .switch();
    // The way from the middle to the end takes a second.
    pull(&mut app, pitch);
    pull(&mut app, pitch);
    assert_eq!(level(&app), 0.5);
    pull(&mut app, Control::Raise(Lever::Trim));
    assert_eq!(level(&app), 0.25);
    let rudders = *app.world().get::<Rudders>(ship).expect("wings");
    assert_eq!(rudders.level(AirControl::ElevatorTrim), 0.0625);

    let mut notes = Notes::default();
    rudders.write(&mut notes);
    assert_eq!(notes.get("AFCMODE"), Some("7"));
    assert_eq!(notes.get("TRIM"), Some("0.062500"));
    let read = Rudders::read(&notes).expect("numbers");
    assert_eq!(
        (read.listening, read.set.level(AirControl::ElevatorTrim)),
        ([true; 3], 0.0625)
    );
}
```

And the pieces of a step have one. A flight in a thousand short steps and a flight in ten long ones
must arrive at the same altitude, to half a meter. The two formulas of this chapter, for the spring
and for the phugoid, are more than decoration. They were derived without looking at the code, and
the simulator agrees with both within a few percent.

## What it leaves out

- The program at the stick sees the exact state of the ship. A real autopilot has gyroscopes and
  pressure probes, with noise and delays.
- An elevator that is pulled at the stall still works. In reality it stands in the turbulent wake of
  the wing.
- The flaps of a real wing change its whole curve, and slats move the stall. The enum has an entry
  `Flap`, but no ship of the original uses it.
- Nothing breaks. The original's Delta-glider can lose a wing if the load becomes too high. The port
  does not have this damage yet.

## Summary

- If the lift attacks behind the center of mass, the ship returns to its angle by itself.
- The elevator and the trim choose the angle of attack at which the ship rests. In a glide, the
  angle decides the speed.
- The nose swings within seconds and is damped. The path swings with $T = \sqrt{2}\pi v/g$, without
  help from the pilot.
- The swing of the nose is stiff. The integrator cuts long steps into pieces that are short enough
  for it.
- A curve needs a bank. Its rate is $g\tan\phi/v$.
- A program can compute how much each rudder can do at the moment, and give the rest to the
  thrusters.

## Exercises

1. How long are the waves of a phugoid for a sailplane with 25 m/s, and for an airliner with 250
   m/s?
   *Hint:* one formula.
2. How large is the torque of the Delta-glider's elevator at 5 kilometers and 200 m/s, and that of
   both ailerons together? Compare with the weight of a car at the end of a lever of one meter. *Hint:*
   the places are in this chapter.
3. Trim a Delta-glider for 217 m/s and open its air brakes completely. Where is it after a minute,
   and what has happened to its speed? *Hint:* the function `operate` of the simulator opens a
   device, and the air brakes need two commands.
4. A ship has its lift *ahead* of its center of mass, and its torque per degree is as large as that
   of the Delta-glider in this chapter. How long does it take until an error of one degree has
   become 60 degrees? *Hint:* the equation of the spring with the other sign has the solution
   $\cosh(wt)$, and the period of the spring was 3.23 seconds.
5. At which dynamic pressure is the elevator of a Delta-glider as strong as its thrusters for the
   pitch? At which altitude is that with 200, 1000, 3000 and 7500 m/s? *Hint:* the design of the
   ship has the group `PitchUp`, and `Engine::torque` computes the torque of each thruster.
