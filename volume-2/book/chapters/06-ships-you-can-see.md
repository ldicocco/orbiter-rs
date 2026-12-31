# Chapter 6 · Ships You Can See

Until now our ships are points with a name. They have a mass, tanks and thrusters, but if you fly up
to one, there is nothing. The original comes with more than sixty shapes for ships, stations and
buildings, and in a quarter of a century people have made thousands of others. All of them are text
files. You can open one, read `GEOM 56 52` and then 56 lines with numbers, and if you have patience
you can draw the ship on paper.

If we read this format, all of these ships can fly in Bevy. It is not difficult, but on the way
there are three traps: a triangle has a front and a back, a material from the 1990s means something
else than one of today, and a ship is not rigid.

**In this chapter you will learn:**

- how the `.msh` format works, with its habits and exceptions
- why a triangle can disappear when it changes to another program
- how to compute a normal that is missing
- how an old material becomes a modern one
- how a flap, a landing gear or a robot arm moves
- how to test a loader with every mesh of the original

## A shape in a text file

![The mesh of the ShuttlePB: seven groups and 160 triangles.](../images/ch06-mesh.svg)

A **mesh** is a surface made of triangles. The file of the ShuttlePB begins like this:

```text
MSHX1
GROUPS 7
MATERIAL 1
TEXTURE 0
GEOM 56 52
-1.3 -0.7 0 0 1 1
-1 1.3 -0.5 0 0 1
```

The mesh has seven **groups**. A group is a part with one material that can move by itself. After
some optional lines, `GEOM` says how many corners and triangles follow. Each corner has a line with
up to eight numbers: its place in meters, its **normal**, which is the direction away from the
surface, and its place on a picture, the **texture**. Each triangle has a line with the numbers of
three corners, counted from 0. After the last group come the materials and the names of the
textures.

The optional lines are these:

| Line | Meaning |
|---|---|
| `LABEL name` | a name for the group |
| `MATERIAL i`, `TEXTURE i` | an index that starts at 1; 0 is none; without the line, the one of the previous group |
| `NONORMAL` | the corners have no normals |
| `FLIP` | exchange corners 2 and 3 of every triangle |
| `FLAG` | bits for special uses |
| `TEXWRAP`, `ZBIAS`, `STATIC`, `DYNAMIC` | advice for the graphics card |

Whoever writes a reader for such a format learns its habits from the files, not from its
description. A corner may leave out its last numbers. If there are fewer than six, then there is no
normal, and the fourth and fifth number are the place on the picture. The index of a corner has 16
bits, so a group has at most 65,536 corners. And one file of the original does not say `GROUPS 1`
but `GROUPS1`. The original does not mind, because it only compares the first six letters. We
noticed it because our first reader did mind.

## Which side is the front?

A triangle has two sides, and only one of them is part of the outside of a ship. To save half of the
work, a graphics card draws only triangles that turn their front to the camera. The order of the
corners says which side that is. Here the two programs have different rules: Direct3D sees the front
when the corners go around clockwise, and Bevy sees it when they go around counterclockwise.

![The same triangle in both programs. Exchanging two corners makes its front the front again.](../images/ch06-winding.svg)

It is tempting to think that the mirror from Volume 1, Chapter 20 takes care of this. There we
change the sign of every $z$, and a mirror turns clockwise into counterclockwise. But look again. We
do not hold a mirror to the world. The original counts $z$ into the screen and Bevy counts it out of
the screen, so the same point gets another *number*. The ship stays where it is, and so does its
picture. A triangle that was clockwise on the screen of the original is clockwise on ours. Bevy
would show us the back of every ship from the inside.

So two corners of every triangle have to change their places:

```rust
/// The triangles of a group for Bevy.
///
/// Both worlds show the same triangle at the same place. But Direct3D sees the front of a
/// triangle whose corners are clockwise, and Bevy the front of one whose corners are
/// counterclockwise: so two of the corners change their places.
pub(crate) fn mesh(group: &MeshGroup) -> Mesh {
    let corners = || group.corners.iter();
    let triangles = group.triangles.iter().flat_map(|&[a, b, c]| [a, c, b]);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        corners()
            .map(|corner| frame::direction(corner.place))
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        corners()
            .map(|corner| frame::direction(corner.normal))
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        corners()
            .map(|corner| corner.picture.as_vec2())
            .collect::<Vec<_>>(),
    )
    .with_inserted_indices(Indices::U16(triangles.collect()))
}
```

If you want to check such an argument, take one triangle and compute. The corners $(0,0,0)$,
$(0,1,0)$ and $(1,0,0)$ are clockwise for somebody who looks along $+z$, with $x$ to the right and
$y$ up. The cross product of the two edges is $(0,1,0) \times (1,0,0) = (0,0,-1)$, and it points
back to the viewer: in the original's axes, the cross product of a clockwise triangle points out of
its front. In Bevy, the direction to the viewer is $+z$, but the cross product of the three places,
computed from the new numbers, is still $(0,0,-1)$. It points away from the viewer. After the
exchange it has the other sign.

## Normals

The light on a surface depends on the direction in which it faces. For a flat triangle that is the
cross product of two edges. But a curved surface is only *made* of flat triangles, and it would look
like a cut diamond. So every corner gets its own normal, and the graphics card blends the three
normals across the triangle. The edges between the triangles disappear.

When a file has no normals, the reader computes them. The normal of a corner is the mean of the
normals of all triangles that meet there. But what is a fair mean? A corner of a cube belongs to
three sides, and one of the sides may have been cut into two triangles that both touch the corner.
If each triangle counted once, that side would count twice. The original gives each triangle a
weight, the *angle* that it has at this corner. The two halves of a right angle are 45 degrees each,
and together they count as much as the other sides.

```rust
/// Computes the normals that are missing: the mean of the triangles around a corner. A
/// triangle counts as much as the angle that it has there.
/// C++: `Mesh::CalcNormals (grp, true)`.
fn find_normals(&mut self) {
    let missing: Vec<_> = self
        .corners
        .iter()
        .map(|corner| corner.normal.length_squared() <= 0.1)
        .collect();
    for (corner, _) in self.corners.iter_mut().zip(&missing).filter(|(_, m)| **m) {
        corner.normal = DVec3::ZERO;
    }
    for triangle in &self.triangles {
        let triangle = triangle.map(usize::from);
        let places = triangle.map(|corner| self.corners[corner].place);
        let normal = (places[1] - places[0]).cross(places[2] - places[0]);
        // A triangle without an area has no direction.
        if normal.length() < 1e-8 {
            continue;
        }
        for (here, &corner) in triangle.iter().enumerate() {
            if missing[corner] {
                let [next, last] =
                    [1, 2].map(|step| places[(here + step) % 3] - places[here]);
                self.corners[corner].normal +=
                    normal.normalize() * next.angle_between(last);
            }
        }
    }
}
```

For corners that shall stay sharp, the file has the same place twice, with two normals. This is why
a cube has 24 corners in a mesh, and not 8.

## Old materials

The original's materials are those of the graphics cards of its youth. A material has four colors.
The *diffuse* color is that of the surface in the light of a lamp. The *ambient* color answers to
light that comes from everywhere. The *specular* color is that of the bright spot in which we see
the lamp itself. The *emissive* color is light that the surface sends out on its own, as a window
does at night. A fifth number, the exponent $s$, says how sharp the bright spot is.

Modern renderers begin elsewhere. They think of a surface as millions of tiny mirrors that are
tilted in all directions, more or less. A **roughness** between 0 and 1 says how much. When the
light comes from a certain direction, we see the few mirrors whose tilt happens to send it into our
eye.

The old formula can be read in the same way. It makes the brightness of the spot proportional to
$\cos^s \theta$, where $\theta$ is the tilt that a mirror must have to send us the light. A high
exponent means that only small tilts count. The usual conversion between the two is

$$
\text{roughness} = \left(\frac{2}{s+2}\right)^{1/4}.
$$

![Bright spots of old materials with the exponents 10, 40 and 100 (solid) and of the modern ones that take their place (dashed).](../images/ch06-spot.svg)

The dashed curves are not the solid ones. The modern spot is sharper in the middle and has a long
tail, a faint haze around the bright point. Real surfaces have this tail, too. The two are as
similar as two formulas with one number each can be.

```rust
/// An old material as one of Bevy's.
pub(crate) fn material(
    paint: Option<&Paint>,
    picture: Option<&Texture>,
) -> StandardMaterial {
    let color = |[red, green, blue, opacity]: [f64; 4]| {
        let parts = [red, green, blue, opacity].map(|part| part.clamp(0.0, 1.0) as f32);
        Color::srgba(parts[0], parts[1], parts[2], parts[3])
    };
    let white = Paint {
        diffuse: [1.0; 4],
        ..Paint::default()
    };
    let paint = paint.unwrap_or(&white);
    let image = picture.map(|picture| picture.image.clone());
    let opacity = match picture {
        _ if paint.diffuse[3] < 1.0 => AlphaMode::Blend,
        Some(picture) => picture.opacity,
        None => AlphaMode::Opaque,
    };
    StandardMaterial {
        base_color: color(paint.diffuse),
        base_color_texture: image.clone(),
        // The part of the light that a surface sends out itself is the same by day and by
        // night: Bevy does not multiply it with the exposure of the camera.
        emissive: color(paint.emissive).into(),
        emissive_texture: image,
        perceptual_roughness: paint.roughness() as f32,
        // Without a sharpness there is no bright spot at all.
        reflectance: if paint.sharpness > 0.0 { 0.5 } else { 0.0 },
        specular_tint: color(paint.specular),
        alpha_mode: opacity,
        ..default()
    }
}
```

There are two decisions in this code. Of the materials in the original's files, more than a third
have a specular color but no exponent. Taken literally, the exponent 0 would make the whole surface
shine as brightly as the spot. We draw no spot for them. And the emissive color does not depend on
the exposure of the camera. A lit window has the same brightness in the picture by day and by night,
near Mercury and near Neptune. This is wrong as physics, and right as an old habit: the people who
made the meshes looked at the result, and that is how they wanted it.

## Moving parts

![The elevator of the ShuttlePB is an animation with a state between 0 and 1. In the middle the flaps are level.](../images/ch06-flaps.svg)

A flap goes up and down, a door opens, a wheel comes out. In Orbiter all of these are an **animation**.
It has one number, its *state*, between 0 and 1. A program that wants to move something changes this
number, and does not have to know what happens in the picture.

What does happen is written in a list of movements. Each of them says: while the state goes from
here to there, turn these groups about this axis by this angle. Instead of turning, a movement can
also shift its groups, or let them grow.

```rust
/// Everything on a ship that can move.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Animations {
    /// The animations.
    pub list: Vec<Animation>,
    /// The parts that they move. A part that hangs on another one comes after it.
    pub parts: Vec<MovingPart>,
}

/// Something with a state between 0 and 1, such as a landing gear. C++: `ANIMATION`.
#[derive(Clone, Debug, PartialEq)]
pub struct Animation {
    /// The state in which the ship is drawn in its mesh file. C++: `defstate`.
    pub drawn: f64,
    /// The state in which the ship begins.
    pub start: f64,
    /// How a scenario writes its state.
    pub word: Option<Word>,
}

/// One movement of some groups of a mesh. C++: `ANIMATIONCOMP`, `MGROUP_TRANSFORM`.
#[derive(Clone, Debug, PartialEq)]
pub struct MovingPart {
    /// The animation, as an index.
    pub animation: usize,
    /// The states at which the movement begins and ends.
    pub during: [f64; 2],
    /// The mesh, as an index.
    pub mesh: usize,
    /// The groups of the mesh, as indices.
    pub groups: Vec<usize>,
    /// What happens to them from the beginning to the end.
    pub motion: Motion,
    /// The part on which this one hangs, as a hand on an arm.
    pub parent: Option<usize>,
}

/// How a part moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// It turns around an axis through a hinge. C++: `MGROUP_ROTATE`.
    Turn {
        /// A place on the axis.
        hinge: DVec3,
        /// The direction of the axis, with the length 1.
        axis: DVec3,
        /// The whole angle, in radians.
        angle: f64,
    },
    /// It moves along a line, by this vector. C++: `MGROUP_TRANSLATE`.
    Shift(DVec3),
    /// It grows by these factors, away from a center. C++: `MGROUP_SCALE`.
    Grow {
        /// The place that stays where it is.
        center: DVec3,
        /// The factors along the three axes.
        factors: DVec3,
    },
}
```

The landing gear of the Delta-glider shows what this can do. It has one state and fourteen
movements. Here is when they happen, for the wheel at the nose and for one of the two main wheels:

![The landing gear of the Delta-glider, from "in" (0) to "out" (1). The doors beside the nose wheel open first and close again behind it.](../images/ch06-gear.svg)

The doors beside the wheels open while the state goes from 0 to 0.3, and close again between 0.7 and 1.
They have two movements with opposite angles. The nose wheel waits until its doors are open. Nobody
has to program this sequence: it is in the numbers.

```rust
/// The landing gear and the nose cone of the Delta-glider. The numbers of the groups are
/// those that the original's tool `meshc` finds for their labels in the mesh file.
/// C++: `GearControl::GearControl`, `NoseconeCtrl::NoseconeCtrl`.
fn gear_and_nose() -> Animations {
    let turn =
        |animation, during, groups: &[usize], hinge, axis: DVec3, degrees: f64| {
            MovingPart {
                animation,
                during,
                mesh: 0,
                groups: groups.to_vec(),
                motion: Motion::Turn {
                    hinge,
                    axis: axis.normalize(),
                    angle: degrees.to_radians(),
                },
                parent: None,
            }
        };
    let gear = |during, groups, hinge, axis, degrees| {
        turn(GEAR, during, groups, hinge, axis, degrees)
    };
    let nose =
        |during, groups, hinge, axis| turn(NOSE, during, groups, hinge, axis, 150.0);
    let (x, z) = (DVec3::X, DVec3::Z);
    let along_the_nose = v(0.0, 0.052, 0.999);
    // The doors beside a wheel open first, let it out, and close again behind it.
    let [first, last] = [[0.0, 0.3], [0.7, 1.0]];
    let [left_door, right_door] = [-0.3, 0.3].map(|x| v(x, -1.222, 7.029));
    let [left_inner, right_inner] = [-2.175, 2.175].map(|x| v(x, -1.178, -3.438));
    let parts = vec![
        gear([0.3, 1.0], &[97, 101], v(0.0, -1.048, 8.561), x, -95.0),
        gear([0.3, 0.9], &[67, 86], v(0.0, -1.145, 8.65), x, -90.0),
        gear(first, &[68, 87], left_door, along_the_nose, -90.0),
        gear(last, &[68, 87], left_door, along_the_nose, 90.0),
        gear(first, &[69, 88], right_door, along_the_nose, 90.0),
        gear(last, &[69, 88], right_door, along_the_nose, -90.0),
        gear([0.0, 1.0], &[96, 100], v(-3.607, -1.137, -3.08), z, -90.0),
        gear([0.0, 1.0], &[95, 99], v(3.607, -1.137, -3.08), z, 90.0),
        gear(
            [0.0, 1.0],
            &[65, 66, 84, 85],
            v(-3.658, -1.239, -3.038),
            z,
            -110.0,
        ),
        gear(first, &[64, 83], left_inner, z, 90.0),
        gear(last, &[64, 83], left_inner, z, -90.0),
        gear(
            [0.0, 1.0],
            &[61, 62, 80, 81],
            v(3.658, -1.239, -3.038),
            z,
            110.0,
        ),
        gear(first, &[63, 82], right_inner, z, -90.0),
        gear(last, &[63, 82], right_inner, z, 90.0),
        nose(
            [0.01, 0.92],
            &[74, 89],
            v(-0.424, -0.066, 9.838),
            v(-1.0, -1.0, 0.0),
        ),
        nose(
            [0.02, 0.925],
            &[75, 90],
            v(0.424, -0.066, 9.838),
            v(-1.0, 1.0, 0.0),
        ),
        nose(
            [0.0, 0.91],
            &[76, 91],
            v(-0.424, -0.914, 9.838),
            v(1.0, -1.0, 0.0),
        ),
        nose(
            [0.015, 0.915],
            &[77, 92],
            v(0.424, -0.914, 9.838),
            v(1.0, 1.0, 0.0),
        ),
        MovingPart {
            animation: NOSE,
            during: [0.8, 1.0],
            mesh: 0,
            groups: vec![51],
            motion: Motion::Shift(v(0.0, 0.0, 0.06)),
            parent: None,
        },
    ];
    let state = |drawn, word: &'static str| Animation {
        drawn,
        start: 0.0,
        word: Some(Word::Speed(word.into())),
    };
    Animations {
        // The mesh has the wheels out and the nose closed.
        list: vec![state(1.0, "GEAR"), state(0.0, "NOSECONE")],
        parts,
    }
}
```

Some parts hang on others, as a hand hangs on an arm. When the arm turns, the hinge of the hand
moves with it, and so does its axis. The rule is short. Let $H$ be the movement of the hand while
the arm rests, and $A$ the movement of the arm. Then the hand moves by

$$
A \thinspace  H,
$$

first its own movement, then that of the arm. It does not matter which of the two really happened
first. The hand is where it is because of the two angles, and not because of their history. If the
arm hangs on something else, that comes in front, and so on until the ship.

In code, a movement becomes an *affine transformation*, a turn (or a growth) together with a shift:

```rust
impl Motion {
    /// The movement from one part of the way to another one.
    fn between(self, from: f64, to: f64) -> DAffine3 {
        /// The same movement, but around another place than the origin.
        fn around(place: DVec3, inner: DAffine3) -> DAffine3 {
            DAffine3::from_translation(place)
                * inner
                * DAffine3::from_translation(-place)
        }
        match self {
            Self::Turn { hinge, axis, angle } => {
                let turn = DQuat::from_axis_angle(axis, (to - from) * angle);
                around(hinge, DAffine3::from_quat(turn))
            }
            Self::Shift(shift) => DAffine3::from_translation((to - from) * shift),
            Self::Grow { center, factors } => {
                let size = |part: f64| DVec3::ONE + part * (factors - DVec3::ONE);
                around(center, DAffine3::from_scale(size(to) / size(from)))
            }
        }
    }
}

impl Animations {
    /// Where all parts are in these states of the animations: for every part the change
    /// against the mesh file. C++: `Vessel::ApplyAnimationToHullCache`.
    pub fn changes(&self, states: &[f64]) -> Vec<DAffine3> {
        let mut changes: Vec<DAffine3> = Vec::with_capacity(self.parts.len());
        for part in &self.parts {
            let animation = self.list.get(part.animation);
            let drawn = animation.map_or(0.0, |animation| animation.drawn);
            let state = states.get(part.animation).copied().unwrap_or(drawn);
            let [begin, end] = part.during;
            let done = |state: f64| ((state - begin) / (end - begin)).clamp(0.0, 1.0);
            let own = part.motion.between(done(drawn), done(state));
            let parent = part.parent.and_then(|parent| changes.get(parent));
            changes.push(parent.map_or(own, |parent| *parent * own));
        }
        changes
    }

    /// The groups that ever move, each with its mesh.
    pub fn groups(&self) -> impl Iterator<Item = [usize; 2]> {
        self.parts
            .iter()
            .flat_map(|part| part.groups.iter().map(|&group| [part.mesh, group]))
    }

    /// The change of one group. If several parts move it, they do so in their order.
    pub fn of_group(&self, changes: &[DAffine3], group: [usize; 2]) -> DAffine3 {
        self.parts
            .iter()
            .zip(changes)
            .filter(|(part, _)| {
                part.mesh == group[0] && part.groups.contains(&group[1])
            })
            .fold(DAffine3::IDENTITY, |before, (_, change)| *change * before)
    }
}
```

`between` needs both ends, because a mesh is not always drawn in the state 0. The flaps of the
ShuttlePB are drawn level, which is the state 0.5, and the wheels of the Delta-glider are drawn
outside, which is 1.

The place of a part comes from the state alone, every time. We could also move the corners a little
in each step, from wherever the last step has left them. But then every step would add a rounding
error, and after many of them a flap would be out of shape.

## In Orbiter

The mesh reader is in `Mesh.cpp`, an `operator>>` of almost 200 lines that reads line by line into a
buffer of 256 characters. It ignores a line that it does not understand. A group with a mistake is
left out without a word, and the ship has a hole. Its counterpart, which writes a mesh, has a small
error: it writes the index of a texture without adding the 1 that the reader subtracts. Nobody sees
it, because the same function writes a `0` in place of the name of every picture.

The reader leaves out empty groups. That is dangerous, because the modules refer to groups by their
numbers. No mesh of the original has an empty group, so it does no harm there. We keep them.

Drawing is not the business of the simulator. Orbiter hands meshes, textures and animations to a *graphics
client*, a plugin that somebody else may write. We have the same border in another place, between
`orbiter-sim` and `orbiter-view`.

## In Rust

The model of a file is plain data:

```rust
/// A shape made of triangles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    /// The parts of the shape. A program refers to them by their number.
    pub groups: Vec<MeshGroup>,
    /// What the surfaces are made of.
    pub materials: Vec<Paint>,
    /// The names of the pictures, below the folder `Textures`.
    pub textures: Vec<Option<String>>,
}

/// Triangles that have the same material and the same picture, and that move together.
/// C++: `GroupSpec`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshGroup {
    /// Its name.
    pub label: Option<String>,
    /// Its material, as an index.
    pub material: Option<usize>,
    /// Its picture, as an index.
    pub texture: Option<usize>,
    /// Bits with a meaning for the renderer or for a program. C++: `UsrFlag`.
    pub flags: u32,
    /// The corners.
    pub corners: Vec<Corner>,
    /// Three corners each, clockwise when their front is seen.
    pub triangles: Vec<[u16; 3]>,
}

/// A corner. C++: `NTVERTEX`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Corner {
    /// Where it is, in meters.
    pub place: DVec3,
    /// The direction away from the surface, with the length 1.
    pub normal: DVec3,
    /// Its place on the picture: to the right and down, with 1 for the whole picture.
    pub picture: DVec2,
}

/// A material of the 1990s. Colors are red, green, blue and opacity. C++: `D3DMATERIAL7`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paint {
    /// Its name.
    pub name: String,
    /// The color in the light of a lamp.
    pub diffuse: [f64; 4],
    /// The color in the light that comes from everywhere.
    pub ambient: [f64; 4],
    /// The color of the bright spot in which we see the lamp.
    pub specular: [f64; 4],
    /// How small that spot is. With 0 there is none. C++: `power`.
    pub sharpness: f64,
    /// The light that it sends out itself.
    pub emissive: [f64; 4],
}
```

Everything is in `f64` and in the left-handed axes of the ship, as everywhere in `orbiter-core`.
This costs some memory for a moment, and keeps the rule of Volume 1, Chapter 20: there is one place
in which numbers are rounded and turned around, and that is `frame.rs`.

The reader goes from the top to the bottom. A small helper hands out lines and knows where it is, so
that every mistake has a line number:

```rust
impl Model {
    /// Reads the text of a mesh file. C++: `operator>> (istream &is, Mesh &mesh)`.
    // DIVERGES: the original uses what it has understood up to a mistake and stays silent.
    pub fn read(text: &str) -> Result<Self, Mistake> {
        let start = Line {
            number: 1,
            text: "",
        };
        let rest = text.lines().zip(1..).map(|(text, number)| {
            let content = text.split_once(';').map_or(text, |(content, _)| content);
            Line {
                number,
                text: content.trim(),
            }
        });
        let mut lines = Lines { rest, last: start };
        lines.find("MSHX")?;
        let groups = count(lines.find("GROUPS")?.number()?);
        let mut model = Self::default();
        for _ in 0..groups {
            let group = MeshGroup::read(&mut lines, model.groups.last())?;
            model.groups.push(group);
        }

        // A file may end here.
        if let Ok(materials) = lines.find("MATERIALS") {
            let materials = count(materials.number()?);
            // First there is a list of their names, which come again later.
            for _ in 0..materials {
                lines.next()?;
            }
            for _ in 0..materials {
                let name = lines.find("MATERIAL")?.value.to_owned();
                let (diffuse, _) = lines.color()?;
                let (ambient, _) = lines.color()?;
                let (specular, sharpness) = lines.color()?;
                let (emissive, _) = lines.color()?;
                model.materials.push(Paint {
                    name,
                    diffuse,
                    ambient,
                    specular,
                    sharpness: sharpness.unwrap_or(0.0),
                    emissive,
                });
            }
        }
        if let Ok(textures) = lines.find("TEXTURES") {
            for _ in 0..count(textures.number()?) {
                let name = lines.next()?.entry().key;
                model.textures.push((name != "0").then(|| name.to_owned()));
            }
        }
        Ok(model)
    }

    /// Reads a file from the folder `Meshes`.
    pub fn load(orbiter: &Installation, name: &str) -> Result<Self, FileError> {
        let file = orbiter.read(&format!("Meshes/{name}.msh"))?;
        Self::read(&file.text).map_err(|mistake| file.wrong(mistake))
    }
}
```

Reading a group is longer, but there is nothing new in it. The interesting part is the slice pattern
that decides what the numbers of a corner mean: `[x, y, z, picture @ ..] if has_normals`. It says in
one line what the paragraph below the table says in two sentences.

The simulation gets two components. `Shape` has the names of the meshes and the list of movements.
`AnimationStates` has a state and a speed for each animation, and a system of a few lines moves the
states until they arrive. A scenario can contain both numbers, such as `GEAR 1.0000 0.0000`.

```rust
/// Moves what has begun to move, until it arrives. C++: `AnimState2::Process`.
pub(crate) fn run(clock: Res<Clock>, mut ships: Query<&mut AnimationStates>) {
    let seconds = clock.step();
    for mut states in &mut ships {
        if states.0.iter().all(|progress| progress.speed == 0.0) {
            continue;
        }
        for progress in &mut states.0 {
            let state = progress.state + progress.speed * seconds;
            progress.state = match progress.goal {
                Some(goal) if progress.speed > 0.0 => state.min(goal),
                Some(goal) => state.max(goal),
                None => state.clamp(0.0, 1.0),
            };
            if state != progress.state {
                progress.speed = 0.0;
                progress.goal = None;
            }
        }
    }
}
```

(With a `goal`, an animation stops on its way. The air brakes of Volume 3 do that.)

`orbiter-view` does the rest. A ship with the component `Shape` asks for its meshes by name, and a
task reads the files in the background. When they are there, the ship gets one child entity for
every group:

```rust
/// A group of a ship in the scene: the number of its mesh and its own.
#[derive(Component, Clone, Copy, Debug)]
struct Piece([usize; 2]);

/// Starts to read the meshes of new ships.
fn order(
    ships: Query<(Entity, &Shape), Changed<Shape>>,
    pictures: Option<Res<Pictures>>,
    mut workshop: ResMut<Workshop>,
    mut commands: Commands,
) {
    let Some(Pictures(orbiter)) = pictures.as_deref() else {
        return;
    };
    for (ship, shape) in &ships {
        commands.entity(ship).despawn_related::<Children>().insert((
            Bare,
            Transform::default(),
            Visibility::default(),
        ));
        for (name, _) in &shape.meshes {
            workshop.0.entry(name.clone()).or_insert_with(|| {
                let (orbiter, name) = (orbiter.clone(), name.clone());
                let read = async move {
                    Drawing::read(&orbiter, Model::load(&orbiter, &name))
                };
                Work::Reading(AsyncComputeTaskPool::get().spawn(read))
            });
        }
    }
}

/// What is needed to give a thing to the graphics card.
#[derive(SystemParam)]
pub(crate) struct Supplies<'w> {
    pub(crate) meshes: ResMut<'w, Assets<Mesh>>,
    pub(crate) images: ResMut<'w, Assets<Image>>,
    pub(crate) materials: ResMut<'w, Assets<Coat>>,
    pub(crate) airs: Res<'w, Airs>,
}

/// Gives what has been read to the graphics card.
fn finish(mut workshop: ResMut<Workshop>, supplies: Supplies) {
    let Supplies {
        mut meshes,
        mut images,
        mut materials,
        airs,
    } = supplies;
    for work in workshop.0.values_mut() {
        let Work::Reading(reading) = work else {
            continue;
        };
        let Some(Drawing { model, pictures }) = block_on(poll_once(reading)) else {
            continue;
        };
        let textures: Vec<_> = pictures
            .iter()
            .map(|picture| Some(Texture::new(picture.as_ref()?, &mut images)))
            .collect();
        let parts = model.groups.iter().map(|group| {
            let paint = group.material.and_then(|index| model.materials.get(index));
            let texture = group
                .texture
                .and_then(|index| textures.get(index)?.as_ref());
            (
                meshes.add(mesh(group)),
                materials.add(airs.before(material(paint, texture))),
            )
        });
        *work = Work::Done(parts.collect());
    }
}

/// Gives a ship its parts as soon as all its meshes are ready.
fn dress(
    ships: Query<(Entity, &Shape), With<Bare>>,
    workshop: Res<Workshop>,
    mut commands: Commands,
) {
    for (ship, shape) in &ships {
        let parts = shape
            .meshes
            .iter()
            .map(|(name, _)| match workshop.0.get(name) {
                Some(Work::Done(parts)) => Some(parts),
                _ => None,
            });
        let Some(meshes) = parts.collect::<Option<Vec<_>>>() else {
            continue;
        };
        commands
            .entity(ship)
            .remove::<Bare>()
            .with_children(|ship| {
                for (mesh, parts) in meshes.into_iter().enumerate() {
                    for (group, (shape, paint)) in parts.iter().enumerate() {
                        ship.spawn((
                            Piece([mesh, group]),
                            Mesh3d(shape.clone()),
                            MeshMaterial3d(paint.clone()),
                        ));
                    }
                }
            });
    }
}
```

`Coat` is Bevy's material with a small addition for ships in air, which `airs.before` prepares
(Volume 3, Chapter 14).

A Delta-glider becomes 122 entities. That sounds like a lot, but ten Delta-gliders share the same
triangles and the same materials, because the workshop keeps every mesh only once. Bevy notices this
and draws equal things together.

The ship itself has a `Transform` with its place relative to the camera and its attitude. Its
children have only their place on the ship, and for almost all of them that never changes:

```rust
/// Turns the ships.
fn turn(mut ships: Query<(&Attitude, &mut Transform)>) {
    for (attitude, mut transform) in &mut ships {
        transform.rotation = frame::rotation(attitude.0.attitude);
    }
}

/// What a system asks to find out whether the parts of a ship have to move.
type Moved = Or<(Changed<AnimationStates>, Changed<Children>)>;

/// Moves the parts of the ships.
fn pose(
    ships: Query<(&Shape, &AnimationStates, &Children), Moved>,
    mut pieces: Query<(&Piece, &mut Transform)>,
) {
    for (shape, states, children) in &ships {
        let changes = shape.animations.changes(&states.states());
        for &child in children {
            let Ok((Piece(piece), mut transform)) = pieces.get_mut(child) else {
                continue;
            };
            let (_, place) = shape.meshes[piece[0]];
            let change = shape.animations.of_group(&changes, *piece);
            *transform = frame::transform(DAffine3::from_translation(place) * change);
        }
    }
}
```

The filter `Moved` is worth a look. `Changed<AnimationStates>` finds the ships whose states somebody
has written to, and `Changed<Children>` those that have just got their parts. For all others the
system does nothing.

## A lamp for the ships

In Volume 1 we gave the planets a shader of their own, because each of them is lit from another
direction. A ship that we can see is always close to the camera, so for ships one lamp is enough. It
shines from the Sun to the camera, with the strength that sunlight has there, less what planets and
moons cover:

```rust
/// The lamp for everything with one of Bevy's materials. The globes have their own light.
#[derive(Component)]
pub(crate) struct Sunlight;

/// For something that no camera sees, but that throws a shadow.
pub(crate) const SHADOWS_ONLY: RenderLayers = RenderLayers::layer(2);

/// Up to which distances the shadows are drawn, and how finely. In a cockpit, the first
/// piece of the shadows is much smaller.
pub(crate) fn shadows(in_cockpit: bool) -> CascadeShadowConfig {
    let [nearest, first] = if in_cockpit { [0.05, 3.0] } else { [1.0, 30.0] };
    let builder = CascadeShadowConfigBuilder {
        minimum_distance: nearest,
        first_cascade_far_bound: first,
        maximum_distance: 1000.0,
        ..default()
    };
    builder.build()
}

fn hang_lamp(mut commands: Commands) {
    commands.spawn((
        Sunlight,
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        shadows(false),
        RenderLayers::layer(0).union(&SHADOWS_ONLY),
        OfFlight,
    ));
}

/// Lets the Sun shine as it does at the place of the camera, from where the ships that
/// we can see are not far away.
fn shine(
    eye: Res<Eye>,
    bodies: Query<(&State, &Radius, Has<Orbits>), With<Celestial>>,
    daylights: Daylights,
    lamp: Single<(&mut DirectionalLight, &mut Transform), With<Sunlight>>,
    mut sky: ResMut<GlobalAmbientLight>,
) {
    let ball = |state: &State, radius: &Radius| Ball {
        position: state.position,
        radius: radius.0,
    };
    let star = bodies.iter().find(|(_, _, in_orbit)| !in_orbit);
    let Some(sun) = star.map(|(state, radius, _)| ball(state, radius)) else {
        return;
    };
    let others = bodies.iter().filter(|(_, _, in_orbit)| *in_orbit);
    let left: f64 = others
        .map(|(state, radius, _)| 1.0 - sun.covered_by(ball(state, radius), eye.0))
        .product();
    let to_sun = (sun.position - eye.0).normalize_or(DVec3::X);
    let daylight = daylights.at(eye.0, to_sun);
    let strength = illuminance(sun.position.distance(eye.0));

    let (mut light, mut transform) = lamp.into_inner();
    light.illuminance = (strength * left) as f32;
    light.color = color(daylight.ray);
    let away = frame::direction(-to_sun);
    transform.look_to(away, away.any_orthonormal_vector());
    // In air, the sky shines from above, and the ground sends back a part of what falls
    // on it. In space the sky is black. The part of the ground stays there, too, with 3
    // percent of the sunlight, so that somebody can see the dark side of a ship. (The
    // original has a setting for this, `AmbientLevel`, with 2 of 255 as its default.)
    let ground = 0.12 * (daylight.sky + daylight.ray * left * 0.5);
    sky.brightness = (strength / PI) as f32;
    sky.color = color((daylight.sky + ground) / 2.0);
}

fn color(light: DVec3) -> Color {
    let [red, green, blue] = light.as_vec3().to_array();
    Color::linear_rgb(red, green, blue)
}
```

(`in_cockpit` and the second layer of the lamp are for the shadows inside a virtual cockpit, in
Volume 4, Chapter 3. `OfFlight` marks what disappears when a flight ends, in Chapter 6 of the same
volume.)

In space the `sky` in the last lines is black, because there is no air to scatter the light. Only
the part of the `ground` stays, with three percent of the sunlight, so that you can still see the
side of a ship that faces away from the Sun. Far away from all planets this is too much, because
that side would be black. In a low orbit it is too little, as you will see in Exercise 4.

## At work

![The Delta-glider of the scenario "DG Mk4 in orbit" in the simulator.](../images/screens/ch06-glider.png)

![Mir with a docked Delta-glider that is not yet in its place.](../images/screens/ch06-mir.png)

In the second picture something is wrong. The Delta-glider is docked, but it is *in* the station.
The scenario only says that the two are connected, and where the ship goes then is the subject of
Chapter 14.

The program of this chapter reads every mesh of the installation. For some of them it prints how
large they are, how many of their pictures it did not find, and for how many triangles the front is
on the side of the normals:

```text
mesh                        groups  triangles pictures  missing front, %
Atlantis/Atlantis               59      13923        2        0    100.0
Atlantis/AtlantisCockpit         3       4752        5        0    100.0
Atlantis/AtlantisVC            383      42082       15        0     99.8
Carina                          15       2276        1        0    100.0
DG/deltaglider                 122      11893       10        0     99.9
DG/deltaglidercockpit          141      10828       19        0    100.0
Dragonfly/Dragonfly            141       4784        6        0    100.0
ISS                            151       3644        3        0     99.9
Mir                             11       8128        8        0    100.0
Quadcopter/quadcopter            9        376        0        0    100.0
ShuttleA/ShuttleA               67       7846        6        0    100.0
ShuttlePB                        7        160        2        0     98.8
Wheel                           12        788        1        0    100.0

61 files with 222950 triangles, front 99.0 %
not a mesh: Hyperion.msh, line 1: ``: the file ends too early
```

One file is empty, and it is empty in the original, too. No picture is missing. One of them, in the
cockpit of the Delta-glider, is of a third kind, DXT5, which `Picture::dds` learned for the clouds
of Volume 3, Chapter 15.

The last part of the program follows the lowest corner of two wheels while the gear comes out:

```text
state                       0            0.25             0.5            0.75               1
nose wheel       0.1 -0.9 7.0    0.1 -0.9 7.0    0.1 -1.6 7.2    0.1 -2.3 7.7    0.1 -2.6 8.6
left wheel     -2.2 -0.9 -3.1  -2.3 -1.4 -3.1  -2.5 -1.9 -3.1  -2.9 -2.3 -3.1  -3.4 -2.5 -3.1
```

At 0.25 the nose wheel has not moved, because its doors are still opening. The main wheel swings out
from the beginning.

## How we know

The last column of the table is the best test that we have for the order of the corners. The people
who made these meshes gave most of them normals, and those point outward. If we had the rule the
wrong way around, the numbers would be close to zero. It does not show 100 everywhere, because a
normal belongs to a corner and not to a triangle, and where the surface has a sharp bend, a narrow
triangle can disagree with the mean of its three corners.

The reader itself has a test with a file that is small enough to check by eye, and one that reads
all files:

```rust
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn all_meshes_of_the_original() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let orbiter = Installation::new(folder);
    let ships = [
        "Atlantis",
        "DG",
        "Dragonfly",
        "ISS",
        "Quadcopter",
        "ShuttleA",
    ];
    let folders = ships.map(|ship| format!("{ship}/")).into_iter();
    let (mut models, mut lost) = (0, Vec::new());
    for folder in folders.chain([String::new()]) {
        for name in orbiter.names(&format!("Meshes/{folder}"), "msh") {
            // One file of the original is empty.
            if name == "Hyperion.msh" {
                continue;
            }
            let name = name.trim_end_matches(".msh");
            let model = Model::load(&orbiter, &format!("{folder}{name}"));
            let model = model.unwrap_or_else(|error| panic!("{error}"));
            let past = |index: Option<usize>, all: usize| {
                index.is_some_and(|index| index >= all)
            };
            for group in &model.groups {
                assert!(!group.triangles.is_empty());
                assert!(!past(group.texture, model.textures.len()), "{name}");
                if past(group.material, model.materials.len()) {
                    lost.push(name.to_owned());
                }
            }
            models += 1;
        }
    }
    assert_eq!(models, 61);
    // The station asks for materials 38 and 39, and has 36.
    assert!(lost.iter().all(|name| name == "ProjectAlpha_ISS"));
    assert!(!lost.is_empty());
}
```

This test found `GROUPS1`. It also found that the space station asks for two materials that its file
does not have. The original gives such a group its default material, and we give it a plain white
one.

For the movements there is one question that a test with numbers does not answer: is the sign right?
A left-handed frame, an axis that points to the left, an angle that is negative. We could compare
with the original's code and make the same mistake twice. But we know what a flap is for. When the
pilot wants the nose up, the ends of the elevator go up, so that the air pushes the tail down:

```rust
/// With the elevator at 1 the nose shall go up, so the ends of the flaps go up,
/// into the air that comes from the front.
#[test]
fn the_flaps_of_the_shuttle_pb() {
    let animations = shuttle_pb().animations;
    let end = DVec3::new(-2.0, -0.7, -2.5);
    let height = |states: [f64; 3]| {
        let changes = animations.changes(&states);
        let flap = animations.of_group(&changes, [0, 2]);
        flap.transform_point3(end).y - end.y
    };
    assert!(height([0.5; 3]).abs() < 1e-15);
    assert!(height([0.5, 0.5, 1.0]) > 0.2);
    assert!(height([0.5, 0.5, 0.0]) < -0.2);
    // The aileron turns the same flap, around the same axis.
    assert!(height([1.0, 0.5, 0.5]) < -0.1);
}
```

## What it leaves out

- Pictures in formats other than DXT1, DXT3, DXT5 and BMP.
- Normal maps, night maps and other additions for newer graphics clients. We only read what is in
  the mesh file.
- Most of the moving parts of the Delta-glider, and all of the ships whose modules we have not
  ported. Those ships are in the simulator, and you can see them, but nothing on them moves (Volume
  4).
- Flaps and rudders do nothing in space. They get their work in Volume 3.
- Flames, and the light and the shadows of the air (Volume 3, Chapters 14 to 16).
- The light of the planets. A planet below a ship is a large, bright lamp.

## Summary

- A mesh file is a list of groups with corners and triangles, then the materials and the names of
  the textures. Its rules are simple, and its exceptions are found by reading all files.
- The order of the corners says which side of a triangle is the front. Changing the sign of $z$ does
  not mirror the picture, so for Bevy two corners have to change their places.
- A missing normal is the mean of the triangles around a corner, weighted with their angles.
- The exponent of an old material becomes a roughness. The bright spots are similar, not equal.
- An animation is one number between 0 and 1. The place of every part follows from this number
  alone, and a part that hangs on another one takes over its movement.

## Exercises

1. A triangle has the corners $(0, 0, 0)$, $(0, 0, 1)$ and $(0, 1, 0)$ in the axes of a ship. Can
   somebody see its front who sits on the right side of the ship, at $x > 0$, or somebody on the
   left? *Hint:* compute the cross product.

2. Write a mesh file for a pyramid with a corner at the origin and one on each axis, with
   `NONORMAL`, and let `Model::read` compute its normals. Then look at them: the pyramid will look
   round. What do you have to change to make its edges sharp? *Hint:* how many corners does a cube
   have?

3. A robot arm has three joints that turn about the $z$ axis, with parts of 4, 3 and 1 meters behind
   them. When all angles are 0, it points along $x$. Build it as `Animations` and find out where its
   end is when the angles are 90, $-90$ and $-90$ degrees. Then check the result on paper.
   *Hint:* the joints must turn both ways, so where is the middle?

4. The Earth reflects about 30 % of the sunlight. A ship is 400 kilometers above the middle of its
   day side. How bright is the light on the side of the ship that faces the ground, compared with
   the sunlight on the other side? *Hint:* seen from far away, light from a surface gets thinner
   with the square of the distance from the *center* of the ball, and at the ground there are 30 %
   of the sunlight.

5. Write a function that starts the landing gear of the Delta-glider toward its other end, wherever
   it is at the moment. The whole way takes 6.7 seconds. What should happen if somebody presses the
   key while the gear is moving? *Hint:* only the speed has to change.
