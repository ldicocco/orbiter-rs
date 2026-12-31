# Chapter 10 · A Canvas for Instruments

The head-up display shows directions, and it shows them where they are. But a pilot also has
questions that have no direction. How high is the lowest point of my orbit? When will I be there?
How much fuel is left? The answers are numbers and small drawings, and they need a place of their
own.

In a modern cockpit this place is a *multifunction display*, an MFD: a small square screen with
buttons around it. It can be a map now and a fuel gauge a second later. A fighter pilot has two or
three of them. Orbiter took them over, and they became the heart of the program. Nearly everything
that a pilot knows about an orbit is on a black square with green lines.

This chapter builds the square. We need a way to turn lines into pixels, a frame with twelve
buttons, and a rule that says when to draw. The displays of the following chapters will then be
short.

**In this chapter you will learn:**

- how a line becomes a row of pixels, and why the edges are gray
- why the processor draws our displays, and not the graphics card
- how a mode of a display is made, with its buttons, its menu and its settings
- when a display is drawn again, and why not in every frame
- how to add a mode of your own in sixty lines

## From a line to pixels

A line in geometry has no width. A line on a screen is a strip, for example one pixel wide. It goes
across a grid of small squares and covers some of them completely, most of them in part, and nearly
all of them not at all.

![The same line on a grid of 20 by 10 pixels. On the left, one pixel in every column is on. On the right, each pixel is as bright as the part of it that the line covers.](../images/ch10-pixels.svg)

The old way is on the left: in each column take the pixel that is nearest. The result has steps, and
the steps move when the line moves. The better way is on the right. A pixel that is covered to one
third gets one third of the light. From some distance the eye adds up the light of neighbors, and
sees a line that is straight. This is called *anti-aliasing*.

So a program that draws lines has to answer one question again and again: which part of this square
is under this strip? A strip is what lies between two parallel lines, and so we need the area of a
square on one side of a straight line.

Take a square with a side of 1, and a line whose direction has the components $a$ and $b$, both
positive, with $a \ge b$ and $a^2 + b^2 = 1$. Let $d$ be the distance of the line from the center of
the square. If the line goes through the center, it cuts the square into two halves of the same
size. Move it outward, and two things can happen:

- While $d \le (a - b)/2$, it cuts two opposite sides of the square. The part outside is a
  trapezoid, and its area gets smaller in proportion to the distance: $\frac{1}{2} - \frac{d}{a}$.
- After that it only cuts off a corner. This is a triangle, and its area is $\frac{(c - d)^2}{2ab}$
  with $c = (a + b)/2$, the distance of the farthest corner.

At $d = c$ nothing is left. These two lines of mathematics are the whole secret of a good line:

```rust
/// The part of a pixel, a square with a side of 1, that is on the inner side of a straight
/// edge. The center of the pixel is so far inside, and the edge has this direction.
fn inside(distance: f64, edge: DVec2) -> f64 {
    let edge = edge.abs();
    let [long, short] = [edge.max_element(), edge.min_element()];
    // Closer than this to the edge, the edge cuts two opposite sides of the square.
    // From here up to the farthest corner it only cuts off a triangle.
    let sides = (long - short) / 2.0;
    let corner = (long + short) / 2.0;
    let outside = |near: f64| match near {
        near if near <= sides => 0.5 - near / long,
        near if near < corner => (corner - near).powi(2) / (2.0 * long * short),
        _ => 0.0,
    };
    if distance < 0.0 {
        outside(-distance)
    } else {
        1.0 - outside(distance)
    }
}

/// The part of a pixel under a line. The line goes on for half its width at both ends, so
/// that nothing is missing where two lines meet.
fn covered(pixel: DVec2, [from, to]: [DVec2; 2], width: f64) -> f64 {
    let way = (to - from).normalize_or(DVec2::X);
    let place = pixel - (from + to) / 2.0;
    let half_length = (from.distance(to) + width) / 2.0;
    // Between two parallel edges is what neither of them cuts off.
    let between = |place: f64, half: f64, edge: DVec2| {
        inside(half - place, edge) + inside(half + place, edge) - 1.0
    };
    between(place.dot(way.perp()), width / 2.0, way)
        * between(place.dot(way), half_length, way.perp())
}
```

The function `covered` uses them four times: for the two long edges of the strip, and for its two
ends.

A simpler formula is often used: measure how far the pixel is from the line, and make it darker with
the distance. This is quicker, but it is not the area. A line at 45 degrees gets a brightness that a
horizontal line does not have. With the area, a line has the same light in every direction.

## Who draws?

The graphics card can draw lines, and it is fast. For the scene outside of the window we use it. For
the displays we do not, for three reasons.

**The same picture is needed in several places.** Here it is in the corner of the window. In Volume
4 it will also be on an instrument panel, on a screen inside a virtual cockpit, and in a window of
its own. If the picture is an ordinary image, each of them just shows it.

**It is the same on every machine.** A graphics card may round differently from the card of your
friend. The processor gives the same picture everywhere, so a test can look at it.

**It is fast enough.** A complete display on a normal screen takes a millisecond, and on a screen
with twice as many pixels in each direction three. That would be a lot in every one of 60 frames per
second. But we will see that it is only needed about twice per second.

![From the world to the glass and to the screen. A mode returns a drawing, and different painters use it.](../images/ch10-pipeline.svg)

The drawing itself is the `Sketch` of the last chapter: a list of lines, areas and words. For the
glass we gave its lines to the graphics card. Now we write the second painter, which turns the same
list into pixels.

## Twelve buttons

An MFD has six buttons on the left and six on the right. What they do depends on the mode. A label
of up to three letters stands on each of them, and it changes with the mode. Three more buttons are
below and always do the same:

| Button | Key | What it does |
|---|---|---|
| `PWR` | `Esc` | on or off |
| `SEL` | `F1` | shows the list of all modes, to choose one |
| `MNU` | left of the `1` | shows what the twelve buttons do in this mode |

All keys for displays go together with `Shift`. The left `Shift` key is for the left display, and
the right one for the right display. This is simple to remember, and it leaves all keys without
`Shift` for flying.

Each mode has a letter in the list, and each function has a letter in the menu. After a week a pilot
does not look for buttons any more. Left `Shift` and `F1`, then left `Shift` and `O`, and the orbit
is there.

## In Orbiter

`Instrument` in `Mfd.cpp` is the base class of all modes. It owns the picture, the pens in five
colors with a bright and a dim version each, the fonts and the menus. A mode is a derived class. It
says how it draws itself, what is on the buttons, and what a key does. The coordinates are counted
in letters: `cw` and `ch` are the width and the height of one, and an instrument places its lines at
multiples of them. So the same code fills a large and a small display.

`Pane.cpp` owns up to twelve displays, gives them the keys and the mouse clicks, and creates a new
object when the pilot changes the mode. Before the old object goes away, it saves its settings in a
static variable, so that they are still there when the pilot comes back. The settings are also in
the scenario file, in a block for each display:

```text
BEGIN_MFD Left
  TYPE Orbit
  PROJ Ship
  FRAME Equator
  ALT
  REF Earth
  TARGET Mir
END_MFD
```

An add-on can register modes of its own with `oapiRegisterMFDMode`. They appear in the same list and
look like the built-in ones. For many pilots, such modes are a good part of what Orbiter is.

**When to draw.** A display is drawn again after half a second of *simulated* time. The Surface and
the HSI mode, which help to fly near the ground, take a quarter of a second. At a time warp of 100
this would be 200 pictures per second, and nobody can read them. So there is a second limit: not
more than ten per second of real time.

![How often a display is drawn, depending on the time warp. Two pictures per second are enough in normal time, and above ten per second nobody can read the numbers.](../images/ch10-refresh.svg)

A key that changes something draws the display at once. Without this exception the display would
seem slow, because half a second between a key and its answer is long for a hand.

## In Rust

The painter is the type `Canvas` in `orbiter-core`, a picture made of bytes. For a line, it asks for
every pixel near the line how much is covered. Then it adds light:

```rust
/// Where two lines meet, the brighter one counts: so a pixel under the joint of a line does
/// not become brighter than the line.
fn brighten(pixel: &mut [u8; 4], Ink(ink): Ink, part: f64) {
    for (old, new) in pixel.iter_mut().zip(ink) {
        *old = (*old).max((f64::from(new) * part).round() as u8);
    }
}
```

The word `max` is a small decision. Two lines of a letter often meet in one pixel, and each covers a
part of it. If we added both parts, the joint would be brighter than the rest of the letter. With
`max` it is as bright as the brighter one of the two.

A filled area needs another way. A row of pixels is cut into four thin slices, and for each slice we
ask where it crosses the outline:

```rust
/// The parts of a horizontal line that are inside of an area. Each time the line
/// crosses the outline, it changes sides.
fn inside_at(corners: &[DVec2], height: f64) -> Vec<[f64; 2]> {
    let next = corners.iter().cycle().skip(1);
    let edges = corners.iter().zip(next);
    let mut crossings: Vec<_> = edges
        .filter(|(from, to)| (from.y > height) != (to.y > height))
        .map(|(from, to)| {
            from.x + (height - from.y) / (to.y - from.y) * (to.x - from.x)
        })
        .collect();
    crossings.sort_by(f64::total_cmp);
    crossings.as_chunks().0.to_vec()
}
```

A line that comes from outside and crosses an outline is inside. At the next crossing it is outside
again. So the crossings, sorted from left to right, belong together in pairs. `as_chunks` cuts a
list into pieces of a fixed length, here two, and the compiler knows this length.

**A mode is a trait.** It has the same parts as the base class of the original:

```rust
/// What everybody has to know about a mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct About {
    /// The name on the page with all modes.
    pub name: &'static str,
    /// The name in a scenario, after `TYPE`.
    pub kind: &'static str,
    /// The key that chooses it on this page.
    pub key: char,
}

/// A mode of a display. It remembers its own settings. C++: class `Instrument`.
pub trait Instrument: Send + Sync {
    /// Its names and its key.
    fn about(&self) -> About;

    /// Whether this ship has it.
    fn is_for(&self, _cockpit: Cockpit) -> bool {
        true
    }

    /// What the buttons do, twelve at most.
    fn buttons(&self) -> &[Button];

    /// Draws the screen.
    fn draw(&self, cockpit: Cockpit) -> Sketch;

    /// Looks at the world before every picture. A mode that shows how something changes
    /// has to remember what it saw the last time.
    fn observe(&mut self, _cockpit: Cockpit) {}

    /// Does what a button says.
    fn press(&mut self, key: char, world: &mut World, ship: Entity) -> Answer;

    /// The pilot has chosen something from the list that `press` returned for this key.
    fn choose(&mut self, _key: char, _choice: Entity) {}

    /// The pilot has typed an answer to the question that `press` returned for this key.
    /// The result says whether the mode understands it.
    fn enter(&mut self, _key: char, _text: &str) -> bool {
        false
    }

    /// Reads the settings from a scenario. The function finds a body or a ship by its
    /// name.
    fn read(&mut self, _notes: &Notes, _find: &dyn Fn(&str) -> Option<Entity>) {}

    /// Writes them down, so that `read` understands them. The function knows the names.
    /// C++: `Instrument::WriteParams`.
    fn write(&self, _notes: &mut Notes, _name: &dyn Fn(Entity) -> String) {}

    /// Where the pilot wants to fly. If it is a base, the head-up display marks it.
    fn destination(&self) -> Option<Entity> {
        None
    }

    /// How long a picture is good for, in seconds of the simulation. C++: `instrDT`.
    fn interval(&self) -> f64 {
        0.5
    }
}

/// What a mode answers when a button is pressed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// This does nothing now.
    Ignored,
    /// The settings have changed.
    Done,
    /// The pilot has to choose one of these.
    Ask(&'static str, Vec<Entity>),
    /// The pilot has to type something. This is the question.
    Type(&'static str),
}
```

Four functions are enough for a mode. The others have an answer already, and a mode writes them only
if it needs another one. `is_for` is an example: every mode of this volume is for every ship. In
Volume 4 there is one that only a space shuttle has.

Two details of the signatures say who may do what. `draw` gets a `Cockpit`, which is a shared
reference to the world and the number of the ship. It cannot change anything, neither the world nor
the mode. If a picture is drawn twice, nothing happens twice. A mode that has to compare the present
with the last picture does this in `observe`, which is called once before each picture and may
change the mode, but not the world. Chapter 12 needs it. `press` gets the world to change it,
because some buttons do more than change a setting: a radio has to be tuned, for example.

In the original, the labels, the lines of the menu and the keys of a mode are in three functions,
and each has its own table. If somebody adds a button and forgets one of the tables, the menu is
wrong, and no compiler says so. Here a button is one value with all of this in it:

```rust
/// A function of a mode, with everything that has to be known about it. C++: `BtnLabel`,
/// `BtnMenu` and the cases of `KeyBuffered`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Button {
    /// Up to three letters for the button.
    pub label: &'static str,
    /// The key that does the same, together with `Shift`.
    pub key: char,
    /// Up to two lines for the menu.
    pub help: [&'static str; 2],
    /// Whether it goes on while the button is held.
    pub repeats: bool,
    /// Whether it goes on ten times as fast after a second.
    pub speeds_up: bool,
}

impl Button {
    /// A button that acts once.
    pub const fn new(label: &'static str, key: char, help: [&'static str; 2]) -> Self {
        Self {
            label,
            key,
            help,
            repeats: false,
            speeds_up: false,
        }
    }

    /// The same, but it goes on while it is held.
    pub const fn repeating(self) -> Self {
        Self {
            repeats: true,
            ..self
        }
    }

    /// The same, but it goes on while it is held, and soon it goes on faster.
    pub const fn speeding_up(self) -> Self {
        Self {
            repeats: true,
            speeds_up: true,
            ..self
        }
    }
}
```

**The display around the mode** belongs to nobody in particular. It is on or off, and it shows the
mode, the list of modes, the menu, or a list of things to choose. These are the cases of an `enum`,
and pressing a button leads from one to another. The whole behavior fits into one `match`:

```rust
/// Presses a button of the frame. C++: `Pane::MFDConsumeKeyBuffered` and
/// `Instrument::ConsumeButton`.
fn press(&mut self, knob: Knob, world: &mut World, ship: Entity) {
    let page = take(&mut self.page);
    self.question = None;
    let before = (self.mode, discriminant(&page));
    self.page = match (knob, page) {
        (Knob::Power, _) => {
            self.is_on = !self.is_on;
            Page::Mode
        }
        (_, page) if !self.is_on => page,
        (Knob::Select, Page::Mode | Page::Menu) => Page::Modes,
        (Knob::Menu, Page::Mode | Page::Modes) => Page::Menu,
        // The same button leads back.
        (Knob::Select | Knob::Menu, _) => Page::Mode,
        (Knob::Function(number), Page::Mode | Page::Menu) => {
            self.ask(number, world, ship)
        }
        (Knob::Function(number), Page::Modes) => {
            self.mode = self.offer.get(number).copied().unwrap_or(self.mode);
            Page::Mode
        }
        (Knob::Function(number), Page::List(list)) => self.answer(number, list),
    };
    if before != (self.mode, discriminant(&self.page)) {
        self.turned = 0;
    }
    self.picture = None;
}

/// Tells the mode that one of its buttons has been pressed.
fn ask(&mut self, number: usize, world: &mut World, ship: Entity) -> Page {
    let Some(mode) = self.modes.get_mut(self.mode) else {
        return Page::Mode;
    };
    let Some(&Button { key, .. }) = mode.buttons().get(number) else {
        return Page::Mode;
    };
    match mode.press(key, world, ship) {
        Answer::Ask(title, choices) if !choices.is_empty() => Page::List(List {
            key,
            title,
            choices,
            turned: 0,
        }),
        Answer::Type(question) => {
            self.question = Some((key, question));
            Page::Mode
        }
        _ => Page::Mode,
    }
}

/// Tells the mode what the pilot has chosen, or turns to the next page of the list.
fn answer(&mut self, number: usize, list: List) -> Page {
    if let Some(turned) = list.next_page().filter(|_| number + 1 == BUTTONS) {
        return Page::List(List { turned, ..list });
    }
    match (list.page().get(number), self.modes.get_mut(self.mode)) {
        (Some(&choice), Some(mode)) => {
            mode.choose(list.key, choice);
            Page::Mode
        }
        _ => Page::List(list),
    }
}
```

`std::mem::take` deserves a look. We want to look into the old page and write the new one into the
same place. The compiler does not allow to move a value out of a structure and leave a hole behind.
`take` puts the default value there, `Page::Mode`, and gives us the old one.

`offer` holds the numbers of the modes that this ship has. `turned` counts pages, for displays with
fewer than twelve buttons. A glass cockpit has none of them, but a space shuttle does
(Volume 4, Chapter 5).

The answer of a mode can be `Ask`, with a list. When you press `TGT` for a target, the mode does not
draw a menu itself. It only says what can be chosen, and the display does the rest: up to twelve
choices on a page, or eleven and a button for the next page. The keys for them are the digits, `-`
and `=`.

Two modes need a number, which nobody can choose from a list. Their answer is `Type`, with a
question. The display remembers it and waits. Somebody has to ask the pilot and to call this
function:

```rust
/// The question to which somebody has to type an answer.
pub fn question(&self) -> Option<&'static str> {
    self.question.map(|(_, question)| question)
}

/// Gives an answer to it, or none if the pilot does not want to say anything. The
/// result says whether the question is gone. C++: `InputBox::callback`.
pub fn enter(&mut self, text: Option<&str>) -> bool {
    let mode = self.modes.get_mut(self.mode);
    let is_done = match (self.question, text, mode) {
        (Some((key, _)), Some(text), Some(mode)) => mode.enter(key, text),
        _ => true,
    };
    if is_done {
        self.question = None;
        self.picture = None;
    }
    is_done
}
```

Who this is, the display does not know. In the program it is a small window, and in a test it is one
line. The result `false` means that the mode has not understood the answer, and then the question
stays.

> [!NOTE]
> **Different from the original.** There a small window opens over the display, in which you go
> through menus with the arrow keys or type a name. Here the list is on the display itself, with the
> nearest things first, because the station that you want to visit is nearly always among them.
> Another difference is that each display keeps the settings of all its modes. In the original both
> displays share them, and a mode begins on the right with what was set last on the left.

**When to draw** is a rule with two clocks, and it is short:

```rust
/// Draws the screen again if the picture is too old. C++: `Instrument::Update`.
fn refresh(&mut self, side: Side, cockpit: Cockpit, frame: f64) {
    /// Nobody can read more than ten pictures in a second.
    const SHORTEST: f64 = 0.1;
    let time = cockpit.clock().now();
    self.look_around(cockpit);
    let interval = self.mode().map_or(f64::INFINITY, Instrument::interval);
    if let Some(picture) = &mut self.picture {
        picture.age += frame;
        // The time can also have jumped back.
        let is_old = (time - picture.time).abs() >= interval;
        if !is_old || picture.age < SHORTEST {
            return;
        }
    }
    if let Some(mode) = self.modes.get_mut(self.mode) {
        mode.observe(cockpit);
    }
    self.picture = self.draw(side, cockpit).map(|screen| Picture {
        screen,
        time,
        age: 0.0,
    });
}
```

`time` is the time of the simulation, and `age` counts the seconds of the pilot. The simulation does
not know any real clock. It only gets the length of the frame, as everywhere. So a test can let ten
seconds go by in a millisecond. (`look_around` notes which modes this ship has, for the field
`offer`.)

At the end the window gets its image. This is a system in `orbiter-view`:

```rust
/// Turns a drawing into an image, with as many pixels as the window has at this place.
///
/// This takes milliseconds, and all displays change at the same moment. So each frame
/// paints only one of them: the one that was painted before all others.
fn paint(
    displays: Res<Displays>,
    count: Res<FrameCount>,
    mut screens: Query<Monitor>,
    mut images: ResMut<Assets<Image>>,
) {
    // Most frames bring nothing new, and nobody looks at what is hidden.
    let old = screens.iter_mut().filter_map(|monitor| {
        let mfd = displays.at(monitor.screen.0);
        let sketch = frame(mfd.picture().cloned(), mfd.labels());
        let size = monitor.node.size().as_uvec2();
        let is_seen =
            *monitor.visibility != Visibility::Hidden && size.min_element() > 0;
        let is_old = is_seen && !monitor.painted.is_same(&sketch, size);
        is_old.then_some((monitor, sketch, size))
    });
    let oldest = old.min_by_key(|(monitor, ..)| monitor.painted.frame);
    let Some((mut monitor, sketch, size)) = oldest else {
        return;
    };
    let mut canvas = Canvas::new(size.into());
    canvas.draw(&sketch, f64::from(size.y) / FRAME.y);
    let extent = Extent3d {
        width: size.x,
        height: size.y,
        ..default()
    };
    monitor.image.image = images.add(Image::new(
        extent,
        TextureDimension::D2,
        canvas.bytes().to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    ));
    *monitor.painted = Painted {
        drawing: Some((sketch, size)),
        frame: count.0,
    };
}

/// A display in the window and its image.
#[derive(QueryData)]
#[query_data(mutable)]
struct Monitor {
    screen: &'static Screen,
    node: &'static ComputedNode,
    visibility: &'static Visibility,
    image: &'static mut ImageNode,
    painted: &'static mut Painted,
}

/// What is on an image.
#[derive(Component, Default)]
struct Painted {
    drawing: Option<(Sketch, UVec2)>,
    /// The frame in which it was painted.
    frame: u32,
}

impl Painted {
    fn is_same(&self, sketch: &Sketch, size: UVec2) -> bool {
        let is_it = |(old, was): &(Sketch, UVec2)| *was == size && old == sketch;
        self.drawing.as_ref().is_some_and(is_it)
    }
}
```

It compares the drawing with the one of the last image. If both are equal, there is nothing to do.
This is another advantage of a drawing that is a list: comparing two lists is one `==`.

An image takes some milliseconds, and both displays have something new at the same moment. So each
frame paints only one of them, and the other one waits for the next frame. Nobody sees a delay of a
sixtieth of a second, but everybody sees a picture that stops for a moment. Chapter 13 of Volume 4
shows how to find such places.

The number of pixels comes from the window. In the simple cockpit of the original it does so, too.
In its virtual cockpits it is a setting: 256, 512 or 1,024. We always draw with as many pixels as
there are, and only the units stay the same: a display is 256 units wide, whatever that means in
pixels.

## A mode of your own

Is the interface good? The best way to find out is to use it like somebody from outside. The program
`ch10_canvas` contains a mode that the simulator does not have, a fuel gauge:

```rust
/// A mode of our own: what is in the tanks.
#[derive(Default)]
struct Fuel {
    in_percent: bool,
}

impl Instrument for Fuel {
    fn about(&self) -> About {
        About {
            name: "Fuel",
            kind: "Fuel",
            key: 'F',
        }
    }

    fn buttons(&self) -> &[Button] {
        const BUTTONS: [Button; 1] =
            [Button::new("UNT", 'U', ["Unit", "kg / percent"])];
        &BUTTONS
    }

    fn draw(&self, cockpit: Cockpit) -> Sketch {
        let mut sketch = mfd::page("Fuel");
        let parts = cockpit.world.get::<Parts>(cockpit.ship);
        let parts = parts.into_iter().flat_map(|parts| parts.iter());
        let tanks = parts.filter_map(|part| cockpit.world.get::<Tank>(part));
        for (tank, row) in tanks.zip((1..).map(|row| 3.0 * f64::from(row))) {
            let level = tank.contents / tank.capacity;
            let text = if self.in_percent {
                format!("{:.0} %", 100.0 * level)
            } else {
                format!("{:.1} kg", tank.contents)
            };
            sketch.ink = if level < 0.1 { RED[0] } else { GREEN[0] };
            mfd::write(&mut sketch, [35.0, row], Align::End, &text);
            // A bar with a frame around it.
            let bar = |width: f64| {
                [[0.0, 0.0], [width, 0.0], [width, 1.0], [0.0, 1.0]].map(|corner| {
                    (DVec2::from(corner) + DVec2::new(2.0, row)) * mfd::CELL
                })
            };
            sketch.area(bar(20.0 * level));
            sketch.ink = WHITE[1];
            sketch.outline(bar(20.0));
        }
        sketch
    }

    fn press(&mut self, key: char, _world: &mut World, _ship: Entity) -> Answer {
        match key {
            'U' => {
                self.in_percent = !self.in_percent;
                Answer::Done
            }
            _ => Answer::Ignored,
        }
    }
}
```

That is everything. It gets into the list of modes with one line, and a display can show it, here
with the same words that would be in a scenario:

```rust
// The list of modes gets one more, and the left display shows it.
let mut displays = world.resource_mut::<Displays>();
displays.offer::<Fuel>();
let mut notes = Notes::default();
notes.set("TYPE", "Fuel");
displays.at_mut(Side::Left).open(&notes, &|_| None);
```

If you start the program with the name of a file, it saves the display as a picture:

```sh
cargo run -p volume-2 --example ch10_canvas -- fuel.png
```

![The picture that the program saves: the display with its frame, the button UNT of our own mode, and a tank that is nearly empty.](../images/screens/ch10-fuel.png)

## At work

The program begins with one line on a canvas of 14 by 7 pixels, and prints the light of each pixel
in percent:

```text
 4   0   0   0   0   0   0   0   0   0   0   0   0   0
45  87  58  29   4   0   0   0   0   0   0   0   0   0
 0  16  46  75  95  71  42  13   0   0   0   0   0   0
 0   0   0   0   6  33  62  91  83  54  25   2   0   0
 0   0   0   0   0   0   0   1  21  50  79  93  67  25
 0   0   0   0   0   0   0   0   0   0   0   9  38  25
 0   0   0   0   0   0   0   0   0   0   0   0   0   0
```

Add up a column in the middle, and you always get about the same number, a little more than 100. The
line is one pixel wide, but it goes down at an angle, and so it covers a bit more than one pixel of
each column.

Then the ShuttlePB burns its fuel, for ten seconds of real time at each of four time warps. The
program counts the pictures and prints what is on the last one:

```text
main engine on
  warp  pictures    in 10 s, the last:
   0.1         2      Fuel | 749.7 kg
     1        20      Fuel | 743.6 kg
    10        87      Fuel | 683.7 kg
   100        87      Fuel | 84.4 kg
```

In normal time there are two pictures per second, as we wanted. At a tenth of the speed there are
only two altogether. In fast time there should be ten per second, and there are 87 in ten seconds.
The reason is the length of a frame, a sixtieth of a second. After six frames the sum is a tiny bit
less than a tenth of a second, because 1/60 has no exact form in binary numbers. So the display
waits for the seventh frame. No pilot will miss the other thirteen.

At last the program presses some buttons:

```text
buttons
Function(0)  Fuel | 11 %
Menu         Fuel | Unit | kg / percent | [LShift-U]
Select       MODES | Orbit | Surface | Map | HSI | VOR/VTOL | Docking | Align Planes | Sync Orbit | Transfer | COM/NAV | Fuel
Power        
```

The button `UNT` changes the unit. `MNU` shows the two lines of help for it, with the key in
brackets, and `SEL` lists all modes: ours, the six that you will know at the end of this volume, and
four for flights near the ground, from Volume 3. Nobody wrote these pages. They come from the tables
of the modes. After `PWR` the screen is dark.

## How we know

**The light.** A line of 80 pixels must have the light of 81 pixels, because half a pixel comes at
each end. The test asks for this in 19 directions from 0 to 90 degrees:

```rust
#[test]
fn a_line_is_as_bright_in_every_direction() {
    for degrees in (0..=90).step_by(5) {
        let way = DVec2::from_angle(f64::from(degrees).to_radians()) * 80.0;
        let mut sketch = Sketch::new(WHITE);
        sketch.line([DVec2::splat(10.3), DVec2::splat(10.3) + way]);
        let mut canvas = Canvas::new([100, 100]);
        canvas.draw(&sketch, 1.0);
        // Its length is 80 and half a pixel at each end, and its width is 1.
        let light = light(&canvas);
        assert!((light - 81.0).abs() < 0.2, "{degrees}: {light}");
    }
}
```

The first version of the canvas used an easier formula, and this test found lines that were 12
percent too bright at 45 degrees. The formulas for the trapezoid and the triangle came after it.

**The buttons.** A test asks for every button whether the place where it is drawn is also the place
where a click finds it. The drawing and the mouse use the same function for the middle of a button,
so they cannot disagree, but a button could be under another one.

**The two clocks.** A small mode in the tests writes the time on its screen, and the test counts how
often the text changes, at different time warps. The long lists are tested with 24 ships: eleven and
the word "more", eleven again, and two on the last page.

None of these tests opens a window or compares two images. They look into the lists. This makes them
fast, and when one of them fails, its message is a sentence and not a picture with a small
difference somewhere.

## What it leaves out

- The colors are fixed. The original reads them from a file.
- A mode has at most twelve functions. The original can turn the page of the buttons.
- There are two displays, in the corners of the window. Larger ones, more of them, and those on
  panels come in Volume 4.
- Modules of the original draw their modes with an interface called `Sketchpad`, which knows fonts
  and pictures. Our list has three kinds of marks. So far nothing was missing.

## Summary

- A pixel is as bright as the part of it that a line covers. The area on one side of a straight line
  needs two cases: a trapezoid and a triangle.
- The processor draws the displays. So the same picture can be used in several places, it is the
  same everywhere, and it takes about a millisecond.
- A mode is a trait, and four functions are enough for one. `draw` can only look at the world,
  `press` may change it.
- Label, key and help of a button are one value, and the menu is made from it.
- A display is drawn again after half a second of simulated time, at most ten times per real second,
  and at once after a key.
- Test the list, not the picture.

## Exercises

1. A horizontal line is one pixel wide. How bright are the pixels if its middle is at a height of
   3.0, 3.5 and 3.25? Which of the three looks best? *Hint:* row 3 of the picture goes from 3.0 to
   4.0.
2. At a time warp of 100, how much simulated time goes by between two pictures, and how much fuel
   burns in it? Is the number on the display still useful? *Hint:* the ShuttlePB burns 0.6 kilograms
   per second.
3. A red line crosses a green one. Which color has the pixel in the middle, and why? What would
   happen if the new line just replaced the old color? *Hint:* look at `brighten`.
4. A list has $n$ choices. How many pages does it need? *Hint:* only the last page uses all twelve
   buttons for choices.
5. Write a function for the fuel gauge that says how long the fuel will last if the engines go on as
   they do now. *Hint:* `Engine::flow` gives the kilograms per second for a level, and `Throttle`
   has the level.
