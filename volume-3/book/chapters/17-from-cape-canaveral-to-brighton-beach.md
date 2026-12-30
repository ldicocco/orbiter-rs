# Chapter 17 · Capstone: From Cape Canaveral to Brighton Beach

At the end of Volume 1 you had a solar system, and at the end of Volume 2 a ship that could dock.
Now everything runs at the same time. This chapter is one flight, from a runway at the sea to a
landing pad at the edge of a lunar bay, in one sitting, without a cut.

It is also the test of the whole volume. Each phase leans on other chapters, and between them there
are no seams to hide in: the mass that is left on the Moon is the result of every small decision
since the brakes were released.

**In this chapter you will learn:**

- how to plan a flight backward, from the landing to the start
- how the phases hand over: from wheels to wings, from wings to engines, from engines to gravity
- how to land without air, and why an engine can be too strong for it
- how to find and measure the weak points of a whole simulator
- what is still missing before others can use it

![A Delta-glider leaves the runway in Florida on the evening of 15 January 2027, local time.](../images/screens/ch17-take-off.png)

## The way

![The flight to the Moon to scale, with its seven phases. The curve is the way from a parking orbit at 200 kilometers in a little less than three days.](../images/ch17-journey.svg)

| Phase | Chapters | What can go wrong |
|---|---|---|
| 1 runway and takeoff | 10, 12 | too little lift for the mass |
| 2 through the air | 3, 4, 5 | too much pressure, too steep |
| 3 parking orbit | 5 | wrong plane for the Moon |
| 4 injection | Volume 2, Chapter 17 | wrong minute |
| 5 capture | Volume 2, Chapter 17 | wrong side of the Moon |
| 6 descent | 5, 8 | too late, or too early |
| 7 landing pad | 10, 12 | too fast |

The last column is why the plan begins at the end. A mistake in one phase is paid in the next one,
and the pilot who stands on the Moon without fuel has made that mistake on the Earth.

## Backward

**The fuel.** Just above the ground of the Moon a circular orbit has a speed of 1.7 km/s, and all of
it must go. Before that the ship has to be captured (0.9 km/s in Volume 2, Chapter 17), leave the
Earth (3.1 km/s, same place) and reach an orbit at all (9.7 km/s in Chapter 5). The sum is 15.4
km/s. With the exhaust speed of the Delta-glider, 40 km/s, the rocket equation says

$$
\frac{m_0}{m_1} = e^{\Delta v/v_e} = e^{15.4/40} = 1.47.
$$

The full ship has 24.5 tonnes, so 16.7 tonnes would arrive, 5.7 of them fuel. That is a comfortable
reserve, and it exists only because these engines are better than anything real. Their exhaust is
nine times as fast as that of hydrogen and oxygen (Exercise 1).

**The morning.** A pilot who lands by eye needs shadows. Under a high Sun the Moon is a white
surface without any depth. The first Apollo landings were planned for places where the Sun had just
risen: when the crew of Apollo 12 climbed out, it was about 7.5 degrees high, and for Apollo 11 it
was 14. We want 10. At Brighton Beach this happens once in a month, and the program can ask the sky
of Volume 1 for the date.

**The window.** The ship cannot turn the plane of its orbit cheaply: at 7.8 km/s a turn by one
degree costs 136 m/s. So the Moon must lie in this plane when the ship arrives. The plane has a
normal $\mathbf{n}$ that is fixed to the runway, and with the runway it turns around the axis of the
Earth once a day. If the flight takes the time $T$, a start at the time $t$ is good if

$$
\mathbf{n}(t)\cdot\mathbf{r}_\text{Moon}(t+T) = 0.
$$

This happens twice a day. But which plane does a climb end in, after a curve over the sea and ten
minutes of steering? A formula would be long. A simulator has a better way: it flies the climb
once, on any day, and looks. The climb does not depend on the date, so seen from the turning
Earth its plane is always the same.

```rust
/// The axis around which a ship flies, as the turning Earth saw it at the start.
pub fn plane(&self, flight: &Flight, start: f64) -> DVec3 {
    let (motion, _) = flight.motion();
    let axes = axes(flight.app.world(), self.earth, start);
    axes.inverse() * motion.angular_momentum().normalize()
}

/// The dates within a day at which a flight with this plane has to start, so that the
/// Moon will be in its plane when the ship arrives.
pub fn windows(
    &self,
    world: &World,
    plane: DVec3,
    first: f64,
) -> impl Iterator<Item = f64> {
    crossings(first, 1.0, 1.0 / 48.0, move |start| {
        let moon = self.moon_at(world, start + DAYS).position;
        (axes(world, self.earth, start) * plane).dot(moon)
    })
}
```

The function `crossings` looks at the sky every half an hour and halves the interval in which the
sign changes. The result:

```text
the plan, backward
  the Sun is 10° high    Tue Jan 19 03:00:37 2027
  a way to the Moon      Fri Jan 15 03:17:44 2027   the Sun 1° high
  a way to the Moon      Sat Jan 16 00:19:14 2027   the Sun 9° high
```

The second start is ours. The ship will land when the Sun is 9 degrees high.

**The orbit around the Moon.** The base lies 41 degrees north of the lunar equator, and a ship that
comes in the plane of the Moon's orbit would never fly over it. Before it is captured it must
already be on the way to an orbit that crosses the pad. Three points make a plane, and we know three
of them: the center of the Moon, the pad, and a place from which the ship comes, half a day before.

```rust
/// The orbit around the Moon that leads over the pad.
pub fn landing(&self, voyage: &Voyage, visit: &Visit) -> Landing {
    let orbit = &visit.orbit;
    let radius = voyage.radius(self.moon) + voyage.altitude;
    let rate = (orbit.mu / radius.powi(3)).sqrt();
    // Three points make a plane: the center of the Moon, the pad, and a place from
    // which the ship comes.
    let from = orbit
        .state_at(orbit.time_to_periapsis(0.0) - DAY / 2.0)
        .position;
    let lowest = orbit.state_at_true_anomaly(0.0).position;
    let mut date = visit.date;
    let mut normal = visit.momentum.normalize();
    // The pad turns with the Moon while the ship is on its way to it.
    for _ in 0..5 {
        let pad = self.direction(voyage.flight.app.world(), date);
        let plane = from.cross(pad).normalize();
        normal = plane * plane.dot(visit.momentum).signum();
        let way = normal.dot(lowest.cross(pad)).atan2(lowest.dot(pad));
        // The descent needs more than half a turn.
        let way = way.rem_euclid(TAU);
        let way = if way < 1.3 * PI { way + TAU } else { way };
        date = visit.date + way / rate / DAY;
    }
    Landing { date, normal }
}
```

The loop is there because the Moon turns while the ship is going around it, slowly, by half a degree
in an hour. That is 13 kilometers at the latitude of the pad.

In Volume 2 one number was changed until another number was zero. Now there are two: the push forward
moves the pass nearer to the Moon or farther away, and the push to the side turns the plane. The
method stays the same. Push a little in each direction, look how far the path moves at the Moon, and
solve two equations with two unknowns. This is Newton's method for two numbers, and after a few
rounds the forecast is less than 200 meters beside the goal.

## Down without air

On the Moon there is nothing to glide on. All the speed has to be taken away by the engines, and
while they do that, the ship falls.

The Delta-glider has two kinds of them for this, and that makes it easier than for the lunar module
of Apollo, which had one engine for both tasks. The main engines look backward, so the ship flies
backward and pushes against its motion with up to 18.6 m/s². The hover engines look down and carry
it. It stays level all the time.

**Along the way** the law is as simple as possible: brake evenly. If the speed $v$ shall fall to
$v_g$ on the way $d$, then

$$
a = \frac{v^2 - v_g^2}{2d}, \qquad t = \frac{2d}{v + v_g},
$$

where $t$ is the time that this takes. The two formulas are asked again in every step. So it does
not matter if the engine was a little weak, or the first estimate wrong: a mistake makes $a$ a bit
larger, and that is all. The goal is not the pad itself but a **gate**, 2,500 meters before it and
500 meters high, where the ship still flies with 50 m/s.

**Downward** we already have a law. In Chapter 5 the climb ended with the function `arrive`: it
gives the acceleration with which something is at a height after a certain time, and has no speed
left. It works downward, too, and the time comes from the braking.

```rust
impl Gate {
    /// The distance from the place at which a ship begins to brake that has this speed and
    /// becomes slower by `braking` m/s in every second.
    pub fn begin(&self, speed: f64, braking: f64) -> f64 {
        self.way.distance + (speed.powi(2) - self.speed.powi(2)) / (2.0 * braking)
    }

    /// The acceleration that leads to the gate, without the part that carries the ship: to
    /// the right, up, and toward the place. The velocity has the same axes. `None` if the
    /// ship is there.
    pub fn brake(&self, way: Way, velocity: DVec3) -> Option<DVec3> {
        let left = way.distance - self.way.distance;
        let time = 2.0 * left / (velocity.z + self.speed);
        (time > 1.0).then(|| DVec3 {
            x: arrive(0.0, velocity.x, time),
            y: arrive(self.way.height - way.height, velocity.y, time),
            z: (self.speed.powi(2) - velocity.z.powi(2)) / (2.0 * left),
        })
    }
}
```

And then the engines turned out to be too good. Apollo went down to 15 kilometers before it braked,
and so do we. With 90 percent of the thrust the orbital speed is gone after 98 seconds. But gravity
is not in a hurry. At first the ship is still so fast that the curve around the Moon carries it, and
its weight comes back only as the speed goes:

$$
g(t) = g\left(1 - \frac{v(t)^2}{v_c^2}\right).
$$

In a time $T$ of even braking a ship falls $\tfrac{1}{4}gT^2$, even if it switches its hover engines
off completely (Exercise 2). In 98 seconds that is less than four kilometers. The small
thrusters push down as well as they can, and the ship arrives above the pad, slow, and 12.5
kilometers too high.

```text
braking from 15 km with a part of the thrust, to a point 500 m high
  share     time     height   sinks with     fuel for   as a point
    90 %     98 s    12500 m      131 m/s     1664 m/s   12354 m  131 m/s
    70 %    127 s     8992 m      171 m/s     1676 m/s    8985 m  168 m/s
    50 %    178 s      718 m      239 m/s     1694 m/s     788 m  237 m/s
    40 %    222 s      502 m        4 m/s     1951 m/s     502 m    4 m/s
    38 %    233 s      501 m        3 m/s     1960 m/s     502 m    3 m/s
    30 %    295 s      501 m        1 m/s     2009 m/s     501 m    1 m/s
    20 %    443 s      500 m        1 m/s     2142 m/s     500 m    1 m/s
```

![The braking from an altitude of 15 kilometers with three parts of the thrust, for a Delta-glider as a point. The pad is 2.6 kilometers below the mean radius of the Moon, so the way begins at more than 17 kilometers above it.](../images/ch17-descent.svg)

Half of the thrust is worse. Now the ship is almost at the right height, but it sinks with 239 m/s,
and the hover engines would need about three kilometers to stop it. Only with 40 percent or less is there
enough time to fall *and* to stop falling. That costs 300 m/s more, because whoever hangs on an
engine for a second pays for a second of gravity. The program uses 38 percent. Exercise 3 finds a
cheaper way.

## In Orbiter

The original has no program that flies to the Moon by itself, and neither has this one. `journey.rs`
belongs to the examples of this volume. Its pilot reads the same instruments and moves the same
levers as you do, only without getting tired. In the simulator you would fly with these displays:

| Phase | Display | Explained in |
|---|---|---|
| runway, air | Surface and HSI | User Manual, Chapter 16 |
| parking orbit | Orbit and Map | User Manual, Chapters 15 and 16 |
| injection, correction | Transfer | User Manual, Chapter 19 |
| capture, descent | Orbit and Map | User Manual, Chapters 15 and 16 |
| last kilometers | VOR/VTOL | User Manual, Chapter 17 |

The base has six pads around its halls, and a radio beacon on 116.30 megahertz in the middle. Each
pad has a transmitter of its own. Pad 5, ours, answers on 132.60. For your first landing the
original has a scenario in which everything is already behind you: `Delta-glider/Brighton Beach`
begins on pad 4, and going up for a minute and coming down again is a good exercise before you try
the long way.

## In Rust

The way between the worlds is the program of Volume 2, Chapter 17: the plan with two pieces, the
search, the burns. It is used and not copied. The package `volume-3` depends on the package
`volume-2`, and a `Voyage` gets the world with air, mountains and buildings that this volume has
built. It notices nothing of that. A forecast that was written for points in empty space works for a
ship that has left a runway an hour before, because the ship is the same entity with the same
components.

What is new is a function that knows all engines of the ship. It gets the acceleration that a law
wants, and it moves the levers:

```rust
/// The acceleration that a group of engines can give now, in m/s².
fn strength(&self, group: Group) -> f64 {
    let thrusts = self
        .engines(group)
        .map(|(engine, _)| engine.force(1.0, 0.0));
    thrusts.sum::<DVec3>().length() / self.mass()
}

/// Puts all levers so that the ship accelerates like this, in the frame of the
/// horizon.
fn accelerate(&mut self, wish: DVec3) {
    let attitude = DQuat::from(self.around().angles);
    let mut along = attitude.inverse() * wish;
    // To the side there are only small thrusters. If they are too weak, the large
    // engines wait for them, or the push would have a wrong direction.
    let aside = (self.strength(Group::Right) / along.x.abs()).min(1.0);
    along *= DVec3::new(aside, 1.0, aside);
    for (push, [plus, minus]) in along.to_array().into_iter().zip([
        [Group::Right, Group::Left],
        [Group::Hover, Group::Down],
        [Group::Main, Group::Retro],
    ]) {
        self.throttle(plus, push / self.strength(plus));
        self.throttle(minus, -push / self.strength(minus));
    }
}
```

The factor `aside` was missing in the first version, and the ship did not land. After the gate it
turns around, so that the pilot can see the pad. For a few seconds its nose points across the way.
The strong engines then followed the wish as well as they could, the weak thrusters at the side
could not, and what came out was a push in a wrong direction. The ship drifted to the side, its
thrusters needed longer than the way was long, and it circled around the pad until its fuel was
gone. The rule that solves this is worth remembering: if one of several engines cannot do its part,
the others must do less, too. The direction of a push is more important than its size.

The last way has a law of its own. The speed shrinks with the distance, so that the ship becomes
slower the nearer it is, and above the pad it sinks with a speed that shrinks with the height:

```rust
impl Gate {
    /// The acceleration from the gate to the ground, in the same axes.
    pub fn settle(&self, way: Way, velocity: DVec3) -> DVec3 {
        /// The braking on the last way, in m/s².
        const BRAKING: f64 = 1.0;
        /// So high above the place the ship stops, in meters.
        const STOP: f64 = 40.0;
        // On the last meters the speed shrinks with the distance.
        let forward = (2.0 * BRAKING * way.distance)
            .sqrt()
            .min(way.distance / 4.0)
            .min(self.speed);
        let climb = if way.distance > 10.0 {
            // Down on a straight line, to a point above the place.
            let slope = (self.way.height - STOP) / self.way.distance;
            let line = STOP + slope * way.distance;
            (line - way.height) / 5.0 - slope * velocity.z
        } else {
            -(way.height / 5.0).clamp(1.0, 8.0)
        };
        // A wrong velocity shrinks to 37 percent in two seconds.
        (DVec3::new(0.0, climb, forward) - velocity) / 2.0
    }
}
```

Both laws know nothing of Bevy, of the ship or of the Moon. They get a way and a velocity, and
return an acceleration. That is why the figure above and the tests can use them without a simulator.

## At work

Here is the log book. The first column counts days, hours, minutes and seconds since the brakes were
released. The altitude refers to the mean radius of the nearest body, the speed to its center.

```text
the log book
  0 00:00:00 brakes off          Earth       0.0 km    408 m/s  24500 kg
  0 00:00:26 in the air          Earth       0.0 km    353 m/s  24294 kg
  0 00:00:56 course east         Earth       1.4 km    590 m/s  24172 kg
  0 00:11:35 parking orbit       Earth     200.0 km   7789 m/s  19055 kg
  0 00:47:36 leaving the Earth   Earth     203.5 km   7784 m/s  19055 kg
  0 00:50:37 engine off          Earth     250.7 km  10892 m/s  17612 kg
  0 03:16:30 corrected           Earth   38664.7 km   3991 m/s  17597 kg
  2 00:47:39 corrected again     Moon    90253.4 km   1139 m/s  17596 kg
  2 21:44:30 braking at the Moon Moon      100.7 km   2548 m/s  17596 kg
  2 21:45:20 orbit of the Moon   Moon       99.9 km   1634 m/s  17198 kg
  2 23:38:35 on the way down     Moon       99.8 km   1614 m/s  17189 kg
  3 00:35:28 braking             Moon       15.1 km   1692 m/s  17189 kg
  3 00:39:21 at the gate         Moon       -2.1 km     55 m/s  16367 kg
  3 00:40:51 on the pad          Moon       -2.6 km      3 m/s  16291 kg
  12 cm from the middle of the pad
```

A few lines need a second look. The ship has 408 m/s before it moves, because Florida turns with the
Earth. It takes off to the northwest, against that motion, and is *slower* after that. The curve to
the east brings the speed back. From the last correction on, the log book names the Moon because it
is nearer than the Earth. The strongest pull out there comes from neither of them. It is that of
the Sun. And the pad has a negative altitude because the lunar bays lie below the mean radius.

![The gate. The ship still flies backward, and its main engines brake for the last time. Behind it is Brighton Beach, at the end of the Montes Jura.](../images/screens/ch17-gate.png)

This is what it costs:

```text
what it costs
  to the parking orbit   10053 m/s  5445 kg
  away from the Earth     3151 m/s  1443 kg
  two corrections           37 m/s    16 kg
  into the lunar orbit     914 m/s   398 kg
  down to 15 km             20 m/s     9 kg
  braking                 1960 m/s   822 kg
  to the pad               186 m/s    76 kg
  all                    16321 m/s  8209 kg
  1.504 times lighter, 5291 kg of fuel left
```

The plan said 15.4 km/s, and it is 16.3. The difference has two parts. The flight began on wheels
and toward the wrong side, which costs 0.35 km/s compared with Chapter 5. And the landing takes 2.2
instead of 1.7, because of the long braking and because the ship hangs on its hover engines for
another minute and a half at the end. The correction is not cheap, either: Volume 2 needed 7 m/s,
and here it is 35, most of it for the plane that leads over the pad. All the same, 5.3 tonnes of
fuel are left. That is enough to fly home (Exercise 6). In the program you do not need them: like the
original, it fills the tanks of a ship that lands on a pad, unless you switch this off. Our example
does.

![Pad 5 at Brighton Beach, 12 centimeters beside the middle. The Sun is 9 degrees high.](../images/screens/ch17-pad.png)

## How we know

**Apollo 11** is the obvious ship to compare with. NASA has published its numbers in feet per second
and nautical miles, and here they are in ours:

```text
compared with Apollo 11
  leaves the Earth with       10834   10823 m/s
  first correction                6      35 m/s
  into the lunar orbit          938     914 m/s
  down to the lowest point       23      20 m/s
  before the braking           1696    1692 m/s
  at an altitude of              12      15 km
  time until the landing        756     323 s
```

Both ships leave the Earth with the same speed, because gravity does not care who flies. The burns
at the Moon differ by a few percent. They depend on the length of the voyage, and ours took four
hours less. The last line is different, and it should be: the lunar module had an engine for
landing that was just strong enough, and its crew had to look for a place without boulders.

**A point instead of a ship.** The last columns of the table with the parts of the thrust come from
a much simpler program. It has no attitude, no thrusters that need time, and a round Moon without a
sky. It uses the same laws, but it adds up the motion by itself. The heights at the gate agree to 150 meters
in the worst case, the speeds to 3 m/s. If the big simulator had a sign or a factor wrong
somewhere between the lever and the ground, these columns would not agree.

**What is missing** is a recording of the same flight in the original. It could not be made for this
book, because the original runs on Windows and needs somebody who flies it. Its parts have been
compared one by one, with the numbers of the oracle in the other chapters: the air, the wings, the
wheels, the bases. The recorder of Volume 4, Chapter 8, will read the original's recordings, and
that will be the place for it.

## Weak points

So how good is the result? A single flight cannot say it. The way to find out is to change something
that *should not* matter, or matters by a known amount, and to look at the end.

There are two ways to look. The first pilot flies **by the clock**: the same burns, at the same
second, for the same time as in the log book, with closed eyes. This shows how sensitive the world
is. The second one flies **with open eyes** and makes a new plan whenever the first program did.

For the first pilot we need a measure. The altitude above the Moon is a bad one: a ship that passes over
the pole instead of the equator has the same altitude and is somewhere else entirely. A better one is
the arrow from the center of the Moon to the line on which the ship *would* pass if the Moon did not
pull. Its length and direction follow from the angular momentum and the speed far away:

```rust
/// How far beside the center of a body a ship would pass if the body did not pull, as an
/// arrow along the axis around which it flies. Unlike the altitude, this changes evenly
/// with every push.
pub fn offset(visit: &Visit) -> DVec3 {
    visit.momentum / visit.orbit.speed(f64::INFINITY)
}
```

The distance between two such arrows tells how far a ship misses its goal:

```text
the same flight in other worlds
                            by the clock        with open eyes
                            nose    misses      first       fuel   from the
                            behind  its goal    correction  left   middle
  the same again              0.3°       0 km     35.0 m/s   5291 kg    12 cm
  steps of 10 s               0.3°       1 km     35.0 m/s   5291 kg    12 cm
  steps of 120 s              0.3°      13 km     35.1 m/s   5291 kg    12 cm
  no calm before a burn       7.9°    1148 km     33.2 m/s   5293 kg    12 cm
  another model of the air    0.3°      93 km     34.0 m/s   5289 kg    12 cm
  lumps in Earth and Moon     0.3°    3391 km     43.0 m/s   5290 kg    11 cm
  a second late               0.3°     255 km     35.0 m/s   5291 kg    12 cm
  a minute late               0.3°   15712 km     33.3 m/s   5292 kg    12 cm
```

Read it from the top.

- **The same again** misses by zero. This is not a matter of course. A simulator that adds up forces
  in a random order, or in several threads, would not repeat itself. Ours does, to the last bit.
- **The length of the steps** does almost nothing. Between two burns the ship takes steps of a
  minute, and with steps of ten seconds the end is one kilometer away, at the distance of the Moon.
  This is the work of the integrators in Volume 1, Chapter 9.
- **No calm before a burn** was a real mistake, and this table found it. The first version of the
  program let time run with steps of a minute until the second of the burn. The orbit does not mind.
  But the autopilot that holds the nose forward looks only once in every step, and the direction of
  flight turns by four degrees in a minute. When the engine started, the nose was 7.9 degrees
  behind, and the ship would have missed its goal by 1,148 kilometers. Now the last two minutes
  before a burn have steps of a second. Every pilot of Orbiter knows the rule: leave time warp
  *before* the engine starts.
- **Another model of the air** changes the climb by a kilogram of fuel. That is hardly worth talking
  about, and it moves the end by 93 kilometers.
- **Lumps** are the largest weakness of the default settings. The simulator treats planets as balls
  unless you ask for more (Volume 1, Chapter 15). The bulge of the Earth pulls at the ship for the
  36 minutes in the parking orbit and all the way up, and it moves the end by 3,391 kilometers,
  almost twice the radius of the Moon. For a real flight this setting would be a must.
- **A second** too late is 255 kilometers, and a minute about sixty times as much. No other line shows so
  well what kind of thing an orbit is. It is a clock, and whoever aims with it has to read it well
  (Exercise 5).

And now the right half of the table. With open eyes *nothing* changes. The first correction becomes
8 m/s larger in the worst case, the ship has two kilograms of fuel more or less at the end, and it stands
within a centimeter of the same point on the pad.

This is the most important result of the chapter, and it is not about simulators. The flight to the
Moon does not work because everything is known exactly. It works because somebody looks where the
ship really is, and pushes a little, before a small mistake has time to become a large one. Apollo
planned four corrections for the way out, and used one.

## What it leaves out

- **The pilot's eyes.** The program knows the distance to its pad exactly. A pilot reads it from an
  instrument that depends on a radio beacon, and behind the horizon there is none.
- **Mountains.** It does not look at the ground before it. The way leads over a plain, and that was
  checked beforehand (Exercise 3).
- **Failure.** All engines start, and all burn as strongly as it says in their papers.
- **Heat, food, sleep.** Three days in a cabin of the size of a car are not a computation.

And the program as a whole? It flies, but it is still a workbench. You start it with a command and a
file. You cannot save a flight from the program, plug in a joystick, sit in a real cockpit, hear an
engine, or give it to a friend who does not have Rust. There is one more
ship to build that is not a toy, with all its switches. Volume 4 does that.

## Summary

- Plan backward: the landing decides on the date, the orbit around the Moon, the push on the way,
  the plane of the parking orbit, and the minute of the start.
- A rehearsal in a simulator can replace a formula. The plane of a climb turns with the Earth, and
  twice a day it contains the Moon.
- Braking evenly needs the acceleration $v^2/2d$. The formula is asked again in every step, and so
  it corrects its own mistakes.
- Without air a ship falls only as gravity lets it, at most $\tfrac{1}{4}gT^2$ while it brakes. An
  engine that is too strong leaves no time to come down.
- If one engine cannot do its part of a push, all others must do less.
- To test a whole simulator, change what should not matter. To land in spite of its mistakes, look
  and correct.

## Exercises

1. **Real engines.** The flight needed 16.3 km/s, and the empty glider has 11 tonnes. How heavy
   would it have to be at the start with an exhaust speed of 4.4 km/s, which hydrogen and oxygen
   reach, and with 3.0 km/s? How did Apollo get around this?
   *Hint:* the rocket equation counts what arrives. What if a part of the ship does not have to
   arrive?
2. **Falling while braking.** A ship brakes evenly from the speed of a circular orbit to zero in the
   time $T$. Show that it falls $\tfrac{1}{4}gT^2$ and sinks with $\tfrac{2}{3}gT$ at the end if
   nothing carries it. Compare this with the first two lines of the table with the parts of the
   thrust. Do not forget that the small thrusters of 5,000 newtons push downward.
   *Hint:* the speed is $v_c(1 - t/T)$. Integrate the formula for $g(t)$ twice.
3. **Lower and later.** Change `lowest` and `share` in `Journey`. How much fuel can you save, and
   what limits you? First find out how high the ground is on the last 500 kilometers.
   *Hint:* `Relief::height` gives the height of a place, and `lander.rs` knows the direction from
   which the ship comes.
4. **Mornings.** On which days in the first half of 2027 is the Sun 10 degrees high at Brighton
   Beach, and when would you have to start? Why is the time between two mornings not the time in
   which the Moon goes around the Earth once?
   *Hint:* `Goal::morning` and `Goal::windows`.
5. **A second.** The ship flies with 7,784 m/s at a distance of 6,574 kilometers from the center of
   the Earth. By which angle does it move in a second, and how much is that at the distance of the
   Moon? The table says 255 kilometers. Where is the rest?
   *Hint:* the Moon moves, too. From which direction does the ship come, as seen from there?
6. **The way back.** Is the fuel enough for the flight home? Make a plan with the numbers of this
   chapter, and let the ship brake into an orbit around the Earth before it goes down as in Chapter
   6. Then write the program. This is the exercise of all exercises.
   *Hint:* the push away from the Moon is as large as the capture was.
