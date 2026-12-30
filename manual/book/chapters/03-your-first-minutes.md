# Chapter 3 · Your First Minutes

## A look around the solar system

Start the program as in Chapter 2: with its icon if you have a package, or else with
`cargo run --release` in its folder. A window opens with a list of flights. Click *The planets,
without a ship*, and then the button *Launch*.

![A screenshot of the program: the Earth in sunlight, with the Moon, Mars and Jupiter as names in the sky behind it.](../images/screens/ch03-solar-system.png)

The large ball is the Earth, as it is lit by the Sun at this moment. In the picture it has the real
maps of Chapter 2; without them its continents are painted in a few colors. The planets around it
stand where they really are.

- **Upper left:** what the camera looks at, how it follows, its field of view, and its distance.
- **Upper right:** the date and the time in Greenwich, and the seconds since the start.
- **Left:** a list of everything to which you can go. The moons of a planet appear when you are
  there.
- **Bottom:** the bar for the time, and three switches for orbits, names and lines in the sky.

A small ring with a name means: here is something that is too small to see. The lines are orbits. A
line is brightest where the planet has just been.

| You want to | Do this |
|---|---|
| look from another side | hold the left mouse button and move |
| go closer or away | turn the wheel, or slide two fingers over the trackpad; `PgDn` and `PgUp` |
| go to another body | click its name in the list, or its ring in the sky |
| make the time run faster or slower | `T` and `R`, or `>>` and `<<` |
| stop the time | `Ctrl`+`P`, or the button with two bars |
| jump to another date | `-` and `+` beside *year*, *month*, *day* and *hour*; *now* brings you back |
| zoom | `Z` and `X` |
| see the constellations | `F9`, or *sky* |

![Dragging moves the camera around the planet, and scrolling changes its distance.](../images/ch03-dragging.svg)

`Ctrl`+`Q` brings you back to the list. To end the program, press *Quit* there or close the window.

### Five trips

1. **A day in nine seconds.** Look at the Earth and press `T` until the box in the upper right
   corner says `10000x`. Watch the border between day and night. It hardly moves, and the Earth
   turns under it.
2. **The Moon.** Click *Moon* in the list. The camera flies there in three seconds. Turn until the
   Earth appears in the background, small and blue.
3. **Jupiter.** Click *Jupiter*, turn the wheel until you see the orbits of its four large moons,
   and set the time to `10000x`. Io needs 15 seconds for one revolution, and Ganymede a minute.
4. **Saturn.** Look at its rings from above. The planet throws a sharp shadow over them.
5. **An eclipse.** End the program and start it with a date. With such an option it leaves out the
   list. (Appendix C says what to type if you have a package.)

```sh
cargo run --release -- --look-at Earth --date 2026-08-12T17:30
```

The dark spot near the upper edge of the Earth is the shadow of the Moon. Press `T` twice and watch
it cross the sea between Greenland and Spain.

![Jupiter with the orbits of its moons. Io and Ganymede are too small to see from here, so they have a ring and a name.](../images/screens/ch03-jupiter.png)

### Without the original's files

If you have skipped the third step of Chapter 2, the program opens the page *Files*. Press *Show the
Earth and the Moon* there, and it looks like this:

![A screenshot of the program without the original's files: the Earth in sunlight with its thin shell of air, and the Moon as a small gray dot at the upper left.](../images/screens/ch03-first-light.png)

You can drag and scroll, and `Esc` brings you back. That is all. But nothing hides the air here. The
bright rim is the atmosphere, 100 kilometers high, and if the Earth were an apple, it would be the
skin.

### Why everything is so small and so far

![Earth and Moon at their true sizes and distance, with the camera's first place.](../images/ch03-true-scale.svg)

Pictures in books put the Moon right next to the Earth, because otherwise the page would be empty.
It *is* empty. Sixty Earth radii of nothing lie between the two. This emptiness is the reason for
much of what follows in this manual. You cannot steer by eye toward something that is a dot, so
there are instruments, and you do not want to wait for days, so there is time warp.

## Your first flight

This tour takes a quarter of an hour. You will not go anywhere in particular, but you will have
touched everything once. The keys are those of the original Orbiter, so it works there, too. If your
keyboard has no numeric keypad, hold the space bar: then `7` to `9`, `U`, `I`, `O`, `J`, `K` and `L`
are its nine digits, and the key `/` beside the right `Shift` is `Numpad /` (Chapter 10).

**1. Take a seat.** In the list of flights, open the folder *Delta-glider*, click *Docked at ISS*,
and press *Launch*. You can also type `docked at iss` into the field above the list and press
`Enter`.

You sit in a Delta-glider that is docked to the International Space Station. Both fly around the
Earth at 7.7 kilometers per second, and yet nothing seems to move.

![A screenshot of the first second: the station fills the window, the left display says DOCKED, and the right one shows the orbit.](../images/screens/ch03-docked.png)

**2. Look around.** Hold the **right** mouse button and move the mouse: that turns your head. Press
`F1` and you are outside. The right button now moves the camera around the ship, and the wheel
changes the distance. `F1` again brings you back to your seat (Chapter 6).

**3. Look at the instruments.** Green lines and numbers lie over the view ahead: the head-up
display. In the lower corners are two screens, and above the right one a box says how high and how
fast you are, and what your engines do. In a Delta-glider, `F8` changes to a panel with switches and
gauges, once more to a cockpit in which you can look around, and then back to this view (Chapter 7).

**4. Make time run.** Press `T`: time runs ten times faster, and once more, a hundred times. The
Earth rolls by under you, and night falls. A revolution takes 92 minutes, now less than one. Press
`R` twice to return to normal (Chapter 5).

**5. Undock.** Press `Ctrl`+`D`. Springs push the two apart at 20 centimeters per second. Watch
patiently from outside. Nothing holds you now.

**6. Move back.** Press `Numpad /`, until the box with your ship says `Thrusters move`. Now the
small thrusters move the ship instead of turning it. Hold `Numpad 9` for three seconds. You drift
backward, and you go on drifting after you let go of the key.

**7. Turn.** Press `Numpad /` again, for `Thrusters turn`. Touch `Numpad 1` for a moment. The nose
begins to turn to the left, and it does not stop.

**8. Stop turning.** Press `Numpad 5`. The first autopilot fires thrusters against the rotation and
switches itself off when the ship is still. Remember this key. It is the one that you will need most
often.

**9. Let the ship aim.** Press the key `[`. The ship turns until its nose points in the direction in
which it flies, and stays like that all the way around the Earth (Chapter 11). Press the key again
to switch the autopilot off.

**10. Leave.** Press `Ctrl`+`Q`, and the flight is over. The program has saved its last moment: the
first line of the list is now *Continue the last flight*. If you want to keep a moment during the
flight, press `Ctrl`+`S` (Chapter 4).

![Ten keys that get you through the first flights; Num stands for the numeric keypad.](../images/ch03-ten-keys.svg)

### What you have just learned

You have undocked from a station, moved and turned a ship, and seen the two facts that make space
different: **motion goes on by itself**, and **turning the nose does not change the path**. In step
7 the ship turned away from the station, but it went on drifting in the old direction, sideways.

If you waited long enough after step 6, you also saw something odd. The station did not stay where
it should. It wandered off in a curve. You had not made a mistake. Two ships that fly on slightly
different orbits do that, and Chapter 23 makes use of it.

## Where to go from here

- To sit with a map of the controls: Chapters 9 and 10.
- To leave this orbit for a higher one: Chapter 22.
- To dock again: Chapter 23. Give it several tries.
- To start from the ground: Chapters 12 and 21.

> [!TIP]
> Do not begin with docking. Everybody wants to, because the station is right there, and it is the
> hardest thing of all in the first week. Fly around, get lost, come back. Nothing can break as long
> as you do not turn on *Damage* in the options.
