# Chapter 8 · Recording a Flight

> [!NOTE]
> **Sketch.** This chapter is planned, not written.
> *Builds on:* Chapter 7; Volume 1, Chapter 17; Volume 2, Chapter 1. *Orbiter:*
> `Src/Orbiter/FlightRecorder.cpp`, `DlgRecorder.cpp`. *Programs:* `ch08_recorder`.

You have landed on the runway after a perfect approach, and nobody was watching. The flight
recorder was. It writes down where the ship was, how it was turned and what its engines did,
and later the simulator plays it like a film in which you can move the camera. Orbiter's
tutorials are such films: a flight to the Moon with notes that appear at the right moment.

**In this chapter you will learn:**

- how many points describe a path, and which
- how good a curve between two points can be
- how to interpolate a rotation
- the difference between recording what happened and recording what was done

## States or inputs?

![Two ways to record a flight. The original writes down the states. Writing down the inputs needs a simulation that repeats itself exactly.](../images/ch08-two-ways.svg)

One can record the *inputs*: this key at this moment. The file is tiny. But to see second 3000,
the program must compute 2999 seconds, and if any formula changes in the next version, the ship
lands beside the runway. One can record the *states* instead. That needs space, but no physics
at all, and the film stays the same forever. The original does this, and so do we.

Recorded inputs are still useful, for tests. A flight that a test repeats must come to the same
end. With a fixed step (Volume 1, Chapter 17), ours do.

## When to write a point

In a straight line two points are enough. In a turn they are not. The original writes a new
position when two seconds have passed, or when the direction of flight has changed by about six
degrees:

$$
\cos\angle(\mathbf{v},\ \mathbf{v}_\text{last}) < 0.995 .
$$

![Positions that the rules of the original pick from a flight with a turn.](../images/ch08-samples.svg)

Attitudes and engine levels have rules of their own. Each quantity is written when *it* changes.

## What is between the points

Each point has a position *and* a velocity. Two positions and two velocities determine a
polynomial of third degree, the *Hermite* polynomial. With $s = (t-t_0)/h$ from 0 to 1,

$$
\mathbf{r}(s) = (1+2s)(1-s)^2\thinspace \mathbf{r}_0 + s(1-s)^2 h\thinspace \mathbf{v}_0 +
s^2(3-2s)\thinspace \mathbf{r}_1 - s^2(1-s) h\thinspace \mathbf{v}_1 .
$$

Its error on a circle of radius $r$ is at most $r\thinspace (nh)^4/384$, where $n$ is the angular speed.

![The greatest error between two samples in the orbit of the ISS. Points every four seconds are exact to a hundredth of a millimeter with a cubic, and to 17 meters with a straight line.](../images/ch08-interpolation.svg)

Because the error grows with the fourth power, half as many points cost a factor of 16. The
figure says that one point per minute would do, with an error below half a meter. This is worth
knowing for long flights.

Rotations are quaternions, and the shortest way between two of them is *slerp*. It turns at a
constant rate, so the rate jumps at each point. The chapter shows how to see this jump, and
how small it has to be for the eye.

## More than a path

The file also has events: gear down, docked, a stage dropped, a note on the screen, a new camera.
They are the commands of Chapter 7 with a time, so the recorder needs no code of its own for
them. An event that a ship defines itself is written with a name and a value.

## In Orbiter

A flight is a folder: `system.dat` for warp, camera and notes, and for each ship three text
files, `.pos`, `.att` and `.atc`. We read them: the original comes with a dozen flights, and its
users have published more. Our
own format is the same idea in one file.

During playback the physics of the recorded ships is off. Two comments in the source are worth
a look: one says that the angular velocity from two attitudes "may need more thought", another,
at the velocity in the equatorial frame, "Needs to be fixed!". The chapter will look at both.

## At work

`ch08_recorder` records an orbit with different rules and prints the size and the greatest
error.

## Open questions

- In the original you can end a film at any moment and fly on from there. The files know
  everything about the ship except how much fuel it has left. Should ours write it down?
- Video: the original writes single pictures in a sequence. Is that enough, with free programs
  that make a film from them?
