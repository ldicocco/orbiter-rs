# Chapter 14 · Docking

On October 26, 1968, Georgy Beregovoy flew his Soyuz to another one, which had been launched without
a crew. The automatic system brought the ships to within 200 meters. Then he took over. It was dark,
and of the target he saw little more than its lights. He came closer, to a few dozen meters, but the
ships did not want to fit together. When most of the propellant for the small thrusters was gone, he
had to give up.

What was wrong was not the distance, and not the speed. One of the two ships was upside down.

After Chapter 13 you are where he was: one hundred meters away, and nearly at rest. Orbital
mechanics has no more surprises for you. What is left is a matter of six numbers that must all
become zero at the same time, three for the place and three for the attitude. He had forgotten one
of them.

**In this chapter you will learn:**

- how a docking port is described by a point and two directions
- how to compute the six errors that a pilot has to correct
- how one small screen shows ten centimeters and a kilometer
- how a radio finds the right port
- when two ports catch each other, at every speed of the clock
- how a program flies the last 250 meters

## Two ports

![Two ports before docking. The approach directions point at each other, and the up directions are parallel.](../images/ch14-ports.svg)

A port has a place on its ship, a direction $\mathbf{d}$ that points out of the ship, and a
direction $\mathbf{u}$ at a right angle to it that says which side is up. When two ships are docked,
the places are the same, the $\mathbf{d}$ are opposite, and the $\mathbf{u}$ are parallel. This
fixes one ship on the other completely. It is also the reason why Beregovoy could not dock: a port
without a $\mathbf{u}$ would not have cared.

So where is the center of the other ship then, and how is it turned? In Volume 1 we had a tool for
such questions, the `Frame`: a set of axes with a place and a rotation. A port is one. Its $z$ axis
is $\mathbf{d}$, its $y$ axis is $\mathbf{u}$, and $x$ points to the right.

Now go from the center of the own ship to the center of the other one, in three steps. The first
frame leads to the own port. There, turn around by half a circle about the up direction, because the
other port looks at you. The third step leads from the other port back to the center of its ship:

```rust
impl Port {
    /// The axes of the port in those of its ship: x to the right, y up, z away from the
    /// ship.
    pub fn frame(&self) -> Frame {
        let axes =
            DMat3::from_cols(self.up.cross(self.direction), self.up, self.direction);
        Frame {
            origin: self.place,
            rotation: DQuat::from_mat3(&axes),
        }
    }
}

/// The axes of another ship in those of the own one, when its port `other` is docked to the
/// port `own`. C++: `Vessel::RelDockingPos`.
pub fn mated(own: &Port, other: &Port) -> Frame {
    // The ports have one place and one "up", and they look at each other.
    let half_a_turn = Frame {
        origin: DVec3::ZERO,
        rotation: DQuat::from_xyzw(0.0, 1.0, 0.0, 0.0),
    };
    own.frame() * half_a_turn * other.frame().inverse()
}
```

Three frames, one line. The original writes out all nine elements of the rotation matrix for this,
in twenty-seven lines.

## The six errors

Before that, the ports are apart, and the pilot has to know what is wrong. Everything is measured in
the axes of the own port, because this is where the pilot looks and where the thrusters push.

![The errors of a ship before a port, seen from above. The path is the line that the port sends out, straight ahead. The offset is the way to it, and the aim is the angle to its direction.](../images/ch14-errors.svg)

The **way** is the vector from port to port. Its length is the distance. But a pilot who flies along
this vector comes to the port from the side. The right line is the **path**, which leaves the other
port straight ahead, along its $\mathbf{d}$. The ship flies it in the opposite direction. So the
pilot wants to know where the path is: how far beside the own port, and how far above or below it.
This is the **offset**, two numbers.

The next two numbers are the **aim**. By how much must the nose turn to the right, and by how much
up, to look along the path? And the last one is the **roll**, the angle between the two up
directions.

With the velocities it is the same, but there is a trap. If the station turns, its port moves, and
the path moves like the hand of a clock. A ship that wants to stay on it has to fly along the
circle. So the velocity that a pilot needs is not the difference of the velocities of the two ships.
It is the velocity as seen by somebody who sits on the station and turns with it. The method
`velocity_at` gives the velocity that the place of the own port would have if it belonged to the
station, and this is what we subtract. (A `Site` is a port somewhere in space: its `Frame`, its
velocity and the spin of its ship.)

```rust
/// How a port stands to the port that it shall meet: in its own axes, x to the right, y up
/// and z forward. When everything is zero, the ships are docked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach {
    /// The way to the other port, in meters.
    pub way: DVec3,
    /// Where the approach path is, beside and above the own port, in meters.
    pub offset: DVec2,
    /// The own velocity as seen from the other port, in m/s.
    pub velocity: DVec3,
    /// How far to turn to the right and up to look along the path, in radians.
    pub aim: DVec2,
    /// How far to roll to the right after that, in radians.
    pub roll: f64,
    /// The own spin as seen from the other port, in rad/s.
    pub spin: DVec3,
}

impl Approach {
    /// Compares two ports. C++: the first half of `Instrument_Docking::UpdateDraw`.
    // DIVERGES: the original takes the difference of two places half a second apart for
    // the velocity. A ship that turns seems to move there. And its second angle does
    // not know the first one, which matters only if both are large.
    pub fn new(own: &Site, other: &Site) -> Self {
        let into = |direction| own.frame.direction_from_parent(direction);
        let way = own.frame.point_from_parent(other.frame.origin);
        // Along the path, one flies against the direction of the other port.
        let path = into(other.frame.rotation * DVec3::NEG_Z);
        let up = into(other.frame.rotation * DVec3::Y);
        let velocity = own.velocity - other.velocity_at(own.frame.origin);
        Self {
            way,
            // The place where the path goes through the plane of the own port.
            offset: (way - path * (way.z / path.z)).truncate(),
            velocity: into(velocity),
            aim: DVec2::new(path.x.atan2(path.z), path.y.clamp(-1.0, 1.0).asin()),
            roll: up.x.atan2(up.y),
            spin: into(own.spin - other.spin),
        }
    }

    /// The distance between the ports, in meters.
    pub fn distance(&self) -> f64 {
        self.way.length()
    }

    /// How fast this distance becomes shorter, in m/s.
    pub fn closing(&self) -> f64 {
        self.velocity.dot(self.way.normalize_or_zero())
    }

    /// The angle between the port and the path, in radians.
    pub fn tilt(&self) -> f64 {
        (self.aim.x.cos() * self.aim.y.cos())
            .clamp(-1.0, 1.0)
            .acos()
    }
}
```

`path.x.atan2(path.z)` is the angle to the right of the $z$ axis, and the arcsine of `path.y` is the
angle above the plane of $x$ and $z$. If the nose turns to the right by the first angle and then up
by the second one, it looks along the path.

> [!NOTE]
> **Different from the original.** The original writes down where the other port is, as seen from
> the ship, and half a second later again, and takes the difference for the velocity. But when you
> turn the nose, this place changes as well, even if the ship does not move at all. The display
> shows a velocity that does not exist. Our program computes it from the velocities.

## Four powers of ten on a small screen

An approach begins at a kilometer and ends at ten centimeters. If a screen had to show both on the
same scale, the last meter would be a tenth of a pixel. The solution is a scale on which every step
is ten times as large as the last one:

![The Docking MFD 62 meters before the port. The cross marks the path, the X marks the direction of the path, the arrow in the middle the motion to the side, and the triangle at the edge the roll.](../images/ch14-screen.svg)

The four circles stand for 1, 10, 100 and 1000 meters, and the center for ten centimeters or less. A
distance $s$ is drawn at the radius

$$
\frac{R}{4}\left(\log_{10} s + 1\right),
$$

where $R$ is the radius of the outer circle. The button `SCL` makes everything ten times finer. For
velocities the same circles stand for 0.1, 1, 10 and 100 meters per second, and for the angles they
are an ordinary scale up to 20 degrees.

```rust
/// The three marks that have to come to the middle, and the arrow for the drift.
fn aim(sketch: &mut Sketch, scales: Scales, approach: &Approach) {
    // Where the path is. Its cross is green within the corridor.
    let limit = corridor(approach.distance());
    let is_inside = approach.offset.length() < limit;
    sketch.ink = if is_inside { GREEN[0] } else { RED[0] };
    if limit < 1000.0 {
        sketch.circle(CENTER, scales.distance(limit) * RADIUS);
    }
    let away = approach.offset.length();
    let path = approach.offset.normalize_or_zero() * scales.distance(away);
    let reach =
        |middle: f64| [-0.5, 0.5].map(|arm| (middle + arm).clamp(-1.125, 1.125));
    sketch.line(reach(path.x).map(|x| on_dial(x, path.y)));
    sketch.line(reach(path.y).map(|y| on_dial(path.x, y)));

    // To where the ship moves sideways.
    let drift = approach.velocity.truncate();
    let length = scales.speed(drift.length());
    if length > 0.0 {
        let way = drift.normalize() * length;
        let tip = on_dial(way.x, way.y);
        let back = (CENTER - tip).normalize() * CELL.y;
        let side = back.perp() * 0.3;
        sketch.ink = YELLOW[0];
        sketch.line([CENTER, tip, tip + back + side, tip + back - side, tip]);
    }

    // To where the port has to look.
    let aim = approach.aim / scales.angle();
    if aim.abs().max_element() <= 1.0 {
        /// The arms of the X are as long as those of the cross.
        const ARM: f64 = 0.5 * std::f64::consts::FRAC_1_SQRT_2;
        let is_good = approach.tilt() < 2.5_f64.to_radians();
        sketch.ink = if is_good { WHITE[0] } else { RED[0] };
        for slope in [-1.0, 1.0] {
            let end = |arm: f64| on_dial(aim.x + arm, aim.y + arm * slope);
            sketch.line([end(-ARM), end(ARM)]);
        }
    }

    // Where the other ship has its "up". The number means nothing before the X is right.
    if approach.tilt() < 5.0_f64.to_radians() {
        let is_good = approach.roll.abs() < 2.5_f64.to_radians();
        sketch.ink = if is_good { WHITE[0] } else { RED[0] };
        let finer = if scales.shift > 0.0 { 10.0 } else { 1.0 };
        let angle = (approach.roll * finer).clamp(-PI, PI);
        let base = 1.0 - CELL.y / RADIUS;
        let corners = [(0.0, 1.0), (-0.07, base), (0.07, base)];
        sketch.area(corners.map(|(beside, length)| {
            let (sin, cos) = (angle + beside).sin_cos();
            on_dial(length * sin, length * cos)
        }));
    }
}
```

Now you can read the picture. The path is 2.5 meters to the right and 84 centimeters below, so the
cross stands there. The X says that the nose has to turn three degrees to the left and 1.5 down. The
triangle says that the ship has to roll six degrees to the left. The small arrow says that the ship
drifts to the left, away from the path. On the right, `DST` is the distance and `CVEL` the closing
velocity.

The recipe follows from the picture:

1. Turn the ship until the X is in the middle.
2. Roll until the triangle is on top.
3. Move the ship with the small thrusters until the cross is in the middle, too.
4. Go forward, slowly, and keep everything there.

The order matters. The port of a Delta-glider is ten meters before the center of the ship. If you
turn the nose, the port moves to the side, and the cross with it. Whoever moves first and turns then
has to move again.

The colors help. The cross is green in a cone around the path, and red outside of it:

![The corridor in which the cross is green has a half angle of 5 degrees. Heights and lengths have the same scale.](../images/ch14-corridor.svg)

## How fast?

A ship of mass $m$ whose thrusters push with the force $F$ brakes with $a = F/m$. To stop within the
distance $s$ it may have at most the speed

$$
v = \sqrt{2 a s}.
$$

![A Delta-glider that brakes with its small thrusters can stop in time below the orange line. The blue line is a rule of thumb.](../images/ch14-braking.svg)

Nobody flies on this line, because it leaves no time for a mistake. A good rule is a hundredth of
the distance per second: at 100 meters one meter per second, at ten meters ten centimeters. In the
last meters you need a lowest speed, or you will never arrive, and five centimeters per second is
fine.

The rule has a pleasant side. The ratio of speed and distance is always the same, so you always have
the same hundred seconds before you would hit something.

## The right port

The Space Station of the original has five ports. How does the display know which one you mean?

It listens. A station has a **transponder** (`XPDR`), a transmitter that says its name on a certain
channel, up to a thousand kilometers away. And every port can have a radio beam, the **instrument
docking system** (`IDS`), which can be heard at up to 20 kilometers. Each of them has its own
channel. There are 640 channels between 108.00 and 139.95 megahertz, in steps of 0.05, and a pilot
finds the numbers in the documents of the mission.

How strong is such a signal? A transmitter sends the same power through every sphere around it, and
the surface of a sphere grows with the square of its radius. So the strength falls with the square
of the distance. We measure it in units of the weakest signal that a receiver can still hear:

```rust
/// The range of a transponder, in meters. C++: `Nav_XPDR`.
pub const TRANSPONDER_RANGE: f64 = 1000e3;
/// The range of the radio beam of a port, if nobody says otherwise. C++: `Nav_IDS`.
pub const BEACON_RANGE: f64 = 20e3;
/// The range of the transmitters at landing pads and runways. C++: `Nav_VTOL`, `Nav_ILS`.
pub const GROUND_RANGE: f64 = 30e3;

/// How strong a transmitter is at a distance. From 1 on a receiver hears it.
/// C++: `Nav::FieldStrength`.
// DIVERGES: near the end of the range, between 0.9 and 1.1, the original throws dice.
pub fn strength(range: f64, distance: f64) -> f64 {
    (range / distance.max(1.0)).powi(2)
}

/// How many of the five bars on the screen are full. C++: `Instrument_Comms::UpdateDraw`.
pub fn bars(strength: f64) -> usize {
    (1..5)
        .take_while(|&bars| strength.ln() >= 2.0 * f64::from(bars))
        .count()
        + 1
}
```

A cockpit has several receivers. The Delta-glider has four, `NAV1` to `NAV4`, and a display for
them, the mode `COM/NAV`. Its button `SC>` looks for the next channel on which somebody sends.

In the Docking MFD, the button `NAV` chooses the receiver. If this one hears the beam of a port, the
display shows everything about this port. If it hears only a transponder, it knows the ship and
nothing about its ports, and shows only the distance of its center and the closing velocity. When
you are nearer than 100 meters, the button `VIS` finds the next free port by itself. This is what a
pilot sees through the window.

## Gates in the sky

The head-up display has a third mode for the same task. Press `H` until it says `DOCK`. Behind this
word it names the signal that leads the way, as the Docking MFD does.

![The docking mode of the head-up display. The gates lead to the port, 50 meters apart. A square marks the station, and the circle with the cross marks the direction in which the ship flies relative to it.](../images/ch14-gates.svg)

In front of the port stand ten gates, each 14 meters wide and 10 meters high. A second line under
the upper edge says which side is up. If you fly through all of them, you arrive at the port. After
Chapter 9 this is a small piece of code, because a gate is only four points in the frame of the
port:

```rust
/// Ten gates in front of a port, through which the ship has to fly. A second line
/// under the upper edge says where the top is. C++: `BoxCoord`.
// DIVERGES: the original draws only those gates that are on the glass with all
// corners.
fn gates(&self, sketch: &mut Sketch, port: Frame) {
    /// The distance from gate to gate, in meters.
    const STEP: f64 = 50.0;
    let place = |[x, y]: [f64; 2], away: f64| {
        let corner = port.point_to_parent(DVec3::new(x, y, away));
        self.finder.direction(corner).map(DVec2::from)
    };
    for number in 1..=10 {
        let away = f64::from(number) * STEP;
        let corners = [[-7.0, 5.0], [7.0, 5.0], [7.0, -5.0], [-7.0, -5.0]];
        let top = [[-7.0, 4.0], [7.0, 4.0]];
        if let [Some(a), Some(b), Some(c), Some(d)] =
            corners.map(|at| place(at, away))
            && let [Some(left), Some(right)] = top.map(|at| place(at, away))
        {
            sketch.outline([a, b, c, d]);
            sketch.line([left, right]);
        }
    }
}
```

And this is how it looks from a real cockpit:

![The scenario of this chapter in the simulator. The gates lead from the left to the first port of the station. The display on the left shows the same errors as numbers and marks, and the one on the right shows the receivers.](../images/screens/ch14-approach.png)

## When a port takes hold

How does the simulator notice that two ports have met? The first idea is to compare their places
after every step. If they are nearer than half a meter, the ships are docked.

This would work, but the ships would jump by half a meter each time. The original waits a little
longer. When the ports are within half a meter and still come closer, it remembers this. When it
looks again, and they are still within half a meter but now move apart, the best moment has just
passed, and it docks them.

But what happens when the clock runs fast? With fifty pictures per second and a hundredfold speed
there are two seconds between two looks. A ship with one meter per second is one meter before the
port at the first look, and one meter behind it at the second one. It has flown through the port,
and nobody has seen it.

The same problem appears in every game with fast bullets. The answer is not to look at places, but
at the way between them. During a short step the ship flies along a straight line, so we can compute
when it was nearest. If the way to the other port is $\mathbf{w}$ now and the velocity is
$\mathbf{v}$, then a moment $t$ ago the way was $\mathbf{w} + \mathbf{v}t$. Its length is smallest
where it is at a right angle to $\mathbf{v}$:

$$
(\mathbf{w} + \mathbf{v}\thinspace t) \cdot \mathbf{v} = 0, \qquad t = -\frac{\mathbf{w} \cdot \mathbf{v}}{v^2}.
$$

If this moment was within the last step, the ports have just passed each other, and we know how near
they were:

```rust
/// What a port accepts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Capture {
    /// Everything that comes close enough, as in the original.
    #[default]
    Forgiving,
    /// Only what a real port could catch.
    Strict,
}

impl Capture {
    /// The distance at which a port takes hold, in meters. C++: `MIN_DOCK_DIST`.
    pub const REACH: f64 = 0.5;

    /// Whether the ports have met during the last `step` seconds.
    // DIVERGES: the original compares the places at the end of every step, and looks at one
    // other ship in each. At a high time warp a ship flies through the port and nothing
    // happens.
    pub fn holds(self, approach: &Approach, step: f64) -> bool {
        let Approach { way, velocity, .. } = *approach;
        // When they were closest, as seconds before now.
        let since = -way.dot(velocity) / velocity.length_squared();
        if !(0.0..step).contains(&since) {
            return false;
        }
        let closest = way + velocity * since;
        closest.length() < Self::REACH
            && match self {
                Self::Forgiving => true,
                Self::Strict => approach.is_gentle(closest),
            }
    }
}
```

A program lets a thousand ships fly straight through a port and counts how many of them are caught,
by the rule of the original and by this one:

```text
 m/s  step, s  original  forgiving  strict
0.05     0.02      1000       1000    1000
0.05        2      1000       1000    1000
0.05      200         0       1000    1000
   5     0.02      1000       1000       0
   5     0.15       333       1000       0
   5        2         0       1000       0
```

At an ordinary speed of the clock both rules agree. At long steps the original loses ships, and then
all of them.

> [!NOTE]
> **Different from the original.** Our ports catch a ship at every time warp. And we look at all
> free ports in every step. The original looks at one other ship in each step, so in a world with
> fifty ships its turn comes once in fifty steps.

### Good pilots only

Look at the fourth line of the table. A ship that flies through the port with five meters per
second, which is 18 kilometers per hour, is docked. In the simulator, a moment later, it hangs there
straight and still. The original does not ask for the speed, and it does not ask for the angle
either. You could dock sideways.

This is friendly to beginners, so we keep it. But a real port is not so patient. For the docking
system of the Space Station there is a public standard, so that ships from different countries fit.
It says what a port must be able to catch. We have taken its limits as a second set of rules:

```rust
impl Approach {
    /// Whether a real docking system could catch this, when the other port is
    /// `closest`. The limits are those of the International Docking System Standard,
    /// revision F, table 3.3.1.1-2. New: the original has no limits.
    // A ship may also be slower than the standard likes. It has to push then, and it can.
    fn is_gentle(&self, closest: DVec3) -> bool {
        const OFFSET: f64 = 0.10;
        const CLOSING: f64 = 0.10;
        const SIDEWAYS: f64 = 0.04;
        const ANGLE: f64 = 4.0_f64.to_radians();
        const SPIN: f64 = 0.20_f64.to_radians();
        closest.length() <= OFFSET
            && self.velocity.z.abs() <= CLOSING
            && self.velocity.truncate().length() <= SIDEWAYS
            && self.tilt() <= ANGLE
            && self.roll.abs() <= ANGLE
            && self.spin.truncate().length() <= SPIN
            && self.spin.z.abs() <= SPIN
    }
}
```

Ten centimeters to the side, ten centimeters per second, four degrees. Start the simulator with
`--strict-docking`, and it accepts nothing else. That is the last column of the table.

## In Orbiter

`MfdDocking.cpp` has the display, `Nav.cpp` the radios, and `Vessel::PostUpdate` the search for
ports. A port is a `PortSpec` with a pointer to the ship that is docked there, called `mate`, and
the number of the port on its side. Both ships have such an entry, and the functions `Dock` and
`Undock` must always change both.

If a pilot opens the port with `Ctrl` and `D`, the ships push each other away, together with 20
centimeters per second. Each ship gets a part of it, the lighter one more, so that the common center
does not change its motion. For one second after this the port does not catch anything. Without this
pause it would catch the same ship again at once.

## In Rust

A pair of pointers that must agree is an invitation for mistakes. What if one ship disappears from
the world? In our program, being docked is a component of the port, and both ports have one. An
observer keeps them together:

```rust
/// The port to which a port is docked. Both ports always have this component, and each
/// one names the other. C++: `PortSpec::mate`, `matedock`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockedTo(pub Entity);

/// When a port has let another one go, in seconds of the simulation. C++: `undock_t`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Released(f64);

/// What the ports accept.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DockingRules(pub Capture);

/// If one port lets go, or disappears with its ship, the other one is free, too.
fn let_go(
    removed: On<Remove<DockedTo>>,
    ports: Query<(&DockedTo, Option<&PartOf>)>,
    mut commands: Commands,
) {
    let port = removed.entity;
    let Ok((&DockedTo(other), _)) = ports.get(port) else {
        return;
    };
    // The other one can be on its way out, as well.
    if ports.get(other).is_ok_and(|(back, _)| back.0 == port) {
        commands.entity(other).try_remove::<DockedTo>();
    }
    if let Ok((_, Some(&PartOf(ship)))) = ports.get(port) {
        commands.queue(move |world: &mut World| regroup(world, ship));
    }
}
```

If the component leaves one port, for whatever reason, the observer takes it from the other one. It
does not matter whether a pilot has pressed a key, or whether the ship with this port was removed
from the world with all its parts. There is one place in the program that knows the rule, and it
cannot be forgotten. What `regroup` does is the subject of the next chapter.

Display and head-up display have to answer the same question: to which port do I lead? So there is
one type for the answer, and both use it:

```rust
/// How an instrument finds the port to which it shall lead. C++: `NAV`, `VIS`, `DIRECT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guide {
    /// What this receiver hears. The first one is 0.
    Receiver(usize),
    /// The free port that the pilot sees nearby.
    Sight,
    /// A ship that the pilot has chosen.
    Ship(Entity),
    /// A port that the pilot has chosen.
    Port(Entity),
}

impl Default for Guide {
    fn default() -> Self {
        Self::Receiver(0)
    }
}

/// Where a guide leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goal {
    /// The ship.
    pub ship: Entity,
    /// The port, if anything is known about it.
    pub port: Option<Entity>,
    /// What the instruments call it.
    pub name: String,
    /// How it was found.
    pub source: Source,
}

impl Guide {
    /// Reads the guide of a display from its notes in a scenario. A ship can have the
    /// number of a port behind its name. C++: `HUD_Docking::ReadParams`.
    pub(crate) fn read(
        notes: &Notes,
        target: &str,
        find: &dyn Fn(&str) -> Option<Entity>,
    ) -> Self {
        if notes.get("VIS").is_some() {
            return Self::Sight;
        }
        let Some(target) = notes.get(target) else {
            let number = notes.get("NAV").and_then(|text| text.trim().parse().ok());
            return Self::Receiver(number.unwrap_or(0));
        };
        match target.split_once(char::is_whitespace) {
            Some((ship, _)) => find(target)
                .map(Self::Port)
                .or_else(|| find(ship).map(Self::Ship)),
            None => find(target).map(Self::Ship),
        }
        .unwrap_or_default()
    }

    /// Writes it down. C++: `HUD_Docking::WriteParams`.
    pub(crate) fn write(
        self,
        notes: &mut Notes,
        target: &str,
        name: &dyn Fn(Entity) -> String,
    ) {
        let [mut receiver, mut sight, mut goal] = [None, None, None];
        match self {
            Self::Receiver(number) => receiver = Some(number.to_string()),
            Self::Sight => sight = Some(String::new()),
            Self::Ship(thing) | Self::Port(thing) => goal = Some(name(thing)),
        }
        notes.put("NAV", receiver);
        notes.put("VIS", sight);
        notes.put(target, goal);
    }

    /// Where it leads, for a pilot who wants to dock with the port `own`.
    pub fn goal(self, cockpit: Cockpit, own: Option<Entity>) -> Option<Goal> {
        /// How near a port must be to be seen, in meters.
        const IN_SIGHT: f64 = 100.0;
        let (port, source) = match self {
            Self::Receiver(_) => {
                let (_, channel) = self.receiver(cockpit)?;
                let sender = cockpit.signal(channel)?.sender;
                let (ship, port, source) = match sender {
                    Sender::Port { ship, port } => (ship, Some(port), Source::Beam),
                    Sender::Transponder(ship) => (ship, None, Source::Transponder),
                    // Nobody can dock on the ground.
                    Sender::Station { .. } => return None,
                };
                return Some(Goal {
                    ship,
                    port,
                    name: sender.name(cockpit),
                    source,
                });
            }
            Self::Sight => {
                let own = own?;
                let near = || cockpit.nearest_port(own, cockpit.ships());
                let seen = || near().filter(|(_, away)| *away < IN_SIGHT);
                let port = cockpit.docked_to(own).or_else(|| Some(seen()?.0));
                (port?, Source::Sight)
            }
            Self::Port(port) => (port, Source::Choice),
            Self::Ship(ship) => {
                return Some(Goal {
                    ship,
                    port: None,
                    name: cockpit.name(ship).to_owned(),
                    source: Source::Choice,
                });
            }
        };
        let ship = cockpit.ship_of(port)?;
        let number = cockpit.ports(ship).position(|other| other == port)? + 1;
        Some(Goal {
            ship,
            port: Some(port),
            name: format!("D-{number:02} {}", cockpit.name(ship)),
            source,
        })
    }

    /// The number of the receiver, beginning with 1, and its channel.
    pub fn receiver(self, cockpit: Cockpit) -> Option<(usize, Channel)> {
        let Self::Receiver(number) = self else {
            return None;
        };
        Some((number + 1, *cockpit.receivers().get(number)?))
    }

    /// The next receiver, or the first one again.
    pub fn next_receiver(self, cockpit: Cockpit) -> Self {
        let count = cockpit.receivers().len().max(1);
        match self {
            Self::Receiver(number) => Self::Receiver((number + 1) % count),
            _ => Self::default(),
        }
    }
}
```

A `Sender` is a port with a beam, the transponder of a ship, or a station on the ground, which is of
no use here. `Guide` is an enum, and each kind has the data that it needs: a receiver has a number,
a choice has a ship or a port, and a look out of the window needs nothing. The original has an
integer for the kind, and beside it variables for all kinds, of which most are not valid at any
time. When you press the button `HUD`, the program copies one small value from one instrument to the
other. And two functions, `read` and `write`, are enough for the scenarios of both.

> [!NOTE]
> **Different from the original.** The button `TGT` of the original asks for the name of a ship and
> the number of a port. Here it shows a list of ships, and takes the free port that is nearest at
> this moment. The original also throws dice when a signal is close to the limit of its range. We do
> not, because a flight must have the same result each time.

## At work

The scenario `near-the-station.scn` puts a Delta-glider 250 meters before the station. It is 14
meters beside the path and 9 below it, looks 8 degrees to the side and 5 down, and one wing hangs
down by 12 degrees. The program `ch14_docking` flies it to the port. First it asks what the
receivers hear:

```text
NAV1  137.40 MHz  IDS D-01 ISS
NAV2  131.30 MHz  XPDR ISS
NAV3  108.00 MHz  -
NAV4  108.00 MHz  -
```

The first channel is that of port 1, and the second is that of the station itself.

The pilot of this flight is a small function that looks at the six errors ten times per second, as
you would. For every error it decides how fast this error should shrink, and fires a thruster if it
does not:

```rust
/// The groups of thrusters for one of the six errors: the first one pushes to the positive
/// side.
type Pair = [Group; 2];

/// Fires one of two groups. The strength is 1 where the push has to be as large as
/// possible.
fn fire(pilot: &mut Pilot, [plus, minus]: Pair, strength: f64) {
    let group = if strength < 0.0 { minus } else { plus };
    pilot.hold(Control::Fire(group), strength.abs());
}

/// Turns the ship to the path: right, up, and around the nose.
fn turn(pilot: &mut Pilot, approach: &Approach) {
    let Approach {
        aim, roll, spin, ..
    } = *approach;
    // The errors and how fast they become smaller.
    let errors = [
        (aim.x, -spin.y, [Group::YawRight, Group::YawLeft]),
        (aim.y, spin.x, [Group::PitchUp, Group::PitchDown]),
        (roll, spin.z, [Group::BankRight, Group::BankLeft]),
    ];
    for (error, rate, pair) in errors {
        // A tenth of the error in a second, but never more than two degrees.
        let wanted = (0.1 * error).clamp(-0.035, 0.035);
        fire(pilot, pair, 10.0 * (wanted - rate));
    }
}

/// Moves the ship to the path and along it.
fn shift(pilot: &mut Pilot, approach: &Approach, push: f64) {
    let Approach {
        way,
        offset,
        velocity,
        ..
    } = *approach;
    let sideways = 0.02 * offset;
    let sideways = sideways.clamp_length_max(0.3);
    // A hundredth of the distance in a second, if the ship is in the corridor.
    let is_inside = offset.length() < corridor(approach.distance());
    let ahead = if is_inside {
        (0.01 * way.z).max(0.05)
    } else {
        0.0
    };
    let missing = sideways.extend(ahead) - velocity;
    for (missing, pair) in missing.to_array().into_iter().zip([
        [Group::Right, Group::Left],
        [Group::Up, Group::Down],
        [Group::Forward, Group::Back],
    ]) {
        fire(pilot, pair, missing / push);
    }
}
```

It has the same problem as you: the small thrusters turn the ship or move it, but not both at once.
So it follows the recipe. As long as the attitude is wrong by more than about one degree, it turns.
Then it moves, and it goes forward only inside of the corridor.

```text
    s        m   right      up   right      up    roll   ahead sideways
    0   250.55  -15.60    5.92     6.8     6.5   -12.0  -0.000   0.000
   60   195.48   -9.02    4.77    -0.6    -0.4     0.9   1.972   0.209
  120   106.51   -3.44    1.04    -1.0    -0.1    -1.1   1.075   0.073
  180    57.22   -0.92    0.31     0.4     0.0     0.4   0.651   0.018
  240    30.89   -0.22    0.09     0.2     0.0     0.1   0.312   0.005
  300    16.72   -0.15    0.02    -1.0    -0.1    -0.6   0.169   0.003
  360     8.99   -0.14    0.01     0.1     0.0     0.1   0.091   0.003
  420     4.90   -0.04    0.01     0.4     0.1     0.9   0.050   0.001
  480     1.90    0.00    0.00     0.4    -0.0    -0.3   0.050   0.000
  518     0.01   -0.00   -0.00    -0.6    -0.2    -0.5   0.050   0.000
docked, with 2.5 kg of fuel
```

The first line does not say 14, 9, 8 and 5, because the errors are measured in the axes of the own
port, and these are rolled by 12 degrees. After a minute the errors of the attitude are small, and
the ship flies to the path from the side. After four minutes it is within 25 centimeters of it,
although it is still 30 meters away. Then it creeps along the path. You can see the hundredth of the
distance per second in the column `ahead`, and the five centimeters per second at the end.

In the three columns for the attitude you see a ship that is never quite right. When the angle has
grown to one degree, the program corrects it, and then it grows again. Real ships do this, too. It
is called a *deadband*, and it saves fuel.

The program flies with the strict rules, and the port has accepted it. The whole approach took less
than nine minutes and two and a half kilograms of fuel, for a ship of nearly 17 tons.

Now it is your turn:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/near-the-station.scn
```

The key `/` on the number pad switches the small thrusters between turning and moving, and the panel
on the right side of the window says what they do. Do not hurry. If you lose the overview, brake
until `CVEL` is zero, and start again from the top of the recipe.

## How we know

**The fit.** The oracle docks ships with all kinds of ports in the code of the original, and a test
compares place and attitude of the other ship. Another test goes the opposite way. It puts a ship
where `mated` says, on a ship that flies and turns, and computes the approach. All errors must be
zero, the velocities as well:

```rust
#[test]
fn ships_fit_together_as_in_the_original() {
    for case in cases(&section("docking", "mated")) {
        let [own, other] = ["own", "other"].map(|key| port(&case[key]));
        let frame = mated(&own, &other);
        assert_near(frame.origin, numbers(&case["place"]), 1e-13);
        for (axis, name) in [(DVec3::X, "x"), (DVec3::Y, "y"), (DVec3::Z, "z")] {
            assert_near(frame.rotation * axis, numbers(&case[name]), 1e-13);
        }
    }
}
```

**The signs.** With six numbers there are six chances to confuse left and right, and no golden
vector helps, because the pilot has to like the result. So a test puts a ship before a port with one
error after the other, and says in words what the pilot should do:

```rust
#[test]
fn six_numbers_say_what_is_wrong() {
    // 50 meters before the port, too far left and too high.
    let place = DVec3::new(-2.0, 1.0, -50.0);
    let velocity = DVec3::new(0.1, 0.0, 0.5);
    let straight = approach(place, velocity, DVec3::ZERO);
    assert_eq!(straight.offset, DVec2::new(2.0, -1.0));
    assert_eq!(straight.way.z, 50.0);
    assert_eq!((straight.aim, straight.roll), (DVec2::ZERO, 0.0));
    assert!((straight.closing() - 0.503_4).abs() < 1e-4);

    // The nose three degrees too far to the left. In this left-handed world that is a
    // positive turn about y.
    let angle = 3_f64.to_radians();
    let yawed = approach(place, velocity, DVec3::Y * angle);
    assert!((yawed.aim.x - angle).abs() < 1e-12, "{}", yawed.aim);
    assert!((yawed.tilt() - angle).abs() < 1e-12);
    // The path is still one meter below, but it looks nearer to the side.
    assert!((yawed.offset.y + 1.0).abs() < 1e-12);

    // With the nose too high it has to go down.
    let nose_up = approach(place, velocity, DVec3::X * angle);
    assert!((nose_up.aim.y + angle).abs() < 1e-12, "{}", nose_up.aim);
    // With the right wing down it has to roll to the left.
    let rolled = approach(place, velocity, DVec3::Z * angle);
    assert!((rolled.roll + angle).abs() < 1e-12, "{}", rolled.roll);
    // Whoever looks away sees the path behind.
    let away = approach(place, velocity, DVec3::Y * PI);
    assert!((away.aim.x.abs() - PI).abs() < 1e-12);
}
```

When this test was written, two of its lines were wrong and the code was right. It is easy to say
"the nose is too high, so the number is positive". But the number says where to go, not where you
are.

**The catch.** The same ship flies to a port with steps of 20 milliseconds, one second and 30
seconds. It must be docked each time, and be at the same place afterward.

**The flight.** The program above uses everything together: the radio, the guide, the errors, the
thrusters and the strict rules. If one sign were wrong, it would fly away from the station.

## What it leaves out

- Whoever misses the port flies through the station. The original knows no collisions between ships,
  and in this volume neither do we. Volume 3, Chapter 11 changes that.
- Real ports are springs and dampers. They catch, swing, pull the ships together and close a dozen
  hooks, which takes minutes. Here all this is one moment.
- The exhaust of the thrusters pushes the station. Real ships brake with thrusters that point to the
  side in the last meters, to protect the solar panels.
- Ports that can be closed. The port of the Delta-glider is under its nose cone. The display of the
  original warns the pilot of a closed cone, but neither program asks for it when the ports meet.

## Summary

- A port is a frame: a place, the direction out of the ship, and up. Two docked ports have the same
  place, look at each other, and agree about up.
- Six errors stand between a ship and a port: two for the place beside the path, one for the
  distance, and three for the attitude. They are measured in the axes of the own port.
- Turn first, then move. Fly with a hundredth of the distance per second.
- A logarithmic scale shows a kilometer and ten centimeters in one picture.
- The strength of a radio signal falls with the square of the distance.
- To notice a meeting, do not compare places after each step. Compute the nearest point of the way.

## Exercises

1. Two Delta-gliders dock nose to nose. Where is the center of the other one, and where is its right
   wing? Think first, then ask `mated`. *Hint: the up directions are parallel.*
2. How long does an approach take that follows the rule of thumb, from 250 meters and from one
   kilometer? Why did the program need longer? *Hint: if the speed is a hundredth of the distance,
   the distance shrinks like $e^{-t/100}$.*
3. A pilot forgets the recipe. The nose points three degrees to the side, the pilot moves the ship
   until the cross is in the middle, and then turns until the X is in the middle, too. Where is the
   cross now? *Hint: only the place of the port matters, and it is ten meters before the center.*
4. A station sends its name and the beam of a port on the same channel. What does the display show,
   and at which distance does this change? *Hint: a receiver hears the strongest signal.*
5. The rule of the original works if it sees the ship once in the last half meter before the port
   and once in the first half meter behind it. Up to which speed does this always work, and from
   which speed on never, with 50 pictures per second and a time warp of 1, 10, 100 and 1000? *Hint:
   compare the way in one step with half a meter and with a whole one.*
