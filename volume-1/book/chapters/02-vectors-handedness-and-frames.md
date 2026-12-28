# Chapter 2 · Vectors, Handedness and Frames

"The launch site is at (909, 3048, -5520)." From where? Along which axes? Three numbers are a
place only when you know the *frame* they belong to: an origin and three axes. And a space flight
simulator cannot live with one frame. Gravity wants to know where the Earth is among the
planets. The launch site stands still only for somebody who turns with the ground. The pilot
asks what is ahead and what is to the right, and the graphics card wants to know what is in
front of the camera. The same launch site has other numbers for each of them, and all of these
numbers change sixty times a second. A simulator is, for a large part, a machine that translates
between frames.

There is also a trap at the very beginning. Orbiter's frames are *left-handed*, while Bevy's and
those of your physics textbook are *right-handed*. Whoever ports a program from one kind to the
other sees a mirrored world sooner or later, with Florida on the wrong side of America, and then
puts minus signs into the code until it looks right. We do it the other way around. We decide
once which signs we use and why, prove it against the original, and put the mirror in a single
place.

**In this chapter you will learn:**

- what makes a frame left-handed, and which formulas notice it
- the frames of Orbiter, and what each one is good for
- how to translate places and directions from one frame to another
- how four numbers describe a turn, and which sign Orbiter gives it
- how to find the shortest way to Baikonur without spherical trigonometry
- where the mirror between simulation and picture is

## Which hand?

Hold up your right hand, with the thumb to the right, the index finger up, and the middle finger
at a right angle to both. It points at you. If the thumb is $x$ and the index finger is $y$, the
middle finger is the $z$ of a **right-handed** frame. Do the same with your left hand, thumb
again to the right (you have to look at the back of your hand), and the middle finger points
away from you. That is a **left-handed** frame. No turn of your hands makes one into the other.
Only a mirror does.

![A right-handed and a left-handed set of axes. With x and y drawn alike, z points toward you in one and away from you in the other.](../images/ch02-hands.svg)

Neither is better. With $x$ to the right and $y$ up on a screen, a left-handed $z$ points into the
scene. Direct3D chose that, and Orbiter grew up with Direct3D.

What changes in our formulas? Less than you may fear. Adding two vectors, the length of a vector
and the dot product do not know about hands at all. Newton's law of gravity looks the same. The
one thing that notices is the **cross product**. Its formula

$$
\mathbf{a} \times \mathbf{b} = (a_y b_z - a_z b_y,\enspace  a_z b_x - a_x b_z,\enspace  a_x b_y - a_y b_x)
$$

gives $\mathbf{x} \times \mathbf{y} = \mathbf{z}$ for the numbers of the axes, in any frame. But
$\mathbf{z}$ points toward you in one kind of frame and away from you in the other. So with the
same formula, the cross product follows the right hand in right-handed frames and the left hand
in left-handed ones.

An example decides more than one sign in this book. Seen from the north, the Earth runs
counterclockwise around the Sun. Its angular momentum per kilogram is
$\mathbf{h} = \mathbf{r} \times \mathbf{v}$, and by the right hand it points north, as every
textbook shows it. Compute the same product with Orbiter's coordinates, and the result points
*south*. To get the arrow of the textbook, exchange the factors:

$$
\mathbf{h} = \mathbf{v} \times \mathbf{r}.
$$

This is what the original does. The line in `Element.cpp` says

```cpp
priv_H.Set (crossp (V, R)); // left-handed coordinates!
```

and the rule holds everywhere: **a formula from a right-handed book keeps its form, but the
factors of every cross product change places.** The book will derive formulas the way your
textbooks do and exchange the factors at the end.

## Five frames

![The most important frames: the global frame of the solar system, the turning frame of a planet, the local horizon and the frame of a ship.](../images/ch02-frames.svg)

| Frame | Origin | $x$ | $y$ | $z$ |
|---|---|---|---|---|
| global | center of the solar system | vernal equinox | north of the ecliptic | longitude 90° |
| planet | center of the planet | longitude 0 | north pole | longitude 90° east |
| horizon | a place above the ground | east | up | north |
| ship | center of mass | right | up | forward |
| camera | the eye | right | up | ahead |

The **global** frame does not turn, and that makes it special: in it, a body without forces flies
straight on, as Newton's first law says. All forces are added here. Its floor is the *ecliptic*, the plane of the Earth's orbit, and its $x$ axis points
to where the Sun stands on the first day of spring, seen from the Earth.

The **planet's** frame turns with the ground. In it a launch site has the same coordinates today
and tomorrow, and so has every mountain. It is a bad place for Newton's laws, because everything
at rest in space seems to circle around you once a day.

The **horizon** is what a person on the ground, or a pilot over it, calls the world: east, up,
north. There is another horizon at every place, and it moves along with the ship.

The frames of the **ship** and of the **camera** are the simplest to imagine and the busiest to
compute, since they turn whenever the pilot touches the stick.

In all of them $y$ is up or north, and all are left-handed. From the coordinates of a textbook,
where $z$ is up, you get Orbiter's by swapping $y$ and $z$. Appendix C keeps all of this on two
pages, for the day when a sign is wrong.

## A place on a globe

![The angles of a place in the frame of a planet. The longitude counts from x toward z, the latitude from the equator toward y.](../images/ch02-place.svg)

The frame of a planet comes with a second way to name a place: longitude $\lambda$, positive to
the east, latitude $\phi$, positive to the north, and the distance $r$ from the center. The
figure contains two right triangles. In the upright one, $r$ is the longest side, so the height
above the plane of the equator is $r \sin\phi$, and the distance from the axis is
$r \cos\phi$. In the flat one, that distance is the longest side, and $\lambda$ splits it into
$x$ and $z$:

$$
x = r\cos\phi\cos\lambda, \qquad y = r\sin\phi, \qquad z = r\cos\phi\sin\lambda.
$$

The way back reads the angles off again,

$$
r = \sqrt{x^2 + y^2 + z^2}, \qquad \phi = \arcsin\frac{y}{r}, \qquad \lambda = \operatorname{atan2}(z, x),
$$

where $\operatorname{atan2}$ is the arc tangent that looks at the signs of both numbers, and so
knows the Pacific from Africa. In Rust the two directions are two implementations of `From`, and
the standard library adds the `into()` that goes with them:

```rust
/// A place given by two angles and a distance: on the globe of a planet, or in the sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// The longitude in radians, positive to the east.
    pub longitude: f64,
    /// The latitude in radians, positive to the north.
    pub latitude: f64,
    /// The distance from the center, in meters.
    pub radius: f64,
}

/// C++: `Body::EquatorialToLocal`.
impl From<Place> for DVec3 {
    fn from(place: Place) -> Self {
        let (sin_longitude, cos_longitude) = place.longitude.sin_cos();
        let (sin_latitude, cos_latitude) = place.latitude.sin_cos();
        let from_axis = place.radius * cos_latitude;
        Self::new(
            from_axis * cos_longitude,
            place.radius * sin_latitude,
            from_axis * sin_longitude,
        )
    }
}

/// C++: `Body::LocalToEquatorial`.
impl From<DVec3> for Place {
    fn from(point: DVec3) -> Self {
        let radius = point.length();
        Self {
            longitude: point.z.atan2(point.x),
            latitude: (point.y / radius).asin(),
            radius,
        }
    }
}
```

A `Place` is not only for launch sites. A star has a longitude and a latitude on the sky, a planet
has them in the ecliptic, and the same few lines serve them all.

## From one frame to another

Now the central idea of the chapter. A frame is described by its *parent*, by four vectors: the
place $\mathbf{o}$ of its origin, and the directions $\mathbf{c}_1$, $\mathbf{c}_2$,
$\mathbf{c}_3$ of its axes, each one meter long. If a point has the coordinates $(x', y', z')$ in
the frame, you reach it from the parent's origin by walking to $\mathbf{o}$, then $x'$ meters
along the first axis, $y'$ along the second and $z'$ along the third.

![A point has the coordinates 2.1 and 1.2 in the green frame. Walking along its axes from its origin gives the coordinates 3.27 and 2.76 in the frame outside.](../images/ch02-columns.svg)

$$
\mathbf{p} = \mathbf{o} + x'\thinspace \mathbf{c}_1 + y'\thinspace \mathbf{c}_2 + z'\thinspace \mathbf{c}_3.
$$

Write the three axes next to each other as the columns of a **matrix** $R$, and the sum becomes
$\mathbf{p} = \mathbf{o} + R\thinspace \mathbf{p}'$. There is no more to a rotation matrix than this: *its
columns are the axes of the inner frame, seen from outside.* If you ever stand before an unknown
matrix, ask for its first column, and you know where the inner $x$ axis points.

The way back needs no inverse matrix in the sense of a system of equations. How far is the point
along the first axis? That is the dot product of $\mathbf{p} - \mathbf{o}$ with $\mathbf{c}_1$,
because $\mathbf{c}_1$ has the length 1. The same goes for the other two, and together they are the
product with the matrix whose *rows* are the axes, the **transpose** $R^T$:

$$
\mathbf{p}' = R^T (\mathbf{p} - \mathbf{o}).
$$

*Directions* are differences of two places. The origin cancels, and only the matrix acts on them:
$\mathbf{d} = R\thinspace \mathbf{d}'$. Velocities behave like directions as long as neither frame moves.

Frames form a tree. The eye is described by the ship, the ship by the horizon below it, the
horizon by the planet, and the planet by the solar system.

![Every frame is described by its parent. The way from the launch site to the pilot's eye leads through the Earth, the first ancestor of both.](../images/ch02-chain.svg)

Two steps can be made into one. If the horizon has the origin $\mathbf{o}_1$ and the matrix $R_1$,
and the ship in it has $\mathbf{o}_2$ and $R_2$, then the planet sees the ship at
$\mathbf{o}_1 + R_1 \mathbf{o}_2$ with the matrix $R_1 R_2$. The product of matrices is one way
after the other, and *the one on the right comes first*, next to the vector.

## A turn in four numbers

A rotation matrix has nine numbers, but three axes of length 1 at right angles to each other
leave little freedom. Six conditions tie the nine numbers together, and rounding breaks them a
little in every step. Nobody would notice for a long time, but nothing repairs it either. The axes
slowly leave their right angles, and the ship becomes a lozenge.

Every turn in space, however it came about, is a single turn about a single axis. Let the unit
vector $\mathbf{u}$ point along that axis, and let $\alpha$ be the angle. The **quaternion** of
the turn is made of four numbers:

$$
q = \left(\mathbf{u}\sin\frac{\alpha}{2},\enspace  \cos\frac{\alpha}{2}\right).
$$

The first three are written $x$, $y$, $z$ and the last one $w$. There is a product for
quaternions, and with it a vector is turned by

$$
\mathbf{p} = q\thinspace \mathbf{p}'\thinspace \bar q,
$$

where $\bar q$ is $q$ with the signs of $x$, $y$ and $z$ changed, the same turn backward. The
quaternion acts from both sides, and each side does half of the turn. That is why only half of the
angle appears. You need not multiply quaternions by hand, now or later: `glam` does. What you
should remember are three facts.

- The product $q_1 q_2$ is one turn after the other, the right one first, as with matrices.
- There is one condition on the four numbers: $x^2 + y^2 + z^2 + w^2 = 1$. If rounding has broken
  it, divide by the length. No lozenges.
- $q$ and $-q$ are the same turn.

So we keep a quaternion in memory and compute a matrix when it is more convenient. Volume 2,
Chapter 1, comes back to all this when ships begin to turn by themselves.

### Which way is positive?

"Turn by 70 degrees about the $y$ axis." In which direction? The formulas of a textbook turn $x$
toward $y$ when the axis is $z$, and they do that with the numbers, whatever the picture is. In
right-handed axes you see a counterclockwise turn when the axis points at you. In left-handed axes
the same formula goes clockwise.

![A turn by 70 degrees about an axis that points at you. The textbook's formula changes its sense with the hand of the axes. Orbiter's formula in Orbiter's axes gives the arrow of the textbook again.](../images/ch02-rotation.svg)

Orbiter does not use the textbook's formula. In its quaternions and in its matrices for a turn
about an axis, all sines have the opposite sign, and a comment in `Vecmat.cpp` warns that these
definitions are made for left-handed axes. Two changes of sign cancel. So a turn in Orbiter
looks like one in your textbook: *point the thumb of your right hand along the axis, and the fingers curl in the
positive direction.* The axis of the turning Earth points north, as on every globe. A positive
turn about the $x$ axis of a ship lifts its nose, one about $y$ turns the nose to the left, and
one about $z$ lowers the right wing.

This is worth a line of code. `glam` has the textbook's formula, so our own function changes the
sign, and nothing else in the simulation should ever call `DQuat::from_axis_angle`:

```rust
/// A turn about the direction of `rotation`, by its length in radians.
///
/// The sign is the original's: `DVec3::Y * angle` turns longitude 0 toward 90° east, as
/// the Earth does, and `DVec3::X * angle` lifts the nose of a ship. `glam` thinks of
/// right-handed axes, and on left-handed ones its turns go the other way.
pub fn turn(rotation: DVec3) -> DQuat {
    DQuat::from_scaled_axis(-rotation)
}

/// The attitude that a scenario describes with three angles, in radians: a turn about z,
/// then one about y, then one about x. C++: `Matrix::Set (const Vector &rot)`, `AROT`.
pub fn attitude(angles: DVec3) -> DQuat {
    let DVec3 { x, y, z } = -angles;
    DQuat::from_euler(EulerRot::XYZ, x, y, z)
}
```

The second function is the way a scenario file writes the attitude of a ship: three angles in
degrees after the word `AROT`.

## In Orbiter

`Src/Orbiter/Vecmat.h` has the classes `Vector`, `Matrix` and `Quaternion`, written before
libraries for such things were common, and `StateVectors`, which keeps a ship's attitude twice, as
a matrix and as a quaternion, and remembers which of the two is out of date. Every `Body` in
`Body.h` has a handful of small functions:

| Original | What it does |
|---|---|
| `LocalToGlobal`, `GlobalToLocal` | $\mathbf{o} + R\thinspace \mathbf{p}'$ and $R^T(\mathbf{p} - \mathbf{o})$ |
| `EquatorialToLocal`, `LocalToEquatorial` | longitude, latitude and distance to $x, y, z$ and back |
| `mul (R, v)`, `tmul (R, v)` | $R\thinspace \mathbf{v}$ and $R^T\mathbf{v}$ for a direction |
| `SurfParam::L2H` | the matrix from the planet's frame to the horizon |
| `Orthodome` | the shortest way over a globe |
| `Equ2Ecl`, `Ecl2Equ` | from the plane of the Earth's equator to the ecliptic and back |

Matrices are written out where they are needed, as nine expressions of sines and cosines. The
planet's rotation, its tilt, the horizon and the attitude of a ship each have a block of their
own, and in each block somebody had to get nine signs right.

## In Rust

Vectors, matrices and quaternions come from `glam`, in their `f64` versions: `DVec3`, `DMat3`,
`DQuat`. Bevy uses the same library with `f32`, so nothing has to be learned twice. Appendix G has
the table of which function replaces which.

One type is missing there, a frame:

```rust
/// A frame as its parent sees it.
///
/// The parent of a planet's frame is the global one, that of a ship may be the planet or
/// the horizon below it, and that of a cockpit is the ship. The product `planet * ship`
/// is the ship's frame as seen by the parent of the planet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The place of the frame's origin.
    pub origin: DVec3,
    /// The turn that takes the parent's axes to those of the frame.
    pub rotation: DQuat,
}

impl Frame {
    /// The place of a point that has the coordinates `local` in this frame.
    /// C++: `LocalToGlobal`.
    pub fn point_to_parent(&self, local: DVec3) -> DVec3 {
        self.origin + self.direction_to_parent(local)
    }

    /// The coordinates in this frame of the parent's `point`. C++: `GlobalToLocal`.
    pub fn point_from_parent(&self, point: DVec3) -> DVec3 {
        self.direction_from_parent(point - self.origin)
    }

    /// A direction of this frame, or any other difference of two points, for the parent.
    /// C++: `mul (R, v)`.
    pub fn direction_to_parent(&self, local: DVec3) -> DVec3 {
        self.rotation * local
    }

    /// The parent's `direction` in this frame. C++: `tmul (R, v)`.
    pub fn direction_from_parent(&self, direction: DVec3) -> DVec3 {
        self.rotation.inverse() * direction
    }
}

impl Mul for Frame {
    type Output = Self;

    fn mul(self, child: Self) -> Self {
        Self {
            origin: self.point_to_parent(child.origin),
            rotation: self.rotation * child.rotation,
        }
    }
}
```

These are the formulas from above, with a quaternion in the place of the matrix. The names of the
methods say what goes in and which way it goes, because the most frequent error in this business
is to go the right way with the wrong thing: to add an origin to a velocity, or to go from the
parent when you wanted to go to it. `Mul` makes a chain of frames into one frame.

Bevy has a type that looks similar, `Transform`. It has room for a scale, which a frame must not
have, and it calculates with `f32`, which cannot even hold the distance to the Sun to the
kilometer (Chapter 20).

You may ask whether the compiler could check that nobody mixes up frames. It can: with a point
type that carries its frame as a parameter, a point of the Earth would not fit into a function
for the ship. Exercise 6 builds that. We do not use it in the simulator, because each such
type hides the operators of `glam` behind its own, and nearly all of our formulas live in a single
frame anyway. We give names to variables instead, such as `site_in_ship`, and keep every change of
frame visible as a method call.

### The horizon

To build a frame, we need its axes. For the horizon they can be read from the formula of a place.
*Up* is the direction from the center to the place, the formula with $r = 1$. *East* is the
direction in which the place moves when only $\lambda$ grows. It is level, so its $y$ is 0. *North*
stands at a right angle on both, and that is what the cross product is for. Which order of the
factors? In a left-handed frame $\mathbf{x} \times \mathbf{y} = \mathbf{z}$ by the formula, as in
any other, so with east as $x$ and up as $y$ it is east times up:

```rust
/// The frame of somebody who stands here: x to the east, y up, z to the north. Its
/// parent is the frame of the planet. C++: `SurfParam::L2H` is the way to it.
pub fn horizon(self) -> Frame {
    let (sin_longitude, cos_longitude) = self.longitude.sin_cos();
    let (sin_latitude, cos_latitude) = self.latitude.sin_cos();
    let up = DVec3::new(
        cos_latitude * cos_longitude,
        sin_latitude,
        cos_latitude * sin_longitude,
    );
    let east = DVec3::new(-sin_longitude, 0.0, cos_longitude);
    let north = east.cross(up);
    Frame {
        origin: self.into(),
        rotation: DQuat::from_mat3(&DMat3::from_cols(east, up, north)),
    }
}
```

### The way to Baikonur

Where a course begins and how long it is are questions of spherical trigonometry. The original
answers them with the law of cosines for spherical triangles and a formula for the first angle.
We have a frame, and can simply *look*. Imagine that you stand at Cape Canaveral and the Earth is
made of glass. In your horizon, the direction from the center of the Earth to Baikonur has a part
to the east, a part to the north and a part upward. The first two give the compass bearing, and
the angle between that direction and "up" is the length of the way, measured at the center of
the Earth.

![The horizon at Cape Canaveral, and the shortest way to Baikonur. It begins close to north, although Baikonur lies 144 degrees farther east and only 17 degrees farther north.](../images/ch02-course.svg)

```rust
/// The shortest way over the globe to another place. C++: `Orthodome`.
// DIVERGES: for two places on the same parallel the original takes the difference of
// the longitudes for the distance, which is right only on the equator, and near the
// target it loses digits in the arc cosine.
pub fn course_to(self, target: Self) -> Course {
    let target = DVec3::from(target).normalize();
    let DVec3 {
        x: east,
        y: up,
        z: north,
    } = self.horizon().direction_from_parent(target);
    Course {
        angle: east.hypot(north).atan2(up),
        bearing: east.atan2(north).rem_euclid(TAU),
    }
}
```

This happens again and again: a formula with many sines is a change of frame that somebody has
written out. `Equ2Ecl` and `Ecl2Equ` of the original are another case. The equator of the Earth and
the ecliptic are two planes with the same $x$ axis, 23.4 degrees apart, so both functions are
nothing but a `turn` about $x$, and we do not need them.

### The mirror

Bevy's frame is right-handed. Of all the ways to change hands we choose the smallest: turn the $z$
axis around, and leave $x$ and $y$ alone. With $M = \operatorname{diag}(1, 1, -1)$ a vector
$\mathbf{v}$ becomes $M\mathbf{v}$. A turn has to be carried over as well. Go back through the
mirror, turn there, and return: $M R M$. For the quaternion this means that $x$ and $y$ change
their signs. A turn about $z$ stays what it is, because it happens in the plane of $x$ and $y$,
which the mirror does not touch.

```rust
/// The place of `position` as seen from `eye`.
///
/// The difference is taken in `f64`, before anything is rounded: a bolt of a ship near
/// Saturn stays where it is, because only its distance from the camera becomes `f32`.
pub fn relative(position: DVec3, eye: DVec3) -> Vec3 {
    direction(position - eye)
}

/// A direction, or a vector that is already relative to the camera.
pub fn direction(vector: DVec3) -> Vec3 {
    (vector * DVec3::new(1.0, 1.0, -1.0)).as_vec3()
}

/// The same rotation, seen in the mirror: `R' = M R M` with `M = diag(1, 1, -1)`.
///
/// The axis of a rotation is not an ordinary vector. The mirror keeps its part along z
/// and reverses the others.
pub fn rotation(rotation: DQuat) -> Quat {
    let DQuat { x, y, z, w } = rotation;
    DQuat::from_xyzw(-x, -y, z, w).as_quat()
}
```

This module is the only place in the whole program where the hand changes. Physics, files,
instruments and autopilots stay on Orbiter's side, where every number can be compared with the
original. The renderer lives on Bevy's side. The module does two more things on the way, which
Chapter 20 explains: it takes the camera as the origin, and only then rounds to `f32`.

## At work: a launch site in five frames

`ch02_frames` puts the Earth where it is at noon on 1 January 2000, and a ship 400 kilometers above
the Gulf of Mexico, flying level to the northeast. The pilot sits six meters ahead of the center of
mass and looks down by 40 degrees. Every frame is described by its parent:

```rust
// The Earth at noon on 1 January 2000, 100.4 degrees after the vernal equinox. First it
// turns about its axis, then the axis leans toward longitude 90°.
let earth = Frame {
    origin: place([100.4, 0.0], 0.983 * ASTRONOMICAL_UNIT).into(),
    rotation: turn(DVec3::X * -OBLIQUITY) * turn(DVec3::Y * ROTATION),
};
// A ship 400 km above the Gulf of Mexico, level, flying to the northeast.
let below = place([-84.0, 26.0], radius + 400e3).horizon();
let ship = Frame {
    origin: DVec3::ZERO,
    rotation: turn(DVec3::Y * -45_f64.to_radians()),
};
// Its pilot sits 6 m ahead of the center and looks down by 40 degrees.
let eye = Frame {
    origin: DVec3::new(0.0, 1.0, 6.0),
    rotation: turn(DVec3::X * -40_f64.to_radians()),
};
```

The tilt and the angle of rotation of the Earth are numbers from the original's `Earth.cfg`. The
frame of the Earth is a product of two turns, and the right one comes first: spin the globe on its
axis, then lean the axis. Now we ask every frame for the same launch site:

```rust
print_row(
    "Sun",
    "0°, ecliptic north, 90°",
    earth.point_to_parent(site),
);
print_row("Earth", "0° E, north pole, 90° E", site);
print_row("horizon", "east, up, north", below.point_from_parent(site));
let ship = below * ship;
print_row("ship", "right, up, forward", ship.point_from_parent(site));
let eye = ship * eye;
print_row("eye", "right, up, ahead", eye.point_from_parent(site));
```

```sh
cargo run -p volume-1 --example ch02_frames
```

```text
Cape Canaveral, in kilometers:
from                                        x       y           z    distance
Sun      0°, ecliptic north, 90°  -26551463.7  3539.4 144638313.9 147055166.8
Earth    0° E, north pole, 90° E        908.7  3048.2     -5520.2      6371.0
horizon  east, up, north                326.8  -415.1       291.5       603.3
ship     right, up, forward              25.0  -415.1       437.1       603.3
eye      right, up, ahead                25.0   -37.0       601.7       603.3

The Sun is overhead at longitude +1.2°, latitude -23.0°.

To the eye and back, a place moves by up to
  5e-9 m within the frame of the Earth
  3e-5 m by way of the Sun

From Cape Canaveral, the shortest way
  to Kourou     is   3926 km long and begins toward 126°
  to Baikonur   is  10969 km long and begins toward  24°
  to Vandenberg is   3819 km long and begins toward 290°

The Earth's angular momentum points
  to y = -1 if it is r × v
  to y = +1 if it is v × r
```

Read the first table from the top. For the Sun, the site is 147 million kilometers away. For the
Earth, it is at the distance of one radius. For the horizon below the ship, it lies 327 kilometers
to the east, 292 to the north and 415 *below*: 400 because the ship is that high, and 15 more
because the ground curves away in between. The ship flies to the northeast, so the site is nearly
straight ahead, 25 kilometers to the right. And for the eye, which looks down, it is 602 kilometers
ahead and only a little to the right and below the middle of the view. The pilot sees it.

The last column is a check that costs nothing: a turn never changes a length.

The third block has a lesson for the whole program. The way from the ground to the eye and back
should lead to where it began. Within the frame of the Earth it does so to a few nanometers. By way
of the Sun the error is thousands of times larger, because the coordinates there are numbers
around $1.5 \cdot 10^{11}$, and the next `f64` is 0.03 millimeters away. That is still
harmless. But a docking port that trembles by hundredths of a millimeter sixty times a second is
something that a contact between two ships notices. So **go by the nearest common parent**, not by
way of the Sun. Two docked ships meet in the frame of one of them, and a wheel meets the runway in
the frame of the planet.

## How we know

**The Sun.** The second block of the output asks where on the Earth the Sun is overhead at that
moment. This needs the longitude of the Earth in its orbit, the tilt, the rotation, and the way
back from `x, y, z` to angles. A single wrong sign among them would put the Sun over another ocean
or in the wrong half of the year. It stands over latitude 23° south, as it should ten days
after the solstice, and one degree east of Greenwich. At noon! The missing degree is no error. The
real Sun is about three minutes behind a good clock at the beginning of January, and "noon" here
is noon on the clock of the planets, one more minute away from the one in Greenwich. That clock is
the subject of the next chapter.

**The original.** The golden vectors contain random places with their coordinates and horizons,
random attitudes, and products of vectors, matrices and quaternions, all computed by Orbiter's own
functions. `tests/vecmat.rs` replays them with `glam`. The sign that was the hardest to get right
on paper takes one line there:

```rust
/// The original's quaternion of a turn is the conjugate of the textbooks' and of `glam`'s.
fn quaternion(value: &Value) -> DQuat {
    DQuat::from_array(numbers(value)).conjugate()
}
```

A quaternion of the original has to be conjugated on its way to `glam`. After that, everything
fits, even the order of the factors: the original's formula for a product has a minus sign where
the textbook has a plus, which amounts to exchanging the factors, and conjugation exchanges them
back.

The tests agree to fourteen digits, except in one place, and it was instructive. When a matrix
describes a turn by almost 180 degrees, the original converts it to a quaternion with a division
by a small number, and the result is too long by up to $1.5 \cdot 10^{-12}$. We could have made the
tolerance of the test larger until it passed. Instead, the test computes how much too long each
quaternion is and allows exactly the error that follows from it.

**A difference on purpose.** One of the random courses connects two places on the same parallel.
There, the original takes a short cut and returns the difference of the longitudes as the distance.
That is right on the equator only. Halfway to the pole the parallels are much shorter than the
equator, and the shortest way does not even follow them. Our function has no such case. It is
also better at the other end of the scale: the original's arc cosine cannot tell two places apart
that are less than some six centimeters from each other, since the cosine of a tiny angle is
rounded to 1. The comment `DIVERGES` marks this in the code, as `PORTING.md` demands.

## What it leaves out

Our frames stand still while we look at them. If a frame turns, a velocity has to be translated
with more than a matrix: a launch site at the equator moves with 465 meters per second although its
coordinates never change. Chapter 13 adds that term for planets, and Volume 2, Chapter 1, for
ships.

The Earth of this chapter turns about an axis that never moves. The real one draws a slow circle on
the sky (Chapter 13). And its shape is a sphere, as everywhere in Orbiter. A real GPS receiver
measures its latitude against a flattened ellipsoid, and may differ from ours by up to a fifth
of a degree, or 21 kilometers on the ground.

## Summary

- Three numbers are a place only together with a frame. Orbiter has five kinds: global, planet,
  horizon, ship and camera. All are left-handed.
- Only the cross product notices the hand. In a formula from a textbook, exchange its factors.
- The columns of a rotation matrix are the axes of the inner frame. The way in is
  $R^T(\mathbf{p} - \mathbf{o})$, the way out $\mathbf{o} + R\thinspace \mathbf{p}'$.
- A quaternion is a turn in four numbers with one condition that is easy to repair. The factor
  on the right acts first.
- Positive turns follow the right hand, also in Orbiter. `turn` is the only place that knows
  how.
- Many formulas of spherical trigonometry are a change of frame in disguise.
- Go by the nearest common parent. By way of the Sun, an `f64` is exact to 0.03 millimeters.
- The mirror between the simulation and the picture is in `orbiter_view::frame` and nowhere
  else.

## Exercises

1. Orbiter's launch sites have a frame of their own for their buildings: $x$ to the south, $y$ up,
   $z$ to the east. Is it left-handed? *Hint:* write south and up as vectors in the frame of the
   horizon, and use the formula for the cross product.
2. Two airports lie at 60° north, one at 0° and one at 90° east. How long is the way along the
   parallel, how long is the shortest way, and in which direction does it begin? What does the
   original say? *Hint:* the parallel is a circle with the radius $R\cos\phi$.
3. A ship has the heading 90° and the pitch 30°. Its attitude in the horizon is a product of
   `turn(DVec3::Y * ...)` and `turn(DVec3::X * ...)`. Which factor comes first, and with which
   signs? Where do the nose and the right wing point if you get the order wrong? *Hint:* a heading
   counts from north to east; try the axes $z$ and $x$ of the ship.
4. `Place::from` computes the latitude with an arc sine, as the original does. Put a point 10, 1 and
   0.1 meters from the north pole and compute how far from the pole its latitude says it is. Then
   use $\operatorname{atan2}(y, \sqrt{x^2 + z^2})$ and compare. *Hint:* how much does the sine
   change near 90 degrees?
5. Suppose the mirror turned the $x$ axis around instead of $z$. Which signs of a quaternion
   would change, and why would the picture still be right? *Hint:* which turns does the new mirror
   leave alone?
6. Write a type `Point<F>` that knows its frame, and a type `Way<Parent, Child>` that turns a
   `Point<Parent>` into a `Point<Child>` and can be multiplied only with a way that begins where
   it ends. *Hint:* `PhantomData`, and three type parameters for `Mul`.
