# Recording a Flight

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
{{#include ../../code/output/ch08_again.txt:40:43}}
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
{{#include ../../../crates/orbiter-core/src/recording.rs:track}}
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
{{#include ../../../crates/orbiter-core/src/recording.rs:places}}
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
\mathbf{r}(s) = (1+2s)(1-s)^2\,\mathbf{r}_0 + s(1-s)^2 h\,\mathbf{v}_0 +
s^2(3-2s)\,\mathbf{r}_1 - s^2(1-s) h\,\mathbf{v}_1 .
$$

You can check it in your head. At $s=0$ only the first term is left, and at $s=1$ only the third
one. The second and the fourth are zero at both ends, and they make the slopes right. In the code
the same polynomial is sorted by the powers of $s$:

```rust
{{#include ../../../crates/orbiter-core/src/recording.rs:between}}
```

The function returns the velocity, too, as the derivative of the curve. So the instruments of a ship
in a film show the right numbers.

How good is it? For every such curve there is a rule about the *remainder*. If the fourth derivative
of the true motion is never larger than $M$, the curve is nowhere farther away than

$$
\frac{M}{4!}\left(\frac{h}{2}\right)^4 = \frac{M\,h^4}{384} .
$$

On a circle with the radius $r$ and the angular speed $n$, each derivative brings another factor
$n$, so $M = r\,n^4$. `ch08_recorder` compares this with a real circle 400 kilometers above the
Earth:

```text
{{#include ../../code/output/ch08_recorder.txt:1:6}}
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
{{#include ../../code/output/ch08_recorder.txt:8:13}}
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
{{#include ../../code/output/ch08_again.txt:35:38}}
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
{{#include ../../../crates/orbiter-core/src/recording.rs:ground}}
```

There is a trap. The curve of the last section is good for motions among the stars, where a ship in
free fall has a small and smooth acceleration. In the axes of the Earth the same motion is more
complicated. So the player turns both samples back to the stars first, and computes the curve there:

```rust
{{#include ../../../crates/orbiter-core/src/recording.rs:state_at}}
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
{{#include ../../../crates/orbiter-core/src/recording.rs:turns}}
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
{{#include ../../../crates/orbiter-sim/src/playback.rs:motion}}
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
{{#include ../../../crates/orbiter-sim/src/cues.rs:look}}
```

What has changed becomes events:

```rust
{{#include ../../../crates/orbiter-sim/src/cues.rs:changes}}
```

In this port all doors of all ships are the same kind of thing: a switch with an animation. That
pays now. No ship knows that there is a recorder, and a new ship is recorded without a line of code.
And there is a new word: `STOP`, for a door that somebody has stopped halfway.

This costs a comparison in every step, and only while somebody records. Then the recorder writes:

```rust
{{#include ../../../crates/orbiter-sim/src/recorder.rs:look_around}}
```

It runs after everything else in a step, when ships have docked and touched the ground. So it sees
what the pilot sees.

## The files

A recorded flight is a folder in `Flights`. There are three text files for each ship: `.pos` for the
places, `.att` for the attitudes and `.atc` for what happened (*articulation*, as the original calls
it). A fourth file, `system.dat`, has the events of nobody in particular. For the hop on the Moon
the beginning of two of them looks like this, with fewer digits than in the real files:

```text
{{#include ../../code/output/ch08_again.txt:10:21}}
```

The date, the body, the axes, and then one line for each sample. A place is the distance from the
center, the longitude and the latitude, and how fast these three change. An attitude has three
angles. The glider stands until 2.03 seconds, and then it begins to climb with ten centimeters per
second. What happened, without the engines, which have the most lines:

```text
{{#include ../../code/output/ch08_again.txt:23:33}}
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
{{#include ../../../crates/orbiter-sim/src/playback.rs:film}}
```

`Playing` means that neither engines nor gravity nor the ground can move this ship, and that it does
not listen to the keys. All systems that move ships look for it. In their place, `play` puts the
ship to where the track says:

```rust
{{#include ../../../crates/orbiter-sim/src/playback.rs:play}}
```

Everything else goes on as usual. The planets move by their formulas, the doors of an actor need
their seconds, its engines have flames and smoke, and its instruments show what they always show.
Ships that are docked to an actor come with it. And a ship without a track is a real ship. You can
start a film, change to a second ship that is not in it, and fly beside the actor.

After the step, everything happens whose time has come:

```rust
{{#include ../../../crates/orbiter-sim/src/playback.rs:due}}
```

The events of all ships are sorted by time. If two have the same time, the names decide. Without
this rule, two docked ships could undock and turn on their lamps in another order each time, and the
test that compares two films would sometimes fail.

## You have the controls

The best moment of a film is its end. The note says something like "Take the stick now", and
suddenly the ship is real:

```rust
{{#include ../../../crates/orbiter-sim/src/playback.rs:hand_over}}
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
{{#include ../../code/output/ch08_again.txt:45:48}}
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
{{#include ../../../crates/orbiter-app/src/desk/cues.rs:change}}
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
{{#include ../../../crates/orbiter-app/src/pictures.rs:camera}}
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
{{#include ../../code/output/ch08_films.txt}}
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
{{#include ../../../crates/orbiter-sim/tests/films.rs:moon}}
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
