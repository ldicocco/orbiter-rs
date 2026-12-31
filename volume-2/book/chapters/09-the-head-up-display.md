# Chapter 9 · The Head-Up Display

In Chapter 7 you flew to a station, and you looked at the ship from the outside, like the director
of a film. A pilot sits inside and sees much less: a window full of stars. There is no road and no
horizon at the right height, and nothing out there tells you where the ship is flying. The nose does
not tell you either, because a spacecraft can fly backward for hours.

The numbers that you need are on instruments. But whoever looks down at an instrument does not look
out of the window. In the 1950s engineers found a way out for the pilots of military aircraft: a
sheet of glass in front of the window that reflects the light of a small screen. The numbers float
in front of the view. And some of the marks do more than float. They stick to the world. A little
circle lies on the point to which you are flying, and it stays on this point when you turn the ship.

**In this chapter you will learn:**

- how a direction in space becomes a point on the glass
- how two angles name every direction, in orbit and above the ground
- what the marks of the original's head-up display mean, and how to turn toward something that is
  not in the window
- where the original draws a true projection, and where it does not
- why a drawing is a list of lines before it is a picture

## From a direction to a point

Stand in front of a window, close one eye, and draw on the glass what you see outside. Every point
of the drawing is where a line of sight passes through the glass.

![A direction is drawn where the line of sight passes through the glass.](../images/ch09-glass.svg)

The two triangles in the figure have the same angles, so their sides have the same ratio. Take the
direction $\mathbf{d}$ in the axes of the eye, with $z$ straight ahead. The mark is at

$$
x = f\thinspace \frac{d_x}{d_z}, \qquad y = f\thinspace \frac{d_y}{d_z},
$$

where $f$ is the distance of the eye from the glass. We measure it in pixels, and it follows from
the field of view. The upper edge of the window is half a height above the middle, and it is seen at
half the angle: so half the height is $f \tan(\text{fov}/2)$. For a window with 720 rows and a field
of 50 degrees, $f$ is 772 pixels.

We have had this function since Volume 1, where it puts the names of the planets beside the planets.
It is the one place in which the picture and the world meet, and the display uses it for everything:

```rust
/// The picture that a camera makes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewfinder {
    /// From where and in which direction.
    pub view: View,
    /// How much of the world.
    pub aperture: Aperture,
    /// Its width and height, in pixels.
    pub size: [f64; 2],
}

impl Viewfinder {
    /// Where a point is in the picture, in pixels from the upper left corner, or `None`
    /// if it is behind the camera. C++: `Camera::Direction2Viewport`.
    pub fn point(&self, point: DVec3) -> Option<[f64; 2]> {
        self.direction(point - self.view.position)
    }

    /// The same for something infinitely far away.
    pub fn direction(&self, direction: DVec3) -> Option<[f64; 2]> {
        let DVec3 { x, y, z } = self.view.attitude.inverse() * direction;
        let [width, height] = self.size;
        let scale = height / (2.0 * self.aperture.half_angle().tan());
        (z > 0.0).then_some([width / 2.0 + x / z * scale, height / 2.0 - y / z * scale])
    }

    /// The direction that is seen at a place in the picture.
    pub fn through(&self, [x, y]: [f64; 2]) -> DVec3 {
        let [width, height] = self.size;
        let scale = height / (2.0 * self.aperture.half_angle().tan());
        let seen = DVec3::new(x - width / 2.0, height / 2.0 - y, scale);
        self.view.attitude * seen.normalize()
    }
}
```

Two details matter. A direction with a negative $d_z$ is behind you. The formula would still give a
point, and it would be a wrong one, a mirror image of the right one. So the answer is `None`. The
other detail is that the *length* of $\mathbf{d}$ cancels. We can put in a velocity in meters per
second, and we get the point to which the ship flies. No conversion is necessary.

Why does such a mark stick to the world? On the glass, two things have the same place if they have
the same direction. The point on the horizon to which you fly and the velocity have the same
direction, so their marks move together however you turn. In a real cockpit there is one more trick:
a lens makes the marks appear at an infinite distance. Without it, they would move against the stars
as soon as the pilot moves the head by a few centimeters.

## Two angles for every direction

On the Earth you name a direction with two angles: a heading, counted from north to the right, and
an angle above the horizon. For that you need to agree on two things, which plane is level and which
direction in it is zero. Above the ground, the level plane is the horizon and zero is north. In an
orbit neither is of any use. There, the orbit itself is a plane, and in it there is one direction
that every pilot wants to know: prograde.

| | Level | Zero | Up | A quarter turn to the right |
|---|---|---|---|---|
| **Orbit** | the plane of the orbit | prograde | normal | away from the planet |
| **Surface** | the horizon | north | away from the ground | east |

For the code both are the same thing, a set of three axes:

```rust
/// A plane that counts as level, and a direction in it that counts as ahead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level(DQuat);

impl Level {
    /// The plane of the orbit, with prograde ahead, and up where the normal is.
    pub fn of_orbit(motion: StateVector) -> Self {
        let up = Direction::Normal.of(motion);
        let ahead = Direction::Prograde.of(motion);
        Self(DQuat::from_mat3(&DMat3::from_cols(
            up.cross(ahead),
            up,
            ahead,
        )))
    }

    /// The horizon at a place on a body with this attitude, with north ahead.
    pub fn of_horizon(place: Place, body: DQuat) -> Self {
        Self(body * place.horizon().rotation)
    }

    /// The direction at an angle to the right of ahead, and at an angle above the plane.
    pub fn direction(self, [azimuth, elevation]: [f64; 2]) -> DVec3 {
        let level = DVec3::new(azimuth.sin(), 0.0, azimuth.cos());
        self.0 * (level * elevation.cos() + DVec3::Y * elevation.sin())
    }

    /// Both angles of a direction, in radians.
    pub fn angles(self, direction: DVec3) -> [f64; 2] {
        let DVec3 { x, y, z } = self.0.inverse() * direction.normalize();
        [x.atan2(z), y.clamp(-1.0, 1.0).asin()]
    }
}
```

The third axis comes from a cross product. In our left-handed axes, up times ahead is to the right.
If you are at 90 degrees in an orbit, you look away from the planet, and at 270 degrees you look at
it.

## Marks for directions

Now the display can say what the window does not:

![The orbit mode. The ship points 7 degrees to the right of its velocity and 6 degrees above the orbit, and its right wing is 9 degrees low. The marks are those of the simulator.](../images/ch09-orbit.svg)

- The **two short lines with a roof** between them are the nose of the ship. Everything else moves
  when you turn, and these stay in the middle of the window.
- The **circle with a cross** is prograde. The ship flies there.
- A **circle with a dot** is retrograde. You never see both, because they are half a turn apart.
- The **ladder** counts degrees above and below the plane of the orbit. The plane itself is the long
  bar without a number. The ends of all other bars point to it, and the bars below it have gaps. So
  a single bar in the window is enough to know which way to turn.
- The **tape** through the nose counts degrees around the orbit, from prograde to the right.
- The two **boxes** show the orbital speed (OS) and the distance from the center of the planet
  (RAD).

In the figure, the nose is at 7 on the tape, and between the long bar and the first one above it.
Together this is the position of the ship in two numbers. The third angle, the bank, is the tilt of
the ladder.

The **surface mode** has the same ladder for the horizon, and a compass at the upper edge instead of
the tape. Its boxes show the altitude (ALT) and the speed over the ground (GS), and its circle with
the cross marks the velocity over the ground, which turns with the planet. This mode will be more
useful in Volume 3, when there is air, but on the Moon it can guide a landing now.

And if the mark is not in the window? If neither prograde nor retrograde can be seen, an arrow near
the center points to where prograde is. The direction of the arrow is simply the direction of
$(d_x, d_y)$. This is defined even behind you, where a place on the glass is not:

```rust
/// Marks a direction, if it is on the glass. C++: `HUD::GlobalDrawMarker`.
fn mark(&self, sketch: &mut Sketch, direction: DVec3, marker: Marker) -> bool {
    let Some(place) = self.place(direction) else {
        return false;
    };
    let radius = self.marker();
    sketch.circle(place, radius);
    match marker {
        Marker::Ahead => {
            for arm in [DVec2::X, DVec2::Y].map(|axis| axis * radius) {
                sketch.line([place - arm, place + arm]);
            }
        }
        Marker::Behind => sketch.circle(place, 0.15 * radius),
    }
    true
}

/// An arrow around the center that says to which side one has to turn for a
/// direction.
/// C++: `HUD::OffscreenDirMarker`.
fn point_to(&self, sketch: &mut Sketch, direction: DVec3, name: &str) {
    let seen = self.finder.view.attitude.inverse() * direction;
    // On the glass, y goes down.
    let toward = DVec2::new(seen.x, -seen.y).normalize_or(DVec2::X);
    let size = self.marker();
    let base = self.center() + toward * 7.0 * size;
    let side = toward.perp() * size;
    sketch.outline([base + toward * 3.0 * size, base + side, base - side]);
    let name_at = base - toward * 2.0 * size;
    sketch.write(name, name_at, Align::Middle, self.letter());
}
```

The arrow says which way to turn, but not how far. It disappears when the first of the two marks
comes into the window.

## The ladder that is not quite true

How far apart are the bars of the ladder? Ten degrees, of course. But how many pixels are ten
degrees?

The original takes the distance of the first bar, $f \tan 10°$, and repeats it. That is what a real
ladder looks like, and in the middle of the glass it is right. But the tangent of 30 degrees is not
three times the tangent of 10 degrees. Compare the true places with the equal steps, for a window
with 720 rows:

```text
bar    true    equal steps    points to
10°   136.1          136.1        10.0°
20°   281.0          272.3        19.4°
30°   445.7          408.4        27.9°
40°   647.8          544.5        35.2°
```

The last column is the direction to which a bar of the original points. The bar with the number 30
is at 27.9 degrees. This is no disaster, because most pilots use the bars near the nose. But the
other marks of the same display are true projections, and so the mark for prograde and the ladder
disagree at the edge of the window.

We draw every bar where its direction is. The code gives the bar a direction, and the glass does the
rest:

```rust
/// Bars every ten degrees above and below a plane. C++: `HUD::DrawLadderBar`.
// DIVERGES: the bars of the original have equal distances, and here every bar is
// where its direction is.
fn ladder(&self, sketch: &mut Sketch, level: Level) {
    let [azimuth, pitch] = level.angles(self.nose);
    let reach = (self.reach() / self.depth()).atan();
    // From far away the bars would be a spot of ink.
    if self.depth() * BAR.to_radians().tan() < 0.1 * self.reach() {
        return;
    }
    let number = |angle: f64| (angle.to_degrees() / BAR).floor() as i32;
    for bar in number(pitch - reach) + 1..=number(pitch + reach) {
        let elevation = f64::from(bar) * BAR;
        self.bar(sketch, level, [azimuth, elevation.to_radians()], bar);
    }
}
```

A bar is not only at the right place, it also has the right shape. All its points are directions, so
the bars at the edge become longer, and when you look to the side they tilt as real beams would:

```rust
// The lengths are those of the original in the middle of the glass, where the
// directions one unit away are as far from each other as the depth of the glass.
let half = 0.12 * self.size().x / self.depth();
let place = |x: f64, y: f64| {
    let direction = middle + half * (x * right + y * up);
    self.finder.direction(direction).map(DVec2::from)
};
```

> [!NOTE]
> **Different from the original.** Its ladder and its tape have equal steps. Ours are true
> projections. The difference is zero in the middle and grows to a few degrees at the edge. On the
> tape it is largest when the nose is far above the plane. Near the normal a turn of ten degrees
> around the orbit is only a small step, just as the lines of longitude on a globe come together at
> the pole. Our tape shows this, and it disappears when its numbers would touch each other.

## In Orbiter

`hud.cpp` is 2,100 lines long. There is a class for each of the three modes, and each of them can
draw in two ways. `Display` draws lines and letters onto a surface, which the virtual cockpit puts
onto its sheet of glass. `UpdateMesh` builds the same picture from textured triangles, for the other
cockpits. This is faster on the graphics cards of the time, but it means that everything exists
twice, and the two are not quite the same: the first draws retrograde as a cross, and the second as
a circle with a dot.

The third mode is for docking. It needs a radio that listens to the station, so it has to wait for
Chapter 14.

Some of the display belongs to the program, and some to the ship. A module can draw its own marks in
the callback `clbkDrawHUD`. The Delta-glider does so to warn of an open airbrake, or of a nose cone
that is still closed before a docking.

## In Rust

The original computes and draws in the same line of code. That is quick to write, but nobody can ask
afterwards what is in the picture. A test would have to look at pixels.

So we split it. A mode is a function that takes numbers and returns a drawing, and a drawing is only
a list:

```rust
/// A drawing. Its places are in pixels from the upper left corner, to the right and down.
#[derive(Clone, Debug, PartialEq)]
pub struct Sketch {
    /// The color for the next marks.
    pub ink: Ink,
    marks: Vec<(Ink, Mark)>,
}

/// Something in a drawing.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// A line from point to point.
    Line(Vec<DVec2>),
    /// An area with these corners, filled with color.
    Area(Vec<DVec2>),
    /// A few words.
    Words(Words),
}

/// Words at a place in a drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    /// The words themselves, in one row.
    pub text: String,
    /// The left end of the row, its middle or its right end, at half the height of a
    /// capital.
    pub at: DVec2,
    /// Which of the three.
    pub align: Align,
    /// The height of a capital letter.
    pub size: f64,
}

/// Where words are, seen from their place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Align {
    /// To the right of it: they begin there.
    #[default]
    Begin,
    /// On both sides of it.
    Middle,
    /// To the left of it: they end there.
    End,
}
```

The head-up display needs only lines and words. The areas are for the screens of the next chapter.

The orbit mode is short now. You can read it as a table of contents of the display:

```rust
/// The display in an orbit around a body with this name. C++: `HUD_Orbit::Display`.
pub fn orbit(glass: &Glass, motion: StateVector, center: &str) -> Sketch {
    let mut sketch = Sketch::new(glass.ink);
    glass.title(&mut sketch, "ORBIT", center);
    glass.mark_nose(&mut sketch);
    glass.show(&mut sketch, Side::Left, "OS", motion.velocity.length());
    glass.show(&mut sketch, Side::Right, "RAD", motion.position.length());

    let level = Level::of_orbit(motion);
    glass.ladder(&mut sketch, level);
    glass.tape(&mut sketch, level);

    let ahead = motion.velocity;
    let is_marked = glass.mark(&mut sketch, ahead, Marker::Ahead)
        || glass.mark(&mut sketch, -ahead, Marker::Behind);
    if !is_marked {
        glass.point_to(&mut sketch, ahead, "PG");
    }
    sketch
}
```

There is no window in it, no color of a screen and no engine. The function is in `orbiter-core`,
among the orbits and the time scales, and it can run on a computer without a graphics card.

**Letters are lines, too.** Bevy can draw text with real fonts. But then every painter of our list
would need to know fonts, and the letters would look different in each of them. The first displays
of this kind had no fonts either. Their electron beam could only draw lines from point to point, and
so the letters were lines. This is easy to copy. Each letter is on a small grid, and two digits name
a point of it:

```rust
('3', "0718384746354443321203 1535"),
('4', "32380444"),
('5', "480805354443321203"),
```

The `4` is one line: from (3, 2) up to (3, 8), then down to (0, 4) at the left, and to (4, 4) at the
right. The whole alphabet of 97 letters needs less than a hundred lines, and any width of the pen
and any size will do.

**Painting.** The program has one short function that puts a drawing over the scene. For every point
it asks the camera for the direction behind it, and draws the line two meters away in this
direction. This is a sheet of glass in the three-dimensional world:

```rust
/// Lines in front of everything else in the scene.
#[derive(Default, Reflect, GizmoConfigGroup)]
struct OnGlass;

/// Draws a sketch on a sheet of glass in front of the camera.
fn draw(sketch: &Sketch, finder: &Finder, lines: &mut Gizmos<OnGlass>) {
    /// The distance of the glass, in meters. What is nearer does not hide the lines:
    /// see `depth_bias` below.
    const DISTANCE: f64 = 2.0;
    for (Ink([red, green, blue]), stroke) in sketch.strokes() {
        let points = stroke.into_iter().map(|point| {
            let seen = finder.0.through(point.into());
            frame::direction(seen * DISTANCE)
        });
        lines.linestrip(points, Color::srgb_u8(red, green, blue));
    }
}

/// The lines have the same width on every screen.
fn choose_width(window: Single<&Window>, mut store: ResMut<GizmoConfigStore>) {
    /// The width in points. A screen may have several pixels for each of them.
    const WIDTH: f32 = 1.2;
    let (config, _) = store.config_mut::<OnGlass>();
    config.line.width = WIDTH * window.scale_factor();
    // In front of everything.
    config.depth_bias = -1.0;
    // These have a place in the room, and what is nearer hides them.
    let (config, _) = store.config_mut::<OnPane>();
    config.line.width = WIDTH * window.scale_factor();
}
```

`OnPane` is the same for the glass of a virtual cockpit, which has a real place in a room
(Volume 4, Chapter 3).

**Sitting inside.** Until now the camera had two ways to follow a target. It could fly with it, or
stand on a planet. The cockpit is the third, and the compiler shows us every `match` that has to
know it. A pilot has a seat, which is a part of the ship's design, and a head on a neck:

```rust
/// The head of a pilot in a seat.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Head {
    /// The direction in the axes of the ship. C++: `cphi`, `ctheta`.
    heading: Heading,
}

impl Head {
    /// How far a head can turn to the left and to the right, in radians.
    /// C++: `camdp_left`.
    const TURN: f64 = 0.8 * PI;
    /// How far it can look up and down.
    const NOD: f64 = 0.8 * FRAC_PI_2;

    /// Turns to the left and up, as far as a neck can. C++: `Camera::Rotate`.
    pub fn turn(&mut self, left: f64, up: f64) {
        let Heading { azimuth, elevation } = self.heading;
        self.heading = Heading {
            azimuth: (azimuth + left).clamp(-Self::TURN, Self::TURN),
            elevation: (elevation + up).clamp(-Self::NOD, Self::NOD),
        };
    }

    /// The view out of a ship, for a pilot whose eyes are at `seat` while they look
    /// ahead.
    /// C++: `Camera::SetCockpitDir`.
    pub fn view(&self, ship: &Target, seat: DVec3) -> View {
        /// The eyes, as seen from the joint of the neck, in meters.
        const EYES: DVec3 = DVec3::new(0.0, 0.1, 0.08);
        let turned = self.heading.rotation();
        let eyes = seat - EYES + turned * EYES;
        View {
            position: ship.position + ship.attitude * eyes,
            attitude: ship.attitude * turned,
        }
    }
}
```

The eyes are 10 centimeters above the joint of the neck and 8 centimeters in front of it. If you
turn your head, you move them. It is a small effect that the original has as well, and in a cockpit
with walls and window frames it makes the difference between a room and a photograph.

> [!NOTE]
> **Different from the original.** When you turn your head there, only the marks for directions stay
> in the view, and the ladder and the boxes disappear. Here everything stays: the ladder where it
> belongs in the world, and the boxes in the window, as if you wore the display on your helmet.

## At work

`ch09_marks` flies nowhere. It asks where prograde would be for a ship that is turned out of the
direction of flight:

```text
the nose: right, up    prograde is at
          0°    0°       640  360
          7°    6°       545  441
        -20°    0°       921  360
         45°    0°      -132  360  outside
        120°    0°    behind
```

The middle of the window is at (640, 360). If the nose is too far to the right and too high, the
mark is on the left and below. At 45 degrees it has left the window, and at 120 degrees the formula
has no answer.

Because the display is a list, everybody can paint it. The figure above is one painter. It turns the
lines into the drawing of a book. The example contains another, for a page of text. This is the same
ship as in the figure:

```text
34 lines and 11 words
                                           ORBIT EARTH
             |------|                                                        |------|
           OS|7.673k-                                                        |6.771MRAD




                                                    -----------|
                                      ----  +20  ----          |
                            |----------
                            |



                                                     -----------||
                                       -----  +10   -             20|  |
                               |-------            10|     |  |  |  |  |
                               |     0|     |  |  |  |  |  |  |  |  |
                             |  |  |  |  |  |-*|**|*-|
                          |  |  |  |  |       *    *
                                                                -----------
                                       |*             -----------
                                    ---|-------
                          ----------- *|-*


                                                                     |
                                                                 -----|
                                                   -10   -----
                                   | ---    -----
                                   |--
```

And here is the real thing, with a field of view of 90 degrees:

![The cockpit of the ShuttlePB at the beginning of the flight of Chapter 7. The Earth is below, and Mir is ahead on the right. The ladder stands on its side, because the plane of the orbit goes through the planet. The screens at the bottom come in the next two chapters.](../images/screens/ch09-cockpit.png)

Fly it yourself:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/first-flight.scn --cockpit
```

| Key | What it does |
|---|---|
| `F1` | into the cockpit, and out of it |
| `H` | the next mode of the display |
| `Ctrl`+`H` | the display off, and on again |
| `Alt`+`H` | the next color |
| arrow keys, or `Alt` with them | turn your head |
| `Home` | look ahead again |

Start with the ship as the scenario has it, with the nose forward and the Earth below, and press
`;`, the autopilot for the normal. The circle with the cross leaves the window to the side, the
ladder runs through the window, and in the end the nose is on the bar with the number +90, which is
a cross. Then turn to retrograde with `]`. When the nose is on the circle with the dot, the ship is
ready for a burn that brings it down.

Now load the scenario again, so that the nose points forward, and change to the surface mode with
`H`. The mark for the velocity is not on the nose any more, but a little to the left, by 0.7
degrees. Nothing is wrong. In orbit mode you see the velocity around the center of the Earth, and
here the velocity over its ground, which moves to the east itself. Exercise 3 computes the angle.

## How we know

The function returns a list, so a test can ask for the place of a mark and compare it with geometry.
This one turns the nose out of the direction of flight by 7 and 6 degrees. On a ball, the distance
between two such points is not $\sqrt{7^2 + 6^2}$. The cosine rule for a right angle says
$\cos c = \cos a \cos b$:

```rust
#[test]
fn prograde_is_where_the_ship_flies() {
    // The nose is 7 degrees too far to the right and 6 degrees too high: so the
    // marker is on the left and low.
    let glass = glass([7.0, 6.0, 0.0]);
    let place = glass.place(circle().velocity).expect("it is in front");
    let depth = 360.0 / 25_f64.to_radians().tan();
    let seen = (place - DVec2::new(640.0, 360.0)) / depth;
    // Toward the marker from the nose, by the rule for right-angled triangles on a
    // ball.
    let away = 7_f64.to_radians().cos() * 6_f64.to_radians().cos();
    assert!((seen.length().atan() - away.acos()).abs() < 1e-12);
    assert!(seen.x < 0.0 && seen.y > 0.0, "{seen}");
}
```

The ladder is checked at the places where its bars have to be, and at the pole, where the numbers
have to go down again on the other side:

```rust
#[test]
fn the_ladder_counts_from_the_orbit() {
    let sketch = orbit(&glass([0.0, 6.0, 0.0]), circle(), "Earth");
    let depth = 360.0 / 25_f64.to_radians().tan();
    for (bar, degrees) in [("-10", -16.0_f64), ("+10", 4.0), ("+20", 14.0)] {
        let place = place_of(&sketch, bar).expect("it is on the glass");
        let height = 360.0 - depth * degrees.to_radians().tan();
        assert!((place - DVec2::new(640.0, height)).length() < 1e-9, "{bar}");
    }
    // The normal is up. Whoever looks there from the plane sees the ladder's end.
    let sketch = orbit(&glass([0.0, 88.0, 0.0]), circle(), "Earth");
    let bars = ["+70", "+80", "+90"].map(|bar| place_of(&sketch, bar).is_some());
    assert_eq!(bars, [true; 3]);
    assert_eq!(
        words(&sketch)
            .iter()
            .filter(|words| words.text == "+80")
            .count(),
        2
    );
}
```

There is a check without a test, too. In the surface mode, look at the edge of the Earth in the
flight above, with `--fov 90 --hud surface`. From a height of 2,000 kilometers, the line of sight to
the edge touches the ground at a right angle to the radius, so it goes down by
$\arccos(6371/8371) = 40.4$ degrees. The bar with the number −40 lies on the edge. The graphics card
has drawn the planet and our formula has drawn the bar, and the two know nothing of each other.

## What it leaves out

- The docking mode with its gates (Chapter 14).
- The speed in the air, the height above hills and the arrow to a surface base (Volume 3).
- The key for another reference than the planet around which the ship flies, `Ctrl`+`R` as in the
  original. The button `HUD` of the Orbit MFD can set one, too (Chapter 11).
- The brightness of the display, and marks that a ship adds itself.
- The walls of a cockpit. You sit in a ship that you cannot see (Volume 4).

## Summary

- A direction becomes a point on the glass by a division: $x = f\thinspace d_x/d_z$. What is behind the eye
  has no place.
- The length of the vector does not matter, so a velocity can be marked directly.
- A plane and a direction in it name every direction with two angles. In orbit these are the orbital
  plane and prograde, and above the ground the horizon and north.
- Equal steps of $\tan 10°$ are right near the nose, and two degrees wrong at 30 degrees.
- A display that is a list of lines and words can be tested, printed and painted. How it is painted
  is somebody else's problem.

## Exercises

1. The window has 720 rows. How many pixels are between the nose and a mark that is 10, 20 or 60
   degrees away, for a field of view of 50, 20 and 90 degrees? For which of them is the mark inside
   of a window with 1,280 columns? *Hint:* the first step is $f$.
2. From how high do you see the edge of the Earth one bar below the horizon, at −10 degrees? And how
   far below the horizon is it from the International Space Station? *Hint:* the radius to the edge
   and the line of sight form a right angle.
3. The mark for the velocity is not at the same place in the two modes. How large is the angle at
   most, for an orbit at 400 kilometers over the equator, for one like that of the Space Station and
   for one over the poles? *Hint:* at this height, the frame that turns with the ground moves to the
   east with 494 meters per second. Subtract vectors.
4. Look at the display in the figure again. The pilot wants to have the nose on the circle with the
   cross and the ladder upright. In which order would you turn: bank first, or nose first? Try both
   in the simulator.
5. Add a mark for the Sun. *Hint:* you do not have to change the library. `orbit` returns a
   `Sketch`, and it takes more lines.
