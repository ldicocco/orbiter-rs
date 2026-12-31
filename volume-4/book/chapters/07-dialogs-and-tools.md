# Chapter 7 · Dialogs and Tools

A pilot has instruments. The person who *runs* the simulation needs other tools: a map, a clock that
can jump, a list of ships, a page with everything that is known about a planet, and an editor that
puts a ship wherever you want. They are not part of the simulated world, and they must not disturb
it.

The original has a dozen such windows, a menu that opens them, and a scenario editor that is a
program of its own. In this chapter we build all of them. Most of the work is not in the windows. It
is in two questions that sound simple. Who is allowed to change the world, and when? And where is a
ship after you have moved the clock forward by five hours?

**In this chapter you will learn:**

- how to build windows that can look at everything and change nothing
- how one list of wishes serves keys, buttons, windows and tests
- what it means to change the date while ships are flying, and how good the answer is
- how to edit an orbit in numbers that exist for every orbit
- how a map stays under the mouse, and how a name finds a free place

![The menu at the upper edge, and two of the windows that it opens.](../images/screens/ch07-windows.png)

## Everything is a wish

A window wants to change the speed of the time. So does a key, and so does a button in the scene. If
each of them sets the number itself, a rule such as "not while the time stands still" has to be
written three times, and it is forgotten once.

Volume 1, Chapter 23, solved this for a few buttons. A button carries a *wish*, and one function
fulfills it. The windows of this chapter ask for much more, so the enum gets one more variant,
`Work`, and behind it is a second enum with everything that a window can ask for:

```rust
/// Something that a window asks for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Work {
    /// Shows the menu, or hides it.
    Menu,
    /// Opens a window, or closes it.
    Open(Tool),
    /// Lets the time go so many times faster. C++: `Orbiter::SetWarpFactor`.
    Speed(f64),
    /// Goes to a date in terrestrial time. C++: `PlanetarySystem::Timejump`.
    Jump(f64, Moves),
    /// Sits down in another ship.
    Board(Entity),
    /// Follows the target of the camera in another way.
    Follow(TrackMode, Option<Entity>),
    /// Puts the camera on the ground of a body.
    Stand(Entity, GroundObserver),
    /// Whether a camera on the ground looks wherever somebody turns it, and no longer at
    /// its target.
    LetGo(bool),
    /// Changes the field of view.
    Widen(Aperture),
    /// Remembers the view.
    KeepView,
    /// Comes back to a view.
    Recall(usize),
    /// Forgets a view.
    ForgetView(usize),
    /// Changes a ship.
    Edit(Entity, Edit),
    /// Makes a ship with this name and of this class.
    Create(String, String),
    /// Takes a ship out of the world.
    Remove(Entity),
    /// Uses these settings from now on.
    Use(Box<Settings>),
    /// Saves the flight under this name.
    SaveAs(String),
    /// Begins to record, or ends the recording or the film.
    /// C++: `Orbiter::ToggleRecorder`.
    Record,
    /// The name for the next recording.
    NameFilm(String),
    /// Changes what a film does besides moving ships.
    SaveCues(Vec<(f64, Event)>),
    /// Takes one picture, or begins with many.
    Picture(Wanted),
    /// Ends them.
    NoPictures,
}
```

![Whoever wants something says it in the same language, and one function answers.](../images/ch07-messages.svg)

Read the list once more, and you know what this chapter is about. That is the first advantage of
such an enum: it is a table of contents. The second one is that nothing else can happen. There is no
window that does something secretly.

The function that answers is short, because the real work is in other modules, most of them in
`orbiter-sim`:

```rust
/// Does what a window asks for. If something is in the way, the pilot reads why.
pub(crate) fn carry_out(world: &mut World, work: Work) {
    match work {
        Work::Menu => world.resource_mut::<Desk>().toggle_menu(),
        Work::Open(tool) => world.resource_mut::<Desk>().toggle(tool),
        // C++: `Orbiter::SetWarpFactor`, which obeys only the film as well.
        Work::Speed(_) if decides_warp(world) => {}
        Work::Speed(warp) => world.resource_mut::<Clock>().set_warp(warp, 0.0),
        Work::Jump(date, moves) => jump(world, date, moves),
        Work::Board(ship) => board(world, ship),
        Work::Follow(mode, other) => tie_to(world, mode, other),
        Work::Stand(body, ground) => {
            let mut observer = world.resource_mut::<Observer>();
            observer.stand_up();
            observer.tie = Tie::Ground(body, ground);
        }
        Work::LetGo(is_free) => let_go(world, is_free),
        Work::Widen(aperture) => world.resource_mut::<Observer>().aperture = aperture,
        Work::KeepView => keep_view(world),
        Work::Recall(number) => recall(world, number),
        Work::ForgetView(number) => {
            let Presets(all) = &mut *world.resource_mut::<Presets>();
            if number < all.len() {
                all.remove(number);
            }
        }
        Work::Edit(ship, edit) => {
            let result = editing::edit(world, ship, edit);
            report(world, result);
        }
        Work::Create(name, class) => {
            let result = editing::create(world, &name, &class);
            report(world, result);
        }
        Work::Remove(ship) => {
            let result = editing::remove(world, ship);
            report(world, result);
        }
        Work::Use(settings) => make_use_of(world, *settings),
        Work::SaveAs(name) => save_as(world, &name),
        Work::Record => films::toggle(world),
        Work::NameFilm(name) => world.insert_resource(FilmName(Some(name))),
        Work::SaveCues(events) => films::save_cues(world, events),
        Work::Picture(wanted) => pictures::begin(world, wanted),
        Work::NoPictures => pictures::stop(world),
    }
}

/// Says what was in the way, if there was something.
fn report<T>(world: &mut World, result: Result<T, Obstacle>) {
    if let Err(obstacle) = result {
        tell(world, format!("Not possible: {obstacle}"));
    }
}
```

Some wishes cannot be fulfilled. A ship cannot dock at a port that is taken. Then nothing happens,
and the pilot reads the reason for a few seconds at the upper edge of the screen.

## Windows that change nothing

Chapter 6 introduced egui. Its functions draw a button and say in the same moment whether it was
clicked. The danger is that such a function can do anything at all in between. For the pages of the
Launchpad we prevented this by giving them only what they show. The windows of a flight need more.
The list of the ships needs distances, the map needs coasts, and the information window needs almost
everything. So they get the whole world, but only to look at it:

```rust
/// What is in a window. It can look at everything in the world, and change nothing. What
/// somebody asks for with its buttons is a wish.
trait Window: Send + Sync {
    /// Shows the window as it is now. The widgets change only what the window itself
    /// remembers, such as a name that somebody is typing.
    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish>;

    /// The width and the height that it has at first.
    fn size(&self) -> [f32; 2] {
        [320.0, 380.0]
    }
}
```

`&World` in the place of `&mut World` is all it takes. A window that tried to move a ship would not
compile. What it may change is itself (`&mut self`): the half of a name that somebody has typed, or
the page that is open.

The *desk* holds all windows, shows those that are open, and collects their wishes:

```rust
/// Shows everything that is open. The answer is what somebody has asked for in this
/// frame.
fn show(&mut self, ctx: &Context, world: &World) -> Vec<Wish> {
    let mut wishes = Vec::new();
    if self.menu.is_visible() {
        wishes.extend(self.menu.show(ctx, world, &self.open));
    }
    let Self { windows, open, .. } = self;
    for ((tool, content), place) in windows.iter_mut().zip(0_u8..) {
        if !open.contains(tool) {
            continue;
        }
        let mut stays = true;
        let window = egui::Window::new(tool.to_string())
            .default_pos(first_place(place, content.size(), ctx))
            .default_size(content.size())
            .open(&mut stays);
        let answer = window.show(ctx, |ui| content.show(ui, world));
        wishes.extend(answer.and_then(|answer| answer.inner).flatten());
        if !stays {
            open.retain(|other| other != tool);
        }
    }
    if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        open.pop();
    }
    wishes
}
```

Only when the last window has finished, the wishes are fulfilled, one after the other:

```rust
/// Shows the desk, and then does what somebody has asked for.
fn run(ctx: &Context, world: &mut World) {
    if world
        .get_resource::<Curtain>()
        .is_some_and(|curtain| curtain.0)
    {
        return;
    }
    let wishes =
        world.resource_scope(|world, mut desk: Mut<Desk>| desk.show(ctx, world));
    for wish in wishes {
        grant(world, wish);
    }
    show_own(ctx, world);
    questions::ask(ctx, world);
}

/// Shows the open windows of plugins. They can change the world while they are shown, so it
/// must not be in use.
fn show_own(ctx: &Context, world: &mut World) {
    world.try_resource_scope(|world, mut windows: Mut<OwnWindows>| {
        for window in &mut windows.0 {
            let tool = Tool::Own(window.title);
            let is_open = world.resource::<Desk>().open.contains(&tool);
            if is_open && !window.show(ctx, world) {
                world.resource_mut::<Desk>().toggle(tool);
            }
        }
    });
}

/// The same with the paper on which the program draws.
fn draw(world: &mut World) -> Result {
    let mut contexts =
        world.query_filtered::<&mut EguiContext, With<PrimaryEguiContext>>();
    let ctx = contexts.single_mut(world)?.get_mut().clone();
    run(&ctx, world);
    Ok(())
}
```

So all windows of a frame show the same moment. The world changes between two frames and never in
the middle of one, and no window has to be careful.

The menu is a row of words. It appears when the mouse is at the upper edge, or stays if you press
`F4`. If a word has a key, the key appears beside the mouse. It comes from the same table that the
keyboard uses, so it cannot be wrong, even if you change the keys.

There is one more thing to take care of. While you type a name into a window, the letters must not
fly the ship. `G` would lower the landing gear, and `K` would open the nose cone. egui knows whether
a text field has the focus. If it has, a switch turns off all keys of the program at one place:

```rust
#[test]
fn who_types_does_not_fly() {
    use KeyCode::{ControlLeft, KeyK, Space};
    let mut app = keyboard();
    frame(&mut app, |keys| keys.press(KeyK));
    assert!(holds(&app, KeyK));
    app.insert_resource(KeysAreTaken(true));
    // A key that was held before is let go.
    frame(&mut app, |keys| keys.press(Space));
    assert!(!holds(&app, KeyK) && !holds(&app, Space));
    frame(&mut app, |keys| keys.release(Space));
    assert!(!app.world().resource::<Pad>().locked);
    app.insert_resource(KeysAreTaken(false));
    frame(&mut app, |keys| keys.press(ControlLeft));
    frame(&mut app, |keys| keys.press(Space));
    frame(&mut app, |keys| keys.release(Space));
    assert!(!app.world().resource::<Pad>().locked, "this opens a window");
}
```

Because a window is only a function that shows a world, a test needs no screen. It builds a small
world with a star, a planet, a moon and two gliders, opens a window, and clicks:

```rust
#[test]
fn a_typed_date_moves_the_world() {
    let (mut screen, [ship, _]) = screen(Some(Tool::Time));
    let clock = |screen: &Harness<App>| {
        let clock = screen.state().world().resource::<Clock>();
        (clock.date(), clock.warp())
    };
    click(&mut screen, "10x");
    assert_eq!(clock(&screen).1, 10.0);
    // A date that is none changes nothing.
    let field = |screen: &mut Harness<App>, text: &str| {
        let field = screen.get_by_role(egui::accesskit::Role::TextInput);
        field.focus();
        field.type_text(text);
        screen.run();
    };
    field(&mut screen, "2030-01-");
    click(&mut screen, "Go there");
    assert_eq!(clock(&screen).0, MJD_J2000);
    let before = screen.state().world().get::<State>(ship).copied();
    field(&mut screen, "01 12:00");
    click(&mut screen, "Go there");
    let expected = utc_to_tt(Date::new(2030, 1, 1).at(12, 0, 0).mjd());
    assert!((clock(&screen).0 - expected).abs() < 1e-9);
    assert_ne!(screen.state().world().get::<State>(ship).copied(), before);
}
```

## What there is to know

The information window knows about 30 facts about a ship. None of them is computed in the window. A
function in `orbiter-sim` makes a list of names and values, and the window draws it. An example, a
test or a script can print the same list:

```rust
for wanted in ["GL-02", "Mars", "Habana"] {
    let thing = names.iter(world).find(|(_, name)| name.as_str() == wanted);
    let Some((thing, _)) = thing else { continue };
    println!("{wanted}");
    for section in about(world, thing) {
        println!("  {}", section.title);
        for (name, value) in section.rows {
            println!("    {name:32} {value}");
        }
    }
}
```

```text
Mars
  Designation
    Name                             Mars
    Moves around                     Sun
  Body
    Mass                             6.4185e23 kg
    Mean radius                      3.390 Mm
    Gravity on the ground            3.727 m/s²
    Escape velocity                  5.027 km/s
    Sidereal day                     24.62 h
    Tilt of the axis to the ecliptic 26.72°
  Air
    Pressure at mean radius          610.0 Pa
    Density there                    0.0200 kg/m³
    Temperature there                195.0 K
    Reaches up to                    280.0 km
  Orbit
    Around                           Sun
    Lowest altitude                  206.0 Gm
    Highest altitude                 248.5 Gm
    Period                           687.00 d
    Eccentricity                     0.09340
    Inclination to the equator       1.85°
  Seen from the Earth
    Distance                         160.5 Gm
    Right ascension                  16 h 48.0 min
    Declination                      -21.73°
```

Most of it stands in the files of the original. The rest follows from it. The escape velocity is
$\sqrt{2 g r}$, and the place in the sky comes from the positions of two planets.

## A new date

Now to the clock. You type another date, five hours later, and press "Go there". Where are the
ships? The planets are easy. Their theories give a position for any date (Volume 1, Chapter 11). For
a ship there is no single answer:

![Three ways to treat a ship when the date moves on by five hours. The planet turns by 75 degrees. A ship in orbit flies on along its ellipse, or waits among the stars, or turns with the planet.](../images/ch07-date.svg)

```rust
/// How a flying ship comes to another date.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Way {
    /// Along its orbit. C++: `PROP_ORBITAL_ELEMENTS`.
    #[default]
    Orbit,
    /// Not at all: from its body and the stars it looks as before.
    /// C++: `PROP_ORBITAL_FIXEDSTATE`.
    Space,
    /// With the ground, so that it stays above the same place.
    /// C++: `PROP_ORBITAL_FIXEDSURF`.
    Ground,
    /// It disappears. C++: `PROP_SORBITAL_DESTROY`.
    Vanish,
}

/// The ways of all flying ships. Those on the ground always stay where they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moves {
    /// For ships in orbit.
    pub orbiting: Way,
    /// For ships whose orbit leads through the ground.
    pub falling: Way,
}

/// What the original's scenario editor suggests. C++: `EditorTab_Date::Apply`.
impl Default for Moves {
    fn default() -> Self {
        Self {
            orbiting: Way::Orbit,
            falling: Way::Ground,
        }
    }
}
```

A ship in orbit flies on. The elements of its orbit stay, and only the mean anomaly grows, by the
mean motion times the time. This is one formula, however long the time is (Volume 1, Chapter 18). A
ship on a runway turns with its planet. And a ship that has just taken off, or is about to land? Its
ellipse leads through the ground. If it followed this ellipse for five hours, it would go through
the Earth several times, and come out somewhere. So it stays above the place where it is. The second
way is there for people who want the same picture on another day, and the fourth for those who want
an empty sky.

The original asks for both cases separately, and so do we. For each of them there is a sensible
default, and the window lets you choose:

![The window for the time: how fast it goes, which date it is, and where to go.](../images/screens/ch07-time.png)

`ch07_new_date` puts the three ways side by side, for the Space Station, for a ship on a path
through the ground, and for a glider on its runway in Habana:

```text
Five hours later:
               seen from       moved over the ground
ship   way     the stars        east    north    altitude
ISS    Orbit     98.21°        -1.01°  -71.20°       360.1 km
ISS    Space      0.00°       -75.21°   +0.00°       359.8 km
ISS    Ground    51.95°        +0.00°   +0.00°       359.8 km
Arrow  Orbit     26.42°       -98.76°  +12.32°       360.3 km
Arrow  Space      0.00°       -75.21°   +0.00°       800.0 km
Arrow  Ground    75.21°        +0.00°   +0.00°       800.0 km
GL-01  Orbit     68.34°        +0.00°   +0.00°         0.0 km
```

The Earth turns by 75.21° in five hours. A ship that waits among the stars sees the ground go by
exactly so far to the west. The arrow that followed its ellipse is 26° away, after it has been five
times through the Earth. The program does it if you insist.

Look at the last line and at the third. The station and the glider turn with the ground, and yet
their direction changes only by 52° and 68°, not by 75°. Exercise 1 asks why.

### How good is the answer?

A jump is not a flight. It remembers the ellipse and forgets everything else: the Moon, the Sun, the
last traces of air, the bulge of the Earth. How much is that? The example flies the station for a
day in steps of ten seconds, and compares it with a jump to the same moment:

```rust
for _ in 0..(until - hours) * 360 {
    advance(flown.world_mut(), 10.0);
}
hours = until;
let mut jumped = begin(&orbiter, &file, &physics)?;
let date = flown.world().resource::<Clock>().date();
jump(jumped.world_mut(), date, Moves::default());
```

```text
The Space Station after a flight, compared with a jump:
the Earth pulls  hours  along the orbit    to the side       up
as a ball            1           0.0 km         0.0 km   0.0 km
as a ball            5           0.0 km         0.0 km   0.0 km
as a ball           24           0.1 km         0.0 km   0.0 km
as it is             1         -13.1 km        17.7 km   6.3 km
as it is             5         -68.1 km       -77.9 km   1.6 km
as it is            24        -369.1 km       461.0 km   5.8 km
```

As long as the Earth pulls like a perfect ball, the jump is excellent. After a day it is wrong by a
hundred meters. But if you switch on the gravity of the real Earth, the station is more than 500
kilometers away from where the jump has put it.

This is no error in the program. It is the bulge at the equator, which turns the plane of the orbit
(Volume 1, Chapter 15). The turn is

$$
\dot\Omega = -\frac{3}{2}\thinspace J_2\left(\frac{R}{p}\right)^{\negthinspace 2} n\cos i ,
$$

and with $p = 6735$ km, $i = 51.6°$ and $n = 5655°$ per day it is about 5.1° per day to the west.
Where the orbit crosses the equator, this moves the ship to the side by $p \sin i$ times this angle,
which is 470 kilometers. After a day the station is close to such a point, and the 461 kilometers in
the table fit well.

One could put this turn into the jump. The original does not, and we do not either. Whoever jumps by
a month gets an orbit of the right shape, at the right height and with the right inclination. If you
have to meet the station on a certain day, jump first and plan afterward.

## Numbers that always exist

The scenario editor shows how a ship moves in three languages. One page has the elements of its
orbit. The next has position and velocity along three axes. The third has longitude, latitude and
altitude. All of them describe the same six numbers. If you change one page, the others change with
it.

![The scenario editor with the orbit of a glider, and the information window beside it.](../images/screens/ch07-editor.png)

Volume 1, Chapter 7, has the formulas for the elements, and with them comes a problem. It starts
with the semi-major axis $a$. Imagine that you raise the eccentricity of an orbit slowly to 1. The
lowest point stays where it is, and the highest point moves away. The ellipse becomes longer and
longer, and at $e = 1$ it is a parabola, which does not close at all. Its $a$ is infinite. The
original avoids this number: if somebody types 1, it takes 1.0000001.

But something stays finite all the time, namely the distance of the lowest point:

$$
r_p = a\thinspace (1-e) .
$$

It exists for circles, ellipses, parabolas and hyperbolas. (The picture is in Volume 1, Chapter 7.)
So our page begins with it:

```rust
/// An orbit in six numbers that all exist for every orbit: ellipses, hyperbolas, and the
/// parabola between them. Angles are in radians.
// DIVERGES: the original's page has the semi-major axis and the mean longitude. On a
// parabola the first is infinite and the second has no meaning, so the original changes an
// eccentricity of 1 to 1.0000001.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conic {
    /// The distance of the lowest point from the center of the body, in meters.
    pub lowest: f64,
    /// The eccentricity.
    pub eccentricity: f64,
    /// The angle between the orbit and the plane of reference.
    pub inclination: f64,
    /// The longitude of the ascending node.
    pub node: f64,
    /// The angle from there to the lowest point.
    pub argument: f64,
    /// The angle from the lowest point to the ship: the true anomaly.
    pub anomaly: f64,
}
```

The conversion needs $a$ nowhere. The *semi-latus rectum* $p$, half the width of the orbit at its
focus, follows from the angular momentum $h$ alone, and from it follows the lowest point:

$$
p = \frac{h^2}{\mu}, \qquad r_p = \frac{p}{1+e} .
$$

```rust
impl Conic {
    /// The orbit of a ship around a body with the gravitational parameter `mu`.
    pub fn from_state(state: StateVector, mu: f64) -> Self {
        let orbit = Orbit::from_state(state, mu);
        let Elements {
            eccentricity,
            inclination,
            node,
            periapsis,
            ..
        } = orbit.elements;
        let latus_rectum = state.angular_momentum().length_squared() / mu;
        Self {
            lowest: latus_rectum / (1.0 + eccentricity),
            eccentricity,
            inclination,
            node,
            argument: periapsis - node,
            anomaly: orbit.anomaly_toward(state.position),
        }
    }

    /// The state of the ship. Returns `None` if there is no such orbit, or no such place on
    /// it.
    pub fn state(&self, mu: f64) -> Option<StateVector> {
        let Self {
            lowest,
            eccentricity,
            inclination,
            node,
            argument,
            anomaly,
        } = *self;
        let is_there = 1.0 + eccentricity * anomaly.cos() > 1e-9;
        if !(lowest > 0.0 && eccentricity >= 0.0 && is_there) {
            return None;
        }
        // Only the shape counts here, and not how long a revolution takes. So the
        // semi-major axis can be any number.
        let elements = Elements {
            semi_major_axis: lowest,
            eccentricity,
            inclination,
            node,
            periapsis: node + argument,
            mean_longitude: 0.0,
        };
        let mut orbit = Orbit::new(elements, mu);
        orbit.semi_latus_rectum = lowest * (1.0 + eccentricity);
        Some(orbit.state_at_true_anomaly(anomaly))
    }
}
```

Is this more than a question of taste? `ch07_conics` takes orbits with the same lowest point, turns
each into a state and back, and computes $r_p$ in both ways:

```text
           e  semi-major axis        error of a(1-e)     of the distance
           0       6.771000e6 m           1.9e-9 m            0.0e0 m
         0.7       2.257000e7 m           3.7e-9 m           1.9e-9 m
       0.999       6.771000e9 m          -8.8e-7 m           1.9e-9 m
    0.999999      6.771000e12 m           1.2e-3 m          9.3e-10 m
0.9999999999      6.771029e16 m          -5.4e-1 m           2.8e-9 m
           1      2.674959e22 m           -8.3e5 m           1.9e-9 m
    1.000001     -6.771000e12 m          -1.1e-3 m          9.3e-10 m
           2      -6.771000e6 m            0.0e0 m           2.8e-9 m
```

With $a$, the error grows as the orbit approaches the parabola. For the orbit with
$e = 0.9999999999$ it is half a meter, and for the parabola 830 kilometers. The reason is the
difference $1-e$, in which almost all digits cancel (Volume 1, Chapter 4). Without it, the error
stays at a few billionths of a meter in every row.

People usually do not think in eccentricities. They want an orbit "from 250 to 35,786 kilometers".
So the page has a field for the highest point, too, and if somebody types the two in the wrong
order, the lower one is still the lowest:

```rust
impl Conic {
    /// The distance of the highest point from the center, if there is one.
    pub fn highest(&self) -> Option<f64> {
        let e = self.eccentricity;
        (e < 1.0).then_some(self.lowest * (1.0 + e) / (1.0 - e))
    }

    /// The same plane with another lowest and highest point. If somebody types them the
    /// wrong way round, the lowest one is still the lowest.
    pub fn between(self, one: f64, other: f64) -> Self {
        let (lowest, highest) = (one.min(other), one.max(other));
        Self {
            lowest,
            eccentricity: (highest - lowest) / (highest + lowest),
            ..self
        }
    }
}
```

## The axes under it

An inclination of 74.5° or 51.6°? For the Space Station both are right. The first is what the
scenario has, measured from the ecliptic. The second is measured from the equator, and it is the one
that you read in the newspaper. And if you type a position over the ground, the axes turn with the
planet. So every page needs to know its axes:

```rust
/// The axes in which somebody looks at a ship near a body. C++: the list `IDC_FRM`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Axes {
    /// Those of the ecliptic, as in a scenario.
    Ecliptic,
    /// Those of the equator. They do not turn with the body. The inclination of a ship near
    /// a planet is usually given in them.
    #[default]
    Equator,
    /// Those of the ground, which turn with the body.
    Ground,
}

impl Axes {
    /// All of them.
    pub const ALL: [Self; 3] = [Self::Ecliptic, Self::Equator, Self::Ground];

    /// The turn that takes these axes to those of the ecliptic.
    fn rotation(self, spin: &Spin, date: f64) -> DQuat {
        match self {
            Self::Ecliptic => DQuat::IDENTITY,
            Self::Equator => spin.equator_at(date).rotation(),
            Self::Ground => spin.attitude_at(date),
        }
    }

    /// A state in these axes, from one in those of the ecliptic.
    pub fn view(self, state: StateVector, spin: &Spin, date: f64) -> StateVector {
        let back = self.rotation(spin, date).inverse();
        let position = back * state.position;
        let velocity = back * state.velocity;
        StateVector {
            position,
            velocity: velocity - self.drift(spin, position),
        }
    }

    /// The way back.
    pub fn state(self, seen: StateVector, spin: &Spin, date: f64) -> StateVector {
        let there = self.rotation(spin, date);
        let StateVector { position, velocity } = seen;
        StateVector {
            position: there * position,
            velocity: there * (velocity + self.drift(spin, position)),
        }
    }

    /// How fast the axes themselves move at a place.
    fn drift(self, spin: &Spin, place: DVec3) -> DVec3 {
        match self {
            Self::Ground => spin.velocity_of_ground(place),
            Self::Ecliptic | Self::Equator => DVec3::ZERO,
        }
    }
}
```

`view` and `state` are opposites, and a test goes there and back for all three. The interesting part
is `drift`. In the axes of the ground, a ship that stands on its runway has the velocity zero. Seen
from the stars it moves at up to 465 meters per second. A conversion that turned only the directions
and forgot this would throw every ship to the east or to the west.

## An editor without a window

What does the editor change? Seven things:

```rust
/// A change to a ship. Those who are docked to it move with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edit {
    /// It flies near this body, with this state in the axes of the ecliptic.
    /// C++: `EditorTab_Elements::Apply`, `EditorTab_Statevec::Apply`.
    Fly(Entity, StateVector),
    /// It stands on this body, at a longitude and a latitude, and its nose has this
    /// heading, all in degrees. C++: `EditorTab_Landed::Apply`.
    Stand(Entity, [f64; 2], f64),
    /// It has this attitude in the axes of the ecliptic.
    /// C++: `EditorTab_Orientation::Apply`.
    Turn(DQuat),
    /// It turns so fast about its own axes, in radians per second.
    /// C++: `EditorTab_AngularVel::Apply`.
    Spin(DVec3),
    /// This tank, or all of them, are so full, from 0 to 1.
    /// C++: `EditorTab_Propellant::Apply`.
    Fill(Option<usize>, f64),
    /// One of its ports is docked to a port of another ship, and this ship goes there.
    /// C++: `EditorTab_Docking::Dock`.
    Dock(usize, Entity, usize),
    /// One of its ports opens. C++: `EditorTab_Docking::Undock`.
    Undock(usize),
}
```

They are in `orbiter-sim`, and the window only fills them in. So we can edit a scenario in an
example:

```rust
let ferry = create(world, "Ferry", "ShuttlePB")?;
tell(world, ferry);
let moon = named(world, "Moon")?;
let on_moon = Edit::Stand(moon, [-33.4375, 41.125], 90.0);
report("To the Moon", edit(world, ferry, on_moon));
tell(world, ferry);
report("Half a tank", edit(world, ferry, Edit::Fill(None, 0.5)));
let station = named(world, "ISS")?;
let dock = |port| Edit::Dock(0, station, port);
report("To port 1 of the station", edit(world, ferry, dock(0)));
report("To port 2 of the station", edit(world, ferry, dock(1)));
tell(world, ferry);
```

```text
    Around: Earth
    Lowest altitude: 637.1 km
    Highest altitude: 637.1 km
    Place: 0.007°N 178.183°E
    Altitude: 637.1 km
    Height above the ground: 637.1 km
To the Moon: done
    Around: Moon
    State: on the ground
    Place: 41.125°N 33.438°W
    Altitude: 1.46 m
    Height above the ground: 1.46 m
Half a tank: done
To port 1 of the station: done
To port 2 of the station: another ship is at this port
    Around: Earth
    Lowest altitude: 357.8 km
    Highest altitude: 369.9 km
    Place: 44.131°N 114.367°E
    Altitude: 359.8 km
    Height above the ground: 359.8 km
```

The ferry is 1.46 meters above the ground, and this is how high its center is when it stands on its
feet. The altitude is another number, although it looks the same here: it counts from the mean
radius of the Moon. If you have the maps of an installation, the program prints −2.565 km, and this
is no mistake. Brighton Beach is in a plain that lies so much lower.

Such an editor looks like a tool in which nothing can go wrong. But a ship is seldom alone. It may
be docked to a station, carry a satellite, or stand on its wheels. Move one of them, and the others
have to come along. Volume 2 has the functions for this: `company_of` finds everybody who belongs
together, and `carry` puts the cargo in its place. An edit that they do not allow gives an error
that says why:

```text
Turn a parked glider: the ship stands on the ground
Dock once more: another ship is at this port
Fill a tank that is not there: there is no such thing
Another Ferry: there is a ship ferry already
A ship of an unknown class: Saucer.cfg: not found
```

Docking needed most care. In a real flight both ships move when they meet, and the lighter one moves
more. The function `dock` of Volume 2, Chapter 15, does this, and it is right there. In an editor it
would be a nuisance. Whoever docks a ferry to a station does not want the station to change its
orbit. If the ferry stood on the Moon a moment ago, the station would even take over a part of the
speed at which the Moon flies around the Earth. So the ferry first goes to the same place with the
same velocity, and docks then:

```rust
/// Docks a ship to another one. The other one does not move, whatever they weigh.
fn connect(
    world: &mut World,
    ship: Entity,
    own: usize,
    other: Entity,
    port: usize,
) -> Result<(), Obstacle> {
    let find = |ship, number| {
        let port = Cockpit { world, ship }.ports(ship).nth(number);
        port.ok_or(Obstacle::Nothing)
    };
    let ports = [find(ship, own)?, find(other, port)?];
    if ports.map(|port| world.get::<DockedTo>(port).is_some()) != [false; 2] {
        return Err(Obstacle::Taken);
    }
    if lead_of(world, ship) == lead_of(world, other) {
        return Err(Obstacle::Together);
    }
    let motion = world
        .entity(other)
        .get_components::<(&Orbits, &Course, &Attitude)>();
    let (&center, &course, &attitude) = motion.map_err(|_| Obstacle::Nothing)?;
    // First they fly side by side. Otherwise the target would take over a part of the
    // momentum.
    fly(world, ship, center.0, course.0)?;
    dock(world, ports[0], ports[1]);
    world.entity_mut(other).insert((center, course, attitude));
    gather(world, other);
    Ok(())
}
```

At the end, the scenario is saved as in Chapter 6, and the ferry is in it:

```text
Ferry:ShuttlePB
  STATUS Orbiting Earth
  RPOS 2132268.582822601 6024188.383689739 -2113395.084582091
  RVEL 7162.047024828785 -2754.7906277148186 -610.2559423146391
  AROT -87.89834300963804 73.87011604819956 -68.68896810758923
  PRPLEVEL 0:0.500000
  DOCKINFO 0:0,ISS
END
```

## A map under your hand

The map window shows the same as the Map mode of a display, and it *is* the same. The display draws
lines and letters on its `Sketch`. The window takes this sketch and paints it larger. Two things are
new, and both are about the mouse.

![The large map with the coasts, the bases, the night side of the Earth and the track of the station.](../images/screens/ch07-map.png)

If you drag the map, the place under the mouse has to stay under the mouse. So the way of the mouse
has to be turned from units of the screen into radians, and the scale depends on the zoom:

```rust
/// Units of the screen for a radian. Without a zoom the whole map fits on it.
/// C++: `scalefac`.
fn scale(&self) -> f64 {
    let DVec2 { x, y } = self.screen;
    self.zoom * x.min(2.0 * y) / TAU
}
```

The wheel is trickier. The simple solution makes everything larger around the middle of the window.
Then the island that you wanted to see moves out of the picture, and you have to follow it. It is
better if the map grows around the mouse. This needs no new formula. Drag the place under the mouse
to the middle, change the zoom, and drag it back:

```rust
/// Moves the map by so many units of the screen, as if a hand held it.
pub fn drag(&mut self, by: DVec2) {
    let DVec2 { x, y } = by / self.scale();
    let [longitude, latitude] = &mut self.center;
    *longitude = (*longitude - x + PI).rem_euclid(TAU) - PI;
    *latitude = (*latitude + y).clamp(-FRAC_PI_2, FRAC_PI_2);
}

/// Makes the map larger or smaller. The place under the mouse stays there.
// DIVERGES: the original always keeps the middle of the map.
pub fn zoom_at(&mut self, at: DVec2, factor: f64) {
    let away = self.screen / 2.0 - at;
    self.drag(away);
    self.zoom = (self.zoom * factor).clamp(1.0, Self::LARGEST);
    self.drag(-away);
}
```

The two drags do not cancel, because the scale has changed between them.

## Names and arrows

Some helpers are not in windows but in the scene. `Alt`+`F9` writes the names of cities, craters and
bases on the ground. The original has lists of them for the Earth, for Venus and for the large
moons, with a longitude, a latitude and a name in each line. If all of them were written, nobody
could read any. So every name has to find a free place:

```rust
/// The room that names need in the window, in pixels.
const LINE: f64 = 16.0;
const LETTER: f64 = 7.3;
/// More names than this nobody reads.
const MOST: usize = 60;

/// A name that has its place in the window.
#[derive(Clone, Debug, PartialEq)]
struct Written<'a> {
    landmark: &'a str,
    color: Color,
    at: [f64; 2],
}

/// Chooses the names that can be read: on this side of the ground, inside the window, and
/// not on top of each other. Whoever comes first in the list has the place.
fn choose<'a>(
    finder: &Viewfinder,
    body: DVec3,
    marks: impl IntoIterator<Item = (DVec3, &'a Landmark)>,
) -> Vec<Written<'a>> {
    let mut chosen: Vec<Written> = Vec::new();
    for (away, landmark) in marks {
        let place = body + away;
        // The far side of a ball looks away from the eye.
        if away.dot(finder.view.position - place) <= 0.0 {
            continue;
        }
        let Some(at) = finder.point(place) else {
            continue;
        };
        let inside = |axis: usize| (0.0..finder.size[axis]).contains(&at[axis]);
        if !(inside(0) && inside(1)) {
            continue;
        }
        // The cross, a space, the name, and some room behind it.
        let width = |text: &str| 6.0 + LETTER * (2 + text.chars().count()) as f64;
        let is_free = chosen.iter().all(|other| {
            let [left, right] = if other.at[0] < at[0] {
                [other.at[0] + width(other.landmark), at[0]]
            } else {
                [at[0] + width(&landmark.name), other.at[0]]
            };
            left < right || (other.at[1] - at[1]).abs() > LINE
        });
        if is_free {
            chosen.push(Written {
                landmark: &landmark.name,
                color: landmark.color,
                at,
            });
        }
        if chosen.len() == MOST {
            break;
        }
    }
    chosen
}
```

The test for the far side is one product. The arrow from the center of the planet to the place, and
the arrow from the place to the eye, must point to the same side. This is exact for a ball, and good
enough for a planet with mountains.

![Names on the ground of the Earth. Those on the far side are not written, and no name covers another one.](../images/screens/ch07-places.png)

The other helper draws the forces on a ship as arrows. The simulation adds up all pushes and forgets
the parts, because nobody needs them. For the arrows they are computed once more, and only while
somebody looks:

```rust
/// The forces on a ship, along its own axes and in newtons.
/// C++: `Vessel::GetWeightVector`, `GetThrustVector`, `GetLiftVector`, `GetDragVector`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Forces {
    /// The pull of the body around which it flies.
    pub weight: DVec3,
    /// The push of all engines.
    pub thrust: DVec3,
    /// The part of the air's push that is at a right angle to the way.
    pub lift: DVec3,
    /// The part against the way.
    pub drag: DVec3,
    /// The push of the sunlight, if it counts and nobody else computes it.
    pub light: DVec3,
    /// The torque of the air and the engines, in N·m.
    pub torque: DVec3,
}

impl Forces {
    /// Everything together.
    pub fn sum(&self) -> DVec3 {
        self.weight + self.thrust + self.lift + self.drag + self.light
    }

    /// The forces on a ship, or `None` if it is none or has no attitude.
    pub fn on(world: &World, ship: Entity) -> Option<Self> {
        let ship = world.get_entity(ship).ok()?;
        let Attitude(turning) = *ship.get()?;
        let Course(course) = *ship.get()?;
        let Mass(mass) = *ship.get()?;
        let Mass(body) = *world.get(ship.get::<Orbits>()?.0)?;
        let place = course.position;
        let pull = -place * (GRAVITATIONAL_CONSTANT * body / place.length().powi(3));
        let mut forces = Self {
            weight: turning.attitude.inverse() * pull * mass,
            ..default()
        };
        let nearby = ship.get::<Nearby>().copied().unwrap_or_default();
        let parts = ship.get::<Parts>().into_iter().flat_map(Parts::iter);
        for part in parts {
            let engine = world.get::<Thruster>(part).zip(world.get(part));
            let Some((Thruster(engine), Throttle { level, .. })) = engine else {
                continue;
            };
            let force = engine.force(*level, nearby.pressure());
            forces.thrust += force;
            forces.torque += engine.torque(force);
        }
        let around = nearby.0.filter(|around| around.air.is_some());
        if let (Some(around), Some(Wings(frame))) = (around, ship.get()) {
            let states = ship.get::<AnimationStates>();
            let states = states.map_or_else(Vec::new, AnimationStates::states);
            let rudders = ship.get::<Rudders>();
            let load = frame.load(&Posture {
                stream: around.stream,
                spin: turning.spin,
                controls: rudders.map_or_else(default, Rudders::levels),
                states: &states,
                stopping: DVec3::INFINITY,
                bulk: mass * ship.get::<Hull>().map_or(0.0, |hull| hull.size),
            });
            let ahead = around.stream.velocity.normalize_or_zero();
            forces.drag = ahead * load.force.dot(ahead);
            forces.lift = load.force - forces.drag;
            forces.torque += load.torque;
        }
        let is_on = world.get_resource::<RadiationPressure>();
        if is_on.is_some_and(|is_on| is_on.0)
            && !ship.contains::<Sail>()
            && let (Some(light), Some(hull)) =
                (ship.get::<Sunshine>(), ship.get::<Hull>())
        {
            forces.light = on_hull(light.0, hull.size);
        }
        Some(forces)
    }
}
```

![The forces on a climbing glider: weight, thrust, lift, drag, and their sum in white.](../images/screens/ch07-forces.png)

This picture teaches more than many formulas. The white arrow shows where the velocity changes. In a
glide with a constant speed there is no white arrow, although all others are there. And in orbit,
with the engines off, the yellow and the white one are the same: nothing works against the weight,
and that is why nobody feels it.

> [!NOTE]
> **Different from the original.** The page for the orbit has the lowest point and the true anomaly
> in the place of the semi-major axis and the mean longitude, so that a parabola works. Over the
> ground, velocities are in meters per second and not in degrees per second. The attitude has the
> three angles of the head-up display, measured from the horizon, and not three turns about the axes
> of the ecliptic. A new ship begins at the planet of the pilot; in the original it always begins at
> the Earth. When the date changes, ships that are docked move with the orbit of their common
> center; the original takes that of the first ship. The map grows around the mouse.

## A window that nobody opens

One window is in no menu. It appears when somebody has a question, and disappears with the answer.
Three may ask: a display, such as the Align MFD, which wants the inclination of a plane
(Volume 2, Chapter 10), then the head-up display, when you choose its reference, and later the
scripts of Chapter 11.

It would be easy to let each of them open the window and wait. But a display belongs to the
simulation, and knows of no window. So the window looks for questions:

```rust
/// Who wants to know something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asker {
    Script,
    Display(Side),
    HeadUp,
}

/// What somebody is typing. C++: class `InputBox`.
#[derive(Resource, Debug, Default)]
pub(crate) struct Reply {
    text: String,
    /// The question to which it belongs.
    question: Option<(Asker, String)>,
    /// Whether the last answer was not understood.
    is_wrong: bool,
    /// Whether the pilot wants another reference for the head-up display.
    head_up: bool,
}

impl Reply {
    /// The head-up display asks for its reference.
    pub(crate) fn ask_for_reference(&mut self) {
        self.head_up = true;
    }
}

/// The first question that nobody has answered yet.
fn question(world: &World) -> Option<(Asker, String)> {
    let script = world.get_resource::<Question>();
    let script = script.and_then(|question| question.title.clone());
    let display = || {
        let displays = world.get_resource::<Displays>()?;
        Side::all().find_map(|side| {
            let title = displays.at(side).question()?;
            Some((Asker::Display(side), title.to_owned()))
        })
    };
    let head_up = || {
        world.get_resource::<Reply>().filter(|it| it.head_up)?;
        let title = world.get_resource::<HeadUp>()?.question()?;
        Some((Asker::HeadUp, title.to_owned()))
    };
    let script = script.map(|title| (Asker::Script, title));
    script.or_else(display).or_else(head_up)
}
```

Nobody has to tell the window that a question is gone. If you press another button of the display
while the window is open, the display has no question any more, and in the next frame there is no
window. The state exists only once, in the one who asks.

An answer can be wrong. Then the window stays, says so, and keeps what you have typed. This is what
a test does, with "28.5" where two numbers are needed:

```rust
#[test]
fn an_instrument_asks_until_it_understands() {
    use egui::accesskit::Role;
    use orbiter_core::hud::Mode;
    use orbiter_core::mfd::Knob;
    use orbiter_core::scenario::Notes;
    use orbiter_sim::displays::{Displays, Side, press};

    let (mut screen, [ship, other]) = screen(None);
    let world = screen.state_mut().world_mut();
    let mut notes = Notes::default();
    notes.set("TYPE", "OAlign");
    let mut displays = world.resource_mut::<Displays>();
    displays.at_mut(Side::Right).open(&notes, &|_| None);
    press(world, Side::Right, Knob::Function(3), false);
    screen.run();
    let enter = |screen: &mut Harness<App>, text: &str| {
        screen.get_by_role(Role::TextInput).type_text(text);
        screen.run();
        screen.key_press(egui::Key::Enter);
        screen.run();
    };
    screen.get_by_label("Right display");
    enter(&mut screen, "28.5");
    // The second number is missing, and what is there stays there.
    screen.get_by_label_contains("does not know");
    enter(&mut screen, " 90");
    assert!(screen.query_by_role(Role::TextInput).is_none());
    let displays = screen.state().world().resource::<Displays>();
    let notes = displays.at(Side::Right).write(None, &|_| String::new());
    let notes = notes.expect("it is on");
    assert_eq!(notes.get("TGTELS"), Some("28.5000 90.0000"));

    // The head-up display asks for a body or for a ship, and it depends on its mode.
    let ask = |screen: &mut Harness<App>, mode, order| {
        let world = screen.state_mut().world_mut();
        world.resource_mut::<HeadUp>().mode = mode;
        grant(world, Wish::Ship(order));
        screen.run();
    };
    let world = screen.state_mut().world_mut();
    world.insert_resource(HeadUp::showing(Mode::Orbit));
    ask(&mut screen, Mode::Orbit, Order::HeadUpReference);
    enter(&mut screen, "moon");
    let moon = screen.state().world().resource::<Sky>().entities()[2];
    let seen = |screen: &Harness<App>| *screen.state().world().resource::<HeadUp>();
    assert_eq!(seen(&screen).reference, Some(moon));
    ask(&mut screen, Mode::Docking, Order::HeadUpTarget);
    enter(&mut screen, "gl-02");
    assert_eq!(seen(&screen).guide, Guide::Ship(other));
    assert_ne!(ship, other);

    // Nobody has to answer.
    ask(&mut screen, Mode::Docking, Order::HeadUpTarget);
    screen.key_press(egui::Key::Escape);
    screen.run();
    assert!(screen.query_by_role(Role::TextInput).is_none());
    assert_eq!(seen(&screen).guide, Guide::Ship(other));
    // This key belongs to the other mode, and there is nothing to ask in the third one.
    ask(&mut screen, Mode::Orbit, Order::HeadUpTarget);
    ask(&mut screen, Mode::Surface, Order::HeadUpReference);
    assert!(screen.query_by_role(Role::TextInput).is_none());
}
```

## In Orbiter

| Here | There |
|---|---|
| `desk.rs` | `MenuInfoBar.cpp`, `DlgMgr.cpp`, `DialogWin.cpp` |
| `desk/camera.rs`, `ships.rs`, `time.rs` | `DlgCamera.cpp`, `DlgFocus.cpp`, `DlgTacc.cpp` |
| `desk/facts.rs`, `facts.rs` | `DlgInfo.cpp` |
| `desk/map.rs`, `mfd/map.rs` | `DlgMap.cpp`, `VectorMap.cpp` |
| `desk/editor.rs`, both `editing.rs` | `Src/Plugin/ScnEditor/Editor.cpp` |
| `jump.rs` | `Vessel::Timejump`, `PlanetarySystem::Timejump` |
| `questions.rs` | `Select.cpp` |
| `markers.rs`, `landmarks.rs` | `Planet::ScanLabelLists` |

The original has begun to move its dialogs to *Dear ImGui*, a library that draws all windows anew in
each frame. egui works the same way. So this part of our port is closer to the original than it
would have been some years ago. The scenario editor is still made of dialogs of Windows, and it is a
plugin with its own DLL. Other ships can add pages to it. The Delta-glider adds three, for its
doors, its passengers and its damage. In our program the window "Ship controls" has the doors of all
ships. It needs no page from anybody, because it reads the animations of the ship. If there is a
robot arm, as in Atlantis, each of its joints has two buttons, and moves as long as you hold one.

## At work

Start a flight, and press `F4`:

```sh
cargo run --release -- --scenario "Delta-glider/Docked at ISS"
```

The menu opens the ship list (`F3`), the camera (`Ctrl`+`F1`), the time (`Ctrl`+`F2`), the
information window (`Ctrl`+`I`), the map (`Ctrl`+`M`), the controls of the ship (`Ctrl`+`Space`),
the helpers (`Ctrl`+`F9`), the settings (`F6`) and the list of the keys (`Alt`+`F1`). The scenario
editor is behind "Functions", as in the original (`Ctrl`+`F4`). `Esc` closes the window that you
opened last. On a Mac, the system takes some of these keys for itself. The menu works in any case.

A good first experiment is an orbit that would take hours to reach. Pause, open the scenario editor,
set the highest point to 35,786 km, and press "Put it there". Then look at the map.

## How we know

- `every_orbit_comes_back` turns circles, ellipses, a parabola and hyperbolas into a state and back.
  `a_parabola_has_the_speed_of_escape` checks the one case that the original leaves out.
- `all_axes_lead_back` does the same for the three kinds of axes.
- `a_jump_leads_where_a_flight_does` compares a jump with a flight of ten hours, and
  `a_ship_in_orbit_has_three_ways` measures the angles of the ways.
- `docked_ships_move_together` moves a pair of ships by the one that does not lead, and measures the
  distance of the two afterward.
- `the_place_under_the_mouse_stays_there` drags and zooms the map.
- At the end of this volume, the windows have sixteen tests that click, type and look for what has
  changed. One of them opens all windows at the same time, in a cockpit and without any ship.

## What it leaves out

- The menu shows words and no pictures, and its entries cannot be moved.
- Windows forget their places when the flight ends.
- The large map does not show the names of cities and craters.
- The original can show single lists of names. We show those that are switched on in their files.
- The editor of the original has pages that belong to certain ships, and pictures of the ships.
- An edit cannot be taken back. Exercise 4 builds a first version.
- Windows cannot leave the main window for a second screen.

## Summary

- One enum says everything that somebody can ask for, and one function answers.
- A window gets `&World`. It cannot change anything, and the compiler makes sure of it.
- A jump to another date moves ships along their orbit, leaves them among the stars, or turns them
  with the ground. It ignores disturbances, and the bulge of the Earth is the largest.
- The distance of the lowest point exists for every orbit, and the semi-major axis does not. Near a
  parabola, $a(1-e)$ also loses its digits.
- An editor has to move everything that belongs together.
- To zoom around the mouse, drag, zoom and drag back.

## Exercises

1. **Only 68 degrees.** The Earth turns by 75.21° in five hours. The glider in Habana stands on it,
   and yet its direction, seen from the center of the Earth, changes only by 68.34°. Why? Which
   place on the Earth has exactly 75.21°, and which has zero?
   *Hint:* Habana is at 23° north. It moves on a circle that is smaller than the equator.
2. **Away from here.** A ship is in a circle 400 kilometers above the Earth. You type $e = 1$ into
   the editor and keep the lowest point. How much faster is the ship afterward? By which factor?
   *Hint:* $v^2 = \mu\thinspace (1+e)/r_p$ at the lowest point.
3. **The next pass.** When does the Space Station fly over Habana again? Write a function that finds
   the date with jumps of a minute, and leaves the world as it was.
   *Hint:* compare two directions as seen from the center of the Earth, and stop when the angle
   grows again.
4. **Undo.** Write a function that changes a ship and returns the changes that lead back. For which
   `Edit` is one change enough, for which are several needed, and for which is an `Edit` not enough?
   *Hint:* what does the world know before the change that nobody knows after it?
5. **A line of text.** The original accepts commands in a terminal. Write an enum with `warp 100`,
   `later -2.5`, `date 2026-12-31 18:00` and `pause`, and read it from a line of text.
   *Hint:* `FromStr`. The dates of `orbiter-core` have it already.
