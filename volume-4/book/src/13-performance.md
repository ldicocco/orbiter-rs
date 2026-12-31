# Performance

A screen shows 60 pictures in a second, or 120. In between there is time for everything: planets,
forces, ships, instruments, terrain, sound. If it is not enough, the picture stutters, and nobody
cares how exact the orbits are.

Most programmers have an idea of what is slow in their program. Most of these ideas are wrong. So
this chapter begins with a clock, not with an optimization. It found things that we did not look
for. The 14 cores of the computer made a step of the simulation slower and not faster. The most
expensive thing in the sky was Saturn, which nobody was visiting. And twice in a second the program
painted two instruments that nobody could see.

**In this chapter you will learn:**

- how to measure a frame, and why the average is the wrong number
- how to find out which of the two processors is too slow
- how to read a profile, and how a compiler can lie to you
- what the pull of a planet costs, and how much of it you need
- how to find neighbors among a thousand ships without looking at half a million pairs
- when another thread helps, and when it only gets in the way

All times in this chapter come from one computer, a Mac with an Apple M4 Pro. Yours will give other
numbers. The program that measures them is part of the repository, so you can make your own tables.

## A clock first

Think in milliseconds, not in frames per second. Sixty pictures in a second leave 16.7 milliseconds
for each, and 120 leave 8.3. Milliseconds can be added up, and rates cannot: going from 60 to 55
frames per second costs 1.5 milliseconds, and from 200 to 195 only 0.13.

And do not look at the average. A hundred frames of 5 milliseconds and one of 100 have an average of
6, which sounds wonderful, but everybody sees the one. So we keep all durations and ask for three of
them: the typical one, the one that 99 of 100 frames do not exceed, and the worst.

```rust
{{#include ../../../crates/orbiter-core/src/timing.rs:durations}}
```

The original has a plugin for this, `Framerate`, with a curve of the last frames in a window. Our
window is among the functions (`Ctrl`+`F4`) and shows durations:

![The performance meter during a flight. The white curve is the time from one frame to the next, the blue one that of the renderer, and the orange one everything in the main world.](../images/screens/ch13-meter.png)

> [!NOTE]
> **Different from the original.** Its meter draws pictures per second, and each point of the curve
> is the mean of a tenth of a second. A single slow frame disappears in it.

For this chapter we need numbers that can be compared, so there is an option, too. `--times` prints
a table when the flight ends:

```text
{{#include ../../code/measured/ch13_frames.txt}}
```

The first flight is in space, at a docking port of the ISS, and the second one stands on the ground
in Florida. The first 120 frames of a flight do not count, because Bevy compiles its shaders in
them. What do the rows mean?

- **The simulation** is `SimStep`, with everything that this book computes: planets, forces, ships.
- **The main world** is one turn of Bevy's main loop: the simulation, the instruments, the camera,
  the sound, the windows.
- **The renderer** takes what the main world has left and makes a list of orders for the graphics
  processor. It works in a thread of its own.
- **The graphics processor** draws. We do not ask it how long it has worked. With `--times`, the
  renderer waits after each picture until it is done, and this row is the time that it has waited.
  In a normal flight, the renderer waits only if the graphics processor is some pictures behind.
  This is what you see in the meter above: the blue curve is nearly as high as the white one.

The simulation takes 0.2 milliseconds. That is about one percent of the frame. If you only wanted
more pictures per second, you could stop reading the physics now.

## Two processors

The three big rows do not add up in a normal flight. They overlap:

![Four frames in a normal flight. While the graphics processor draws the first picture, the renderer prepares the second one, and the main world computes the third.](../images/ch13-lanes.svg)

Each of the three works on another frame, and the slowest one decides how many pictures there are.
The price for this is time: what you see is the world of two or three frames ago. At 60 pictures per
second this is a twentieth of a second. A pilot can live with that. In a racing game, people would
complain.

The first question is therefore always: *which of them is it?* There is a simple test, which needs
no tools. Make the window small. This does not change the work of the main world and the renderer,
only the number of points. If the program gets faster, it was the graphics processor.

```text
{{#include ../../code/measured/ch13_window.txt}}
```

It was. The numbers lie on a straight line: a part that every picture costs, and a part for each
million pixels. With a slope like this, a display with twice as many points in each direction, such
as that of a Mac, is four times the work.

What are these milliseconds? The simplest way to find out is to leave things out. The Launchpad has
two switches for this now, for people with a slower computer:

```text
{{#include ../../code/measured/ch13_parts.txt}}
```

"Smooth edges" means that the graphics processor computes the edges of all things at four places in
each pixel and takes the mean. "Shadows" means that it draws the scene several times from the
direction of the Sun, to know what the Sun does not see. The renderer has less work without them,
too, because it writes fewer lists. Both together save as much as each of them alone, added up. That
is a good sign for a measurement. But two thirds of the time are left without them. We come back to
it at the end of the chapter.

## Fourteen cores that make it slower

0.2 milliseconds are not much. But somebody who computes a flight to Mars wants the simulation
alone, without pictures, as fast as it can go. `--headless` does that. When we first measured it, a
step at the space station took 172 microseconds.

What does a program do in 172 microseconds? A **profiler** knows. It stops the program a thousand
times in a second and writes down in which function it is. On a Mac the command is `sample`, and on
Linux `perf`. Functions in which it stops often are those in which the program spends its time.

The answer was a surprise. Nearly all threads were waiting. The main thread, too, spent most of the
time in functions that wake up another thread or go to sleep until another one is ready. Nobody was
computing anything.

`SimStep` has more than 50 systems, and most of them are tiny: go through three ships and change a
number. Bevy looks at the parameters of all systems, finds those that do not touch the same data,
and gives them to several threads. This is a wonderful thing for large systems. But to give work to
another thread, one has to wake it up, and that costs one or two microseconds. For a system that
takes half a microsecond it is a bad deal.

One line changes it:

```rust
{{#include ../../../crates/orbiter-sim/src/lib.rs:executor}}
```

All systems of the step now run on the thread that asked for the step, one after the other. This is
what it is worth today:

```text
{{#include ../../code/measured/ch13_step.txt:3:4}}
```

Both flights end at the same places, to the last digit. That is no accident. In
Volume 1, Chapter 17, we asked Bevy to report every pair of systems that touch the same data and
have no order. If there is none, it does not matter who runs where. But that test knew only the
simulation. When we asked the same of the whole program, with scripts, sounds and recordings, Bevy
found 15 pairs:

```text
 -- follow and after
 -- catch and after
 -- collide and after
 -- tell and listen
```

`after` calls the scripts when a step is over. It should see where the ships are at the end, but
nobody had said that it comes after `collide`, which may still push two of them apart. It *did* come
after it, because Bevy sorts systems in the same way as long as the program is the same. One more
plugin, and the order could have been another one. Now there is a name for this place,
`Moment::Watch` (Chapter 10), and a test for the whole program.

## The expensive Saturn

After this change the profile looked different. 69 percent of a step was `move_celestials`, the
system that moves the planets and moons. In Volume 1 we called the theories at every step and were
proud that it takes only a few dozen microseconds. That was half of a percent of a frame. Now it is
two thirds of a step.

Who needs most of it? The theory of Saturn has thousands of waves, and one call costs 11
microseconds. Uranus needs 7, Jupiter 6. We pay this in every step to know how far Saturn moves in a
sixtieth of a second: 160 meters, on a curve as smooth as anything in the universe.

Chapter 12 has shown what to do with smooth curves. JPL stores polynomials instead of asking a
theory. We do the same with our own theories, while we fly:

```rust
{{#include ../../../crates/orbiter-core/src/curves.rs:state}}
```

When a new piece of time begins, the function asks the theory 14 times and makes a Chebyshev series
of the answers. Until the piece ends, it only adds up 14 terms. For the Earth a piece has 8 days,
for the Moon 2, for Io half a day. How does the program know? It tries:

```rust
{{#include ../../../crates/orbiter-core/src/curves.rs:new}}
```

The limit in there looks strange, a distance that depends on a time of one microsecond. It comes
from the date. A date is one `f64` with some 50,000 days in front of the point. Its last digit is
worth 0.6 microseconds. In this time the Earth moves by two centimeters, so the theory itself, asked
at two neighboring dates, jumps by two centimeters. It makes no sense to follow it more closely than
that.

There is a trap here, and we met it before. If a piece began wherever the flight happens to begin,
two flights to the same moment would use different curves, and end with different last digits. So
the pieces lie at fixed dates, counted from the year 2000. `Curve` keeps the last piece, but this is
only a memory. It does not change any answer.

```text
{{#include ../../code/measured/ch13_step.txt:5:6}}
```

> [!NOTE]
> **Different from the original.** It also asks the theories only now and then. It lays a cubic
> curve through samples that are some minutes or hours apart (Volume 1, Chapter 11). Our pieces are
> longer, and they are as exact as the theory.

The curves have found a small mistake in passing. The slope of a curve is a velocity, and the theory
gives a velocity, too. For most bodies both are the same. But for seven moons of Saturn they differ
by 0.1 to 0.3 meters per second. Their theory gives an ellipse for each moment, and the velocity is
the one on this ellipse. The ellipse itself also changes slowly, and nothing in the formulas makes
both fit together. For a moon that flies 12 kilometers in a second this is very little. For two
ships that want to dock it would be a lot. Now the velocity follows from the way.

With both changes a step at the space station takes some 20 microseconds. In a real flight, one
simulated second needs 60 steps. A single thread computes 800 seconds of flight in one second of
your life.

## What a pull costs

A step is short now. But it can become long again: with many ships, with a high time warp, with an
uneven planet. The largest part of the physics is gravity, and one can count how often it is needed.
With $N$ ships, a method that looks $s$ times at the forces, $k$ substeps and $b$ bodies, there are

$$
N \cdot s \cdot k \cdot b
$$

pulls in a step. For a hundred ships, the 13 looks of RK8 and 33 bodies this makes 43,000. Is that
much? We need the time of a single one. This is how one would measure it:

```rust
{{#include ../../code/stopwatch.rs:fastest}}
```

It repeats something many times, and counts the fastest of twenty attempts. Take the fastest, and
not the mean, because all other things in a computer can only disturb. Nothing in it can make a
program faster than it is.

Almost nothing. Here are two ways to measure the same pull:

```rust
{{#include ../../code/examples/ch13_forces.rs:trap}}
```

```text
{{#include ../../code/measured/ch13_forces.txt:3:5}}
```

0.2 nanoseconds cannot be true. In this time light moves by six centimeters, and the processor makes
one step of its clock. A pull has a root and a division, which need several. The compiler has seen
that the place is always the same, so it has computed the pull once, before the loop, and in the
loop there is nothing left. `black_box` is a function that does nothing, but the compiler must not
know that. For all it knows, the place could be another one each time.

When a measurement is too good, do not be happy. Look for what was not measured.

A pull costs one or two nanoseconds, then. All 33 bodies need more than 33 times as long, because
their places move during a step, too. 43,000 pulls are a quarter of a millisecond.

An uneven planet is another matter. Its field is a sum of waves (Volume 1, Chapter 15), and a field
of degree $n$ has about $n^2/2$ of them:

```text
{{#include ../../code/measured/ch13_forces.txt:6:12}}
```

One ship in a field of degree 200 costs as much as 200 ships around a ball. Now comes the most
important question of the whole chapter: *do we need it?* Compare each field with the best one that
we have, which has degree 360:

```text
{{#include ../../code/output/ch13_forces.txt}}
```

At the height of the space station, degree 10 leaves out five millionths of the pull. The files of
the original ask for this degree, and it is a good choice. With degree 100 the ship would be a
little better, and the step thirty times as expensive. At the height of the television satellites,
everything above degree 10 is nothing at all: a wave of degree $n$ falls with $(R/r)^n$, and the
digits of an `f64` end before it begins.

This is the best kind of optimization. The fastest code is the one that nobody calls.

## A thousand ships

`ch13_many_ships` puts gliders on one orbit, a hundred meters apart, as a train around the Earth:

```rust
{{#include ../../code/examples/ch13_many_ships.rs:train}}
```

Ships do not attract each other, so a hundred ships should take a hundred times as long as one. In
the first version of this chapter they did not. This figure shows both versions:

![The time of a step for trains of 1 to 1000 ships. Before, the curve became steeper, and a thousand ships needed 112 milliseconds. Now it is a straight line.](../images/ch13-ships.svg)

Between a hundred ships and a thousand, the time grew by a factor of 80. When a factor of ten
becomes nearly a hundred, somebody looks at pairs. A thousand ships have half a million of them, and
there were two places that looked at each: the collisions, and the docking ports that search for a
partner. Both asked first "are you near?" and nearly always got "no". But half a million times "no"
takes a while.

People have the same problem, and solve it by standing in a line. Sort the ships by one coordinate.
Then each ship has to look only at those that come after it in the line, and can stop at the first
one that is too far away:

![Five boxes, sorted by their left edges. The first one is compared with the second and the third. The fourth begins behind its right edge, so nobody has to look further.](../images/ch13-sweep.svg)

```rust
{{#include ../../../crates/orbiter-core/src/neighbors.rs:neighbors}}
```

Each box holds everything that a ship can touch during a step: its hull at the beginning, at the end
and in between. If two boxes do not meet, the ships cannot meet. If they do, the exact tests of
Volume 3, Chapter 11, decide.

The rule for such a shortcut is that it must not change any answer. The first test compares it with
the slow way, for 300 boxes thrown by dice. The last one is in the program above: it prints whether
the first glider is where it would be if it were alone, to the last bit.

```text
{{#include ../../code/output/ch13_many_ships.txt}}
```

## When another thread helps

Now the step for a thousand ships is a straight list of work: move this ship, then the next. The
profile says that three quarters of the time are in the function that moves one ship. Ships do not
know of each other there. Isn't this the moment for our 14 cores?

Let us try it outside of the program first. Every thread gets a piece of the list:

```rust
{{#include ../../code/examples/ch13_threads.rs:threads}}
```

```text
{{#include ../../code/measured/ch13_threads.txt:3:}}
```

Look at the upper rows. One ship costs a microsecond, and with threads 15, because a thread must be
made first. The threads win only from about 200 ships on. With 4,096 ships, eight of them are four
times as fast as one, and not eight times: they share the memory, and somebody has to put the pieces
together.

There is no scenario with 200 ships that fly. So we leave the step on one thread. If you write a
simulator of satellite fleets, you now know where to begin, and one more thing. Look at this
harmless function:

```rust
{{#include ../../code/examples/ch13_threads.rs:sum}}
```

```text
{{#include ../../code/output/ch13_threads.txt}}
```

The flights are the same with any number of threads, because each ship is computed by itself. The
sums are not. $(a + b) + c$ is not $a + (b + c)$ in a computer, so a sum that is cut into pieces
depends on the number of pieces. On a computer with more cores, the same flight would end at another
place. Work can be divided *between* ships, but never *within* a sum.

## The frame that takes longer

In the first version of the table with the frames, one row did not look good. The main world
typically took 2 milliseconds, but one frame of a hundred took 9. A profiler does not help here. It
says where the program spends its time on the whole, and a few bad frames drown in it.

For this one needs a **trace**: a list of everything that has begun and ended, with the time. Bevy
can write one. `tools/trace.py` reads it, finds the slowest frames, and compares each part with its
usual time. This is what it said:

```text
{{#include ../../code/measured/ch13_trace.txt:3:9}}
```

The slow frames were 18, 48, 78, 108: every thirtieth one. That is twice in a second, and twice in a
second the multifunction displays have a new picture. Painting one takes three milliseconds, because
the processor draws every line of it itself. All of them had their turn in the same frame.

The strange thing is that `displays::paint` should not have had any work at all. It paints the two
displays of the glass cockpit, in the corners of the window. The pilot sat in a virtual cockpit,
which has its own. The other two were hidden, and were painted nevertheless.

The new version paints only what somebody can see, and one display in each frame. The others wait
for the next one. The slow frames have disappeared. The original has the same idea in another place.
A ship there checks every minute which planets are strong enough to matter, and a random number
decides in which second, so that not all ships do it in the same frame.

> [!NOTE]
> **Different from the original.** We do not use its random number. It would make two flights with
> the same beginning a little different. A counter does the same.

## Better and cheaper

One thing is left, the largest one: the graphics processor. When all shaders that compute air took
only one step along their line of sight, half of the time was gone. So the blue sky was the most
expensive thing in the picture.

Remember how it works (Volume 3, Chapter 14). For each pixel, a shader walks along the line of sight
through the air and adds up the light. In our first version it took 20 steps. A step looked at the
air at one place. This place was shifted by a random part of the step, another one for each pixel,
so that nobody would see the borders of the steps.

Can we take fewer? Before one makes something less exact, one should know how exact it is. We
compared the sum with one of 4,000 steps, for many lines and heights of the Sun. The result was not
what we had expected. *Twenty steps were bad.* A line straight up was wrong by up to 20 percent,
more or less, depending on the shift. And a line that comes from space, touches the air and leaves
it again had its short steps, which are meant for the thick air, at its end, where there is no air.

![A line of sight from space that grazes the Earth. Before, the steps became shorter toward its end. Now they are shortest at its lowest place.](../images/ch13-steps.svg)

Both mistakes have the same cure. The steps are shortest around the *lowest* place of the line,
wherever it is. The light is taken from the middle of each step, and the shift moves only the
borders:

```rust
{{#include ../../../crates/orbiter-core/src/skylight/tables.rs:steps}}
```

With this, 8 steps are better than 20 were before. Only a line that grazes the air needs more:

```text
{{#include ../../code/output/ch13_air.txt}}
```

Now the shader takes 8 steps, and up to 16 for lines that graze the air. The graphics processor
needs a quarter less for the whole picture, and the picture is better:

![The sky over Florida, enlarged. On the left with 20 steps and shifted samples, on the right with 8 steps and shifted borders.](../images/screens/ch13-noise.png)

We had thought that this noise was so fine that no eye would find it. A clock would not have found
it either. We found it because we asked how much of the work was needed.

## In Orbiter

The original computes its physics on one thread, too. It has other threads only for dialogs, for the
list of scenarios, for its console and for Lua. These are some of its ways to save time:

- `RigidBody::ScanGFieldSources` makes a list of the bodies that matter for a ship, those with more
  than a millionth of all pulls. Then it computes only these. We always take all 33: a pull is
  cheap, and no list has to be right.
- The multifunction displays are painted at an interval that the pilot can set.
- `Orbiter::Render3DEnvironment` ends with the word `FrameMark`. It tells *Tracy*, a profiler with a
  window of its own, that a frame is over. Its functions are not marked.
- The number of coefficients in `GravCoeffCutoff` and the methods of integration are settings. They
  trade time for exactness, and you can choose.

## At work

```sh
cargo run --release -- -s "Delta-glider/Docked at ISS" -T 20 --times
```

- This flies for 20 seconds and prints the table. Make the window small and try it again.
- `Ctrl`+`F4` opens the list of functions. The performance meter is one of them.
- `python3 tools/measure.py` makes all tables of this chapter for your computer. It takes fifteen
  minutes. Do not touch the computer meanwhile, and see that it does not fall asleep. Ours did, in
  the middle of a table, and for some hours we believed that shadows make a picture faster. On a
  Mac, `caffeinate -is` in front of the command keeps it awake.
- `tools/trace.py` says in its first lines how to make a trace.
- `cargo run --release -p volume-4 --example ch13_many_ships -- data` flies the train.

## How we know

No test in this repository compares times. The computers on which our tests run are shared with
others, and sometimes they need twice as long. A test that fails without a reason is soon ignored.
But one can test what the time depends on:

- A flight with curves asks the theory rarely, and the test counts how often.
- The curves never move away from the theories by more than a meter, in a whole year.
- The search for neighbors finds the same pairs as the slow search.
- The same flight ends in the same state with one thread and with many.
- No two systems of the whole program touch the same data without an order.
- A mean hides a bad frame, and the 99 percent do not:

```rust
{{#include ../../../crates/orbiter-core/src/timing.rs:test_worst}}
```

## What it leaves out

- **A comparison with the original.** Both programs can be measured with the same tools, but the
  original needs Windows and one of its graphics clients, and we have only a Mac. So we do not claim
  to be faster.
- **Fewer pixels for the air.** The light of the sky changes slowly from one pixel to the next. Many
  games compute it for a small picture and enlarge it. This would save most of what is left.
- **Loading.** A thousand gliders need six seconds before the first step, because each reads its
  mesh and wraps its hull again. For one ship these are six milliseconds, and nobody waits for them.
- **The memory.** We have not measured how much the program needs.

## Summary

- Measure first. Milliseconds can be added up, and frames per second cannot.
- Look at the worst frames. An average hides what everybody sees.
- Two processors work at the same time, and the slower one decides. A small window tells which one
  it is.
- Waking up a thread costs microseconds. Small tasks are faster without help.
- A profile says what is slow on the whole, and a trace what was slow in one frame.
- A result that is too good was not measured.
- In this order: do not do it, do it less often, do it at another time, do it better. Only then do
  it faster, or in parallel.
- If the time grows by a hundred when the number grows by ten, somebody looks at pairs.
- A shortcut must not change the answer. Divide the work between ships, never within a sum.

## Exercises

1. **By hand.** A program has 50 frames per second. You make its slowest part twice as fast, and it
   has 60 now. How long did this part take before? How many frames per second are possible at most,
   if you go on with this part alone?
   *Hint:* think in milliseconds.
2. **A second look at the window.** Use the table with the four sizes. What does a picture cost that
   has no pixels at all, and what does each million cost? What would a display with 5120 by 2880
   pixels need?
   *Hint:* two points are enough for a line.
3. **A list of strong bodies.** Write a function that takes only the bodies with more than a
   millionth of all pulls, as the original does. How many are left at 400 kilometers above the
   Earth, and how much faster is it? What is the error in the acceleration?
   *Hint:* the example `ch13_forces` has everything that you need. Do not forget the time for the
   list.
4. **A bad day for the sweep.** `neighbors` sorts by one coordinate. Find a place for 1,000 ships
   without any neighbors for which it still looks at every pair. How would you repair it?
   *Hint:* what if all ships are above each other?
5. **How often is Titan asked?** A piece of Titan's curve is one day long. How many calls of the
   theory does a flight of ten days need, with steps of a sixtieth of a second, before and after?
   And with a time warp of 100,000?
   *Hint:* in the last case, how long is a step?
6. **A sum for many threads.** Write a sum that gives the same bits with 1, 2, 4 and 8 threads, and
   still uses them.
   *Hint:* the pieces must not depend on the number of threads.
