# Chapter 19 · Capstone: From Low Orbit to the ISS

A Delta-glider flies around the Earth, 200 kilometers high. The International Space Station is
somewhere else: twice as high, sixty degrees ahead, and in an orbit that is tilted against yours.
Eight hours later the ship hangs on a port of the station. In between, nobody has touched the
controls.

![The end of the mission. The Delta-glider is docked to the Space Station, 405 kilometers above the Earth.](../images/screens/ch19-docked.png)

There is no new physics in this chapter and no new instrument. That is the point of it. Each part of
this volume works by itself, and each has its tests. But a flight needs all of them, one after the
other, and every part begins with what the one before it has left behind. Does the whole thing work,
too? And if something goes wrong on the way, who notices?

**In this chapter you will learn:**

- how to turn a goal into a list of conditions
- how to estimate a whole mission on one sheet of paper
- why a plan must be able to fail, and which mistakes are cheap
- why the last kilometer needs patience
- what a complete mission tests, and what it cannot see
- what the milestone of this volume means

## The plan

To dock, the ship must be at the same place as the port, at the same time, with the same velocity
and the right attitude. Nobody can take care of all this at once. So we put it in an order:

![Four conditions, one after the other. Each has its own instrument, and the arrows say when it is met.](../images/ch19-plan.svg)

The order is not a matter of taste. The *plane* comes first, because it can be turned only at a
node, and because all the rest is easy only for ships in the same plane. The *time* is next. It
depends on the size of the orbit, and it is the only condition that needs hours. The *velocity*
comes third, because it makes sense only near the station. The *axis* is last, and it is a matter of
meters.

Look at the arrows. They do not say what the ship does. They say what must be true before the next
part may begin. A list of burns would be shorter: at 0:17 burn for five seconds, at 4:56 burn again.
But a list like this is right only if everything before it was right. A condition can be checked,
and it does not matter how the ship got there.

## On one sheet of paper

Before we write a program, we should know what it has to find. The formulas are from Chapters 12 and 13.

**The plane.** The tilt is 0.7 degrees, or 0.0122 radians, and the ship flies 7788 m/s. Turning the
velocity by this angle costs $7788 \cdot 0.0122 = 95$ m/s. This is more than any other burn of the
mission, for an angle that you would hardly see.

**The time.** 200 kilometers high, a revolution takes 88.4 minutes. The station is at 404 kilometers
and needs 92.5. In every hour the ship gains 11 degrees. When should it leave the low orbit? It
shall arrive below and behind the station: 10 kilometers lower, and 100 kilometers farther back. The
climb is half of an ellipse and takes 45 minutes. The ship goes around by 180 degrees in this time
and the station by 176, so the ship gains 4.2 degrees. Another 0.8 degrees are the 100 kilometers.
So it has to leave when it is 5 degrees behind. From 60 to 5 degrees, at 11 degrees per hour, this
makes five hours of waiting. It costs nothing.

**The climb.** Two burns of 57 and 56 m/s.

**The second rise.** On the new circle, 10 kilometers below the station, the ship gains only 17 m/s,
or 94 kilometers per revolution. This is the time to measure and to correct. The last 10 kilometers
up cost less than 6 m/s, and the ship stops one kilometer behind the station.

![The distance to the station during the whole flight, computed with the formulas of this section. The scale is logarithmic.](../images/ch19-chase.svg)

Why not climb to the station at once? Because the error grows with the distance. A mistake of one
meter per second in the first burn moves the other end of the ellipse up or down by three and a half
kilometers. The place 100 kilometers behind and 10 kilometers below is a net. If the burn is a
little bad, the ship is still below the station and still behind it. It still comes closer by
itself, and it cannot hit anything.

Together this is 214 m/s, and a bit more for corrections and for the last kilometer. The
Delta-glider has nearly thirty thousand with full tanks (Appendix B), and about half of that at the
start of this flight, so a pilot can make many mistakes. With Atlantis, which has about five
hundred, one has to be careful.

## The port turns away

One thing is missing on this sheet. In Chapter 14 the port looked at the ship. Will it do so when we
arrive?

The station keeps its direction in space, because nothing turns it. But the direction to the ship
behind it turns, once in every revolution:

![The station keeps its direction in space. Only at one place of its orbit does the port look back at the ship that follows.](../images/ch19-port.svg)

For a pilot who flies a kilometer behind the station it looks as if the station turned slowly around
itself, once in 92.5 minutes. Only once in each turn does the port look back. You could fly around
the station to the other side, but this costs fuel and is much work. It is better to wait. In the
last ten minutes before the ship arrives, the port turns by another 39 degrees, and a good plan must
know this, too.

## In Orbiter

The original has two scenarios for the end of this flight, `ISS Approach` with a ShuttleA and
`DG ISS Approach` with a Delta-glider. Both begin 583 meters from the station. `Mission 1` in the
folder `Checklists` is the whole thing: it begins on a runway in Florida. Its first half needs air,
and that is the subject of Volume 3.

And then there is `DG-ISS Sync Dock` in the folder `Tutorials`. It shows a flight of six and a half
hours, with explanations on the screen. It is one of the best ways to learn this. But nobody flies
there. The scenario is a *recording*. The original has written down where both ships were and how
they were turned, and now it puts them at these places again.

This is worth a thought, because a recording and a program look the same on the screen. The
recording always ends with a docked ship. It would do so if the engines were too weak, and even if
gravity pointed the wrong way. It tells you what was right once. Our program has to find its way
with the simulator as it is today. That is why it is a test, and a recording is not.

## In Rust

The programs that flew in Chapters 12 to 14 were parts of three examples. Now they move into a
module of their own, `pilots.rs`, and the examples use them from there. For such a move the
snapshots of the outputs are perfect: all three examples must print the same text as before, to the
last digit.

The mission is a struct with the flight and a log. It needs one line per condition:

```rust
/// Flies the whole way: one condition after the other.
pub fn fly(&mut self) -> Result<(), Failure> {
    self.note("start");
    self.same_plane()?;
    self.same_time()?;
    self.same_plane()?;
    self.same_velocity();
    self.same_axis()
}
```

A step that cannot meet its condition returns an error, and the question marks end the flight there.
There is no `if` in this function, and no other way to get from one step to the next. Only
`same_velocity` checks nothing: it flies to its place and stops there. If you compare it with the
diagram, there is one difference: `same_plane` is called twice. After the hours of waiting it has to
be checked again, and if nothing has changed, this costs nothing.

Here is the first step:

```rust
/// Turns the plane of the orbit until it is that of the station.
fn same_plane(&mut self) -> Result<(), Failure> {
    /// What is good enough, in degrees.
    const GOOD: f64 = 0.1;
    let mut tries = 0..3;
    while plan(&self.flight).tilt.to_degrees() > GOOD {
        tries.next().ok_or("the plane does not become the same")?;
        let (side, burn) = next_node(&self.flight).ok_or("a node")?;
        if burn.start() < TURN {
            // Too late for this one.
            self.flight.wait(2.0 * TURN);
        } else {
            align(&mut self.flight, (side, burn));
            self.note("plane turned");
        }
    }
    Ok(())
}
```

The loop does not count how often it has done something. It asks whether it is done. The range
`tries` is there for the case that this never happens: `next` takes one number out of it, and when
it is empty, `ok_or` makes an error of the `None`. Without it, a bug anywhere in the simulator could
make this loop run forever.

The second step waits and climbs:

```rust
/// Waits in the low orbit, and climbs so that the ship arrives below and behind the
/// station.
fn same_time(&mut self) -> Result<(), Failure> {
    const BELOW: f64 = 10e3;
    const BEHIND: f64 = 100e3;
    loop {
        let (ship, mu) = self.flight.motion(self.flight.ship);
        let (station, _) = self.flight.motion(self.flight.station);
        let radius = station.position.length();
        let climb = Hohmann::new(mu, ship.position.length(), radius - BELOW);
        // On the way up, the ship goes half around, and the station not quite.
        let station_rate = rate(&self.flight);
        let gain = PI - station_rate * climb.time;
        let behind = -relative(&self.flight).position.x / radius;
        let rest = behind - BEHIND / radius - gain;
        let rest = rest / (self.flight.orbit().mean_motion - station_rate) - TURN;
        if rest < 0.0 {
            return Err("the station is too near".into());
        }
        // What the orbit is like at the moment is not exactly what it is on average. So
        // the program looks again after half of the time.
        if rest < 10.0 {
            self.flight.wait(rest);
            break;
        }
        self.flight.wait(rest / 2.0);
    }
    self.note("waited");
    let mut tries = 0..3;
    loop {
        self.go_to_height(-BELOW);
        // Too low is less bad than too high: a ship above the station falls behind.
        let below = -relative(&self.flight).position.y;
        if (0.4 * BELOW..2.0 * BELOW).contains(&below) {
            return Ok(());
        }
        tries.next().ok_or("the height does not become right")?;
    }
}
```

The program computes how long to wait, but it waits only for half of this time. Then it computes
again. The numbers of an orbit are those of the moment, and pulls that are not in the formula change
them a little. A small error in a wait of five hours is a large one in kilometers. An error in the
last ten seconds is not. This is a good rule for everything that you can measure again: do not go
all the way with an old number.

At the end stands the net from above, as a range. The heights that it accepts are not symmetric
around the goal, for a reason that we will see soon. If the ship is somewhere else, it tries again,
with the same function. And this function does not care whether the ship is too low or too high:

```rust
/// Flies to a circle above or below the station, with two burns.
fn go_to_height(&mut self, up: f64) {
    let flight = &mut self.flight;
    let (station, _) = flight.motion(flight.station);
    let goal = station.position.length() + up;
    let height = |flight: &Flight| flight.motion(flight.ship).0.position.length();
    // The sign makes one rule of two: climb until it is enough, or go down.
    let (direction, sign) = if goal > height(flight) {
        (Direction::Prograde, 1.0)
    } else {
        (Direction::Retrograde, -1.0)
    };
    flight.point(direction);
    flight.wait(TURN);
    let aim = goal + std::mem::take(&mut self.mistake);
    // The height on the other side of the Earth.
    let axis = |flight: &Flight| flight.orbit().elements.semi_major_axis;
    flight.burn(1.0, |flight| {
        sign * (2.0 * axis(flight) - height(flight) - aim) > 0.0
    });
    self.note("first burn");

    let flight = &mut self.flight;
    flight.wait(PI / flight.orbit().mean_motion);
    // On a circle, the difference of the speeds belongs to the difference of the
    // heights.
    flight.burn(1.0, |flight| {
        let Relative { position, velocity } = relative(flight);
        let circle = -1.5 * rate(flight) * position.y;
        sign * (velocity.x - circle) > 0.0
    });
    self.note("second burn");
}
```

There are two conditions in it that end a burn, one for each. Neither of them is a time or a number
of meters per second. The first burn is over when the other side of the orbit is high enough. The
second is over when the ship has the speed that belongs to a circle at its own height, and this is
the height where it *is*, not the one where it should be. If the first burn was bad, the second one
still makes a circle.

`mistake` is the hole through which we will push a stick into the wheel. `take` reads it and leaves
a zero, so that only the first burn is wrong.

The third step uses `approach` from Chapter 13, and the last one is about the port that turns away:

```rust
/// Waits until the port looks at the ship, flies there, and docks.
fn same_axis(&mut self) -> Result<(), Failure> {
    /// The seconds for the way to the port.
    const WAY: f64 = 600.0;
    /// Where this way ends, in meters before the port.
    const BEFORE: f64 = 300.0;
    let rate = rate(&self.flight);
    let [_, axis] = self.port()?;
    // The angle until the port looks back along the orbit.
    let angle = (PI - axis.y.atan2(axis.x) - rate * WAY).rem_euclid(TAU);
    let rounds = (angle / (rate * WAY)).ceil();
    // It is hard to stand still. Every ten minutes the program goes back to its place.
    for _ in 0..rounds as u32 {
        let place = DVec3::new(-1e3, 0.0, 0.0);
        self.come_to(place, angle / rate / rounds);
    }
    self.note("the port looks");

    let [place, axis] = self.port()?;
    let goal = later(place + BEFORE * axis, rate * WAY);
    self.come_to(goal, WAY);
    self.note("at the port");
    // Two pilots at the same controls would work against each other.
    self.flight.take_over();
    dock(&mut self.flight, |_, _| ())?;
    self.note("docked");
    Ok(())
}

/// Where the port with the radio beam is, and to where it looks, both in the axes
/// of the station.
fn port(&self) -> Result<[DVec3; 2], Failure> {
    let flight = &self.flight;
    let cockpit = flight.cockpit();
    let goal = Guide::Receiver(0).goal(cockpit, None);
    let port = goal.and_then(|goal| goal.port).ok_or("a radio beam")?;
    let port = cockpit.port_from_here(port).ok_or("a port")?;
    let [ship, station] =
        [flight.ship, flight.station].map(|it| flight.motion(it).0);
    let place = port.origin + ship.position - station.position;
    let to_axes = orbit_axes(station).transpose();
    Ok([to_axes * place, to_axes * (port.rotation * DVec3::Z)])
}
```

`axis` is the direction of the port as the station's axes see it. The function `later` turns it, and
with it the place of the port, to where they will be in ten minutes.

One line in there is the lesson of a failed flight. The first version of the program came to the
port and then did nothing. The ship still had its autopilot on, which held the nose in the direction
of flight, and it worked against every turn that the docking pilot asked for. Both were right, and
both had passed their tests. `take_over` switches the autopilot off.

## At work

`ch19_mission` loads the scenario `from-low-orbit.scn` and flies. It draws no window, so the eight
hours take less than three seconds. The log has one line for each event. As in Chapter 13, the
places are those that the station sees: how far the ship is ahead, and how far above.

```text
The plan
 time  event           forward       up     tilt      m/s   spent
 0:00  start           -7.095M  -204.4k   0.700°   360.33     0.0
 0:17  plane turned    -6.724M  -206.6k   0.001°   361.74    96.7
 4:56  waited          -629.8k  -206.6k   0.001°   364.29    96.7
 4:57  first burn      -606.7k  -206.7k   0.001°   423.41   154.3
 5:43  second burn     -91.32k  -10.22k   0.001°    17.54   211.0
 6:46  waited          -29.91k  -11.86k   0.001°    21.09   211.0
 7:28  stopped         -1.008k   -21.32   0.000°     0.05   220.6
 7:33  the port looks  -1.000k     0.01   0.000°     0.00   220.9
 7:43  at the port      -314.1     6.42   0.000°     0.00   224.2
 7:53  docked           -24.09   -11.12   0.000°     0.03   230.8
```

Compare it with the sheet of paper. The plane is 97 m/s instead of 95, because the column counts all
the fuel, also that of the small thrusters that turn the nose and hold it. The ship leaves after 4
hours and 56 minutes. The climb is 114 m/s, one more than planned. It arrives 91 kilometers behind
the station and 10.2 below it, where we wanted 100 and 10. Everything together costs 231 m/s.

In the last line the ship is docked, but it is 24 meters behind the station and 11 below it. This is
no error. These are the distances between the two centers, and the port is not in the center.

### Fly it yourself

Load `volume-2/code/scenarios/from-low-orbit.scn`. The left display is the Sync Orbit MFD and the
right one is Align Planes:

![The start of the mission in the cockpit. The station is 60 degrees ahead, and the next node is 1030 seconds away. The burn there costs 95 meters per second and takes five seconds.](../images/screens/ch19-start.png)

This is the log of the program again, as a list for a pilot:

| When | What to do | It is good when |
|---|---|---|
| 17 minutes | at the node `DN`, turn to normal with `;` and burn five seconds | `RInc` is below 0.1° |
| `DLng` is 5.1° | prograde with `[`, burn three seconds | the highest point is 10 km below the station |
| at the highest point | prograde, burn three seconds | the orbit is a circle |
| the station is 30 km away | the second rise, with the small thrusters | you are as high as the station |
| 1 km away | stop, and wait for the port | the velocity in the head-up display is zero |
| the port looks at you | what you have learned in Chapter 14 | the ports catch each other |

You will not fly it like the program, and you do not have to. Perhaps you raise only one side of the
orbit and let the Sync Orbit MFD find the revolution in which you meet. Exercise 1 compares both
ways. Use the time warp for the waiting, and go back to normal time early enough. Write your own
log, with the time and the fuel of each step, and compare it with that of the program.

## When the plan fails

It will. The burn was too long, somebody read the wrong line, the engine coughed. So we give the
program a bad first burn. It aims 20 kilometers too high, which is 6 m/s too much:

```text
The first burn aims 20 km too high
 time  event           forward       up     tilt      m/s   spent
 0:00  start           -7.095M  -204.4k   0.700°   360.33     0.0
 0:17  plane turned    -6.724M  -206.6k   0.001°   361.74    96.7
 4:56  waited          -629.8k  -206.6k   0.001°   364.29    96.7
 4:57  first burn      -606.6k  -206.7k   0.001°   429.34   160.1
 5:43  second burn     -138.7k   9.976k   0.001°    16.95   222.4
 5:44  first burn      -139.8k   10.09k   0.001°    22.84   228.8
 6:30  second burn     -146.3k  -10.18k   0.001°    17.32   234.5
 8:27  waited          -20.64k  -11.93k   0.001°    21.23   235.2
 9:09  stopped         -1.020k   -14.76   0.000°     0.05   245.5
10:38  the port looks  -1.000k    -0.03   0.000°     0.00   245.7
10:48  at the port      -314.1     7.21   0.000°     0.00   249.1
10:58  docked           -24.13   -11.03   0.000°     0.03   255.6
```

Follow it line by line. After the second burn at 5:43, the ship is on a good circle, but 10
kilometers *above* the station instead of below it. There it is slower than the station and falls
behind. If the program had a list of burns, it would go on with the next one, and the two would
never meet. But the condition is not met. So the ship turns around, goes down with two burns, and is
where it should be, 47 minutes later. It is farther behind now, so it has to wait longer. In the end
it docks three hours late, and the mistake has cost 25 m/s.

What if the burn is too weak? Then the ship arrives too low, and it is fast there. It may pass the
station before anybody has repaired something. Exercise 3 has a table with mistakes of both kinds,
and it shows a rule: *too high costs time, too low costs fuel*. A bit too low is not bad, because
the ship still comes closer. This is why the net is larger below than above.

The third flight has no mistake by the pilot. It is the world that is different. In
Volume 1, Chapter 15, the bulge of the Earth turned the planes of orbits by some degrees per day.
The simulator leaves it off at first, as the original does. Now we switch it on:

```rust
report("The plan", Mission::begin(&orbiter)?)?;

let mut mission = Mission::begin(&orbiter)?;
mission.mistake = 20e3;
report("The first burn aims 20 km too high", mission)?;

let mut mission = Mission::begin(&orbiter)?;
let earth = mission.flight.body("Earth").ok_or("the Earth")?;
let mu = mission.flight.cockpit().mu(earth).ok_or("a mass")?;
let bulge = Harmonics::zonal(6.378e6, mu, &[1.0826e-3]);
let world = mission.flight.app.world_mut();
world.entity_mut(earth).insert(Uneven(Arc::new(bulge)));
report("The Earth has a bulge", mission)
```

```text
The Earth has a bulge
 time  event           forward       up     tilt      m/s   spent
 0:00  start           -7.095M  -204.4k   0.700°   360.33     0.0
 0:17  plane turned    -6.728M  -213.8k   0.066°   361.35    96.6
 4:43  waited          -631.1k  -208.3k   0.109°   362.60    96.6
 4:44  first burn      -608.1k  -208.9k   0.110°   426.65   158.3
 5:30  second burn     -59.76k  -14.11k   0.119°    28.45   214.4
 6:07  plane turned    -29.85k  -10.62k   0.001°    17.36   231.1
 6:11  waited          -26.08k  -12.09k   0.001°    20.72   231.8
 6:53  stopped         -1.011k   -18.23   0.000°     0.05   249.5
 7:33  the port looks  -1000.0    -0.16   0.000°     0.00   249.7
 7:44  at the port      -314.1     4.54   0.000°     0.00   253.1
 7:53  docked           -23.97   -11.36   0.000°     0.03   259.7
```

At the height of the ship, orbits turn faster than at the height of the station. While the ship
waits, the planes that were nearly equal drift apart, and after the climb the tilt is 0.119 degrees.
This is above the limit. The second call of `same_plane`, which had nothing to do before, turns the
plane again for 17 m/s. Nobody has told the program that the world is different. It docks all the
same, and again after 7 hours and 53 minutes.

## How we know

A mission like this is a test of nearly everything in two volumes: the ephemerides, gravity, the
integrators, engines, tanks, attitude, autopilots, radios, ports. In the tests, the program flies
four times. It takes over at three different times, so that the ship is at other places and comes to
other nodes, and once it makes the mistake from above:

```rust
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_program_docks_from_other_places_and_after_a_mistake() {
    for (minutes, mistake) in [(0.0, 0.0), (25.0, 0.0), (50.0, 0.0), (0.0, 20e3)] {
        let mut mission = Mission::begin(&orbiter()).unwrap();
        // Until the program takes over, the ship flies on: to another place, and to
        // other nodes.
        mission.flight.wait(60.0 * minutes);
        mission.mistake = mistake;
        mission.fly().unwrap();
        let end = mission.log.last().unwrap();
        assert_eq!(end.what, "docked");
        assert!(end.spent < 260.0, "{end}");
        assert!(end.time < 12.0 * 3600.0, "{end}");
    }
}
```

And the pilot of Chapter 14 has to dock in `DG ISS Approach`, a scenario of the original that we
have not made to fit:

```rust
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_pilot_docks_in_a_scenario_of_the_original() {
    let demo = orbiter()
        .read("Scenarios/Demo/DG ISS Approach.scn")
        .unwrap();
    let mut flight = Flight::begin(&orbiter(), &demo.text).unwrap();
    dock(&mut flight, |_, _| ()).unwrap();
    let own = flight.cockpit().ports(flight.ship).next().unwrap();
    assert!(flight.cockpit().docked_to(own).is_some());
}
```

But how good are these tests? One can find out. We made a copy of the simulator and broke it on
purpose, nine times, always in one place. This is what happened to the first flight:

| What we broke | Docked? | The log |
|---|---|---|
| thrusters turn the ship to the wrong side | no | |
| the spin turns the ship to the wrong side | no | |
| ships move first, and the engines push after that | no | |
| the Earth pulls 1% more strongly | no | |
| engines are 2% too weak | yes | 235.4 m/s instead of 230.8 |
| the Earth pulls 0.01% more strongly | yes | 231.5 m/s |
| a wrong sign in Euler's equations (Chapter 2) | yes | 231.0 m/s |
| RK2 instead of RK4 for the longer steps | yes | some last digits are different |
| a port on a turning ship moves to the wrong side | yes | the same, to the last digit |

The first four are what one hopes for. If something is badly wrong, the ship does not arrive.

The next four are the price of a good pilot. The program measures and corrects, and so it corrects
the errors of the simulator as well. Weak engines burn a little longer. A wrong sign that turns the
nose by a hair is one more small error to correct. The better the pilot, the fewer the complaints.
So the end of a mission is a bad place to look for small errors, and we do not look only there:
`run_examples.py` compares the whole log with the text in this book. There, all four show up.

This was an open question when we planned this chapter: should the test be a fixed list of burns,
which reacts to every small change, or a program that corrects itself? Now we know the answer. The
program must correct itself, because otherwise it would not arrive after any improvement. And its
log must be compared to the last digit, because otherwise nobody would hear about the small errors.

The last line of the table is the most important one. The velocity of the port was wrong, and
nothing noticed it, not even the last digit. The station does not turn, so its ports move exactly
like its center, with either sign. No mission of this kind can ever find this error. The test from
Chapter 14 finds it at once, because two docked ships that turn together must see a velocity of
zero. A large test does not replace the small ones. It tells you that the parts fit. That each part
is right, you have to ask each part.

## What it leaves out

- **The air.** At 200 kilometers there is still enough of it to bring a ship down within days. Real
  ships do not wait there for long. The test flies without air. Volume 3 brings it.
- **The way up.** A real mission begins on the ground, and the launch is timed so that the station's
  plane is above the launch site and the phase is right. Then there is little to turn, and little to
  wait for. Even the bulge has its place in such a plan: while the ship waits in the lower orbit, it
  turns away the rest of the tilt for free.
- **Doubt.** Our program reads the exact place of both ships out of the simulator. A real ship
  measures it, with errors, and has to guess how large these are.
- **The station.** The program does not know that the station has solar panels. Nothing tells it
  that it flies through one. The simulator does not know it either: in this volume, ships touch
  only at their ports. Volume 3, Chapter 11 changes that.
- **People.** In a real approach, there are points where the ship stops and somebody has to say yes.
  `same_velocity` ends at a place that would be good for that.

## The milestone

This is the end of Volume 2, and milestone M3 of `ROADMAP.md` is reached. In Volume 1 the program
was an orrery: planets and moons that nobody could touch. Now there is somebody in it. You can fly a
ShuttlePB and a Delta-glider in space, with a head-up display and multifunction displays. You can
change every orbit, meet a station, dock, carry a load, fly to the Moon and come back, and find the
way to Mars.

What you cannot do is land. The Earth is a ball without air and without ground that deserves the
name. Wings do nothing, and the way home ends at the top of the atmosphere. That is where Volume 3
begins.

## Summary

- A mission is a list of conditions, and not a list of burns. The next part may begin when the
  condition of the last one is met, no matter how.
- The order is plane, time, velocity, axis. The plane costs the most fuel, and the time costs only
  patience.
- Aim at a place from which nothing bad can happen: below and behind the station, where the ship
  comes closer slowly and by itself.
- Too high costs time, and too low costs fuel.
- A station that keeps its direction in space looks back at you only once per revolution.
- Waiting for half of the time and then measuring again is better than waiting for all of it with an
  old number.
- A program that corrects itself finds large errors of the simulator and hides small ones. Its log
  finds the small ones. Some errors are found only by a small test at the right place.

## Exercises

1. The ship is 60 degrees behind the station. How long does it have to wait in the circle at 200
   kilometers? Many pilots do it differently: they climb with one side of the orbit at once, and
   then they wait in the ellipse between 200 and 404 kilometers. How many revolutions do they need?
   What if the ship is 10 degrees behind the station, or 350? *Hint:* the station has to be ahead by
   the right angle when the ship begins the last climb. In the ellipse, the ship gains something
   only once per revolution.
2. The plane costs 95 m/s and the second burn of the climb 56. What would both cost together, with a
   single burn? When is this possible? *Hint:* the velocities before and after the burn are two
   sides of a triangle.
3. Let the first burn aim too low and too high, by 10 to 100 kilometers, and write down the time and
   the fuel of the whole mission. Look at the log of the flight that aims 40 kilometers too low.
   What does the program do that a pilot would never do? Which rule is missing? *Hint:*
   `mission.mistake`, and the sign of `forward`.
4. Set the limit in `same_plane` to 0.02 degrees and fly again, once with the bulge and once
   without. Why does the mission around the real Earth fail? *Hint:* the plane is computed from the
   place and the velocity of a moment, and the bulge pulls harder at some places than at others.
5. Break the simulator yourself. Work in a copy, change one sign or one number in `orbiter-core`,
   and guess first: does the mission dock, and which test fails? The best finds are changes that no
   test notices. *Hint:* begin with `rigid.rs`, `engine.rs` and `docking.rs`, and run the tests of
   `orbiter-core` and the program `ch19_mission`.
6. Fly the mission. Then fly it again and try to need less fuel than the program. *Hint:* Exercise
   2, and look at what the program spends in the last ten minutes.
