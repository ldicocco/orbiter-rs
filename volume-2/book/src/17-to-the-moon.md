# To the Moon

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
{{#include ../../code/output/ch17_moon.txt:5:12}}
```

For a flight of nearly three days, the table says -90. The ship comes back to the Earth by itself,
but a little too steeply. A tenth of a meter per second less at the start, together with a slightly
different moment, and it comes back at 50 kilometers, in the upper part of the air. A flight that is
half a day faster or slower misses the Earth by thousands of kilometers. So three days are not only
a compromise between hurry and fuel. They are also the safe way.

## What an error costs

The last question of the plan: how exactly do you have to fly it?

```text
{{#include ../../code/output/ch17_moon.txt:14:18}}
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
{{#include ../../../crates/orbiter-core/src/forecast.rs:forecast}}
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
{{#include ../../../crates/orbiter-core/src/forecast.rs:visit}}
```

It does not need a step that ends exactly at the lowest point. Close to the Moon the path is nearly
a hyperbola, and from a place and a velocity the orbit follows, with its lowest point and its time.

The next part is the miss and the secant method. Compare the first function with the formula above:

```rust
{{#include ../../../crates/orbiter-core/src/forecast.rs:miss}}
```

The function `aim` knows nothing about ships. It changes a number until another number is zero, and
it gives up after 20 trials. We will use it for three different questions: when to burn, how
strongly to burn, and how to correct.

In `orbiter-sim` a `Prediction` puts the real world around the forecast. It collects all bodies that
pull, and `Sky` tells where they will be:

```rust
{{#include ../../../crates/orbiter-sim/src/predictions.rs:prediction}}
```

The `curves` are there only to save time: with them, the long theories are asked now and then, and not
for each of 500 steps (Volume 4, Chapter 13).

What is the parameter `without` for? The instrument can also plan a flight that starts at a planet,
with the planet as the *source*. Then the path begins in the middle of the Earth, and the Earth must
not pull. The next chapter uses this for the way to Mars.

**The instrument** has the same two parts as the others. The core draws the facts, and the mode in
`orbiter-sim` looks them up. The plan itself is a small type:

```rust
{{#include ../../../crates/orbiter-core/src/mfd/transfer.rs:burn}}
```

The method `toward` has a special task. During the burn the orbit of the ship changes all the time,
so what is the rest of the plan? The mode remembers the semi-major axis that the ship shall have in
the end. Before each picture it asks how much speed is still missing. So `Dv` counts down to zero
while the engine burns, and you see when to stop:

```rust
{{#include ../../../crates/orbiter-sim/src/displays/transfer.rs:observe}}
```

And here is where a path begins:

```rust
{{#include ../../../crates/orbiter-sim/src/displays/transfer.rs:start}}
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
{{#include ../../code/voyage.rs:pieces}}
```

`Leap` is a new type in `maneuvers.rs`: a part of an ellipse between two distances in a given time.
The search follows:

```rust
{{#include ../../code/voyage.rs:search}}
```

```text
{{#include ../../code/output/ch17_moon.txt:1:3}}
```

The search has moved the burn by six seconds, and the lowest point from 1037 kilometers below the
ground to 100 kilometers above it.

Now the flight. The pilot points the nose forward, waits until half of the burn lies before the
right moment, and burns. After two hours, 41,000 kilometers from the center of the Earth, comes the
correction:

```rust
{{#include ../../code/examples/ch17_moon.rs:flight}}
```

```text
{{#include ../../code/output/ch17_moon.txt:27:32}}
```

The columns on the right are the forecast at each moment: the lowest altitude, the side, and the
days until then. After the burn it says that the ship will hit the Moon. The burn has taken three
minutes, and in this time the ship has flown through 14 degrees of its orbit. The plan was for a
push without any length. For the correction the program asks how much a push forward or backward
would change the visit, with the same function `aim`:

```rust
{{#include ../../code/voyage.rs:correct}}
```

The answer is 7.36 meters per second. And then look at the last three lines. In nearly three days,
and 340,000 kilometers further on, the forecast changes by a hundred meters.

At the Moon the ship turns around and brakes, again with half of the burn before the lowest point:

```rust
{{#include ../../code/examples/ch17_moon.rs:capture}}
```

```text
{{#include ../../code/output/ch17_moon.txt:34:36}}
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
{{#include ../../code/output/ch17_moon.txt:20:25}}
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
{{#include ../../../crates/orbiter-core/src/forecast.rs:test_steps}}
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
