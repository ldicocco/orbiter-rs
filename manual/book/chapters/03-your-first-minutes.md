# Chapter 3 · Your First Minutes

> [!NOTE]
> **Status.** The first half of this chapter works today: a view of the Earth, the Moon and the Sun
> that you control with the mouse. The second half, a first flight around the Space Station, is
> planned for milestone M3.

## Today: a look at the Earth

Start the program as in Chapter 2, with `cargo run --release` in its folder. A window opens.

![A screenshot of today's program: the Earth in sunlight with its thin shell of air, and the Moon as a small gray dot at the upper left.](../images/screens/ch03-first-light.png)

The large ball is the Earth. It is painted in one blue color, because the pictures of its surface
come later, but the **light** on it is computed: the bright side faces the Sun, and the thin bright
rim is the atmosphere, 100 kilometers high, lit from behind the edge. The small gray dot is the
Moon. Everything has its true size and its true distance.

There are two things to do.

![Dragging moves the camera around the Earth, and scrolling changes its distance.](../images/ch03-dragging.svg)

1. Hold the **left mouse button** and move the mouse. The camera moves around the Earth and always
   looks at its center. Up and down it stops just before the poles.
2. Turn the **wheel**, or slide two fingers over the trackpad. The distance changes, from 1.05 to
   100 Earth radii, counted from the center. The program starts at 3.2.

To end the program, close its window. No key does anything yet.

### Five things to look for

1. **The edge of the night.** Move around until the dark side comes toward you. The border between
   day and night is not sharp. Air scatters sunlight around the corner, and that is dusk.
2. **The blue ring.** Go to the night side, with the Sun behind the Earth. The atmosphere shines as a
   thin ring. It really is that thin: if the Earth were an apple, the air would be its skin.
3. **The ground.** Scroll in as far as it goes. At 1.05 radii you are 320 kilometers high, a little
   lower than the Space Station. The horizon is a gentle curve. That is what low orbits look like;
   the marble that you know from photographs was seen from much farther away.
4. **The Moon.** Scroll out as far as you can and look for it. It moves against the Earth as you turn,
   but it hardly grows, because it is so far away.
5. **The Sun.** Turn until it appears next to the Earth. It is half a degree wide, as in the sky at
   home.

### Why everything is so small and so far

![Earth and Moon at their true sizes and distance, with the range of today's camera.](../images/ch03-true-scale.svg)

Pictures in books put the Moon right next to the Earth, because otherwise the page would be empty.
It *is* empty. Sixty Earth radii of nothing lie between the two. This emptiness is the
reason for much of what follows in this manual. You cannot steer by eye toward something that is a
dot, so there are instruments, and you do not want to wait for days, so there is time warp.

Nothing moves today. The program has no clock yet: the Earth does not turn, and the Moon stands
still. That changes with milestone M2.

## Planned: your first flight

This tour takes a quarter of an hour. You will not go anywhere in particular, but you will have
touched everything once. The keys are those of the original Orbiter, so you can try it there today.

**1. Take a seat.** On the launchpad, open the folder *Delta-glider*, choose *Docked at ISS*, and press
*Launch* (Chapter 4). You sit in a Delta-glider that is docked to the International Space Station.
Both fly around the Earth at 7.7 kilometers per second, and yet nothing seems to move.

**2. Look around.** Hold the **right** mouse button and move the mouse: that turns your head. Press
`F1` and you are outside. The right button now moves the camera around the ship, and the wheel
changes the distance. `F1` again brings you back to your seat (Chapter 6).

**3. Change the cockpit.** Press `F8` a few times. The same ship has up to three cockpits: a simple
one with only the instruments, a flat panel, and a room in which you can turn around (Chapter 7).

**4. Make time run.** Press `T`: time runs ten times faster, and once more, a hundred times. The
Earth rolls by under you, and night falls. A revolution takes 92 minutes, now less than one. Press `R`
twice to return to normal (Chapter 5).

**5. Undock.** Press `Ctrl`+`D`. Springs push the two apart at 20 centimeters per second. Watch
patiently from outside. Nothing holds you now.

**6. Move back.** Press `Numpad /` until the display of the thrusters says `LIN`. Now the small
thrusters move the ship instead of turning it. Hold `Numpad 9` for three seconds. You drift
backward, and you go on drifting after you let go of the key.

**7. Turn.** Press `Numpad /` again, for `ROT`. Touch `Numpad 1` for a moment. The nose begins to
turn to the left, and it does not stop.

**8. Stop turning.** Press `Numpad 5`. The first autopilot fires thrusters against the rotation and
switches itself off when the ship is still. Remember this key. It is the one that you will need
most often.

**9. Let the ship aim.** Press the key `[`. The ship turns until its nose points in the direction in
which it flies, and stays like that all the way around the Earth (Chapter 11). Press the key again
to switch the autopilot off.

**10. Keep it.** Press `Ctrl`+`S`. This moment is saved and waits on the launchpad, in the folder
*Quicksave*. `Ctrl`+`Q` ends the flight.

![Ten keys that get you through the first flights; Num stands for the numeric keypad.](../images/ch03-ten-keys.svg)

### What you have just learned

You have undocked from a station, moved and turned a ship, and seen the two facts that make space
different: **motion goes on by itself**, and **turning the nose does not change the path**. In step 7
the ship turned away from the station, but it went on drifting in the old direction, sideways.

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
