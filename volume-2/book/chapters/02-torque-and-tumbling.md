# Chapter 2 · Torque and Tumbling

In 1985 the cosmonaut Vladimir Dzhanibekov unscrewed a wing nut on board the space station Salyut 7.
It flew off its bolt, spinning, and after a few seconds it turned over by itself, spun on, and
turned over again. No force had touched it.

The same happens to a Delta-glider that is left alone in a pitching turn. Our simulator will show
it, without a line of code that mentions it. All it needs is an answer to the question that Chapter
1 left open: an attitude follows from the angular velocity, but what does the angular velocity
follow?

**In this chapter you will learn:**

- why a push beside the center of mass both moves and turns a ship
- what a moment of inertia is, and why a ship has three of them
- how Euler's equations follow from the conservation of angular momentum
- why a turn about the middle axis is unstable
- how the Earth itself turns a long satellite
- how one integrator moves and turns a ship at the same time

## Torque

![One engine of two has failed. The other still accelerates the ship as before, and turns it.](../images/ch02-lever.svg)

A force $\mathbf{F}$ accelerates the center of mass by $\mathbf{F}/m$, wherever it acts on the ship.
This surprises many people, so let us say it again: the engine at the side accelerates the ship
exactly as much as one in the middle would. The turn comes in addition. It is not taken from the
motion.

What turns the ship is the **torque**. Its size is the force times the lever arm, the distance
between the center of mass and the line along which the force acts. As a vector it is
$\mathbf{r}\times\mathbf{F}$ in textbooks, with the place $\mathbf{r}$ of the engine as seen from
the center of mass. In the original's left-handed axes the factors change places, as they did for
the angular momentum of an orbit in Volume 1:

$$
\mathbf{M} = \mathbf{F}\times\mathbf{r}.
$$

The vector points along the axis about which the force wants to turn the ship, with the signs of
Chapter 1. Test it with the figure: the force points forward, along $z$, and the engine is to the
right, at positive $x$. So $\mathbf{M}$ points along $\mathbf{z}\times\mathbf{x}=\mathbf{y}$, and a
positive turn about $y$ brings the nose to the left. That is right, because the right engine pushes
the right side forward.

## Three moments of inertia

A torque changes the angular velocity as a force changes the velocity. What the mass is for the
force, the **moment of inertia** is for the torque. Each piece of the ship counts with its mass and
with the *square* of its distance from the axis:

$$
I = \sum_i m_i d_i^2.
$$

One factor of the distance is there because a piece farther out has to move faster. The other is
there because the torque reaches it with a longer lever. So a ton at the wing tip is much harder to
turn than a ton in the middle.

The distance depends on the axis, and so a ship has not one moment of inertia but one for every
axis. It could be worse. Every body, however crooked, has three axes at right angles to each other
for which the matter is simple: about them, torque and turn point in the same direction. They are
the **principal axes**, and their three moments say everything about all others. The original
assumes that they are the ship's own $x$, $y$ and $z$. For something that is symmetric from left to
right, this is nearly true.

Another convention helps. A ship burns fuel, and all its moments shrink with its mass. The original
stores the moments *per kilogram*, as $\mathbf{J} = \mathbf{I}/m$, in square meters. You can read
them as the square of a typical distance from the axis:

| Ship | $J_x$ (pitch) | $J_y$ (yaw) | $J_z$ (bank) |
|---|---|---|---|
| ShuttlePB | 2.28 | 2.31 | 0.79 |
| Delta-glider | 15.5 | 22.1 | 7.7 |
| ISS, in the file `Vessels/ISS.cfg` | 395 | 559 | 290 |

The Delta-glider is long and flat. Most of its mass is near the long axis, so it banks easily. It is
hardest to yaw, because then both the length and the wings are in the way. The torque is divided by
the mass, too, and from here on $\mathbf{T}$ is the torque per kilogram.

## Euler's equations

Now to the wing nut. Without a torque nothing should change. But what is "nothing"?

It is not the angular velocity. The quantity that a free body keeps is its **angular momentum**. Per
kilogram and in the axes of the ship, it is

$$
\mathbf{L} = (J_x w_x,\enspace  J_y w_y,\enspace  J_z w_z).
$$

As the three moments are different, $\mathbf{L}$ points in another direction than $\mathbf{w}$,
unless the ship turns about one of its principal axes.

Seen from outside, $\mathbf{L}$ is fixed. Now sit in the ship. It turns, and everything outside
seems to turn the other way, the stars as well as the vector $\mathbf{L}$. In the ship's axes
$\mathbf{L}$ therefore changes all the time, although nobody touches it. Its change per second is a
cross product, as the velocity of a point on a wheel is one: $-\mathbf{L}\times\mathbf{w}$ in our
left-handed axes. A torque adds to it:

$$
\dot{\mathbf{L}} = \mathbf{T} - \mathbf{L}\times\mathbf{w}.
$$

That is all. Written out for the three axes, these are **Euler's equations**:

$$
J_x \dot w_x = T_x - (J_y - J_z)\thinspace  w_y w_z,
$$

$$
J_y \dot w_y = T_y - (J_z - J_x)\thinspace  w_z w_x,
$$

$$
J_z \dot w_z = T_z - (J_x - J_y)\thinspace  w_x w_y.
$$

In a textbook the brackets have the opposite sign, because its $\mathbf{w}$ has. Look at the last
terms. They are zero for a body like a ball, where all moments are equal. They are zero, too, if
only one of the three rates is not zero, so a clean turn about a principal axis goes on forever. In
all other cases each pair of rates changes the third one. A ship that yaws *and* banks begins to
pitch.

## Tumbling

"A clean turn goes on forever" is true, and it does not help, because nothing is clean. Let the
Delta-glider pitch with $w$ about $x$, and give it a tiny yaw and a tiny bank. Then $\dot w_x$ is a
product of two tiny numbers, and $w_x$ stays $w$. For the other two, Euler's equations say

$$
\dot w_y = \frac{J_x - J_z}{J_y}\thinspace  w\thinspace  w_z, \qquad \dot w_z = \frac{J_y - J_x}{J_z}\thinspace  w\thinspace  w_y.
$$

Each of them feeds the other. If $J_x$ is the middle one of the three moments, both factors are
positive. A little yaw makes bank, the bank makes more yaw, and both grow like money in a bank, with
the rate

$$
\lambda = w \sqrt{\frac{(J_y - J_x)(J_x - J_z)}{J_y J_z}}.
$$

At 10 degrees per second the disturbance of the Delta-glider doubles every 7 seconds. If $J_x$ is
the largest or the smallest moment, one of the factors is negative. Then the yaw makes bank and the
bank *removes* yaw, and the disturbance only goes around in a small circle.

![A Delta-glider pitching with 10 degrees per second and a hundredth of that in yaw, without any torque. It turns over again and again.](../images/ch02-tumble.svg)

At first nothing seems to happen. The yaw doubles and doubles again, but from almost nothing. After
40 seconds it is large enough to matter, and in the next 20 the ship turns over. Now it pitches with
the *opposite* sign: in its own axes the turn has reversed. For somebody outside it still turns the
same way around, but its belly is where its back was.

Growth says how it begins. For the whole story there is a picture. A free ship keeps two numbers,
the length of $\mathbf{L}$ and the energy of its turn:

$$
E = \frac{1}{2}\left(\frac{L_x^2}{J_x} + \frac{L_y^2}{J_y} + \frac{L_z^2}{J_z}\right).
$$

In the space of the three components of $\mathbf{L}$, the first makes a sphere, and the second an
ellipsoid. The tip of $\mathbf{L}$ has to be on both, so it moves along the line where they cut each
other.

![Every curve is a free tumble of a Delta-glider, drawn as the path of its angular momentum in the ship's own frame. Around two axes the paths are closed loops. Through the third they part.](../images/ch02-sphere.svg)

Around the largest and the smallest axis the lines are small loops, and what begins near them stays
there. Around the middle axis they are not loops at all. A path that comes near this axis is led
away again, over to the other side of the sphere, where it comes near the opposite end of the axis.
This is the wing nut, at one glance.

## The Earth turns a ship

There is one torque that needs no engine. The lower end of a long ship is nearer to the Earth than
its upper end, and is pulled a little more. If the ship is tilted, this difference turns it toward
the vertical. It is the same tide that pulls the oceans, and that has turned the Moon until it
always shows us the same side.

With the unit vector $\mathbf{e}$ toward the center of the Earth, in the ship's axes, the torque per
kilogram is

$$
\mathbf{T} = \frac{3\mu}{r^3}\thinspace  (\mathbf{J}\mathbf{e}) \times \mathbf{e}.
$$

In a low orbit, this is at most a few hundred-thousandths of a newton meter per kilogram for a
Delta-glider, far less than any thruster gives. But it never stops, and it costs nothing. In April
1984 the Space Shuttle *Challenger* left a satellite in orbit that had no thrusters and no
gyroscopes: the Long Duration Exposure Facility, LDEF, a big drum covered with experiments. It was
built so that the tide kept its long axis vertical. It stayed like this for nearly six years, until
another Shuttle brought it home in January 1990.

![The long axis of LDEF swings about the vertical like a very slow pendulum. A large swing takes longer than a small one.](../images/ch02-gradient.svg)

A pendulum without friction swings forever, so LDEF had a damper that slowly took the swing away.
The original has a number for it, `GravityGradientDamping`. The file of LDEF sets it to 10, and the
Delta-glider has 20. It only works together with the Earth's torque.

## In Orbiter

The class `RigidBody` in `Rigidbody.cpp` has a function `EulerInv_full`, and its comment gives
Euler's equations as we have them. The integrators in `BodyIntegrator.cpp` treat position, velocity,
attitude and spin together, stage by stage. Three decisions are worth knowing:

- **Thrust and torque of the engines are computed once per frame** and stay the same during the
  stages. But the thrust turns with the ship. Gravity is computed again at every stage.
- **The Earth's torque is off** unless the user switches on the option `DistributedVesselMass`. It
  is also off when a frame covers more than a tenth of an orbit.
- **During very long steps**, when the ship follows its ellipse (Volume 1, Chapter 18), the last
  terms of Euler's equations are left out. The spin stays as it is, and nothing tumbles.

As a last resort, the spin is limited to $100\pi$ radians per second. The comment in the source
calls this 100 Hz, but it is 50 turns per second.

## In Rust

What a ship is for a torque fits into a small structure, in the new module `rigid`:

```rust
/// What a ship is for a torque.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidBody {
    /// The moments of inertia about the ship's three axes, per kilogram, in m².
    /// C++: `RigidBody::pmi`.
    pub inertia: DVec3,
    /// How strongly every spin is braked while planets turn the ship, in seconds.
    /// C++: `RigidBody::tidaldamp`.
    pub damping: f64,
}

impl RigidBody {
    /// The angular momentum per kilogram, along the ship's axes, in m²/s.
    pub fn angular_momentum(&self, spin: DVec3) -> DVec3 {
        self.inertia * spin
    }

    /// The energy of the turn per kilogram, in J/kg.
    pub fn energy(&self, spin: DVec3) -> f64 {
        spin.dot(self.angular_momentum(spin)) / 2.0
    }

    /// Euler's equations: the change of the spin per second under a torque per kilogram,
    /// in N·m/kg. C++: `RigidBody::EulerInv_full`.
    pub fn angular_acceleration(&self, torque: DVec3, spin: DVec3) -> DVec3 {
        (torque - self.angular_momentum(spin).cross(spin)) / self.inertia
    }
}
```

The cross product of `glam` does what its formula says, whatever hands the axes have. We only have
to put the factors into the right order. The Earth's torque is just as short:

```rust
/// The torque per kilogram with which a planet turns the ship, and the loss of spin
/// that goes with it. `planet` is the way to its center, along the ship's axes.
/// C++: `RigidBody::GetTorque`.
// DIVERGES: the original limits the loss for the sake of its integrators, in two
// places and in two ways, one of which mixes up seconds and their inverse. No ship
// reaches it.
pub fn tide(&self, planet: DVec3, mu: f64, spin: DVec3) -> DVec3 {
    let down = planet.normalize();
    let strength = 3.0 * mu / planet.length().powi(3);
    let twist = (self.inertia * down).cross(down);
    (twist - self.angular_momentum(spin) * self.damping) * strength
}
```

The integrators need nothing new. In Volume 1 we wrote them for anything that implements the trait
`Motion`: something that can be moved on with a constant rate. We now have a second thing of this
kind, the attitude together with the spin:

```rust
/// How a ship points, and how it turns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turning {
    /// Takes a direction from the ship's axes to those of the global frame.
    /// C++: `StateVectors::Q`, `R`.
    pub attitude: DQuat,
    /// The angular velocity about the ship's own axes, in radians per second.
    /// C++: `StateVectors::omega`.
    pub spin: DVec3,
}
```

```rust
/// The change of a [`Turning`] per second.
#[derive(Clone, Copy, Debug)]
pub struct TurnRate {
    /// The change of the attitude. It is not an attitude itself.
    pub attitude: DQuat,
    /// The change of the spin, in rad/s².
    pub acceleration: DVec3,
}

impl RigidBody {
    /// How a turn goes on under a torque per kilogram.
    pub fn rate(&self, turning: Turning, torque: DVec3) -> TurnRate {
        TurnRate {
            attitude: change(turning.attitude, turning.spin),
            acceleration: self.angular_acceleration(torque, turning.spin),
        }
    }
}

impl Motion for Turning {
    type Rate = TurnRate;

    // DIVERGES: the original turns the attitude by one small angle after the other and
    // makes it a unit again each time. The order in which it does so costs all of its
    // methods their high order.
    fn moved(self, rate: TurnRate, time: f64) -> Self {
        Self {
            attitude: self.attitude + rate.attitude * time,
            spin: self.spin + rate.acceleration * time,
        }
    }
}
```

You know `change` from Chapter 1. The rate of an attitude is four plain numbers. We add them like
any other numbers, and only at the end of a step we make the attitude a unit quaternion again. The
original does it differently: it nudges the attitude stage by stage and corrects its length each
time. We will see what that costs.

Turning and falling belong together, because an engine pushes to where the nose points. Do we need a
third implementation, for both? No. Two motions at once are a motion, too:

```rust
/// Two motions at once are a motion, too.
impl<A: Motion, B: Motion> Motion for (A, B) {
    type Rate = (A::Rate, B::Rate);

    fn moved(self, rate: Self::Rate, time: f64) -> Self {
        (self.0.moved(rate.0, time), self.1.moved(rate.1, time))
    }
}
```

With these few lines the seven integrators of the Runge-Kutta kind know how to move and turn a ship
at the same time. The four symplectic ones also want the trait `Kicked` from Volume 1, Chapter 9.
They change place and velocity in turns. For a body that rotates this means: its attitude goes on
with a constant spin, and then the torque changes the spin.

```rust
impl Kicked for Turning {
    fn drifted(self, time: f64) -> Self {
        Self {
            attitude: self.attitude * turn(self.spin * time),
            ..self
        }
    }

    fn kicked(self, rate: TurnRate, time: f64) -> Self {
        Self {
            spin: self.spin + rate.acceleration * time,
            ..self
        }
    }
}
```

That makes all eleven. This is what the traits were for.

A step of a whole ship looks like this. A `Craft` is the body, the push and torque of its engines,
and the switch for the Earth's torque. The fourth part, the `load`, is what the air and the ground
do to a ship. In this volume there is none:

```rust
/// The flight and the turn of a ship at the end of the step.
/// C++: `RigidBody::Update`.
pub fn after_with(
    self,
    turning: Turning,
    craft: &Craft,
    field: &Field,
    long_steps: LongSteps,
) -> (Self, Turning) {
    /// For a longer part of a revolution, the torque of a planet is left out.
    const LONGEST_TIDE: f64 = 0.1;
    /// Thirty parts per revolution keep the error of a long burn small.
    const PARTS_PER_REVOLUTION: f64 = 30.0;

    let step = field.step;
    let part = self.part_of_revolution(step);
    let tides = craft.tides && part <= LONGEST_TIDE;
    if craft.is_adrift() && (!tides || self.is_long(field)) {
        // Nothing connects the way with the turn.
        let flight = self.after_any(field, long_steps);
        return (flight, craft.body.spun(turning, step));
    }
    let Some(Plan { method, substeps }) = plan(step, turning.spin.length() * step)
    else {
        // It turns so fast that its push goes everywhere, and that means nowhere.
        let spin = turning.spin + craft.torque / craft.body.inertia * step;
        let flight = self.after_any(field, long_steps);
        return (flight, Turning { spin, ..turning });
    };
    let needed = (part * PARTS_PER_REVOLUTION).ceil().min(MOST_PARTS);
    let substeps = substeps.max(needed as u32);
    let part = step / f64::from(substeps);
    let mu = field.bodies[self.center].mu;
    let start = (self.state, turning);
    let (state, turning) = (0..substeps).fold(start, |state, number| {
        let begin = f64::from(number) * part;
        let rate = |time, (course, turning): (StateVector, Turning)| {
            let attitude = turning.attitude.normalize();
            let time = begin + time;
            let pull = field.acceleration(self.center, time, course.position);
            let planet = attitude.inverse() * -course.position;
            let tide = match tides {
                true => craft.body.tide(planet, mu, turning.spin),
                false => DVec3::ZERO,
            };
            let aligned = Turning {
                attitude,
                ..turning
            };
            let [push, torque] = craft.pushed(time, course, aligned);
            let fall = Rate {
                velocity: course.velocity,
                acceleration: pull + attitude * push,
            };
            (fall, craft.body.rate(turning, torque + tide))
        };
        match craft.load {
            Some(load) => follow(load, state, [begin, part], method, rate),
            None => step_of(method, state, part, rate),
        }
    });
    (Self { state, ..self }, turning)
}
```

If nothing pushes and the Earth's torque is off, the way does not care about the turn. Then the ship
falls as in Volume 1, and turns by itself in `spun`. This keeps every flight of Volume 1 exactly as
it was, down to the last digit. If something pushes, or if the Earth turns the ship, both go through
the integrator as a pair. (Steps that are very long are an exception. We come to them below.)

In the world, the ship gets four components: `Attitude` and `NextAttitude`, which are to each other
as `State` and `NextState`, then `Rigid` with the body, and `Push`:

```rust
/// A ship that turns on its way.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct Turner {
    pub(crate) traveler: Traveler,
    pub(crate) attitude: &'static Attitude,
    pub(crate) next: &'static mut NextAttitude,
    pub(crate) rigid: &'static Rigid,
    pub(crate) mass: &'static Mass,
    pub(crate) push: &'static Push,
    pub(crate) winged: Winged,
    pub(crate) shod: Shod,
    pub(crate) stowed: Option<&'static Stowed>,
}

/// A ship that flies by itself: it is not docked to another one, no other one carries it,
/// if it carries something, this does not move its center of mass, and it follows no track.
type Alone = (
    With<Ship>,
    Without<Landed>,
    Without<Company>,
    Without<FliesWith>,
    Without<AttachedTo>,
    Without<Stowed>,
    Without<Playing>,
);

/// Moves and turns all these ships to the end of the step.
fn fly(
    integration: Res<Integration>,
    tides: Res<Tides>,
    mut voyage: Voyage,
    mut ships: Query<Turner, Alone>,
    mut commands: Commands,
) {
    for mut ship in &mut ships {
        // Only a ship without feet ends its flight when its center reaches the ground.
        let flight = if ship.shod.feet.is_some() {
            voyage.flight_of(&ship.traveler)
        } else {
            voyage.begin(&mut ship.traveler)
        };
        if let Some(flight) = flight {
            let mass = mean_mass(ship.mass.0, ship.push.burned);
            let field = voyage.field();
            let member = Member {
                frame: Frame::default(),
                mass,
                body: ship.rigid.0,
            };
            let passage = voyage.passage(&flight, ship.push.force.length() / mass);
            let outside = passage
                .map(|passage| passage.outside(&ship.winged, &ship.shod, &member))
                .filter(|outside| !outside.is_empty());
            let craft = Craft {
                body: ship.rigid.0,
                push: ship.push.force / mass,
                torque: ship.push.torque / mass,
                tides: tides.0,
                load: outside.as_ref().map(|outside| outside as &dyn Load),
            };
            let turning = ship.attitude.0;
            let (flight, turning) =
                flight.after_with(turning, &craft, field, integration.0);
            ship.next.0 = turning;
            let flight = flight.from_strongest(field);
            if let Some(contact) = voyage.buried(&flight) {
                let mu = field.bodies[flight.center].mu;
                let stand = passage.zip(ship.shod.feet);
                let (landed, standing) = crash(&contact, stand, [mass, mu]);
                if let Some(standing) = standing {
                    commands.entity(ship.traveler.ship).insert(standing);
                }
                voyage.stop(&mut ship.traveler, &contact, landed);
                continue;
            }
            voyage.end(&mut ship.traveler, flight);
        }
    }
}
```

Three pieces of this system are for Volume 3: `Winged` are the wings of the ship, `Shod` are its
feet, and `outside` is everything that touches them. For a ship in empty space, `outside` is `None`,
and `buried` finds nothing. The type `Alone` says which ships this system moves: those that stand on
the ground, or are tied to another ship, or repeat a recorded flight belong to other systems, which
come later.

`Voyage` contains what this system shares with `fall`, its brother for points. Every system in the
phase `Forces` may add something to `Push`, and at the end of the step it is set back to zero.
Nobody does so yet. That changes in the next chapter.

A push is in newtons, and a `Craft` wants it per kilogram, so the system divides by the mass. The
function `mean_mass` knows that a ship becomes lighter while it pushes. Chapter 4 explains it.

## At work

The program leaves three ships alone. Each turns about each of its axes with 10 degrees per second,
and with a hundredth of that about the other two:

```rust
/// When a free ship turns over that began to turn about `axis`, in seconds. `None` if it
/// does not in ten minutes.
fn turns_over(ship: RigidBody, axis: DVec3) -> Option<f64> {
    const STEP: f64 = 0.1;
    let disturbance = DVec3::ONE - axis;
    let start = Turning {
        attitude: DQuat::IDENTITY,
        spin: (axis * 10.0 + disturbance * 0.1) * DEGREE,
    };
    let later = |turning: &Turning| Some(ship.spun(*turning, STEP));
    std::iter::successors(Some(start), later)
        .take(6000)
        .position(|turning| turning.spin.dot(axis) < 0.0)
        .map(|steps| steps as f64 * STEP)
}
```

```text
Left alone with 10 degrees per second and a hundredth of it beside:
                axis  J, m²  doubles in   turns over after
  ShuttlePB     x      2.3       25.4 s      158.9 s
  ShuttlePB     y      2.3        never        never
  ShuttlePB     z      0.8        never        never
  Delta-glider  x     15.5        7.2 s       52.3 s
  Delta-glider  y     22.1        never        never
  Delta-glider  z      7.7        never        never
  ISS           x    395.0       12.2 s       86.0 s
  ISS           y    559.0        never        never
  ISS           z    290.0        never        never
```

All three turn over if they pitch, and none if it yaws or banks. The ShuttlePB takes its time,
because its two large moments are nearly the same.

The original has a scenario for this, *The rotation model*. A Delta-glider tumbles wildly in it. We
load it into our world, tell the world what a Delta-glider is, and let it run at 60 frames per
second:

```text
SH-02 from the scenario `The rotation model`:
  time     w_x     w_y     w_z   energy  momentum and where it points
   0 s  -125.7   -37.2    48.1   44.700    37.484  [-0.0123, 0.4474, 0.8942]
   1 s   -32.7   -83.6   126.1   44.700    37.484  [-0.0123, 0.4474, 0.8942]
   2 s   108.8   -53.8    77.3   44.700    37.484  [-0.0123, 0.4474, 0.8942]
   3 s   134.7   -22.4    12.8   44.700    37.484  [-0.0123, 0.4474, 0.8942]
   4 s   130.7   -30.0   -33.6   44.700    37.484  [-0.0123, 0.4474, 0.8942]
   5 s    67.7   -75.2  -112.6   44.700    37.484  [-0.0123, 0.4474, 0.8942]
   6 s   -89.6   -65.9   -97.4   44.700    37.484  [-0.0123, 0.4474, 0.8942]
   7 s  -133.1   -25.8   -23.6   44.700    37.484  [-0.0123, 0.4474, 0.8942]
   8 s  -133.5   -25.0    21.5   44.700    37.484  [-0.0123, 0.4474, 0.8942]
   9 s   -93.9   -63.6    93.6   44.700    37.484  [-0.0123, 0.4474, 0.8942]
  10 s    61.6   -77.1   115.7   44.700    37.484  [-0.0123, 0.4474, 0.8942]
  11 s   130.0   -31.2    36.2   44.700    37.484  [-0.0123, 0.4474, 0.8942]
  12 s   134.8   -22.0   -10.9   44.700    37.484  [-0.0123, 0.4474, 0.8942]
```

The first three columns are the rates that the pilot sees, in degrees per second. They change all
the time. The energy, in joules per kilogram, does not. The angular momentum does not, either:
neither its length nor the direction in which it points among the stars, which are the last three
numbers. Remember that no line of code asks for this. It follows from Euler's equations and from the
attitude, and it holds only if the two fit together.

## How finely do we have to look?

A frame at a high time warp can be minutes long, and a ship tumbles many times in it. How large may
one part of a step be? We measure it. A Delta-glider tumbles for an hour, and the parts of the best
integrator cover this angle each:

```text
An hour of tumbling in parts of this size, with RK8:
  angle    energy   momentum
    90°      7e-5       3e-5
    60°      9e-7       5e-7
    40°      6e-8       3e-8
    20°     2e-10      8e-11
    10°     3e-13      2e-13
```

At 20 degrees, the energy is right to two parts in ten billion, after an hour of tumbling. At 90
degrees the error is hundreds of thousands of times larger. The original aims at 20 degrees, too,
but it never makes more than ten parts. If the ship turns by more than 200 degrees per frame, the
parts get larger and larger, and the tumble gets out of hand. The limit protects the frame rate. Our
computers are faster, so we allow a thousand parts:

```rust
/// The widest turn, in radians, that one part of a step may cover.
const WIDEST: f64 = std::f64::consts::PI / 9.0;
/// The largest number of parts into which a step is divided.
const MOST_PARTS: f64 = 1000.0;

/// A method and a number of parts for a step in which a ship turns by `turn` radians.
/// `None` if it turns so often that nobody can see how it points.
// DIVERGES: the original never takes more than ten parts. At a high time warp a fast
// tumble gets out of hand there.
fn plan(step: f64, turn: f64) -> Option<Plan> {
    let needed = (turn / WIDEST).ceil();
    let plan = Plan::choose(step, turn);
    (needed <= MOST_PARTS).then(|| Plan {
        substeps: plan.substeps.max(needed as u32),
        ..plan
    })
}

impl RigidBody {
    /// The turn of a ship that is left alone, after some time. If it turns more than
    /// fifty times in between, it stays as it is.
    pub fn spun(&self, turning: Turning, time: f64) -> Turning {
        let Some(Plan { method, substeps }) = plan(time, turning.spin.length() * time)
        else {
            return turning;
        };
        let part = time / f64::from(substeps);
        (0..substeps).fold(turning, |turning, _| {
            let rate = |_, turning| self.rate(turning, DVec3::ZERO);
            method.step(turning, part, rate).normalized()
        })
    }
}
```

And beyond that? Then the ship turns more than fifty times from one frame to the next. Nobody can
see how it points, and we leave it as it is. When the time warp goes down, it tumbles on with the
right energy and the right angular momentum.

## LDEF

The last lines of the program put LDEF into its orbit, 10 degrees off the vertical, and print its
largest swing in the first revolution, and then after each of five days:

```text
LDEF, 10 degrees off the vertical, its largest swing now and after each day:
  without damping  10.0°  10.0°  10.0°  10.0°  10.0°  10.0°
  with damping     11.3°   2.9°   1.3°   0.9°   0.9°   0.8°
```

Without the damper it swings on, and after five days there is no sign of a numerical error. With it,
the swing is gone after three days. A little less than one degree remains, and Exercise 5 asks why.

## How we know

The original's functions are the first judge. Euler's equations agree with `EulerInv_full` to 14
digits. For the integrators there is a surprise. If we nudge the attitude as the original does,
eight of its ten methods agree with ours to the last digit, in twenty steps with the Earth's torque.
A second test asks how good each method is:

```rust
#[test]
fn a_turn_keeps_the_order_of_its_method() {
    const TIME: f64 = 20.0;
    let start = Turning {
        attitude: DQuat::IDENTITY,
        spin: DVec3::new(0.4, 0.3, -0.2),
    };
    let end = |method: Method, steps: u32| {
        let part = TIME / f64::from(steps);
        let rate = |_, turning| GLIDER.rate(turning, DVec3::ZERO);
        (0..steps).fold(start, |now, _| method.step(now, part, rate).normalized())
    };
    // Half the step makes the error 2^order times smaller.
    let truth = end(Method::Rk8, 2000).attitude;
    let order = |error: &dyn Fn(u32) -> DQuat, steps| {
        let [wide, narrow] =
            [steps, 2 * steps].map(|n| (error(n) - truth).length());
        (wide / narrow).log2()
    };
    for (method, expected, steps) in [
        (Method::Rk2, 2.0, 400),
        (Method::Rk4, 4.0, 100),
        (Method::Rk5, 5.0, 100),
        (Method::Rk6, 6.0, 40),
        (Method::Rk7, 7.0, 40),
        (Method::Rk8, 8.0, 30),
    ] {
        let measured = order(&|steps| end(method, steps).attitude, steps);
        assert!((measured - expected).abs() < 0.5, "{method:?}: {measured}");
    }
    // The best method with the nudges of the original.
    let nudged = |steps: u32| {
        let part = TIME / f64::from(steps);
        let step = |now, _| Method::Rk8.step(now, part, nudge);
        (0..steps).fold(Nudged(start), step).0.attitude
    };
    let measured = order(&nudged, 400);
    assert!((measured - 2.0).abs() < 0.1, "nudged: {measured}");
}
```

The original would fail this one. A method of order 8 should make an error 256 times smaller if the
steps are half as long. With nudges it is only four times smaller, even with the best method: the
attitude never gets better than second order. Ours keeps the order that is in the name. So the
difference between the two is not an accident, and we know its size.

The other tests need no original. A free ship keeps its energy and its angular momentum in steps of
any length. If a ship turns while it pushes, its velocity goes around in a circle. After a full turn
it stands still again, but somewhere else, and we can compute by hand where:

```rust
#[test]
fn a_ship_that_turns_while_it_pushes_goes_in_a_circle() {
    // There is a planet, but it does not pull. The ship turns once in ten seconds.
    let spin = DVec3::Y * TAU / 10.0;
    let turning = Turning {
        attitude: DQuat::IDENTITY,
        spin,
    };
    let craft = Craft {
        push: DVec3::Z * 5.0,
        ..ADRIFT
    };
    let away = Flight {
        center: 0,
        state: StateVector {
            position: DVec3::X * 1e7,
            velocity: DVec3::ZERO,
        },
    };
    for step in [0.02, 0.5, 10.0] {
        let mut field = earth(step);
        field.bodies[0].mu = 0.0;
        let steps = (10.0 / step) as u32;
        let (end, _) = (0..steps).fold((away, turning), |(flight, turning), _| {
            flight.after_with(turning, &craft, &field, LongSteps::Ellipse)
        });
        // After a full turn it has no speed, but it is somewhere else.
        let speed = end.state.velocity.length();
        assert!(speed < 1e-4, "{step} s: {speed:e}");
        let away = end.state.position - away.state.position;
        // The first half of the turn pushes it to the left, and the second only
        // stops it.
        let expected = -DVec3::X * 5.0 / spin.y * 10.0;
        assert!(away.distance(expected) < 1e-4, "{step} s: {away}");
    }
}
```

## What it leaves out

- The principal axes are the ship's axes, always. When a ship has burned its fuel or docked to
  another one, this is not quite true. Chapter 15 finds the axes of two ships together.
- A real ship bends, and its fuel sloshes. That takes energy, but no angular momentum. Exercise 3
  shows what comes of it.
- The world does not yet know which ship has which moments of inertia. Every ship gets the
  original's guess for one that says nothing about itself, 20, 20 and 10 square meters. The next
  chapter changes that.

## Summary

- A force beside the center of mass accelerates the ship as if it were in the center, and adds the
  torque $\mathbf{F}\times\mathbf{r}$.
- A ship has three moments of inertia. The original stores them per kilogram, in square meters.
- A free ship keeps its angular momentum, not its angular velocity. In the axes of the ship, this
  gives Euler's equations.
- A turn about the axis with the middle moment is unstable, and the ship turns over again and again.
- The Earth pulls at the lower end of a ship a little more, which can keep a satellite upright.
- A pair of motions is a motion. Our integrators move and turn a ship at once, and keep their order.

## Exercises

1. A Delta-glider of 15 tons has two main engines with 160 kilonewtons each, one meter to the left
   and one meter to the right. The left one fails. How long does it take until the ship has turned
   by 90 degrees? You may leave out the last terms of Euler's equations. *Hint:* the angular
   acceleration is constant.
2. Make the disturbance of the pitching Delta-glider a hundred times smaller. How much later does it
   turn over? First guess it from the formula for $\lambda$, then change the program. *Hint:* how
   long does it take until something has grown by a factor of 100?
3. The glider in *The rotation model* is not quite stiff. Its wings bend, and slowly the energy of
   its turn becomes heat. How does it turn in the end, how fast, and how much energy has it lost by
   then? *Hint:* for a given $\mathbf{L}$, about which axis is the energy smallest? The first
   American satellite, Explorer 1, was built to spin about its long axis, and did not do so for
   long.
4. Between the planets, a ship tumbles with 10 degrees per second, at a time warp of 10,000 and 60
   frames per second. How large are the parts of a step in the original, and how many parts do we
   need? *Hint:* the original makes at most ten.
5. Why does LDEF not hang exactly vertical in the end? Compute the angle. *Hint:* its damper brakes *every*
   turn, as seen from the stars. But a satellite that always points to the Earth turns once per
   revolution.
