# Chapter 10 · Vessels as Plugins

For more than twenty years people have written ships for Orbiter: Apollo, Soyuz, whole fictional
fleets. Each of them is a library for Windows, made for the interface of the original. We cannot
load these files, and no trick will change that. But we can make it easy to write the next ones.

This chapter is about the ways to do so. The best one needs no code at all, and we begin with it.
Then two ships of other people move in: a solar sail that the original has, and a small ship of our
own. Both live in crates that use only what the simulator shows to everybody. If something is
missing there, we notice it before a guest does.

**In this chapter you will learn:**

- how to live in a turning wheel
- how far one gets with a file, and how a file says what is wrong with it
- what a plugin may touch, and at which moment of a step
- how light pushes a mirror, and how to steer with it
- why a controller that waits too long makes a ship tumble
- why Rust has no plugins of the kind that C++ has, and what there is instead

## A station that is only a file

Many ships only need numbers and a mesh. The original has a configuration file for them. One of its
best examples is a space station, a wheel with a radius of 250 meters that turns around its axis.
The file says how often: `ZrotFreq = 0.0315` turns in a second. A comment explains the number. The
floor of the wheel pushes the crew toward the center with

$$
a = w^2 r = (2\pi \cdot 0.0315)^2 \cdot 250 \approx 9.8\ \mathrm{m/s^2},
$$

and this feels like the gravity of the Earth.

It is a nice comment, but nobody reads the line. In the source code of the original this word does
not appear. What the station really does is in the scenarios, which all say `VROT 0 0 10`, ten
degrees in a second. `ch10_station` lets it turn:

```text
a wheel with a radius of 250 m
  the file: once in 31.7 s, 1.00 g at the rim
a scenario: once in 36.0 s, 0.78 g at the rim

height    time   aside
 1.5 m  0.63 s   0.1 m
  10 m  1.67 s   2.0 m
 100 m  7.64 s 101.5 m
```

So the crew has lost a fifth of its weight. On the way we learn something about files: a reader that
ignores what it does not know is polite, and hides mistakes for decades.

Is gravity in a wheel like that at home? Let a ball fall. From outside, nothing pulls it. It leaves
the hand with the speed of the hand, and flies straight on until the rim comes in its way:

![A ball falls in the turning station from a height of 100 meters. From outside it flies straight on while the floor turns away. The crew sees it bend to the side and land 100 meters beside the place below the hand.](../images/ch10-wheel.svg)

```rust
/// A ball that somebody lets go in a wheel, at a height above the rim.
struct Fall {
    /// How long it flies, in seconds.
    time: f64,
    /// How far beside the place below the hand it lands, in meters along the rim.
    aside: f64,
}

impl Fall {
    fn new(radius: f64, rate: f64, height: f64) -> Self {
        // Nothing pulls the ball. It goes straight on, as fast as the hand has moved.
        let start = radius - height;
        let way = (radius.powi(2) - start.powi(2)).sqrt();
        let time = way / (rate * start);
        // The angle to the place where it lands, and that by which the floor has turned.
        let ball = (start / radius).acos();
        let floor = rate * time;
        Self {
            time,
            aside: radius * (floor - ball),
        }
    }
}
```

The hand is nearer to the center than the floor, so it is slower, and the ball stays behind. From a
tower of 100 meters it lands a hundred meters beside the place below, and from the hand of a person
eleven centimeters. The rate of the wheel cancels out: a faster wheel has a shorter fall, but the
place is the same. Inside, one says that a *Coriolis acceleration* $-2\thinspace \mathbf{w}\times\mathbf{v}$
bends the path. It is large in small and fast wheels, and this is why such stations are large.
Exercise 1 looks for the smallest one.

## A ship in a file

A configuration file of the original can have a mesh, a mass and docking ports, but no engine and no
door. For these its ships need a program. If you look into such a program, though, most of it is a
list: an engine here, with so much thrust, a door there, with a hinge. A list belongs in a file.

Our ship files can say all of this. They are written in TOML, the format in which Cargo describes a
crate. This is the beginning of one, for a small ship that we will meet again:

```toml
# The Cricket: a small ship for one person, with an air lock.

size = 2
mass = 900
inertia = [0.9, 0.9, 0.5]
eyes = [0, 0.4, 0.9]
exhaust-speed = 3000
module = "Cricket"

[[mesh]]
name = "Cricket"

[[tank]]
capacity = 150

[[engine]]
groups = ["main"]
at = [0, 0, -1.7]
push = [0, 0, 1]
thrust = 3000
flames = [{ length = 4, width = 0.25 }]

# The jets are all alike. Two of them always work together, so that they push the ship or
# turn it, and never both.
[[engine]]
groups = ["up", "pitch-up"]
at = [0, -0.9, 1]
push = [0, 1, 0]
thrust = 60
flames = [{ length = 0.6, width = 0.06 }]
```

An engine names the groups to which it listens. This is all that the autopilots need: they ask for a
torque, and find the engines that make it. A door has a number, which is its key, and says which
parts of the mesh move:

```toml
flames = [{ length = 0.4, width = 0.05 }]

# The key is Ctrl+1. The hatch is the second part of the mesh, and its hinge is in front.
[[device]]
title = "hatch"
number = 1
speed = 0.2
word = "HATCH"

[[device.moves]]
groups = [1]
turn = { hinge = [1.02, 0, 0.6], axis = [0, -1, 0], degrees = 110 }
```

### Reading it

The crate `serde` turns a file into structures. We write down what a file can contain, and get the
reader as a gift. An engine is this:

```rust
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
struct EngineSheet {
    /// The commands to which it listens.
    #[serde(default)]
    groups: Vec<Group>,
    at: Place,
    /// To where it pushes the ship.
    push: Direction,
    /// In vacuum, in newtons.
    thrust: Positive,
    thrust_at_sea_level: Option<Spanned<f64>>,
    exhaust_speed: Option<Positive>,
    /// The name of its tank. Without one, it is the first.
    tank: Option<Spanned<String>>,
    #[serde(default)]
    flames: Vec<FlameSheet>,
    #[serde(default)]
    puffs: Vec<PuffSheet>,
}
```

Two details decide whether people like such files or hate them.

The first is `deny_unknown_fields`. Whoever writes `trhust` gets an error, and not a ship with a
weak engine. The line `ZrotFreq` would not have survived for a day.

The second is that the types know what is possible. A mass is not an `f64`. It is a `Positive`, and
the only way to get one is through a check:

```rust
/// A place or an extent in the axes of the ship, in meters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(try_from = "[f64; 3]")]
struct Place(DVec3);

impl TryFrom<[f64; 3]> for Place {
    type Error = &'static str;

    fn try_from(numbers: [f64; 3]) -> Result<Self, Self::Error> {
        let place = DVec3::from(numbers);
        let is_number = place.is_finite().then_some(Self(place));
        is_number.ok_or("expected three finite numbers")
    }
}

/// A direction. The file need not give it the length 1.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(try_from = "Place")]
struct Direction(DVec3);

impl TryFrom<Place> for Direction {
    type Error = &'static str;

    fn try_from(Place(place): Place) -> Result<Self, Self::Error> {
        let direction = place.try_normalize().map(Self);
        direction.ok_or("a direction needs a length")
    }
}

/// A number that makes no sense if it is zero or less, such as a mass.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(try_from = "f64")]
struct Positive(f64);

impl TryFrom<f64> for Positive {
    type Error = &'static str;

    fn try_from(number: f64) -> Result<Self, Self::Error> {
        let is_positive = number > 0.0 && number.is_finite();
        let number = is_positive.then_some(Self(number));
        number.ok_or("expected a number above zero")
    }
}
```

After the reader has finished, nobody has to ask any more whether a direction has a length. Some
mistakes are only visible when one compares two parts of the file, for example an engine that wants
to use a tank that does not exist. These checks come later, when the ship is put together. For this
the reader remembers the place of each name in the file, in a `Spanned<String>`, so that this
complaint, too, has a line:

```rust
/// Why a text does not describe a ship.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flaw {
    /// The line. The first one is 1.
    pub line: usize,
    /// What is wrong with it.
    pub reason: String,
}

impl Flaw {
    fn new(text: &str, place: usize, reason: impl Into<String>) -> Self {
        let before = text.bytes().take(place);
        Self {
            line: 1 + before.filter(|&byte| byte == b'\n').count(),
            reason: reason.into(),
        }
    }

    fn of(error: &toml::de::Error, text: &str) -> Self {
        let place = error.span().map_or(0, |span| span.start);
        Self::new(text, place, error.message())
    }
}

impl fmt::Display for Flaw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}

impl Error for Flaw {}
```

`ch10_ship` makes some typical mistakes on purpose:

```text
line 4: expected a number above zero
line 19: a direction needs a length
line 112: expected a number from 1 to 9
line 13: missing field `capacity`
```

It also adds up what the engines of this ship do together. All the small ones are alike, and each
listens to two commands. The sums are clean:

```text
group        push in N     torque in N·m
main         [0, 0, 3000]  [0, 0, 0]
nose up      [0, 0, 0]     [120, 0, 0]
nose down    [0, 0, 0]     [-120, 0, 0]
nose left    [0, 0, 0]     [0, 120, 0]
nose right   [0, 0, 0]     [0, -120, 0]
bank left    [0, 0, 0]     [0, 0, -60]
bank right   [0, 0, 0]     [0, 0, 60]
right        [120, 0, 0]   [0, 0, 0]
left         [-120, 0, 0]  [0, 0, 0]
up           [0, 120, 0]   [0, 0, 0]
down         [0, -120, 0]  [0, 0, 0]
```

A command to turn does not push the ship away, and a command to move does not turn it. Whoever puts
one engine at a wrong place sees it in this table at once.

> [!NOTE]
> **Different from the original.** Three of its ships with a program are only a file here: the *Hubble
> Space Telescope*, the tug *Dragonfly* and a ball of half a ton for experiments. The files are in
> `crates/orbiter-core/ships`. The Dragonfly can do less than in the original, where it has fuel
> cells and a supply of air. The file says so in its line `missing`, and the Launchpad shows it.

### Folders of other people

A ship also needs a mesh, perhaps a scenario, perhaps textures. In the original one unpacks them
into the folder of the program, and they mix with its files. Whoever wants to get rid of an add-on a
year later has a problem.

Here each add-on stays in a folder of its own, with the same folders inside: `Config`, `Meshes`,
`Textures`, `Scenarios`. All of them lie on a shelf, the folder `Add-ons`. The part of our program
that finds files looks there first:

```rust
/// The folder that contains `Config`, `Scenarios` and the others, and the folders of
/// add-ons, which look the same.
#[derive(Clone, Debug)]
pub struct Installation {
    root: PathBuf,
    /// What is in the first of them hides a file with the same path in all others.
    add_ons: Vec<PathBuf>,
    /// Programs that describe ships.
    modules: Modules,
}

impl Installation {
    /// An installation in this folder.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            add_ons: Vec::new(),
            modules: Modules::default(),
        }
    }

    /// Finds a file by its path below the folder, such as `Config\Earth.cfg`. Upper and
    /// lower case do not matter, and both kinds of slashes separate folders.
    pub fn find(&self, path: &str) -> Result<PathBuf, FileError> {
        self.all(path).next().ok_or_else(|| FileError {
            path: self.root.join(path),
            problem: FileProblem::Missing,
        })
    }

    /// All files or folders with a path below one of the folders. The one that counts is
    /// the first.
    pub(crate) fn all(&self, path: &str) -> impl Iterator<Item = PathBuf> {
        let roots = self.add_ons.iter().chain([&self.root]);
        roots.flat_map(move |root| below(root.clone(), path))
    }

    /// The names of the files in a folder that end with `.extension`, sorted. A folder
    /// that does not exist has none.
    pub fn names(&self, folder: &str, extension: &str) -> Vec<String> {
        self.entries(folder, |name, _| {
            name.rsplit_once('.')
                .is_some_and(|(_, end)| end.eq_ignore_ascii_case(extension))
        })
    }

    /// The names of the folders in a folder, sorted.
    pub fn folders(&self, folder: &str) -> Vec<String> {
        self.entries(folder, |_, path| path.is_dir())
    }

    /// The names of everything in a folder that the caller wants, sorted.
    fn entries(
        &self,
        folder: &str,
        is_wanted: impl Fn(&str, &Path) -> bool,
    ) -> Vec<String> {
        let entries = self
            .all(folder)
            .filter_map(|path| fs::read_dir(path).ok())
            .flatten()
            .flatten();
        let mut names: Vec<_> = entries
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                is_wanted(&name, &entry.path()).then_some(name)
            })
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// Reads a text file.
    pub fn read(&self, path: &str) -> Result<TextFile, FileError> {
        let (path, bytes) = self.read_bytes(path)?;
        let text = decode(&bytes).into_owned();
        Ok(TextFile { path, text })
    }

    /// Reads any file, and says where it was.
    pub fn read_bytes(&self, path: &str) -> Result<(PathBuf, Vec<u8>), FileError> {
        let path = self.find(path)?;
        match fs::read(&path) {
            Ok(bytes) => Ok((path, bytes)),
            Err(error) => Err(FileError {
                path,
                problem: FileProblem::Unreadable(error),
            }),
        }
    }
}

/// Everything with this path below a folder, the most exact one first.
fn below(folder: PathBuf, path: &str) -> Box<dyn Iterator<Item = PathBuf> + '_> {
    const SLASHES: [char; 2] = ['/', '\\'];
    let path = path.trim_start_matches(SLASHES);
    let (name, rest) = path.split_once(SLASHES).unwrap_or((path, ""));
    if name.is_empty() {
        return Box::new(iter::once(folder));
    }
    Box::new(spellings(folder, name).flat_map(|inside| below(inside, rest)))
}

/// The files and folders with this name in `folder`: first the one that is written in the
/// same way, then all others. No name leads out of the folder.
fn spellings(folder: PathBuf, name: &str) -> impl Iterator<Item = PathBuf> {
    // `..` is not the only way out. On Windows `C:` is one, too.
    let mut parts = Path::new(name).components();
    let is_inside = matches!(parts.next(), Some(Component::Normal(_)));
    let is_inside = is_inside && parts.next().is_none();
    let exact = Some(folder.join(name)).filter(|path| is_inside && path.exists());
    let found = exact.clone();
    let others = iter::once_with(move || {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        let mut same: Vec<_> = entries
            .filter(|entry| entry.file_name().eq_ignore_ascii_case(name))
            .map(|entry| entry.path())
            .collect();
        // The order of a folder is not the same on all disks.
        same.sort();
        match found {
            // This disk makes no difference between the two ways to write it.
            Some(exact) if !same.contains(&exact) => Vec::new(),
            Some(exact) => same.into_iter().filter(|path| *path != exact).collect(),
            None => same,
        }
    });
    exact.into_iter().chain(others.flatten())
}
```

Since Volume 1, everything asks this structure for its files. So one change is enough, and an add-on
can replace the texture of the Moon as well as bring a ship. The page *Files* of the Launchpad has a
switch for each add-on. To take one away, delete its folder.

## What code can do

Some ships do things that are in no list. For them there are plugins.

You know them already. A plugin in Bevy is a function that adds components, systems and resources to
a program, and every chapter of this book has written some. There is no second interface for guests.
What a guest needs in addition is small: a way to say "this ship is mine".

```rust
/// A class of ships that is a program.
#[derive(Clone, Copy, Debug)]
pub struct Module {
    /// The name that a file in `Config/Vessels` has behind `Module =`. A scenario can also
    /// use it as the class of a ship, and then nobody needs such a file.
    pub name: &'static str,
    /// Says what the ship is made of, if this is not in a ship file.
    /// C++: `VESSEL2::clbkSetClassCaps`.
    pub design: Option<Maker>,
    /// Whether it only helps the files that name it. Then it is no class by itself.
    pub needs_file: bool,
    /// Gives a new ship what only this class has, and reads the notes of the scenario about
    /// it. C++: `ovcInit`, `VESSEL2::clbkLoadStateEx`.
    pub rig: fn(&mut EntityWorldMut, &Notes) -> Result<(), Mistake>,
    /// Writes these notes again. C++: `VESSEL2::clbkSaveState`.
    pub write: fn(&World, Entity, &mut Notes),
}

impl Module {
    /// The program for a ship file that names it. Its functions do nothing.
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            design: None,
            needs_file: false,
            rig: |_, _| Ok(()),
            write: |_, _, _| {},
        }
    }
}
```

In the original a ship is an object of a class derived from `VESSEL4`, with some thirty virtual
functions. Here it is a name and three functions. The first says what the ship is made of, if no
file does. The second gives a new ship what only this ship has. The third writes this into a saved
scenario. All the other virtual functions are places in our schedule, and Appendix A translates
them.

![One step, from the planets to the new states. A plugin steers before the engines and pushes after them, or looks at the result at the end.](../images/ch10-moments.svg)

Three of these places have names, because almost every ship needs one of them:

```rust
/// The moments of a step in which a module can take part. The first two are in the phase
/// [`StepPhase::Forces`].
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Moment {
    /// Before the engines hear what the pilot wants. C++: `VESSEL2::clbkPreStep`.
    Steer,
    /// After the engines, for everything else that pushes a ship. Systems add to its
    /// [`Push`](crate::turning::Push). C++: `VESSEL::AddForce`.
    Push,
    /// At the very end, when everything is at its new place and nothing touches any more.
    /// C++: `VESSEL2::clbkPostStep`.
    Watch,
}

/// The longest step, in seconds, that a ship can take. Whoever steers looks only once in a
/// step, and sees what this has done one step later. If a frame is longer than this, the
/// world takes several steps.
// New: a plugin of the original has to live with whatever step comes.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct LongestStep(pub f64);
```

The structure below them, `LongestStep`, has a story. We come to it soon.

There is one more thing that a guest must not do: stop the flight. If a scenario has a line that a
plugin cannot read, its ship comes without it, and the program prints what was wrong.

## The sail

The ship of the original that we want to move into a crate of its own has no engine and no tank. It
is a mirror with a diameter of a kilometer, and light pushes it.

### Light has momentum

A photon carries energy $E$ and momentum $E/c$. At the distance of the Earth, 1361 watts of sunlight
arrive on each square meter. Divided by the speed of light this is a pressure:

$$
p = \frac{1361\ \mathrm{W/m^2}}{299\thinspace 792\thinspace 458\ \mathrm{m/s}} \approx 4.5\ \mathrm{\mu Pa}.
$$

A black square takes this momentum. A mirror sends the light back, and takes it twice. If it is
tilted by an angle $\theta$, two things happen. It catches less light, by a factor $\cos\theta$. And
of the momentum, only the part along its normal turns around, which is a second $\cos\theta$. So the
push is $2 p A \cos^2\theta$, and it always goes along the normal, away from the lit side:

```rust
/// The push on a flat mirror with an area in m². It goes straight away from the lit side,
/// whichever of the two this is. The normal has the length 1.
// DIVERGES: the original counts the angle between light and mirror only once. A mirror that
// is turned away also catches less light.
pub fn on_mirror(flux: DVec3, normal: DVec3, area: f64) -> DVec3 {
    let pressure = flux.length();
    if pressure == 0.0 {
        return DVec3::ZERO;
    }
    let slant = flux.dot(normal) / pressure;
    normal * (2.0 * pressure * area * slant * slant.abs())
}
```

> [!NOTE]
> **Different from the original.** The original counts the cosine only once. It takes the part of
> the flux along the normal, and forgets that a tilted mirror also is a smaller one. Near a tilt of
> zero nobody notices. At 60° its sail has twice the push that it should have.

Why would one tilt a sail? Because the push straight away from the Sun is not the interesting one.
Light and gravity both fall with the square of the distance. So a sail that faces the Sun flies as
if the Sun had less mass. To go somewhere, one has to push along the orbit, or against it. That is
the part to the side, $\cos^2\theta \sin\theta$:

![The push away from the Sun falls from one to zero between 0 and 90 degrees. The push to the side is largest at a tilt of 35.3 degrees, where it is 38 percent of the greatest push.](../images/ch10-tilt.svg)

It is largest at 35.3°, and we will meet this angle in the instrument. `ch10_sail` prints the
numbers for the sail of the original:

```text
the pressure of light near the Earth: 4.56 µPa

  tilt  away from the Sun  to the side
  0.0°          7.45 N         0.00 N
 20.0°          6.18 N         2.25 N
 35.3°          4.06 N         2.87 N
 45.0°          2.63 N         2.63 N
 60.0°          0.93 N         1.61 N
 80.0°          0.04 N         0.22 N

100 kg, 0.13 g for a square meter
day   distance       speed    tilt
  0    1.00 AU   29.8 km/s    0.0°
  1    1.00 AU   30.4 km/s    1.0°
  5    1.05 AU   41.1 km/s    4.7°
 10    1.17 AU   60.1 km/s    8.4°
 20    1.60 AU   88.3 km/s   12.3°
 50    3.45 AU  118.2 km/s   14.0°
100    7.06 AU  129.4 km/s   13.6°
```

Seven newtons for 100 kilograms! After a hundred days the ship is beyond the orbit of Jupiter, and
more than seven times as fast as Voyager 1 is now. The reason is in the line above the table: a
square meter of this ship weighs 0.13 grams. The Japanese probe IKAROS, which flew with a real sail
in 2010, had a film of 7.5 micrometers. A square meter of it weighs about ten grams, without the
ship. The *Flying Dutchman* of the original is a fine name for a ship that cannot exist. Exercise 4
computes the real one.

### Four paddles

![The solar sail over a cloudy continent. At the ends of its four masts it has paddles, and each is askew by twenty degrees.](../images/screens/ch10-sail.png)

At the end of each mast there is a paddle of 7812 square meters, which can turn around the mast.
These numbers and the mesh are from the original, and the function that makes the design looks like
that of every other ship. New is the light on each paddle:

```rust
/// The way that a paddle points after it has turned by an angle around its mast.
fn normal(mast: DVec3, angle: f64) -> DVec3 {
    DQuat::from_axis_angle(-mast.abs().normalize(), angle) * DVec3::Z
}

/// The force of the light on a paddle at the end of a mast, and its torque around the
/// center of the sail. C++: `SolarSail::clbkPreStep`.
fn on_paddle(light: DVec3, mast: DVec3, angle: f64) -> (DVec3, DVec3) {
    let force = on_mirror(light, normal(mast, angle), PADDLE);
    (force, force.cross(mast))
}

/// The force and the torque of the light on the sail with its paddles at these angles.
/// C++: `SolarSail::clbkGetRadiationForce`.
pub fn load(light: DVec3, angles: [f64; 4]) -> (DVec3, DVec3) {
    let sail = on_mirror(light, DVec3::Z, PI * RADIUS.powi(2));
    let paddles = MASTS.into_iter().zip(angles);
    paddles.fold((sail, DVec3::ZERO), |(force, torque), (mast, angle)| {
        let (push, turn) = on_paddle(light, mast, angle);
        (force + push, torque + turn)
    })
}

/// The angles of the paddles, in radians from the middle.
pub fn angles(states: &AnimationStates) -> [f64; 4] {
    let mut states = states.0.iter().map(|paddle| (paddle.state - 0.5) * PI);
    std::array::from_fn(|_| states.next().unwrap_or(0.0))
}

/// A sail that does not stand on the ground.
type Free = (With<Paddles>, Without<Landed>);

/// Lets the light push.
fn push(mut sails: Query<(&Sunshine, &AnimationStates, &mut Push), Free>) {
    for (light, states, mut push) in &mut sails {
        let (force, torque) = load(light.0, angles(states));
        push.force += force;
        push.torque += torque;
    }
}
```

A test compares the normal of each paddle with the picture on the screen. In the original the two do
not agree. The pictures of its paddles turn one way, and the force follows a paddle that turns the
other way. In twenty years nobody has seen it, because only a script can move these paddles, and one
has to compare a picture with a motion that takes minutes. We keep the forces and correct the
picture.

We also want to fly with the stick. The pilot gives a rate, the difference to the present rate gives
a torque, and somebody has to find four angles for three torques. There is no formula for the
inverse, since every paddle does a bit of everything. But it is easy to compute what a small change
of each angle would do. So we take a step in the best direction, look again, and repeat:

```rust
/// The angles of the paddles for which the light turns the sail with this torque.
///
/// Four angles make three torques, and none of the relations is a straight line. So this
/// begins with a guess, looks what a small change of each paddle does, and goes where the
/// torque should be. Then it looks again from there.
fn aim(light: DVec3, wish: DVec3) -> [f64; 4] {
    /// Four blades of a windmill, 20° askew, two for one way around and two for the other.
    const REST: f64 = PI / 9.0;
    const GUESS: [f64; 4] = [REST, -REST, -REST, REST];
    const SMALL: f64 = 1e-4;
    let most = 2.0 * light.length() * PADDLE * ARM;
    if most == 0.0 {
        return GUESS;
    }
    let torque = |(mast, angle)| on_paddle(light, mast, angle).1 / most;
    let mut angles = GUESS;
    for _ in 0..12 {
        let now: DVec3 = MASTS.into_iter().zip(angles).map(torque).sum();
        let missing = wish / most - now;
        let slopes: [DVec3; 4] = std::array::from_fn(|paddle| {
            let (mast, angle) = (MASTS[paddle], angles[paddle]);
            (torque((mast, angle + SMALL)) - torque((mast, angle - SMALL)))
                / (2.0 * SMALL)
        });
        // The smallest change that does it. The number on the diagonal keeps a paddle quiet
        // that can do nothing.
        let work = slopes.iter().fold(DMat3::IDENTITY * 1e-4, |sum, slope| {
            sum + DMat3::from_cols(slope * slope.x, slope * slope.y, slope * slope.z)
        });
        let way = work.inverse() * missing;
        for (angle, slope) in angles.iter_mut().zip(slopes) {
            let change = slope.dot(way).clamp(-0.5, 0.5);
            *angle = (*angle + change).clamp(-FRAC_PI_2, FRAC_PI_2);
        }
    }
    angles
}
```

This is *Newton's method* for more unknowns than equations. Among the many ways to get the torque it
takes the one with the smallest changes. The matrix `work` is only 3×3, however many paddles there
are. After twelve rounds the torque is right to a thousandth of what a paddle can do, for light from
any direction. The place from where the search begins is worth a look, too. Four paddles that lie
flat can do nothing for small wishes, because there the cosine is at its summit. At 20° each small
change has an effect. This is how a helicopter with four rotors holds its heading: two blades push
one way around, and two the other way.

### Too late

The first version of the autopilot flew well. Then the program let it fly for a hundred days, in
steps of ten minutes, and it tumbled like a leaf.

The reason is worth knowing, because every controller has it. In each step the system looks at the
rate, and decides how the paddles have to be. But the rate that it sees is that of the beginning of
the step, and the paddles act until its end. In between, the ship has turned, the light comes from
another side, and the light has a firm grip on a sail with an inertia of 300,000 kg·m². A small tilt
turns it further within a minute. Whoever looks once in ten minutes always reacts to something that
is long gone.

There are two cures, and we need both. The controller does not try to correct a mistake at once, but
over at least four steps. And the ship says how often it needs to be asked:

```rust
/// What the system that moves the paddles has to know about a sail.
#[derive(QueryData)]
#[query_data(mutable)]
struct Sailor {
    pilot: &'static Pilot,
    light: &'static Sunshine,
    attitude: &'static Attitude,
    rigid: &'static Rigid,
    mass: &'static Mass,
    states: &'static mut AnimationStates,
    paddles: &'static mut Paddles,
}

/// Turns the paddles so that the sail turns as fast as the stick says. If nobody
/// touches the stick, it stops.
// DIVERGES: in the original only a script can move the paddles.
fn steer(clock: Res<Clock>, mut sails: Query<Sailor>) {
    /// The rate for a stick at its end, in radians per second: a fifth of a degree.
    const FASTEST: f64 = 0.0035;
    /// In so many seconds the wrong part of a rate should be gone.
    const PATIENCE: f64 = 10.0;
    /// How much of its way a paddle goes in a second.
    const SPEED: f64 = 0.1;
    for mut sail in &mut sails {
        let stick = sail.pilot.stick();
        if sail.paddles.is_held && stick == DVec3::ZERO {
            continue;
        }
        sail.paddles.is_held = false;
        let wrong = stick * FASTEST - sail.attitude.0.spin;
        // The paddles answer a step later. If this corrected everything in a single
        // step, it would correct the same mistake twice, and the sail would begin to
        // tumble.
        let time = PATIENCE.max(4.0 * clock.step());
        let wish = wrong * sail.rigid.0.inertia * sail.mass.0 / time;
        // More than half of what one paddle can do is not to be had around every axis.
        let light = sail.light.0;
        let most = light.length() * PADDLE * ARM;
        let angles = aim(light, wish.clamp_length_max(most));
        for (paddle, angle) in sail.states.0.iter_mut().zip(angles) {
            paddle.send(0.5 + angle / PI, SPEED);
        }
    }
}
```

(In the original, only a script can move the paddles. If one does it here, `is_held` keeps them
where they are until the next touch of the stick. Chapter 11 is about scripts.)

The component `LongestStep(10.0)` comes with the ship. If time runs 1000 times faster, a frame is
longer than this, and the world takes several steps for it. The computer of the Space Shuttle in
Chapter 5 had the same problem. Its solution was hidden inside of our simulator, and only the guest
showed us that others need it as well.

## An instrument of its own

The sail brings a page for the multifunction displays. Since Volume 2 an instrument is a structure
with a trait, and the displays do not know which ones there are. So a guest can offer another one:

```rust
/// A mode of the displays that only a sail has.
#[derive(Clone, Copy, Debug, Default)]
pub struct SailMode;

impl Instrument for SailMode {
    fn about(&self) -> About {
        About {
            name: "Solar sail",
            kind: "SolarSail",
            key: 'W',
        }
    }

    fn is_for(&self, cockpit: Cockpit) -> bool {
        cockpit.world.get::<Paddles>(cockpit.ship).is_some()
    }

    fn buttons(&self) -> &[Button] {
        &[]
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        let mut sketch = mfd::page("Solar sail");
        let ship = cockpit.world.entity(cockpit.ship);
        let parts = ship.get_components::<(&Sunshine, &AnimationStates)>();
        if let (Ok((light, states)), Some(mass)) = (parts, cockpit.mass(cockpit.ship)) {
            let (force, _) = load(light.0, angles(states));
            dial(&mut sketch, light.0);
            numbers(&mut sketch, light.0, force, mass);
        }
        sketch
    }

    fn press(&mut self, _key: char, _world: &mut World, _ship: Entity) -> Answer {
        Answer::Ignored
    }
}
```

![The page of the sail in the right display. The Sun is behind the sail and to the right. The green circle shows the tilt for the greatest push to the side.](../images/screens/ch10-sail-mode.png)

The function `is_for` keeps it out of the menus of all other ships. The circle in the middle is the
tilt of 35.3°. If you keep the yellow mark on it, in front of you or behind you along the orbit, the
sail climbs or sinks as fast as it can.

## Your own ship

Now the ship of the file above. It lives in the folder `templates/cricket`, and you are meant to
copy it. The Cricket has an engine, a hatch and an air lock, and all of it is in its file. Only one
thing is not, and this is what the program is for. If somebody opens the hatch in space, the air
rushes out, and it pushes the ship.

This happened to the most famous ship of all. When the *Eagle* separated from the *Columbia* in
1969, it got a velocity of 0.4 feet per second. An orbit later it was about 20,000 feet ahead of the
place that its computer had in mind, and it landed almost seven kilometers beyond the planned point.
One often reads that air in the tunnel between the ships was to blame. The mission report is more
careful. It lists firings of the thrusters, the push of the separation, flying in formation, a
cooler that blew off steam, and "possibly tunnel and cabin venting".

How hard does air push? A gas that streams from a tank into empty space through a hole reaches the
speed of sound in the hole, and not more. For air this gives two numbers: the flow and the push for
each square meter of the hole. The rest is a system:

```rust
/// Lets the air out through the open part of the hatch, as fast as sound.
fn leak(
    clock: Res<Clock>,
    mut ships: Query<(&mut Lock, &Switches, &AnimationStates, &mut Push)>,
) {
    /// The number of the hatch in the ship file.
    const HATCH: Device = Device::Own(1);
    /// The hole when the hatch is open, in m², and where it is.
    const HOLE: f64 = 0.5;
    const PLACE: DVec3 = DVec3::new(1.0, 0.0, 0.2);
    /// How much of the pressure times the hole is flow, and how much is push, for a gas
    /// like air that streams into nothing.
    const FLOW: f64 = 0.6847;
    const PUSH: f64 = 1.2679;
    let speed = Lock::WARMTH.sqrt();
    let step = clock.step();
    for (mut lock, switches, states, mut push) in &mut ships {
        let is_open = switches.state(HATCH, states).unwrap_or(0.0);
        if is_open == 0.0 || lock.air == 0.0 || step == 0.0 {
            continue;
        }
        // The part of the air that leaves in a second. The rest leaves ever more slowly.
        let rate = FLOW * is_open * HOLE * speed / Lock::VOLUME;
        let lost = lock.air * -(-rate * step).exp_m1();
        lock.air -= lost;
        let force = DVec3::NEG_X * (lost / step * speed * PUSH / FLOW);
        push.force += force;
        push.torque += force.cross(PLACE);
    }
}
```

The part of the air that leaves in a step is computed with an exponential function, because the
pressure falls all the time. With `rate * step` alone, a long step could take out more air than
there is. The force is what leaves, times its effective speed of 537 m/s. The lock itself is a
component, and the scenario can say how much is in it:

```rust
/// The air lock behind the hatch.
#[derive(Component, Clone, Copy, Debug)]
struct Lock {
    /// The air in it, in kilograms.
    air: f64,
}

impl Lock {
    /// How much room there is, in m³.
    const VOLUME: f64 = 2.0;
    /// The square of the speed that belongs to air at 20 °C, in (m/s)²: the gas constant of
    /// air times the temperature.
    const WARMTH: f64 = 287.05 * 293.15;
    /// The air at the pressure of the ground, in kilograms.
    const FULL: f64 = 101_325.0 * Self::VOLUME / Self::WARMTH;

    /// The pressure, in pascals.
    fn pressure(self) -> f64 {
        self.air * Self::WARMTH / Self::VOLUME
    }
}

/// A new ship gets its lock. The scenario can say `AIR 1.5`.
fn rig(ship: &mut EntityWorldMut, notes: &Notes) -> Result<(), Mistake> {
    let air = notes.read("AIR", |line| line.number())?;
    ship.insert(Lock {
        air: air.unwrap_or(Lock::FULL),
    });
    Ok(())
}

/// The same line for a saved flight.
fn write(world: &World, ship: Entity, notes: &mut Notes) {
    if let Some(lock) = world.get::<Lock>(ship) {
        notes.set("AIR", lock.air);
    }
}
```

Every ship wants to show something. A window needs a title and a function that gets the world:

```rust
/// The window of the air lock: a bar for the pressure, and a button that fills it again.
fn lock_window(ui: &mut egui::Ui, world: &mut World) {
    let ship = world.resource::<Focus>().0;
    let parts = ship.and_then(|ship| {
        let ship = world.get_entity_mut(ship).ok()?;
        ship.into_mut::<Lock>()
    });
    let Some(mut lock) = parts else {
        ui.label("This ship has no air lock.");
        return;
    };
    let part = (lock.air / Lock::FULL) as f32;
    let words = format!("{:.1} kPa", lock.pressure() / 1e3);
    ui.add(egui::ProgressBar::new(part).text(words));
    if ui.button("Fill").clicked() {
        lock.air = Lock::FULL;
    }
}
```

It appears in the list of the window *Functions* (`Ctrl`+`F4`), next to those of the program. And
this is the whole rest:

```rust
fn main() -> AppExit {
    Simulator::default()
        .with(cricket)
        .with_add_on(concat!(env!("CARGO_MANIFEST_DIR"), "/add-on"))
        .run()
}

/// Everything that belongs to the ship.
fn cricket(app: &mut App) {
    app.add_ship(Module {
        rig,
        write,
        ..Module::new("Cricket")
    })
    .add_systems(SimStep, leak.in_set(Moment::Push))
    .add_window("Air lock", "How much air is behind the hatch", lock_window);
}
```

Our program has become a library for this. Its own `main` has a single line, which adds the sail in
the same way. `cargo run --release -p cricket` starts the simulator with one more ship:

![The Cricket over the ocean, with its orange hatch open. The window of the air lock shows a pressure of zero.](../images/screens/ch10-hatch.png)

The mesh is a program, too. `shape.rs` lets a line turn around an axis, as a potter does, and writes
the result as a file of the original. A ship like this needs no drawing program.

A plugin also needs a test. `Trial` is a world that is as small as possible: a star, and one ship
far away from it. It needs none of the original's files, so your tests run everywhere:

```rust
#[test]
fn the_air_pushes_the_ship_when_the_hatch_opens() {
    // One flight with a full lock, and one with an empty lock.
    let [full, empty] = [Lock::FULL, 0.0].map(|air| {
        let mut notes = Notes::default();
        notes.set("AIR", air);
        let trial = Trial::new(cricket, FOLDER, "Cricket", notes);
        let mut trial = trial.expect("a ship file without mistakes");
        operate(
            trial.app.world_mut(),
            trial.ship,
            Device::Own(1),
            Turn::Open,
        );
        trial.fly(300, 1.0 / 60.0);
        trial
    });
    assert!(full.part::<Lock>().air < 1e-3 * Lock::FULL);
    let velocities = [&full, &empty].map(|ship| ship.part::<State>().velocity);
    // 2.4 kg of air at 537 m/s, against a ship of 1050 kg. While the air streams out,
    // the ship begins to turn, and so the last of it pushes in another direction.
    let gain = velocities[0].distance(velocities[1]);
    let most = 2.408 * 537.1 / 1050.0;
    assert!((0.98..1.0).contains(&(gain / most)), "{gain} {most}");
    // The nose turns to the left, by 16 degrees in a second.
    let spin = full.part::<Attitude>().0.spin.y.to_degrees();
    assert!((spin - 15.7).abs() < 0.1, "{spin}");
}
```

Two flights are compared, one with air in the lock and one without. What gravity and light do is the
same for both, and cancels out.

## Four ways to add code

A crate that is compiled into the program is a good answer for people who write Rust, and a bad one
for people who only want to install something. What else is there?

| | Compiled in | Dynamic library | WebAssembly | Lua |
|---|---|---|---|---|
| speed | full | full | a call costs some 50 ns | enough for logic |
| users need | a Rust compiler, or a build made by somebody | a file | a file | a file |
| the same file on all systems | no | no | yes | yes |
| a mistake in it | often found by the compiler, else a panic | can crash the program | stops the guest | stops the script |
| can read your files | yes | yes | only if allowed | only if allowed |
| access to the world | everything | everything, in theory | what the interface offers | what the interface offers |

**A dynamic library** would be nearest to the original. But Rust does not promise how a structure
lies in memory. A plugin and the program must be built with the same compiler, the same versions of
all libraries and the same options, or a `Transform` in one is not a `Transform` in the other, and
nobody notices before it is too late. Bevy had a loader for such plugins, and removed it in version
0.15 because it was unsound. An interface of plain C functions would work. This is what the original
has, and with it we would get its fate: `VESSEL`, `VESSEL2`, `VESSEL3` and `VESSEL4` exist because
the old class could never change.

**WebAssembly** is the most interesting candidate. A guest is one file for all systems. It can be
written in several languages, and it lives in a cage: it sees its own memory and the functions that
we give to it, and nothing else. `ch10_cage` tries this with the interpreter `wasmi`. The list of
what a guest may use is empty, and it has fuel for ten thousand instructions:

```rust
/// What a guest may use up in one call. Nearly every instruction costs one unit.
const FUEL: u64 = 10_000;

/// A guest that has been checked and is ready.
struct Guest {
    store: Store<()>,
    steer: TypedFunc<(f64, f64), f64>,
}

impl Guest {
    fn new(text: &str) -> Result<Self, wasmi::Error> {
        let mut config = Config::default();
        config.consume_fuel(true);
        let engine = Engine::new(&config);
        let module = Module::new(&engine, text)?;
        let mut store = Store::new(&engine, ());
        // The list of everything that a guest can ask for. It is empty.
        let offers = Linker::new(&engine);
        let guest = offers.instantiate_and_start(&mut store, &module)?;
        let steer = guest.get_typed_func(&store, "steer")?;
        Ok(Self { store, steer })
    }

    /// Asks the guest once. The second answer is what this has cost.
    fn ask(&mut self, wanted: f64, rate: f64) -> Result<(f64, u64), wasmi::Error> {
        self.store.set_fuel(FUEL)?;
        let answer = self.steer.call(&mut self.store, (wanted, rate))?;
        Ok((answer, FUEL - self.store.get_fuel()?))
    }
}
```

The first guest is a little autopilot. After it come three that do not behave. The first of these
never returns. The second wants to read a file, and the third looks behind the end of its memory:

```text
time    rate  answer  fuel
 0.0  0.0000   1.000   269
 0.5  0.0100   1.000    10
 1.0  0.0200   1.000    10
 1.5  0.0267   0.328    10
 2.0  0.0289   0.107    10
 2.5  0.0296   0.035    10
 3.0  0.0299   0.012    10

sleeper: all fuel consumed by WebAssembly
thief: cannot find definition for import (files,read) with type Func(FuncType { core: FuncType { params: [I32], results: [I32] } })
burglar: out of bounds memory access
```

None of them harms us, and a call is cheap: 44 nanoseconds on the computer on which this book was
written. So speed is not the problem, and neither is safety. The work is. A guest can only use what
we offer in a list of functions, with numbers in and numbers out. Such a list for a whole ship is as
long as that of the original, and has to be kept stable for years.

The next chapter needs exactly such a list, for Lua. It makes sense to write it once, learn from it
what people need, and offer it to WebAssembly later. So our decision is: not in version 1.0.

![How to choose. Most wishes end at a file or a script.](../images/ch10-options.svg)

And so we recommend: a file first, then a script, then a crate.

## In Orbiter

A module exports `InitModule` and `ExitModule`, a ship `ovcInit` and `ovcExit`. The simulator loads
the library when the first ship of its class appears, and calls the virtual functions of the object
that `ovcInit` returns. A plugin can do whatever a Windows program can do. This freedom made Orbiter
great. It is also why most of these plugins need exactly the version for which they were made.

We have the opposite problem. Our interface consists of all public components, and it changes with
every version of Bevy. A plugin names the version for which it was written, like every crate, and
the compiler finds what has changed. We do not promise more than this yet.

May a plugin change the physics? Yes. In the original there is `AddForce`, and here a system can
write whatever it can see. Our tests with golden numbers hold for the simulator without guests.

## At work

`cargo run --release -- --scenario "Navigation/Space Physics/Solar sail"` starts near the sail, and
in the same orbit a Delta-glider is waiting with which you can look at it. Open the page of the sail
with `Shift`+`F1` and `Shift`+`W`. Then turn the sail with the stick, slowly. A fifth of a degree in
a second is the fastest that the paddles allow, and light needs one or two minutes to get there. The
scenario asks you to enable the pressure of light in the settings. For the sail this is not
necessary here: a ship that is made for light always feels it. The setting is for all others, on
which light pushes as on a square half black and half a mirror. Ships that touch the ground are left
out, because a ship that something pushes never comes to rest. In the original only engines keep it
awake.

Near the Earth, a sail that never turns gains nothing. On one half of the orbit it is pushed ahead,
and on the other half back. Turn it so that it is edge-on when it flies toward the Sun, and tilted
when it flies away. The satellite LightSail 2 did this from 2019 to 2022, twice in each orbit.

## How we know

- `a_mistake_has_a_line` makes ten mistakes in a ship file and compares the lines and the words of
  the complaints.
- `a_class_can_be_a_file_a_program_or_both` tests every way in which a class can get its design.
- `a_plugin_brings_a_ship_that_the_simulation_does_not_know` flies a balloon that exists only in the
  test.
- `a_paddle_points_where_its_picture_points` found the mistake in the original.
- `the_paddles_find_the_torque_in_slanted_light` asks for 288 torques in light from 24 directions.
- `the_stick_turns_the_sail_and_it_stops_again` flies around each axis, with the Sun behind the sail
  and in front of it.
- `every_triangle_shows_its_front_to_the_outside` looks at the mesh of the Cricket. In its first
  version all normals pointed inward.
- The pressure of light agrees with the measured 1361 W/m² to better than one percent.
- IKAROS felt 1.12 mN, as its orbit showed. A perfect mirror of its size, 14 by 14 meters, would
  feel 1.79 mN near the Earth.

## What it leaves out

- A ship file cannot have parts that hang on other parts, lamps, cabins or panels. Ships with these
  things still need a program.
- The sail is stiff. That of the original bends in the light, in a "poor man's finite element code",
  as a comment there calls it.
- Real mirrors swallow a part of the light, and reflect another part in all directions. Both make
  the push smaller, and turn it a little away from the normal.
- The air that leaves the Cricket is not subtracted from its mass. It is 2.4 kilograms.
- Nobody checks an add-on. A ship file can do no harm, but a crate can do everything that your
  account can do. Read what you compile.

## Summary

- In a wheel, gravity is $w^2 r$, and falling things go to the side.
- Most of a ship is a list, and lists belong in files.
- Refuse what you do not know, and give every complaint a line.
- Let types say what is possible: a `Positive` need not be checked twice.
- A plugin has no interface of its own. It has components, and places in the schedule.
- Light pushes a mirror with $2pA\cos^2\theta$ along its normal. The best tilt is 35.3°.
- A controller that looks too rarely makes things worse. Correct slowly, or look more often.
- A guest in a cage can do no harm, but someone has to build the cage.

## Exercises

1. **Small wheels.** Nobody wants to turn around more than twice in a minute. How large must a wheel
   be so that its rim has the gravity of the Earth, of Mars or of the Moon? By how much is one
   lighter at the head than at the feet, if one is 1.8 meters tall?
   *Hint:* $a = w^2 r$ holds for the head, too.
2. **The best tilt.** Find the tilt with the greatest push to the side, for our sail and for that of
   the original, first with a program and then with a derivative.
   *Hint:* for a function with one hill, compare two places and throw away the third of the interval
   that cannot have the summit.
3. **The hatch on the ground.** On the Earth the Cricket should stay where it is when the hatch
   opens. Write a function for the push if there is a pressure outside.
   *Hint:* as long as the pressure outside is less than 0.528 of that inside, the stream in the hole
   does not notice it. Above that, the pressure in the hole is that outside.
4. **A sail that existed.** IKAROS had a mass of 310 kilograms at its launch. Compare the measured
   push with that on a perfect mirror. How long did it take to gain 400 m/s?
   *Hint:* 196 square meters, and the pressure of `momentum_flux`.
5. **A Cricket for the Moon.** Give the Cricket a hover engine with which it can land on the Moon,
   without touching the program. At which level does it hover with full tanks?
   *Hint:* the gravity there is 1.62 m/s², and engines should not push harder than necessary. Twice
   the weight is a good start.
