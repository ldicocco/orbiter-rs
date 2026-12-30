# Chapter 9 · Sound

Space is silent, and films have been wrong about it for decades. A simulator that is right about
gravity should be right here, too. But a cockpit is not silent. Fans hum, relays click, and the
engine behind the wall is loud, because its noise comes through the *ship*. Sound tells a pilot more
than one would think. You notice that the wheels are down without looking.

Outside, sound has a property that most games forget: it is slow. Whoever watches a launch from five
kilometers sees the fire first and hears it a quarter of a minute later. And an aircraft that flies
faster than its own noise is silent until it has passed.

**In this chapter you will learn:**

- how to listen to ships that do not know that anybody listens
- how sound fades with the distance and with the air, and what a decibel is
- how to let sound travel, and why a sonic boom then needs only one line
- how to make an engine, a wind and a door out of random numbers
- how a mixer works, and why a sound must never begin at once
- which things in a cabin follow the clock on the wall, and not that of the simulation

## Nobody has to report

One could let the landing gear play its sound. Then the gear would depend on loudspeakers, and with
it every test of a landing. In our simulator the ships know nothing about sound. A system looks at
each ship after each step, and writes down what there is to hear:

```rust
/// What a ship sounds like at the moment: everything that lasts, with its volume at the
/// ship from 0 to 1.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Noises {
    /// The sounds. None of them is there twice.
    pub lasting: Vec<(Sound, f64)>,
    /// The distance to the port to which the pilot has tuned a receiver, in meters.
    pub to_port: Option<f64>,
}

/// Something that happens once, and that one can hear.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Noise {
    /// The ship.
    pub ship: Entity,
    /// What it is.
    pub sound: Sound,
    /// How loud it is at the ship, from 0 to 1.
    pub volume: f64,
}

/// Listens to the ships. It is not a part of [`SimulationPlugin`](crate::SimulationPlugin):
/// without it, everything flies as with it.
pub struct NoisePlugin;

impl Plugin for NoisePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Recordings>()
            .init_resource::<Memory>()
            .add_message::<Noise>()
            .add_systems(
                SimStep,
                listen
                    .after(StepPhase::Publish)
                    .after(catch)
                    .after(follow)
                    .after(collide)
                    .after(tell)
                    .before(Moment::Watch),
            )
            .add_systems(EndFlight, |mut memory: ResMut<Memory>| {
                *memory = Memory::default();
            });
    }
}
```

There are two kinds of sounds. An engine *lasts*. It has a volume now, and will have another one
after the next step, so it is a component. A bang *happens*. It is a message, which whoever is
interested reads once.

The recorder of the last chapter has found out what happens by comparing the world before and after
a step, and this listener does the same. It has a small memory for every ship:

```rust
/// Listens to a ship after a step.
fn listen(&mut self, now: f64, sight: Sight, heard: &mut Heard) {
    engines(&sight, heard);
    self.small_thrusters(&sight, heard);
    self.switches(&sight, heard);
    self.doors(&sight, heard);
    air(&sight, heard);
    let age = now - self.since;
    self.wheels.listen(age, &sight, &self.before, heard);
    self.altitude(now, &sight, heard);
    self.ports(now, &sight, heard);
    self.mach(&sight, heard);
    heard.noises.to_port = sight.to_port.filter(|_| !sight.is_docked);
    self.before = sight;
}
```

A `Sight` is everything about a ship that matters here: the levels of its engines, how far its doors
are open, its altitude, its speed and so on. Each of the functions compares the new one with the one
`before`. For a door that is all there is to do:

```rust
/// C++: `AnimationSoundPreStep`.
fn doors(&mut self, sight: &Sight, heard: &mut Heard) {
    for ((door, now), (_, before)) in sight.doors.iter().zip(&self.before.doors) {
        let Sound::Door(device, _) = *door else {
            continue;
        };
        match Swing::between(*before, *now) {
            Some(Swing::Moving) => heard.lasts(*door, 1.0),
            Some(swing) => heard.once(Sound::Door(device, swing)),
            None => {}
        }
    }
}
```

A door that leaves its closed state begins with one sound, moves with another one that lasts, and
ends with a third. The engines are even simpler. Their volume follows their level, but it does not
begin at zero, because a rocket engine at ten percent is still a rocket engine:

```rust
/// C++: `EngineDefaultSoundPreStep`, `CustomEnginesDefaultSoundPreStep`.
fn engines(sight: &Sight, heard: &mut Heard) {
    /// The engines, and their volumes at the lowest and the highest level.
    const ENGINES: [(Group, Sound, [f64; 2]); 4] = [
        (Group::Main, Sound::MainEngines, [0.2, 1.0]),
        (Group::Retro, Sound::RetroEngines, [0.1, 0.6]),
        (Group::Hover, Sound::HoverEngines, [0.2, 1.0]),
        (Group::Ramjet, Sound::Ramjets, [0.4, 1.0]),
    ];
    for (group, sound, volumes) in ENGINES {
        let level = sight.level(group);
        if level > 0.0 {
            heard.lasts(sound, swell(volumes, level));
        }
    }
}

/// C++: `FlightWindAndPlasmaSoundPreStep`, `LandedWindDefaultSoundPreStep`.
fn air(sight: &Sight, heard: &mut Heard) {
    /// At this pressure the wind is as loud as it can be, in pascals.
    const FULL: f64 = 40e3;
    let wind = swell([0.0, 1.0], sight.wind / FULL);
    let plasma = plasma(sight.pressure, sight.temperature, sight.speed);
    let plasma = swell([0.0, 1.0], plasma);
    // The wind makes room for the plasma.
    heard.lasts(Sound::Wind, wind.min(1.0 - plasma));
    heard.lasts(Sound::Plasma, plasma);
    if sight.touches && sight.pressure > 0.0 {
        heard.lasts(Sound::LandedWind, 1.0);
    }
}
```

The rest is a list of rules like those of a referee. The wheels scream if they meet the runway with
more than 45 m/s. Somebody says "one hundred knots" when the ship passes this speed. An altitude is
announced on the way down, but not on the way up. `ch09_callouts` plays one of the original's films
and prints what there is to hear. (It needs the maps of an installation: without them the ground of
Florida is some meters too low, and the wheels do not touch it.) A Space Shuttle comes home:

```text
  0.0 s  Wind begins
 72.8 s  Subsonic
 83.9 s  Altitude(5000)
 94.8 s  Altitude(4000)
106.4 s  Altitude(3000)
118.8 s  Altitude(2000)
126.0 s  ClearedToLand
134.3 s  Altitude(1000)
136.2 s  Altitude(900)
138.2 s  Altitude(800)
140.2 s  Altitude(700)
142.4 s  Altitude(600)
143.4 s  Door(Speedbrake, Opening)
143.4 s  Door(Speedbrake, Moving) begins
144.7 s  Altitude(500)
147.3 s  Altitude(400)
148.3 s  Door(Speedbrake, Moving) ends
148.3 s  Door(Speedbrake, Open)
150.4 s  Altitude(300)
151.2 s  GearIsUp
155.2 s  GearIsUp
156.7 s  Door(Gear, Opening)
156.8 s  Door(Gear, Moving) begins
159.4 s  GearIsUp
160.0 s  Door(Gear, Moving) ends
160.0 s  Door(Gear, Open)
160.1 s  Altitude(75)
161.6 s  Altitude(50)
163.1 s  Altitude(30)
164.5 s  Altitude(15)
165.6 s  Altitude(7)
166.7 s  Altitude(2)
167.2 s  LandedWind begins
167.2 s  Chirp
167.2 s  Touchdown
167.2 s  Tires begins
195.0 s  HundredKnots
201.2 s  Wind ends
217.1 s  Tires ends
217.3 s  WheelStop
```

Nobody has drawn a picture, and yet one can follow the flight. This is a fine way to test the rules:
if the wheels touched the ground twice, or a door closed that was never open, one would see it in
this list.

## Two ways to the ear

A sound needs something that carries it. Outside of the ship it is the air, and inside it is the
hull.

![From an event to the loudspeaker. Outside of the ship, the volume depends on the distance and on the air. Inside, neither matters.](../images/ch09-sources.svg)

So each sound has a *reach*, which says who can hear it at all:

```rust
/// Who can hear a sound. C++: `XRSound::PlaybackType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reach {
    /// Only the people in the cabin. C++: `InternalOnly`.
    Cabin,
    /// The pilot, wherever the camera is. C++: `Radio`.
    Radio,
    /// Everybody, and at up to 125 meters it is as loud as it can be. C++: `BothViewFar`.
    Far,
    /// The same with 50 meters. C++: `BothViewMedium`.
    Medium,
    /// The same with 20 meters. C++: `BothViewClose`.
    Close,
    /// Only people outside. C++: `Wind`.
    Wind,
}

impl Reach {
    /// The distance up to which a sound is as loud as it can be, in meters.
    pub fn full(self) -> Option<f64> {
        match self {
            Self::Far => Some(125.0),
            Self::Medium => Some(50.0),
            Self::Close => Some(20.0),
            Self::Cabin | Self::Radio | Self::Wind => None,
        }
    }
}

impl Sound {
    /// Who can hear it, unless a file says something else about a door.
    pub fn reach(self) -> Reach {
        use Sound::*;
        match self {
            MainEngines | RetroEngines | HoverEngines | Ramjets | Wind | Plasma
            | Crash | Crunch | Boom => Reach::Far,
            SmallThrusters | Chirp => Reach::Medium,
            Tires | Brakes | Door(..) | Valve(..) => Reach::Close,
            Fans | Click(_) | AutopilotOn | AutopilotOff | Docking | Undocking
            | Radar | Ambience => Reach::Cabin,
            LandedWind => Reach::Wind,
            _ => Reach::Radio,
        }
    }
}
```

The engine can be heard from far away. The click of a switch stays in the cabin. A voice on the
radio is with the pilot, wherever the camera is. Then the only question is where the ear is:

```rust
/// Where the ear is, seen from a ship.
#[derive(Clone, Copy, Debug)]
struct Position {
    is_in_cabin: bool,
    /// Whether it is in this ship, or in one that is docked to it.
    is_joined: bool,
    has_focus: bool,
}

/// How a sound comes to the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Path {
    /// Through the ship or a wire, at once and without a loss.
    Hull,
    /// Through the air. Up to so many meters nothing gets lost.
    Air(f64),
    /// Not at all.
    Nothing,
}

impl Position {
    fn path(self, reach: Reach) -> Path {
        let hull_if = |is_heard| if is_heard { Path::Hull } else { Path::Nothing };
        match (reach, reach.full()) {
            (_, Some(_)) if self.is_joined => Path::Hull,
            (_, Some(full)) => Path::Air(full),
            (Reach::Cabin, _) => hull_if(self.is_in_cabin),
            (Reach::Wind, _) => hull_if(self.has_focus && !self.is_in_cabin),
            // A radio is with the pilot, wherever the camera is.
            _ => hull_if(self.has_focus),
        }
    }
}
```

> [!NOTE]
> **Different from the original.** If two ships are docked, the engine of one shakes the other. In
> the original, a pilot hears the engines of the partner as if they were outside, and in space that
> means not at all. Here the hull carries them.

## Loudness

The energy of a sound spreads over a growing sphere. The area of this sphere grows with $d^2$, so
the energy that arrives in each second at each square meter, the *intensity*, falls with $1/d^2$.
What a loudspeaker makes and an ear feels is the *pressure* of the wave. The intensity is
proportional to its square, so the pressure falls with $1/d$.

Ears are used to very large differences. The loudest sounds that we can bear have more than a
million times the pressure of the faintest ones. So one takes a logarithm:

$$
L = L_0 - 20\thinspace \log_{10}\frac{d}{d_0}.
$$

The unit is the *decibel*. At twice the distance a sound has lost six of them, and at ten times the
distance 20.

![Volume over distance for the three kinds of sounds that are heard outside. They are as loud as they can be up to 20, 50 and 125 meters. The solid curves are those of nature, and the dashed ones those of the original. A curve ends where the program stops to play the sound.](../images/ch09-fading.svg)

The original multiplies the volume by $(d_0/d)^2$. Its audio library takes this number as a factor
for the pressure, so a sound loses twelve decibels at twice the distance, and an engine ends at 625
meters. It may well be on purpose. A world where one hears every engine twelve kilometers away can
be tiring. So we have both:

```rust
/// How the loudness falls with the distance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Fading {
    /// With the distance, by six decibels when it doubles.
    // DIVERGES: the original has only the other one.
    #[default]
    Nature,
    /// With the square of the distance, by twelve. C++: `FadeVolumeForDistanceAndPressure`.
    Square,
}

impl Fading {
    /// The part of the full volume that is left at a distance, if the sound is at its
    /// loudest up to `full`. What nobody would notice any more is silence.
    pub fn at(self, distance: f64, full: f64) -> f64 {
        let ratio = (full / distance.max(full)).min(1.0);
        let (volume, least) = match self {
            Self::Nature => (ratio, 0.01),
            Self::Square => (ratio * ratio, 0.04),
        };
        if volume < least { 0.0 } else { volume }
    }

    /// The distance from which on nobody hears anything.
    pub fn end(self, full: f64) -> f64 {
        match self {
            Self::Nature => full / 0.01,
            Self::Square => full / 0.04_f64.sqrt(),
        }
    }
}

/// The part of the volume that the air carries, for its pressure in pascals. From a
/// tenth of the pressure at sea level on, it carries everything.
/// C++: `FadeVolumeForPressure`.
pub fn carried(pressure: f64) -> f64 {
    const AT_SEA_LEVEL: f64 = 101_325.0;
    (pressure / (AT_SEA_LEVEL / 10.0)).clamp(0.0, 1.0)
}

/// The volume of something that has a level from 0 to 1, between those of its lowest
/// and its highest level. C++: `XRSoundEngine::ComputeVariableVolume`.
pub fn swell([low, high]: [f64; 2], level: f64) -> f64 {
    let volume = low + (high - low) * level.clamp(0.0, 1.0);
    if volume < 0.02 { 0.0 } else { volume }
}

/// How loud a sonic boom is at a distance from the ship. Its pressure falls more slowly
/// than that of other sounds, because it leaves the ship as a cone and not as a ball.
pub fn boom(distance: f64) -> f64 {
    /// Up to here it is as loud as it can be, in meters.
    const FULL: f64 = 2000.0;
    (FULL / distance.max(FULL)).powf(0.75)
}

/// A factor of the volume in decibels.
pub fn decibels(volume: f64) -> f64 {
    20.0 * volume.log10()
}
```

> [!NOTE]
> **Different from the original.** Here sounds fade as in nature. The setting `sound.fading` brings
> the other law back.

Then comes the air. `carried` takes over the original's rule: the volume falls with the pressure as
soon as this is less than a tenth of that at sea level. On the Earth that begins at an altitude of
about 16 kilometers, and at 60 hardly anything is left. The same line makes the Moon silent and Mars
quiet.

## Sound is slow

In the original one hears everything at once. We do not have to know much to do better. At every
moment, the ship sends out what it sounds like, like a puff of smoke. The puff does not follow the
ship. It stays where it was sent and grows as a ball with the speed of sound:

```rust
/// What a ship sends out at one moment. It spreads as a ball around the place where the
/// ship was, and does not follow it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff<T> {
    /// When it left the ship, in seconds.
    pub time: f64,
    /// Where the ship was, in axes in which the air rests.
    pub position: DVec3,
    /// How fast the ship was, in the same axes.
    pub velocity: DVec3,
    /// How fast the sound travels, in m/s.
    pub speed: f64,
    /// What there is to hear.
    pub content: T,
}

/// The puffs of a ship that have not been heard yet, the oldest one first.
#[derive(Clone, Debug, PartialEq)]
pub struct Trail<T> {
    puffs: VecDeque<Puff<T>>,
}

/// The puff that somebody hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrival<'a, T> {
    /// What it was.
    pub puff: &'a Puff<T>,
    /// How far away the ship was when it sent it, in meters.
    pub distance: f64,
    /// By how much its pitch is higher or lower.
    pub pitch: f64,
    /// Whether the ship has overtaken its own sound, and everything arrives at once.
    pub is_boom: bool,
}
```

Has this ball reached the ear? That is one comparison:

```rust
impl<T> Puff<T> {
    /// The same puff with something else in it.
    pub fn with<U>(self, content: U) -> Puff<U> {
        let Self {
            time,
            position,
            velocity,
            speed,
            ..
        } = self;
        Puff {
            time,
            position,
            velocity,
            speed,
            content,
        }
    }

    /// Whether it has reached a place.
    pub fn has_arrived(&self, now: f64, place: DVec3) -> bool {
        self.position.distance(place) <= (now - self.time) * self.speed
    }

    /// What somebody hears of it who moves with a velocity.
    pub fn heard_at(&self, place: DVec3, velocity: DVec3) -> Arrival<'_, T> {
        let way = place - self.position;
        Arrival {
            puff: self,
            distance: way.length(),
            pitch: pitch(way, self.velocity, velocity, self.speed),
            is_boom: false,
        }
    }
}
```

"In axes in which the air rests" is important. The air turns with the Earth, in Florida with more
than 400 m/s. In axes that do not turn, a shuttle on its pad would be faster than sound. So before
anything else, the places of the ship and the ear are turned back by the rotation of the planet.

The puffs of a ship form a *trail*. What does somebody hear now? The newest puff that has arrived:

```rust
impl<T> Trail<T> {
    /// After this time a sound that nobody has heard is forgotten, in seconds. It has come
    /// about 40 kilometers far.
    pub const LONGEST: f64 = 120.0;
    /// Between two puffs there is at least so much time.
    const SHORTEST: f64 = 0.01;

    /// Sends a puff.
    pub fn send(&mut self, puff: Puff<T>) {
        if let Some(last) = self.puffs.back()
            && puff.time < last.time + Self::SHORTEST
        {
            // Two pictures in the same moment, or somebody has set the clock back.
            if puff.time >= last.time {
                return;
            }
            self.puffs.clear();
        }
        let is_old = |old: &Puff<T>| puff.time - old.time > Self::LONGEST;
        while self.puffs.front().is_some_and(is_old) {
            self.puffs.pop_front();
        }
        self.puffs.push_back(puff);
    }

    /// What somebody hears at a time and a place, who moves with a velocity. It is the
    /// newest puff that has reached this place. Older ones will never be heard after
    /// it.
    pub fn hear(
        &mut self,
        now: f64,
        place: DVec3,
        velocity: DVec3,
    ) -> Option<Arrival<'_, T>> {
        let has_arrived = |puff: &Puff<T>| puff.has_arrived(now, place);
        let newest = self.puffs.iter().rposition(has_arrived)?;
        let was_overtaken = self.puffs.drain(..newest).any(|puff| !has_arrived(&puff));
        let puff = self.puffs.front()?;
        Some(Arrival {
            // A listener who flies along at this speed has overtaken it, too.
            is_boom: was_overtaken && velocity.length() < puff.speed,
            ..puff.heard_at(place, velocity)
        })
    }

    /// The last puff that was sent, unless it is forgotten already.
    pub fn last(&self) -> Option<&Puff<T>> {
        self.puffs.back()
    }

    /// Forgets everything, for instance because the listener is suddenly somewhere else.
    pub fn clear(&mut self) {
        self.puffs.clear();
    }
}
```

Everything older than this puff is thrown away. For sounds that last this is right, because each
puff says all there is to say about its moment. For single sounds it would be wrong. If a ship comes
nearer quickly, two puffs can arrive within one picture, and a bang in the first one would get lost.
So each bang travels alone, in a puff of its own.

`ch09_loudness` puts somebody on the ground five kilometers north of the pad, and lets a Space
Shuttle leave. For each moment it sends the volume of the engines:

```rust
let around = launch.flight.around();
let position = DVec3::from(around.place);
let velocity = (position - std::mem::replace(&mut before, position)) / STEP;
let cockpit = launch.flight.cockpit();
let earth = cockpit.center(cockpit.ship).ok_or("a planet")?;
let Envelope(atmosphere) = cockpit.world.get(earth).ok_or("some air")?;
let noises = cockpit.world.get::<Noises>(cockpit.ship);
let mut engines = noises.into_iter().flat_map(|noises| &noises.lasting);
let engines = engines.find(|(sound, _)| *sound == Sound::MainEngines);
let volume = engines.map_or(0.0, |(_, volume)| *volume);
if let Some(air) = around.air {
    trail.send(Puff {
        time: moment.time,
        position,
        velocity,
        speed: atmosphere.speed_of_sound(&air),
        content: volume * carried(air.pressure),
    });
}
```

Here is what arrives:

```text
            the shuttle now             what one hears of it
  time  altitude  distance  Mach    from   pitch   nature  original
   0 s    0.0 km    5.0 km  0.00  silence
  10 s    0.3 km    5.0 km  0.15  silence
  20 s    1.1 km    5.0 km  0.34    5.3 s   1.01 -32.0 dB  silence
  30 s    2.6 km    5.5 km  0.57   15.3 s   0.99 -32.0 dB  silence
  40 s    4.8 km    6.8 km  0.81   24.5 s   0.88 -32.3 dB  silence
  50 s    7.4 km    9.1 km  1.05   32.5 s   0.75 -33.3 dB  silence
  60 s   10.5 km   12.2 km  1.38   39.2 s   0.65 -36.1 dB  silence
  70 s   14.1 km   16.4 km  1.76   45.1 s   0.58 -38.6 dB  silence
  80 s   18.3 km   21.9 km  2.26   50.4 s   0.53 -40.0 dB  silence
  90 s   23.3 km   29.0 km  2.82   55.2 s   0.49 -41.2 dB  silence
 100 s   29.0 km   37.9 km  3.37   59.5 s   0.45 -42.3 dB  silence
 110 s   35.4 km   48.6 km  3.86   63.5 s   0.42  silence  silence
the first sound arrives after 10.7 s
```

At liftoff everything is silent. The first sound comes after 10.7 seconds. It is not 14.7, because
the main engines start four seconds before the shuttle leaves the pad. After 50 seconds the shuttle
is faster than sound, and what one hears is 17 seconds old. The engines work for eight and a half
minutes, but for our listener they end after less than two. The last thing they hear has left the
shuttle in thin air, twelve kilometers away.

And the original? Its last column is silent all the time.

## Too fast to be heard

Sound travels with 340 meters per second. A ship at Mach 2 is ahead of all the noise it has made.
The waves add up along a cone with the half angle $\mu$, where

$$
\sin\mu = \frac{1}{M}.
$$

At Mach 2 these are 30 degrees, and whoever stands outside of the cone hears nothing.

![Waves from a source that is slower than its sound, and from one that is twice as fast. The circles were sent out at equal intervals.](../images/ch09-cone.svg)

When the cone sweeps over the listener there is a bang. It does so all the time while the ship
flies, and not only when it "breaks the barrier". People along the whole path hear it, one after the
other.

What does our trail make of this? Let a ship fly one kilometer above you, and draw when you hear
what it has sent:

![When a sound arrives, over the time when it was sent. A ship passes one kilometer above the listener at the time zero. At Mach 0.5 the curve only rises. At Mach 2 it has a lowest point, and that is the boom.](../images/ch09-arrivals.svg)

For the slow ship, one sound comes after the other. For the fast one, the curve falls and then
rises. The first thing that you hear is its lowest point. It was sent when the ship came nearer with
exactly the speed of sound, 577 meters before it was above you. Near this point the curve is flat:
sounds that were sent at different times arrive together. This is the boom. Later you hear two
sounds at once, one from each half of the curve, and the one from the falling half runs backwards.

So a boom has a simple sign: *a puff arrives while an older one is still on its way*. That is the
line with `was_overtaken`. No Mach number occurs in it, no cone and no angle. The test compares the
result with the formula:

```rust
#[test]
fn a_fast_one_is_heard_when_its_cone_passes() {
    let heard = pass(680.0, -13_600.0, 40.0);
    let (time, x, sent, _, is_boom) = heard[0];
    assert!(is_boom);
    // At Mach 2 the half angle of the cone is 30 degrees, and the ship is √3 kilometers
    // ahead when it sweeps over the listener.
    assert!((x - 1732.0).abs() < 15.0, "{x} m at {time} s");
    // The first sound comes from the point where the ship flew toward the ear with
    // exactly the speed of sound: 1/√3 kilometers before the zenith. What it made
    // on the next 145 meters arrives within the same fiftieth of a second.
    let from = -13_600.0 + 680.0 * sent;
    assert!((-578.0..-577.0 + 145.0).contains(&from), "{from} m");
    assert_eq!(heard.iter().filter(|&&(.., is_boom)| is_boom).count(), 1);
}
```

The boom fades more slowly than other sounds. Its energy does not spread over a sphere but along a
cone, and far away its pressure falls with $d^{-3/4}$. In `ch09_boom` somebody waits at the end of
the runway for the shuttle from above:

```text
the boom arrives          140.6 s    0.7 km high    7.0 km away  Mach 0.55
it has left the shuttle    59.4 s    7.7 km high   25.1 km away  Mach 1.14
  and is as loud as -16.5 dB
it is slower than sound    72.8 s    6.1 km high   22.0 km away  Mach 1.00
it stands                 234.7 s    0.0 km high    0.0 km away  Mach 0.00
```

The boom needs 81 seconds for its way. When it arrives, the shuttle has long been slower than sound,
and is about to land. People in Florida knew this well: first two bangs out of an empty sky, and
then, after a while, a glider.

> [!NOTE]
> **Different from the original.** There one hears the boom in the moment in which the ship passes
> Mach 1, also in the cockpit. But the crew of a fast aircraft never hears its own boom, because
> they are always ahead of it. With the setting `sound.takes-time = false`, the bang of the original
> comes back.

## Higher and lower

An ambulance that comes nearer sounds higher than one that goes away. This is the *Doppler effect*.
The source runs after its own waves, so they are closer together. If $v_s$ is the velocity of the
ship along the way to the ear and $v_e$ that of the ear in the same direction, the pitch changes by

$$
\frac{f'}{f} = \frac{c - v_e}{c - v_s}.
$$

```rust
/// By how much a pitch changes on the way from a ship to a listener, if both move.
pub fn pitch(way: DVec3, ship: DVec3, listener: DVec3, speed: f64) -> f64 {
    /// Nobody can hear more than two octaves of it, and the loudspeaker should survive.
    const LIMITS: [f64; 2] = [0.25, 4.0];
    let along = way.normalize_or_zero();
    let [ship, listener] = [ship, listener].map(|velocity| velocity.dot(along));
    let gap = speed - ship;
    let [low, high] = LIMITS;
    if gap <= 0.0 {
        // The ship is faster than its sound. The film would run backwards.
        return high;
    }
    ((speed - listener) / gap).clamp(low, high)
}
```

At $v_s = c$ the formula divides by zero, and beyond it the result is negative. That is the falling
half of the curve above, the film that runs backwards. We limit the pitch to two octaves in both
directions.

To change the pitch of a recording, one plays it faster or slower. In the table of the launch the
shuttle ends at 0.42. Its thunder is then more than an octave lower than on the pad, and takes more
than twice as long. A camera that flies beside a ship hears the true pitch, because there
$v_e = v_s$.

## Where sounds come from

The original has had sound of its own only since a few years. For two decades it had to come from
add-ons. The last one, *XRSound* by Douglas Beachy, became a part of the original's repository,
under the MIT license. It has 461 files: motors, thumps, a wind, voices that say numbers, and people
who talk to a shuttle on the radio. One of them says for each sound which file it is, and another
one for each class of ships what is different there:

```rust
/// Where the recording of a sound is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record {
    /// In this file.
    File(String),
    /// In a file of this folder that has this name before its ending.
    Named(String, String),
    /// In any file of this folder.
    Any(String),
}

/// The recordings for the ships of one class. C++: `XRSoundConfigFileParser`.
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    /// The files by the names of the sounds. An empty one means silence.
    files: BTreeMap<String, String>,
    /// The files of the doors.
    doors: BTreeMap<Device, BTreeMap<String, String>>,
    /// Below this altitude the voice warns about the wheels, in meters.
    pub gear_warning: f64,
    /// The shortest and the longest time between two noises of the cabin, in seconds.
    pub ambience: [f64; 2],
    /// When one hears people on the radio.
    pub chatter: Chatter,
    /// When there is music.
    pub music: Music,
}
```

These files are 210 megabytes, so our repository does not contain them.
`python3 tools/upstream.py sounds` gets them. But what does somebody hear who does not have them? A
simulator that is silent until one has downloaded something is a pity, and most of the sounds are
not hard to make. A wind is nothing but noise: random numbers, one after the other, 22,050 in each
second. Such a *hiss* has all pitches at once. If each sample goes only a part of the way to the
next random number, the high tones disappear:

```rust
/// So many samples are in a second of these sounds.
pub const RATE: u32 = 22_050;

/// A sound as a list of samples from −1 to 1.
type Samples = Vec<f64>;

/// So many seconds of numbers, each made from its time.
fn over(seconds: f64, wave: impl FnMut(f64) -> f64) -> Samples {
    let count = (seconds * f64::from(RATE)) as u32;
    let times = (0..count).map(|number| f64::from(number) / f64::from(RATE));
    times.map(wave).collect()
}

/// Every pitch at once, like water.
fn hiss(seconds: f64) -> Samples {
    let mut dice = Dice(1);
    over(seconds, |_| 2.0 * dice.roll() - 1.0)
}

/// What is left of a sound below a pitch: each sample goes only a part of the way to
/// the next one.
fn below(pitch: f64, samples: &[f64]) -> Samples {
    let part = 1.0 - (-TAU * pitch / f64::from(RATE)).exp();
    let mut last = 0.0;
    let follow = |&sample: &f64| {
        last += part * (sample - last);
        last
    };
    samples.iter().map(follow).collect()
}

/// What is left of it above a pitch.
fn above(pitch: f64, samples: &[f64]) -> Samples {
    let low = below(pitch, samples);
    samples
        .iter()
        .zip(low)
        .map(|(all, low)| all - low)
        .collect()
}

/// Several tones, with their pitches and their volumes.
fn tones<const N: usize>(seconds: f64, tones: [(f64, f64); N]) -> Samples {
    over(seconds, |time| {
        let tones = tones.iter();
        tones
            .map(|(pitch, volume)| volume * (TAU * pitch * time).sin())
            .sum()
    })
}

/// Two sounds at once.
fn both(one: Samples, other: Samples) -> Samples {
    one.iter()
        .zip(other)
        .map(|(one, other)| one + other)
        .collect()
}

/// A sound that is loud at the beginning and falls to a third within so many seconds.
fn fading(seconds: f64, samples: Samples) -> Samples {
    let time = |number: usize| number as f64 / f64::from(RATE);
    let samples = samples.iter().enumerate();
    samples
        .map(|(number, sample)| sample * (-time(number) / seconds).exp())
        .collect()
}
```

With a limit of 400 hertz it is a wind. With 90, it is a rocket. A motor is a few tones and a little
hiss, and a bang is a hiss that quickly gets quieter. This is our whole orchestra:

```rust
/// A sound without a recording, or `None` for a voice. The loudness of each is about
/// that of the recording.
pub fn homemade(sound: Sound) -> Option<Vec<f32>> {
    use Sound::*;
    // A rocket is a hiss without its high tones: the nearer, the more thunder.
    let rocket = || both(below(90.0, &hiss(4.0)), below(9.0, &hiss(4.0)));
    let (samples, loudness) = match sound {
        MainEngines | RetroEngines | HoverEngines => (endless(rocket()), 0.4),
        Ramjets => {
            let whine = tones(4.0, [(610.0, 0.03), (1230.0, 0.02)]);
            (endless(both(below(300.0, &hiss(4.0)), whine)), 0.2)
        }
        SmallThrusters => (endless(above(500.0, &hiss(2.0))), 0.06),
        Wind => (endless(below(400.0, &below(400.0, &hiss(6.0)))), 0.11),
        LandedWind => (endless(below(700.0, &hiss(6.0))), 0.012),
        Plasma => (endless(below(120.0, &below(300.0, &hiss(6.0)))), 0.22),
        Fans => {
            let hum = tones(4.0, [(120.0, 0.04), (240.0, 0.02), (356.0, 0.01)]);
            (endless(both(below(800.0, &hiss(4.0)), hum)), 0.02)
        }
        Tires => (endless(below(250.0, &hiss(4.0))), 0.05),
        Brakes => (endless(above(1500.0, &below(3000.0, &hiss(3.0)))), 0.03),
        Door(_, Swing::Moving) => {
            let motor = [(180.0, 0.3), (360.0, 0.2), (541.0, 0.1), (900.0, 0.05)];
            (
                endless(both(tones(3.0, motor), below(900.0, &hiss(3.0)))),
                0.05,
            )
        }
        Door(_, Swing::Open | Swing::Closed) => (thump(0.05, 90.0), 0.2),
        Docking => (thump(0.25, 55.0), 0.2),
        Undocking => (thump(0.12, 75.0), 0.15),
        Valve(_, true) => (fading(0.02, above(400.0, &hiss(0.1))), 0.12),
        Valve(_, false) => (fading(0.02, above(900.0, &hiss(0.1))), 0.08),
        Click(is_on) => {
            let pitch = if is_on { 2400.0 } else { 1700.0 };
            (fading(0.004, tones(0.05, [(pitch, 1.0)])), 0.05)
        }
        AutopilotOn => ([beep(440.0), beep(660.0)].concat(), 0.1),
        AutopilotOff => ([beep(660.0), beep(440.0)].concat(), 0.1),
        Radar => (beep(1000.0), 0.05),
        Chirp => (fading(0.1, above(1200.0, &hiss(0.4))), 0.14),
        Crash => (fading(1.5, below(500.0, &hiss(5.0))), 0.2),
        Crunch => (fading(0.4, below(900.0, &hiss(1.5))), 0.15),
        Boom => (boom(), 0.2),
        _ => return None,
    };
    Some(as_loud_as(loudness, samples))
}

/// Something heavy arrives.
fn thump(seconds: f64, pitch: f64) -> Samples {
    let length = 6.0 * seconds;
    let body = tones(length, [(pitch, 1.0), (1.6 * pitch, 0.4)]);
    fading(seconds, both(body, below(300.0, &hiss(length))))
}

/// A tone without clicks: it comes and goes within a hundredth of a second.
fn beep(pitch: f64) -> Samples {
    const LENGTH: f64 = 0.15;
    let edge = |time: f64| (time.min(LENGTH - time) / 0.01).clamp(0.0, 1.0);
    over(LENGTH, |time| edge(time) * (TAU * pitch * time).sin())
}

/// A sonic boom is a letter N: the pressure jumps up, falls below the normal one while the
/// aircraft passes, and jumps back. A long ship makes two bangs.
fn boom() -> Samples {
    const LENGTH: f64 = 0.12;
    let letter = over(1.5, |time| {
        if time < LENGTH {
            1.0 - 2.0 * time / LENGTH
        } else {
            0.0
        }
    });
    let thunder = below(60.0, &hiss(1.5));
    both(below(2000.0, &letter), fading(0.4, thunder))
}
```

A wind must blow for hours, but we make only six seconds of it. When these are over they begin
again, and there one would hear a click, because the last sample does not fit to the first one. So
the last quarter of a second is mixed into the first one:

```rust
/// Makes the end of a sound fit to its beginning. The last quarter of a second goes
/// away while it is mixed into the first one.
fn endless(mut samples: Samples) -> Samples {
    let overlap = (RATE / 4) as usize;
    let end = samples.split_off(samples.len() - overlap);
    for (number, (start, end)) in samples.iter_mut().zip(end).enumerate() {
        // These two do not add up to 1, but their squares do. Two parts of a hiss have
        // nothing in common, so it is their energies that add up.
        let (new, old) = (TAU / 4.0 * number as f64 / overlap as f64).sin_cos();
        *start = *start * new + end * old;
    }
    samples
}

/// Gives a sound the loudness that it shall have: the root of its mean square.
fn as_loud_as(loudness: f64, samples: Samples) -> Vec<f32> {
    let mean = samples.iter().map(|it| it * it).sum::<f64>() / samples.len() as f64;
    let factor = loudness / mean.sqrt();
    let louder = samples.iter().map(|sample| sample * factor);
    louder.map(|it| it.clamp(-1.0, 1.0) as f32).collect()
}
```

While one part goes away, the other one comes. Why with a sine and a cosine, and not with two
straight lines? In the middle, straight lines take half of each. Two pieces of noise have nothing in
common: sometimes both push in the same direction, sometimes against each other. On average it is
the squares that add up, $\frac14 + \frac14 = \frac12$, and the wind would be three decibels quieter
there, every six seconds. With $\sin^2 + \cos^2 = 1$ nobody notices it. Exercise 3 listens to a tone
instead.

There is no voice. A computer that says "Touchdown" is beyond a few lines of mathematics, so without
the files nobody speaks.

## Mixing

Now several sounds play at the same time, and something has to add them up 48,000 times in each
second, without ever being late. This is not a job for a system of Bevy, which runs once for each
picture. A library with a thread of its own does it. We use *Kira*. Bevy has audio, too, but Kira
can change the volume and the pitch of a running sound smoothly, stop everything at once, and mix
sounds in groups.

A group is called a *bus*. We have five: the ships, the cabin, the voice of the computer, the people
on the radio, and music. Each has a slider on the page of the settings from Chapter 6 (*What you
hear*). The bus of the cabin is closed when the camera is outside. That is all that is necessary to
silence the fans, the switches and whatever else may be in there.

Three things can go wrong in a mixer, and one hears each of them at once.

**Clicks.** A wave that begins in the middle jumps from zero to its value, and a jump contains all
pitches. So nothing begins or ends at once:

```rust
/// A sound that begins or ends at once clicks. So it needs a few milliseconds.
fn within(milliseconds: u64) -> Tween {
    Tween {
        duration: Duration::from_millis(milliseconds),
        ..default()
    }
}

/// A volume in the unit of the mixer.
fn loudness(volume: f64) -> Decibels {
    let silence = f64::from(Decibels::SILENCE.0);
    Decibels(decibels(volume).max(silence) as f32)
}
```

Fifty milliseconds are too short to notice, and long enough to hide the jump. For the same reason a
new volume is not set but reached. Here a mistake is waiting. The first version of our mixer sent
the volumes of all sliders again for every picture. Every time, Kira began a new transition of 50
milliseconds, and 20 milliseconds later came the next order. The volume came nearer and nearer to
its goal and never arrived. The fans were very quiet, but not silent. Now an order goes out only
when something has changed.

**Cut waves.** A loudspeaker has a largest position. Two engines and a wind add up to more than
that, and then the tops of the waves are cut off, which sounds like a broken radio. A *limiter*
prevents it. It watches the volume and turns it down, the more the louder it is:

```rust
/// Several engines together are louder than the loudest sound that a loudspeaker can
/// play. Then it cuts off the tops of the waves, and that sounds ugly. So whatever is
/// louder than a quarter of its limit grows only an eighth as fast. That also leaves
/// room for the voice.
fn limiter() -> CompressorBuilder {
    CompressorBuilder::new()
        .threshold(-12.0)
        .ratio(8.0)
        .attack_duration(Duration::from_millis(5))
        .release_duration(Duration::from_millis(200))
}
```

It belongs to the bus of the ships only. The voice has a bus of its own, and stays clear while the
engines thunder.

**Gaps.** Reading and unpacking a file takes longer than a picture may take. So files are read in
the background when somebody needs them for the first time. A sound that lasts begins when its file
is there. A bang may be late by half a second, and after that it is dropped, because a thump long
after the landing would be a lie. Long recordings, such as the wind, stay on the disk, and Kira
reads them while they play. In the memory a sample needs eight bytes, and the wind alone would take
more than 40 megabytes.

## The clock on the wall

If you fly ten times as fast as nature, the gear is down after a tenth of the time. Its sound ends
earlier, and that is right. But a song must not play ten times as fast, and neither should a voice.
Some things in a cabin have nothing to do with the simulation: the fans, music, people on the radio,
a creak now and then. They follow the real time:

```rust
impl Diary {
    /// What there is to hear after some seconds of real time: sounds that last, and
    /// those that begin now, with their volumes.
    fn turn(
        &mut self,
        seconds: f64,
        own: &Own,
        book: &Book,
        chance: &mut Chance,
    ) -> [Vec<(Sound, f64)>; 2] {
        self.now += seconds;
        let now = self.now;
        let mut lasting = Vec::new();
        let mut once = Vec::new();
        if own.is_in_cabin {
            lasting.push((Sound::Fans, 1.0));
        }
        let wants_music = match book.music {
            Music::Off => false,
            Music::Space => !own.is_in_air,
            Music::Outside => true,
        };
        // C++: `MusicDefaultSoundGroupPreStep`.
        if wants_music && !own.is_in_cabin && now >= 2.0 {
            lasting.push((Sound::Music, 1.0));
        }
        if now > 1.0 && !std::mem::replace(&mut self.is_welcome, true) {
            once.push((Sound::Greeting, 1.0));
        }

        // C++: `RandomDefaultSoundGroupPreStep`.
        let mut is_time = |next: &mut Option<f64>, pause| {
            let is_time = next.is_some_and(|next| now >= next);
            if is_time || next.is_none() {
                *next = Some(now + chance.between(pause));
            }
            is_time
        };
        if is_time(&mut self.ambience, book.ambience) && own.is_in_cabin {
            once.push((Sound::Ambience, 1.0));
        }
        let pause = pause(&book.chatter, own.altitude);
        if is_time(&mut self.chatter, pause) && may_talk(&book.chatter, own) {
            once.push((Sound::Chatter, book.chatter.volume));
        }

        match own.to_port.filter(|&distance| distance <= RADAR) {
            None => self.beep = None,
            Some(distance) if self.beep.is_none_or(|next| now >= next) => {
                self.beep = Some(now + swell([0.5, 4.0], distance / RADAR));
                if own.is_in_cabin {
                    once.push((Sound::Radar, 0.4));
                }
            }
            Some(_) => {}
        }
        [lasting, once]
    }
}

/// The radar beeps from this distance on, in meters. C++: `maxBeepDistance`.
const RADAR: f64 = 500.0;

/// The time between two calls. Far away from a planet it is longer.
/// C++: `ATCDefaultSoundGroupPreStep::GetMinMaxDelay`.
fn pause(chatter: &Chatter, altitude: f64) -> [f64; 2] {
    let is_far = altitude >= chatter.far;
    let factor = if is_far { chatter.patience } else { 1.0 };
    chatter.pause.map(|seconds| factor * seconds)
}

/// Whether somebody on the ground wants to talk now. C++: `ShouldPlayNow`.
fn may_talk(chatter: &Chatter, own: &Own) -> bool {
    /// Such a wind makes the air glow, in pascals. C++: `VesselXRSoundEngine::InReentry`.
    const ENTRY: f64 = 75e3;
    if own.has_landed {
        chatter.on_ground
    } else if own.wind > ENTRY {
        chatter.in_entry
    } else {
        chatter.in_air || !own.is_in_air
    }
}
```

This is the only part of our simulator that uses real chance. Everywhere else, a flight that is
repeated must be the same flight, so a dice of the simulation begins with a fixed number. Here the
number is the time at which the program has started. Nobody wants to hear the same talk on the radio
every evening. It does no harm, because nothing in the simulation listens to the radio.

If the simulation makes a pause, everything is silent, including the music.

## Sound for a video

In the last chapter the program has saved pictures for a video. The computer needed several seconds
for a second of the film, and the result ran evenly anyway, because each picture was 1/25 of a
second of the *world*. Sound makes this harder. A sound card plays 48,000 samples in a second of
real time, and it does not wait for us.

Kira does not care where its samples go. Behind it there is a *backend*, and we can write one:

```rust
/// It plays only when somebody turns it, and exactly as much as they want.
#[derive(Default)]
pub(super) struct Tape {
    /// Only one thread uses it, but Bevy cannot know that.
    renderer: Option<Mutex<Renderer>>,
    block: usize,
}

impl Tape {
    /// The number of samples in a second, for each ear.
    pub(super) const RATE: u32 = 48_000;

    /// Plays so many samples for each ear, and returns them: left, right, left, right …
    pub(super) fn turn(&mut self, count: usize) -> Vec<f32> {
        const EARS: u16 = 2;
        let mut samples = vec![0.0; count * usize::from(EARS)];
        let renderer = self.renderer.as_mut();
        if let Some(renderer) = renderer.and_then(|it| it.get_mut().ok()) {
            for block in samples.chunks_mut(self.block * usize::from(EARS)) {
                // A sound card asks for one block after the other, too. In between, orders
                // from the program get through.
                renderer.on_start_processing();
                renderer.process(block, EARS);
            }
        }
        samples
    }
}

impl Backend for Tape {
    type Settings = ();
    type Error = Infallible;

    fn setup((): (), block: usize) -> Result<(Self, u32), Infallible> {
        let tape = Self {
            renderer: None,
            block,
        };
        Ok((tape, Self::RATE))
    }

    fn start(&mut self, renderer: Renderer) -> Result<(), Infallible> {
        self.renderer = Some(Mutex::new(renderer));
        Ok(())
    }
}
```

While a video is made, this tape replaces the sound card. For each picture we turn it by 1/25 of a
second, or 1920 samples for each ear, and write them into the file `sound.wav` beside the pictures.
Then ffmpeg puts both together:

```sh
ffmpeg -framerate 25 -i %05d.png -i sound.wav -pix_fmt yuv420p flight.mp4
```

The tape has a second use. A test cannot hear, and the computers that test our code have no sound
card. With the tape, a test counts the samples:

```rust
#[test]
fn everything_at_once_does_not_cut_the_waves() {
    let mut studio = Studio::new();
    for engine in [Sound::MainEngines, Sound::HoverEngines, Sound::RetroEngines] {
        studio.lasts(engine, 1.0);
    }
    studio.lasts(Sound::Plasma, 1.0);
    studio.play(50);
    let samples = studio.play(200);
    let cut = samples.iter().filter(|sample| sample.abs() >= 1.0).count();
    assert!(cut * 1000 < samples.len(), "{cut} of {}", samples.len());
    let loudness = loud(&samples);
    assert!((0.2..0.4).contains(&loudness), "{loudness}");
}
```

## In Orbiter

| Here | There |
|---|---|
| `sound.rs` | `XRSound.h`, `XRSoundEngine.cpp` |
| `sound/book.rs` | `XRSoundConfigFileParser.cpp` |
| `noises.rs` | `SoundPreSteps.cpp`, `DefaultSoundGroupPreSteps.cpp` |
| `sound/cabin.rs` | the same two files |
| `sound/speaker.rs` | `XRSoundEngine.cpp`, and the libraries irrKlang and miniaudio |
| `sound/trail.rs`, `sound/homemade.rs`, `sound/tape.rs` | nothing |

In the original, each sound of each ship is an object with a function that is called every 0.05
seconds. It looks at the ship, decides, and starts or stops its own file. So the question *what
happens* and the question *how does it sound* are in the same function. We have separated them, and
the first half runs in tests that have neither a window nor a loudspeaker.

The original also switches off all autopilots when the time warp is higher than 100. That is a
strange task for a sound module, and we have left it there.

## At work

With the files of XRSound you hear their recordings, and without them our own sounds. To get the
files:

```sh
python3 tools/upstream.py sounds
```

They belong to other people. XRSound has the MIT license, but the song that comes with it was only
licensed to this add-on. This is another reason why they are not in our repository. The names in
`XRSound.cfg` are paths in the folder of the installation, so you can use your own recordings. The
word `none` means silence.

Try it. Start "Delta-glider/DG-S ready for takeoff" and press `F1` to see the glider from outside.
Move the camera a few hundred meters away, and push the throttle. Then take off, let the glider fly
past the camera, and listen how its pitch falls.

In the settings, "Space is silent" is on. Switch it off, and you are in the cinema.

## How we know

- `a_hop_tells_its_story` lets a glider jump, and compares what one hears with a list. There is
  neither a liftoff that never happened nor a tire that rolls in the air.
- `two_ports_catch_each_other_and_let_go` waits for a thump, and later for the voice that needs two
  thirds of a second.
- `a_slow_aircraft_is_heard_late_but_all_the_time` and `a_fast_one_is_heard_when_its_cone_passes`
  test the trail with formulas.
- `a_camera_beside_a_fast_ship_hears_it_only_from_behind` prevents false booms: a camera that flies
  along must not hear one, at any frame rate.
- `a_launch_is_heard_when_its_sound_arrives` tests the whole way with the settings of nature and
  those of the original.
- `nobody_hears_where_a_loop_begins` compares the seam of each homemade sound with the rest.
- `it_is_silent_at_the_right_time` counts samples: outside, during a pause, and with a slider at
  zero. Silence is the one thing about sound that a test can judge perfectly.

Whether a rocket *sounds* like a rocket, no test can say.

## What it leaves out

- Every engine is as loud as every other one. In nature, a Space Shuttle is far louder than a
  glider, and its thunder is felt at five kilometers.
- A sound keeps the speed that it had when it left the ship. In nature warm air near the ground is
  faster, and bends the waves up again. Exercise 4 is about booms that never arrive for this reason.
- High tones lose more in the air than low ones. This is why distant thunder rumbles. Ours only gets
  quieter.
- You hear that a ship is there, but not where. Exercise 5 changes that.
- The ground reflects nothing, and there is no echo.

## Summary

- Compare each ship before and after a step, and it need not know that somebody listens.
- What lasts is a component, and what happens is a message.
- The pressure of a sound falls with $1/d$: six decibels for each doubling of the distance.
- Sound is a puff that stays where it was sent. The newest one that has arrived is what one hears.
- A puff that arrives while an older one is still on its way is a sonic boom.
- Noise, two filters and a few tones make most sounds of a spaceship.
- Volumes are reached and never set, and orders are sent only when something changes.
- A test can hear, if the loudspeaker is a list.

## Exercises

1. **Three worlds.** A glider starts its main engines on the ground, three kilometers away from you.
   When do you hear it, and how loud is it, on the Earth, on Mars and on Venus?
   *Hint:* `MARS_2006` and `VENUS_2006` in `atmosphere.rs` know the pressure and the speed of sound.
2. **A musical question.** A ship flies past you with half the speed of sound. By which factor does
   its pitch fall? How many semitones are that? How fast must it be for exactly one octave?
   *Hint:* an octave is a factor of 2 and has 12 semitones.
3. **A tone at the seam.** Take a tone instead of a hiss, and mix two parts of it that swing
   together. How loud is it in the middle of the transition, with halves and with $\sqrt{1/2}$ of
   each? Which transition would you use for a melody?
   *Hint:* this time the pressures add up, and not their squares.
4. **A boom that never arrives.** An airliner of the future flies with Mach 1.12 at an altitude of
   11 kilometers. People on the ground hear nothing. Why? Up to which Mach number does this work at
   this altitude, and at 7.6 kilometers, where the boom of our shuttle began?
   *Hint:* a cone that touches the ground runs over it as fast as the aircraft flies. It has to be
   faster than the sound down there.
5. **Left and right.** Write a function that gives the volumes for both ears from the direction of
   the ship and the direction to the right of the camera. A ship that flies past must not get louder
   or quieter by this.
   *Hint:* the seam of the wind has the same problem.
