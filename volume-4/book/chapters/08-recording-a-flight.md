# Chapter 8 · Recording a Flight

You have landed on the runway after a perfect approach, and nobody was watching. The flight recorder
was. It writes down where the ship was, how it was turned and what its engines did. Later the
simulator shows it like a film in which you can move the camera, and at any moment you can stop the
film and fly on yourself.

Orbiter's tutorials are such films. One of them flies to the Moon in three and a half days, with
notes that appear at the right moment. In this chapter we play these recordings, make our own, and
find out how few points are enough to describe a flight.

**In this chapter you will learn:**

- the difference between recording what happened and recording what was done
- which points describe a path, and how good a curve between two of them is
- how to interpolate a rotation, and what is wrong with the result
- how a recorder finds out what has happened, without asking anybody to tell it
- how a ship passes from a film into the simulation
- how pictures become a video that runs evenly

![A recorded flight around the Kennedy Space Center, with a note. The box at the upper right shows how much of the film is left.](../images/screens/ch08-film.png)

## States or inputs?

![Two ways to record a flight. The original writes down the states. Writing down the inputs needs a simulation that repeats itself exactly.](../images/ch08-two-ways.svg)

One can record the *inputs*: this key at this moment. The file is tiny. But to see second 3000, the
program must compute 2999 seconds, and if any formula changes in the next version, the ship lands
beside the runway. One can record the *states* instead: here was the ship at this moment, and so
fast. That needs space, but no physics at all, and the film stays the same forever.

How exactly would the inputs have to be repeated? The example of this chapter, `ch08_again`, lets a
glider hop at Brighton Beach on the Moon. For 40 seconds a small function plays the pilot. It opens
the hover engines after two seconds, takes in the wheels after six, and so on. Then the same
function flies once more, with other numbers of steps per second:

```text
the same hands once more, without a film:
          32  0.000 m 0.000°   0.0 kg
          16  1.553 m 0.002°   0.1 kg
           8  5.631 m 0.006°   0.3 kg
```

With the same steps, the second flight is the first one, to the last digit. With half as many steps
it ends a meter and a half away, and with a quarter of them, almost six. Nothing is wrong here. The
springs of the landing gear push the ship off the ground, and with longer steps they push a little
differently. Then the autopilot looks at its instruments once in every step, and corrects at other
moments. No such difference matters to a pilot. But on another day your computer draws another
number of pictures per second, and a film must not depend on this.

So the original records states, and so do we. Recorded inputs are still useful, for tests. A test
decides how long its steps are, and then a flight that is repeated must come to the same end.

## What a recording is

A recording has one track for each ship, and some events that belong to nobody in particular, such
as a note on the screen:

```rust
/// The axes in which the samples of a [`Leg`] are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Axes {
    /// Those of the stars. C++: `ECLIPTIC`.
    Stars,
    /// For a place, those of the body, which turn with it. For an attitude, those of the
    /// horizon below the ship. C++: `EQUATORIAL` and `HORIZON`.
    #[default]
    Ground,
}

/// Samples that belong to the same body, each with its time in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Leg<T> {
    /// The body that the ship orbits, or on which it stands.
    pub body: String,
    /// The axes.
    pub axes: Axes,
    /// The samples, in the order of their times.
    pub samples: Vec<(f64, T)>,
}

/// Everything that is known about one ship. C++: the files `.pos`, `.att` and `.atc`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    /// Where it was and how fast. A velocity in the axes of the ground is the one over the
    /// ground.
    pub path: Vec<Leg<StateVector>>,
    /// How it pointed.
    pub turns: Vec<Leg<DQuat>>,
    /// What happened to it.
    pub events: Vec<(f64, Event)>,
}

/// A recorded flight.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recording {
    /// The date at time 0, as a Modified Julian Date, if the files know it.
    pub start: Option<f64>,
    /// The ships, by their names.
    pub tracks: BTreeMap<String, Track>,
    /// What happened to nobody in particular, such as a note on the screen.
    /// C++: the file `system.dat`.
    pub events: Vec<(f64, Event)>,
}
```

A track consists of three lists that have nothing to do with each other: places, attitudes and
events. Each has its own times. A ship that flies straight ahead and rolls needs few places and many
attitudes. A ship that stands on a runway needs two of each, one at the beginning and one at the
end.

Places are relative to a body, and this body changes on the way to the Moon. So a list is cut into *legs*.
One leg has places relative to the Earth, the next one relative to the Sun, and the third relative
to the Moon. Where a leg ends, the recorder writes the same moment twice, as seen from both bodies.
In this way nobody ever has to compute a curve between a place near the Earth and a place near the
Moon.

## When to write a place

In a straight line, two points are enough. In a turn they are not. The original writes a new place
when more than two seconds have passed, or when the direction of flight has changed:

$$
\cos\angle(\mathbf{v},\ \mathbf{v}_\text{last}) < 0.995 .
$$

The angle with this cosine is 5.7°, or 0.1 in radians.

![Positions that the rules of the original pick from a flight with a turn.](../images/ch08-samples.svg)

The thing that decides is called `Pen`. There is one for each ship:

```rust
impl Pen {
    /// Writes the place, if the ship flies in another direction than at the last time, or
    /// if this was long ago.
    fn note_place(&mut self, sight: &Sight, is_due: bool) {
        /// The longest pause, in seconds. C++: `max_step`.
        const PAUSE: f64 = 2.0;
        /// The cosine of the largest turn of the velocity.
        const STRAIGHT: f64 = 0.995;
        let axes = self.style.path;
        let state = |body: &str| {
            let (state, spin) = (sight.seen_from)(body)?;
            Some(match axes {
                Axes::Stars => state,
                Axes::Ground => over_ground(state, &spin, sight.date),
            })
        };
        // A leg that ends has a last sample, and the next one begins at the same time.
        let old = left(&self.track.path, sight);
        let is_new = old.is_some();
        if let Some(body) = old
            && let Some(state) = state(&body)
        {
            put(&mut self.track.path, &body, axes, (sight.time, state));
        }
        let Some(now) = state(sight.body) else { return };
        let last = self.track.path.last().and_then(|leg| leg.samples.last());
        // DIVERGES: the original asks also a ship that stands, whose direction is noise.
        let has_turned = || {
            let last = last.filter(|(_, last)| !stands(*last) && !stands(now));
            last.is_some_and(|(_, last)| {
                let [now, last] = [now, *last].map(|state| state.velocity.normalize());
                now.dot(last) < STRAIGHT
            })
        };
        let is_late = || self.place.age(sight, self.style) > PAUSE;
        if is_due || is_new || (!sight.is_landed && (is_late() || has_turned())) {
            put(&mut self.track.path, sight.body, axes, (sight.time, now));
            self.place = Mark::new(sight);
        }
    }
}
```

`Sight` is what the recorder sees of a ship after a step: its state, its attitude, its engines, and
the time. The pen does not know where these come from. The tests give it a ship that exists only as
a formula.

The two seconds are seconds of *real* time, unless you change this in the settings. That sounds
strange at first. If you fly at 100 times the normal speed, two seconds on your clock are 200 in the
simulation, and the ship has flown 1,500 kilometers. But whoever watches the film will watch it at
the same speed, and a flight of three and a half days does not become 150,000 lines. And the second
rule is still there. Is it enough?

## What is between the points

Each point has a position *and* a velocity. Two positions and two velocities determine a polynomial
of third degree, the *Hermite* polynomial, named after the French mathematician Charles Hermite.
With $h$ for the time between the points and $s = (t-t_0)/h$ from 0 to 1, it is

$$
\mathbf{r}(s) = (1+2s)(1-s)^2\thinspace \mathbf{r}_0 + s(1-s)^2 h\thinspace \mathbf{v}_0 +
s^2(3-2s)\thinspace \mathbf{r}_1 - s^2(1-s) h\thinspace \mathbf{v}_1 .
$$

You can check it in your head. At $s=0$ only the first term is left, and at $s=1$ only the third
one. The second and the fourth are zero at both ends, and they make the slopes right. In the code
the same polynomial is sorted by the powers of $s$:

```rust
/// The curve of third degree that leaves one state and arrives at another one after some
/// seconds, at a time between them. Before and after them it goes straight on.
pub fn between(ends: [StateVector; 2], seconds: f64, time: f64) -> StateVector {
    let inside = time.clamp(0.0, seconds);
    let [first, last] = ends;
    let state = if seconds > 0.0 {
        let s = inside / seconds;
        let way = last.position - first.position;
        let [v0, v1] = ends.map(|state| state.velocity * seconds);
        let position = first.position
            + s * (v0 + s * ((3.0 * way - 2.0 * v0 - v1) + s * (v0 + v1 - 2.0 * way)));
        let change = v0
            + s * (2.0 * (3.0 * way - 2.0 * v0 - v1) + s * 3.0 * (v0 + v1 - 2.0 * way));
        StateVector {
            position,
            velocity: change / seconds,
        }
    } else {
        last
    };
    StateVector {
        position: state.position + state.velocity * (time - inside),
        ..state
    }
}
```

The function returns the velocity, too, as the derivative of the curve. So the instruments of a ship
in a film show the right numbers.

How good is it? For every such curve there is a rule about the *remainder*. If the fourth derivative
of the true motion is never larger than $M$, the curve is nowhere farther away than

$$
\frac{M}{4!}\left(\frac{h}{2}\right)^4 = \frac{M\thinspace h^4}{384} .
$$

On a circle with the radius $r$ and the angular speed $n$, each derivative brings another factor
$n$, so $M = r\thinspace n^4$. `ch08_recorder` compares this with a real circle 400 kilometers above the
Earth:

```text
a curve through two samples, and a straight line
  seconds       curve    r(nh)^4/384         line
        4   0.00001 m      0.00001 m       17.4 m
       15   0.00146 m      0.00146 m      244.0 m
       60   0.37481 m      0.37484 m     3904.0 m
      120   5.99554 m      5.99738 m    15611.3 m
```

![The greatest error between two samples in the orbit of the ISS. Points every four seconds are exact to a hundredth of a millimeter with a cubic, and to 17 meters with a straight line.](../images/ch08-interpolation.svg)

The rule is right to three digits. Because the error grows with the fourth power, half as many
points cost a factor of 16. And one point per minute would do, with an error below half a meter. A
straight line would be wrong by almost four kilometers.

Now we can answer the question from above. The rule about the direction makes sure that the ship
turns by no more than $nh = 0.1$ between two points. Then the error is at most $r\cdot 0.1^4/384$,
and for the radius of this orbit that is 1.8 meters. The time warp has disappeared from the formula.
One hour in orbit, recorded at four different speeds:

```text
one hour in orbit, written in the axes of the Ground
  warp  places  longest pause    error  attitudes    error  size
     1    1758         2.05 s  0.000 m       3122    0.12°  394 kB
    10     177        20.50 s  0.005 m        961    0.53°   83 kB
   100      39        95.00 s  2.355 m        481    1.42°   37 kB
  1000      37       100.00 s  2.892 m         49    8.26°    7 kB
```

The first columns belong to the places. At normal speed there is one every two seconds, and the film
is exact. At 100 times this speed there are 39 instead of 1758, and the film is 2.4 meters away from
the flight. That is a little more than 1.8 meters, because the recorder looks only once in a step,
and here a step has five seconds. Even at 1000 times the normal speed, where a step has 50 seconds,
it is not more than three meters.

The attitudes are another story. We come to them in a moment.

## A corner in the way

An orbit is a smooth curve. An engine that starts is not. Before, the ship does not accelerate, and
after, it does. The velocity is still continuous, but it has a corner. A polynomial of third degree
cannot have a corner in its velocity:

![How far a film is ahead of a flight when an engine works for 1.2 seconds with 10 m/s² and nobody writes a place when it starts and stops. The dots are the places that were written.](../images/ch08-corner.svg)

At the samples the film is right. Between them it accelerates a little too early and a little too
late, and it is up to half a meter away. The hop on the Moon shows the same. Here is how far the
film is from the flight at worst, and when this happens:

```text
pictures/s  greatest difference
        32  0.488 m at 15.5 s  0.210° at 12.1 s  0.5 kg at 40.0 s
        16  0.487 m at 15.5 s  0.210° at 12.1 s  0.5 kg at 39.9 s
         4  0.487 m at 15.5 s  0.201° at 12.0 s  1.4 kg at 16.2 s
```

After 14 seconds the autopilot begins to hold the altitude, and within half a second it closes the
hover engines almost completely. This falls between two places. The film is half a meter off, and at
the next place it is right again. You see also that the number of pictures per second does not
matter. This is why we record states.

A recorder that knows its engines could do better, and Exercise 2 builds one. We leave it as it is
in the original. Half a meter for a second is hard to see, because the camera moves with the ship.

## Among the stars, or over the ground

A position needs axes. The recorder can use those of the stars, or those of the body, which turn
with it. The second choice is the usual one, and there is a good reason for it. The Earth turns, and
the formula for its rotation may change in the next version by some hundredths of a degree. A
hundredth of a degree is a kilometer at the equator. A landing that was recorded among the stars
would then end beside the runway. Recorded over the ground, it ends where the runway is.

Between the two kinds of axes are a rotation and the velocity of the ground:

```rust
/// A state in the axes of the stars, from one in those of a body and over its ground.
pub fn from_ground(state: StateVector, spin: &Spin, date: f64) -> StateVector {
    let ground = spin.velocity_of_ground(state.position);
    let to_stars = spin.attitude_at(date);
    StateVector {
        position: to_stars * state.position,
        velocity: to_stars * (state.velocity + ground),
    }
}

/// The way back.
pub fn over_ground(state: StateVector, spin: &Spin, date: f64) -> StateVector {
    let to_ground = spin.attitude_at(date).inverse();
    let position = to_ground * state.position;
    StateVector {
        position,
        velocity: to_ground * state.velocity - spin.velocity_of_ground(position),
    }
}
```

There is a trap. The curve of the last section is good for motions among the stars, where a ship in
free fall has a small and smooth acceleration. In the axes of the Earth the same motion is more
complicated. So the player turns both samples back to the stars first, and computes the curve there:

```rust
/// Slower than this over the ground, in m/s, a ship stands.
const STANDING: f64 = 0.1;

impl Leg<StateVector> {
    /// Where the ship was at a time, in the axes of the stars and as seen from the body.
    /// The body turns with `spin`, and at time 0 it was `start`.
    /// C++: `Vessel::FRecorder_Play`.
    pub fn state_at(&self, time: f64, start: f64, spin: &Spin) -> Option<StateVector> {
        let ends = self.around(time)?;
        let [(begin, first), (end, last)] = ends;
        let date = |time: f64| start + time / DAY;
        let at = |ends| between(ends, end - begin, time - begin);
        Some(match self.axes {
            Axes::Stars => at([first, last]),
            // DIVERGES: the original computes the curve among the stars here, too. For a
            // ship that stands for a long time, it leads through the ground.
            Axes::Ground if stands(first) && stands(last) => {
                from_ground(at([first, last]), spin, date(time))
            }
            Axes::Ground => {
                at(ends.map(|(time, state)| from_ground(state, spin, date(time))))
            }
        })
    }
}

fn stands(state: StateVector) -> bool {
    state.velocity.length() < STANDING
}
```

> [!NOTE]
> **Different from the original.** Look at the case in the middle. A ship that stands at Habana for
> four hours has two samples. Seen from the stars, it moves on a circle by 60 degrees in this time.
> A polynomial through two such points leads through the ground, about 17 kilometers deep. In the
> original, a ship that has landed during the film makes this trip. Here a ship that stands at both
> ends stands in between, too.

A comment in this function of the original says "Needs to be fixed!". It is at the velocity of the
ground, and we found nothing to fix there: our result is the same, and the test at the end of this
chapter compares the two.

## How it was turned

An attitude is a quaternion, and the shortest way from one to another is the *slerp* of
Volume 2, Chapter 1. It turns around a fixed axis at a constant rate. So this is the straight line
of rotations. There is no angular velocity in the files that could make a better curve of it.

When is an attitude another one? The original looks at the difference of the two quaternions, number
by number. Its length is about half the angle between the attitudes, in radians. More than 0.01,
which is about 1.1°, is written at once. After a second also a tenth of it is enough:

```rust
impl Pen {
    /// Writes the attitude, if it is another one.
    fn note_turn(&mut self, sight: &Sight, is_due: bool) {
        /// After so many seconds, small changes count, too. C++: `att_step`.
        const PAUSE: f64 = 1.0;
        /// Differences of two quaternions: half the angle between the attitudes.
        const LARGE: f64 = 1e-2;
        const SMALL: f64 = 1e-3;
        let axes = self.style.turns;
        let turn = |body: &str| {
            Some(match axes {
                Axes::Stars => sight.attitude,
                Axes::Ground => {
                    let (state, spin) = (sight.seen_from)(body)?;
                    let horizon = horizon(state.position, &spin, sight.date);
                    horizon.inverse() * sight.attitude
                }
            })
        };
        let old = left(&self.track.turns, sight);
        let is_new = old.is_some();
        if let Some(body) = old
            && let Some(turn) = turn(&body)
        {
            put(&mut self.track.turns, &body, axes, (sight.time, turn));
        }
        let Some(now) = turn(sight.body) else { return };
        let last = self.track.turns.last().and_then(|leg| leg.samples.last());
        let difference = last.map_or(f64::INFINITY, |(_, last)| {
            // DIVERGES: a quaternion and its negative are the same attitude. The original
            // takes them for a large change.
            (now - *last).length().min((now + *last).length())
        });
        let is_late = self.turn.age(sight, self.style) > PAUSE;
        let limit = if is_late { SMALL } else { LARGE };
        if is_due || is_new || (!sight.is_landed && difference > limit) {
            put(&mut self.track.turns, sight.body, axes, (sight.time, now));
            self.turn = Mark::new(sight);
        }
    }
}
```

> [!NOTE]
> **Different from the original.** Two quaternions $q$ and $-q$ mean the same attitude. When the
> sign flips, the original takes this for a large turn and writes one more line. This does no harm,
> but it is not what the rule means. A comment there suspects something: the difference "may have to
> be defined a bit more cleverly".

In the table above, the ship lets its nose sway by five degrees to both sides, once in a minute. At
normal speed the film is wrong by at most 0.12°. That is the small limit. At 1000 times this speed
the recorder sees the ship only every 50 seconds, and it misses the sway altogether. But then nobody
at the window has seen it, either.

What is wrong with slerp? The rate. It is constant between two samples and jumps at each of them.
For the eye, the jumps are small enough if the samples are close. But the simulation also needs the
spin of the ship at each moment, for the instruments, for docked ships, and for the end of the film.
The original computes it from the attitudes of this frame and the last one, and a comment says that
this "may need more thought". Our thought is to ask the track twice:

```rust
/// Where a ship was at a time, as seen from a body, and how it turned.
fn motion(
    track: &Track,
    time: f64,
    start: f64,
    find: &impl Fn(&str) -> Option<(Entity, Spin)>,
) -> Option<(Entity, StateVector, Turning)> {
    /// The spin follows from the attitude so many seconds before, and from the one now.
    const SHORT: f64 = 0.01;
    let leg = &track.path[leg_at(&track.path, time)?];
    let (body, spin) = find(&leg.body)?;
    let state = leg.state_at(time, start, &spin)?;
    let turns = leg_at(&track.turns, time).map(|leg| &track.turns[leg]);
    let attitude = |time: f64| -> Option<DQuat> {
        let turns = turns?;
        let (_, spin) = find(&turns.body)?;
        let place = leg.state_at(time, start, &spin)?.position;
        turns.attitude_at(time, start, &spin, place)
    };
    let turning = attitude(time).map(|now| {
        let before = attitude(time - SHORT).unwrap_or(now);
        Turning {
            attitude: now,
            spin: spin_between(before, now) / SHORT,
        }
    });
    Some((body, state, turning.unwrap_or_default()))
}

/// The turn that leads from one attitude to another one, in the axes of the ship.
fn spin_between(before: DQuat, after: DQuat) -> DVec3 {
    let turn = before.inverse() * after;
    // The shorter one of the two ways.
    let turn = if turn.w < 0.0 { -turn } else { turn };
    -turn.to_scaled_axis()
}
```

The spin comes from the attitude now and the one a hundredth of a second ago. So it does not depend
on the frame rate, and it is right even in the first frame after a jump.

For an attitude, the axes of the ground are those of the *horizon* below the ship. This choice has a
nice effect. The three numbers in the file are the bank, the pitch and the heading that the pilot
sees, and for a ship that flies ahead with level wings, the first two stay zero.

## Nobody has to report

Places are only half of a film. The wheels come out, a door opens, a stage is dropped, a ship docks.
Each of these is an *event* with a time. In the original, whoever does something tells the recorder.
The landing gear of the Delta-glider has a line for this, the airlock has one, and the autopilot has
one. Authors of a new ship have to think of it. If they forget it, the wheels stay in when the film
lands.

We turn this around. The recorder looks at every ship after each step and compares it with its look
one step before:

```rust
/// Everything about a ship that a recording tells only when it changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Look {
    small_thrusters: Option<SmallThrusters>,
    rudders: Option<[bool; 3]>,
    programs: Vec<Program>,
    /// Where each device will stop, and whether it stands still.
    devices: Vec<(Device, f64, bool)>,
    lit: BTreeSet<Lamp>,
    /// The angles to which the pods turn.
    pods: Vec<f64>,
    are_clamps_armed: Option<bool>,
    /// Who is at the ports.
    ports: Vec<Partner>,
    /// What hangs at the holds.
    holds: Vec<Partner>,
    stage: Option<Stage>,
    /// When the shuttle leaves the ground, on the clock.
    liftoff: Option<f64>,
}
```

What has changed becomes events:

```rust
/// What has happened to a ship that looked like `before`. At time 0 of the recording,
/// the clock showed `start`.
pub(crate) fn changes(
    &self,
    before: &Self,
    names: Names,
    start: f64,
) -> Vec<Event> {
    let mut events = Vec::new();
    self.crew_changes(before, &mut events);
    for (now, before) in self.devices.iter().zip(&before.devices) {
        let &(device, goal, rests) = now;
        let &(_, old_goal, did_rest) = before;
        let turn = if goal == old_goal {
            continue;
        } else if rests && !did_rest {
            // It has not arrived where it was sent.
            Turn::Stop
        } else if goal > old_goal {
            Turn::Open
        } else {
            Turn::Close
        };
        events.push(names.event(device, turn));
    }
    for (name, lamp) in LAMPS {
        let [was_on, is_on] = [before, self].map(|look| look.lit.contains(&lamp));
        if was_on != is_on {
            let word = if is_on { "ON" } else { "OFF" };
            events.push(Event::Own("LAMP".to_owned(), format!("{name} {word}")));
        }
    }
    for (number, (now, before)) in self.pods.iter().zip(&before.pods).enumerate() {
        if now != before {
            let which = 1 << number;
            events.push(Event::Own("POD".to_owned(), format!("{which} SET {now}")));
        }
    }
    if let Some(are_armed) = self.are_clamps_armed
        && self.are_clamps_armed != before.are_clamps_armed
    {
        let word = if are_armed { "ARM" } else { "DISARM" };
        events.push(Event::Own("CARGO".to_owned(), word.to_owned()));
    }
    self.shuttle_changes(before, start, &mut events);
    self.partner_changes(before, names.own, &mut events);
    events
}
```

In this port all doors of all ships are the same kind of thing: a switch with an animation. That
pays now. No ship knows that there is a recorder, and a new ship is recorded without a line of code.
And there is a new word: `STOP`, for a door that somebody has stopped halfway.

This costs a comparison in every step, and only while somebody records. Then the recorder writes:

```rust
/// Looks at all ships when the clock shows `now`.
fn look_around(&mut self, world: &World, now: f64) {
    let time = now - self.start;
    let bodies = bodies(world);
    let ships = ships(world);
    for (name, ship) in &ships {
        let style = Style::from(&world.resource::<Wishes>().0);
        let is_new = !self.reels.contains_key(name);
        let reel = self.reels.entry(name.clone()).or_insert_with(|| {
            let arm = joints(world, *ship);
            Reel {
                ship: None,
                pen: Pen::new(style),
                look: Look::of(world, *ship),
                arm,
                arm_line: (arm.unwrap_or_default(), time),
            }
        });
        if reel.ship != Some(*ship) {
            reel.ship = Some(*ship);
            // Those that are there at the beginning are in the scenario.
            if time > 0.0 {
                let class = world.get::<VesselClass>(*ship);
                let class = class.map_or(name.clone(), |class| class.0.clone());
                reel.pen.event(time, Event::Born(class));
            }
        }
        reel.note(
            world,
            *ship,
            name,
            &Moment {
                time,
                real_time: self.real_time,
                date: self.date + time / DAY,
                start: self.start,
                is_due: self.is_due || is_new,
                bodies: &bodies,
            },
        );
    }
    for (name, reel) in &mut self.reels {
        let is_there = ships.iter().any(|(other, _)| other == name);
        if !is_there && reel.ship.take().is_some() {
            reel.pen.event(time, Event::Gone);
        }
    }
    self.is_due = false;
}
```

It runs after everything else in a step, when ships have docked and touched the ground. So it sees
what the pilot sees.

## The files

A recorded flight is a folder in `Flights`. There are three text files for each ship: `.pos` for the
places, `.att` for the attitudes and `.atc` for what happened (*articulation*, as the original calls
it). A fourth file, `system.dat`, has the events of nobody in particular. For the hop on the Moon
the beginning of two of them looks like this, with fewer digits than in the real files:

```text
the files about GL-NT begin so, with fewer digits:
  STARTMJD 52006.7485
  REF Moon
  FRM EQUATORIAL
  CRD POLAR
  0 1738002.55 -0.5835944 0.71788172 -0.0000000 0.00000000 0.00000000
  2.03125 1738002.55 -0.5835944 0.71788172 0.09578917 -0.0000000 -0.0000000
  STARTMJD 52006.7485
  REF Moon
  FRM HORIZON
  0 -0.0000000 0.00131457 1.22173048
  2.03125 0.00000000 0.00128288 1.22173049
```

The date, the body, the axes, and then one line for each sample. A place is the distance from the
center, the longitude and the latitude, and how fast these three change. An attitude has three
angles. The glider stands until 2.03 seconds, and then it begins to climb with ten centimeters per
second. What happened, without the engines, which have the most lines:

```text
what happened to it:
  0 FUEL 0:1 1:1
  2.03125 TAKEOFF Moon
  2.03125 FUEL 0:0.999994 1:1
  6.03125 GEAR UP
  12.03125 NAVMODE 2
  12.03125 FUEL 0:0.998226 1:0.999995
  14.03125 NAVMODE 7
  18.65625 FUEL 0:0.996683 1:0.999949
  26.03125 FUEL 0:0.993495 1:0.999949
  40 FUEL 0:0.993392 1:0.999949
```

We read and write the files of the original. A format of our own would have been a little easier,
but the original comes with 13 recorded flights, and its users have published more.

> [!NOTE]
> **Different from the original.** `FUEL` is new. In a film of the original the engines burn what is
> in the tanks, as in a flight. But the lines about engines are rounded, and small changes are left
> out. So the tanks are only nearly right when you stop the film and fly on. `DOCK_TO`, `NEW` and
> `GONE` are new, too, and so are the lines for a jump in time, for some of the lamps, for a door
> that was stopped, and for the arm of the shuttle. The original skips words that it does not know.

An engine writes a line when its thrust has changed by a fifth, or by less if the last line was some
time ago. The limit is 0.1 divided by the seconds since the last line, and never more than 0.2. That
is a good idea: a fast change is seen at once, a slow one a little later, and an engine that
trembles does not fill the disk.

## The ship is an actor

When a film runs, the ships in it are actors. A component says so:

```rust
/// A recorded flight that is being shown. Without this resource, nobody shows one.
#[derive(Resource, Debug)]
pub struct Film {
    /// What the clock shows at time 0 of the recording.
    start: f64,
    /// The time at which nothing is left to show.
    end: f64,
    /// What happens to no ship in particular.
    events: Events,
    /// The tracks of ships that do not exist yet.
    waiting: BTreeMap<String, Track>,
    /// The text on the screen.
    pub caption: Caption,
    /// The time warp that the recording had.
    pub warp: f64,
    /// The ship in which the pilot of the recording sat, if it has changed.
    focus: Option<String>,
    /// Where the camera shall go. Whoever moves it takes them out of here.
    cuts: Vec<Cut>,
    /// A date to which the world shall jump after this step.
    leap: Option<f64>,
    /// Whether the recording wants the program to end.
    pub wants_end: bool,
}

/// What happens, in the order of time, and how much of it has happened.
#[derive(Clone, Debug, Default)]
struct Events {
    all: Vec<(f64, Event)>,
    next: usize,
}

impl Events {
    fn new(all: Vec<(f64, Event)>) -> Self {
        Self { all, next: 0 }
    }

    /// Everything that has happened until a time and was not yet asked for.
    fn until(&mut self, time: f64) -> &[(f64, Event)] {
        let coming = &self.all[self.next..];
        let count = coming.iter().take_while(|(at, _)| *at <= time).count();
        let due = self.next..self.next + count;
        self.next = due.end;
        &self.all[due]
    }
}

/// A ship that follows its track. Neither engines nor the ground can move it, and it
/// listens to nobody else. C++: `Vessel::bFRplayback`.
#[derive(Component, Debug)]
pub struct Playing {
    track: Track,
    events: Events,
}

impl From<Track> for Playing {
    fn from(mut track: Track) -> Self {
        let events = Events::new(mem::take(&mut track.events));
        Self { track, events }
    }
}
```

`Playing` means that neither engines nor gravity nor the ground can move this ship, and that it does
not listen to the keys. All systems that move ships look for it. In their place, `play` puts the
ship to where the track says:

```rust
/// A ship whose place comes from its track.
type Shown = (
    With<Ship>,
    Without<Landed>,
    Without<FliesWith>,
    Without<AttachedTo>,
);

/// Puts the ships of the film, and everybody who is docked to them, to where they were.
/// C++: `Vessel::FRecorder_Play`.
fn play(
    clock: Res<Clock>,
    film: Option<Res<Film>>,
    mut voyage: Voyage,
    planets: Planets,
    leads: Query<(Entity, &Playing, Option<&Company>), Shown>,
    rides: Query<&FliesWith>,
    mut ships: Query<Turner, With<Ship>>,
) {
    let Some(film) = film else { return };
    let time = clock.next() - film.start;
    let start = clock.next_date() - time / DAY;
    let find = |body: &str| planets.find(body);
    for (lead, playing, company) in &leads {
        let Some((body, state, turning)) = motion(&playing.track, time, start, &find)
        else {
            continue;
        };
        let others = company.into_iter().flat_map(Company::iter);
        let others =
            others.filter_map(|ship| Some((ship, rides.get(ship).ok()?.frame)));
        for (ship, frame) in once((lead, Frame::default())).chain(others) {
            let (state, turning) = carried((state, turning), &frame);
            if let Ok(mut ship) = ships.get_mut(ship)
                && let Some(flight) = voyage.flight_around(body, state)
            {
                ship.next.0 = turning;
                let flight = flight.from_strongest(voyage.field());
                voyage.end(&mut ship.traveler, flight);
            }
        }
    }
}
```

Everything else goes on as usual. The planets move by their formulas, the doors of an actor need
their seconds, its engines have flames and smoke, and its instruments show what they always show.
Ships that are docked to an actor come with it. And a ship without a track is a real ship. You can
start a film, change to a second ship that is not in it, and fly beside the actor.

After the step, everything happens whose time has come:

```rust
fn tell(&mut self, world: &mut World, time: f64) {
    self.bear(world, time);
    let mut ships = world.query::<(Entity, &Name, &mut Playing)>();
    let mut due: Vec<_> = ships
        .iter_mut(world)
        .flat_map(|(ship, name, mut playing)| {
            let events = playing.events.until(time).to_vec();
            let name = name.to_string();
            events
                .into_iter()
                .map(move |event| (name.clone(), ship, event))
        })
        .collect();
    // In the order of time, and at the same time in that of the names.
    due.sort_by(|(name, _, (at, _)), (other, _, (other_at, _))| {
        at.total_cmp(other_at).then_with(|| name.cmp(other))
    });
    for (_, ship, event) in due {
        // Something that happened before may have taken the ship away.
        if world.get_entity(ship).is_err() {
            continue;
        }
        match &event.1 {
            Event::Gone => destroy(world, ship),
            _ => happen(world, ship, &event, self.start),
        }
        // Old recordings have notes in the files of ships.
        self.obey(world, &event.1);
    }
    for (_, event) in self.events.until(time).to_vec() {
        self.obey(world, &event);
    }
}
```

The events of all ships are sorted by time. If two have the same time, the names decide. Without
this rule, two docked ships could undock and turn on their lamps in another order each time, and the
test that compares two films would sometimes fail.

## You have the controls

The best moment of a film is its end. The note says something like "Take the stick now", and
suddenly the ship is real:

```rust
/// Gives a ship back to the laws of motion.
fn hand_over(world: &mut World, ship: Entity) {
    world.entity_mut(ship).remove::<Playing>();
    show_altitude(world, ship);
    if lead_of(world, ship) == ship && company_of(world, ship).len() == 1 {
        come_down(world, ship);
    }
    // Nobody holds the stick any more. The levers of the large engines stay.
    for part in parts_with::<ThrusterGroup>(world, ship) {
        let group = world.get::<ThrusterGroup>(part).cloned();
        let Some(ThrusterGroup { kind, thrusters }) = group else {
            continue;
        };
        if !kind.turns() && !kind.moves() {
            continue;
        }
        for thruster in thrusters {
            if let Some(mut throttle) = world.get_mut::<Throttle>(thruster) {
                throttle.lever = 0.0;
            }
        }
    }
}

/// Before every step, hands over the ships whose tracks end in it.
// DIVERGES: the original ends the film for all ships with the first track that ends.
fn relieve(world: &mut World, ships: &mut QueryState<(Entity, &Playing), With<Ship>>) {
    let Some(film) = world.get_resource::<Film>() else {
        return;
    };
    let time = world.resource::<Clock>().next() - film.start;
    let is_over = time > film.end;
    let ends = |playing: &Playing| playing.track.end().is_none_or(|end| time > end);
    let ending: Vec<_> = ships
        .iter(world)
        .filter(|(_, playing)| ends(playing))
        .map(|(ship, _)| ship)
        .collect();
    for ship in ending {
        // Ships that are docked to each other move as one, and end as one.
        let lead = lead_of(world, ship);
        if lead == ship || !is_playing(world, lead) {
            for ship in company_of(world, lead) {
                if is_playing(world, ship) {
                    hand_over(world, ship);
                }
            }
        }
    }
    if is_over {
        stop(world);
    }
}
```

It is not much, because the world is complete at any time. The state is there, the spin is there,
the levers are where the engines were, and `FUEL` has told how full the tanks are. Three things need
care:

- The lever of a small thruster stays open only as long as somebody holds a key. In the film
  somebody did. Now nobody does, so these go to zero.
- The autopilot has measured nothing during the film. It gets the altitude and the climb that the
  ship has now.
- The ground may be somewhere else. The recording "DG to the moon" ends 1,735,634.6 meters from the
  center of the Moon. In the elevation data of today, the ground is 205 meters lower at this place.
  `come_down` puts the ship on its feet.

> [!NOTE]
> **Different from the original.** There, the whole film ends as soon as the first ship has no more
> samples. Here each ship is handed over when its own track ends, and the others play on. Ships that
> are docked to each other are handed over together.

How good is this moment? In our example both ships fly on after the film, the one that was recorded
and the actor:

```text
flown on after the film, apart from the flight:
  at  41 s  0.032 m 0.000° 0.03 kg
  at  60 s  0.708 m 0.009° 0.01 kg
  at 120 s  0.804 m 0.037° 0.00 kg
```

After one second they are three centimeters apart, and in the end 80 centimeters. This has a simple
reason. The program that holds the altitude takes the one that the ship has when it begins. The
recorder sees that it has begun when the step is over, and in this step of 1/32 second the ship
climbs by 80 centimeters. So the two ships hold two altitudes, and stay there.

## Notes, views and a list

In a tutorial, texts appear and the camera moves by itself. These are the events in `system.dat`. In
our window "Recorder" they are a list that you can change while the film runs:

![The events of a film, while somebody changes them. The line below the list is the one in the file.](../images/screens/ch08-notes.png)

The original has an editor that knows seven kinds of events, each with fields of its own: one for a
color, one for a place on the screen, one for a camera. Ours shows the line of the file and lets you
type. That works because `Event` can do both, `FromStr` and `Display`:

```rust
/// The selected event as a line of the file. As long as it says nothing, the old event
/// stays. C++: `PlaybackEvent::DrawEdit`.
fn change(&mut self, ui: &mut Ui) {
    let Some(number) = self.selected.filter(|n| *n < self.events.len()) else {
        return;
    };
    let (mut time, _) = self.events[number];
    let mut is_wanted = true;
    ui.horizontal(|ui| {
        let field = DragValue::new(&mut time).speed(0.1).suffix(" s");
        ui.add(field.range(0.0..=f64::MAX).max_decimals(2));
        is_wanted = !ui.button("Delete").clicked();
    });
    let field = TextEdit::multiline(&mut self.line).desired_rows(2);
    let is_new = ui.add(field.desired_width(f32::INFINITY)).changed();
    let event = self.line.replace('\n', " ").parse::<Event>();
    if event.is_err() {
        ui.colored_label(Color32::LIGHT_RED, "The film does not know this.");
    }
    let (old_time, old) = &self.events[number];
    if is_wanted && !is_new && *old_time == time {
        return;
    }
    let event = event.unwrap_or_else(|_| old.clone());
    self.events.remove(number);
    self.selected = None;
    self.has_changed = true;
    if is_wanted {
        let line = std::mem::take(&mut self.line);
        self.insert(time, event);
        // What somebody is typing stays as it is.
        self.line = line;
    }
}
```

While you type, the line is wrong most of the time. As long as it says nothing, the old event stays,
and a red text says that the film does not know this. The buttons below add what one needs most: a
note, the end of a note, and the view that the camera has at this moment. This is how you make a
tutorial. Record a flight. Watch it, and whenever something is worth a word, stop the time, move the
camera, and press "This view" and "Note".

The camera belongs to `orbiter-view` and to the program, and the simulation must not know it. So
`Film` only collects where the camera shall go, and the program takes these wishes after each step.

## Pictures that become a video

A film needs the simulator. A video does not, and you can show it to anybody. The window "Pictures"
writes one picture after the other into a folder. A free program such as ffmpeg makes a video of
them:

```sh
ffmpeg -framerate 25 -i %05d.png -pix_fmt yuv420p flight.mp4
```

One detail decides whether the video looks good. To save a picture takes longer than to draw it. If
the world goes on by the time that has really passed, as in the original, there are ten pictures for
a second that should have 25, and between them the ship makes jumps of different lengths. So while a
video is made, the clock on the wall is ignored:

```rust
/// What somebody wants to have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wanted {
    /// Whether the boxes with texts, the buttons and the windows are not on the picture.
    pub(crate) hides: bool,
    /// So many pictures for every second, until somebody stops them. Without a number it is
    /// only one. C++: `CFG_CAPTUREPRM::SequenceSkip`.
    pub(crate) rate: Option<f64>,
}

/// The pictures that are made at the moment.
#[derive(Resource, Clone, Debug, Default)]
pub(crate) enum Shoot {
    #[default]
    Nothing,
    /// One picture, with this name.
    One { path: PathBuf, hides: bool },
    /// It was taken in the last frame.
    Taken(PathBuf),
    /// Many of them in a folder.
    Many {
        folder: PathBuf,
        hides: bool,
        rate: f64,
        count: u32,
        /// Whether they end with the film.
        has_film: bool,
    },
}

impl Shoot {
    /// How many pictures of a sequence are there.
    pub(crate) fn count(&self) -> Option<u32> {
        match self {
            Self::Many { count, .. } => Some(*count),
            _ => None,
        }
    }

    /// The time between two pictures of a sequence, in seconds. The world goes on by
    /// exactly this time, however long the computer needs for a picture.
    // DIVERGES: in the original it goes on by the time that really has passed. A video
    // made of such pictures runs too slowly and not evenly.
    pub(crate) fn step(&self) -> Option<f64> {
        match self {
            Self::Many { rate, .. } => Some(rate.recip()),
            _ => None,
        }
    }
}

/// Whether the boxes, the buttons and the windows are hidden at the moment.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Curtain(pub(crate) bool);
```

Each step is exactly one twenty-fifth of a second, however long the computer needs. The simulation
is slower than real time in these minutes, and the video runs evenly. This is possible because
Volume 1, Chapter 17, gave the world a single duration for each step, and nobody in it looks at a
real clock.

A sound card does look at a real clock, and so the video is silent for now. The next chapter finds a
way around it.

## In Orbiter

| Here | There |
|---|---|
| `recording.rs`, `recording/files.rs` | `FlightRecorder.cpp` |
| `recording/events.rs`, `cues.rs` | `FlightRecorder.cpp`, `clbkPlaybackEvent` of each ship |
| `recorder.rs`, `playback.rs` | `FlightRecorder.cpp`, `Orbiter.cpp` |
| `desk/recorder.rs` | `DlgRecorder.cpp` |
| `desk/cues.rs` | `PlaybackEd.cpp` |
| `pictures.rs`, `desk/pictures.rs` | `DlgCapture.cpp` |

The original writes its files while you fly. If the program ends in the middle, the lines until then
are there. Ours keeps the recording in memory until you stop it, so a crash loses it. On the other
hand, no disk is touched during the flight. The original also asks whether it shall overwrite a
recording with the same name. Ours never overwrites one and adds a number to the name.

`PlaybackEd.cpp` has 793 lines. A list and a line of text do most of it in about 150, and the price
is that you have to know the words. They are in the User Manual.

## At work

The tutorials are in the Launchpad, in the folders "Tutorials" and "Playback". From the command
line:

```sh
cargo run --release -- --scenario "Tutorials/DG to the moon"
```

`Ctrl`+`F5` opens the recorder. `Ctrl`+`C` starts and stops a recording, and also ends a film. Start
any scenario, press `Ctrl`+`C`, fly for a minute, and press it again. In the Launchpad there is now
a folder "Playback" with your flight.

`ch08_films` plays the 12 recordings of the original that have a scenario, from the beginning to the
end, and tells where the pilot is then:

```text
  length  ships  places  attitudes  events
# Welcome to Orbiter 2026
   237 s      8     488       2803      81
         GL-NT is 9 km above the Moon
3 Minute Tour of Kennedy Space Center
   205 s      1     218        602      25
         GL-01S stands on the Earth
Atlantis undocking
   208 s      2     106        824      32
         STS-101 is 358 km above the Earth
Glider in orbit 1
    85 s      1      44       2319     118
         GL-01 is 177 km above the Earth
Glider in orbit 2
   154 s      1      40        335      28
         GL-01 is 192 km above the Earth
Mojave to Edwards
   336 s      1     216       1115      44
         GL-01S stands on the Earth
DG stunts
   262 s      1     406        757      45
         GL-01 stands on the Earth
DG to the moon
308837 s      2    5489      15766     328
         GL-01 stands on the Moon
DG-ISS Sync Dock
 23623 s      5    2158       8985     889
         GL-02 is 361 km above the Earth
Smack! Rescue
  1201 s      7     798       3062     614
         GL-01 is 1088 km above the Earth
Space Shuttle final approach
   235 s      2     140        390       8
         Atlantis stands on the Earth
Space Shuttle to ISS
 29398 s      6   13827      27027   79683
         Atlantis is 364 km above the Earth
```

The longest one goes to the Moon in 308,837 seconds, or three and a half days, with 5,489 places for
two ships. The largest one has 79,683 events. In "Space Shuttle to ISS" an autopilot opens and
closes the small thrusters all the time, and each change is a line.

## How we know

- `it_writes_the_moments_that_the_original_writes` flies a ship along a formula, once in our `Pen`
  and once in the functions of `FlightRecorder.cpp`, which our oracle has cut out of the original.
  The moments and the numbers must be the same, for both kinds of axes and with a time warp.
- `it_plays_what_the_original_plays` reads the original's files and compares the places, the
  velocities and the attitudes between the samples.
- `a_curve_of_third_degree_is_exact_for_itself` takes a motion that *is* such a polynomial. Then the
  error must be zero.
- `a_flight_is_shown_again` records a flight with engines, wheels and lamps, shows it at another
  frame rate, and compares both after each step.
- `after_the_film_the_ship_flies_on` lets both fly on.
- `ships_dock_and_part_again` and `a_shuttle_loses_its_boosters_again` are about partners.
- `a_glider_flies_to_the_moon_again` plays the longest film. In the end the glider must stand at
  Brighton Beach. `an_astronaut_leaves_the_shuttle_again` has a ship that does not exist when the
  recording begins:

```rust
/// The longest recording: from Cape Canaveral to the Moon in three and a half days.
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn a_glider_flies_to_the_moon_again() {
    let loaded =
        Loaded::read(&installation(), "Scenarios/Tutorials/DG to the moon.scn");
    let mut app = begin(loaded.expect("a scenario with a recording"));
    let world = app.world_mut();
    let glider = world.resource::<Focus>().0.expect("a ship with a pilot");
    assert!(is_playing(world, glider));
    let end = world.resource::<Film>().end();
    assert!((3.0..4.0).contains(&(end / 86_400.0)), "{end}");
    while world.contains_resource::<Film>() {
        let warp = world.resource::<Clock>().warp();
        advance(world, 30.0 / warp);
    }
    assert!(!is_playing(world, glider));
    let landed = world.get::<Landed>(glider).expect("a ship on the ground");
    // Brighton Beach is at 33.44 degrees west and 41.12 degrees north.
    let [longitude, latitude] = landed.spot.position.expect("a place");
    let apart = (longitude + 33.44).hypot(latitude - 41.12);
    assert!(apart < 0.1, "{longitude} {latitude}");
}
```

The old films also found a mistake of ours. A DG-S has two ramjets and a tank for them. In our
design they were the last ones in the list, because it seemed natural to add them at the end. In the
original they are the first. Scenarios and recordings speak about engines and tanks by their
numbers, and in a film with a DG-S the wrong engines burned. Now the test
`the_ramjets_of_the_glider_come_first` makes sure that the order is that of the files.

## What it leaves out

- You cannot wind a film back, and you cannot jump to its middle. Only the time warp makes it
  faster.
- Rudders are recorded only as switched on or off, not how far they move. Displays, the pressure in
  the cabin and damage are not recorded.
- The program saves pictures only as PNG files, and does not put them into the clipboard.

## Summary

- Record states, and the film does not depend on the frame rate or on the next version. Record
  inputs, and a test can repeat a flight exactly.
- Two states determine a cubic. On a circle its error is at most $r(nh)^4/384$, so half as many
  points cost a factor of 16.
- A rule about the *direction* limits this error for every time warp: a new point after 0.1 radians.
- Slerp is the straight line of rotations. Its rate jumps at each sample.
- Over the ground, a landing stays on the runway, whatever the next version thinks about the
  rotation of the Earth.
- Compare the world before and after a step, and nobody has to report to the recorder.
- A film is a component. Take it away, and the ship is real.

## Exercises

1. **How long is a pause?** The rule about the direction allows 0.1 radians between two points. How
   many seconds is that for the Space Station, for a satellite in a geostationary orbit, and for the
   Moon? How large is the error in each case?
   *Hint:* $n = \sqrt{\mu/r^3}$. The error is a fixed part of the radius.
2. **A point at the corner.** A ship flies straight ahead at 100 m/s. After 3.1 seconds its engine
   works for 1.2 seconds with 10 m/s². Record ten seconds with the rules of the original, and once
   more with an extra place whenever the engine starts or stops. How far is the film from the
   flight?
   *Hint:* a corner is where the step has begun, not where it ends.
3. **A sway.** A ship sways by $A = 5°$ to both sides, once in 60 seconds. How far is slerp from the
   truth if there is a sample every $h$ seconds? How long may $h$ be for an error of 0.1°?
   *Hint:* for a straight line between two points the remainder is $\frac{1}{8}h^2$ times the
   largest second derivative.
4. **Read a film.** Write a program that reads "Mojave to Edwards" without any simulation, and
   prints the greatest altitude, the greatest speed over the ground, and what happened when.
   *Hint:* `Recording::read` and `over_ground`. The axes of the Earth may begin anywhere, because
   altitude and speed do not depend on this.
5. **Cut.** Write a function that takes the part between two times out of a track, so that it begins
   at zero. How many samples does it need that were not there before?
   *Hint:* a curve through two points of a cubic, with the right velocities, is the same cubic.
