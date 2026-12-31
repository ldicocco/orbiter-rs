# Chapter 2 · Panels

A pilot pulls the lever for the landing gear. The lever moves down in its slot, three green lamps
begin to blink, and 6.7 seconds later they stay on. For us, this is a picture of a lever, a click of
a mouse, and a number in a ship that somebody else computes. The program has to know that the mouse
was over the lever and not over the window beside it. It has to tell the ship. Then the picture has
to follow the ship, and not the mouse: if the gear is lowered with the key `G`, the lever moves,
too.

The Delta-glider has 55 switches, levers and instruments on two flat panels, and a hand can do
something at 96 places. If each of them needs a page of code, the cockpit is larger than the ship.
In the original it nearly is: every switch there is a class of its own. This chapter looks for the
few things that all these classes have in common, and writes down the rest as data.

**In this chapter you will learn:**

- how a flat panel can be a mesh, and why that is cheap
- how to flip a switch without moving it
- how to describe an instrument with two lists: what it shows, and what a hand does there
- how a scale can be uncovered by two triangles
- how a point in the window becomes a point on the panel, and back
- how two cameras draw one picture

![The main panel of a Delta-glider on the ground at Cape Canaveral, pulled up as far as it goes. The displays, the horizon, the compass and the fuel gauges show the state of the ship.](../images/screens/ch02-panel.png)

## A picture with holes

The main panel is 1280 units wide and 572 high. The original was made for screens with this width,
and a unit was a pixel. The panel is a mesh, like the ship itself, but a flat one with 314
triangles. Two of them are the large gray plate. It has holes, in which the picture is transparent,
and behind the holes there are instruments. In front of the plate there are switches and levers.

A few hundred triangles are nothing for a graphics card that draws a planet at the same time. So
nobody has to decide which part of the panel has to be painted again. The card draws all of it, in
every frame, from a picture that it has had in its memory since the beginning. What the program
sends is only what is new, and that is astonishingly little.

![The main panel as the program sees it, with colors for what a hand does at a place. Where two levers or two pedals are side by side, the darker strip in the middle belongs to both.](../images/ch02-areas.svg)

## One picture, many switches

A switch on the panel is a rectangle of two triangles. Each of its four corners has a place on the
panel and a place on the picture. The picture has the switch three times: down, in the middle and
up. To flip it, the program leaves the corners where they are, and tells them to show another piece
of the picture.

![The picture has every position of every switch. The panel shows a part of it, and the part changes.](../images/ch02-atlas.svg)

A lamp works in the same way, with a dark piece and a lit one. So does a tape: the window stays
where it is, and the piece that it shows slides over a long strip with numbers. On the tape for the
vertical speed, 15 pixels stand for 10 meters per second. At a vertical speed $v$, the middle of the
window has to show the pixel

$$
y = y_0 - \frac{15}{10}\thinspace v,
$$

where $y_0$ is the place of the zero. That is one multiplication for an instrument that looks as if
it had a motor.

Only what really travels moves its corners on the panel. That gives six kinds of change, and with
them we can describe everything that is not a real drawing:

```rust
/// What some corners of a mesh do when a value changes.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// They show another piece of the picture. The first one is for the value `from`, the
    /// next one for a value that is larger by one, and so on. Each says how far it is away,
    /// as a part of the whole picture, from the piece in the file.
    Picture {
        /// The value of the first piece.
        from: f64,
        /// How far the pieces are away.
        pieces: Vec<DVec2>,
    },
    /// Four of them show a letter. The first one of a list is for the value 0, and
    /// each has its left and its right edge, as parts of the picture. For all other
    /// values, the place stays empty, as in the file.
    Letter(Vec<[f64; 2]>),
    /// They move straight, by `way` for a value of 1.
    Slide {
        /// How far, and where.
        way: DVec3,
        /// The value at which they are where the file has them.
        rest: f64,
    },
    /// The same for a lever that can be pushed and pulled. At zero it sits in a notch.
    Lever {
        /// The way out of the notch when somebody pushes it.
        notch: DVec3,
        /// From there on, the ways for the values 1 and −1.
        ways: [DVec3; 2],
    },
    /// They turn around a hinge, by `angle` radians for a value of 1.
    Turn {
        /// A place on the axis.
        hinge: DVec3,
        /// The direction of the axis.
        axis: DVec3,
        /// How far.
        angle: f64,
        /// The value at which they are where the file has them.
        rest: f64,
    },
    /// The same on a flat panel for something that sticks out of it, such as a lever on a
    /// drum. Its corners are where they are in space for a value of 0, and the panel shows
    /// them where an eye sees them. The axis goes to the right.
    Drum {
        /// A place on the axis.
        hinge: DVec3,
        /// How far.
        angle: f64,
        /// The eye in front of the panel, whose surface is at zero.
        eye: DVec3,
    },
}

impl Change {
    /// Changes corners that are still as the file has them.
    pub fn apply(&self, value: f64, corners: &mut [Corner]) {
        match self {
            Self::Picture { from, pieces } => {
                let place = (value - from).round().max(0.0) as usize;
                let Some(&shift) = pieces.get(place) else {
                    return;
                };
                for corner in corners {
                    corner.picture += shift;
                }
            }
            Self::Letter(letters) => {
                if let Some(edges) = letters.get(value as usize) {
                    // The corners at the left and at the right take turns.
                    for (corner, x) in corners.iter_mut().zip(edges.iter().cycle()) {
                        corner.picture.x = *x;
                    }
                }
            }
            Self::Slide { way, rest } => shift(corners, (value - rest) * *way),
            Self::Lever { notch, ways } => match value {
                0.0 => {}
                value if value > 0.0 => shift(corners, notch + value * ways[0]),
                value => shift(corners, -notch - value * ways[1]),
            },
            Self::Turn {
                hinge,
                axis,
                angle,
                rest,
            } => {
                // The original's frame is left-handed, and so are its rotations.
                let turn = DQuat::from_axis_angle(*axis, (value - rest) * angle);
                for corner in corners {
                    corner.place = hinge + turn * (corner.place - hinge);
                    corner.normal = turn * corner.normal;
                }
            }
            Self::Drum { hinge, angle, eye } => {
                let turn = DQuat::from_rotation_x(value * angle);
                for corner in corners {
                    let place = hinge + turn * (corner.place - hinge);
                    let share = eye.z / (eye.z - place.z);
                    corner.place = (eye + share * (place - eye)).with_z(0.0);
                }
            }
        }
    }
}

fn shift(corners: &mut [Corner], way: DVec3) {
    for corner in corners {
        corner.place += way;
    }
}
```

The first four are enough for the panel of this chapter. `Letter` is for three small displays with
green digits: the digits have different widths in the picture, and so the corners cannot simply jump
from one to the next. `Turn` is for the next chapter, in which the same switches stand in a room,
and `Drum` for the levers of another ship (Chapter 4).

## An instrument as data

What is a switch, then? It shows something, and it does something. These are two lists, and one of
them may be empty: nobody can press the horizon, and the buttons beside a display never move.

```rust
/// The panels of a ship. The first one is that with which a flight begins.
/// C++: `VESSEL2::clbkLoadPanel2D`.
#[derive(Component, Clone, Debug)]
pub struct Panels(pub Arc<[Panel]>);

/// A panel in front of the pilot. The unit of its mesh is a pixel.
#[derive(Clone, Debug)]
pub struct Panel {
    /// The mesh, and what lives on it.
    pub console: Console,
    /// Its width and its height.
    pub size: DVec2,
    /// Where in the window it is.
    pub edge: Edge,
    /// The panels to the left, to the right, above and below.
    pub neighbors: [Option<usize>; 4],
}

/// A place on a flat panel that blinks, so that a pupil finds it: its corners at the upper
/// left, the upper right, the lower left and the lower right, in pixels of the panel.
/// C++: `Pane::SetPanel2DBlink`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Highlight(pub Option<[DVec2; 4]>);

/// A mesh with instruments, and everything that moves on it or can be touched.
#[derive(Clone, Debug, Default)]
pub struct Console {
    /// The mesh, without the folder of all meshes.
    pub mesh: Form,
    /// The groups of the mesh that show the displays.
    pub screens: Vec<(Side, usize)>,
    /// Groups that nobody shall see.
    pub hidden: Vec<usize>,
    /// The switches, levers and instruments.
    pub elements: Vec<Element>,
    /// The places for texts.
    pub sheets: Vec<Sheet>,
}

/// A switch, a lever or an instrument. C++: `PanelElement`.
#[derive(Clone, Debug, Default)]
pub struct Element {
    /// What a hand does, and where.
    pub touch: Vec<(Area, Act)>,
    /// What moves.
    pub parts: Vec<Part>,
}

/// Some corners of the mesh that show something together.
#[derive(Clone, Debug)]
pub struct Part {
    /// The group in the mesh.
    pub group: usize,
    /// The corners in this group. The end can be beyond the last one.
    pub corners: Range<usize>,
    /// What they show.
    pub shows: Shows,
}

/// What some corners show.
#[derive(Clone, Debug)]
pub enum Shows {
    /// A number, by a change of all these corners.
    Value(Reading, Change),
    /// Something more difficult.
    Face(Face),
}
```

A `Part` connects some corners of the mesh with a number that can be read from the ship. A `Reading`
says which number, for example the position of a door, the level of an engine or the contents of a
tank. The other list connects a place with an `Act`:

```rust
/// What a hand does at a place of a panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Something at once.
    Order(Order),
    /// Something at once, and as long as the hand is there again and again, faster and
    /// faster.
    Repeat(Order),
    /// Something as long as it is there.
    Hold(Control),
    /// Presses the button of a display.
    Press(Side, Knob),
    /// Presses one of the few buttons below a display.
    PressBelow(Side, usize),
    /// Shows what these buttons do besides, see [`press_page`].
    Page(Side),
    /// Moves the lever of one engine, or of all.
    Pull(Grip),
    /// Turns the knob of a light as long as it is there, by a part of its way in each
    /// second.
    Dim(Dimmer, f64),
    /// Changes a number of the autopilot for the atmosphere as long as it is there: up for
    /// 1, and down for −1.
    Wish(Goal, f64),
}

/// Where a lever goes when a hand takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grip {
    /// The lever.
    pub lever: Lever,
    /// The number of the engine, if every engine has its own lever.
    pub engine: Option<usize>,
    /// The parts of the height at which it is at 1, at 0, still at 0, and at −1.
    pub marks: [f64; 4],
}

impl Grip {
    /// The value of the lever for a hand at a part of the height.
    fn value(&self, height: f64) -> f64 {
        let [full, idle, back, end] = self.marks;
        if height < idle {
            ((idle - height) / (idle - full)).min(1.0)
        } else if height > back {
            -((height - back) / (end - back)).min(1.0)
        } else {
            0.0
        }
    }
}
```

There are only nine of them. An order happens at once, like opening a door, and with `Repeat` it
happens again and again while the button is held, which only the ship of Chapter 4 needs. A brake
pedal works as long as somebody stands on it. A button of a display goes to the display. The ship of
Chapter 5 has only a few buttons below each display. One act presses them, and another one shows
what they do besides. A lever follows the hand, until the hand lets go. The knob of a light, which
only the room of the next chapter has, turns as long as it is held. And a wish is a number for an
autopilot, which grows faster and faster while the hand is there (Chapter 11).

Now the controls of the Delta-glider are a table. This is the part for the two dials, the trim, the
air brake and the wheel brakes:

```rust
/// Dials, wheels and pedals: what a pilot needs to steer.
fn controls() -> [Element; 5] {
    let dial = |left: f64, dial, reading, first: usize| {
        let turns = [Order::Previous(dial), Order::Next(dial)].map(Act::Order);
        Element::touched(sides([left, 69.0, left + 40.0, 113.0], turns)).showing(
            ABOVE,
            first..first + 4,
            reading,
            pieces(0.0, [[0.0, 0.0], [40.0, 0.0], [80.0, 0.0]]),
        )
    };
    let trim = [Control::Lower(Lever::Trim), Control::Raise(Lever::Trim)];
    let brake =
        [Turn::Close, Turn::Open].map(|turn| Order::Operate(Device::AirBrake, turn));
    // The middle belongs to both pedals.
    let pedals = Area::flat([1221.0, 494.0, 1273.0, 557.0]);
    let pedals = [
        (pedals.part([0.0, 0.0, 38.0 / 52.0, 1.0]), Wheel::Left),
        (pedals.part([15.0 / 52.0, 0.0, 1.0, 1.0]), Wheel::Right),
    ];
    let pedal = || pieces(0.0, [[0.0, 0.0], [0.0, 77.0]]);
    [
        dial(100.0, Dial::Thrusters, Reading::Thrusters, 0),
        dial(23.0, Dial::Rudders, Reading::Rudders, 4),
        Element::touched(halves([87.0, 299.0, 107.0, 359.0], trim.map(Act::Hold)))
            .showing(ABOVE, 60..64, Reading::Trim, slide(24.0, 0.0)),
        Element::touched(halves([138.0, 299.0, 158.0, 359.0], brake.map(Act::Order)))
            .showing(
                ABOVE,
                64..68,
                Reading::Goal(Device::AirBrake),
                slide(48.0, 0.5),
            ),
        Element::touched(
            pedals.map(|(area, wheel)| (area, Act::Hold(Control::Brake(wheel)))),
        )
        .showing(ABOVE, 106..108, Reading::Brake(Wheel::Left), pedal())
        .showing(ABOVE, 110..112, Reading::Brake(Wheel::Right), pedal()),
    ]
}
```

The numbers are pixels, and they come from the source code of the original, where they are spread
over sixteen files. `sides` cuts an area into a left and a right half, `halves` into an upper and a
lower one, and `slide` and `pieces` make a `Change`.

Note what is *not* in this table. No switch knows its own state. The dial for the thrusters does not
remember that it was turned. It asks the ship in every frame, and if the pilot has used the
keyboard, the dial is right all the same. A program with two copies of a truth needs code that keeps
them equal, and sooner or later somebody forgets to call it.

> [!NOTE]
> **Different from the original.** The original has a class for each kind of switch, with functions
> for drawing it in two dimensions and in three, for the mouse in two dimensions and in three, and
> for the beginning. Ours are values of one type. We thought about a file format for them, too, but
> a Rust table is checked by the compiler, and nobody had asked for another language yet. Plugins
> will (Chapter 10).

## The real drawings

Some instruments do more than one simple change. The horizon turns, slides and is cut off at a round
scale. The compass turns and has a needle that shows how far the ship is beside its course. The tape
for the angle of attack has an end that can come into its window. For these, the original computes
all corners with formulas, and so do we.

The nicest one is the display for the turns, on the right side. It has nine round scales, and a
scale is not drawn up to the needle. It is always there, complete and lit, and a dark cover with two
triangles hides the rest. To show an angle, two corners of the cover have to move:

```rust
/// Half of a round scale lies below a cover that has two triangles. Two of its corners move
/// along the edge of a square, and so the edge of the cover turns like a needle.
/// C++: `AngRateIndicator::UncoverScale`.
fn uncover(angle: f64, half: usize, scale: &mut [Corner]) {
    let center = scale[6].place;
    let [end, corner] = [3 * half, 3 * half + 1];
    let ahead = scale[end].place - center;
    let aside = scale[corner].place - scale[end].place;
    if angle <= FRAC_PI_4 {
        scale[end].place = center + ahead + aside * angle.tan();
    } else {
        let place = center + aside + ahead * (FRAC_PI_2 - angle).tan();
        scale[end].place = place;
        scale[corner].place = place;
    }
}
```

The edge of the cover goes from the center of the scale to a point on the border of a square. If the
square has the half side $a$, this point is $a\tan\varphi$ away from the middle of its side, as long
as the angle $\varphi$ is less than 45°. At 45° it has reached the corner of the square. From there
it goes on along the next side, and its distance from the middle of that side is
$a\tan(90°-\varphi)$. The corners walk along a square, but the edge between them turns like the hand
of a clock.

## Letters

There are texts on the panel: the names beside the buttons of the displays, the kilograms in the
tanks, the pressures in the cabin. The original has a picture with all digits and copies them, one
by one, into another picture. We already have something better. A `Sketch` is a list of lines and
letters, and a `Canvas` paints it with as many pixels as the screen has at this place
(Volume 2, Chapter 10). The displays are painted in this way, and the texts are too. They are only
on another ground: a display is black where nothing is drawn, and a text is on glass.

What does a dark green pixel at the edge of a letter mean? The line covers only a part of it. On
black, less light comes from there. On glass, the wall behind shows through. So the opacity of a
pixel is its light, that of the brightest of its three colors, and the color itself becomes as
bright as possible:

```rust
/// The bytes of a glass for a graphics card that puts it before another picture. Where
/// nothing is drawn, everybody sees what is behind the glass.
pub fn glass(&self) -> Vec<u8> {
    let mix = |&[red, green, blue, cover]: &[u8; 4]| {
        let light = [red, green, blue].map(light_of);
        // Light covers as much as it shines. An area covers everything.
        let cover = f64::from(cover) / 255.0;
        let opacity = light.into_iter().fold(cover, f64::max);
        if opacity == 0.0 {
            return [0; 4];
        }
        let [red, green, blue] = light.map(|part| number_of(part / opacity));
        [red, green, blue, (255.0 * opacity).round() as u8]
    };
    self.pixels.iter().flat_map(mix).collect()
}
```

The dark green pixel becomes a bright green one that covers only a little. On black it looks as
before. On the gray panel it looks right, too, and a dark green one would have looked like dirt.

There are two traps. The number of a color is not its light. Half of the number is only a fifth of
the light, because screens and eyes work like that, and the graphics card mixes light and not
numbers. `light_of` is the standard formula for it:

```rust
/// The light of a pixel whose color has this number, from 0 to 1. Half the number is
/// about a fifth of the light: this is the standard sRGB.
fn light_of(number: u8) -> f64 {
    match f64::from(number) / 255.0 {
        dark if dark <= 0.04045 => dark / 12.92,
        part => ((part + 0.055) / 1.055).powf(2.4),
    }
}

/// The number for a light from 0 to 1, the other way round.
fn number_of(light: f64) -> u8 {
    let part = if light <= 0.0031308 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    };
    (255.0 * part).round() as u8
}
```

And not every dark pixel is an edge. Some sketches have filled areas, for example the green in a
tank, and dark green paint does not let the wall through. So the canvas counts for each pixel how
much of it an area covers, and `cover` wins if it is larger than the light.

## From the window to the panel

A window can have any size. At first, the panel is as wide as the window, so its scale is
$s = W/1280$. Its lower third hangs below the edge, because a pilot needs the window more often than
the fuel gauges. The arrow keys pull it up and down. If the upper left corner of the panel is at
$\mathbf{o}$, a point of the panel is seen at

$$
\mathbf{p}_\text{window} = \mathbf{o} + s\thinspace \mathbf{p}_\text{panel}
\quad\text{and so}\quad
\mathbf{p}_\text{panel} = \frac{\mathbf{p}_\text{window} - \mathbf{o}}{s}.
$$

The left formula is for drawing, and the right one for the mouse. It is worth having both in one
type, because the worst error of a panel is a button that is not where it seems to be.

```rust
/// At which edge of the window a flat panel hangs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    /// At the upper one.
    Top,
    /// At the lower one. So many units of the panel are below it at first.
    Bottom(f64),
}

/// A flat panel and the window in which it hangs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hanging {
    /// The width and the height of the panel.
    pub size: DVec2,
    /// Its edge.
    pub edge: Edge,
    /// The width and the height of the window.
    pub window: DVec2,
}

/// Where the panel is. C++: `Panel2D::x0`, `y0`, `panelscale`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Its upper left corner in the window.
    pub origin: DVec2,
    /// How large one of its units is there.
    pub scale: f64,
}

/// How much larger a panel becomes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zoom {
    /// The factor.
    pub factor: f64,
    /// What is at this place of the window stays there.
    pub around: DVec2,
}

impl Default for Zoom {
    fn default() -> Self {
        Self {
            factor: 1.0,
            around: DVec2::ZERO,
        }
    }
}

impl Hanging {
    /// At first, the panel is as wide as the window. C++: `Panel2D::SetBackground`.
    pub fn first(&self) -> Placement {
        let scale = self.window.x / self.size.x;
        let top = match self.edge {
            Edge::Top => 0.0,
            Edge::Bottom(below) => self.window.y + (below - self.size.y) * scale,
        };
        self.kept(Placement {
            origin: DVec2::new(0.0, top),
            scale,
        })
    }

    /// The panel shifted, and then larger or smaller. C++: `Panel2D::Move`,
    /// `SetActiveScale`.
    pub fn moved(&self, now: Placement, way: DVec2, zoom: Zoom) -> Placement {
        /// How much larger than the window the panel can become.
        const LARGEST: f64 = 3.0;
        let fits = self.window.x / self.size.x;
        let scale = (now.scale * zoom.factor).clamp(fits, LARGEST * fits);
        let origin = now.origin + way;
        self.kept(Placement {
            origin: zoom.around - (zoom.around - origin) * (scale / now.scale),
            scale,
        })
    }

    /// The panel can leave the window through its own edge, but there is never a gap
    /// between the two.
    fn kept(&self, Placement { origin, scale }: Placement) -> Placement {
        let size = self.size * scale;
        let across = [(self.window.x - size.x).min(0.0), 0.0];
        let [highest, lowest] = match self.edge {
            Edge::Top => [-size.y, 0.0],
            Edge::Bottom(_) => [self.window.y - size.y, self.window.y],
        };
        Placement {
            origin: DVec2::new(
                origin.x.clamp(across[0], across[1]),
                origin.y.clamp(highest, lowest),
            ),
            scale,
        }
    }
}

impl Placement {
    /// The place on the panel that is at a place of the window.
    pub fn on_panel(&self, place: DVec2) -> DVec2 {
        (place - self.origin) / self.scale
    }
}
```

`kept` contains the rules of the edge. The main panel may leave the window downward, and the
overhead panel upward, but there must never be a gap between a panel and its edge. `Zoom` makes a
panel larger, and keeps what is under the pointer in its place (Exercise 4).

> [!NOTE]
> **Different from the original.** In Orbiter, `Ctrl` and the mouse wheel let the panel glide from
> one size to another, and there are only these two. Here every notch of the wheel makes it a little
> larger or smaller, up to three times the width of the window. In the original the arrow keys
> always belong to the panel, and `Alt` with the arrow keys turns the head. Without a panel, our
> arrow keys turn the head as well.

### A finger is a ray

We could now compare the point with rectangles, and be done. But the next chapter puts the same
switches into a room, where they stand at an angle and one can be behind another. So a hand is not a
point here. It is a ray from an eye, and an area is a flat piece in space with straight sides:

```rust
/// Where a hand points: along a line from the eye.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// The eye.
    pub from: DVec3,
    /// The direction of the finger.
    pub way: DVec3,
}

impl Ray {
    /// Straight onto a place of a flat panel.
    pub const fn onto(place: DVec2) -> Self {
        Self {
            from: DVec3::new(place.x, place.y, -1.0),
            way: DVec3::Z,
        }
    }
}

/// A flat piece of a panel that a hand can touch, with straight sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    /// Its upper left corner.
    pub corner: DVec3,
    /// From there to the upper right corner.
    pub right: DVec3,
    /// From there to the lower left one.
    pub down: DVec3,
}

impl Area {
    /// On a flat panel, between its left, upper, right and lower edges.
    pub const fn flat([left, top, right, bottom]: [f64; 4]) -> Self {
        Self {
            corner: DVec3::new(left, top, 0.0),
            right: DVec3::new(right - left, 0.0, 0.0),
            down: DVec3::new(0.0, bottom - top, 0.0),
        }
    }

    /// Somewhere in a room, between its upper left, upper right and lower left corners.
    pub fn between([corner, right, down]: [DVec3; 3]) -> Self {
        Self {
            corner,
            right: right - corner,
            down: down - corner,
        }
    }

    /// A square around a button that is pressed along an axis.
    // DIVERGES: the original has balls around round buttons.
    pub fn around(center: DVec3, axis: DVec3, radius: f64) -> Self {
        let right = axis.any_orthonormal_vector() * radius;
        let down = axis.normalize().cross(right);
        Self {
            corner: center - right - down,
            right: 2.0 * right,
            down: 2.0 * down,
        }
    }

    /// A part of it, between edges that are parts of its width and height.
    pub fn part(&self, [left, top, right, bottom]: [f64; 4]) -> Self {
        Self {
            corner: self.corner + left * self.right + top * self.down,
            right: (right - left) * self.right,
            down: (bottom - top) * self.down,
        }
    }

    /// Its upper and its lower half.
    pub fn halves(&self) -> [Self; 2] {
        [[0.0, 0.0, 1.0, 0.5], [0.0, 0.5, 1.0, 1.0]].map(|part| self.part(part))
    }

    /// Its left and its right half.
    pub fn sides(&self) -> [Self; 2] {
        [[0.0, 0.0, 0.5, 1.0], [0.5, 0.0, 1.0, 1.0]].map(|part| self.part(part))
    }

    /// Where a ray meets the plane of the area: how far away, and at which part of the
    /// width and of the height. A ray along the plane does not meet it.
    pub fn meet(&self, ray: Ray) -> Option<(f64, DVec2)> {
        let normal = self.right.cross(self.down);
        let slant = normal.dot(ray.way);
        let away = normal.dot(self.corner - ray.from) / slant;
        if slant == 0.0 || away < 0.0 {
            return None;
        }
        let place = ray.from + away * ray.way - self.corner;
        let across = place.cross(self.down).dot(normal);
        let along = self.right.cross(place).dot(normal);
        Some((away, DVec2::new(across, along) / normal.length_squared()))
    }

    /// The same, if the ray meets the area itself.
    pub fn hit(&self, ray: Ray) -> Option<(f64, DVec2)> {
        let inside = 0.0..1.0;
        self.meet(ray)
            .filter(|(_, place)| inside.contains(&place.x) && inside.contains(&place.y))
    }
}
```

Most of these functions only make an area, or cut one into halves. The work is done in `meet`, and
it is the oldest computation of computer graphics. A point of the ray is
$\mathbf{f} + t\thinspace \mathbf{w}$, and the plane of the area contains all points whose difference to the
corner $\mathbf{c}$ is perpendicular to the normal $\mathbf{n}$. Put the first into the second, and
solve for $t$:

$$
t = \frac{\mathbf{n}\cdot(\mathbf{c}-\mathbf{f})}{\mathbf{n}\cdot\mathbf{w}}.
$$

For a flat panel, the ray goes straight into the picture, and all this arithmetic gives back the $x$
and $y$ with which it began. It costs nothing that anybody could measure.

### Who is on top?

A click can mean three things: a button of the program, a switch, or the world behind the glass. The
order is the one in which things are in front of each other. If a window of the program is under the
pointer, the panel hears nothing. If the panel is there, the camera does not hear the left button,
and dragging a lever does not turn the head of the pilot. For that, there is the right button, which
always belongs to the camera. The owner of the pointer is chosen when the button goes down, and
stays the owner until it goes up. Otherwise a hand that pulls a lever beyond the end of its slot
would suddenly hold the sky.

## Two cameras

The scene is drawn by a camera with a perspective, with sunlight and an exposure. A panel needs none
of that. So it has a camera of its own, a flat one, which looks at nothing but the panel:

```rust
/// The flat camera in front of the scene, and everything that it sees.
#[derive(Component)]
#[require(OfFlight)]
pub(super) struct FlatCamera;

/// The scene and its lines are on layer 0.
const LAYER: RenderLayers = RenderLayers::layer(1);

pub(super) fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        FlatCamera,
        Camera2d,
        Camera {
            order: 1,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            // What this camera leaves transparent shows the picture of the other one.
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            ..default()
        },
        LAYER,
    ));
}

/// The flat camera works only while there is a panel. The texts and buttons of the program
/// belong to the camera that draws last, or the panel would hide them.
pub(super) fn switch_camera(
    shown: InWindow,
    scene: Single<(Entity, &RenderTarget), With<Camera3d>>,
    flat: Single<(Entity, &mut Camera), With<FlatCamera>>,
    mut commands: Commands,
) {
    let is_shown = matches!(shown.around(), Around::Panel(_));
    let (scene, target) = *scene;
    let (flat, mut camera) = flat.into_inner();
    if camera.is_active == is_shown {
        return;
    }
    camera.is_active = is_shown;
    let [first, last] = if is_shown {
        [scene, flat]
    } else {
        [flat, scene]
    };
    commands.entity(first).remove::<IsDefaultUiCamera>();
    commands.entity(last).insert(IsDefaultUiCamera);
    commands.entity(flat).insert(target.clone());
}
```

Everything in Bevy belongs to a layer, and a camera sees only its own. The number `order` says who
draws first. The second camera begins with a picture that is completely transparent, draws the panel
into it, and lays the result over that of the first one. Where the panel has a hole, the world
shines through.

The buttons and texts of the program have to be in front of both. Bevy draws them with one of the
cameras, and so they move to the one that comes last.

## Only what is new

In every frame, the program computes the corners of all groups that can move, and compares them with
those of the last frame. If they are equal, nothing happens:

```rust
/// Moves the needles, the switches and the levers.
fn arrange(
    world: &World,
    boards: Query<(&Board, &Children)>,
    parts: Query<&Moving>,
    mut commands: Commands,
) {
    for (board, children) in &boards {
        let Some(console) = board.around(world).console() else {
            continue;
        };
        let cockpit = Cockpit {
            world,
            ship: board.ship,
        };
        let dials = cockpit.dials();
        for &part in children {
            let Ok(moving) = parts.get(part) else {
                continue;
            };
            let mut corners = moving.shape.corners.clone();
            console.arrange(cockpit, &dials, moving.group, &mut corners);
            // Most switches stay where they are.
            if corners == moving.now {
                continue;
            }
            let (mesh, id) = (moving.shape.mesh(&corners), moving.mesh.id());
            commands.queue(move |world: &mut World| {
                if let Some(mut moving) = world.get_mut::<Moving>(part) {
                    moving.now = corners;
                }
                // An error means that the panel has just been taken away.
                let _ = world.resource_mut::<Assets<Mesh>>().insert(id, mesh);
            });
        }
    }
}
```

Is it worth the comparison? The example of this chapter counts. A hand moves the gear lever of a
glider in empty space, and 600 pictures follow:

```text
a hand moves the gear lever, and 60 pictures per second follow
  something is there: true
  after  0.02 s: 14 corners
  after  0.52 s: 12 corners
  after  1.00 s: 12 corners
  after  1.52 s: 12 corners
  after  2.02 s: 12 corners
  after  2.52 s: 12 corners
  after  3.02 s: 12 corners
  after  3.52 s: 12 corners
  after  4.02 s: 12 corners
  after  4.52 s: 12 corners
  after  5.02 s: 12 corners
  after  5.52 s: 12 corners
  after  6.02 s: 12 corners
  after  6.52 s: 12 corners
  after  6.68 s: 12 corners
  585 pictures with 0 new corners
   14 pictures with 12 new corners
    1 pictures with 14 new corners
```

In the first picture, two corners of the lever and the twelve of the three lamps change. After that
only the lamps do, twice in a second, until the gear is down. 585 of 600 pictures bring nothing at
all. In a real flight the horizon moves in every frame, but the levers and most of the switches do
not.

The original decides this in another way. Every area is registered with a sign that says when it has
to be painted again: always, after a click, when somebody asks for it, or never. That was necessary
when painting was expensive. It has a price. Whoever changes something in the ship has to remember
who shows it, and ask for it. We compute 699 corners too many instead, and nobody has to remember
anything.

## In Orbiter

There are two generations of panels in the original. The older one copies pieces of pictures into
the window. The newer one, with the function `VESSEL3::clbkLoadPanel2D`, uses a mesh, and
`Panel2D.cpp` moves it. We port the newer one. The Delta-glider uses it, and its subsystems register
their switches with `AddElement`. The base classes, which other ships use as well, are in
`Src/Vessel/Common/Instrument.cpp`. The instruments themselves are among the files of the
Delta-glider, such as `Horizon.cpp` and `InstrHsi.cpp`.

Our types are in three crates. `orbiter-core/src/panel.rs` knows how corners move and where a ray
meets an area. `orbiter-sim/src/panels.rs` connects them with a ship, and
`orbiter-sim/src/panels/glider.rs` is the table of the Delta-glider. `orbiter-view/src/panels.rs`
draws, with the flat camera in `panels/flat.rs`. The first three files need no window, and so
the tests need none either.

> [!NOTE]
> **Different from the original.** Some instruments show something else in rare moments. Just before
> north, the original writes the heading as 360 on the horizon and as 000 on the compass; we always
> write 000. The tape for the angle of attack follows at once, and not with 20 degrees per second.
> The torque is the one that explains the measured turn, whatever its reason was. And a ship that
> stands still has an angle of attack of zero, because on our springs it always trembles a little,
> and a needle would show the direction of the trembling. The gear lever listens along its whole
> slot; in Orbiter you have to take it where it is.

## At work

Start any scenario with a Delta-glider, go into the cockpit with `F1`, and press `F8`. The panel
replaces the two displays in the corners. Some scenarios begin with it, because their file has a
block `BEGIN_PANEL`.

- The arrow keys pull the panel up and down.
- `Ctrl` with the arrow up goes to the panel above the head, and `Ctrl` with the arrow down back.
- `Ctrl` with the mouse wheel makes the panel larger.
- `Alt` with the arrow keys turns the head, and so does dragging outside of the panel, or anywhere
  with the right button.

![The panel above the head of the pilot, in orbit. On the left there are the valves and the doors of the airlock with four pressures between them, on the right the lights and the radiator.](../images/screens/ch02-overhead.png)

Try the airlock of Chapter 1 again, this time with switches. The four numbers in the black field are
the pressures outside the hatch, in the cabin, in the lock and outside the lock. The lines above and
below the field show which valve and which door is between two of them.

On the command line, `--panel 0` begins behind the main panel and `--panel 1` behind the overhead
one.

## How we know

**The instruments.** The oracle runs the original's own code for the horizon, the compass, both
tapes and the scales for the turns, with many attitudes and speeds, and writes down where every
corner is. Ours are within 0.0002 pixels of them. The comparison found two errors in our port, which
nobody would have seen: a bar on the compass was one pixel too short, and the marks for the load of
the wings were half a pixel off at the end of their scale.

**The hand.** A test turns the dials to their ends and beyond, takes one lever, the other one, and
both together, and holds a lever while the hand wanders over the whole panel. Another one presses
the switch of the ladder, which has a spring, and lets it go.

**The table.** The numbers of the corners in the table have to fit to the meshes. A test reads the
files of the original and checks that every corner is there.

**The window.** A test computes the corners of the window on the panel, and another one makes the
panel larger and asks whether the point under the pointer is still the same.

## What it leaves out

- **Gimbals and the balance of the hover engines.** Their dials are on the panel, but they do
  nothing. Our engines cannot swing yet.
- **The program behind three of the small displays**, the autopilot for the atmosphere. They show
  and change its numbers, but the autopilot itself is a program in Lua. It flies in Chapter 11.
- **The pump of the cooling loop**, because there is no heat (Chapter 1).
- **The brightness of the head-up display.**
- **Other ships.** Those without a panel of their own have the cockpit of glass with two displays.

## Summary

- A flat panel is a mesh with one large picture. The graphics card draws it completely in every
  frame.
- Switches, lamps and tapes do not move. Their corners show another piece of the picture.
- An element of a panel has two lists: what it shows, and what a hand does there. It never remembers
  its own state, but asks the ship.
- A half-covered scale needs two corners that walk along a square.
- Drawing uses $\mathbf{o} + s\thinspace \mathbf{p}$, and the mouse uses the inverse. Both belong in one
  type.
- A hand is a ray, so that the same code works for a panel and for a room.
- Comparing the corners of two frames is simpler than remembering who has to be painted again.

## Exercises

1. A window is 1600 points wide and 900 high. The main panel has the scale 1.25, and its upper left
   corner is at $(0, 422.5)$. Which point of the panel is under the pointer at $(500, 700)$? Where
   in the window is the button at $(1085, 20)$ on the panel? *Hint:* Both formulas are above.
2. The window for the vertical speed shows 100 pixels of its tape. Which speeds can you see at the
   edges while the ship climbs with 12 meters per second? *Hint:* 15 pixels stand for 10 meters per
   second.
3. The lamps of the gear blink once in a second, and the gear needs 6.7 seconds. How often do they
   change? Compare with the output of the example. *Hint:* Count the first and the last change, too.
4. The panel becomes larger, from the scale $s$ to $s'$, and the point under the pointer
   $\mathbf{p}$ shall stay where it is. Where is the new corner $\mathbf{o}'$? Find the line in
   `Hanging::moved`. *Hint:* The pointer is over the same point of the panel before and after.
5. Programming: print a list of everything that a hand can do on the main panel, with the size of
   each place. Which one is the smallest? *Hint:* `Console::elements` and `Area` are all that you
   need.
6. Programming: how many corners change in a picture while the ship turns? Fire the thrusters for
   the pitch for a second, and count as in the example. *Hint:* `Pilot::hold` with
   `Control::Fire(Group::PitchUp)`, before every step.
