# Chapter 5 · Time and Time Warp

A flight to the Moon takes three days, and on most of that time nothing happens. Real astronauts
sleep, eat and look out of the window. You can press a key. **Time warp** makes the simulated time
run faster than the time on your wrist, up to 100,000 times.

It is the most useful thing in the simulator, and the easiest way to spoil a flight.

## The clock

The box in the upper right corner of the screen always shows the time.

![A drawing of the box in the upper right corner, enlarged.](../images/ch05-clock.svg)

- **Date and time** in **universal time**, UT. It is the time of Greenwich without daylight saving,
  the same for all ships and all planets.
- **MJD**, the Modified Julian Date. It is a plain count of days, begun on 17 November 1858, so that
  astronomers need no calendar to calculate with. `52006.7485` is day 52,006, and 0.7485 of it are
  over, which is a little before six in the evening. You meet the number in scenario files and in
  tables of launch dates.
- **Sim**, the seconds since the simulation began. It counts simulated seconds, not yours.
- **The sign with two triangles** and the warp behind it, here `10x`. In a pause it is replaced by
  two yellow bars and the word *Pause*. Today's program writes the words without the signs.

## Faster and slower

| Key | What it does |
|---|---|
| `T` | ten times faster |
| `R` | ten times slower |
| `Ctrl`+`P` | pause, and go on |
| `Ctrl`+`F2` | the window for the time |

`T` and `R` go through the steps 0.1, 1, 10, 100, 1,000, 10,000 and 100,000. The step `0.1x` is slow
motion, good for docking and for watching a landing. While the simulation is paused, `T` and `R` do
nothing.

The window has a button for each step up to 10,000, and a slider for everything in between.

In a **pause** the world stands still, but you do not. You can move the camera, open dialogs, save,
and read this manual. What you cannot do is fly: engines, thrusters and autopilots wait for the
clock.

## How much warp for what

![How long you wait for a revolution around the Earth, a flight to the Moon and a flight to Mars, at each time warp.](../images/ch05-waiting.svg)

Read the figure like this: a flight to the Moon takes three days. At `100x` you wait for three
quarters of an hour, at `1,000x` for four minutes, and at `10,000x` for half a minute.

| Situation | Warp |
|---|---|
| Launch, landing, docking, any burn | `1x` |
| Waiting for a point on the orbit that is minutes away | `10x` |
| Half a revolution around the Earth | `100x` |
| The way to the Moon | `1,000x`, less near both ends |
| Between the planets | `10,000x` to `100,000x` |

> [!TIP]
> Slow down early. Go from `1,000x` to `100x` when there are five minutes left, and to `10x` for the
> last one. Pressing `R` three times in a hurry is how people fly past their burn. If it has
> happened, do not chase it. In an orbit the same point comes again.

## Why engines and warp do not go together

Your hands do not get faster. Between the moment in which you see that the speed is right and the
moment in which the engine stops lies a quarter of a second. At `100x` that is 25 seconds of thrust.

![The same burn, stopped a quarter of a second late at different time warps; at 100x the orbit has nothing to do with the plan.](../images/ch05-late.svg)

The figure shows a Delta-glider with full tanks that wants to raise the highest point of its orbit
from 300 to 657 kilometers, for which it needs 100 meters per second. Stopped late at normal speed,
the error is small. At `100x` the ship is 327 meters per second too fast, and its highest point is
about 2,000 kilometers up.

The throttle is no help, because it runs on simulated time as well: a key that moves it by a fifth
per second moves it from zero to full in one blink at `10x`.

There are exceptions. Long burns of ships with weak engines are flown at `10x`, with a plan for the
end: reduce to `1x` well before. Autopilots work at moderate warp, but they too can act only once
per picture. At high warp a program needs several pictures to find its direction, and in the
original it begins to tremble. That is the next section.

## What the computer does

The program does not calculate a smooth curve. It moves everything forward in **steps**, one for
each picture on the screen, about 60 in a second. At normal speed a step is a sixtieth of a second
long. With time warp the steps become longer, not more numerous.

![Where a ship in low orbit is, picture by picture: at 100,000x it makes only three steps per revolution.](../images/ch05-steps.svg)

At `1,000x` a ship in low orbit is moved by 17 seconds at once, and that is no problem for the
mathematics. At `100,000x` a step is 28 minutes, almost a third of a revolution. If your computer is
slow and shows only ten pictures per second, it is almost two revolutions, and a plain calculation
would be wrong by hundreds of kilometers after ten days.

The simulator notices this. When the steps get too long, it treats the orbit as the perfect ellipse
that it almost is, and moves the ship along it like a bead on a wire. The orbit is safe then. The
price: small influences are left out. The pull of the Moon and the Sun hardly matters to a satellite
in a low orbit: after ten days it is one kilometer beside its place. The flattened Earth is a
different matter. It turns the plane of such an orbit by several degrees per day, and at `10,000x`
and more this does not happen. If you have switched on *Planets pull as they are* (Chapter 4),
stay at `1,000x` or below, where nothing is left out. Volume 1, Chapter 18 explains the trick and
measures its errors.

Three situations are **not** safe at high warp:

1. **In air.** The forces are strong and change quickly. A ship that glides happily at `1x` may
   shake itself to pieces at `100x`. Use `10x` at most, in calm flight.
2. **Close to something.** At `1,000x` a ship moves by 130 kilometers from one picture to the next.
   It can pass through a station without touching it.
3. **While an engine or a thruster runs**, for the reason above.

> [!WARNING]
> Before you raise the warp, make sure that the ship does not turn and that no engine runs. Press
> `Numpad 5`, then `Numpad *`. An orbit whose lowest point lies in the air ends quickly at `1,000x`;
> look at the lowest altitude in the Orbit MFD first (Chapter 15).

## Choosing the date

The date is part of the scenario (Chapter 4). During a flight you can jump to another one. The bar
at the bottom goes back and forward by a year, a month, a day or an hour, and `now` returns to this
moment. On the command line, `--date 2026-08-12T17:46` starts at a date of your choice, in universal
time.

`Ctrl`+`F2` opens the window for the time. It shows the date in five ways, and has a field for a new
one: `2026-12-31 18:00`, or an MJD.

![The window for the time.](../images/screens/ch05-time.png)

Where are the ships after such a jump? A ship on the ground turns with its planet. For the others,
two lists let you choose:

| Choice | What the ship does |
|---|---|
| *move along their orbit* | It is where it would be if it had flown on without engines. This is what you want nearly always. |
| *stay beside their planet* | From its planet and among the stars it looks as before. The planet has turned below it. |
| *turn with the ground* | It stays over the same place. |
| *disappear* | It is gone. |

The second list is for ships whose orbit leads through the ground, because they have just started or
are about to land. They turn with the ground if you do not choose something else.

> [!TIP]
> A jump knows only the perfect ellipse. With *Planets pull as they are* switched on, the
> plane of a low orbit turns by several degrees per day, and a jump leaves this out. Jump first, and
> plan afterward.

The planets are right to within a tiny part of their distance for dates between about 1000 and 3000.
You can watch eclipses of the past and of the future with it.

Real clocks have an irregularity. Because the Earth does not turn quite evenly, a second was
inserted into universal time now and then, 27 times between 1972 and 2016. The planets know nothing
of that, and neither do the dates in scenario files. They are ahead of the clock on your wall, by 57
seconds in 1990 and by 69 seconds today. This matters only if you compare the simulator with the
real sky, for example the minute of an eclipse. Our eclipses are right to about 40 seconds, because
the simulator shows every body where it is, and not where it was when its light left
(Volume 1, Chapter 23). The number will not change any more, because leap seconds end in 2027.
Volume 1, Chapter 3 tells this story and has the table.

## In short

- `T` faster, `R` slower, `Ctrl`+`P` pause.
- Stop turning, stop engines, then warp.
- Slow down before anything happens, not when it happens.
- Save with `Ctrl`+`S` first. Time runs only forward.
