# Scripting with Lua

The scenario *ADI training* begins with a lesson. A text explains the attitude ball, the ball
blinks, the ship turns a little, and the next text comes. Nobody has compiled this lesson. It is a
file with 623 lines, and whoever finds a mistake in it corrects the file and starts again.

![A lesson about the attitude ball in the Shuttle-A. The text at the top and the orange light on the instrument come from a script.](../images/screens/ch11-lesson.png)

In the original a script can be a lesson, an autopilot, a tour through the solar system, or a whole
ship. Its language is Lua, which is small, easy to learn, and made for living inside of other
programs. This chapter gives our program the same language with the same names. At its end the
scripts of the original run here, as they are. One of them flies our Delta-glider.

**In this chapter you will learn:**

- how a script can wait without stopping the world
- how a script gets the world, and how it has to give it back
- how four hundred functions come from Rust to Lua, and what happens to those that are missing
- how to hold a height, and how often one has to look for this
- how to choose between three versions of a language
- what a script must not be able to do

## Waiting

A script says "wait until the altitude is 100 meters". For its author this is one line among others.
For the program it means to stop in the middle of a function, to compute some thousand frames, and
to come back to the same place with everything that the function knew.

![Three frames with one script. The original gives each script a thread and passes the control back and forth. A coroutine does the same without a second thread.](../images/ch11-threads.svg)

The original gives every script a thread of the operating system. A thread can stop anywhere. But
two threads that touch the world at the same time are a disaster, and so two locks pass the control
to the script and back, once in each frame. If a script does not come back within a second when the
program wants to end, its thread is killed.

Lua has something better: *coroutines*. A coroutine is a function that can pause. It calls
`coroutine.yield()`, and whoever has started it goes on. When it is resumed, it continues behind the
`yield`. If you know `async` functions in Rust, you know the idea: they pause at each `.await`.

Every function of the original that waits ends in one that skips a frame. So this is the only one
that has to change:

```lua
{{#include ../../../crates/orbiter-script/src/init.lua:skip}}
```

All others are loops around it. The function `f` is something to do while one waits:

```lua
{{#include ../../../crates/orbiter-script/src/init.lua:wait}}
```

The program keeps the coroutine and resumes it once in each step. What the script does between two
pauses happens at one place in the schedule, before the engines work. If there are several scripts,
they run one after the other, always in the same order. There is no lock, because there is nothing
to protect.

```rust
{{#include ../../../crates/orbiter-script/src/interpreter.rs:step}}
```

A script can also start *jobs* with `proc.bg(f)`. These run beside it, and are coroutines, too. The
autopilots at the end of this chapter are such jobs.

`ch11_terminal` types some lines into a terminal, as a person would do it, and lets a few seconds
pass after each. The number in front is the time of the simulation:

```text
{{#include ../../code/output/ch11_terminal.txt:4:14}}
```

The first call of `count` waits, and `go` comes three seconds later. The second one is a job, and
the line behind it does not wait.

### Where a coroutine cannot pause

A coroutine of Lua 5.1 can only pause while everything between it and the `yield` is written in Lua.
If a function in C is in between, there is a piece on the stack of the machine that nobody can put
aside. `dofile` is such a function, and so is `pcall`, which catches errors. Scripts use both, with
waiting inside. So we have written them again, in Lua. The second one runs its function in a new
coroutine. When this pauses, it pauses as well:

```lua
{{#include ../../../crates/orbiter-script/src/init.lua:catch}}
```

The functions `is_overdue` and `count_resume` belong to the cage for scripts, further down in this
chapter.

What remains are functions that call back, such as `table.sort` with a comparison of your own. A
script that waits in there gets an error, and with a thread it would work:

```text
{{#include ../../code/output/ch11_terminal.txt:27:28}}
```

We have not found anybody who waits while sorting.

## The world on loan

A script reads and changes ships. To do so its functions need the `World`, and Rust has only one
`&mut World` at a time. Nobody can put it into a variable of Lua and keep it there, and that is
good. What would a script do with it after the end of the flight?

So the world is lent. `mlua`, the library that connects Rust with Lua, has a *scope* for this. An
object that is made in a scope is only valid until its end. If somebody has hidden it in a table and
uses it later, they get an error and not a dead pointer:

```rust
{{#include ../../../crates/orbiter-script/src/interpreter.rs:world}}
```

One problem is left. The interpreter is a component of an entity, so it is a part of the world that
it gets. A thing cannot hold what holds it. We take it out for the time of its step, and put it back
afterwards:

```rust
{{#include ../../../crates/orbiter-script/src/scripts.rs:take}}
```

`Interpreter` and `World` both know how to be moved, and no line of this needs `unsafe`. The comment
in the middle is about a real case: a script can delete the ship to which it belongs. Then there is
no place to put the interpreter back, and it ends here.

## Four hundred functions

The interface of the original has 603 functions, 208 of them in the table `oapi` for the simulation
and 276 for a ship. In C++ each one looks like this:

```cpp
int Interpreter::v_get_mass (lua_State *L)
{
    static const char *funcname = "get_mass";
    AssertMtdMinPrmCount(L, 1, funcname);
    VESSEL *v = lua_tovessel_safe(L, 1, funcname);
    lua_pushnumber (L, v->GetMass());
    GetInterpreter(L)->term_echo(L);
    return 1;
}
```

It takes its arguments from a stack, puts its results there, and says how many there are. With all
its comments the interface has more than 20,000 lines.

In Rust the types can do this work. `mlua` has two traits, `FromLua` and `IntoLua`, for values that
come and go, and it knows numbers, texts, lists and tuples already. We add our own, such as a
vector, which in Lua is a table with three names:

```rust
{{#include ../../../crates/orbiter-script/src/values.rs:vector}}
```

A function is then a closure with typed arguments. One helper gives all of them the same good
manners. If something is wrong, it says in which line of the script, in which function and with
which argument:

```rust
{{#include ../../../crates/orbiter-script/src/functions.rs:functions}}
```

What is left is often only a list. These are the clocks:

```rust
{{#include ../../../crates/orbiter-script/src/simulation/time.rs:time}}
```

Reading and writing need no detour. The script has the world, nobody else is working, and what it
writes counts for the rest of the step. This is also why it has its place before the engines: the
levers that it moves are read afterwards.

### Things that a script can hold

`vessel.get_handle('GL-01')` gives a *handle*: something that a script can keep, compare and give
back, but not look into. In the original this is an address in memory. If the ship does not exist
any more, a script that uses the handle can crash the program. Ours is the number of an entity:

```rust
{{#include ../../../crates/orbiter-script/src/values.rs:handle}}
```

An entity has a number for its place and one that says how often the place has been used. So the
handle of a deleted ship never means its successor. It means nothing, and the script gets an error.

### What is not there

We do not have all of the functions. Some belong to pictures that a script draws, others to engines
that appear in flight. `appb_names` counts:

```text
{{#include ../../code/output/appb_names.txt:1:11}}
```

140 of the 208 names in `oapi` are there, one is new, and a ship has some words more, because the
Delta-glider and the Shuttle-A have their own. A missing name is not a mystery. The list with the
reasons is a part of the program:

```text
{{#include ../../code/output/ch11_terminal.txt:15:18}}
```

The first line is a typing error, and Lua's own message. The second one is a function of the
original that needs something we do not have. Whoever has written the script knows what to do. A
test reads the tables in the C++ files and compares: every name of the original must be either in
our tables or in the list. Appendix B shows all of them.

## An autopilot

Now a script of our own. It shall hold a height with the hover engines, and we know from
Volume 2, Chapter 8 how such a thing is made. An acceleration in proportion to what is missing is a *spring*.
One against the speed is a *damper*. Together with the weight:

$$
a = g + k_p\,(h_0 - h) - k_d\,\dot h .
$$

```lua
{{#include ../../code/add-on/Script/hover.lua:hover}}
```

The first function asks all hover engines what they can do at most, and divides by the mass. So the
script works for every ship that has some, and it does not mind that the ship becomes lighter.
`REFFRAME.HORIZON` asks for the speed in a frame whose y axis points up.

`ch11_autopilot` hangs a Delta-glider over the Moon and lets it go up by 20 meters, with
$k_p = 0.25$ and without and with a damper:

```text
{{#include ../../code/output/ch11_autopilot.txt:1:14}}
```

![The height over a minute. With the spring alone the ship swings between 0 and more than 55 meters. With a damper it arrives after 15 seconds and stays.](../images/ch11-hover.svg)

The spring alone never comes to rest. That it swings is no surprise. But a pendulum that begins 20
meters below its middle ends 20 meters above it, at 40 meters, and our ship flies to 55. The reason
is the Moon. At the goal the ship is as fast as it will ever be: $20 \cdot \sqrt{0.25} = 10$ meters
per second. Above the goal the spring wants to pull down. The engines can only push up, and what
they can do for it is to push less. At 6.5 meters above the goal the spring asks for the whole
gravity of the Moon, 1.62 m/s², and the engines are off. More is not to be had. From there the ship
flies like a stone and rises another 27 meters. Then it is 54 meters high.

With $k_d = 2\sqrt{k_p} = 1$ the ship comes to its goal as fast as it can without overshooting. This
is *critical damping*. The engines are never off on the way, and so nobody notices that they cannot
pull.

### How often one has to look

Look at the first experiment again. After 10, 30 and 50 seconds, near the top of each swing, the
height is 54.91, 56.43 and 58.23 meters. The swings grow. A spring does not do this. The script does
it, because it looks once in a step and then the engines do the same until the next look. They
always react to something that is a little old. A pull that comes late gives energy to a swing.

With a damper this does not matter, as long as the step is short. How short? Take the damper alone.
In a step $\Delta t$ it changes the speed by $-k_d\,\dot h\,\Delta t$, so that

$$
\dot h_\text{new} = (1 - k_d\,\Delta t)\,\dot h .
$$

If $k_d\,\Delta t$ is a half, the speed is halved in each step. If it is one, the ship stops at
once. Between one and two it brakes too much and goes backward, a bit slower than before. Beyond two
it goes backward *faster* than before, and that is the end:

$$
k_d\,\Delta t < 2 .
$$

The program lets the ship rise by one meter with longer and longer steps, and looks how far it is
from its goal in the third minute:

```text
{{#include ../../code/output/ch11_autopilot.txt:16:}}
```

The limit is as sharp as the formula says. With 1.9 seconds the ship stands still, with 2.1 it
begins to swing, and with 3 seconds it is 30 meters away. (Where the swings grow, every rounding
error grows with them. So your computer may print other numbers in the last three lines.) That the
spring does not change the limit is not obvious. Exercise 2 is about it.

![The way to the goal with two scripts. The one that looks every half second arrives. The one that looks every 2.1 seconds swings more and more, but at the moments when it looks, almost nothing is missing.](../images/ch11-looks.svg)

This picture is worth a second look. The dots are the moments at which the script looks. At the
beginning of the trouble it sees almost nothing of it: at every look the height is nearly right, and
only the speed is not. Between the looks the ship goes up and down. If an autopilot tells you that
all is well, ask how often it looks.

A frame at normal speed lasts a sixtieth of a second. With a time warp of 100 it lasts 1.7 seconds,
with 1000 it is 17, and no autopilot of this kind survives that. The original has the same problem.
A script can ask for the length of the step with `oapi.get_simstep()`, and slow the time down with
`oapi.set_tacc(10)`. A ship can also say how often it wants to be asked. This is the `LongestStep`
of the last chapter, and we need it again soon.

## Which Lua?

The original uses Lua 5.1, from the year 2006. `mlua` can use this one, *LuaJIT*, which speaks the
same language and translates it into machine code while it runs, or Lua 5.4 from 2020. We tried all
three.

| | Lua 5.1 | LuaJIT 2.1 | Lua 5.4 |
|---|---|---|---|
| 20 million times `math.sin` and some arithmetic | 0.59 s | 0.28 s | 0.54 s |
| 5 million calls of a function in Rust | 0.105 s | 0.083 s | 0.093 s |
| `arg` in functions with any number of arguments | yes | no | no |
| `math.mod`, `string.gfind` | yes | no | no |
| `unpack`, `table.getn`, `setfenv`, `loadstring` | yes | yes | no |
| `6 / 2` prints | `3` | `3` | `3.0` |
| a variable with the name `goto` | yes | yes | no |
| can wait inside of `pcall` | no | yes | yes |
| bits of a handle | 64 | 47 | 64 |

The scripts that come with the original do not decide it. Only one of them uses `arg`, and that is
the one which we have written again. All others would run with each of the three. But we do not only
want these. For many years people have written scripts for 5.1, and nobody will go through them.

The speed does not decide it either. A script that flies a ship makes some dozen calls in each
frame. One call takes 20 nanoseconds, with every version. This is a thousandth of a thousandth of a
frame for each.

So it is Lua 5.1. The strongest argument for the others was the waiting inside of `pcall`, and you
have seen that this costs some fifty lines. LuaJIT has two more arguments against it: our handles
are too long for it, and programs that make machine code while they run need a special permission on
macOS (Chapter 14).

## In a cage

A script comes from the internet and runs on your computer. The original opens the whole library of
Lua for it, with `os.execute` and `os.remove`, and adds a library for folders. A lesson about the
attitude ball could delete your photographs.

A cage needs three walls. The first one is around the files. A script can read everything in the
installation, and nothing else. What it writes goes into a folder of its own, under the same names.
If it reads such a file again, it gets its own version:

```rust
{{#include ../../../crates/orbiter-script/src/cage.rs:cage}}
```

Everything dangerous in the library is replaced by a function that says so. `load` and its relatives
only take text: Lua also has a format for translated programs, which it does not check, and with
which a clever person gets out of every cage.

The second wall is around time. Lua can call a *hook* after a number of instructions. Ours counts
them, and stops a script that works for too long without a pause:

```rust
{{#include ../../../crates/orbiter-script/src/interpreter.rs:patience}}
```

Lua begins to count anew in every coroutine. A script that starts one very short coroutine after the
other would never be noticed. That is why each start, and each time that a coroutine goes on, counts
as a thousand instructions.

To look at the clock would be easier than to count. But then the same script would be stopped on one
computer and not on another. The third wall is a limit for the memory, 64 megabytes, and it is a
line in the constructor. Lua does not count what is in an open file, so a script can only have 16 of
them at once. This is how it looks from inside:

```text
{{#include ../../code/output/ch11_terminal.txt:19:26}}
```

There is a hole in the second wall. Searching for a pattern in a text is one instruction, and with
the right pattern it takes years. Exercise 4 finds one. Such a script stops the program, but it does
not get out.

The cage has a second use. Our simulation is reproducible, and a script must not spoil this.
`math.random` therefore begins with the same number in every flight, unless the script says
something else. The order of the scripts is fixed. What remains are the functions that ask for the
real time. A script that uses them knows what it does.

## A ship that is a script

A class file with `Module = ScriptVessel` and `Script = …` makes a ship whose program is a script.
If the script has functions with certain names, the program calls them: `clbk_setclasscaps` to
describe the ship, `clbk_prestep` in every step, `clbk_consumebufferedkey` for a key. This fits well
with the last chapter. A module there had three functions, one that says what a ship is made of, one
that equips it, and one that writes its lines into a scenario. For a script they are always the same
three, and they ask Lua:

```rust
{{#include ../../../crates/orbiter-script/src/helm.rs:plugin}}
```

There was one difficulty. Our program wants the design of a ship before the ship exists, for example
to show its picture in the Launchpad. The script describes it when it is created, and keeps the
numbers of the engines in its variables. So we run every script twice: once without a world, only to
listen to what it says, and once more when the ship is there. The numbers are the same both times,
because the parts are counted in the order in which the script names them.

A wing is stranger. In the original one hands over a function which says how much lift there is at
an angle and a speed. Our wings are tables (Volume 3, Chapter 3), because tables can be compared,
drawn and used without asking anybody. So we do what engineers do with a wing that they do not
understand. We put it into a wind tunnel:

```rust
{{#include ../../../crates/orbiter-core/src/aerodynamics.rs:tunnel}}
```

It is asked at 361 angles and 24 speeds, and between them the line is straight. For a wing whose
table we know, the tunnel finds the lift again to nine digits.

> [!NOTE]
> **Different from the original.** There the function is asked in every step, and it also gets the
> Reynolds number, which says how thick the air is for this wing. In our tunnel it is always the one
> of a glider that lands. The scripts that we know do not use it.

### Four rotors

![The Quadcopter hovers in front of the Vehicle Assembly Building. In the terminal at the left, somebody has typed the height and the heading.](../images/screens/ch11-terminal.png)

The original has a small helicopter with four rotors. There it is a program in C++, with some
functions for scripts. We have turned this around. Here the whole ship is a script of 222 lines, and
it is a good example of what a script can be.

It has no engines, as far as the simulator knows. In every step the script computes the force of
each rotor from the density of the air, and pushes. Two rotors turn to the left and two to the
right. If all are equally fast, nothing turns the ship. To turn the nose, one pair becomes faster
and the other one slower, so that the lift stays the same. In the last chapter the four paddles of
the sail did the same thing.

```lua
{{#include ../../../crates/orbiter-script/ships/Quadcopter.lua:rotors}}
```

To fly forward it has to lean forward. So one loop sits inside another. The outer one looks at the
speed and decides how far to lean. The inner one looks at the angle and decides how much the rotors
at the front and at the back have to do. An inner loop must be much faster than the outer one, and
this one is very fast: the ship has a mass of two kilograms, and a small difference between the
rotors turns it within an instant. Its $k_d$ is about 38 per second. Our formula says that it has to
be asked at least every $2/38 = 0.05$ seconds. With a frame of a thirtieth of a second it flies.
With a time warp of 10 it would turn over at once. So it says `LongestStep(0.02)`, and it flies with
every warp.

The script also has functions that do not begin with `clbk_`. These become words of the ship:

```lua
{{#include ../../../crates/orbiter-script/ships/Quadcopter.lua:words}}
```

Now everybody can say `v:set_alt(50)`, in a terminal or in another script. Each script has a Lua of
its own, and a table of one means nothing to the other. So such a call packs its arguments into
values of Rust, goes through the world, and is unpacked on the other side.

## The autopilot of the Delta-glider

In Chapter 2 one instrument on the panel of the Delta-glider had nobody behind it: the autopilot for
the atmosphere, with its three numbers. The reason was that its program is a script. The file is
`Script/DG/aap.lua`, and the instrument only types into a terminal that nobody sees. If you set the
altitude to 3000 meters and press the button beside it, the ship writes `aap.alt(3000)`.

We can do the same now. The panel changes a component, and a system types what is new:

```rust
{{#include ../../../crates/orbiter-script/src/air_pilot.rs:hire}}
```

And the script flies. `ch11_glider` starts at 3000 meters and asks for 5000 meters and 250 m/s.
After 200 seconds it asks for the heading 180:

```text
{{#include ../../code/output/ch11_glider.txt:1:22}}
```

This is the best test for the whole chapter. A script that somebody wrote for another program, with
the lift, the rudders and the engines of that program in mind, holds our altitude to a meter in
straight flight, and our speed to ten centimeters per second. If one sign in Volume 3 were wrong, it
would crash.

It also shows its character. Near the altitude it climbs with a slope in proportion to what is
missing, one degree for each 100 meters. The gap shrinks by the same factor in equal times, from
1290 to 597 to 261 meters. In the turn it banks by at most $0.3\pi$, or 54°. On the new course it
never comes quite to rest, and rocks by ten degrees to the left and to the right. A comment in the
script says that its damping "should really depend on atmospheric density". There is work left for
whoever wants it, and no compiler is necessary for this.

![The Delta-glider climbs over Florida on autopilot. The instrument at the left shows 3000 meters and 250 meters per second. The terminal shows what it has typed, and what the script has answered.](../images/screens/ch11-autopilot.png)

## The terminal

The window *Terminal* is in the list of the window *Functions* (`Ctrl`+`F4`). Each script has a tab
there, with everything it has written, and one can type into it. A line that you type is a script of
its own. It begins when the one before has ended, and also while the time stands still.

Some things a script cannot do by itself. It wants to move the camera, press a key, ask the pilot
something or save the flight. The crate `orbiter-script` knows no window, just as `orbiter-sim`
knows none. So it writes down what it wants:

```rust
{{#include ../../../crates/orbiter-script/src/requests.rs:request}}
```

The app reads the list once in a frame. For a question it has the window of Chapter 7, which waits
for the answer. In a flight without a window (Chapter 6) there is somebody else who reads it. This
one saves flights and prints notices, and for a camera it has no use. The same script runs in both.

## In Orbiter

`Interpreter.cpp` has the functions for the simulation, `lua_vessel_mtd.cpp` those for a ship, and
`oapi_init.lua` the part that is written in Lua. `LuaInline.cpp` runs scripts for others. The
console is a plugin, and so is a multifunction display with a terminal. We have only the window.
`ScriptMFD`, with which an instrument can be a script, is not here either.

Two scripts in `Script/Tests` call almost all functions and compare the results. We found them late
and were glad about them: they are 770 lines of questions with the right answers, and nobody has to
trust our reading of the documentation.

## At work

- `cargo run --release -- --scenario "Quadcopter/Quadcopter at KSC"`, then *Functions*, *Terminal*:
  `v = vessel.get_focusinterface()`, `v:set_alt(50)`, `v:set_course(90, 10)`.
- `--add-on volume-4/code/add-on --script hover` starts our own script with a scenario of your
  choice. Take one in which a ship with hover engines stands on the Moon.
- *Delta-glider/Atmospheric autopilot* is a tour with this autopilot. Where it speaks of a terminal
  in a multifunction display, use the window.

A script of your own belongs in the folder `Script` of an add-on (Chapter 10). It is found there
like every other file.

## How we know

- `nothing_is_forgotten` reads the tables of the C++ files. Every name is in our tables or in the
  list of what is missing.
- `the_test_of_the_general_functions_passes` runs the original's `GeneralApiTest.lua` without a
  change. One of its lines demands that a certain text, compressed, has 30 bytes. With our first
  library for this it had 42, so we took another one.
- `the_test_of_the_ship_functions_passes` runs `VesselApiTest.lua`, with one word changed. The test
  demands a mistake of the original. A foot of a ship has two coefficients of friction. A function
  copies them from one structure into another, and the first structure has a field more. So a script
  finds the first coefficient under the name of the second one, and somebody has written the test
  after the result. Our script gets the right names.
- `all_others_run_without_a_mistake` flies all twelve other scenarios of the original that start a
  script, for an hour each or until the script ends.
- `the_ship_in_lua_is_the_ship_in_rust`: the original has its Shuttle-PB twice, in C++ and in Lua.
  We have the one as a translation to Rust and run the other. Engines, tanks, meshes and hinges are
  the same. The elevator is not: its lift is 0.7 in C++ and 0.5 in Lua. Whoever changed the one has
  forgotten the other.
- `the_autopilot_on_the_panel_is_a_script_of_the_original` takes off from the runway at the Kennedy
  Space Center, with nobody at the stick.

## What it leaves out

- **Drawing.** A script cannot make panels, instruments, pictures or meshes of its own. These are
  most of the names that are missing. Our instruments are lists (Chapter 2), and a script that hands
  over such a list would be a better way than one that paints.
- **Changing a ship in flight.** Engines, tanks and wings are described at the beginning.
- **Sounds.** The 20 functions of XRSound are missing, although we have what they need (Chapter 9).
- **Instruments that are scripts**, the ScriptMFD of the original.
- **Patterns** in the second wall of the cage.

## Summary

- A coroutine lets a script wait. The world goes on, and there is only one thread.
- The world is lent for one step. The types see to it that it comes back.
- Traits translate the values, and a list with reasons replaces what is missing.
- A height needs a spring and a damper. Engines that cannot pull make every swing longer.
- A loop that looks every $\Delta t$ seconds is stable for $k_d\,\Delta t < 2$.
- Take the version of a language that people have written for.
- A cage has walls around files, time and memory. Count instructions and not seconds.
- The best tests of an interface are the programs that were written for it.

## Exercises

1. **Warp.** A computer shows 60 frames per second. At which time warp does `hover` fail with
   $k_d = 1$? Change the script so that it slows the time down before this happens.
   *Hint:* `oapi.get_simstep()` is the length of the step, and it is not the same in every frame.
2. **The spring counts as well.** Show that a spring and a damper together are stable for
   $k_p\,\Delta t < 2 k_d$ and $k_d\,\Delta t < 2$. Which of them is broken first with critical
   damping?
   *Hint:* in a step with constant acceleration the height changes by
   $\dot h\,\Delta t + a\,\Delta t^2/2$. Look for solutions that are multiplied by a number $z$ in
   each step.
3. **A long way.** Let `hover` go up by 1000 meters on the Moon. What goes wrong? Limit the speed to
   20 m/s. How early does the ship have to begin to brake?
   *Hint:* the Quadcopter has a function `wanted_climb`. On the way up, a ship with hover engines
   has only one brake.
4. **The hole in the wall.** `string.find(('a'):rep(n), ('a*'):rep(k) .. 'b')` looks for something
   that is not there. In how many ways can Lua try it? How many are there for $n = 30$ and $k = 10$?
   *Hint:* it has to divide $n$ letters among $k$ stars, and some letters may be left over.
5. **Two at once.** Write a script that lets two Quadcopters fly side by side over the runway, 5
   meters from each other.
   *Hint:* `vessel.get_interface` with the name of a ship gives you each of them, and `get_equpos`
   tells where it is.
