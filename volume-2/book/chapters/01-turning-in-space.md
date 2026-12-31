# Chapter 1 · Turning in Space

Hold a book in front of you, as if you were reading it. Turn its top away from you by a quarter,
then turn the book to the left by a quarter, about its own spine. Put it back and do the same two
turns in the other order. The book ends up in two different positions.

Steps to the right and steps forward can be added in any order. Turns cannot, and that is why the
attitude of a ship is a harder subject than its place. You cannot just give a ship three more
numbers and add something to them in every frame. People have tried, and their ships went wild
whenever the nose pointed straight up.

This chapter finds a good memory for an attitude and a rule for how it changes. The next one
explains what makes it change.

**In this chapter you will learn:**

- how three axes describe where a ship points
- which signs the original uses, and why they feel right to a pilot
- why three angles are a good display and a bad memory
- how a quaternion follows an angular velocity, step by step
- how large the error of the original's step is, and what we do about it

## Three axes and their signs

Every ship has a frame of its own, with the center of mass as its origin. The $x$ axis points to
the right, $y$ up and $z$ forward. This frame is nailed to the ship. If the ship turns, the axes
turn, and the coordinates of the cockpit window stay what they are.

The **attitude** answers one question: a direction has these coordinates in the ship's frame; what
are they for everybody else? In Volume 1, Chapter 2 this was a rotation matrix $R$,

$$
\mathbf{r}_\text{global} = R\thinspace \mathbf{r}_\text{ship}.
$$

Let it act on the three axes themselves, and you see what its nine numbers are. The first column of
$R$ is the ship's right side, the second its up, the third its nose, all three seen from outside.
There is nothing else in it.

![The axes of a ship and the sense of a positive turn about each of them.](../images/ch01-axes.svg)

A ship that turns has an **angular velocity** $\mathbf{w}$. Its direction is the axis of the turn at
this moment, and its length says how many radians per second. We measure it in the ship's frame,
because everything that matters to a pilot is there: the thrusters are nailed to the ship, too. So
$w_x$ is the rate of pitch, $w_y$ that of yaw and $w_z$ that of bank.

Which sense is positive? The original's choice is in the figure. A positive $w_x$ lifts the nose, a
positive $w_y$ takes it to the left, and a positive $w_z$ lowers the right wing. If you point your
right thumb along the axis, your fingers show the sense. This is the rule that you know from school,
and it is a small miracle that it holds here, because the frame is left-handed. Volume 1, Chapter 2
told the story: the original changes the signs in the formulas for turns, and the left hand changes
them back.

There is a price, and it is due whenever a cross product meets a turn. In a textbook, a point at
$\mathbf{r}$ of a turning body moves with $\mathbf{w}\times\mathbf{r}$. In the original, it is
$\mathbf{r}\times\mathbf{w}$. Try it with the nose: $\mathbf{r}$ points along $z$, and a positive
$w_x$ should lift it. The component formula gives $\mathbf{z}\times\mathbf{x} = \mathbf{y}$, which
is up.

## Order matters

![The same two turns in different order. Each turn is about an axis of the ship itself.](../images/ch01-order.svg)

The figure is the book from the beginning, as a ShuttlePB. In the upper row, the nose goes up, and
then the ship turns left. But its left is not what it was before the first turn.

In a product of turns, this is a question of sides. Let $q$ be the attitude of the ship and $t$
a small turn.

- $q\thinspace t$ first does $t$ and then $q$. So $t$ happens in the ship's own frame: it is a turn
  about **an axis of the ship**. This is what thrusters do.
- $t\thinspace q$ first does $q$, and then turns the result about **an axis of the world**. This is what a
  planet does to the ships that stand on it.

Most errors with attitudes are a product with the wrong side first. They are nasty, because for a
ship that points nearly along the axes of the world the two products are nearly the same. The error
shows up only later, on the other side of the planet.

## Why not three angles?

Pilots think in three angles. The **heading** is where the nose points, from north to east. The
**pitch** is the angle of the nose above the horizon. The **bank** says how far the left wing is
down. They are what an instrument should show, and Chapter 9 will show them. Why do we not simply
store them, and add the pitch rate to the pitch in every frame?

![Heading, pitch and bank during a loop with one wing six degrees low. The ship turns evenly, but heading and bank swing by half a turn when the nose passes near the vertical.](../images/ch01-loop.svg)

This is a loop. The pilot pulls the stick and does nothing else, and the ship turns with a constant
rate about its $x$ axis. Look what the three angles do. The pitch climbs as it should, but it
never reaches 90 degrees, because one wing is a little low. When the nose passes near the vertical,
heading and bank swing around by half a turn, both at once.

Nothing dramatic happened to the ship. The drama is in the angles. When the nose points straight up,
a turn to change the heading and a turn to change the bank are the *same* turn. Three angles are
left with two directions of motion, and their rates have to become infinite to follow a harmless
one. In a gyroscope with three rings two of the rings lie in one plane then. Engineers call it
**gimbal lock**, and the crews of Apollo had to steer around it.

It does not help to choose three other angles. Every set of three has such a place somewhere, as
every map of the Earth has a problem at its edge.

What else is there? The matrix has no bad places. But it has nine numbers for three degrees of
freedom, and rounding slowly bends its axes. The ship's right side is not quite at a right angle to
its nose any more, and to straighten three axes is work.

The compromise has four numbers.

## A quaternion that moves

A turn by the angle $\theta$ about the unit vector $\mathbf{n}$ is the **quaternion**

$$
q = \left(\cos\frac{\theta}{2},\enspace  \mathbf{n}\thinspace \sin\frac{\theta}{2}\right).
$$

Volume 1, Chapter 2 has introduced it, and three facts are enough for us. The product of two
quaternions is one turn after the other. The four numbers have the length 1, and if they have not,
we divide by their length. And $q$ and $-q$ are the same attitude.

New is the question how $q$ changes while the ship turns with $\mathbf{w}$. In a short time
$\Delta t$ it turns by the small angle $w\thinspace \Delta t$. The cosine of half of a small angle is 1, and
its sine is the angle itself, so this small turn is

$$
t \approx \left(1,\enspace  \frac{1}{2}\mathbf{w}\thinspace \Delta t\right).
$$

It is a turn about an axis of the ship, so it belongs on the right side:

$$
q(t + \Delta t) \approx q \circ \left(1,\enspace  \frac{1}{2}\mathbf{w}\thinspace \Delta t\right) = q + \frac{1}{2}\thinspace  q \circ (0, \mathbf{w})\thinspace \Delta t.
$$

What stands before $\Delta t$ is the change per second:

$$
\dot q = \frac{1}{2}\thinspace  q \circ (0, \mathbf{w}).
$$

This is the whole law of motion of an attitude. It is as simple as $\dot{\mathbf{r}} = \mathbf{v}$,
and it has no bad places. In code there is a minus sign, and it is the only thing to remember about
this function. `glam` thinks of right-handed axes, and the minus translates:

```rust
/// The change of an attitude per second, if the ship turns with `spin`, in radians per
/// second about its own axes.
///
/// The result is not a turn. It is four numbers that belong to a sum: the attitude after a
/// short time is `(attitude + change(attitude, spin) * time).normalize()`.
pub fn change(attitude: DQuat, spin: DVec3) -> DQuat {
    let DVec3 { x, y, z } = -spin / 2.0;
    attitude * DQuat::from_xyzw(x, y, z, 0.0)
}
```

In our library the minus stands in `change`, in `turn` from Volume 1, and where angles are
translated. Nobody else needs to know about it.

## One step

We have a rate, so we can make a step. The original does the simplest thing. It adds the change, and
the sum is a little longer than 1. So it divides:

![One step of the original in the plane in which the quaternion moves. The change goes along the tangent. Dividing by the length leads back to the circle, but not far enough.](../images/ch01-tangent.svg)

All sets of four numbers with the length 1 form a sphere, in a space of four dimensions. For a turn
about one axis, we see only a circle of it. The step leaves the circle along the tangent, and the
division brings it back. The angle that is reached is not $w\thinspace \Delta t/2$ but its arc tangent. The
ship turns by

$$
2\arctan\frac{w\thinspace \Delta t}{2} \approx w\thinspace \Delta t - \frac{(w\thinspace \Delta t)^3}{12},
$$

always a little too little. The error of a step has the third power of the angle, so the error of a
full turn has the second.

![The error of the original's step after one full turn. It matters only for fast turns at high time warp.](../images/ch01-steps.svg)

A ship that turns by 20 degrees per second makes a full turn in 18 seconds. At 60 frames per second,
a frame turns it by a third of a degree. After the full turn a thousandth of a degree is missing.
Nobody will ever see it. At a time warp of 10, it is a tenth of a degree. At 100, a frame turns the
ship by 33 degrees, and it loses ten degrees in every full turn. The original divides such a frame,
but only into two parts, and still loses two and a half.

For a turn about a *constant* axis there is an exact way: multiply by the quaternion of the whole
turn, with sine and cosine. `turn` does that. But the axis of a real ship is not constant, as the
next chapter shows, and then "exact" is only exact in name.

## In Orbiter

`Quaternion::Rotate` in `Vecmat.cpp` is the step above. The class `StateVectors` keeps position,
velocity, attitude and angular velocity together, and the attitude twice: as a quaternion and as a
matrix. Two flags remember which one is newer, and the other one is computed when somebody asks.

The integrators call `Rotate` with their own mean values of the angular velocity. This makes the
position exact to the eighth order, and leaves the attitude at the second, whatever method is
chosen. A comment in the code of the symplectic methods admits that the propagation of the attitude
"is guesswork".

Scenario files store an attitude as three angles in degrees, in a line `AROT`. These are not
heading, pitch and bank. They belong to the global frame, whose floor is the ecliptic: a turn about
$z$ comes first, then one about $y$, then one about $x$. For a file, three angles are good
enough. Nobody integrates a file. But they have their bad place, too. If the middle angle is 90
degrees, only the sum or the difference of the other two counts.

For ships on the ground, `AROT` has another meaning. There the three angles belong to the axes of
the planet, which turns and takes the ship along. The same word in the same file means two different
things, depending on the line `STATUS`.

## In Rust

We store the quaternion and nothing else. A `DQuat` turns a vector with 24 multiplications, a matrix
with 9. This is a matter of nanoseconds, and two copies of the truth are more trouble than that is
worth.

`frames::attitude` from Volume 1 reads the three angles of `AROT`. The way back is new:

```rust
/// The three angles, in radians, with which a scenario describes an attitude. The way
/// back is [`frames::attitude`](crate::frames::attitude). C++: `EulerAngles`.
///
/// If y is a quarter turn, x and z mean the same, and only their sum or their difference is
/// right.
pub fn angles(attitude: DQuat) -> DVec3 {
    let (x, y, z) = attitude.to_euler(EulerRot::XYZ);
    -DVec3::new(x, y, z)
}
```

`glam` knows all 24 sets of three angles by name. `EulerRot::XYZ` is ours, and the minus sign is the
translation between the hands again. The golden vectors of the original decide whether we have
chosen right.

For the pilot there is a type of its own, so that nobody mixes up the two kinds of angles:

```rust
/// How a ship points as seen from the ground below: the angles on its instruments, in
/// radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leveled {
    /// Where the nose points, from north to east, at least 0 and less than a full turn.
    /// C++: `SurfParam::dir`.
    pub heading: f64,
    /// How far the nose is above the horizon.
    pub pitch: f64,
    /// How far the left wing is below the right one.
    pub bank: f64,
}

impl From<Leveled> for DQuat {
    /// The attitude in the frame of the horizon: x to the east, y up, z to the north.
    fn from(angles: Leveled) -> Self {
        turn(-DVec3::Y * angles.heading)
            * turn(DVec3::X * angles.pitch)
            * turn(-DVec3::Z * angles.bank)
    }
}

impl From<DQuat> for Leveled {
    /// Reads the angles of an attitude in the frame of the horizon.
    /// C++: `SurfParam::Set`.
    fn from(attitude: DQuat) -> Self {
        /// Nearer to the vertical than this, the nose has no heading. The belly or the
        /// back, which are level then, have it.
        const VERTICAL: f64 = 1e-6;
        let [belly, forward] = [-DVec3::Y, DVec3::Z].map(|axis| attitude * axis);
        // The vertical in the axes of the ship.
        let up = attitude.inverse() * DVec3::Y;
        let is_vertical = forward.x.hypot(forward.z) < VERTICAL;
        let (along, bank) = if is_vertical {
            // DIVERGES: the original takes the belly also when the nose points down, and is
            // wrong by half a turn. It computes a bank even closer to the vertical.
            (belly * forward.y.signum(), 0.0)
        } else {
            (forward, up.x.atan2(up.y))
        };
        Self {
            heading: along.x.atan2(along.z).rem_euclid(TAU),
            pitch: up.z.clamp(-1.0, 1.0).asin(),
            bank,
        }
    }
}
```

Both ways are implementations of `From`, and so they are `into()` where they are used. The way to a
`DQuat` reads like a story from right to left: bank, then lift the nose, then turn to the heading.
The way back measures. The nose has a heading and a pitch, and the bank is the direction of "up" as
the ship sees it.

What is the heading of a nose that points straight up? There is none, but an instrument has to show
something. The original takes the direction of the belly, and this is a good idea: if you pull up
from level flight until the nose is vertical, your belly points to where you were flying. But if you
push the nose down, it is your back that points there, and the original's heading jumps by 180
degrees. Ours does not. The comment `DIVERGES` marks the difference.

## At work

```sh
cargo run --release -p volume-2 --example ch01_attitude -- data
```

First the book:

```rust
let up = turn(DVec3::X * FRAC_PI_2);
let left = turn(DVec3::Y * FRAC_PI_2);
for (name, attitude) in [
    ("nose up, then nose left", up * left),
    ("nose left, then nose up", left * up),
] {
    let [nose, back] = [DVec3::Z, DVec3::Y].map(|axis| in_words(attitude * axis));
    println!("  {name}: the nose points {nose}, the back {back}");
}
```

```text
Two quarter turns, from level flight to the north:
  nose up, then nose left: the nose points west, the back south
  nose left, then nose up: the nose points up, the back east
```

Then the loop. These are the numbers behind the figure, and between 80 and 100 degrees you see the
swing:

```text
A loop to the north, with the left wing 6 degrees low:
  turned  heading  pitch   bank
       0      0.0    0.0    6.0
      45    354.0   44.7    8.5
      80    329.3   78.4   31.2
      85    309.9   82.2   50.3
      90    270.0   84.0   90.0
      95    230.1   82.2  129.7
     100    210.7   78.4  148.8
     135    186.0   44.7  171.5
     180    180.0    0.0  174.0
```

The third table compares the two kinds of steps. The original's is this function,

```rust
/// The original's step: a sum, divided by its length. C++: `Quaternion::Rotate`.
fn nudged(attitude: DQuat, rotation: DVec3) -> DQuat {
    (attitude + change(attitude, rotation)).normalize()
}
```

and ten times as many steps make its error a hundred times smaller, as the formula says:

```text
A full turn in steps of the same size:
  steps   angle of a step   missing, as in the original   with a turn
     10         36.000°                   11.1881102°    0.0000000°
    100          3.600°                    0.1183652°    0.0000000°
   1000          0.360°                    0.0011843°    0.0000000°
  10000          0.036°                    0.0000118°    0.0000000°
```

Last comes a real pair of ships. In the original's scenario *ISS*, a Shuttle is docked to the
station. Both have a line `AROT`, and by themselves these numbers tell us nothing:

```text
Where the ships of `ISS.scn` point:
  ISS, AROT [110.0, -10.0, 80.0]
    nose       103.9° from the Earth, 165.9° from the flight
    back       166.1° from the Earth,  76.2° from the flight
    right side  89.4° from the Earth,  92.5° from the flight
  STS-101, AROT [-70.0, 10.0, 100.0]
    nose        76.1° from the Earth,  14.1° from the flight
    back       166.1° from the Earth,  76.2° from the flight
    right side  90.6° from the Earth,  87.5° from the flight
    in the axes of the station, it is at x = 0.1 m, y = -20.3 m, z = 6.6 m
```

Now they do. Both backs point away from the Earth, give or take 14 degrees. The noses point in
opposite directions: the Shuttle flies nose first, and the station tail first. The last line has
turned the way from one ship to the other into the axes of the station, with `attitude.inverse()`.
The Shuttle hangs 20 meters below it. Its docking port is in the open cargo bay, on its back, and
points up.

## How we know

- **The step.** The oracle has turned twelve random attitudes with `Quaternion::Rotate` and with its
  version without the division, and `change` has to give both to the last digit:

  ```rust
  #[test]
  fn a_small_change_is_the_originals() {
      for case in cases(&section("math", "quaternion")) {
          let start = quaternion(&case["qa"]);
          let angle = DVec3::from(numbers::<3>(&case["omega"]));
          let sum = start + change(start, angle);
          for (ours, golden) in [(sum, "rot"), (sum.normalize(), "rotate")] {
              let difference = ours - quaternion(&case[golden]);
              assert!(difference.length() < 1e-15, "{golden}: {difference}");
          }
      }
  }
  ```

- **Many small steps are a turn.** After 100,000 of them, the sum and `turn` agree to $10^{-10}$
  radians.
- **The angles.** `attitude` and `angles` undo each other for the original's twelve matrices.
  `Leveled` goes there and back for 100 combinations, including noses four degrees from the
  vertical.
- **The senses.** A test that goes there and back finds no wrong sign, if both ways have it. So
  another test says in words what a positive turn does:

  ```rust
  #[test]
  fn every_angle_has_its_sense() {
      let read = |attitude: DQuat| Leveled::from(attitude);
      // With wings level and the nose to the north, up is up and east is on the right.
      assert_eq!(read(DQuat::IDENTITY), Leveled::default());
      assert!(read(turn(DVec3::X * 0.1)).pitch > 0.0);
      // A positive turn about y takes the nose to the left, to the west.
      assert!(read(turn(DVec3::Y * 0.1)).heading > PI);
      // A positive turn about z lowers the right wing.
      assert!(read(turn(DVec3::Z * 0.1)).bank < 0.0);
  }
  ```

## What it leaves out

- **Why it turns.** We have a law for $q$ if we know $\mathbf{w}$. The next chapter has the one
  for $\mathbf{w}$, and with it the attitude joins position and velocity in the integrators.
- **Smoother ways.** Between two attitudes there is a shortest way, and `DQuat::slerp` goes along
  it. The camera of Volume 1, Chapter 22 uses it. Ships do not turn by the shortest way. They turn
  as physics lets them.

## Summary

- The attitude takes directions from the ship's frame to the one outside. The axes of the ship are
  $x$ right, $y$ up, $z$ forward, and a positive turn lifts the nose, takes it left and lowers
  the right wing.
- A turn about an axis of the ship is multiplied on the right, a turn about an axis of the world on
  the left.
- Every set of three angles has a place where it fails. They are for people and for files.
- The law of motion of an attitude is $\dot q = \frac{1}{2}\thinspace q\circ(0,\mathbf{w})$.
- The original adds and divides by the length. This turns the ship by $2\arctan(w\Delta t/2)$
  instead of $w\Delta t$.

## Exercises

1. What are the columns of $R$ for a ship that flies level to the east, seen in the frame of the
   horizon? Write them down without computing, and then ask `DQuat::from(Leveled { .. })`. *Hint:*
   the horizon has $x$ to the east, $y$ up and $z$ to the north.
2. You want to turn a ship by 90 degrees to the left, and only the pitch and bank thrusters work.
   Find three turns that do it. *Hint:* first bank by 90 degrees. Where is the back now?
3. The original's step is too small by $(w\Delta t)^3/12$. Repair it with one multiplication,
   without a sine: by which factor must $\mathbf{w}\thinspace \Delta t$ grow so that the error of a full turn
   has the fourth power of the step? Test it. *Hint:* the series of the tangent is
   $x + x^3/3 + \dots$
4. Take the two attitudes of the docked ships and compute the turn that leads from one to the other,
   in the frame of the station. About which axis is it, and by which angle? *Hint:* if $a\thinspace t = b$,
   what is $t$?
5. How long does it take until rounding makes a matrix visibly crooked? Multiply a `DMat3` ten
   million times by a turn of a third of a degree, and measure the angle between its columns. Do the
   same with a `DQuat` without ever dividing by its length. *Hint:* the errors go in random
   directions, so they grow like the square root of the number of steps, or worse.
