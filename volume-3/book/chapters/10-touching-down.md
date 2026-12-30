# Chapter 10 · Touching Down

A ship of twenty-four tonnes stands on a runway and pushes down with 240 kilonewtons. The runway
pushes back with exactly the same force. How does it know how much? It does not. It gives way, by a
fraction of a millimeter, until the two forces agree.

A simulator does the same thing with more generous numbers. The wheels sink a few centimeters into a
ground that is made of springs, and everything else follows from that: standing, rolling, braking,
bouncing, and lying on the belly when somebody has forgotten the wheels.

**In this chapter you will learn:**

- how three springs and three dampers become a landing gear
- why a hard landing is measured in meters per second and not in tonnes
- how wheels rub, and why brakes work less well than one would think
- why a ship creeps down a slope that it should stand on
- how to compute stiff springs without short frames
- what "landed" means, and how a ship gets into this state and out of it

![A Delta-glider on its wheels. It stands ten centimeters lower than it would without its weight.](../images/screens/ch10-wheels.png)

## Three springs

![The forces on a rolling ship. Each contact point has a normal force, which depends on how deep the point is in the ground, and a friction force against the motion.](../images/ch10-gear.svg)

A ship touches the ground with points, its **feet**. Take one of them. If it is $x$ meters below the
surface, the ground pushes it away with the force

$$
N = k x + c\thinspace  \dot x.
$$

The first part is a spring with the stiffness $k$. The second part is a damper: it works against the
motion, and takes away energy as long as something moves. The Delta-glider's three legs have
$k = 10^6$ newtons per meter and $c = 10^5$ newtons per meter per second each. Real landing gears
have pistons with gas and oil in them, but the idea is the same. The gas is the spring, and the oil
is the damper.

In the program, a foot is these two numbers, a place, and two coefficients of friction that we need
later:

```rust
/// A point with which a ship can touch the ground. Behind it there is a spring.
/// C++: `TOUCHDOWNVTX`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    /// Where it is, in the axes of the ship.
    pub place: DVec3,
    /// How hard the spring pushes, in newtons per meter.
    pub stiffness: f64,
    /// How much it brakes, in newtons per m/s.
    pub damping: f64,
    /// The coefficient of friction to the side, or for a wheel whose brake is pulled.
    /// C++: `mu`.
    pub grip: f64,
    /// The coefficient of friction in the direction in which a wheel rolls.
    /// C++: `mu_lng`.
    pub roll: f64,
}

/// Everything with which a ship can touch the ground. It stands on the first three of its
/// feet: the nose, the left and the right one. C++: `Vessel::SetTouchdownPoints`.
#[derive(Clone, Debug, PartialEq)]
pub struct Gear {
    feet: Vec<Foot>,
    /// Straight away from the plane of the first three. C++: `touchdown_nm`.
    up: DVec3,
    /// How far each of them sinks in per newton of weight, in m/N. C++: `compression`.
    softness: DVec3,
}
```

A ship can have as many feet as it wants. The first three of them are the legs on which it stands.
(A freighter in Volume 4 has four, and needs one idea more.) The others are the ends of the wings,
the fins, the nose: everything that should not touch the ground, and sometimes does.

How does it stand? Each leg $i$ sinks in by some depth $x_i$ and carries $k_i x_i$. Nothing moves if
the three together carry the weight, and if their torques cancel each other in both directions,
along the ship and across it:

$$
\sum_i k_i x_i = mg, \qquad \sum_i a_i\thinspace  k_i x_i = 0, \qquad \sum_i b_i\thinspace  k_i x_i = 0.
$$

$a_i$ and $b_i$ say how far the leg is from the center of mass, ahead and to the side. These are
three linear equations for three lengths, and a matrix solves them in one line. The solution is
proportional to the weight, so we compute it once for one newton and keep it as `softness`. From the
depths follow the height of the center and the attitude:

```rust
/// How a ship stands on its feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    /// How high its center is above the ground, in meters.
    pub height: f64,
    /// The direction away from the ground, in the axes of the ship.
    pub up: DVec3,
}

impl Gear {
    /// A ship that stands on three legs, and other places that may touch the ground.
    pub fn new(legs: [Foot; 3], hull: &[Foot]) -> Self {
        let [nose, left, right] = legs.map(|foot| foot.place);
        let up = (nose - (left + right) / 2.0)
            .cross(right - left)
            .normalize();
        let mut gear = Self {
            feet: legs.iter().chain(hull).copied().collect(),
            up,
            softness: DVec3::ZERO,
        };
        gear.softness = gear.softness();
        gear
    }

    /// The ship is at rest if the three springs carry its weight and if their torques
    /// about the center cancel each other. These are three equations for three lengths.
    fn softness(&self) -> DVec3 {
        let ahead = self.up.any_orthogonal_vector();
        let aside = self.up.cross(ahead);
        let [nose, left, right] = self.legs().map(|foot| {
            let lever = DVec3::new(1.0, foot.place.dot(ahead), foot.place.dot(aside));
            lever * foot.stiffness
        });
        DMat3::from_cols(nose, left, right).inverse() * DVec3::X
    }

    /// The three feet on which the ship stands.
    pub fn legs(&self) -> [Foot; 3] {
        [self.feet[0], self.feet[1], self.feet[2]]
    }

    /// All points that can touch the ground.
    pub fn feet(&self) -> &[Foot] {
        &self.feet
    }

    /// How far the springs of the nose, the left and the right leg are pushed together by
    /// this weight, in newtons. The answer is in meters.
    pub fn compression(&self, weight: f64) -> DVec3 {
        self.softness * weight
    }

    /// How a ship of this weight, in newtons, stands on flat ground.
    /// C++: `Vessel::InitLanded`.
    pub fn stance(&self, weight: f64) -> Stance {
        let sink = self.compression(weight);
        let [nose, left, right] = self.legs().map(|foot| foot.place);
        let nose = nose + self.up * sink.x;
        let left = left + self.up * sink.y;
        let right = right + self.up * sink.z;
        let up = (nose - (left + right) / 2.0)
            .cross(right - left)
            .normalize();
        let height = -up.dot(nose);
        Stance { height, up }
    }
}

impl Stance {
    /// The attitude of a ship that stands like this, in the axes of the horizon: x to
    /// the east, y up, z to the north. The heading is in radians. `ground` is the
    /// direction away from the ground there.
    // DIVERGES: in the original a ship that is put onto a slope stands upright.
    pub fn attitude(&self, heading: f64, ground: DVec3) -> DQuat {
        let heading = Leveled {
            heading,
            ..Leveled::default()
        };
        DQuat::from_rotation_arc(DVec3::Y, ground)
            * DQuat::from(heading)
            * DQuat::from_rotation_arc(self.up, DVec3::Y)
    }
}
```

And these are the numbers for our two ships. The last two columns belong to the next section.

```text
how a ship stands on the Earth
               mass  height  nose  main   swing  damping
PB, empty     500 kg  1.415 m 10.5   7.0 cm 11.0/s     0.27
PB, full     1250 kg  1.287 m 26.3  17.5 cm  6.9/s     0.17
DG, empty   11000 kg  2.525 m  1.0   4.9 cm 16.5/s     0.83
DG, full    24500 kg  2.469 m  2.2  10.9 cm 11.1/s     0.55
```

Look at the legs of the glider. Its center of mass is one meter ahead of the main wheels and ten
meters behind the nose wheel. So the nose wheel carries only a tenth of the weight, and sinks in
only a few centimeters. All airplanes with a nose wheel are built like this, and the reason comes at
the end of this chapter: somebody has to lift that nose.

## Coming down

A mass on a spring swings. Its angular frequency is $\omega = \sqrt{k/m}$, with the stiffness of all
legs together, and the damper decides how many swings you see. The measure for it is the damping
ratio

$$
\zeta = \frac{c}{2\sqrt{km}}.
$$

At $\zeta = 0$ the ship bounces forever. At $\zeta = 1$ it returns to its place without passing it.
The full glider has 0.55, and it passes its place once, by a little. The ShuttlePB has 0.17 with
full tanks, and wobbles like a boat.

![A Delta-glider with full tanks touches down with three different speeds and stays level. The dots show the deepest point of each landing.](../images/ch10-bounce.svg)

What makes a landing hard? Not the weight. It is there at every moment, and the springs carry it
easily. The problem is the **sink rate**, the speed at which the ship comes down. The program
`ch10_gear` lets a full glider fall flat onto the runway in Florida. `deepest` is counted from the
height at which it rests in the end:

```text
a full glider comes down on the runway without lift
sink rate   deepest   largest load   quiet after
  0.5 m/s    1.7 cm        1.2 g        0.47 s
  1.0 m/s    3.5 cm        1.9 g        0.43 s
  2.0 m/s    8.3 cm        3.1 g        0.71 s
  4.0 m/s   18.8 cm        5.6 g        1.04 s
  8.0 m/s   40.2 cm       10.5 g        1.10 s
```

With half a meter per second you feel nothing. Good pilots land like this. Airliners must survive
three meters per second, and with this speed we would have more than 4 g for a moment. At 8 meters
per second it is more than 10 g. In the simulator the glider survives even that. It has legs that
cannot break. A real one would have none after this landing.

A sink rate of 8 meters per second does not sound like much. It is a glide path of 2.3 degrees at
200 meters per second, or a fall from a height of three meters. This is why every airplane raises
its nose just above the runway: it trades the last bit of its speed for a slow touch. The maneuver
is called the **flare**, and Chapter 13 will need it.

## Rubbing

A wheel rolls easily to the front and very badly to the side. So each foot needs two directions
along the ground, and a coefficient of friction for each of them. For a wheel that slides, the law
of Coulomb says that friction is $\mu N$, whatever the speed is.

A wheel that stands is a different matter. It is held with *any* force from zero to $\mu N$, namely
with the one that is needed to keep it where it is. For a program this is bad news. The force does
not follow from the state of the ship. If the program only knows the law for sliding, a standing
ship is pushed to the left because it moves to the right by a hair, and in the next step the other
way around. It trembles.

The original makes friction weaker when the motion is slow. Below 10 meters per second, $\mu$ is
multiplied by $\sqrt{0.1\thinspace \lvert v \rvert}$, and at rest nothing is left of it:

![Friction in the original, for the main wheels of the Delta-glider. Below 10 meters per second it becomes weaker, so that nothing trembles.](../images/ch10-friction.svg)

In the code, `rub` is this curve. A brake moves $\mu$ from the coefficient for rolling to the one
for sliding, because a blocked wheel is nothing but a piece of rubber:

```rust
impl Gear {
    /// The directions to the right, up, and ahead along the ground, as the wheels roll,
    /// in the axes of the ship.
    fn track(&self, up: DVec3) -> DMat3 {
        let [nose, left, right] = self.legs().map(|foot| foot.place);
        let ahead = (nose - (left + right) / 2.0)
            .reject_from_normalized(up)
            .normalize();
        DMat3::from_cols(up.cross(ahead), up, ahead)
    }

    /// The forces on all feet that are in the ground, before friction is kept from
    /// pushing a ship back. `depths` says how deep they are, in meters.
    fn presses(&self, touch: &Touch, depths: &[f64]) -> Vec<Press> {
        /// Where a foot is deeper than this, its spring does not push harder.
        const DEEPEST: f64 = 1.0;
        /// The same for friction.
        const FIRMEST: f64 = 0.1;
        /// Below this speed, in m/s, friction becomes weaker.
        const SLOW: f64 = 10.0;

        let to_track = self.track(touch.up).transpose();
        let [left, right] = touch.brakes;
        let brakes = [0.0, left, right].map(Some).into_iter();
        let brakes = brakes.chain(std::iter::repeat(None));
        let feet = self.feet.iter().zip(depths).zip(brakes);
        let touching = feet.filter(|((_, depth), _)| **depth > 0.0);
        touching
            .map(|((foot, depth), brake)| {
                let velocity =
                    to_track * (touch.velocity + foot.place.cross(touch.spin));
                let weight = foot.stiffness * depth.min(DEEPEST);
                let rub = |friction: f64, speed: f64| {
                    let pressure = foot.stiffness * depth.min(FIRMEST);
                    let slowly = (speed.abs() / SLOW).min(1.0).sqrt();
                    -speed.signum() * friction * pressure * slowly
                };
                // Only the wheels of the first three feet roll.
                let roll = brake.map_or(foot.grip, |brake| {
                    foot.roll + (foot.grip - foot.roll) * brake
                });
                let force = DVec3::new(
                    rub(foot.grip, velocity.x),
                    weight - foot.damping * velocity.y,
                    rub(roll, velocity.z),
                );
                Press {
                    place: foot.place,
                    velocity,
                    weight,
                    force,
                }
            })
            .collect()
    }
}
```

The direction in which wheels roll does not need a number of its own. It goes from the middle
between the main wheels to the nose wheel. You may wonder about `min(FIRMEST)`: for friction, the
spring counts only to a depth of ten centimeters. Without this limit, a crash would stop a ship not
only downward, but also forward, within a few meters.

The square root has an infinite slope at zero, so a very slow foot still feels a strong brake for
its speed. In one step, this force could do more than stop the ship: it could push it back. The
method `load` therefore limits the friction of each foot to what would stop its share of the mass in
a thirtieth of a second:

```rust
impl Gear {
    /// The force and the torque of the ground on a ship with a mass, along its axes, in N
    /// and N·m. C++: `Vessel::AddSurfaceForces`.
    // DIVERGES: the original keeps friction from pushing a ship back by a limit for the
    // sum over all feet that depends on the length of the step, and a torque from
    // turning it by more than ten degrees. This limit counts for each foot and is the
    // same for all steps.
    pub fn load(&self, touch: &Touch, depths: &[f64], mass: f64) -> [DVec3; 2] {
        /// Friction takes away a slow motion in this time, in seconds.
        const TIME: f64 = 1.0 / 30.0;
        let presses = self.presses(touch, depths);
        let weight: f64 = presses.iter().map(|press| press.weight).sum();
        let to_ship = self.track(touch.up);
        presses.iter().fold([DVec3::ZERO; 2], |sum, press| {
            let share = mass * press.weight / weight;
            let most = press.velocity.abs() * share / TIME;
            let rub = press.force.clamp(-most, most);
            let force = to_ship * DVec3::new(rub.x, press.force.y, rub.z);
            // Turns in a left-handed frame: the force comes first.
            [sum[0] + force, sum[1] + force.cross(press.place)]
        })
    }
}
```

> [!NOTE]
> **Different from the original.** The original limits the sum of the friction of all feet, with the
> length of the time step in the formula. So a ship brakes differently on a fast and on a slow
> computer. In the port, the limit counts for each foot, and time steps do not appear in it. When a
> ship moves faster than about ten centimeters per second, both give the same forces.

Now let us brake. The glider rolls along the runway with 100 meters per second:

```text
rolling out on the runway, from 100 m/s
brakes      way    until 1 m/s   at rest for good
   0.0   2559 m        54.7 s          62.6 s
   0.1   1276 m        26.2 s          32.5 s
   0.5    500 m        10.1 s          15.8 s
   1.0    329 m         6.7 s          12.6 s
```

Without brakes, only the rolling friction and the air slow it down, and it needs more than half of
the runway. That fits the coefficients: $\mu = 0.1$ and $0.2$ mean a deceleration of nearly
$0.2\thinspace g$, and $v^2/2a$ is about 2.6 kilometers.

With full brakes we would expect $\mu g = 3\thinspace g$, and a way of 170 meters. It is twice as long. The
reason is a torque. The brakes pull at the bottom of the ship, 2.5 meters below its center of mass,
and the ship nods. The nose wheel goes down and takes over weight. But the nose wheel has no brake,
and what it carries is lost for the main wheels. You know this from your bicycle, where it is the
front brake that does the work.

Even so, more than 300 meters from 100 meters per second is far too good. Rubber on dry concrete
reaches a $\mu$ of about 0.8. The number 3 comes from the original, and so does the runway that is
long enough anyway.

## On a slope

The weak friction at low speed has a price. Put a ship on a slope with the angle $\alpha$. Gravity
pulls it down with $mg\sin\alpha$, and the ground pushes with $mg\cos\alpha$. The ship becomes
faster until friction carries the rest:

$$
\mu\sqrt{0.1\thinspace v}\enspace \cos\alpha = \sin\alpha
\quad\Rightarrow\quad
v = 10\left(\frac{\tan\alpha}{\mu}\right)^2 .
$$

So it never stands. It creeps with this speed, in meters per second. Two minutes on a slope of the
Moon look like this:

```text
two minutes on a slope of the Moon
ShuttlePB   brakes 0: a slope of 16.3°, 69.5 m, at the end 0.671 m/s, landed: false
DeltaGlider brakes 0: a slope of 16.3°, 372.2 m, at the end 5.048 m/s, landed: false
DeltaGlider brakes 1: a slope of 16.3°, 11.4 m, at the end 0.099 m/s, landed: false
```

For $\mu = 3$ and 16.3 degrees the formula gives 0.095 meters per second, and this is what the
braked glider in the last line does. Without brakes, it rolls away.

The port keeps this behavior. The scenarios of the original were made with it, and a different law
would be another simulator. But the end of this chapter has an exercise for everybody who wants
their ships to stay where they are.

There is a slope on which the ship stands after all. As we shall see in a moment, the program ties a
ship to the ground if it moves more slowly than three centimeters per second. With the formula
above, you can compute the angle for it.

## Short pieces again

Springs are stiff in the sense of Chapter 4. The glider's swing at 11 radians per second, so
everything interesting happens in less than half a second, and the classical method of fourth order
becomes unstable when a step is longer than about $2.8/\omega$, a quarter of a second. The other
feet are worse. The belly of the glider has springs that are ten times as hard as those of the
wheels, and a foot at the end of a wing can also turn the ship, which makes it swing even faster.

We have the tool for this already. A `Load` tells the integrator how long a piece of the step may
be, and the ground is simply a second load next to the air:

```rust
/// A ship that may touch the ground during a step.
#[derive(Clone, Debug)]
pub struct Tread<'a> {
    /// The body on which it stands.
    pub body: Neighborhood<'a>,
    /// The date at the beginning of the step.
    pub date: f64,
    /// Its feet.
    pub gear: &'a Gear,
    /// How far its wheel brakes are pulled.
    pub brakes: [f64; 2],
    /// Its mass, in kilograms.
    pub mass: f64,
    /// Its moments of inertia per kilogram, in m².
    pub inertia: DVec3,
}

/// The ground as a ship finds it below.
struct Below {
    /// Takes a direction from the global frame to the axes of the body.
    to_body: DQuat,
    /// The direction away from the ground, in the axes of the body.
    up: DVec3,
    /// How high the center of the ship is above the ground, in meters.
    height: f64,
    /// The velocity over the ground, in the axes of the body.
    velocity: DVec3,
    /// How much of it leads away from the center of the body.
    climb: f64,
}

impl Tread<'_> {
    /// How the ship is above the ground, `time` seconds after the beginning of the step.
    fn below(&self, time: f64, course: StateVector) -> Below {
        let to_body = self.to_body(time);
        let position = to_body * course.position;
        let place = Place::from(position);
        let ground = self.ground(place);
        let velocity =
            to_body * course.velocity - self.body.spin.velocity_of_ground(position);
        Below {
            to_body,
            up: place.horizon().rotation * ground.normal,
            height: place.radius - self.body.radius - ground.elevation,
            velocity,
            climb: velocity.dot(position.normalize()),
        }
    }

    fn to_body(&self, time: f64) -> DQuat {
        let date = self.date + time / DAY;
        self.body.spin.attitude_at(date).inverse()
    }

    /// The ground below a place. A ship that stands on a mountain needs it as exactly
    /// as one by the sea.
    // DIVERGES: the original uses coarser heights for a higher ship, also if it stands
    // there.
    fn ground(&self, place: Place) -> Ground {
        /// In meters.
        const NEAR: f64 = 100.0;
        let ground = self.body.ground(place);
        match self.body.relief {
            Some(relief)
                if place.radius - self.body.radius - ground.elevation < NEAR =>
            {
                relief.ground(place, 0.0)
            }
            _ => ground,
        }
    }

    /// The distance from the center to the farthest foot, in meters.
    fn reach(&self) -> f64 {
        let feet = self.gear.feet.iter();
        feet.map(|foot| foot.place.length()).fold(0.0, f64::max)
    }

    /// How deep each foot is in the ground, in meters. Above it, this is negative.
    fn depths(
        &self,
        to_body: DQuat,
        course: StateVector,
        turning: Turning,
    ) -> Vec<f64> {
        let depth = |foot: &Foot| {
            let place = course.position + turning.attitude * foot.place;
            let place = Place::from(to_body * place);
            self.body.radius + self.ground(place).elevation - place.radius
        };
        self.gear.feet.iter().map(depth).collect()
    }

    /// Whether at least one foot is in the ground.
    pub fn touches(&self, time: f64, course: StateVector, turning: Turning) -> bool {
        let below = self.below(time, course);
        below.height < self.reach()
            && self
                .depths(below.to_body, course, turning)
                .iter()
                .any(|depth| *depth > 0.0)
    }

    /// Where a ship is at another moment of the step if it turns with the body.
    pub fn carried(
        &self,
        [now, then]: [f64; 2],
        course: StateVector,
        turning: Turning,
    ) -> (StateVector, Turning) {
        let place = self.to_body(now) * course.position;
        let standing = self.to_body(now) * turning.attitude;
        let from_body = self.to_body(then).inverse();
        let spin = self.body.spin;
        let course = StateVector {
            position: from_body * place,
            velocity: from_body * spin.velocity_of_ground(place),
        };
        let date = self.date + then / DAY;
        (course, Turning::carried(standing, spin, date))
    }
}

impl Load for Tread<'_> {
    fn at(&self, time: f64, course: StateVector, turning: Turning) -> [DVec3; 2] {
        let below = self.below(time, course);
        if below.height > self.reach() {
            return [DVec3::ZERO; 2];
        }
        let to_ship = (below.to_body * turning.attitude).inverse();
        let touch = Touch {
            up: to_ship * below.up,
            velocity: to_ship * below.velocity,
            spin: turning.spin,
            brakes: self.brakes,
        };
        let depths = self.depths(below.to_body, course, turning);
        let load = self.gear.load(&touch, &depths, self.mass);
        load.map(|push| push / self.mass)
    }

    fn longest_part(&self, time: f64, course: StateVector, _: Turning) -> f64 {
        /// The part of a radian of a swing, or of a second of braking, that a piece may
        /// cover.
        const PART: f64 = 0.5;
        /// Gravity and engines rarely pull a ship down harder than this, in m/s².
        const STEEP: f64 = 30.0;
        let feet = self.gear.feet.iter();
        // How fast the hardest of the springs swings, and how fast it brakes.
        let fastest = feet.map(|foot| {
            let lever = foot.place.length_squared() / self.inertia.min_element();
            let ease = (1.0 + lever) / self.mass;
            (foot.stiffness * ease).sqrt().max(foot.damping * ease)
        });
        let shortest = PART / fastest.fold(0.0, f64::max);
        let below = self.below(time, course);
        // Half of the way down with the speed of now. In front of the ship, a mountain
        // may rise as steeply as a stair.
        let closing = below.velocity.length() - below.climb.max(0.0);
        let way = (below.height - self.reach()).max(0.0);
        let flight = way / (2.0 * closing.max(1.0));
        // And no more than the other half by falling.
        let fall = (way / STEEP).sqrt();
        shortest + flight.min(fall)
    }

    fn resting(
        &self,
        times: [f64; 2],
        course: StateVector,
        turning: Turning,
    ) -> Option<(StateVector, Turning)> {
        self.touches(times[0], course, turning)
            .then(|| self.carried(times, course, turning))
    }
}
```

Most of it is what you would expect. `below` turns the state of the ship into the axes of the planet
and asks for the ground there. `at` computes how deep each foot is, with the height of the ground *under
this foot*, so that a ship can stand with one leg on a hill. If the whole ship is higher than its
longest leg, all this work is skipped.

The method `longest_part` solves a second problem: when does the ship touch the ground? With a time
warp of 100, a step is longer than a second. At the beginning of the step the ship may be 500 meters
high, and at the end one kilometer below the ground. To avoid this, a piece is never longer than
half of the time to the ground, plus one short piece. The ship comes closer with steps that shrink
like those of Achilles behind his tortoise. But because of the short piece, it does arrive.

The time to the ground is the height divided by the speed. But a ship that hangs still in the air,
or that is at the top of a jump, has no speed, and this rule alone gives it a very long time. It
would be wrong, since the ship starts to fall at once. In the time $t$ it falls by
$\tfrac{1}{2}at^2$, and this is half of the height $h$ if $t = \sqrt{h/a}$. So a piece is not longer
than this either. For $a$ we take 30 m/s², three times the gravity of the Earth, because we do not
know what the engines do.

> [!WARNING]
> The first version of this method did not have the second rule, and no test noticed it. A glider
> that hung 20 meters above the ground was allowed a piece of 8 seconds, in which it falls 340
> meters. Springs that are pressed together so far push with a force that has nothing to do with
> physics. In an example of Volume 4, a crash on the Moon threw the ship away with 8,300 km/s. The
> test at the end of this chapter lets 36 gliders crash, and looks for such wonders.

Speed here means the whole speed over the ground and not only the sink rate. In front of a ship that
flies low there may be a mountain.

```rust
/// Everything outside a ship that can push it, besides gravity.
#[derive(Clone, Debug, Default)]
pub struct Outside<'a> {
    /// The air.
    pub air: Option<Exposure<'a>>,
    /// The ground.
    pub ground: Option<Tread<'a>>,
}

impl Outside<'_> {
    /// Whether there is nothing.
    pub fn is_empty(&self) -> bool {
        self.air.is_none() && self.ground.is_none()
    }

    fn loads(&self) -> impl Iterator<Item = &dyn Load> {
        let air = self.air.iter().map(|air| air as &dyn Load);
        air.chain(self.ground.iter().map(|ground| ground as &dyn Load))
    }
}

impl Load for Outside<'_> {
    fn at(&self, time: f64, course: StateVector, turning: Turning) -> [DVec3; 2] {
        let loads = self.loads().map(|load| load.at(time, course, turning));
        loads.fold([DVec3::ZERO; 2], |sum, load| {
            [sum[0] + load[0], sum[1] + load[1]]
        })
    }

    fn longest_part(&self, time: f64, course: StateVector, turning: Turning) -> f64 {
        self.loads()
            .map(|load| load.longest_part(time, course, turning))
            .fold(f64::INFINITY, f64::min)
    }

    fn resting(
        &self,
        times: [f64; 2],
        course: StateVector,
        turning: Turning,
    ) -> Option<Moving> {
        self.ground.as_ref()?.resting(times, course, turning)
    }
}
```

Air and ground together are the `Outside` of a ship: the forces are added, and the shorter piece
wins.

## At rest

A ship that stands on a runway needs dozens of short pieces per frame, and all that it does is
standing. With ten ships at a base this is a waste, and with a time warp of 100,000 it is
impossible. So there are two kinds of standing. A ship whose springs carry it is still a ship in
motion, one that happens to have the speed zero. A ship with the component `Landed` is different:
nobody computes any forces for it. It has a place and an attitude in the axes of the planet, and
turns with it (Volume 1, Chapter 19).

The way into this state needs patience:

```rust
/// Whether a ship touches the ground.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Footing {
    /// Whether at least one of its feet does at the end of the step.
    /// C++: `VesselBase::bSurfaceContact`.
    pub touches: bool,
    /// For how many seconds it has not moved over the ground.
    still: f64,
}

/// A ship at the end of a step, as the ground finds it.
#[derive(QueryData)]
#[query_data(mutable)]
struct Footed {
    course: &'static Course,
    orbits: &'static Orbits,
    attitude: &'static NextAttitude,
    mass: &'static Mass,
    shod: Shod,
    footing: &'static mut Footing,
    is_landed: Has<Landed>,
}

/// Finds out which ships touch the ground, and which of them have come to rest.
// DIVERGES: the original compares squares of the ways of single frames with a small
// number, so that a ship comes to rest more easily on a fast computer.
fn feel(clock: Res<Clock>, worlds: Worlds, mut ships: Query<Footed>) {
    /// Slower than this, in m/s and in rad/s, is no motion.
    const STILL: [f64; 2] = [0.03, 1e-3];
    let date = clock.next_date();
    for mut ship in &mut ships {
        let Some(body) = worlds.neighborhood(ship.orbits.0) else {
            continue;
        };
        let (Course(course), turning) = (*ship.course, ship.attitude.0);
        let is_still = || {
            let to_body = body.spin.attitude_at(date).inverse();
            let ground = body.spin.velocity_of_ground(to_body * course.position);
            let speed = to_body * course.velocity - ground;
            let rest = Turning::carried(to_body * turning.attitude, body.spin, date);
            speed.length() < STILL[0] && (turning.spin - rest.spin).length() < STILL[1]
        };
        let tread = ship.shod.tread([ship.mass.0, date], DVec3::ONE, body);
        let touches =
            ship.is_landed || tread.is_some_and(|on| on.touches(0.0, course, turning));
        let still = match touches && is_still() {
            true => ship.footing.still + clock.step(),
            false => 0.0,
        };
        ship.footing.set_if_neq(Footing { touches, still });
    }
}
```

A foot must be in the ground, the ship must be slower than 3 centimeters per second, and it must not
turn. All this has to last for five seconds, and no engine may work. Why so long? At the top of a
bounce, the speed is zero for a moment, too.

```rust
/// A ship that moves, and all that are docked to it.
type Moving = (
    Without<Landed>,
    Without<FliesWith>,
    Without<AttachedTo>,
    Without<Playing>,
);

/// Lets a ship stand for good that has not moved for a while.
/// C++: `VesselBase::CheckLanded`.
fn settle_down(
    ships: Query<(Entity, &Push, &Footing, Option<&Company>), Moving>,
    others: Query<(&Push, &Footing)>,
    mut commands: Commands,
) {
    /// In seconds.
    const LONG_ENOUGH: f64 = 5.0;
    for (ship, push, footing, company) in &ships {
        let company = company.into_iter().flat_map(Company::iter);
        let all = once((push, footing)).chain(others.iter_many(company).flatten());
        let (pushed, still) =
            all.fold((false, 0.0), |(pushed, still), (push, footing)| {
                let is_pushed = *push != Push::default();
                (pushed || is_pushed, footing.still.max(still))
            });
        if still >= LONG_ENOUGH && !pushed {
            commands.queue(move |world: &mut World| hold_still(world, ship));
        }
    }
}

/// Lets a ship stand where it is, and as it is.
pub(crate) fn hold_still(world: &mut World, ship: Entity) {
    let date = world.resource::<Clock>().next_date();
    let Some((&Course(course), &NextAttitude(turning), &Orbits(body))) = world
        .entity(ship)
        .get_components::<(&Course, &NextAttitude, &Orbits)>()
        .ok()
    else {
        return;
    };
    let ground = world.run_system_cached_with(ground_under, (body, course, date));
    let Ok(Some((to_body, ground))) = ground else {
        return;
    };
    let landed = Landed::held(to_body * course.position, ground);
    let standing = Standing(to_body * turning.attitude);
    world.entity_mut(ship).insert((landed, standing));
    stand_with(world, ship);
}

/// The way from the global frame to the axes of a body, and the distance of the ground
/// below a ship from its center.
fn ground_under(
    In((body, course, date)): In<(Entity, StateVector, f64)>,
    worlds: Worlds,
) -> Option<(DQuat, f64)> {
    let body = worlds.neighborhood(body)?;
    let to_body = body.spin.attitude_at(date).inverse();
    let place = Place::from(to_body * course.position);
    Some((to_body, body.radius + body.ground(place).elevation))
}
```

`hold_still` changes nothing about where the ship is. It writes down the place and the attitude that
the ship has, crooked or not. If ships are docked, one of them that stands still is enough, and all
of them stop together. (The filter `Without<Playing>` leaves out ships that repeat a recorded
flight, a subject of Volume 4.)

The way back is short. An engine works, or the wheels move, and the component is taken away. Only
the space shuttle of Volume 4 stays on its pad until the boosters burn, because bolts hold it there:

```rust
/// A ship that stands so still that nobody computes it.
type Asleep = (With<Landed>, Without<AttachedTo>, Without<Playing>);

/// Lets go of a ship that stands on the ground if an engine of it works.
/// C++: `VesselBase::UpdatePassive`.
fn wake(ships: Query<(Entity, &Push), Asleep>, mut commands: Commands) {
    for (ship, push) in &ships {
        if *push != Push::default() {
            commands.queue(move |world: &mut World| let_go(world, ship));
        }
    }
}

/// The same if the wheels are up or down now.
fn unfold(
    mut ships: Query<(Entity, &mut Feet, &Switches, &AnimationStates, Has<Playing>)>,
    mut commands: Commands,
) {
    for (ship, mut feet, switches, states, is_playing) in &mut ships {
        if feet.follow(switches, states) && !is_playing {
            commands.queue(move |world: &mut World| let_go(world, ship));
        }
    }
}

/// From now on, a ship and all that are docked to it have to keep themselves up.
pub(crate) fn let_go(world: &mut World, ship: Entity) {
    let lead = lead_of(world, ship);
    let ships = company_of(world, lead);
    // Bolts hold a rocket on its pad until the boosters burn.
    // New: in the original it is only too heavy for its main engines.
    let shuttles = ships.iter().filter_map(|&ship| world.get::<Shuttle>(ship));
    if shuttles
        .into_iter()
        .any(|shuttle| shuttle.stage == Stage::Pad)
    {
        return;
    }
    for ship in ships {
        world.entity_mut(ship).remove::<(Landed, Standing)>();
    }
}
```

This works without a jerk only if a ship that is tied down has the same place and attitude as one
that rests on its springs. After five seconds of rest it does. But most ships do not come to their
base by landing there. They come from a scenario, and there is only a longitude, a latitude and a
heading in it. For them we need the three equations from the beginning of the chapter. `stand_up`
puts the ship on its feet, with its springs already compressed and its axes tilted as the ground is.
(`come_down` does the same for a ship at the end of a recorded flight, if its ground was at another
height.)

```rust
impl Landed {
    /// The same ship on its feet, as its weight and the slope of the ground want it.
    /// `gravity` is the acceleration there, in m/s². C++: `Vessel::InitLanded`.
    pub(crate) fn on_feet(
        self,
        feet: &Feet,
        mass: f64,
        gravity: f64,
        body: &Neighborhood,
    ) -> (Self, Standing) {
        let stance = feet.gear().stance(mass * gravity);
        let place = Place::from(self.place);
        let ground = body.ground(place);
        let heading = self.spot.heading.unwrap_or(0.0).to_radians();
        let standing = stance.attitude(heading, ground.normal);
        // The height is measured along the normal of the slope, the place straight down.
        let height = stance.height / ground.normal.y;
        let elevation = body.radius + ground.elevation;
        let place = Place {
            radius: elevation + height,
            ..place
        };
        // What the scenario says about the place stays as it is: the ship has not moved.
        let landed = Self {
            place: place.into(),
            ground: elevation,
            ..self
        };
        (landed, Standing(place.horizon().rotation * standing))
    }
}

/// Puts a ship that has landed onto its feet.
pub(crate) fn stand_up(world: &mut World, ship: Entity) {
    if let Ok((mut feet, switches, states)) = world
        .entity_mut(ship)
        .get_components_mut::<(&mut Feet, &Switches, &AnimationStates)>()
    {
        feet.follow(switches, states);
    }
    let better = world.run_system_cached_with(on_feet, ship);
    if let Ok(Some((landed, standing, course, center, turning))) = better {
        let state = State::from(center + course.0);
        let ship = &mut world.entity_mut(ship);
        ship.insert((landed, standing, course, state, turning));
    }
}

/// Puts a ship that stands somewhere above the ground, or in it, onto its feet. Its nose
/// stays where it is.
// New: the ground of a recorded flight may be that of an older version. A film of the
// original lands 200 meters above Brighton Beach.
pub(crate) fn come_down(world: &mut World, ship: Entity) {
    /// So far can the feet be from where the weight wants them, in meters.
    const NEAR: f64 = 0.3;
    let mut entity = world.entity_mut(ship);
    let parts = entity.get_components_mut::<(&mut Landed, &Standing, &Feet, &Mass)>();
    let Ok((mut landed, standing, feet, mass)) = parts else {
        return;
    };
    // On every body, a ship is nearly as high as at home.
    let height = feet.gear().stance(mass.0 * 9.81).height;
    let above = landed.place.length() - landed.ground;
    if (above - height).abs() < NEAR {
        return;
    }
    let horizon = Place::from(landed.place).horizon().rotation;
    let Leveled { heading, .. } = Leveled::from(horizon.inverse() * standing.0);
    landed.spot.heading = Some(heading.to_degrees());
    stand_up(world, ship);
    look_around(world);
}

/// A ship on its feet, and everything that follows from it.
fn on_feet(
    ship: In<Entity>,
    clock: Res<Clock>,
    worlds: Worlds,
    bodies: Query<(&Mass, &State)>,
    ships: Query<(&Landed, &Orbits, &Mass, &Feet)>,
) -> Option<(Landed, Standing, Course, StateVector, Attitude)> {
    let (landed, orbits, mass, feet) = ships.get(*ship).ok()?;
    let body = worlds.neighborhood(orbits.0)?;
    let (heavy, center) = bodies.get(orbits.0).ok()?;
    let gravity = GRAVITATIONAL_CONSTANT * heavy.0 / body.radius.powi(2);
    let (landed, standing) = landed.clone().on_feet(feet, mass.0, gravity, &body);
    let date = clock.date();
    let course = Course(landed.state_at(body.spin, date));
    let turning = Attitude(Turning::carried(standing.0, body.spin, date));
    Some((landed, standing, course, (*center).into(), turning))
}
```

And what if somebody uses so much time warp that the pieces of a step run out while the ship is
still bouncing? Then the method `resting` decides that it has bounced enough, and carries it along
with the ground until the end of the step. This is wrong by a few centimeters. The alternative would
be a ship that is wrong by a planet.

## Taking off

Now we have everything for a take-off: air, wings, engines and wheels. The original's manual tells
the pilot of a Delta-glider to give full thrust, to pull the stick at 150 meters per second, and to
raise the wheels once the runway is gone. The computer pilot of Chapter 4 does the same:

```rust
/// Rolls with full thrust, and lifts the nose when it is fast enough: at a speed in
/// m/s, by an angle in degrees. Returns the way over the ground when the ship
/// leaves it.
pub fn take_off(&mut self, speed: f64, pitch: f64) -> f64 {
    const STEP: f64 = 0.1;
    let runway = self.around().angles.heading;
    let start = self.around().height();
    let mut way = 0.0;
    self.throttle(Group::Main, 1.0);
    self.fly_as(120.0, |flight| {
        let around = flight.around();
        way += around.speed() * STEP;
        let pitch = if around.speed() > speed { pitch } else { 0.0 };
        let angles = Leveled {
            heading: runway,
            pitch: pitch.to_radians(),
            bank: 0.0,
        };
        (around.height() < start + 1.0).then(|| DQuat::from(angles))
    });
    way
}
```

```text
taking off: the pilot pulls at 150 m/s
 24500 kg: in the air after 2809 m, with 207 m/s
 18050 kg: in the air after 1544 m, with 187 m/s
 12890 kg: in the air after  863 m, with 170 m/s
```

Read the lines from the bottom up. With nearly empty tanks, the glider is in the air soon after the
pilot has pulled. With full tanks it goes on rolling for more than a kilometer and does not leave
the ground before 207 meters per second.

What holds it? The wing could carry it earlier, but for that it needs an angle, and the nose does
not rise. As long as the main wheels touch the ground, the ship does not turn about its center of
mass. It turns about these wheels. The whole weight attacks one meter ahead of them and presses the
nose down, and the friction of the wheels helps. The elevator has to lift all this. Its force grows
with $v^2$, so it needs a certain speed, and only then does the rest go quickly. Pilots call this
moment **rotation**, and the speed is written on a card in front of them before every take-off.

You see now why the main wheels are so close to the center of mass. Put them two meters behind it
instead of one, and the glider would need a longer runway. Put them ahead of it, and it would sit on
its tail.

## In Orbiter

A ship calls `SetTouchdownPoints` with a list of `TOUCHDOWNVTX`: a place, a stiffness, a damping and
the two coefficients of friction for each foot. The Delta-glider has two such lists, one for each
position of its landing gear, and changes them when the gear is down completely. You can see this in
the program. If you extend the wheels of a glider that lies on its belly, nothing happens for a
while, and at the end of the animation it jumps up. The original does this, and so do we.

`Vessel::AddSurfaceForces` computes the forces. It has some limits that look arbitrary: a spring
counts to a depth of one meter, and a comment next to the number calls it a debugging aid. The
torque must not turn a ship by more than ten degrees per step. The first limit is in the port. The
second one is not needed with short pieces.

A scenario that was saved with a ship on the ground has a line `AROT` with its exact attitude. In
that case we believe the file, and `stand_up` is not called.

> [!NOTE]
> **Different from the original.** A ship from a scenario without `AROT` stands upright there, also
> on a slope, and tilts when it wakes up. In the port it stands as the ground wants it from the
> beginning. And the original uses less exact heights of the ground for ships that are far away from
> the camera, so ships on a mountain can sink in or hang in the air. In the port, a ship on the
> ground always gets the exact height.

## At work

```sh
cargo run --release -- --scenario "Delta-glider/DG-S ready for takeoff"
```

Take off as the manual says: hold `Ctrl`+`Numpad +` until the main engines have full thrust, wait
for 150 meters per second, pull with `Numpad 2`, and press `G` when the runway is below you.

In the head-up display there are three small squares around the mark of the nose. They are the
wheels, and they blink while the gear moves. The wheel brakes are on the keys `,` and `.`, one for
each side, so you can also steer with them. The original's manual recommends them below 150 meters
per second.

The program of this chapter is `ch10_gear`. The numbers in the text come from it, on the real runway
in Florida and the real mountains of the Moon.

## How we know

The oracle calls the original's `AddSurfaceForces` for both ships, at random heights, with random
speeds, spins and brakes. Our function `presses` must give the same forces to six digits. The limits
of the original are added in the test, because they depend on its time step:

```rust
/// The original's own limits for the sum of all friction and for the torque.
fn limited(
    presses: &[Press],
    touch: &Touch,
    track: DMat3,
    body: RigidBody,
    [mass, step]: [f64; 2],
) -> [DVec3; 2] {
    let speed = track.transpose() * touch.velocity;
    let sum: DVec3 = presses.iter().map(|press| press.force).sum();
    let scale = |sum: f64, speed: f64| {
        let most = -speed * mass / step;
        let is_too_much =
            (most >= 0.0 && sum > most) || (most <= 0.0 && sum < most);
        if is_too_much { most / sum } else { 1.0 }
    };
    let scale = DVec3::new(scale(sum.x, speed.x), 1.0, scale(sum.z, speed.z));
    let torque = presses.iter().map(|press| {
        let force = track * (press.force * scale);
        force.cross(press.place)
    });
    let torque: DVec3 = torque.sum();
    let turn = body
        .angular_acceleration(torque / mass, touch.spin)
        .length()
        * step
        * step;
    let most = 10f64.to_radians();
    let calmer = if turn > most { most / turn } else { 1.0 };
    [track * (sum * scale), torque * calmer]
}

#[test]
fn the_ground_pushes_as_in_the_original() {
    let radius = 6.371e6;
    for case in cases(&section("flight", "ground")) {
        let class = case["class"].as_str().expect("a name");
        let gear = gear(class);
        assert_near(gear.softness, numbers(&case["compression"]), 1e-12);
        let height = gear.stance(0.0).height;
        assert_close(height, number(&case["elevation"]), 1e-12);

        let axes = ["x", "y", "z"].map(|axis| vector(&case[axis]));
        let to_ship = DMat3::from_cols(axes[0], axes[1], axes[2]).transpose();
        let position = vector(&case["position"]);
        let touch = Touch {
            up: to_ship * position.normalize(),
            velocity: to_ship * vector(&case["velocity"]),
            spin: vector(&case["spin"]),
            brakes: numbers(&case["brakes"]),
        };
        let depth = |foot: &Foot| {
            radius - (position + to_ship.transpose() * foot.place).length()
        };
        let depths: Vec<_> = gear.feet().iter().map(depth).collect();
        let presses = gear.presses(&touch, &depths);
        let body = RigidBody {
            inertia: vector(&case["pmi"]),
            damping: 0.0,
        };
        let times = [number(&case["mass"]), number(&case["step"])];
        let [force, torque] =
            limited(&presses, &touch, gear.track(touch.up), body, times);
        // A depth of centimeters is the difference of two numbers of millions.
        assert_near(force, numbers(&case["force"]), 1e-6);
        assert_near(torque, numbers(&case["torque"]), 1e-6);
    }
}
```

This says that single forces are right. Whether a ship stands is another question. A test drops a
glider from three heights, with a single step of ten seconds, and expects it exactly where the three
equations say:

```rust
#[test]
fn a_glider_that_falls_comes_to_rest_on_its_springs() {
    // It stands from the beginning, or it falls one meter, or five.
    for height in [0.0, 1.0, 5.0] {
        let (stance, below, turning, _) = drop(height, 10.0);
        assert!(
            (below.height - stance.height).abs() < 1e-3,
            "{}",
            below.height
        );
        assert!(below.velocity.length() < 2e-3, "{}", below.velocity);
        let up = (below.to_body * turning.attitude).inverse() * below.up;
        assert!(up.angle_between(stance.up) < 1e-4);
        // The springs are 2.4 to 11 centimeters shorter than without weight.
        assert!((2.46..2.52).contains(&stance.height), "{}", stance.height);
    }
}
```

Not every ship comes down on its wheels. The next test throws gliders to the ground, on their noses,
their sides and their backs, with up to 740 km/h. What becomes of them is hard to say, and the test
does not try. But it knows one thing: a crash costs energy. No ship may have more of it afterwards
than before.

```rust
#[test]
fn nobody_leaves_a_crash_faster_than_before() {
    let energy = |speed: f64, height: f64| 0.5 * speed.powi(2) + 9.82 * height;
    for speed in [0.0, 50.0, 200.0] {
        for [pitch, bank] in [[0.0, 0.0], [1.2, 0.0], [0.4, 1.5], [0.1, 3.0]] {
            let turn = DQuat::from_rotation_x(pitch) * DQuat::from_rotation_z(bank);
            for (height, seconds) in [(20.0, 2.6), (100.0, 7.0), (430.0, 17.0)] {
                let start = DVec3::new(speed, -speed / 4.0, 0.0);
                let (stance, below, ..) = throw(height, start, turn, seconds);
                let before = energy(start.length(), height + stance.height);
                let after = energy(below.velocity.length(), below.height);
                assert!(
                    after < 0.7 * before,
                    "{before} {after}: {height} m, {turn}"
                );
            }
        }
    }
}
```

And one test tells the whole story, in the simulator: a ship sleeps, hops with its hover engines,
comes down, and sleeps again at the same height.

```rust
#[test]
fn a_ship_hops_and_stands_again() {
    for design in [shuttle_pb(), delta_glider(false)] {
        let (mut app, planet, ship) = standing(&design);
        let start = height(&app, ship, planet);
        fly(&mut app, 1);
        assert!(is_landed(&app, ship), "it sleeps");
        // Far away from the Sun, a place has only five digits after the point.
        assert!((height(&app, ship, planet) - start).abs() < 1e-4);

        push(&mut app, ship, Group::Hover, 1.0);
        fly(&mut app, 2);
        assert!(!is_landed(&app, ship));
        assert!(height(&app, ship, planet) > start + 1.0, "it flies");
        push(&mut app, ship, Group::Hover, 0.0);
        // Even a hop takes a while, and the ship has to stand still for five seconds.
        fly(&mut app, 60);
        assert!(is_landed(&app, ship), "it sleeps again");
        let end = height(&app, ship, planet);
        // It has burned some propellant, so that its springs are a little longer.
        assert!((0.0..0.01).contains(&(end - start)), "{start} {end}");
    }
}
```

## What it leaves out

- Nothing breaks. No leg has a largest load, and a glider that has come down with 10 g stands there
  as if nothing had happened. The original's Delta-glider can take damage in the air, but not on its
  legs.
- The ground can pull. If a foot leaves it faster than its spring can follow, $kx + c\dot x$ becomes
  negative, and the port copies this from the original. It lasts for a few hundredths of a second.
- The ground is the same everywhere. Dust on the Moon, a wet runway and a frozen lake have the same
  friction, and there is no water: a glider that lands on the ocean stands on it.
- The nose wheel does not steer. In the source of the original there is a beginning of it, switched
  off.
- Two ships still pass through each other. This is the next chapter.

## Summary

- A foot is a spring and a damper: $N = kx + c\dot x$. A ship at rest sinks in until three springs
  carry its weight without a torque.
- The sink rate decides how hard a landing is. A gear with $\zeta \approx 0.5$ comes to rest after
  one swing.
- Friction needs two directions, and a law that is quiet at rest. The original makes it weak at low
  speed, and its ships creep on slopes with $v = 10\thinspace (\tan\alpha/\mu)^2$.
- Brakes press the nose down, and take weight away from the wheels that brake.
- The ground is a `Load` like the air. It cuts a step into pieces so short that the springs can be
  followed, and never longer than half of the way down.
- After five quiet seconds, a ship is tied to the planet and costs nothing. An engine unties it.

## Exercises

1. How deep do the legs of a full Delta-glider sink in on the Moon ($g = 1.62$ m/s²), and how deep
   on a planet with Jupiter's 24.8 m/s²? How deep do those of a ShuttlePB? *Hint:*
   `Gear::compression`.
2. Compute the way of the glider with full brakes from 100 m/s, without the simulator. *Hint:* the
   brakes pull with $\mu N_m$ at a lever of 2.5 meters. The nose wheel is 10 meters ahead of the
   center, the main wheels are one meter behind it. Write down the sum of the forces and the sum of
   the torques, and solve for the weight $N_m$ on the main wheels.
3. On which slopes does a ship come to rest for good? Compute the largest angle for the Delta-glider
   with and without brakes and for the ShuttlePB, whose feet all have $\mu = 1$ in the direction of
   its nose. *Hint:* the limit is 0.03 m/s.
4. A glider slides over the runway sideways. At which speed does it turn over? First estimate it:
   the ship has to rise over the wheels of one side. Then try it with the simulator. *Hint:* `Start`
   begins a flight with a heading, and `Flight::turn` turns the nose away from the path.
5. Write a friction law that can stand. Give the foot a memory: the place where it touched the
   ground first. As long as the foot stands, a spring pulls it back to this place, and when the
   spring would have to pull harder than $\mu N$, the place slides along. Let a block with this foot
   and a block with the law of this chapter stand on a slope of 16.3 degrees on the Moon for two
   minutes, with $\mu = 3$. *Hint:* one dimension is enough. Do not forget a damper.
