# Chapter 16 · The Verdict

On the first pages of Volume 1 there was a ball that fell around the world. It had a position, a
velocity and one law, and the program fit on one page. Now there is a simulator, with runways, a
space shuttle, a Moon that one can reach, and a window for people who only want to fly.

This last chapter looks back. Perhaps you think about doing something similar with another old
program. Then you will want to know what it costs, how close one can get, and what we would do
differently. We answer with numbers where we have some. Where we have none, we say so.

**In this chapter you will learn:**

- how much of the original is in the port, and what became of the rest
- how to say in one table how exact a program is
- what a recorded flight tells about the program that recorded it
- why half a millimeter per second is a kilometer at the Moon
- what components and Rust were good for, and where they did not help

## How much there is

We count the lines of both programs. For the original we also count those in files of which we have
ported something. `tools/upstream.py` knows them, because every module of ours names its origin
(Chapter 15).

![Lines of code. The upper bars show the parts of the original, and how much of each is in files that we have ported. The lower bars show our own crates with their tests.](../images/ch16-lines.svg)

```text
The original (.cpp, .c and .h), without the library of NASA and the graphics client

                                   all files         files that we have ported
                               files     lines     files     lines   code only
all                              557   226,775       176   149,606     102,094

The port (.rs and .wesl)

                               files     lines   code only    tests
all                              342   113,628      68,328   21,556
```

So 176 files with 150,000 lines have become 342 files with 114,000 lines. Without comments and empty
lines it is 102,000 against 68,000, and 22,000 more for tests. Please do not conclude that Rust
needs a third less. A file counts as ported if one function of it is. On the other hand, our count
contains a renderer, and that of the original does not, because its graphics client is a program of
its own, which we do not follow. Lines are a bad measure for almost everything. They are good for
one thing. Before you begin, they tell you whether it is a matter of weeks or of years.

What became of the other 381 files? Most of them fall into four groups:

- **Headers.** C++ says many things twice, once in a `.h` file for the others and once in a `.cpp`
  file.
- **Windows.** The pages of the launchpad, the help and many dialogs are made from parts of Windows.
  Ours are made with `egui`.
- **Second ways.** The original has another theory of the Moon, other models of the Earth's air, and
  an older map. One of each was enough for us.
- **Still open.** The inside of the Dragonfly, the great planner *TransX*, the instruments that are
  scripts. The end of this chapter has a list.

## How exact it is

Since Volume 1, Chapter 4 we have compared our functions with the numbers that the original's own
code computes. Each comparison has a tolerance, and a test is green or red. Green says that the
difference is smaller than allowed. It does not say how small it is. So for this chapter the
function behind all these tests got a few more lines. If somebody asks for it, it writes down each
comparison:

```rust
thread_local! {
    /// The golden file that a test has read last. Every test has its own thread.
    static GOLDEN: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Writes down how close a comparison was, if `ORBITER_DEVIATIONS` names a file for it:
/// the golden file, the file of the test, the relative difference and the tolerance.
/// Tests without a golden file do not count. See `tools/verdict.py`.
#[track_caller]
fn note(difference: f64, tolerance: f64) {
    static FILE: LazyLock<Option<File>> = LazyLock::new(|| {
        let path = std::env::var_os("ORBITER_DEVIATIONS")?;
        let file = OpenOptions::new().append(true).create(true).open(path);
        Some(file.expect("a file for the deviations"))
    });
    let golden = GOLDEN.with_borrow(Clone::clone);
    if let Some(mut file) = FILE.as_ref().filter(|_| !golden.is_empty()) {
        let test = Location::caller().file();
        // One line at once, because several tests write into the same file.
        let line = format!("{golden} {test} {difference:e} {tolerance:e}\n");
        file.write_all(line.as_bytes()).expect("a line");
    }
}
```

The tests run as always, and `tools/verdict.py golden` makes a table from 8,623 lines:

```text
                                             compared   the same    typical    largest
                                                       all digits deviation  deviation
vectors, attitudes, orbits, dates                 288       80 %      0e+00      2e-14
the paths of the planets and the moons            240        0 %      1e-10      2e-09
rotation and air of the planets                   282       13 %      2e-16      9e-11
gravity and the methods of integration            340       42 %      1e-16      1e-08
engines and autopilots                            152       82 %      0e+00      4e-16
ramjets, cargo, pods, parachutes                1,260       85 %      0e+00      3e-15
ships that are docked or carried                1,432       14 %      3e-16      2e-15
wings, drag, the ground                           480       35 %      1e-16      5e-15
ships that touch each other                       501       47 %      4e-17      2e-13
the ascent of the Space Shuttle                 2,505       71 %      0e+00      2e-12
recorded flights                                  819        1 %      1e-11      2e-08
NASA's kernels                                    324       58 %      0e+00      3e-16
all                                             8,623       49 %      1e-17      2e-08
```

All deviations are relative: $10^{-15}$ is one unit in the last digit of an `f64`. Half of all
numbers are the same to the last bit. The *typical* deviation is the median, so half of the numbers
in a line are better.

The large ones at the right have reasons, and we know each of them:

- The files of recorded flights have ten or twelve digits, and we read them and write them again.
- At $10^{-8}$ there is the velocity of the Moon, where the original has a small mistake, and we do
  not have it (Volume 1, Chapter 12).
- The paths of moons depend on a date, and the original turns it into another kind of date on the
  way. That costs some digits.
- In the paths of the planets our curves are fitted to the theory and differ from it by less than a
  meter (Chapter 13).

Everything else stays below $3\cdot 10^{-12}$. If you ever port numerical code, this is what you can
hope for. A larger deviation is not "rounding". It is a question that has not been answered yet.

### Three tests that tested nothing

The program also writes down what each test allows. One line said that a relative deviation of 1.5
was allowed, in the test for the trains that run between the buildings of a base. A deviation of 1.5
means 150 percent. This test would have been green with a train that never leaves its station.

The number was meant to be 1.5 *meters*. When we wrote it, we had an absolute difference in mind,
and the function takes a relative one. Both are an `f64`, and so the compiler had nothing to say.
Two more tests had the same mistake. With honest limits of one and two meters they pass. The largest
difference is 1.14 meters.

Nobody would have found this by running the tests, because they were green. It was found by a table
in which $1.5$ stood in a column of numbers like $10^{-12}$. Look at all your tolerances together
once a year.

## The same flight in both programs

Golden numbers test parts. Do the parts also fly together as they do in the original? We would like
to put two ships next to each other, one in each program, and look where they are after three days.

The original can only run on Windows, and we have none. But it has left something behind. Orbiter
comes with recorded flights (Chapter 8), and one of them goes from Florida to the Moon. A recording
contains positions and velocities of a real flight in the original, for more than three days.

We cannot repeat this flight, because we do not know what the pilot did with the stick. But between
two burns nobody does anything. The ship only falls. So we take one point of the recording just
after a burn, put a ship of ours there with the same velocity, let it fall, and compare all the
points that follow:

```rust
/// A part of a recorded flight in which no engine burns.
pub struct Coast {
    /// The folder of the recording.
    pub flight: &'static str,
    /// The ship in it.
    pub ship: &'static str,
    /// When it begins and when it ends, in seconds of the recording.
    pub during: [f64; 2],
}

/// How the bodies pull.
#[derive(Clone, Copy, Debug, Default)]
pub enum Gravity {
    /// As if all their mass were in the center.
    #[default]
    Ball,
    /// The Earth has a bulge, and this many of its numbers count.
    Bulge(usize),
    /// All bodies pull as their models say (Volume 1, Chapter 15).
    Model,
}

/// The bulge of the Earth in the original before it read whole models: J₂ to J₅. They
/// still stand as a comment in its `Earth.cfg`.
pub const BULGE: [f64; 4] = [1082.6269e-6, -2.51e-6, -1.60e-6, -0.15e-6];
```

```rust
/// Lets a ship of ours start with the first sample, and compares it with all others.
pub fn fly(
    &self,
    orbiter: &Installation,
    trial: Trial,
) -> Result<Vec<Difference>, Failure> {
    let film = Recording::read(orbiter, self.flight).ok_or("a recording")?;
    let start = film.start.ok_or("a date")?;
    let path = &film.tracks[self.ship].path;
    let system = System::read(orbiter, "Sol")?;
    let recorded = |time| -> Option<(&Leg<_>, StateVector)> {
        let leg = &path[leg_at(path, time)?];
        let body = system.bodies.iter().find(|body| body.name == leg.body)?;
        Some((leg, leg.state_at(time, start, &body.spin)?))
    };
    let [begin, end] = self.during;
    let samples = path.iter().flat_map(|leg| &leg.samples);
    let mut times = samples
        .map(|(time, _)| *time)
        .filter(|time| (begin..end).contains(time));

    let first = times.next().ok_or("a sample")?;
    let (leg, mut state) = recorded(first).ok_or("a state")?;
    state.velocity += trial.push * state.velocity.normalize();
    let scenario = scenario(&leg.body, start + first / DAY, state);
    let mut flight = Flight::begin(orbiter, &scenario)?;
    trial
        .gravity
        .install(orbiter, &system, flight.app.world_mut())?;
    let mut now = first;
    times
        .map(|time| {
            let count = ((time - now) / trial.step).ceil().max(1.0);
            for _ in 0..count as u32 {
                advance(flight.app.world_mut(), (time - now) / count);
            }
            now = time;
            let (leg, state) = recorded(time).ok_or("a state")?;
            let own = seen_from(&flight, &leg.body).ok_or("a body")?;
            Ok((time - first, own.position.distance(state.position)))
        })
        .collect()
}
```

The Delta-glider coasts to the Moon for 73 hours. There are also space stations and a telescope in
the recordings, which never burn anything. In our first attempt some of these flights fitted to a
kilometer, and one station was wrong by 255. A station that is so far away after a few hours has
felt another force. So the program tries several models of gravity. The Earth can be a ball, or have
a bulge that is described by one number or more, or it can have the whole model of
Volume 1, Chapter 15:

```text
                               difference at the end in m
flight               ship     hours        ball         J2   J2 to J4   J2 to J5      model
DG to the moon       GL-01    73.32      1291.5  4525508.6  4519913.1  4520361.7  4553557.1
DG to the moon       GL-01     5.79       113.2      113.2      113.2      113.2      274.9
DG to the moon       ISS      85.79      1168.2  1426560.5  1417023.0  1417354.6  1391704.2
DG-ISS Sync Dock     ISS       6.56       121.8   115586.8   116198.4   116220.4   116964.1
DG-ISS Sync Dock     Mir       6.56        55.6   437482.4   437323.8   437359.0   440190.4
Space Shuttle to ISS ISS       7.96    254959.4      640.4        3.5       28.7     2911.7
Welcome              Hubble    0.08       497.8        1.3        0.1        0.1        4.3
```

![The difference between our flight and the recorded one, for seven coasts and three models of gravity. In each row, one of the simple models fits far better than the others.](../images/ch16-recordings.svg)

Read it line by line, and a story appears. The pilots of the first two flights had switched off the
uneven gravity of the planets. If the Earth is a ball, we arrive at the Moon with an error of 1.3
kilometers. If it has its bulge, we miss by 4,500 kilometers.

The last two flights were made with a bulge. But they do not agree with the gravity model that
Orbiter uses today. With it, the station is three kilometers away after eight hours. So we looked
for an older model. In the file `Config/Earth.cfg` there is a line behind a semicolon, a comment
that somebody has left there. It contains four numbers, $J_2$ to $J_5$. With all four, 29 meters
remain.

And if we take only the first three, it is 3.5 meters. This made us read the source again. The
formula for these numbers is still there, and it stops after $J_4$. The fourth number was in the
file, but the program has never used it. We had known that when we wrote Volume 1, Chapter 15, and
had forgotten it. The recording had not.

So a program that has never seen the older version can say which model of gravity a file was made
with, and even that one of its numbers was ignored. This is what an exact copy is good for.

> [!NOTE]
> **The same shuttle again.** In Chapter 5 we compared a whole launch of the shuttle with a
> recording, and the speeds did not agree, because the recorded shuttle had other engines. Now we
> know that its Earth was also another one. The two findings fit together. The date in these files
> is from 2010.

The second row deserves a look, too. It is the way from the last correction down to the Moon. There, *ball*
and the bulges are the same, because only the Earth has these numbers. The whole model includes the
Moon with its uneven gravity, and does not fit.

### Where the kilometer comes from

After 380,000 kilometers, 1.3 kilometers are little. Still, where do they come from? Our own steps
are not the reason. With steps of 1 second or of 100 seconds, the ship arrives at the same place, to
a tenth of a meter (Exercise 2). The program can say more. It shows how the difference grows, and
what happens if we join the flight later:

```text
on the way to the Moon, after
    0.10 hours      0.1 m
    1.08 hours      1.2 m
    3.05 hours     10.3 m
    8.09 hours     47.9 m
   24.26 hours    213.1 m
   49.00 hours    697.0 m
   72.34 hours   1305.4 m

and at the Moon, if we join the flight later, by
    0.00 hours   1291.5 m
    1.00 hours    663.8 m
    2.00 hours    283.8 m
    6.00 hours    197.3 m
   24.00 hours    187.3 m
```

Whoever joins two hours after the burn is right to 300 meters at the Moon. So most of the difference
arises in the first two hours, close to the Earth. There, gravity changes quickly, and there the
length of a step matters. The files give a hint: at the end of the burn, the changes of the engine
are four seconds apart. The pilot had already turned on the time acceleration, and it was probably
increased soon after that. We cannot know what the original did in its steps, so the last part of
the answer stays a guess.

It takes very little. Near the Earth, the ship flies with 10.8 kilometers per second, and on the
average of the whole way with only 1.4. The energy of a falling ship stays the same. A small error
$\delta v$ in the velocity changes it by $v\thinspace \delta v$, and so

$$
\delta v_\text{far} = \frac{v_\text{near}}{v_\text{far}}\thinspace \delta v_\text{near} \approx 8\thinspace \delta v_\text{near} .
$$

An error near the Earth is eight times as large on the way. In 73 hours, one millimeter per second
becomes two kilometers. The difference that we see is that of a ship which started 0.6 millimeters
per second too slow (Exercise 3). A snail is faster.

Real flights to the Moon have the same problem, and no better computer helps against it. Their
engines do not stop to the millimeter per second. So they correct their path on the way. This one
did, too, six hours before it reached the Moon.

## How right it is

There are three different questions behind "is it right?", and they have very different answers.

| Question | Answer |
|---|---|
| Does each part do what the original does? | to 11 digits or better, with known exceptions |
| Does the whole do what the original did? | 3.5 m after eight hours, 1.3 km after three days |
| Does the original do what nature does? | the Earth is 68 km from its true place, the Moon 63 km |

The last line is from Chapter 12, where we compared the theories with the numerical integration of
NASA. For small moons it is thousands of kilometers. For a simulator all this is excellent. For the
port it is an important message: the errors that we add are far smaller than the errors that were
always there. When we found this out, we stopped hunting for the last digits.

It is also why the kernels of NASA are the better choice for whoever wants to know where Jupiter is
tonight. With them, the Earth is right to a few meters.

## What works

Numbers are not what a pilot asks for. Does my flight load? The next program opens every scenario
that comes with the original and asks which ships it contains, and whether they are complete here:

```text
152 flights, 147 of them with complete ships
not complete: {"Dragonfly"}
```

Of 152 flights, 147 have only ships that do what they do in the original. The other five have the *Dragonfly*,
which flies here without its panels, its fuel cells and its air. All 13 recorded flights play. All
standard modes of the multifunction displays are there. The interface for scripts has 395 of 548
functions, and the autopilot of the original, a script that was written for the original's glider,
flies ours without a change (Chapter 11).

What does not work are the add-ons that people have made in twenty years, as far as they contain
programs. They are libraries for Windows, and they expect the memory of the original behind every
pointer. Add-ons that only have meshes, textures, scenarios and configuration files can be used. For
many people this will be the reason to stay with the original. It is a good reason.

Is it fast? Chapter 13 has our numbers. A step takes 19 microseconds, and at the space station the
graphics processor needs 11 of the 17 milliseconds that a screen gives it. We have not measured the
original. We do not know which of the two is faster, and so we do not claim anything.

And can people extend it? There is a template for a ship (Chapter 10), and we think that a first
ship of your own takes an evening. But this is a feeling. Nobody has watched somebody do it who had
not written the template. If you do it, please tell us where you got stuck.

## Was it a good idea to use components?

The original has classes. A `DeltaGlider` is a `VESSEL4`, and this is a `VESSEL3`, and so on, with a
virtual function for each thing that can happen. In the year 2000, that was how one wrote such a
program. Our bet in Volume 1 was that data without behavior, and functions over everything that has
the data, would fit a simulator better. Here is what became of it:

```text
the glider: 46 components on one entity
            21 engines and 2 tanks, each an entity of its own
the world:  512 entities
a step:     56 systems, 18 of them alone with the world
```

**A ship in pieces.** For its author a ship is one thing. Here it is an entity with 46 components,
and each engine and each tank is an entity as well. Is it still one thing? For the person who writes
a ship, yes, because there is one description of it, the `Design`, and one function that builds
everything from it. For the person who looks for an error, not always. You cannot look at "the ship"
in a debugger. You look at 46 small things, and you have to know which one is interesting.

**Adding things.** This is where the bet was won. A recorded ship is an ordinary ship with one more
component, `Playing`, and the forces leave it alone (Chapter 8). Sounds listen to ships, and no ship
knows about it (Chapter 9). A solar sail is a component and a system in a crate of its own, which
uses only what everybody may use (Chapter 10). In the original, such things are new functions in a
base class that everybody inherits.

**Many processors.** Here it was lost. An entity component system can run systems at the same time
if they use different data. That sounds as if it came for free. But of our 56 systems, 18 need the
whole world, and nothing can run beside them. The others are so short that waking up a thread takes
longer than their work. One thread computes a step in 19 microseconds, and many threads need 107.
The simulation runs on one thread now, and only the pictures use the others.

**Panels.** We had our doubts whether a panel with a hundred switches should be a hundred entities.
It is not. A panel is a table in the code, and each line says what it shows and what a hand does
there (Chapter 2). The switch does not remember anything. It asks the ship.

If there is a rule in this, it is a plain one. Use components for what comes and goes, or what
several parts of the program want to look at. For everything else, a `struct` and a function are
enough.

## What Rust did

The program has no `unsafe` block. In the two years of the original that we looked at in Chapter 15,
7 of the 64 commits in ported files repair crashes. They are pointers to things that no longer exist
or never did, and texts that are longer than the memory reserved for them. In Rust the second kind
cannot happen, because a `String` grows. The first kind becomes a type. A ship may have no docking
port, and then the function returns an `Option`, and the compiler wants to know what the display
shall show.

This does not mean that our program cannot stop. An index can be too large, and an `expect` can
expect too much. Outside of the tests there are four of them, each with a few words that say why it
cannot happen. We may be wrong about one.

In the plan for this chapter we wanted to count how often the compiler refused a program, and how
often it was right. We did not keep the notes, so there is no number. What we do have is a list of
errors that it did *not* find, because the types were correct:

- The saved shuttle that flew away from its twin, because the file did not know where the engines
  pointed (Chapter 6).
- Curves that began wherever a flight began, so that two flights to the same moment saw slightly
  different planets (Chapter 13).
- The tolerance of 150 percent, a few pages ago.
- Signs. The axes of the original are left-handed, and every textbook is right-handed. Nobody was
  ever sure at the first attempt.

Against the first two, one kind of test helped: do the same thing in two ways, and compare. Save and
go on, or go on without saving. One long step, or two short ones. Alone, or with a thousand other
ships. Such a test needs no idea of what might be wrong. The original helped against the signs, and
against the tolerance a table.

## What became of the plan

This book was planned before the program existed. Each chapter began as a sketch, with a list of
open questions, and the sketches are still in the history of the repository. Some of the answers are
not what we expected:

| The sketch asked | The answer |
|---|---|
| Panels as RON files, or in a small language? | Neither. They are tables in Rust, because every line needs a function. |
| Bevy's own sound, or a crate? | A crate, *Kira*, because a throttle needs a volume that glides. |
| Does the port reach the same orbit as the recorded shuttle, within a kilometer? | It cannot. It is another shuttle. A coasting ship can. |
| Is our own reader for kernels worth keeping? | Yes, 380 lines, and we understand it. For more than positions, take ANISE. |
| Can a script draw a panel? | Not yet. |
| Will a test on a server measure times? | No. It counts, and compares results. Times are measured by hand, on a quiet computer. |

Writing about a program while it is being written changes the program. More than once we had
finished some code, and could not explain it. Each time the code was wrong, or it was more
complicated than necessary. And each number in the text had to come from a program that runs. This
is how many of the mistakes were found, theirs and ours.

There are more than forty notes about the original by now. Most are small, and some are twenty years
old. This is no reason to feel superior. We have found them because the original was there to be
read, and because somebody had made it public. Nobody has read our program with the same care yet.
It is your turn.

What would we do differently? Four things:

1. **Compare whole flights earlier.** The recordings were there from the first day, and we looked at
   them in the last chapter.
2. **Measure before using threads.** One thread was right from the beginning, and we needed three
   volumes to see it.
3. **Give tolerances a type.** `Relative(1e-12)` and `Meters(1.0)` cannot be confused.
4. **Write the test that saves and goes on** as soon as a program can save anything.

## How we know

The tables of this chapter are made by `tools/verdict.py`, and you can make them again:

```sh
python3 tools/verdict.py lines
python3 tools/verdict.py golden
```

The first one reads both source trees. The second one runs the tests of three crates and needs
`data/`. The coasts and the survey are examples like all others, and are repeated with every change
that we publish. If somebody breaks gravity, the ship will not arrive at the Moon at the same place,
and we will hear about it.

## What it leaves out

Every program is a list of what it cannot do. These are projects of the right size for one person
and some weekends, and each has a chapter where it could begin:

- **The Dragonfly** with its panels, fuel cells and air supply (Chapter 2).
- **Instruments that are scripts**, and scripts that draw (Chapters 2 and 11).
- **Heat**, in the hull, in the cabin and at the nose of a ship that comes back
  (Volume 3, Chapter 6).
- **Wind and weather** (Volume 3, Chapter 2).
- **Sounds that come from a direction** (Chapter 9, Exercise 5).
- **A second window** for a second screen (Chapter 7).
- **Voyager and Cassini**, on the paths that they really flew (Chapter 12).
- **Several people in one sky.** This is the largest one. The simulation gives the same results on
  the same kind of computer, but not on all of them (Chapter 14), so somebody has to decide whose
  sky it is.
- **Somebody with Windows.** Machines build and test the program there. No human has flown it.

## Summary

- 176 files with 150,000 lines became 114,000 lines, a fifth of them tests. Lines say how long a way
  is, and not how good.
- Of 8,623 numbers, half are the same as in the original to the last bit, and nearly all others to
  11 digits. Each larger deviation has a reason.
- Look at all tolerances in one table. A relative and an absolute one have the same type.
- A coasting ship from a recording is a test of a whole program. Ours is 3.5 meters away from the
  original's after eight hours in orbit, and 1.3 kilometers at the Moon after 73 hours.
- An error of a millimeter per second near the Earth is two kilometers at the Moon.
- Components are good for what comes and goes. They did not make the simulation parallel.
- Types find what is missing. To find what is wrong, do the same thing in two ways.

## Exercises

1. **A bad measure.** A file with 1,000 lines of C++ becomes 600 lines of Rust. Find three reasons
   for this that have nothing to do with better code. *Hint:* What is in a header? What is in the
   part of a file that has not been ported? Who draws a line on the screen?
2. **Whose error?** Show that the difference at the Moon does not come from our own steps. Why would
   it not be enough to make the steps shorter only once? *Hint:* `Trial` has a field for it. Try
   steps of 1 and of 100 seconds.
3. **Half a millimeter.** The text claims that one millimeter per second at the start is two
   kilometers at the Moon. Check it. With what change does our ship arrive closest to the recorded
   one? *Hint:* `Trial::push`.
4. **A missing bulge.** In the table, a space station without a bulge is 255 kilometers away after
   7.96 hours. Compute how far the bulge turns the plane of its orbit in this time. Is this the
   whole difference? *Hint:* Volume 1, Chapter 15 has the rate of the node,
   $\dot\Omega = -\tfrac{3}{2}J_2\left(\tfrac{R}{a}\right)^2 n\cos i$. The station is at $a = 6743$
   km, with $i = 51.6°$.
5. **Look up.** When does the station come over your town? Take the scenario "Docked at ISS", let 24
   hours pass, and print for each pass when it begins, how high it gets, and whether one can see it. *Hint:*
   You see it if the Sun shines on the station and not on you. Volume 1, Chapter 13 has the axes of
   the horizon.
6. **One number.** Choose a number from any page of these four volumes, and check it without our
   code. *Hint:* A pencil is often enough. If you find a wrong one, tell us.

## The ball

Here is the program of the first chapter, once more in words. A thing has a position and a velocity.
Gravity changes the velocity, and the velocity changes the position. Do this again and again, in
small steps.

Everything since then was detail. The planets move, so we needed Kepler, and long sums of waves. The
Earth is not a ball, and has air, and runways. A ship can turn, burn, dock, and be broken. Somebody
has to see it and hear it. But in the middle of the program, 60 times in each second, a thing still
falls around the world, and misses it.

Exercise 5 tells you when to go outside. It will be a bright point that does not blink, and it will
need some minutes from one side of the sky to the other. Now you know how high it is, how fast, and
why it does not come down. You know what it would take to go there. And you know that the people in
it are not beyond gravity. They are falling, as we all are, and they have learned to do it well.
