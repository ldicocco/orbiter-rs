# Chapter 6 · The Launchpad

Until now, a flight began with a command in a terminal. That is fine for people who write
simulators. Everybody else expects a window with a list, a button to start, and a way back when the
flight is over.

The original has this window, and calls it the *Launchpad*. It shows the scenarios, holds the
settings and switches modules on and off. On a new computer it is also the first thing that can go
wrong. In this chapter our program gets a Launchpad, and with it everything that a program needs
once it does more than one thing: it must know in which state it is, clean up behind itself, find
its files and remember what somebody has chosen.

There is almost no physics in this chapter. The questions are those of ordinary programs, and they
decide whether anybody will ever see the physics.

**In this chapter you will learn:**

- how to give a program several states, and how to prove that a flight leaves nothing behind
- how to read files in the background and show an error where somebody can act on it
- where a program may look for files, and where it may write them
- how to store only those settings that somebody has changed
- how to save a flight, and how to find out what was forgotten
- how a joystick gets a dead zone without getting a jump

![The Launchpad with a flight that is selected. The list comes from the folders of the original, the text from the scenario.](../images/screens/ch06-launchpad.png)

## One program, several states

The original is two programs in one. The first is a Windows dialog. After "Launch" it hides, opens a
second window for the simulation, and comes back when that window closes.

We have one window, and it can be in one of four states:

```rust
/// What the program does at the moment.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) enum Stage {
    /// Somebody chooses a flight.
    #[default]
    Launchpad,
    /// The files of a flight are read.
    Loading,
    /// Somebody flies.
    Flight,
    /// The Earth and the Moon, for people without the original's files.
    FirstLight,
}
```

![The states of the application. When something cannot be read, the way leads back to the Launchpad, and the reason comes along.](../images/ch06-states.svg)

Bevy knows such states. A system can run only in one of them (`run_if(in_state(…))`), and others run
once when a state begins or ends (`OnEnter`, `OnExit`). So the keys of the pilot do nothing on the
Launchpad, and the Launchpad costs nothing during a flight.

The state `FirstLight` is for people who have the program but not the files of the original. They
can look at the Earth and the Moon as spheres, as in Volume 1, Chapter 1, and at least know that the
window, the graphics card and the program work.

## What belongs to a flight

The way into a flight is easy. The way back is the hard one. Planets, ships, exhaust, landing pads,
the camera and the letters on the instruments all have to go. The original does this in one long
function, `CloseSession`, which knows every part of the program. Whoever adds something to the
beginning of a flight has to remember the end as well.

In a world of entities there is a better way. Everybody who creates something says to whom it
belongs:

```rust
/// Something that disappears when the flight ends, with everything that belongs to it.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct OfFlight;

/// Runs once when a flight begins. Its ships and planets are there already.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BeginFlight;

/// Runs once after a flight. Its ships and planets have gone.
#[derive(ScheduleLabel, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EndFlight;
```

A ship *requires* the component `OfFlight`, and so do a planet and a base. In Bevy this means that
nobody can create a ship without it. Parts of a ship are its children, and children go with their
parents. At the end of the flight, one function removes everything with this mark:

```rust
/// Begins a flight with the rules for which it was loaded. If the scenario has no date, it
/// is `now`. C++: `Orbiter::CreateRenderWindow`.
///
/// # Panics
///
/// If the world was not set up by [`SimulationPlugin`](crate::SimulationPlugin).
pub fn begin(world: &mut World, loaded: Loaded, now: f64) {
    end(world);
    choose(world, &loaded.rules, &loaded.physics);
    world.resource_mut::<Complaints>().0.clear();
    loaded.spawn(world, now);
    world.run_schedule(BeginFlight);
}

/// Ends the flight, if there is one. C++: `Orbiter::CloseSession`.
pub fn end(world: &mut World) {
    clear(world);
    world.run_schedule(EndFlight);
}

/// Takes everything out of the world that belongs to a flight.
pub(crate) fn clear(world: &mut World) {
    let mut gone = world.query_filtered::<Entity, With<OfFlight>>();
    let gone: Vec<_> = gone.iter(world).collect();
    for entity in gone {
        // Perhaps it has gone with something else already.
        if let Ok(entity) = world.get_entity_mut(entity) {
            entity.despawn();
        }
    }
}
```

Resources are the other half. The clock, the focus and the list of failures exist once, and no
flight may see those of the flight before. For them there is a second way to say it:

```rust
/// What a plugin says about its resources.
pub trait FlightResources {
    /// Adds a resource that is as good as new for every flight.
    fn init_flight_resource<R: Resource + FromWorld>(&mut self) -> &mut Self;
}

impl FlightResources for App {
    fn init_flight_resource<R: Resource + FromWorld>(&mut self) -> &mut Self {
        fn renew<R: Resource + FromWorld>(world: &mut World) {
            let new = R::from_world(world);
            world.insert_resource(new);
        }
        self.init_resource::<R>().add_systems(EndFlight, renew::<R>)
    }
}
```

A plugin that writes `init_flight_resource` in the place of `init_resource` gets a new one for every
flight. The two schedules, `BeginFlight` and `EndFlight`, are for everything else. The renderer uses
them to build and to forget its camera.

Does it work? That can be counted. `ch06_sessions` flies to the Space Station four times in the same
world, and counts the entities during each flight and after it:

```text
a new world has 30 entities
  flight 1:  283 entities, then 42
  flight 2:  283 entities, then 42
  flight 3:  283 entities, then 42
  flight 4:  283 entities, then 42
```

A flight has hundreds of entities. After it there are a few more than in a new world, and this
number stays. In Bevy, resources and systems are entities, too, and some of them are created when
they are needed for the first time. What matters is that the number does not grow.

And if somebody forgets? The example adds two plugins that put a lamp into every flight. The first
one marks it, the second does not:

```text
with a lamp that belongs to the flight
  flight 1:  284 entities, then 42
  flight 2:  284 entities, then 42
  flight 3:  284 entities, then 42
  flight 4:  284 entities, then 42
with a lamp that belongs to nobody
  flight 1:  284 entities, then 43
  flight 2:  285 entities, then 44
  flight 3:  286 entities, then 45
  flight 4:  287 entities, then 46
```

One entity more with every flight. Nobody would notice it in an evening. But a lamp that is there
twice shines twice as bright, and a forgotten ship would still fly. So there are two tests that fly
twenty times, one for the simulation and one for the whole program with its renderer:

```rust
/// From the Launchpad into a flight, and back. The answer is how many entities and how
/// many files are left.
fn fly(app: &mut App, choice: &Choice) -> [usize; 3] {
    assert_eq!(stage(app), Stage::Launchpad);
    stage::depart(app.world_mut(), choice.clone());
    while stage(app) != Stage::Flight {
        app.update();
        thread::yield_now();
    }
    // The tables of the air come from another thread, and stay for all flights.
    while app.world().resource::<Skies>().is_empty() {
        app.update();
        thread::yield_now();
    }
    for _ in 0..30 {
        app.update();
    }
    assert!(app.world().resource::<Focus>().0.is_some());
    stage::leave(app.world_mut());
    for _ in 0..10 {
        app.update();
    }
    let world = app.world();
    [
        world.entities().count_spawned() as usize,
        world.resource::<Assets<Mesh>>().len(),
        world.resource::<Assets<Image>>().len(),
    ]
}

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn twenty_flights_leave_nothing_behind() {
    let home = env::temp_dir().join(format!("orbiter-flights-{}", process::id()));
    let mut app = invisible(&home);
    app.update();
    let flight = Choice::Original("Delta-glider/Docked at ISS".to_owned());
    // Some things are made for the first flight and stay for all others.
    let first = fly(&mut app, &flight);
    for round in 0..20 {
        assert_eq!(fly(&mut app, &flight), first, "after flight {round}");
    }
    // The last one can go on.
    let last = Choice::Saved(logbook::LAST.to_owned());
    fly(&mut app, &last);
    fs::remove_dir_all(home).expect("our own folder");
}
```

The second one also counts meshes and images, which live on the graphics card and are much larger
than entities. It needs no window and no graphics card. Bevy accepts "none" as an answer to the
question for one, and everything except the drawing runs as usual.

The test in `orbiter-sim` asks for more. The ships must be in the same place after every flight, to
the last digit, and between two flights it flies another one with other rules. If a rule stayed
behind, the next flight would show it.

## Reading in the background

For a flight to the Space Station the program reads the planets, their atmospheres, the gravity
field of the Earth, the elevation around the bases and the ships. This takes a moment, and in this
moment the window should still answer. So the files are read by a *task* on another thread:

```rust
/// Begins to read the files of a flight. C++: `Orbiter::Launch`.
pub(crate) fn depart(world: &mut World, choice: Choice) {
    let Some(Pictures(orbiter)) = world.get_resource().cloned() else {
        return;
    };
    let flights = world.resource::<Flights>().installation();
    let settings = world.resource::<Choices>().now.clone();
    world.resource_mut::<Trouble>().0 = None;
    let wanted = choice.clone();
    let files = AsyncComputeTaskPool::get().spawn(async move {
        let file = wanted.read(&orbiter, flights.as_ref())?;
        load(&orbiter, flights.as_ref(), file, &settings)
    });
    world.insert_resource(Departure { choice, files });
    world.resource_mut::<NextState<Stage>>().set(Stage::Loading);
}

/// Reads everything that belongs to a scenario. If it shows a recorded flight, one of the
/// pilot goes before one of the original with the same name.
pub(crate) fn load(
    orbiter: &Installation,
    flights: Option<&Installation>,
    file: TextFile,
    settings: &Settings,
) -> Result<Loaded, LoadError> {
    let mut loaded =
        Loaded::with_rules(orbiter, file, &settings.rules, &settings.physics)?;
    let own = loaded.film_name.as_deref().zip(flights);
    let own = own.and_then(|(name, flights)| Recording::read(flights, name));
    if own.is_some() {
        loaded.film = own;
    }
    Ok(loaded)
}
```

The task gets copies of what it needs, and touches nothing of the world. Its result is a value of
type `Loaded`, which Volume 2, Chapter 19, built for exactly this split: one half reads files and
can fail, the other half fills the world and cannot.

A system asks once per frame whether the task is ready:

```rust
/// Waits for the files.
fn wait(world: &mut World) {
    if let Some(mut departure) = world.get_resource_mut::<Departure>() {
        let Some(result) = check_ready(&mut departure.files) else {
            return;
        };
        let name = departure.choice.name().to_owned();
        world.remove_resource::<Departure>();
        match result {
            Ok(loaded) => world.insert_resource(Ready {
                loaded,
                name,
                start: Start::default(),
            }),
            Err(error) => {
                world.resource_mut::<Trouble>().0 = Some(error.to_string());
            }
        }
    }
    // The command line can bring a flight that is ready already.
    let next = if world.contains_resource::<Ready>() {
        Stage::Flight
    } else {
        Stage::Launchpad
    };
    world.resource_mut::<NextState<Stage>>().set(next);
}
```

If something is wrong with a file, the error goes into the resource `Trouble`, and the state goes
back. The Launchpad shows it in red above the button: the name of the file, the line and the reason.
A log file would have had the same words, but nobody looks there.

If somebody loses patience and presses "Cancel", the resource with the task is removed. The other
thread perhaps still reads a file to its end, but nobody asks for the result any more. There is
nothing else to clean up, because nothing has been put into the world yet.

## Finding the files

The planets, ships and scenarios belong to the original, and everybody has to install them
(User Manual, Chapter 2). They can be anywhere. The program looks in a fixed order:

```rust
/// Where the files of the original could be. Whoever says it on the command line gets
/// nothing else.
pub(crate) fn candidates(
    option: Option<&Path>,
    settings: Option<&Path>,
) -> Vec<PathBuf> {
    if let Some(folder) = option {
        return vec![folder.to_owned()];
    }
    let variable = env::var_os("ORBITER_DATA").map(PathBuf::from);
    let program = env::current_exe().ok();
    let beside = program.and_then(|program| Some(program.parent()?.join("data")));
    let here = env::current_dir().ok().map(|folder| folder.join("data"));
    let settings = settings.map(Path::to_owned);
    let folders = [variable, settings, beside, here];
    let mut folders: Vec<_> = folders.into_iter().flatten().collect();
    // Whoever starts the program in its own folder has the same place twice.
    folders.dedup();
    folders
}

/// Whether the files of the original are in this folder.
pub(crate) fn has_files(folder: &Path) -> bool {
    let folder = Installation::new(folder);
    let mut needed = ["Config/Sol.cfg", "Textures"].into_iter();
    needed.all(|name| folder.find(name).is_ok())
}
```

An option on the command line is different from the rest. Whoever names a folder there means this
one. If it is wrong, it would be no help to take another one silently.

If no folder is the right one, the Launchpad opens on its page "Files". It says where the program
has looked, and what to do. One can type the path or drop the folder onto the window. The program
then checks it and remembers it in the settings.

![The page for the files, on a computer without them. It names the folders in which the program has looked.](../images/screens/ch06-files.png)

Our own files are another question. The original lives in one folder and writes into it. On today's
systems a program is not allowed to change the folder in which it is installed, and several people
may use the same computer. Every system has a place for settings and one for data, and the crate
`directories` knows them. Appendix C lists them.

There is one variable for the opposite wish: if `ORBITER_HOME` names a folder, settings and flights
are in there. The tool that makes the screenshots of this book uses it, so that a picture does not
depend on the settings of whoever makes it.

## The list

The list is a tree of folders with the scenarios in them. To build it, the program needs only names
and opens no file. As soon as somebody selects a flight, it reads this one file:

```rust
/// What one can know about a scenario without the files of its planets and ships.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preview {
    /// The file.
    pub path: PathBuf,
    /// What it tells about itself.
    pub description: Vec<Paragraph>,
    /// The date at the beginning, in terrestrial time. Without one, a flight begins now.
    pub date: Option<f64>,
    /// The name of the ship in which the pilot sits.
    pub ship: Option<String>,
    /// The ships that cannot do everything here, with their classes.
    pub strangers: Vec<(String, Support)>,
}

impl Preview {
    /// Looks into a file, such as `Scenarios/Space Stations/ISS.scn`. The descriptions
    /// of its ships are in `orbiter`.
    pub fn read(
        files: &Installation,
        path: &str,
        orbiter: &Installation,
    ) -> Result<Self, FileError> {
        let file = files.read(path)?;
        let config = Config::parse(&file.text);
        let scenario = Scenario::from_config(&config);
        let scenario = scenario.map_err(|mistake| file.wrong(mistake))?;
        let first = scenario.ships.first().map(|ship| ship.name.clone());
        let mut classes: Vec<_> =
            scenario.ships.into_iter().map(|ship| ship.class).collect();
        classes.sort();
        classes.dedup();
        let strangers = classes.into_iter().filter_map(|class| {
            let support = support(orbiter, &class);
            (support != Support::Complete).then_some((class, support))
        });
        Ok(Self {
            path: file.path,
            description: description::read(&file.text),
            date: scenario.date,
            ship: scenario.focus.or(first),
            strangers: strangers.collect(),
        })
    }
}
```

`ch06_catalog` prints what comes out for one of them:

```text
Scenarios/Delta-glider/Docked at ISS.scn
  begins on Wed Mar 14 00:40:41 2001 in GL-02
  # Delta-glider: Docked at ISS
    Start in a glider docked to the International Space Station.
    Undock with Ctrl-D. Use the RCS in linear mode to back away from the station.
    Get some docking practice by targeting a different docking port on the station and flying an approach to the dock.
    Plan a return to a surface base and deorbit with a retrograde burn.
    Current location: above central China.
```

Some descriptions are plain text, others have the tags of a web page. For these the original has a
web browser inside its dialog. We know the few tags that change how a text looks, and forget all
others:

```rust
/// A text with tags. We know only those that change how a text looks, and forget all
/// others.
/// C++: `Html2Text`.
fn tagged(text: &str) -> Vec<Paragraph> {
    let mut paragraphs = vec![Paragraph::default()];
    let mut is_strong = false;
    // What comes before the first tag is a piece without one.
    let text = format!(">{text}");
    for piece in text.split('<') {
        let (tag, words) = match piece.split_once('>') {
            Some((tag, words)) => (tag.trim().to_ascii_lowercase(), words.to_owned()),
            // This was no tag, but the sign itself.
            None => (String::new(), format!("<{piece}")),
        };
        let name = tag.split_whitespace().next().unwrap_or_default();
        match name {
            "p" | "/p" | "br" | "br/" | "li" | "h1" | "/h1" | "h2" | "/h2" => {
                paragraphs.push(Paragraph {
                    is_heading: matches!(name, "h1" | "h2"),
                    ..Paragraph::default()
                });
                is_strong = false;
            }
            "i" | "b" | "em" | "strong" => is_strong = true,
            "/i" | "/b" | "/em" | "/strong" => is_strong = false,
            _ => {}
        }
        if let Some(paragraph) = paragraphs.last_mut() {
            paragraph.push(&without_symbols(&words), is_strong);
        }
    }
    paragraphs.retain_mut(Paragraph::trim);
    paragraphs
}
```

This is no parser for web pages, and it does not have to be one. The original comes with 152
scenarios, and we can look at all of their descriptions.

The program can fly all planets and most ships of the original, but not all. It would be unkind to
say so only after the start. A flight with such a ship gets a sign in the list and a sentence in its
description. To know this, the program has to look into every scenario:

```text
flights with ships that cannot do everything:
  Dragonfly/Dragonfly: [("Dragonfly", Partial("its fuel cells, its air, its antennas and its panels"))]
  Dragonfly/Dragonfly021118: [("Dragonfly", Partial("its fuel cells, its air, its antennas and its panels"))]
  Dragonfly/Station building: [("Dragonfly", Partial("its fuel cells, its air, its antennas and its panels"))]
  Dragonfly/v1.0.0b PoweredUp: [("Dragonfly", Partial("its fuel cells, its air, its antennas and its panels"))]
  Navigation/Space Physics/Solar sail: [("SolarSail", WithoutModule)]
  Navigation/Special orbits/Molniya orbit: [("Dragonfly", Partial("its fuel cells, its air, its antennas and its panels"))]
  Quadcopter/Quadcopter at KSC: [("Quadcopter", WithoutModule)]
```

`Partial` says what is missing. `WithoutModule` means that the ship has a program which is not part
of this port. The sail gets one in Chapter 10, and the quadcopter in Chapter 11.

For this, all 152 files have to be read, and the description of every class of ships as well. So
another task does it while the list is already there, and the signs appear when it is done.

## Windows and buttons

The Launchpad needs lists, switches and text fields. We could draw them ourselves, as we did with
the instruments. But a text field alone, with its cursor, its selection and its clipboard, would
fill a chapter. The library *egui* has all of this. Its idea is unusual: there are no objects for
buttons. In every frame a function says what is to be seen, and gets back what somebody has done
with it. Such a library is called *immediate*.

```rust
/// One flight. A double click launches it.
fn row(&mut self, ui: &mut Ui, choice: Choice, name: &str) {
    let is_selected = self.shelf.selected.as_ref() == Some(&choice);
    let is_doubtful = matches!(&choice, Choice::Original(path)
        if self.shelf.doubtful.contains(path));
    let mark = if is_doubtful { "  ⚠" } else { "" };
    let row = ui.selectable_label(is_selected, format!("{name}{mark}"));
    if row.double_clicked() && is_selected {
        self.request = Some(Request::Launch);
    } else if row.clicked() && !is_selected {
        self.request = Some(Request::Select(choice));
    }
}
```

This draws one line of the list. `selectable_label` paints it and answers in the same moment whether
it was clicked. Nobody has to register a function for later, and the picture cannot show anything
else than the data, because it is made from them sixty times per second.

The price is that a function for drawing could also do anything. We do not let it. The pages get
what they show as a reference, and what they answer is one value:

```rust
/// What somebody wants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Request {
    /// To know more about a flight.
    Select(Choice),
    /// To know more about a folder of the original.
    Describe(String),
    /// To fly.
    Launch,
    /// Not to wait any longer.
    Cancel,
    /// To use the files in this folder.
    UseFolder(PathBuf),
    /// To look into all folders again, because there are other add-ons now.
    LookAgain,
    /// To take over the settings of the original.
    Import,
    /// To have a copy of the selected flight under this name.
    Keep(String),
    /// To forget all quicksaves.
    ClearQuicksaves,
    /// To see the Earth and the Moon without any files.
    FirstLight,
    /// To end the program.
    Quit,
}
```

Only the caller changes the world. So the pages know nothing of Bevy, and a test can press their
buttons:

```rust
#[test]
fn a_flight_is_two_clicks_away() {
    let mut desk = desk();
    // Without a choice nothing can begin.
    desk.get_by_label("Launch").click();
    desk.run();
    assert_eq!(desk.state().requests, []);

    desk.get_by_label("Continue the last flight").click();
    desk.run();
    desk.get_by_label("Launch").click();
    desk.run();
    let last = Choice::Saved(LAST.to_owned());
    assert_eq!(
        desk.state().requests,
        [Request::Select(last), Request::Launch]
    );
}
```

`get_by_label` finds a button by its words, as a person does and as a program that reads the screen
aloud does. A button without a name would be invisible to both, and to the test.

egui draws with a camera of its own that sees no planets and no ships:

```rust
/// Marks the camera that draws windows and buttons over everything else.
#[derive(Component)]
struct Glass;

/// This camera sees nothing of the scene. It draws only what egui gives it, and leaves the
/// rest of the picture as it is.
fn spawn_glass(mut settings: ResMut<EguiGlobalSettings>, mut commands: Commands) {
    // Otherwise the first camera would get the windows, and that is the one of a flight.
    settings.auto_create_primary_context = false;
    commands.spawn((
        Glass,
        PrimaryEguiContext,
        Camera2d,
        RenderLayers::none(),
        Camera {
            order: 2,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            ..default()
        },
    ));
}

/// Without windows there is nothing to draw.
fn switch_glass(
    stage: Res<State<Stage>>,
    desk: Res<Desk>,
    mut camera: Single<&mut Camera, With<Glass>>,
) {
    let is_needed = match stage.get() {
        Stage::Launchpad | Stage::Loading => true,
        Stage::Flight => desk.is_busy(),
        Stage::FirstLight => false,
    };
    if camera.is_active != is_needed {
        camera.is_active = is_needed;
    }
}
```

It comes after all others (`order: 2`), and it does not clear what they have drawn. During a flight
it is on only while the menu or a window is open.

## Settings

The original knows more than 160 settings. It writes them into a file when the program ends, but
only those that are not as they were in a new installation. That is a good idea. When a later
version improves a default value, everybody gets it who has never touched it.

In Rust, a structure holds the settings, and `Default` says how they begin:

```rust
/// The rules of the game. C++: `CFG_LOGICPRM`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Rules {
    /// Whether every flight begins with a pause. C++: `bStartPaused`.
    pub start_paused: bool,
    /// How the engines of ships behave. C++: `FlightModelLevel`.
    #[serde(with = "FlightModelName")]
    pub flight_model: FlightModel,
    /// Whether ships can break. C++: `DamageSetting`.
    pub damage: bool,
    /// Whether tanks stay full. C++: `bLimitedFuel`, the other way round.
    pub unlimited_fuel: bool,
    /// Whether a ship that lands on a pad gets new propellant. C++: `bPadRefuel`.
    pub refuel_on_pad: bool,
    /// Whether ports catch only what comes slowly and straight.
    pub strict_docking: bool,
}
```

`#[serde(default)]` makes every line in the file optional. Reading is then one call. To write only
the differences, both the settings and the default values are turned into tables, and what is the
same is left out:

```rust
/// The text of a file with everything that is not as in a new installation.
/// C++: `Config::Write`.
pub fn changes(&self) -> String {
    difference(self.complete(), &Self::default().complete()).to_string()
}

/// All settings, whether somebody has changed them or not. C++: `EchoAllParams`.
pub fn complete(&self) -> Table {
    // Everything in here is a number, a word, a switch or a table of them.
    Table::try_from(self).unwrap_or_default()
}

/// The part of a table that is not the same in another one.
fn difference(table: Table, other: &Table) -> Table {
    let changed =
        table
            .into_iter()
            .filter_map(|(key, value)| match (value, other.get(&key)) {
                (Value::Table(inner), Some(Value::Table(other))) => {
                    let inner = difference(inner, other);
                    (!inner.is_empty()).then_some((key, Value::Table(inner)))
                }
                (value, other) => (Some(&value) != other).then_some((key, value)),
            });
    changed.collect()
}
```

The function knows none of our settings. When somebody adds one, there is nothing to do here.

```text
a new file has 0 characters
somebody changes two switches:
[rules]
damage = true

[view]
names = false

the file after that:
[rules]
damage = true

[view]
names = false
orbits = false
```

Now it gets more difficult. An option on the command line, such as `--damage`, changes a setting
too, but only for this time. If the program wrote everything that is different from the default at
the end, the option would stay forever. So it has to know who has changed what:

![Where a setting comes from. Each step can change what the one before says. Only what somebody changes in the running program goes back into the file.](../images/ch06-settings.svg)

The program remembers how the settings were at the start, with all options. At the end it looks for
the differences between then and now, and puts only those into what was in the file:

```rust
/// These settings, but with everything that is not in `now` as it was `before`.
pub fn updated(&self, before: &Self, now: &Self) -> Self {
    let news = difference(now.complete(), &before.complete());
    let updated = overlay(self.complete(), news).try_into();
    updated.unwrap_or_else(|_| self.clone())
}
```

The same function serves a second time. During a flight the pilot can hide the names in the sky with
a key. When the flight ends, the differences between its beginning and its end become settings, and
the next flight begins without the names.

What if the file is broken, because somebody has edited it and made a mistake? The program starts
with the default values, shows the mistake on the Launchpad, and does not write the file. It would
be easy to "repair" it by overwriting. That would also delete everything that was right in it.

Somebody who comes from the original has a file `Orbiter.cfg`. A button reads it once, and takes
over what we have, too.

![The page with the settings. Whatever is changed here works from the next flight on, or at once.](../images/screens/ch06-settings.png)

## Saving a flight

In Volume 2, Chapter 19, we saved a scenario: ships, tanks, docking ports. A flight is more than
that. Where was the camera? Was the pilot behind a panel or in the virtual cockpit? What did the
displays show? All of this stands in the file as *blocks*, from `BEGIN_CAMERA` to `END_CAMERA`. The
original writes a new file from everything that it knows. We exchange blocks in the old one. What we
do not understand stays as it was.

There are three occasions. When a flight ends, it is saved as `(Current state)`, and the first line
of the list is then "Continue the last flight". When the pilot presses `Ctrl`+`S`, the flight is
saved in the folder `Quicksave`, with a number:

```rust
/// Saves the flight in between, and never overwrites anything. The answer is the name
/// of the scenario. C++: `Orbiter::Quicksave`.
pub(crate) fn quicksave(
    world: &mut World,
    flights: &Path,
    name: &str,
) -> Result<String, SaveError> {
    let folder = Folder::read(
        &Installation::new(flights),
        &format!("{SCENARIOS}/{QUICKSAVES}"),
    );
    let name = original_name(name);
    let number = 1 + last_number(&folder.scenarios, name);
    let name = format!("{QUICKSAVES}/{name} {number:04}");
    let seconds = world.resource::<Clock>().now();
    let description = format!("Saved {seconds:.0} seconds after the beginning.");
    save(world, &flights.join(scenario(&name)), &description)?;
    Ok(name)
}

/// The highest number that a flight with this name has in a folder, or 0. On most Macs
/// and on Windows, a file is the same with small and with large letters.
// DIVERGES: the original counts from 1 again after every start, and overwrites older files.
fn last_number(names: &[String], name: &str) -> u32 {
    let name = name.to_lowercase();
    let numbers = names.iter().filter_map(|other| {
        let (first, number) = other.rsplit_once(' ')?;
        number.parse().ok().filter(|_| first.to_lowercase() == name)
    });
    numbers.max().unwrap_or(0)
}
```

And the option `--save` writes a file wherever somebody wants it. On the Launchpad, a saved flight
can be copied under a name of its own, so that nothing overwrites it.

How good is such a file? There is a simple test. Fly, save, and fly on. Then begin with the file,
and fly for the same time. Both ships should be in the same place:

```rust
let mut straight = begin(&orbiter, file)?;
launch(&mut straight);
fly(&mut straight, first);
let text = save(straight.world_mut())?;
let time = straight.world().resource::<Clock>().now();
fly(&mut straight, second);

let file = TextFile {
    path: "saved.scn".into(),
    text,
};
let mut saved = begin(&orbiter, file)?;
fly(&mut saved, second);
```

```text
Delta-glider/Docked at ISS, saved after 600 s, seen 600 s later:
  ships: 6 and 6
  difference: 0.00e0 m, 0.00e0 m/s
  propellant: 106200.0 and 106200.0 kg
Demo/Atlantis Ascent AP, saved after 60 s, seen 60 s later:
  ships: 9 and 9
  difference: 9.87e0 m, 9.13e-2 m/s
  propellant: 686781.2 and 686780.9 kg
Demo/Atlantis Ascent AP, saved after 200 s, seen 100 s later:
  ships: 9 and 9
  difference: 3.33e-2 m, 5.78e-4 m/s
  propellant: 406230.6 and 406230.7 kg
```

For the glider at the Space Station the difference is zero. Not a small number, but zero: every
digit is the same. Our files contain numbers with as many digits as it takes to get exactly the same
number back. In Rust, this is what `{}` prints for an `f64`.

The shuttle is a harder case. When we first ran this program, the shuttle that was saved after 200
seconds was 2.3 kilometers away from its twin a hundred seconds later, and 25 meters per second
slower or faster. Nothing had failed, and no test was red. One number was missing in the file. The
main engines can turn, and the autopilot holds them where the thrust goes through the center of mass
(Chapter 5). The file did not say where that was. So after loading, the engines stood in their
middle, pushed beside the center of mass, and the autopilot needed some time to calm the ship down.

The original has the same gap. We added a line `GIMBAL` to the scenario, and now the difference is
three centimeters.

After 60 seconds, almost ten meters remain. At this time the boosters burn, and their steering is
rough: the nozzles go back and forth between two angles. Both shuttles do this, but not at the same
moments. A number that is rounded once somewhere is enough for that. (On our Linux machine, the same
program says 28 meters.)

Remember this test. It needs no idea of what might be wrong. It finds everything that belongs to the
state of the world and is not in the file.

## A stick

A pilot with a joystick wants to use it. Every system has another way to ask for it, and the crate
`gilrs` knows all three. What arrives is a list of axes with names and values between −1 and 1.
Which one is which? For the usual names we know it, and for all others the page with the settings
shows the values as they move, with a choice beside each.

A stick that nobody touches is never exactly in the middle. If the program obeyed, the ship would
turn slowly all the time. So the first part of the way does nothing. It is called the *dead zone*,
and in the original it is a quarter of the way.

The obvious solution is to ignore small values. But then the stick has a jump. At 24 percent nothing
happens, and at 26 percent the thrusters fire with a quarter of their force. Small corrections, for
which one buys a stick, would be impossible. So the rest of the way is stretched, and begins at
zero:

$$
e = \frac{\lvert x\rvert - z}{1 - z}
$$

Here $x$ is the way of the stick, $z$ the dead zone, and $e$ the effect. At the end of the way both
are 1. With $z = 0.25$, the thrusters fire with one percent of their force at 26 percent of the way.

![The effect of a stick. If small values are only cut off, the effect jumps from nothing to a quarter. With a proper dead zone it begins at zero.](../images/ch06-dead-zone.svg)

```rust
/// The way of a stick without its middle, from -1 to 1. A stick that nobody touches is
/// never exactly in the middle, so a part of the way does nothing. Behind it the effect
/// begins at zero. C++: `DIPROP_DEADZONE`, which does the same in DirectX.
pub fn without_middle(value: f64, dead_zone: f64) -> f64 {
    // If everything is the middle, nothing is left of the way.
    let way = if dead_zone < 1.0 {
        (value.abs() - dead_zone) / (1.0 - dead_zone)
    } else {
        0.0
    };
    way.clamp(0.0, 1.0).copysign(value)
}
```

The lever for the engines has a different problem. It has no middle, and it stays where somebody
left it. If it stood at 80 percent from the last flight, a new flight would begin with 80 percent
thrust, while docked to a station. So it does nothing until somebody has moved it by eight percent
of its way:

```rust
/// Remembers where the lever for the engines was. It speaks only when somebody moves it, so
/// that the keys can change the engines, too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThrottleLever {
    /// Its last place. C++: `Orbiter::plZ4`.
    place: Option<f64>,
    /// Whether nobody has touched it yet. C++: `Orbiter::ignorefirst`.
    waits: bool,
}

impl ThrottleLever {
    /// A lever at the beginning of a flight. If it `waits`, the engines stay as they
    /// are until somebody has moved it.
    pub fn new(waits: bool) -> Self {
        Self { place: None, waits }
    }

    /// The new level of the engines, or none if they stay as they are.
    pub fn follow(&mut self, now: f64) -> Option<f64> {
        /// It counts as moved after so much of its way. C++: 10 of 125.
        const MOVED: f64 = 0.08;
        /// Smaller differences are noise. C++: 1 of 125.
        const NOISE: f64 = 0.008;
        let Some(place) = self.place else {
            self.place = Some(now);
            return (!self.waits).then_some(now);
        };
        let way = (now - place).abs();
        if way < if self.waits { MOVED } else { NOISE } {
            return None;
        }
        *self = Self {
            place: Some(now),
            waits: false,
        };
        Some(now)
    }
}
```

After that it speaks only when it moves. This leaves room for the keys. Whoever closes the engines
with a key does not have to argue with a lever that says something else.

We wrote and tested this part without a real joystick. The tests give the program the values that a
device would send. If yours behaves in a strange way, look at the names of its axes on the page with
the settings, and tell us.

## Without a window

The original can fly without graphics, and with this and an end, every scenario becomes a test. With
our architecture there is little to do. `orbiter-sim` never knew that there was a window:

```rust
/// Flies until a limit is reached.
// DIVERGES: the original waits for the clock on the wall if the steps have no fixed length.
// Here they have one, and nobody waits.
pub(crate) fn fly(
    world: &mut World,
    loaded: Loaded,
    start: &Start,
    limits: &Limits,
) -> Result<(), Box<dyn Error>> {
    /// As on a screen with 60 pictures per second.
    const STEP: f64 = 1.0 / 60.0;
    let has_end = [limits.time, limits.real_time].iter().any(Option::is_some);
    if !has_end && limits.frames.is_none() {
        return Err(
            "a flight without a window needs an end, such as `--max-time`".into(),
        );
    }
    session::begin(world, loaded, now());
    if let Some(script) = &start.script {
        scripts::run(world, script);
    }
    for complaint in &world.resource::<Complaints>().0 {
        eprintln!("{complaint}");
    }
    if let Some(warp) = start.warp {
        world.resource_mut::<Clock>().set_warp(warp, 0.0);
    }
    let step = limits.step.unwrap_or(STEP);
    let mut gauge = Gauge::new(usize::MAX);
    let began = Instant::now();
    let mut frames = 0;
    let time = loop {
        let time = world.resource::<Clock>().now();
        if limits.are_reached(time, began.elapsed().as_secs_f64(), frames) {
            break time;
        }
        let begin = Instant::now();
        advance_frame(world, step);
        gauge.note(Part::Simulation, begin.elapsed().as_secs_f64());
        listen(world);
        gauge.note(Part::Frame, begin.elapsed().as_secs_f64());
        frames += 1;
    };
    let date = Date::from_mjd(tt_to_utc(world.resource::<Clock>().date()));
    println!("{date} UT: {time:.1} seconds in {frames} steps");
    if limits.times {
        println!("{gauge}");
    }
    if let Some(path) = &limits.save {
        logbook::save(world, path, "Saved at the end of a flight.")?;
    }
    Ok(())
}
```

`--headless` flies as fast as the computer can. A flight without an end would run forever, so the
program asks for one.

> [!NOTE]
> **Different from the original.** One window has several states, and the original opens a second
> one. Without the files of the original our Launchpad opens and explains it. Quicksaves have
> numbers that continue after a new start; the original begins at 1 again and overwrites older
> files. Without a window we fly as fast as we can, while the original waits for the clock on the
> wall unless its steps have a fixed length. Options never come into the file with the settings. The
> axes of a joystick can be assigned freely. A saved shuttle remembers where its engines point.

## In Orbiter

| Here | There |
|---|---|
| `session.rs`, `stage.rs` | `Orbiter::CreateRenderWindow`, `CloseSession` in `Orbiter.cpp` |
| `launchpad.rs`, `pages.rs` | `Launchpad.cpp`, `TabScenario.cpp`, `OptionsPages.cpp` |
| `settings.rs` | `Config.cpp` |
| `options.rs` | `cmdline.cpp` |
| `description.rs` | `Html2Text` in `TabScenario.cpp` |
| `stick.rs` | `UserJoyInput_OnRunning` in `Orbiter.cpp`, `DInput.cpp` |

The Launchpad of the original is made of Windows dialogs, with one class for each tab. We could port
what it does, but none of its code.

## At work

Without options the program opens the Launchpad:

```sh
cargo run --release
```

Type a part of a name, and press `Enter` to fly. `Ctrl`+`Q` ends the flight and brings you back, and
the flight that you left is the first in the list. An option about a flight skips the Launchpad:

```sh
cargo run --release -- --scenario "Delta-glider/Docked at ISS"
```

And this flies for ten minutes in a few seconds, and writes the end into a file:

```sh
cargo run --release -- --headless --scenario "Delta-glider/Docked at ISS" \
    --max-time 600 --save later.scn
```

```text
Wed Mar 14 00:50:41 2001 UT: 600.0 seconds in 36001 steps
```

Why not 36,000? A sixtieth of a second is no round number for a computer. After 36,000 steps their
sum is 599.9999999998, and this is not yet ten minutes.

## How we know

- `twenty_flights_leave_nothing_behind` flies the whole program from the Launchpad into a flight and
  back, and `the_same_flight_twenty_times` compares the ships to the last digit.
- The tests of the pages press buttons, type words and open folders.
- `options_do_not_come_into_the_file` checks what is written, and that a broken file is not touched.
- `every_scenario_survives_being_saved` reads all scenarios of the original, saves each and reads it
  again.
- The dead zone and the lever have the numbers of the original in their tests.

## What it leaves out

- The Launchpad has no page for modules. Chapter 10 decides what a module is here.
- The original keeps a picture of the last moment of a flight and shows it beside the description.
- Some descriptions of the original are pages in help files of Windows. We show the plain text.
- During a flight without a window, the original accepts commands in the terminal.
- A button on the stick can make it a rudder in the original.

## Summary

- States say what the program does. `OfFlight` says what belongs to a flight, and one function
  removes it. Counting shows whether anything was forgotten.
- Tasks read files in the background. Errors go back to the Launchpad, with the name of the file and
  the line.
- The program looks for files in a fixed order, and writes only where the system expects it.
- Only settings that somebody has changed are stored. Options of the command line are not.
- A saved flight is complete if it goes on as if nobody had interrupted it. This test found a number
  that the original forgets, too.
- A dead zone has to begin at zero, and a lever has to wait until it is touched.

## Exercises

1. **Half a stick.** The dead zone is a quarter of the way. How far do you have to push the stick
   for half of the effect? Then look at a stick that is pushed to 0.3 in both directions at once.
   How far from the middle is it, and what do two separate dead zones make of it? Write a dead zone
   that is round.
   *Hint:* $\sqrt{0.3^2 + 0.3^2}$. Keep the direction, and change only the length.
2. **Four digits.** The original writes velocities with four digits after the point, in meters per
   second. How large can the error be, and how far away is the ship after one day in orbit because
   of it?
   *Hint:* Volume 2, Chapter 13: a ship that is lower by $\Delta a$ gains $3\pi\thinspace \Delta a$ per
   revolution. A change of the speed along the orbit by $\delta v$ changes $a$ by $2a\thinspace \delta v/v$.
3. **Who wins?** The file says `damage = false`. Somebody starts the program with `--damage`, and
   switches damage off on the Launchpad. What is in the file afterward? What if the file said
   `true`, the option `--set rules.damage=false`, and somebody switches it on?
   *Hint:* `updated` compares with the start, not with the file.
4. **The culprit.** The test with twenty flights says that there is one entity too much. It does not
   say which. Write a function that gives the names of everything that a flight has left behind.
   *Hint:* two sets of entities, and `Name`.
5. **Only the last three.** Let the program save the flight every ten minutes, but keep only the
   last three files of every flight. Which files can go?
   *Hint:* sort by the name of the flight and by the number, not by the text of the number.
6. **Typing errors.** Somebody types `dokced at iss` into the search field and finds nothing. How
   many letters are different from the right name? Write a search that forgives a few of them.
   *Hint:* the *edit distance*. The distance between two words follows from those between the words
   without their last letters.
