# Chapter 12 · Bases

Brighton Beach is a name, a longitude and a latitude, and below that a list: a hangar here, a tank
there, six landing pads around a hall, a monorail to a second hall in the distance. Someone wrote it
with a text editor many years ago. Since then, people have built hundreds of bases like that, on
planets and moons, and not one of them had to write a line of code.

Such a file is a small language for places. In this chapter we learn to read it. We build what it
describes, we put it on a round planet with mountains, and at the end we fly into a wall.

**In this chapter you will learn:**

- how a base describes places with meters instead of angles
- why a large base has to be bent
- how to read a list of objects, and what to do with a word that nobody knows
- how to make houses, barns and tanks from three strokes
- how a train that never brakes to zero arrives exactly on time
- what happens to a ship that hits a building

## Meters instead of degrees

An architect does not work with longitudes. A base has its own axes, and its file gives the place of
everything in meters:

```text
LPAD1
	POS 200 0 0
	ROT 270
	TEX Lpad01
	NAV 132.20
END
```

This is the first landing pad of Brighton Beach. It is 200 meters from the center of the base on the
$x$ axis, at the height 0, turned by 270 degrees, painted with the picture `Lpad01`, and it has a
radio transmitter on 132.20 MHz.

![Cape Canaveral, from the numbers in its file. The x axis points south, z points east, and y up.](../images/ch12-canaveral.svg)

The axes are unusual. $x$ points to the south, $y$ up, and $z$ to the east. Like all axes in Orbiter
they are left-handed: they come from the axes of the horizon, with east, up and north, by a quarter
turn about the vertical. The center is at the longitude $\lambda_0$ and the latitude $\phi_0$ of the
entry `Location`. On a planet with the radius $R$, a step of one meter to the south lowers the
latitude by $1/R$, in radians. A step to the east changes the longitude by more than that, because
the circles of latitude get smaller toward the poles:

$$
\phi = \phi_0 - \frac{x}{R}, \qquad \lambda = \lambda_0 + \frac{z}{R\cos\phi_0}.
$$

```rust
/// Where a base is on the globe of a body. C++: `Base::Rel_EquPos`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// The longitude and the latitude of its center, in degrees, as in the file.
    pub center: [f64; 2],
    /// The radius of the body, in meters.
    pub radius: f64,
}

impl Site {
    /// The place on the globe below a point of the base.
    pub fn below(&self, point: DVec3) -> Place {
        let [longitude, latitude] = self.center.map(f64::to_radians);
        Place {
            longitude: longitude + point.z / (self.radius * latitude.cos()),
            latitude: latitude - point.x / self.radius,
            radius: self.radius,
        }
    }

    /// How far the round body falls below the flat plane of the base.
    /// C++: `BaseObject::ElevCorrection`.
    pub fn fall(&self, point: DVec3) -> f64 {
        let distance = point.x.hypot(point.z);
        self.radius.hypot(distance) - self.radius
    }

    /// The axes of the base, if the ground at its center has this height. The parent is
    /// the frame of the body.
    pub fn frame(&self, height: f64) -> Frame {
        let center = Place {
            radius: self.radius + height,
            ..self.below(DVec3::ZERO)
        };
        let Frame { origin, rotation } = center.horizon();
        // The horizon has x to the east and z to the north.
        let quarter = DQuat::from_rotation_arc(DVec3::X, DVec3::NEG_Z);
        Frame {
            origin,
            rotation: rotation * quarter,
        }
    }
}
```

These formulas are those of a flat map. They are right near the center and get worse with the
distance, because $\cos\phi$ changes, too. Five kilometers away from the center of Cape Canaveral,
the error is less than two meters.

## A plane on a sphere

A plane touches a sphere at one point only. Everywhere else the sphere falls away below it. How far?
A radius of the planet, a line of the length $d$ on the plane and the line from the center of the
planet to its end are a right triangle:

$$
h = \sqrt{R^2 + d^2} - R \approx \frac{d^2}{2R}.
$$

The square makes the difference between a small base and a large one. For the pads around the hall
of Brighton Beach the fall is one centimeter. The ends of Cape Canaveral are another matter:

![How far the round Earth falls below a flat base, and three places of Cape Canaveral.](../images/ch12-curvature.svg)

Whoever puts a launch pad at the height 0 of the file gets one that floats two meters above the
marsh. In the early days, authors solved this by hand. They put distant objects a little lower, with
numbers from a pocket calculator. Later the language got an entry for it: with
`MapObjectsToSphere = TRUE`, the program does this work, and 0 is always the ground.

Then the ground got mountains (Chapter 8), and now nothing is level any more. So each object has to
find its own height. A building is moved up or down as a whole, by the height of the terrain at its
place. A runway or a landing pad cannot float with one end. It follows the ground with every corner.
All this is the work of `Land`. It knows the height of the terrain at each place and compares it
with the height at the center of the base:

```rust
/// The ground on which a base is built.
#[derive(Clone, Copy)]
pub struct Land<'a> {
    site: Site,
    follows_globe: bool,
    height: &'a dyn Fn(Place) -> f64,
    center: f64,
}

impl<'a> Land<'a> {
    /// The ground around a base. The function gives the height of the terrain at a place,
    /// in meters above the usual radius of the body.
    pub fn new(base: &Base, radius: f64, height: &'a dyn Fn(Place) -> f64) -> Self {
        let site = Site {
            center: base.location,
            radius,
        };
        Self {
            site,
            follows_globe: base.follows_globe,
            height,
            center: height(site.below(DVec3::ZERO)),
        }
    }

    /// How much higher the terrain is here than at the center of the base.
    pub fn rise(&self, point: DVec3) -> f64 {
        (self.height)(self.site.below(point)) - self.center
    }

    /// The height of the ground here, in the axes of the base. The globe falls away below
    /// the plane of a base.
    pub fn ground(&self, point: DVec3) -> f64 {
        self.rise(point) - self.site.fall(point)
    }

    /// How far an object is moved up from the place in the file.
    /// C++: `BaseObject::Setup`.
    pub fn lift(&self, point: DVec3) -> f64 {
        if self.follows_globe {
            self.ground(point)
        } else {
            self.rise(point)
        }
    }

    /// The axes of the base in the frame of the body.
    pub fn frame(&self) -> crate::frames::Frame {
        self.site.frame(self.center)
    }
}
```

`rise` is the mountain, `fall` is the sphere, and `ground` is both. If the base does not follow the
globe, `lift` leaves `fall` out, because the numbers in the file already have it.

> [!NOTE]
> **Different from the original.** The lamps along the runways are an exception from the exception.
> Many files still have the old corrections for them and set `MapObjectsToSphere`, too. The original
> corrects them twice, and its lamps can be twenty meters below the runway. Ours stand one meter
> above the ground, whatever the file says.

## A small language

These are the words that the language knows:

| Word | What it is |
|---|---|
| `BLOCK`, `HANGAR`, `HANGAR2`, `HANGAR3`, `TANK` | simple buildings, with a place, a size, an angle and pictures |
| `LPAD1`, `LPAD2`, `LPAD2A` | landing pads, with a number and perhaps a transmitter |
| `RUNWAY`, `RUNWAYLIGHTS`, `BEACONARRAY` | everything that goes from one end to the other |
| `TRAIN1`, `TRAIN2` | a monorail on the ground, and one that hangs |
| `SOLARPLANT` | solar panels that turn with the Sun |
| `MESH` | any mesh file |

In Rust this is an `enum`, and each variant has a type with its entries:

```rust
/// A place on the ground with a name, and what stands there.
#[derive(Clone, Debug, PartialEq)]
pub struct Base {
    /// Its name.
    pub name: String,
    /// The longitude and the latitude of its center, in degrees.
    pub location: [f64; 2],
    /// How far it reaches from there, in meters. C++: `size`.
    pub size: f64,
    /// The size of a typical object, in meters: it decides from how far we see something.
    pub object_size: f64,
    /// Whether the objects follow the round globe. If not, they stand on a plane.
    pub follows_globe: bool,
    /// The objects, in the order of the file.
    pub objects: Vec<Object>,
    /// Its radio beacons. The transmitters of pads and runways belong to these objects.
    pub beacons: Vec<Beacon>,
    /// Lines that mean nothing to us.
    // DIVERGES: the original skips such a line without a word. If it is the name of an
    // object, all objects that follow are missing, too.
    pub strange: Vec<Strange>,
}

/// A line that means nothing: its number and its text.
pub type Strange = (usize, String);

/// One entry of the list of objects. C++: `BaseObject`.
#[derive(Clone, Debug, PartialEq)]
pub enum Object {
    /// `BLOCK`, `HANGAR`, `HANGAR2`, `HANGAR3`, `TANK`.
    Building(Building),
    /// `LPAD1`, `LPAD2`, `LPAD2A`.
    Pad(Pad),
    /// `RUNWAY`.
    Runway(Runway),
    /// `RUNWAYLIGHTS`.
    RunwayLights(RunwayLights),
    /// `BEACONARRAY`.
    BeaconRow(BeaconRow),
    /// `TRAIN1`, `TRAIN2`.
    Train(Train),
    /// `SOLARPLANT`.
    Panels(Panels),
    /// `MESH`.
    Scenery(Scenery),
}
```

Our reader for files of settings (Volume 1, Chapter 10) knows blocks such as `BEGIN_OBJECTLIST`, but
in there the grammar is another one: a word alone on a line, then entries without a `=`, then `END`.
An iterator that two loops share is enough for it. The outer loop takes the word, and `take_while`
takes the lines up to the `END`:

```rust
impl Base {
    /// A base of which we know only the name and the place.
    fn bare(name: &str, location: [f64; 2]) -> Self {
        Self {
            name: name.to_owned(),
            location,
            size: 1000.0,
            object_size: 100.0,
            follows_globe: false,
            objects: Vec::new(),
            beacons: Vec::new(),
            strange: Vec::new(),
        }
    }

    /// Reads the text of a file. C++: `Base::Base`.
    pub fn read(text: &str) -> Result<Self, Mistake> {
        let config = Config::parse(text);
        let nowhere = Mistake {
            line: 1,
            text: "Location".to_owned(),
            problem: Problem::Numbers {
                wanted: 2,
                found: 0,
            },
        };
        let name = config.get("Name").map_or("", |name| name.value);
        let location = config.numbers("Location")?.ok_or(nowhere)?;
        let bare = Self::bare(name, location);
        let mut base = Self {
            size: config.number("Size")?.unwrap_or(bare.size),
            object_size: config.number("ObjectSize")?.unwrap_or(bare.object_size),
            follows_globe: config.flag("MapObjectsToSphere")?,
            beacons: Beacon::read(&config)?,
            ..bare
        };
        let mut lines = config.list("OBJECTLIST").into_iter().flatten().copied();
        let mut pads = 1..;
        while let Some(line) = lines.next() {
            let word = line.entry();
            let known = WORDS.iter().find(|(name, _)| word.is(name));
            let inside = lines.by_ref().take_while(|line| !line.is("END"));
            let (known, strange): (Vec<_>, Vec<_>) =
                inside.map(Line::entry).partition(|item| {
                    known.is_some_and(|(_, keys)| is_known(keys, item.key))
                });
            let object = Object::read(&word, &Fields(known), &mut pads)?;
            let word = object.is_none().then_some(&word);
            let strange = word.into_iter().chain(&strange);
            let text = |item: &Item| (item.line.number, item.line.text.to_owned());
            base.strange.extend(strange.map(text));
            base.objects.extend(object);
        }
        Ok(base)
    }
}

impl Object {
    /// An object from its first word and its entries. C++: `BaseObject::Create`.
    fn read(
        word: &Item,
        fields: &Fields,
        pads: &mut impl Iterator<Item = usize>,
    ) -> Result<Option<Self>, Mistake> {
        let building = |form| Building::read(form, fields).map(Self::Building);
        let mut pad = |form| Pad::read(form, fields, pads.next()).map(Self::Pad);
        Ok(Some(match &*word.key.to_ascii_uppercase() {
            "BLOCK" => building(Form::Block)?,
            "HANGAR" => building(Form::Barn)?,
            "HANGAR2" => building(Form::Gable(fields.number("ROOFH")?))?,
            "HANGAR3" => building(Form::Barrel)?,
            "TANK" => {
                building(Form::Tank(fields.count("NSTEP")?.unwrap_or(12).max(3)))?
            }
            "LPAD1" => pad(PadForm::Octagon)?,
            "LPAD2" => pad(PadForm::Square)?,
            "LPAD2A" => pad(PadForm::Target)?,
            "RUNWAY" => Self::Runway(Runway::read(fields)?),
            "RUNWAYLIGHTS" => Self::RunwayLights(RunwayLights::read(fields)?),
            "BEACONARRAY" => Self::BeaconRow(BeaconRow::read(fields)?),
            "TRAIN1" => Self::Train(Train::monorail(fields)?),
            "TRAIN2" => Self::Train(Train::suspended(fields)?),
            "SOLARPLANT" => Self::Panels(Panels::read(fields)?),
            "MESH" => return Ok(Scenery::read(fields)?.map(Self::Scenery)),
            _ => return Ok(None),
        }))
    }
}
```

`by_ref` is the important word here. Without it, `take_while` would keep the iterator for itself,
and the outer loop could not go on.

What should happen to a word that nobody knows? The original skips it without saying so. If it is
the name of an object, its loop ends there, and everything below is missing: a typing error in the
third line, and half of the base is not there. The author of an addon then sits before the screen
and wonders. We go on with the next object, and we remember what we did not understand. The program
shows these lines as warnings, with the name of the base and the number of the line. For this, the
reader needs a list of the words and their entries, and this list is the dictionary of the language
at the same time:

```rust
/// The words of the language: every object with the entries that it can have. A digit may
/// follow `TEX`, `ILS` and `RWSEG`.
const WORDS: [(&str, &str); 15] = [
    ("BLOCK", "POS SCALE ROT TEX COLLISION"),
    ("HANGAR", "POS SCALE ROT TEX COLLISION"),
    ("HANGAR2", "POS SCALE ROT TEX COLLISION ROOFH"),
    ("HANGAR3", "POS SCALE ROT TEX COLLISION"),
    ("TANK", "POS SCALE ROT TEX COLLISION NSTEP"),
    ("LPAD1", "POS SCALE ROT TEX COLLISION NAV"),
    ("LPAD2", "POS SCALE ROT TEX COLLISION NAV"),
    ("LPAD2A", "POS SCALE ROT TEX COLLISION NAV"),
    ("RUNWAY", "END WIDTH ILS NRWSEG RWSEG RWTEX"),
    ("RUNWAYLIGHTS", "END WIDTH COUNT PAPI VASI"),
    ("BEACONARRAY", "END COUNT SIZE COL"),
    ("TRAIN1", "END MAXSPEED SLOWZONE TEX COLLISION"),
    ("TRAIN2", "END HEIGHT MAXSPEED SLOWZONE TEX COLLISION"),
    ("SOLARPLANT", "POS SCALE SPACING GRID ROT TEX"),
    (
        "MESH",
        "FILE POS SCALE ROT TEX COLLISION WRAPTOSURFACE SHADOW OWNSHADOW UNDERSHADOWS \
         PRELOAD LPAD OWNMATERIAL",
    ),
];
```

Numbers can be wrong, too. A runway with four billion pieces would fill the memory before anybody
sees it. So nothing in a base comes more than 1000 times in a row, whatever the file says. The
original has no such limit, and no base that we know comes near it.

## Houses from three strokes

![The five buildings of the language, made of the triangles that the program draws.](../images/ch12-shapes.svg)

None of these buildings needs a mesh file. A block comes in all sizes: Cape Canaveral has more than
a hundred of them, and they differ only in their numbers and pictures.

A **part** is a heap of triangles with one picture:

```rust
/// Triangles of a base that have the same picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    /// The name of the picture, below the folder `Textures`.
    pub picture: Option<String>,
    /// Whether it lies on the ground like paint. Then it throws no shadow.
    /// C++: `undershadow`.
    pub lies_flat: bool,
    /// The corners, in the axes of the base.
    pub corners: Vec<Corner>,
    /// Three corners each, clockwise when their front is seen.
    pub triangles: Vec<[u16; 3]>,
}
```

All five shapes come from three strokes. A *fan* is a flat face without dents. All its triangles
share the first corner. A *strip* is a band between two lines, such as a roof or the side of a tank.
And a *wall* is a rectangle that stands on the ground:

```rust
/// The most corners of a part. The corners of a triangle have numbers of 16 bits.
const MOST: usize = 1 << 16;

/// The strokes from which all shapes are drawn.
impl Part {
    /// Adds corners with triangles between them.
    pub(super) fn add(
        &mut self,
        corners: impl IntoIterator<Item = Corner>,
        triangles: impl IntoIterator<Item = [u16; 3]>,
    ) {
        let first = self.corners.len();
        self.corners.extend(corners);
        if self.corners.len() > MOST {
            // The triangles cannot name so many corners.
            return self.corners.truncate(first);
        }
        // So `as` is exact.
        let first = first as u16;
        let triangles = triangles.into_iter();
        self.triangles
            .extend(triangles.map(|corners| corners.map(|corner| first + corner)));
    }

    /// A flat face without dents. Its corners go around it clockwise.
    pub(super) fn fan(&mut self, corners: impl IntoIterator<Item = Corner>) {
        let corners: Vec<_> = corners.into_iter().collect();
        let last = corners.len().saturating_sub(1) as u16;
        self.add(corners, (1..last).map(|corner| [0, corner, corner + 1]));
    }

    /// A band between two lines. Each pair has a corner of both.
    pub(super) fn strip(&mut self, pairs: impl IntoIterator<Item = [Corner; 2]>) {
        let corners: Vec<_> = pairs.into_iter().flatten().collect();
        let steps = (corners.len() / 2).saturating_sub(1) as u16;
        let triangles = (0..steps).flat_map(|step| {
            let a = 2 * step;
            [[a, a + 1, a + 2], [a + 3, a + 2, a + 1]]
        });
        self.add(corners, triangles);
    }

    /// An upright wall from one place on the ground to another, seen with the first one
    /// on its right side. The picture is given at the lower corner there and at the
    /// upper one on the left.
    fn wall(&mut self, ends: [DVec2; 2], heights: [f64; 2], picture: [DVec2; 2]) {
        let along = (ends[1] - ends[0]).normalize();
        let normal = dvec3(-along.y, 0.0, along.x);
        let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(end, height)| {
            let DVec2 { x, y: z } = ends[end];
            corner(
                dvec3(x, heights[height], z),
                normal,
                dvec2(picture[end].x, picture[height].y),
            )
        });
        self.fan(corners);
    }
}
```

Two details need care. The corners of a triangle go around clockwise if you look at its front. The
renderer does not draw the back, so a wall with the wrong order is a hole. And each corner has a **normal**,
the direction from which it gets the most light. The corners of a block have three different ones,
because three walls meet there. Therefore each wall has corners of its own. On the round side of a
tank it is the other way around: two neighbors share the normal, the light goes smoothly from one to
the other, and twelve flat sides look like a cylinder.

With these strokes, a box is twenty lines:

```rust
/// The corners of a rectangle on the ground: right and front, right and back, and so on.
fn around(size: DVec3) -> [DVec2; 4] {
    let [x, z] = [size.x / 2.0, size.z / 2.0];
    [dvec2(x, z), dvec2(x, -z), dvec2(-x, -z), dvec2(-x, z)]
}

fn block(size: DVec3, repeats: [DVec2; 3]) -> [Part; 3] {
    let [a, b, c, d] = around(size);
    let mut parts = <[Part; 3]>::default();
    for (side, ends) in [[a, b], [b, c], [c, d], [d, a]].into_iter().enumerate() {
        let index = (side + 1) % 2;
        parts[index].wall(ends, [0.0, size.y], [repeats[index], DVec2::ZERO]);
    }
    let on_roof = [
        (b, dvec2(1.0, 1.0)),
        (c, DVec2::Y),
        (d, DVec2::ZERO),
        (a, DVec2::X),
    ];
    parts[2].fan(on_roof.map(|(DVec2 { x, y: z }, picture)| {
        corner(dvec3(x, size.y, z), DVec3::Y, picture * repeats[2])
    }));
    parts
}
```

The numbers `repeats` come from the file. In `TEX1 Fcd07 3 1` the picture of a facade is repeated
three times along the wall. So one picture with a few windows is enough for buildings of all sizes.
For the night there may be a second picture with the same name and `_n` at its end. There the
windows are bright and the rest is black. When the Sun is low, the program adds it to the first one.

![Habana after sunset. The pictures for the night make the windows shine, and two monorails hang from their posts.](../images/screens/ch12-habana.png)

## Many houses, few strokes

A graphics card draws a million triangles in no time, but it does not like to be interrupted. Every
change of the picture means new instructions. Cape Canaveral has 178 objects, and most of them have
three parts. If each part were a mesh of its own, that would be hundreds of interruptions for a view
with a few thousand triangles.

But nearly everything there stands still and uses the same dozen of pictures. So we throw all parts
with the same picture into one mesh:

```rust
/// Joins all parts with the same picture, so that a base of five hundred buildings is
/// drawn in a few strokes. What lies flat comes first.
pub fn gather(parts: impl IntoIterator<Item = Part>) -> Vec<Part> {
    let mut heaps: BTreeMap<_, Vec<Part>> = BTreeMap::new();
    for part in parts.into_iter().filter(|part| !part.triangles.is_empty()) {
        let picture = part.picture.as_ref().map(|name| name.to_ascii_lowercase());
        let heap = heaps.entry((!part.lies_flat, picture)).or_default();
        match heap.last_mut() {
            Some(last) if last.corners.len() + part.corners.len() <= MOST => {
                last.add(part.corners, part.triangles);
            }
            _ => heap.push(part),
        }
    }
    heaps.into_values().flatten().collect()
}
```

This is what the original does, too. The price is that no single house can move any more. That is
why trains and panels are not among the parts: they have meshes of their own. The key of the
`BTreeMap` begins with `!part.lies_flat`, so the runways and pads come first. They lie exactly on
the ground, and two surfaces at the same place flicker: in one frame rounding lets one of them win,
in the next frame the other. The renderer is told to draw them as if they were half a percent nearer
than they are.

## The train

Two cabins hang below the monorail of Brighton Beach. One starts at the hall, the other one at the
far end, and they meet halfway:

![Where the two cabins are. In the straight parts of the curves they go at full speed.](../images/ch12-train.svg)

The file gives the highest speed, here 50 m/s, and the length of a *slow zone* at both ends, here
200 meters. In this zone the speed depends on the place: 1 m/s at the stop, the full speed at the
end of the zone, and in between it grows evenly with the distance $s$ from the stop,

$$
v = 1 + g s.
$$

The original takes this speed, multiplies it by the length of the frame, and adds the result to the
place. That is easy, but the train then depends on the frames: with other steps it is at another
place. And a train that is never seen has to be moved all the same. A formula would be better. Speed
is the derivative of the way, so we look for a function whose derivative grows with the function
itself:

$$
\frac{ds}{dt} = 1 + g s \qquad\Rightarrow\qquad s(t) = \frac{e^{g t} - 1}{g}.
$$

You can check it by taking the derivative. This is money with interest. The more you have, the more
you get. Solved for the time, it says how long the train needs for the slow zone: $\ln(v)/g$, with
the full speed $v$.

If the speed at the stop were not 1 but 0, the train would never arrive. Each second it would do a
fixed part of the rest, like Achilles behind the turtle. And it would never leave either. The 1 is
what makes it a train.

Now everything else is symmetry. The arrival is the departure in reverse, and the way back is the
way there in reverse:

```rust
/// How far a cabin is from the first end after some seconds, in meters. It starts
/// there.
///
/// In the slow zone the speed grows evenly with the distance, from 1 m/s. Then the
/// distance grows like money with interest, and the time is a logarithm.
// DIVERGES: the original adds up the way step by step. Here it is a formula, which
// is the same for every length of the step.
pub fn distance(&self, length: f64, time: f64) -> f64 {
    let way = (length - 2.0 * STOP).max(0.0);
    let growth = (self.top_speed - 1.0) / (self.slow_zone - STOP);
    let slow = (self.slow_zone - STOP).min(way / 2.0);
    if slow <= 0.0 || growth <= 0.0 {
        return STOP;
    }
    let top_speed = 1.0 + growth * slow;
    let slow_time = top_speed.ln() / growth;
    let one_way = 2.0 * slow_time + (way - 2.0 * slow) / top_speed;

    // The way back is the way there, seen in a mirror. So are its two halves.
    let time = time.rem_euclid(2.0 * one_way);
    let time = time.min(2.0 * one_way - time);
    let from_stop = |time: f64| {
        if time < slow_time {
            (growth * time).exp_m1() / growth
        } else {
            slow + (time - slow_time) * top_speed
        }
    };
    STOP + if time < one_way / 2.0 {
        from_stop(time)
    } else {
        way - from_stop(one_way - time)
    }
}
```

`exp_m1` is $e^x - 1$ in one function. For a small $x$, $e^x$ is almost 1, and the subtraction would
lose digits.

## Flying into a wall

An object with the entry `COLLISION` is solid, and nearly everything in Brighton Beach has it. Since
Chapter 11 we know what to do with it. Its triangles become convex pieces, as those of a ship do,
and they stay at their place in the axes of the base:

```rust
/// Puts a base on a body. Returns `None` if there is no such body.
pub fn settle(
    world: &mut World,
    orbiter: &Installation,
    body: Entity,
    base: Arc<Base>,
) -> Option<Entity> {
    let &Radius(radius) = world.get(body)?;
    let relief = world.get::<Terrain>(body).map(|terrain| terrain.0.clone());
    let height =
        |place: Place| relief.as_ref().map_or(0.0, |relief| relief.height(place));
    let walls = base
        .objects
        .iter()
        .any(|object| object.is_solid())
        .then(|| {
            let land = Land::new(&base, radius, &height);
            let hull = hull(&base, orbiter, &land);
            Walls {
                frame: land.frame(),
                reach: hull.reach(),
                hull: Placed::new(&hull, None, DQuat::IDENTITY, DVec3::ZERO),
            }
        });
    broadcast(world, body, base.stations(radius));
    let mut entity =
        world.spawn((Name::new(base.name.clone()), SurfaceBase { base, body }));
    if let Some(walls) = walls {
        entity.insert(walls);
    }
    Some(entity.id())
}

/// Gives a body its maps, and switches on the beacons that are in them.
pub fn chart(world: &mut World, body: Entity, atlas: Arc<Atlas>) {
    let Some(&Radius(radius)) = world.get(body) else {
        return;
    };
    let beacons = atlas.beacons.iter();
    let beacons = beacons.map(|beacon| Station::new(beacon, radius));
    broadcast(world, body, beacons);
    world.entity_mut(body).insert(Maps(atlas));
}

/// Adds stations to those of a body.
fn broadcast(
    world: &mut World,
    body: Entity,
    stations: impl IntoIterator<Item = Station>,
) {
    let mut body = world.entity_mut(body);
    let mut all = body.entry::<Stations>().or_default();
    all.get_mut().0.extend(stations);
}

/// All solid objects of a base, each one without dents.
fn hull(base: &Base, orbiter: &Installation, land: &Land) -> Hull {
    let solid = base.objects.iter().filter(|object| object.is_solid());
    let models = solid.flat_map(|object| object.obstacles(orbiter, land));
    Hull {
        pieces: models
            .enumerate()
            .flat_map(|(number, model)| pieces_of(number, &model, default()))
            .collect(),
    }
}
```

The test is that of two ships. We only have to look at the ship from the right place. Seen from the
stars, the walls of a base move with the ground, at up to 465 meters per second. Seen from the base
they stand still, and all velocities are small. `Ground::seen` changes the point of view:

```rust
/// Looks at a ship and the buildings of a base. C++: `Vessel::CheckBaseCollisions`.
fn meet_walls(
    world: &mut World,
    [ship, base]: [Entity; 2],
    before: Option<Pair>,
) -> Option<Pair> {
    let lead = lead_of(world, first_carrier(world, ship));
    let body = world.get::<SurfaceBase>(base)?.body;
    if world.get::<Landed>(lead).is_some() || world.get::<Orbits>(ship)?.0 != body {
        return None;
    }
    let walls = world.get::<Walls>(base)?;
    let clock = world.resource::<Clock>();
    let ground = Ground {
        spin: world.get::<Rotation>(body)?.0,
        base: walls.frame,
        date: clock.next_date(),
    };
    let step = clock.step();
    let &(.., course, turning) = motions(world, &[ship], body).first()?;
    let (course, turning) = ground.seen(course, turning);
    let way = course.velocity * step;
    let reach = world.get::<Shell>(ship)?.reach + walls.reach + NEAR;
    if nearest(course.position, way) > reach || is_playing(world, lead) {
        return None;
    }

    let here = |place| placed(world, ship, turning.attitude, place);
    let own = here(course.position)?;
    let is_ghost = match before {
        None => here(course.position - way)?.touches(&walls.hull, 0.0),
        Some(Pair::Ghosts) => own.touches(&walls.hull, PARTED),
        Some(Pair::Solid) => false,
    };
    if is_ghost {
        return Some(Pair::Ghosts);
    }
    if let Some(meeting) = own.meet(&walls.hull, way, |_| true) {
        strike(world, lead, &ground, &meeting);
    }
    Some(Pair::Solid)
}
```

A ship can also begin its flight inside a building, because a scenario can put it anywhere, and the
convex piece of a hangar fills the room. For such a pair there is the rule about ghosts from Chapter
11: as long as they overlap, nothing happens.

The bounce is that of Chapter 11, too, with a partner of infinite mass. Its $1/m$ is zero, its turn
is zero, and what remains is the ship:

```rust
/// Lets a ship and everything connected to it bounce off a wall.
fn strike(
    world: &mut World,
    lead: Entity,
    ground: &Ground,
    meeting: &Meeting,
) -> Option<()> {
    let mut side = Side::new(world, lead)?;
    let (state, turning) = ground.seen(side.solid.state, side.solid.turning);
    let body = Solid {
        state,
        turning,
        ..side.solid
    };
    let wall = Solid {
        mass: f64::INFINITY,
        inertia: DVec3::ONE,
        state: StateVector::default(),
        turning: Turning::default(),
    };
    let bodies = [&body, &wall];
    let closing = meeting.hit.closing(bodies);
    if closing > DEADLY {
        destroy(world, lead);
        return None;
    }
    let step = world.resource::<Clock>().step();
    // A ship that only rests against a wall does not bounce.
    let grip = Grip {
        restitution: if closing > 0.5 { 0.1 } else { 0.0 },
        friction: 0.8,
    };
    let [kick, _] = bounce(bodies, &meeting.hit, grip, step);
    let rotation = ground.rotation();
    // For the rest of the step, the ship stays where it hit the wall.
    let back = state.velocity * (meeting.rest * step);
    side.solid.state.position += rotation * (kick.shift - back);
    side.solid.state.velocity += rotation * kick.velocity;
    side.solid.turning.spin += kick.spin;
    side.release(world);
    Some(())
}
```

A wall is harder on a ship than another ship would be. It gives back a tenth of the speed, and
nothing at all below half a meter per second, so that a ship can lean against it. Its friction is
strong: the 0.8 is as much as a tire has on a dry road.

> [!NOTE]
> **Different from the original.** The original takes the deepest point of the contact and changes
> only the velocity of the ship, not its spin. A ship that hits a corner with its wing slides along
> without turning. Ours turns. The original also adds friction when the pilot pulls the wheel
> brakes, which makes sense for a ship on top of a roof, but not for one that hits a wall.

## In Orbiter

`Base.cpp` reads the file and `Baseobj.cpp` has a class for each word. They write their corners into
a common list, sorted by pictures, and the graphics client gets the finished meshes. A few habits of
the original are different from ours:

- It uses only pictures that are listed in `Config/Base.cfg`, and loads them all at the start. Our
  program takes whatever picture is there, when it is needed.
- The shadows of buildings are flat triangles on the ground, computed by the simulator from the
  direction of the Sun. In our program shadows are the work of the renderer (Chapter 15).
- A pad remembers who stands on it, and a new ship gets a free one by chance. Ours are only places.
  A scenario that says `Brighton Beach:2` means the second pad, and one without a number the center
  of the base.
- The door of a `HANGAR3` and the border of a pad get their light from wrong directions there, and
  the posts of a train have the same length in the valley as on the hill. We have corrected this.

## In the simulation

A base is an entity with its file and its body, and nothing else. Nobody computes anything for it as
long as no ship is near. This makes it cheap to have all 39 of them in the world.

The view is lazy, too. A base whose center is within 100 kilometers of the camera is built in the
background, on another processor core, because it has to read files and to ask the terrain for
hundreds of heights. When the camera is farther than 150 kilometers away, the base disappears again.
Two different distances are better than one: a ship that circles at just the limit would otherwise
build the base again and again. The entities of its houses are children of the base, so it is enough
to place one entity in each frame:

```rust
/// Turns the bases with their planets.
fn stay(
    eye: Res<Eye>,
    clock: Res<Clock>,
    bodies: Query<(&State, &Rotation), With<Celestial>>,
    mut bases: Query<(&SurfaceBase, &Built, &mut Transform)>,
) {
    for (base, built, mut transform) in &mut bases {
        let Ok((state, Rotation(spin))) = bodies.get(base.body) else {
            continue;
        };
        let attitude = spin.attitude_at(clock.date());
        let place = state.position + attitude * built.frame.origin;
        transform.translation = frame::relative(place, eye.0);
        transform.rotation = frame::rotation(attitude * built.frame.rotation);
    }
}

/// Lets the trains go to and fro.
fn ride(clock: Res<Clock>, mut cabins: Query<(&Cabin, &mut Transform)>) {
    for (Cabin(number, train, track), mut transform) in &mut cabins {
        if let Some(&place) = train.cabins(track, clock.now()).get(*number) {
            *transform = frame::transform(place);
        }
    }
}
```

![Brighton Beach on the Moon. All of it is a text file of 191 lines, except for the ship and the ground.](../images/screens/ch12-brighton.png)

## At work

`ch12_base` reads all bases of an installation:

```sh
cargo run --release -p volume-3 --example ch12_base -- data
```

```text
Base                  Body   Objects  Solid  Triangles  Pictures
Baikonur              Earth       92      0       1136         6
Cape Canaveral        Earth      178      0       2246        12
Doberai               Earth       10      0        470         6
Edwards               Earth       95      0       1214         4
Habana                Earth       43      0        954        19
Kourou                Earth       74      0        856         5
Mojave Spaceport      Earth       51      0        814        11
Palmdale AF Plant 42  Earth       41      0        648         8
Salto di Quirra       Earth       15      0        160         3
White Sands           Earth       23      0        338         6
Woomera               Earth       37      0        640         7
Brighton Beach        Moon        26     20        894         7
Olympus               Mars        16      0        500         2
and 26 bases with one object.

Objects of each kind:
  433  BLOCK
  103  HANGAR2
   52  LPAD2
   35  HANGAR3
   25  TANK
   20  HANGAR
   19  LPAD1
   10  LPAD2A
    9  RUNWAY
    8  MESH
    8  RUNWAYLIGHTS
    4  TRAIN2
    1  TRAIN1

Lines that mean nothing:
none
```

Edwards has 95 objects and needs only four pictures. The 26 bases with one object are launch sites
from all over the world, each with a single pad. They wait for someone with a text editor. And there
is not a single line that means nothing, so the authors of the original have checked their files
well. Only Brighton Beach has solid objects.

## How we know

- **Golden vectors.** `oracle/base.cpp` compiles the original's `Baseobj.cpp` and lets it build one
  object of each kind, with odd sizes and angles, on a hilly ground. The corners have to agree to
  two millimeters, which is what the numbers of the original can resolve. Both may cut a face into
  different triangles, so the test compares the set of corners and the area.
- **The unknown.** A house with a color and a pyramid do not stop the reader:

  ```rust
  #[test]
  fn what_nobody_knows_does_not_stop_the_reader() {
      let base = Base::read(
          "BASE-V2.0\nName = Test\nLocation = 10 20\nBEGIN_OBJECTLIST\n\
           BLOCK ; a house\nPOS 1 2 3\nCOLOR red\nEND\n\
           PYRAMID\nPOS 1 2 3\nEND\n\
           LPAD1\nEND\nLPAD2\nNAV 120\nEND\nEND_OBJECTLIST",
      )
      .expect("a base");
      let strange: Vec<_> = base.strange.iter().map(|(_, text)| &**text).collect();
      assert_eq!(strange, ["COLOR red", "PYRAMID", "POS 1 2 3"]);
      assert_eq!(base.objects.len(), 3);
      let numbers: Vec<_> = base.pads().map(|pad| pad.number).collect();
      assert_eq!(numbers, [1, 2]);
  }
  ```

- **Walls.** A tower stands on a planet that turns in 90 minutes. A ship flies at it with 5 and with
  200 meters per second and bounces off, and it does so in the axes of the base, which move with the
  ground. A ship that begins in the tower leaves it as if it were air.
- **The files.** A test reads all 39 bases and expects that every line has a meaning.

## What it leaves out

- **Slopes.** A house stands level, and its height is that of its center. On a slope one side is in
  the ground and the other one is in the air. The authors of the original know this. They have made
  the ground flat under their bases, in a layer of the terrain with corrections. Exercise 4 looks
  for the places that they have missed.
- **Doors.** A hangar is a solid block for a ship, and a ship cannot fly in. The meshes of the
  original's hangars have no inside either.
- **Wheels on a roof.** A ship can lie on a roof like a stone, but its wheels feel only the terrain.
- **Radio.** The transmitters of pads and runways are read, and the list `BEGIN_NAVBEACON` has more
  of them. They are silent until the next chapter.

## Summary

- A base has axes to the south, up and to the east, in meters. Two divisions turn a place into a
  longitude and a latitude.
- The sphere falls away with the square of the distance: $d^2/2R$, which is 2 meters at 5
  kilometers.
- A list of words and entries is a language. A good reader says what it did not understand, and goes
  on.
- Fans, strips and walls make all buildings. Those with the same picture are drawn at once.
- A speed that grows evenly with the place makes a way that grows like interest. With the formula, a
  train does not depend on the frames.
- A building is a collision partner with infinite mass that rests in the axes of the base.

## Exercises

1. A builder wants to work without `MapObjectsToSphere` and accepts an error of one meter. How large
   may the base be on the Earth, on the Moon and on Mars? And on Phobos, with a radius of 11
   kilometers? *Hint:* solve $d^2 = 2Rh$ for $d$. Then think again about Phobos.
2. How long does a cabin of Brighton Beach need from one end to the other? How much of this is lost
   in the slow zones? What would change if the slowest speed were 0.1 m/s? *Hint:* the figure with
   the two curves shows what to expect. The time in a zone is $\ln(v_1/v_0)/g$, and $g$ changes,
   too.
3. The front of a `HANGAR3` has only one color, because the original gives all its corners the same
   place on the picture. A comment in the source says that this is "still need to be done". Do it. *Hint:*
   the place on the picture can come from the place on the wall.
4. A house on a slope has one end in the air. Find the buildings of the original for which this is
   worst. *Hint:* compare the terrain at the four corners of an object with the terrain at its
   middle. You need the tiles of Chapter 7.
5. Write a file with a base of your own: a house, a tank and two pads. Put the base onto a mountain
   that you like, and read it with `Base::read`. Then make a mistake in it. What does the reader
   say? *Hint:* the User Manual, Chapter 27, explains every entry.
