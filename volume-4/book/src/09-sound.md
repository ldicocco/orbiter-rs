# Sound

Space is silent, and films have been wrong about it for decades. A simulator that is right about
gravity should be right here, too. But a cockpit is not silent. Fans hum, relays click, and the
engine behind the wall is loud, because its noise comes through the *ship*. Sound tells a pilot more
than one would think. You notice that the wheels are down without looking.

Outside, sound has a property that most games forget: it is slow. Whoever watches a launch from five
kilometers sees the fire first and hears it a quarter of a minute later. And an aircraft that flies
faster than its own noise is silent until it has passed.

**In this chapter you will learn:**

- how to listen to ships that do not know that anybody listens
- how sound fades with the distance and with the air, and what a decibel is
- how to let sound travel, and why a sonic boom then needs only one line
- how to make an engine, a wind and a door out of random numbers
- how a mixer works, and why a sound must never begin at once
- which things in a cabin follow the clock on the wall, and not that of the simulation

## Nobody has to report

One could let the landing gear play its sound. Then the gear would depend on loudspeakers, and with
it every test of a landing. In our simulator the ships know nothing about sound. A system looks at
each ship after each step, and writes down what there is to hear:

```rust
{{#include ../../../crates/orbiter-sim/src/noises.rs:noises}}
```

There are two kinds of sounds. An engine *lasts*. It has a volume now, and will have another one
after the next step, so it is a component. A bang *happens*. It is a message, which whoever is
interested reads once.

The recorder of the last chapter has found out what happens by comparing the world before and after
a step, and this listener does the same. It has a small memory for every ship:

```rust
{{#include ../../../crates/orbiter-sim/src/noises.rs:ear}}
```

A `Sight` is everything about a ship that matters here: the levels of its engines, how far its doors
are open, its altitude, its speed and so on. Each of the functions compares the new one with the one
`before`. For a door that is all there is to do:

```rust
{{#include ../../../crates/orbiter-sim/src/noises.rs:doors}}
```

A door that leaves its closed state begins with one sound, moves with another one that lasts, and
ends with a third. The engines are even simpler. Their volume follows their level, but it does not
begin at zero, because a rocket engine at ten percent is still a rocket engine:

```rust
{{#include ../../../crates/orbiter-sim/src/noises.rs:engines}}
```

The rest is a list of rules like those of a referee. The wheels scream if they meet the runway with
more than 45 m/s. Somebody says "one hundred knots" when the ship passes this speed. An altitude is
announced on the way down, but not on the way up. `ch09_callouts` plays one of the original's films
and prints what there is to hear. (It needs the maps of an installation: without them the ground of
Florida is some meters too low, and the wheels do not touch it.) A Space Shuttle comes home:

```text
{{#include ../../code/output/ch09_callouts.txt}}
```

Nobody has drawn a picture, and yet one can follow the flight. This is a fine way to test the rules:
if the wheels touched the ground twice, or a door closed that was never open, one would see it in
this list.

## Two ways to the ear

A sound needs something that carries it. Outside of the ship it is the air, and inside it is the
hull.

![From an event to the loudspeaker. Outside of the ship, the volume depends on the distance and on the air. Inside, neither matters.](../images/ch09-sources.svg)

So each sound has a *reach*, which says who can hear it at all:

```rust
{{#include ../../../crates/orbiter-core/src/sound.rs:reach}}
```

The engine can be heard from far away. The click of a switch stays in the cabin. A voice on the
radio is with the pilot, wherever the camera is. Then the only question is where the ear is:

```rust
{{#include ../../../crates/orbiter-view/src/sound.rs:path}}
```

> [!NOTE]
> **Different from the original.** If two ships are docked, the engine of one shakes the other. In
> the original, a pilot hears the engines of the partner as if they were outside, and in space that
> means not at all. Here the hull carries them.

## Loudness

The energy of a sound spreads over a growing sphere. The area of this sphere grows with $d^2$, so
the energy that arrives in each second at each square meter, the *intensity*, falls with $1/d^2$.
What a loudspeaker makes and an ear feels is the *pressure* of the wave. The intensity is
proportional to its square, so the pressure falls with $1/d$.

Ears are used to very large differences. The loudest sounds that we can bear have more than a
million times the pressure of the faintest ones. So one takes a logarithm:

$$
L = L_0 - 20\,\log_{10}\frac{d}{d_0}.
$$

The unit is the *decibel*. At twice the distance a sound has lost six of them, and at ten times the
distance 20.

![Volume over distance for the three kinds of sounds that are heard outside. They are as loud as they can be up to 20, 50 and 125 meters. The solid curves are those of nature, and the dashed ones those of the original. A curve ends where the program stops to play the sound.](../images/ch09-fading.svg)

The original multiplies the volume by $(d_0/d)^2$. Its audio library takes this number as a factor
for the pressure, so a sound loses twelve decibels at twice the distance, and an engine ends at 625
meters. It may well be on purpose. A world where one hears every engine twelve kilometers away can
be tiring. So we have both:

```rust
{{#include ../../../crates/orbiter-core/src/sound.rs:loudness}}
```

> [!NOTE]
> **Different from the original.** Here sounds fade as in nature. The setting `sound.fading` brings
> the other law back.

Then comes the air. `carried` takes over the original's rule: the volume falls with the pressure as
soon as this is less than a tenth of that at sea level. On the Earth that begins at an altitude of
about 16 kilometers, and at 60 hardly anything is left. The same line makes the Moon silent and Mars
quiet.

## Sound is slow

In the original one hears everything at once. We do not have to know much to do better. At every
moment, the ship sends out what it sounds like, like a puff of smoke. The puff does not follow the
ship. It stays where it was sent and grows as a ball with the speed of sound:

```rust
{{#include ../../../crates/orbiter-core/src/sound/trail.rs:puff}}
```

Has this ball reached the ear? That is one comparison:

```rust
{{#include ../../../crates/orbiter-core/src/sound/trail.rs:arrival}}
```

"In axes in which the air rests" is important. The air turns with the Earth, in Florida with more
than 400 m/s. In axes that do not turn, a shuttle on its pad would be faster than sound. So before
anything else, the places of the ship and the ear are turned back by the rotation of the planet.

The puffs of a ship form a *trail*. What does somebody hear now? The newest puff that has arrived:

```rust
{{#include ../../../crates/orbiter-core/src/sound/trail.rs:trail}}
```

Everything older than this puff is thrown away. For sounds that last this is right, because each
puff says all there is to say about its moment. For single sounds it would be wrong. If a ship comes
nearer quickly, two puffs can arrive within one picture, and a bang in the first one would get lost.
So each bang travels alone, in a puff of its own.

`ch09_loudness` puts somebody on the ground five kilometers north of the pad, and lets a Space
Shuttle leave. For each moment it sends the volume of the engines:

```rust
{{#include ../../code/examples/ch09_loudness.rs:send}}
```

Here is what arrives:

```text
{{#include ../../code/output/ch09_loudness.txt}}
```

At liftoff everything is silent. The first sound comes after 10.7 seconds. It is not 14.7, because
the main engines start four seconds before the shuttle leaves the pad. After 50 seconds the shuttle
is faster than sound, and what one hears is 17 seconds old. The engines work for eight and a half
minutes, but for our listener they end after less than two. The last thing they hear has left the
shuttle in thin air, twelve kilometers away.

And the original? Its last column is silent all the time.

## Too fast to be heard

Sound travels with 340 meters per second. A ship at Mach 2 is ahead of all the noise it has made.
The waves add up along a cone with the half angle $\mu$, where

$$
\sin\mu = \frac{1}{M}.
$$

At Mach 2 these are 30 degrees, and whoever stands outside of the cone hears nothing.

![Waves from a source that is slower than its sound, and from one that is twice as fast. The circles were sent out at equal intervals.](../images/ch09-cone.svg)

When the cone sweeps over the listener there is a bang. It does so all the time while the ship
flies, and not only when it "breaks the barrier". People along the whole path hear it, one after the
other.

What does our trail make of this? Let a ship fly one kilometer above you, and draw when you hear
what it has sent:

![When a sound arrives, over the time when it was sent. A ship passes one kilometer above the listener at the time zero. At Mach 0.5 the curve only rises. At Mach 2 it has a lowest point, and that is the boom.](../images/ch09-arrivals.svg)

For the slow ship, one sound comes after the other. For the fast one, the curve falls and then
rises. The first thing that you hear is its lowest point. It was sent when the ship came nearer with
exactly the speed of sound, 577 meters before it was above you. Near this point the curve is flat:
sounds that were sent at different times arrive together. This is the boom. Later you hear two
sounds at once, one from each half of the curve, and the one from the falling half runs backwards.

So a boom has a simple sign: *a puff arrives while an older one is still on its way*. That is the
line with `was_overtaken`. No Mach number occurs in it, no cone and no angle. The test compares the
result with the formula:

```rust
{{#include ../../../crates/orbiter-core/src/sound/trail.rs:test_fast}}
```

The boom fades more slowly than other sounds. Its energy does not spread over a sphere but along a
cone, and far away its pressure falls with $d^{-3/4}$. In `ch09_boom` somebody waits at the end of
the runway for the shuttle from above:

```text
{{#include ../../code/output/ch09_boom.txt}}
```

The boom needs 81 seconds for its way. When it arrives, the shuttle has long been slower than sound,
and is about to land. People in Florida knew this well: first two bangs out of an empty sky, and
then, after a while, a glider.

> [!NOTE]
> **Different from the original.** There one hears the boom in the moment in which the ship passes
> Mach 1, also in the cockpit. But the crew of a fast aircraft never hears its own boom, because
> they are always ahead of it. With the setting `sound.takes-time = false`, the bang of the original
> comes back.

## Higher and lower

An ambulance that comes nearer sounds higher than one that goes away. This is the *Doppler effect*.
The source runs after its own waves, so they are closer together. If $v_s$ is the velocity of the
ship along the way to the ear and $v_e$ that of the ear in the same direction, the pitch changes by

$$
\frac{f'}{f} = \frac{c - v_e}{c - v_s}.
$$

```rust
{{#include ../../../crates/orbiter-core/src/sound/trail.rs:pitch}}
```

At $v_s = c$ the formula divides by zero, and beyond it the result is negative. That is the falling
half of the curve above, the film that runs backwards. We limit the pitch to two octaves in both
directions.

To change the pitch of a recording, one plays it faster or slower. In the table of the launch the
shuttle ends at 0.42. Its thunder is then more than an octave lower than on the pad, and takes more
than twice as long. A camera that flies beside a ship hears the true pitch, because there
$v_e = v_s$.

## Where sounds come from

The original has had sound of its own only for a few years. For two decades it had to come from
add-ons. The last one, *XRSound* by Douglas Beachy, became a part of the original's repository,
under the MIT license. It has 461 files: motors, thumps, a wind, voices that say numbers, and people
who talk to a shuttle on the radio. One text file says for each sound which recording it is, and
four others say what is different for some classes of ships:

```rust
{{#include ../../../crates/orbiter-core/src/sound/book.rs:record}}
```

These files are 210 megabytes, so our repository does not contain them.
`python3 tools/upstream.py sounds` gets them. But what does somebody hear who does not have them? A
simulator that is silent until one has downloaded something is a pity, and most of the sounds are
not hard to make. A wind is nothing but noise: random numbers, one after the other, 22,050 in each
second. Such a *hiss* has all pitches at once. If each sample goes only a part of the way to the
next random number, the high tones disappear:

```rust
{{#include ../../../crates/orbiter-core/src/sound/homemade.rs:samples}}
```

With a limit of 400 hertz it is a wind. With 90, it is a rocket. A motor is a few tones and a little
hiss, and a bang is a hiss that quickly gets quieter. This is our whole orchestra:

```rust
{{#include ../../../crates/orbiter-core/src/sound/homemade.rs:homemade}}
```

A wind must blow for hours, but we make only six seconds of it. When these are over they begin
again, and there one would hear a click, because the last sample does not fit to the first one. So
the last quarter of a second is mixed into the first one:

```rust
{{#include ../../../crates/orbiter-core/src/sound/homemade.rs:loop}}
```

While one part goes away, the other one comes. Why with a sine and a cosine, and not with two
straight lines? In the middle, straight lines take half of each. Two pieces of noise have nothing in
common: sometimes both push in the same direction, sometimes against each other. On average it is
the squares that add up, $\frac14 + \frac14 = \frac12$, and the wind would be three decibels quieter
there, every six seconds. With $\sin^2 + \cos^2 = 1$ nobody notices it. Exercise 3 listens to a tone
instead.

There is no voice. A computer that says "Touchdown" is beyond a few lines of mathematics, so without
the files nobody speaks.

## Mixing

Now several sounds play at the same time, and something has to add them up 48,000 times in each
second, without ever being late. This is not a job for a system of Bevy, which runs once for each
picture. A library with a thread of its own does it. We use *Kira*. Bevy has audio, too, but Kira
can change the volume and the pitch of a running sound smoothly, stop everything at once, and mix
sounds in groups.

A group is called a *bus*. We have five: the ships, the cabin, the voice of the computer, the people
on the radio, and music. Each has a slider on the page of the settings from Chapter 6 (*What you
hear*). The bus of the cabin is closed when the camera is outside. That is all that is necessary to
silence the fans, the switches and whatever else may be in there.

Three things can go wrong in a mixer, and one hears each of them at once.

**Clicks.** A wave that begins in the middle jumps from zero to its value, and a jump contains all
pitches. So nothing begins or ends at once:

```rust
{{#include ../../../crates/orbiter-view/src/sound/speaker.rs:tween}}
```

Fifty milliseconds are too short to notice, and long enough to hide the jump. For the same reason a
new volume is not set but reached. Here a mistake is waiting. The first version of our mixer sent
the volumes of all sliders again for every picture. Every time, Kira began a new transition of 50
milliseconds, and 20 milliseconds later came the next order. The volume came nearer and nearer to
its goal and never arrived. The fans were very quiet, but not silent. Now an order goes out only
when something has changed.

**Cut waves.** A loudspeaker has a largest position. Two engines and a wind add up to more than
that, and then the tops of the waves are cut off, which sounds like a broken radio. A *limiter*
prevents it. It watches the volume and turns it down, the more the louder it is:

```rust
{{#include ../../../crates/orbiter-view/src/sound/speaker.rs:limiter}}
```

It belongs to the bus of the ships only. The voice has a bus of its own, and stays clear while the
engines thunder.

**Gaps.** Reading and unpacking a file takes longer than a picture may take. So files are read in
the background when somebody needs them for the first time. A sound that lasts begins when its file
is there. A bang may be late by half a second, and after that it is dropped, because a thump long
after the landing would be a lie. Long recordings, such as the wind, stay on the disk, and Kira
reads them while they play. In the memory a sample needs eight bytes, and the wind alone would take
more than 40 megabytes.

## The clock on the wall

If you fly ten times as fast as nature, the gear is down after a tenth of the time. Its sound ends
earlier, and that is right. But a song must not play ten times as fast, and neither should a voice.
Some things in a cabin have nothing to do with the simulation: the fans, music, people on the radio,
a creak now and then. They follow the real time:

```rust
{{#include ../../../crates/orbiter-view/src/sound/cabin.rs:diary}}
```

This is the only part of our simulator that uses real chance. Everywhere else, a flight that is
repeated must be the same flight, so a dice of the simulation begins with a fixed number. Here the
number is the time at which the program has started. Nobody wants to hear the same talk on the radio
every evening. It does no harm, because nothing in the simulation listens to the radio.

If the simulation is paused, everything is silent, including the music.

## Sound for a video

In the last chapter the program has saved pictures for a video. The computer needed several seconds
for a second of the film, and the result ran evenly anyway, because each picture was 1/25 of a
second of the *world*. Sound makes this harder. A sound card plays 48,000 samples in a second of
real time, and it does not wait for us.

Kira does not care where its samples go. Behind it there is a *backend*, and we can write one:

```rust
{{#include ../../../crates/orbiter-view/src/sound/tape.rs:tape}}
```

While a video is made, this tape replaces the sound card. For each picture we turn it by 1/25 of a
second, or 1920 samples for each ear, and write them into the file `sound.wav` beside the pictures.
Then ffmpeg puts both together:

```sh
ffmpeg -framerate 25 -i %05d.png -i sound.wav -pix_fmt yuv420p flight.mp4
```

The tape has a second use. A test cannot hear, and the computers that test our code have no sound
card. With the tape, a test counts the samples:

```rust
{{#include ../../../crates/orbiter-view/src/sound/speaker.rs:test_limiter}}
```

## In Orbiter

| Here | There |
|---|---|
| `sound.rs` | `XRSound.h`, `XRSoundEngine.cpp` |
| `sound/book.rs` | `XRSoundConfigFileParser.cpp` |
| `noises.rs` | `SoundPreSteps.cpp`, `DefaultSoundGroupPreSteps.cpp` |
| `sound/cabin.rs` | the same two files |
| `sound/speaker.rs` | `XRSoundEngine.cpp`, and the libraries irrKlang and miniaudio |
| `sound/trail.rs`, `sound/homemade.rs`, `sound/tape.rs` | nothing |

In the original, each sound of each ship is an object with a function that is called every 0.05
seconds. It looks at the ship, decides, and starts or stops its own file. So the question *what
happens* and the question *how does it sound* are in the same function. We have separated them, and
the first half runs in tests that have neither a window nor a loudspeaker.

The original also switches off all autopilots when the time warp is higher than 100. That is a
strange task for a sound module, and we have left it there.

## At work

With the files of XRSound you hear their recordings, and without them our own sounds. To get the
files:

```sh
python3 tools/upstream.py sounds
```

They belong to other people. XRSound has the MIT license, but the song that comes with it was only
licensed to this add-on. This is another reason why they are not in our repository. The names in
`XRSound.cfg` are paths in the folder of the installation, so you can use your own recordings. The
word `none` means silence.

Try it. Start "Delta-glider/DG-S ready for takeoff" and press `F1` to see the glider from outside.
Move the camera a few hundred meters away, and push the throttle. Then take off, let the glider fly
past the camera, and listen how its pitch falls.

In the settings, "Space is silent" is on. Switch it off, and you are in the cinema.

## How we know

- `a_hop_tells_its_story` lets a glider jump, and compares what one hears with a list. There is
  neither a liftoff that never happened nor a tire that rolls in the air.
- `two_ports_catch_each_other_and_let_go` waits for a thump, and later for the voice that needs two
  thirds of a second.
- `a_slow_aircraft_is_heard_late_but_all_the_time` and `a_fast_one_is_heard_when_its_cone_passes`
  test the trail with formulas.
- `a_camera_beside_a_fast_ship_hears_it_only_from_behind` prevents false booms: a camera that flies
  along must not hear one, at any frame rate.
- `a_launch_is_heard_when_its_sound_arrives` tests the whole way with the settings of nature and
  those of the original.
- `nobody_hears_where_a_loop_begins` compares the seam of each homemade sound with the rest.
- `it_is_silent_at_the_right_time` counts samples: outside, during a pause, and with a slider at
  zero. Silence is the one thing about sound that a test can judge perfectly.

Whether a rocket *sounds* like a rocket, no test can say.

## What it leaves out

- Every engine is as loud as every other one. In nature, a Space Shuttle is far louder than a
  glider, and its thunder is felt at five kilometers.
- A sound keeps the speed that it had when it left the ship. In nature warm air near the ground is
  faster, and bends the waves up again. Exercise 4 is about booms that never arrive for this reason.
- High tones lose more in the air than low ones. This is why distant thunder rumbles. Ours only gets
  quieter.
- You hear that a ship is there, but not where. Exercise 5 changes that.
- The ground reflects nothing, and there is no echo.

## Summary

- Compare each ship before and after a step, and it need not know that somebody listens.
- What lasts is a component, and what happens is a message.
- The pressure of a sound falls with $1/d$: six decibels for each doubling of the distance.
- Sound is a puff that stays where it was sent. The newest one that has arrived is what one hears.
- A puff that arrives while an older one is still on its way is a sonic boom.
- Noise, two filters and a few tones make most sounds of a spaceship.
- Volumes are reached and never set, and orders are sent only when something changes.
- A test can hear, if the loudspeaker is a list.

## Exercises

1. **Three worlds.** A glider starts its main engines on the ground, three kilometers away from you.
   When do you hear it, and how loud is it, on the Earth, on Mars and on Venus?
   *Hint:* `MARS_2006` and `VENUS_2006` in `atmosphere.rs` know the pressure and the speed of sound.
2. **A musical question.** A ship flies past you with half the speed of sound. By which factor does
   its pitch fall? How many semitones are that? How fast must it be for exactly one octave?
   *Hint:* an octave is a factor of 2 and has 12 semitones.
3. **A tone at the seam.** Take a tone instead of a hiss, and mix two parts of it that swing
   together. How loud is it in the middle of the transition, with halves and with $\sqrt{1/2}$ of
   each? Which transition would you use for a melody?
   *Hint:* this time the pressures add up, and not their squares.
4. **A boom that never arrives.** An airliner of the future flies with Mach 1.12 at an altitude of
   11 kilometers. People on the ground hear nothing. Why? Up to which Mach number does this work at
   this altitude, and at 7.6 kilometers, where the boom of our shuttle began?
   *Hint:* a cone that touches the ground runs over it as fast as the aircraft flies. It has to be
   faster than the sound down there.
5. **Left and right.** Write a function that gives the volumes for both ears from the direction of
   the ship and the direction to the right of the camera. A ship that flies past must not get louder
   or quieter by this.
   *Hint:* the seam of the wind has the same problem.
