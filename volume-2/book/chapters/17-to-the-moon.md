# Chapter 17 · To the Moon

Nobody flies *to* the Moon. You fly to the place where the Moon will be in three days. When you
start the engine, there is nothing to see at this place. After the burn, which takes three minutes,
the engine is silent, and the ship climbs into the dark for days. If you were one second late, you
will pass the Moon 200 kilometers higher than you wanted.

Until now every flight in this book was around one body, and Kepler's laws had an exact answer for
it. Now there are two bodies, both pull, and there is no formula for the whole way. So we do what
the engineers of Apollo did. We make a plan with simple pieces, and then a computer flies it in
advance, again and again, until it is right.

**In this chapter you will learn:**

- how to plan a flight to the Moon with two orbits, one around each body
- what a day less costs
- how to aim at a place beside the Moon, and why its altitude is a bad measure for this
- how a ship can come home from the Moon without an engine
- how to read the Transfer MFD, and how the simulator computes the future
- how two lines in the wrong order ruin a good method

## Two pieces

Near the Earth, the pull of the Moon is hardly noticeable. Near the Moon it is the other way around.
In Volume 1, Chapter 14 we have drawn a border between them, the sphere of influence, 66,000
kilometers around the Moon. So the plan has two pieces. Outside this border only the Earth counts,
and the way is a part of a long ellipse around the Earth. Inside only the Moon counts, and the way
is a hyperbola around the Moon.

The first piece is a problem from Chapter 12: a burn forward lifts the opposite side of the orbit,
this time by 380,000 kilometers. From a circle at 400 kilometers this costs 3084 meters per second,
and the flight along half an ellipse takes five days. Close to the Moon the ship is faster than the
speed of escape there. If it does nothing, it flies past and is gone. A burn of 823 meters per
second, 100 kilometers above the ground, makes a circle of the hyperbola. Appendix B has these
numbers for more times of flight.

Five days are long if you have to breathe. With a little more speed at the start, the ellipse
reaches far beyond the Moon, and the ship gets to the Moon's distance on its way out:

![The price of a faster flight, compared with half an ellipse, which takes five days. A hurry costs little at the Earth and much at the Moon.](../images/ch17-days.svg)

Three days cost only 23 meters per second more at the Earth, and a hundred more at the Moon, because
the ship arrives faster and has to brake harder. This is a good bargain, and Apollo took it. Two
days cost more than half a kilometer per second in all.

### Where to start

The Moon goes around the Earth by about 13 degrees per day. In three days it is almost 40 degrees
away from the place where you see it now. This is the place to aim at, and the burn has to be on the
other side of the Earth, a bit less than half a revolution before it.

Two things follow. The first is a condition: the orbit of the ship must lie in a plane that contains
the Moon *at the arrival*. If it does not, you have to turn the plane, and in a low orbit this is
terribly expensive (Chapter 12). So the plane is chosen before the launch. The second is a rhythm. A
ship in a low orbit is at the right place once in each revolution. If you miss the moment, the next
one comes in an hour and a half.

When does the burn begin? This depends on where the Moon will be at the arrival, and the arrival
depends on when the burn begins. The way out of the circle is to guess and to repeat. Compute the
place of the Moon for a guessed time, then the burn for this place, then the time of the arrival
again. After a few rounds nothing changes any more.

## Not to the Moon, but beside it

The pieces are a good plan and a bad prediction. Around the border both bodies are important, and
the Sun pulls as well. For a prediction, we take the place and the velocity after the burn, and let
the computer move the ship step by step, with the pull of all bodies. We call this a *forecast*. It
is the same integration that moves the ship in the simulator. But the forecast does not wait for the
clock, so three days take a fraction of a second.

For the plan of this chapter the forecast says: the ship falls onto the Moon. The lowest point of
its orbit is 1037 kilometers below the ground. The plan is not bad at all, because after 380,000
kilometers this is an error of less than two thousand kilometers. But it has to be better.

So change the moment of the burn a little, make a new forecast, and look whether the altitude gets
closer to 100 kilometers. The question is what "closer" means:

![What a forecast finds if the burn comes too early or too late. The lowest altitude goes down, through the Moon, and up again on the other side. The other curve is nearly a straight line, and it is zero only at the goal.](../images/ch17-aim.svg)

The orange curve is the lowest altitude above the ground. It has two problems. It is 100 kilometers
at *two* places, because the ship can pass the Moon on both sides. And at the bottom it is flat. A
program that starts there does not know in which direction it should go.

The blue curve is better. It comes from the angular momentum of the ship around the Moon, $h$. If
the ship flies exactly toward the center of the Moon, $h$ is zero. If it passes on one side, $h$
points up, and on the other side it points down. At the lowest point, with the distance $r$ from
the center and the speed $v$, it has the length $h = r v$. Now turn this around. Take the energy
of the ship, compute the speed $v(r)$ that it would have at the distance $r$ of the goal, and
divide:

$$
m = \pm\frac{h}{v(r)} - r.
$$

The sign is plus if the ship goes around the Moon in the sense that we want. This number is the
*miss*, a distance in meters. It is zero if and only if the lowest point is at the goal, and on the
right side. And it goes through zero almost like a straight line, so the next step is easy: draw a
line through the last two trials, and try next where it crosses zero. This is the *secant method*.
It finds the right second in a few forecasts.

## Home without an engine

On which side do you want to pass?

When the ship arrives, it is nearly at rest up there. Most of its speed is used up, and what is left
goes mainly outward. The Moon comes from the side with a kilometer per second. So the ship crosses
the orbit of the Moon either *ahead* of it or *behind* it, and the difference is large. Behind the
Moon, the ship is pulled forward, in the direction in which the Moon flies. It gains energy from the
Moon and never comes back near the Earth. Ahead of the Moon, it is pulled backward. It goes around
the far side of the Moon, is thrown back, and falls toward the Earth.

With the right speed it falls so well that it hits the atmosphere of the Earth, without a single
burn after the first one:

![A free return, integrated with the pull of the Earth and the Moon. In the frame that turns with the Moon the path is the famous figure eight. In the frame that does not turn, it is a narrow loop, and the Moon has gone on by a good part of its orbit until the ship is back.](../images/ch17-return.svg)

This is a *free return*. If the engine does not start at the Moon, you are home in less than six
days, and the Moon has done the work. The first crews of Apollo flew to the Moon on such a path, and
Apollo 13 began on one. It had already left it, because of its landing site, when a tank of oxygen
exploded. The first maneuver after the accident, 34 seconds with the engine of the lunar module,
brought the ship back to a free return.

The flight of our program passes ahead of the Moon at 100 kilometers. This is what other times of
flight would cost, and where the ship would go without braking:

```text
days  leave, m/s  brake, m/s  above the Earth again, km   days
1.98      3229.6      1293.1                     147493  13.73
2.44      3168.5      1049.4                      10526   6.00
2.89      3140.6       930.1                        -90   5.64
3.31      3127.2       871.2                      51825   6.23
3.70      3121.0       843.6                     118250   6.78
aimed at the Moon and at the Earth:
2.89      3140.5       929.7                         50   5.64
```

For a flight of nearly three days, the table says -90. The ship comes back to the Earth by itself,
but a little too steeply. A tenth of a meter per second less at the start, together with a slightly
different moment, and it comes back at 50 kilometers, in the upper part of the air. A flight that is
half a day faster or slower misses the Earth by thousands of kilometers. So three days are not only
a compromise between hurry and fuel. They are also the safe way.

## What an error costs

The last question of the plan: how exactly do you have to fly it?

```text
what an error of the burn does
   1 s    0 m/s     318.7 ahead    2.891
  -1 s    0 m/s    -112.0 ahead    2.881
   0 s    1 m/s     705.2 ahead    2.876
   0 s   -1 m/s    -464.6 ahead    2.896
```

One second too late, and the ship passes more than 200 kilometers higher. One meter per second too
slow, of more than three thousand, and it hits the Moon. No pilot can do this, and no rocket engine
either. The way out is not a better burn. It is a second one. Some hours after the start, measure
where you are, compute a new forecast, and give the ship a small push. Early on the way a small push
is enough, because its effect has three days to grow. The longer you wait, the stronger it has to
be.

Apollo 11 corrected its path a single time on the way to the Moon, by 6.4 meters per second. You
will see that our flight needs nearly the same.

## In Orbiter

The instrument for all this is the *Transfer MFD*, in `MfdTransfer.cpp`. It shows an orbit that
nobody flies yet:

![The Transfer MFD, drawn by the functions of this chapter, five minutes before the burn. The dashed green curve is the planned orbit, and the yellow one is the forecast.](../images/ch17-transfer.svg)

- On the left is the ship. `TrL` is its *true longitude*, the angle of its place on the map.
- `HTO` stands for *hypothetical transfer orbit*. You choose it with two numbers. `TLe` is the
  longitude of the place where the engine shall burn, and `Dv` is the change of the speed there.
  The instrument answers with the semi-major axis `SMa`, and with the time until the burn, `DTe`.
- `TLi` is the longitude of the *intercept*, the place where the new orbit reaches the distance of
  the target. `DTi` is the time until then.
- On the right is the target, with its longitude `TrL` now, and `TLi` at the time of the intercept.

The first rule is easy: *change the burn until both `TLi` are the same.* Then the ship and the Moon
are at the same place at the same time, in the first piece of the plan. The dashed yellow line and
the white line on the map lie on each other.

For the second step there is the button `NUM`. It starts a forecast and draws it in yellow while it
grows. `Stp` is the number of its steps and `T` the time that it covers. `RInc` at the bottom is
the angle between both planes. It should be small, and it turns red if it is above one degree.

> [!NOTE]
> **Different from the original.** The line `Min` is new. It is the smallest distance between the
> path and the center of the target. The original draws the path and leaves the rest to your eyes,
> and on this map the whole Moon is not larger than a point.
>
> The original has 14 buttons. Here `STP` makes the steps twice as long with every press, and after
> four times it returns to the shortest ones. The original has one button for longer steps and one
> for shorter ones, and it asks for the number of steps. And it keeps an old path on the screen
> until you press `UPD`. Here the path begins again after each change of the plan.

## A line in the wrong place

The forecast of the original has its own integrator, in the function `CalcStep`. Its plan is the
classic method of Runge and Kutta (Volume 1, Chapter 8). In each step this method looks at the
acceleration four times, at the beginning, twice in the middle and at the end, and takes an average.
The four looks need the old position as their base.

But `CalcStep` writes the new position into its variable *before* the fourth look. So the fourth
look does not see the end of the step. It sees a place a whole step further on. The program does not
crash. The curve on the screen is smooth and plausible. And it is wrong:

![The error after one revolution on an ellipse. With ten times more steps the error should be ten thousand times smaller. With the original's order of the lines it is only ten times smaller.](../images/ch17-order.svg)

A method of the fourth order has become one of the first order. For a flight to the Moon, with the
original's steps, the path ends more than 2000 kilometers beside the right place. This is more than
the radius of the Moon. Exercise 4 computes it.

There is a second mistake, and it can be larger. The path of a planned burn begins at the place of
the burn, but at the present time. If you still have to wait 15 minutes for the burn, the forecast
lets the ship start 15 minutes too early, and the Moon is 900 kilometers behind its real place all
the way. Right before the burn the error disappears, and this may be the reason why nobody has
noticed it.

We found both by reading. For the first one, a test against an ellipse would have found it in a
second, and this is the lesson. A picture that looks right proves nothing. An integrator needs a
test with a known answer, and a second one that makes the steps shorter and looks how fast the error
falls.

> [!NOTE]
> **Different from the original.** The port has no second integrator. The forecast moves its ship
> with the same function that moves the ship in the simulator. And the path begins at the time of
> the burn.

## In Rust

The core gets a new module, `forecast`. A `Forecast` is a ship with a field of attraction, and it
reuses the types `Field` and `Flight` from Volume 1, Chapter 17:

```rust
/// A flight that is computed in advance, as fast as the computer can.
#[derive(Clone, Debug)]
pub struct Forecast {
    /// What pulls during the last step.
    field: Field,
    /// The ship at its end.
    flight: Flight,
}

impl Forecast {
    /// Begins with a ship in the global frame, at the end of the step of a field. `None` if
    /// there is no body at all.
    pub fn new(ship: StateVector, mut field: Field) -> Option<Self> {
        field.go_to_end();
        let flight = Flight::new(ship, &field)?;
        Some(Self { field, flight })
    }

    /// The date that the forecast has reached.
    pub fn date(&self) -> f64 {
        self.field.date + self.field.step / DAY
    }

    /// The body to which the flight refers now, as an index into the bodies of the field.
    pub fn center(&self) -> usize {
        self.flight.center
    }

    /// The motion of the ship as seen from a body.
    pub fn seen_from(&self, body: usize) -> StateVector {
        let center = self.field.seen(body, self.flight.center, self.field.step);
        self.flight.state + center
    }

    /// Goes on for so long that the velocity changes by about `change` m/s. The
    /// function says where all bodies are at a date.
    /// C++: `Instrument_Transfer::CalcStep`.
    pub fn go_on(&mut self, change: f64, sky: impl FnOnce(f64) -> Vec<StateVector>) {
        self.fly(self.time_for(change), sky);
    }

    /// Goes on until a date, in steps that change the velocity by `change` m/s or less.
    pub fn go_to(
        &mut self,
        end: f64,
        change: f64,
        mut sky: impl FnMut(f64) -> Vec<StateVector>,
    ) {
        while self.date() < end {
            let rest = (end - self.date()) * DAY;
            self.fly(self.time_for(change).min(rest), &mut sky);
        }
    }

    /// The seconds in which the pull changes the velocity by this many m/s.
    fn time_for(&self, change: f64) -> f64 {
        let Flight { center, state } = self.flight;
        let time = self.field.step;
        let pull = self.field.acceleration(center, time, state.position);
        change / pull.length()
    }

    /// One step.
    fn fly(&mut self, seconds: f64, sky: impl FnOnce(f64) -> Vec<StateVector>) {
        self.field.go_to_end();
        self.field.step = seconds;
        let states = sky(self.date());
        for (body, state) in self.field.bodies.iter_mut().zip(states) {
            body.ends[1] = state;
        }
        let flight = self.flight.after(&self.field);
        self.flight = flight.from_strongest(&self.field);
    }
}

impl Field {
    /// The same bodies at the end of the step, as the beginning of the next one.
    fn go_to_end(&mut self) {
        self.date += self.step / DAY;
        self.step = 0.0;
        for body in &mut self.bodies {
            body.ends = [body.ends[1]; 2];
        }
    }
}
```

Look at `go_on`. A step of a fixed length would be a waste. Near the Earth the acceleration is 9
m/s² and turns quickly, and halfway to the Moon it is nearly a thousand times weaker. So the step is
chosen as in the original, such that the velocity changes by about the same amount in each step.
With 40 meters per second in each step, the whole way to the Moon takes some 500 steps. The first
one lasts four seconds, and far from everything a step takes hours.

The forecast does not know where the bodies are. Whoever calls it passes a function `sky`, which
says this for any date. In the simulator the theories of Volume 1 give the answer. In a test it is a
Moon on a circle.

A forecast that shall find the Moon has to know when to stop:

```rust
/// The moment in which a ship is nearest to a body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visit {
    /// The date of this moment.
    pub date: f64,
    /// The orbit around the body then. Far away from the body it says nothing.
    pub orbit: Orbit,
    /// The angular momentum around the body, for each kilogram of the ship.
    pub momentum: DVec3,
}

impl Forecast {
    /// Goes on until the ship has passed a body with this radius, or until it is in it. If
    /// it does not come near before the date `end`, the nearest place until then counts.
    pub fn visit(
        &mut self,
        (body, radius): (usize, f64),
        end: f64,
        mut sky: impl FnMut(f64) -> Vec<StateVector>,
    ) -> Visit {
        /// Shorter steps move the lowest point above the Moon by less than 20 meters.
        const CHANGE: f64 = 40.0;
        let mut nearest = (self.date(), self.seen_from(body));
        while self.date() < end {
            self.go_on(CHANGE, &mut sky);
            let state = self.seen_from(body);
            let [now, least] = [state, nearest.1].map(|seen| seen.position.length());
            if now < least {
                nearest = (self.date(), state);
            }
            if now > 2.0 * least || now < radius {
                break;
            }
        }
        let (date, state) = nearest;
        let orbit = Orbit::from_state(state, self.field.bodies[body].mu);
        let mut rest = orbit.time_to_periapsis(0.0);
        // On a closed orbit this is the next passage. The nearest one can be over already.
        if let Some(period) = orbit.period().filter(|period| rest > period / 2.0) {
            rest -= period;
        }
        Visit {
            date: date + rest / DAY,
            orbit,
            momentum: state.angular_momentum(),
        }
    }
}
```

It does not need a step that ends exactly at the lowest point. Close to the Moon the path is nearly
a hyperbola, and from a place and a velocity the orbit follows, with its lowest point and its time.

The next part is the miss and the secant method. Compare the first function with the formula above:

```rust
impl Visit {
    /// By how many meters the ship misses a goal: to pass the body at the distance `radius`
    /// from its center, and to go around it in the sense of a normal.
    ///
    /// The number changes its sign when the path goes over from one side of the body to the
    /// other, and it is small only at the goal.
    pub fn miss(&self, radius: f64, normal: DVec3) -> f64 {
        // At the lowest point the angular momentum is the distance times the speed. For the
        // speed it is enough to know the energy.
        let distance = self.momentum.length() / self.orbit.speed(radius);
        distance.copysign(self.momentum.dot(normal)) - radius
    }
}

/// Changes a number until a function of it is almost zero, beginning with two trials at a
/// distance of `nudge`. The line through the last two results leads to the next trial.
pub fn aim(
    first: f64,
    nudge: f64,
    tolerance: f64,
    miss: impl Fn(f64) -> f64,
) -> Option<f64> {
    const TRIALS: u32 = 20;
    let mut old = miss(first);
    if old.abs() < tolerance {
        return Some(first);
    }
    let (mut number, mut change) = (first + nudge, nudge);
    for _ in 0..TRIALS {
        let new = miss(number);
        if new.abs() < tolerance {
            return Some(number);
        }
        let slope = (new - old) / change;
        change = -new / slope;
        number += change;
        old = new;
    }
    None
}
```

The function `aim` knows nothing about ships. It changes a number until another number is zero, and
it gives up after 20 trials. We will use it for three different questions: when to burn, how
strongly to burn, and how to correct.

In `orbiter-sim` a `Prediction` puts the real world around the forecast. It collects all bodies that
pull, and `Sky` tells where they will be:

```rust
/// A ship that nobody flies: where it will be, among the real bodies.
#[derive(Clone, Debug)]
pub struct Prediction {
    /// Everything that pulls, in the order in which the forecast has it.
    bodies: Vec<Entity>,
    /// The curves on which they move. The flight has others, for another time.
    curves: Curves,
    forecast: Forecast,
}

impl Prediction {
    /// Begins at a date with a motion as seen from a body. A body `without` which the world
    /// is to be computed does not pull: a flight that begins in the middle of the Earth
    /// would not get far.
    pub fn new(
        world: &World,
        (center, motion): (Entity, StateVector),
        date: f64,
        without: Option<Entity>,
    ) -> Option<Self> {
        let sky = world.get_resource::<Sky>()?;
        let mut curves = sky.curves();
        let states: Vec<_> = sky.on(&mut curves, date).collect();
        let (_, origin) = states.iter().find(|(body, _)| *body == center)?;
        let ship = StateVector::from(*origin) + motion;
        let pulling = states.iter().filter(|(body, _)| Some(*body) != without);
        let (bodies, attractors) = pulling
            .filter_map(|&(body, state)| {
                Some((body, attractor(world, body, state.into())?))
            })
            .unzip();
        let field = Field {
            date,
            step: 0.0,
            bodies: attractors,
        };
        let forecast = Forecast::new(ship, field)?;
        Some(Self {
            bodies,
            curves,
            forecast,
        })
    }

    /// The date that the prediction has reached.
    pub fn date(&self) -> f64 {
        self.forecast.date()
    }

    /// The motion of the ship then, as seen from a body.
    pub fn seen_from(&self, body: Entity) -> Option<StateVector> {
        Some(self.forecast.seen_from(self.index(body)?))
    }

    /// Goes on for so long that the velocity changes by about `change` m/s.
    pub fn go_on(&mut self, world: &World, change: f64) {
        let sky = states(world, &mut self.curves, &self.bodies);
        self.forecast.go_on(change, sky);
    }

    /// Goes on until a date, in steps that change the velocity by `change` m/s or less.
    pub fn go_to(&mut self, world: &World, end: f64, change: f64) {
        let sky = states(world, &mut self.curves, &self.bodies);
        self.forecast.go_to(end, change, sky);
    }

    /// Goes on until the ship has passed a body, or until the date `end`.
    pub fn visit(&mut self, world: &World, body: Entity, end: f64) -> Option<Visit> {
        let index = self.index(body)?;
        let Radius(radius) = world.get(body)?;
        let sky = states(world, &mut self.curves, &self.bodies);
        Some(self.forecast.visit((index, *radius), end, sky))
    }

    fn index(&self, body: Entity) -> Option<usize> {
        self.bodies.iter().position(|other| *other == body)
    }
}

/// Where these bodies are at a date.
fn states(
    world: &World,
    curves: &mut Curves,
    bodies: &[Entity],
) -> impl FnMut(f64) -> Vec<StateVector> {
    let sky = world.resource::<Sky>();
    |date| {
        let states = sky.on(curves, date);
        let states = states.filter(|(body, _)| bodies.contains(body));
        states.map(|(_, state)| state.into()).collect()
    }
}
```

The `curves` are there only to save time: with them, the long theories are asked now and then, and not
for each of 500 steps (Volume 4, Chapter 13).

What is the parameter `without` for? The instrument can also plan a flight that starts at a planet,
with the planet as the *source*. Then the path begins in the middle of the Earth, and the Earth must
not pull. The next chapter uses this for the way to Mars.

**The instrument** has the same two parts as the others. The core draws the facts, and the mode in
`orbiter-sim` looks them up. The plan itself is a small type:

```rust
/// A burn at some place of the orbit, forward or backward.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Burn {
    /// The longitude of the place, counted as in the elements: Ω + ω + ν. C++: `l_eject`.
    pub longitude: f64,
    /// The change of speed, in m/s. C++: `deltav`.
    pub change: f64,
}

/// What follows from a burn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ejection {
    /// The seconds until the ship is at the place, if it ever gets there.
    pub wait: Option<f64>,
    /// The orbit afterwards. Its epoch is the moment of the burn.
    pub orbit: Orbit,
}

impl Burn {
    /// The orbit after the burn, for a ship on the orbit `own`.
    /// C++: `Instrument_Transfer::CalcElements`.
    pub fn on(self, own: &Orbit) -> Ejection {
        let anomaly = self.longitude - own.elements.periapsis;
        let mut state = own.state_at_true_anomaly(anomaly);
        state.velocity += self.change * state.velocity.normalize();
        Ejection {
            wait: own.time_to(anomaly, 0.0).filter(|wait| *wait >= 0.0),
            orbit: Orbit::from_state(state, own.mu),
        }
    }

    /// The burn at the same place that leads to an orbit with this semi-major axis.
    pub fn toward(self, axis: f64, own: &Orbit) -> Self {
        let distance = own.radius(self.longitude - own.elements.periapsis);
        let speed = own.mu * (2.0 / distance - 1.0 / axis);
        Self {
            change: speed.max(0.0).sqrt() - own.speed(distance),
            ..self
        }
    }
}
```

The method `toward` has a special task. During the burn the orbit of the ship changes all the time,
so what is the rest of the plan? The mode remembers the semi-major axis that the ship shall have in
the end. Before each picture it asks how much speed is still missing. So `Dv` counts down to zero
while the engine burns, and you see when to stop:

```rust
fn observe(&mut self, cockpit: Cockpit) {
    if let Some(own) = self.orbit(cockpit, self.source(cockpit)) {
        match self.axis {
            Some(axis) => self.burn = self.burn.toward(axis, &own),
            // The pilot has just changed the burn, and this is the new goal.
            None => {
                let orbit = self.burn.on(&own).orbit;
                self.axis = Some(orbit.elements.semi_major_axis);
            }
        }
    }
    self.compute(cockpit);
}
```

And here is where a path begins:

```rust
/// Where the computed path begins: at the burn if there is one, and here and now
/// otherwise.
// DIVERGES: the original lets the ship start at the place of the burn, but at the
// present date. The Moon is then too far back by the time that the ship has to
// wait.
fn start(&self, cockpit: Cockpit) -> Option<(Prediction, f64)> {
    let source = self.source(cockpit);
    let own = self.orbit(cockpit, source)?;
    let now = cockpit.clock().date();
    let (motion, date) = if self.is_planned {
        let ejection = self.burn.on(&own);
        (ejection.orbit.state_at(0.0), now + ejection.wait? / DAY)
    } else {
        (own.state_at(0.0), now)
    };
    let start = (self.reference(cockpit)?, motion);
    let prediction = Prediction::new(cockpit.world, start, date, self.source)?;
    Some((prediction, date))
}
```

With `wait?` this function returns `None` if the ship never gets to the place of the burn. Then
there is no path, and no error message is needed.

**An old file.** The scenarios of the original contain two flights to the Moon, and in one of them
is this line:

```text
  SIMORBIT 2.01 207329976.72 SHOW
```

The first number is the longitude of the burn, in radians, and `SHOW` means that the plan is on the
screen. What is the second number? The program reads it as the change of speed in meters per second.
But 207 million meters per second are two thirds of the speed of light. The number is older than the
program. It is the semi-major axis, from a time when the instrument was still controlled by it. If
you open these scenarios in the original, the plan of the pilot is lost. The port looks at the size
of the number. No ship can change its speed by a thousand kilometers per second, and no orbit around
a planet has a semi-major axis of less than a thousand kilometers, so there is no doubt.

## At work

The program `ch17_moon` begins with the scenario `to-the-moon.scn`. A Delta-glider flies around the
Earth at 265 kilometers, on the morning of April 5, 2027, in a plane that contains the place of the
Moon three days later. The plan with two pieces looks like this:

```rust
/// The motion of the goal at a date, as seen from home.
pub fn goal_at(&self, date: f64) -> StateVector {
    let sky = self.flight.app.world().resource::<Sky>();
    let state = |body| sky.at(date).find(|(other, _)| *other == body);
    let [goal, home] =
        [self.goal, self.home].map(|body| state(body).expect("it").1);
    StateVector::from(goal) - StateVector::from(home)
}

/// The first guess: until the arrival only the Earth pulls.
pub fn two_pieces(&self, days: f64) -> Plan {
    let (_, orbit) = self.around(self.home);
    let mut plan = Plan {
        wait: 0.0,
        change: 0.0,
    };
    let mut time = days * DAY;
    // When the burn takes place depends on where the Moon will be, and the other way
    // around. A few rounds settle it.
    for _ in 0..10 {
        let arrival = self.date() + (plan.wait + time) / DAY;
        let goal = self.goal_at(arrival).position;
        let radius = orbit.elements.semi_major_axis;
        let leap = Leap::new(orbit.mu, radius, goal.length(), days * DAY);
        // The ship burns so much before the direction of the goal.
        let place = orbit.anomaly_toward(goal) - leap.angle;
        time = leap.time;
        plan = Plan {
            wait: orbit.time_to(place, 0.0).expect("a closed orbit"),
            change: leap.speed - orbit.speed(orbit.radius(place)),
        };
    }
    plan
}
```

`Leap` is a new type in `maneuvers.rs`: a part of an ellipse between two distances in a given time.
The search follows:

```rust
/// Where the ship passes the Moon after a sudden burn, with the pull of all bodies, and
/// where it comes back to the Earth.
pub fn fly(&self, plan: Plan) -> [Visit; 2] {
    let (_, orbit) = self.around(self.home);
    let mut motion = orbit.state_at(plan.wait);
    motion.velocity += plan.change * motion.velocity.normalize();
    self.predict(motion, self.date() + plan.wait / DAY)
}

/// The same for a ship that is on its way already.
pub fn predict(&self, motion: StateVector, date: f64) -> [Visit; 2] {
    let world = self.flight.app.world();
    let ship = Prediction::new(world, (self.home, motion), date, None);
    let mut ship = ship.expect("a sky");
    [self.goal, self.home].map(|body| {
        let end = ship.date() + 8.0;
        ship.visit(world, body, end).expect("a body")
    })
}

/// How far a visit is from the goal. A ship that passes ahead of the Moon goes
/// around it against the Moon's own sense of motion.
pub fn miss(&self, visit: &Visit) -> f64 {
    let normal = self.goal_at(self.date()).angular_momentum();
    let normal = if self.is_ahead { -normal } else { normal };
    visit.miss(self.radius(self.goal) + self.altitude, normal)
}

/// Changes the moment of the burn until the ship passes the Moon as it should.
pub fn search(&self, first: Plan) -> Option<Plan> {
    let plan = |wait| Plan { wait, ..first };
    let wait = aim(first.wait, 1.0, 10.0, |wait| {
        self.miss(&self.fly(plan(wait))[0])
    })?;
    Some(plan(wait))
}
```

```text
              wait, s  place, °     m/s  altitude, km       days
two pieces    912.608    220.98  3140.6   -1037.2 ahead    2.858
search        918.604    221.38  3140.6     100.0 ahead    2.886
```

The search has moved the burn by six seconds, and the lowest point from 1037 kilometers below the
ground to 100 kilometers above it.

Now the flight. The pilot points the nose forward, waits until half of the burn lies before the
right moment, and burns. After two hours, 41,000 kilometers from the center of the Earth, comes the
correction:

```rust
println!(
    "\nwhat                  days  Earth km  Moon km      kg  altitude, km       days"
);
let (_, orbit) = voyage.around(voyage.home);
let mut after = orbit.state_at(plan.wait);
after.velocity += plan.change * after.velocity.normalize();
let axis = Orbit::from_state(after, orbit.mu).elements.semi_major_axis;
let time = voyage.duration(plan.change);
voyage.flight.point(Direction::Prograde);
voyage.coast(start + (plan.wait - time / 2.0) / DAY);
let begin = voyage.date();
voyage.burn_to(voyage.home, axis);
let burned = (voyage.date() - begin) * DAY;
report(&voyage, start, "after the burn");
voyage.coast(start + 0.1);
let push = voyage.correct().ok_or("no correction")?;
report(&voyage, start, &format!("pushed {push:.2} m/s"));
for days in [1.0, 2.0, 2.8] {
    voyage.coast(start + days);
    report(&voyage, start, "on the way");
}
```

```text
what                  days  Earth km  Moon km      kg  altitude, km       days
after the burn       0.012     6689   394531   17747   -1467.2 ahead    2.832
pushed 7.36 m/s      0.100    41022   349336   17743     100.3 ahead    2.723
on the way           1.000   207816   199238   17743     100.3 ahead    1.823
on the way           2.000   313878    91026   17743     100.3 ahead    0.823
on the way           2.800   379845     4197   17743     100.4 ahead    0.023
```

The columns on the right are the forecast at each moment: the lowest altitude, the side, and the
days until then. After the burn it says that the ship will hit the Moon. The burn has taken three
minutes, and in this time the ship has flown through 14 degrees of its orbit. The plan was for a
push without any length. For the correction the program asks how much a push forward or backward
would change the visit, with the same function `aim`:

```rust
/// Finds out how much a push forward or backward changes the visit, and pushes.
pub fn correct(&mut self) -> Option<f64> {
    let (motion, _) = self.around(self.home);
    let forward = motion.velocity.normalize();
    let push = aim(0.0, 0.1, 10.0, |push| {
        let velocity = motion.velocity + push * forward;
        let start = StateVector { velocity, ..motion };
        self.miss(&self.predict(start, self.date())[0])
    })?;
    self.flight.push(push * forward);
    Some(push)
}
```

The answer is 7.36 meters per second. And then look at the last three lines. In nearly three days,
and 340,000 kilometers further on, the forecast changes by a hundred meters.

At the Moon the ship turns around and brakes, again with half of the burn before the lowest point:

```rust
let circle = voyage.radius(voyage.goal) + voyage.altitude;
let (_, orbit) = voyage.around(voyage.goal);
let change = voyage.capture(&orbit);

let lowest = voyage.date() + orbit.time_to_periapsis(0.0) / DAY;
voyage.flight.point(Direction::Retrograde);
voyage.coast(lowest - voyage.duration(change) / 2.0 / DAY);
let before = voyage.date();
voyage.burn_to(voyage.goal, circle);
```

```text
leaving: 3140.6 m/s in 181 s
braking: 942.3 m/s in 52 s
around the Moon: 96.9 to 103.1 km high, 1633 m/s, 117.8 minutes, 17330 kg left
```

This is an orbit around the Moon. Apollo 11 needed 889 meters per second for the first burn there,
and nearly six minutes, because its engine was weaker. Our ship has used less than two tons of fuel
for the whole way, thanks to an engine from the future.

### With your own hands

Start the scenario, and fly it yourself:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/to-the-moon.scn
```

![The plan in the cockpit, a quarter of an hour before the burn. The right display shows the present orbit and that of the Moon.](../images/screens/ch17-plan.png)

The left display is the Transfer MFD, with the Moon as its target. Press `HTO` to see the planned
orbit. Now hold `DV+`, which gets faster after a moment, up to about 3140 meters per second. Then
turn the place of the burn with `EJ+` until both `TLi` are nearly the same. In the picture, the one
of the ship is a degree larger, because the ship shall pass ahead of the Moon. Press `NUM` and watch
`Min`. The Moon has a radius of 1738 kilometers, so a good value is a bit more than `1.8M`. If the
yellow path ends before it gets to the Moon, press `STP` for longer steps.

The buttons know only whole degrees and whole meters per second. How good can a plan be with them?
The program has tried it:

```text
with whole degrees and whole meters per second
219°  3160 m/s      20.5 ahead    2.545
220°  3150 m/s     119.8 ahead    2.698
221°  3143 m/s     221.2 ahead    2.834
222°  3137 m/s    -187.2 ahead    2.967
223°  3133 m/s    -148.5 ahead    3.084
```

With 220 degrees and 3150 meters per second, you pass the Moon 120 kilometers above the ground.

Turn the nose forward with `[`. The burn takes three minutes, so begin when `DTe` shows 90
seconds, and hold the main engine until `Dv` is zero. Press `HTO` again to hide the plan. From now
on `NUM` shows where you will really go. Correct the path with small pushes after an hour or two,
and use the time warp for the rest of the way.

Do not forget to look out of the window. The scenario `around-the-moon.scn` begins where the flight
of the program ends:

![The Earth rises above the edge of the Moon, seen from a Delta-glider in its orbit.](../images/screens/ch17-earthrise.png)

## How we know

**Against Kepler.** Without the Moon, the forecast must stay on an ellipse. The test lets it be five
meters away after three days, and it is a millimeter.

**Against itself.** The same flight past the Moon, with steps that are eight times shorter, must
have the same lowest point. The difference is five centimeters. A method with a mistake in its order
would fail here at once:

```rust
#[test]
fn longer_steps_lead_to_the_same_place() {
    // This ship passes the Moon at a height of about 250 kilometers.
    let [long, short] = [40.0, 5.0].map(|change| {
        let mut flight = moonward(-2.187_93);
        let mut nearest = flight.seen_from(1);
        while flight.date() < 5.0 {
            flight.go_on(change, sky(MOON));
            let seen = flight.seen_from(1);
            if seen.position.length() < nearest.position.length() {
                nearest = seen;
            }
        }
        Orbit::from_state(nearest, MOON).periapsis_distance()
    });
    assert!((long - short).abs() < 1.0, "{long} {short}");
}
```

The first version of this test failed, by four kilometers. The mistake was not in the forecast but
in the world of the test. Its Earth stood still, although a Moon pulled it. No integrator can give a
clear answer for a world that contradicts itself. Now both circle around their common center of
mass, as they do in reality.

**Both sides.** Another test searches the place of the burn for a pass at 250 kilometers, once on
each side. It finds two different angles, and in both cases the altitude is right to a meter.

**Against the simulator.** A ship flies for two days in the headless simulation, in steps of ten
seconds. The forecast for the same ship used other steps. At the end they are nine meters apart.

**A flight by someone else.** The original comes with a scenario of a ship on its way to the Moon,
`Lunar transfer 2`. We do not know who flew it. Our forecast says that it arrives after five days,
almost exactly at the center of the Moon. Somebody has aimed well there, and forgotten that it is
better to miss.

## What it leaves out

- **The turn of the plane.** The scenario begins in the right plane. A launch into this plane is a
  topic for Volume 3, together with the landing on the Moon.
- **The best plan.** We search for a flight that arrives, with a given number of days. A search for
  the cheapest one, with the date and the plane as free numbers, is a field of its own.
- **The lumps of the Moon.** A low orbit around the Moon does not stay as it is. Heavy regions below
  the seas pull it out of shape. The library can compute with them (Volume 1, Chapter 15), and the
  forecast, too, but the program does not use them yet.
- **The errors of measurement.** Our pilot knows the place and the velocity of the ship exactly.
  Real crews had to measure them, with radio signals from the ground and with a sextant. This is why
  they waited many hours before a correction.

## Summary

- Plan with two pieces: an ellipse to the place where the Moon will be, and a hyperbola around the
  Moon. The orbit has to lie in a plane that contains this place.
- A flight of three days costs little more than one of five, and it can bring you home without an
  engine if you pass ahead of the Moon.
- A plan needs a forecast with all bodies, step by step. Take a measure that goes through zero at
  the goal, not the altitude, and the secant method finds the goal quickly.
- One second or one meter per second at the start moves the lowest point by hundreds of kilometers.
  A small push after some hours repairs it.
- In the Transfer MFD, change `TLe` and `Dv` until both `TLi` agree, then watch `Min`. During the
  burn, `Dv` counts down.
- An integrator with one line in the wrong place still draws a beautiful curve. Test it against a
  known orbit, and with shorter steps.

## Exercises

1. In the picture of the cockpit, the Moon is at `TrL` 353.94° now, and at `TLi` 32.56° at the
   intercept. Check this with the time of the flight and the wait. Does the Moon move with the same
   speed all the time? *Hint: the sidereal month has 27.32 days.*
2. One second changes the lowest point by 219 kilometers. Without the pull of the Moon, would the
   ship pass 219 kilometers farther away, or more, or less? *Hint: far away from the Moon, $h$ is
   the distance at which the ship would pass, times its speed there.*
3. Set `is_ahead` to `false` in the program. What changes in the plan, and what happens to a ship
   that does not brake?
4. Write the step of Runge and Kutta with the right order of the lines and with the order of the
   original. Fly 2.8 days along the ellipse of this chapter with both, with steps of 10, 5 and 2.5
   meters per second. How large are the errors, and how do they get smaller?
5. The ship comes to the Moon with 1112 meters per second. At which altitude is the burn into a
   circle the cheapest? *Hint: the burn is $\sqrt{v^2 + 2\mu/r} - \sqrt{\mu/r}$. Try some altitudes,
   or set the derivative to zero.*
6. With pencil and paper: by how many kilometers is the Moon at the wrong place if the forecast
   begins 15 minutes too early? And at the beginning of the last revolution before the burn?
