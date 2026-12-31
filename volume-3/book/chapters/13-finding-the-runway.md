# Chapter 13 · Finding the Runway

On September 24, 1929, James Doolittle took off from Mitchel Field near New York, flew a wide loop,
and landed again. He did it under a hood that covered his cockpit. He saw the instruments and
nothing else. A radio beacon on the ground told him where the airfield was. In the cockpit two small
reeds trembled on its signals, and when both trembled equally, he was on the right line.

You come back from orbit without engines, at 26 kilometers, two and a half times as fast as sound.
Florida is somewhere ahead, perhaps under clouds. You have one attempt, and you need three things:
the direction to the runway, the distance, and something that says whether you are too far left or
too high.

**In this chapter you will learn:**

- how to find the shortest way over a globe, and why the formula from school loses its digits
- how a simulator does radio without waves
- what the two needles of a landing system measure
- how a map shows where you will be in an hour, and when the plane of an orbit comes over the launch
  pad
- why a glider comes down seven times as steeply as an airliner
- how to spend the energy of 55 kilometers on the way to a strip of concrete

## The shortest way

Two places on a globe have the latitudes $\phi_1$ and $\phi_2$, and their longitudes differ by
$\Delta\lambda$. The shortest way between them lies in the plane through both places and the center:
it is a piece of a **great circle**. Its length is the radius times the angle $\sigma$ at the
center, and many textbooks have this formula for it:

$$
\cos\sigma = \sin\phi_1 \sin\phi_2 + \cos\phi_1 \cos\phi_2 \cos\Delta\lambda.
$$

It is right, and a program should not use it. Here is what it makes of places at known distances
north of Cape Canaveral, with the 16 digits of an `f64`:

```text
a place in the north, by the arc cosine and by the arc tangent
   1000000 m    1000000.000000 m    1000000.000000 m
      1000 m       1000.000007 m       1000.000000 m
        10 m          9.999817 m         10.000000 m
         1 m          1.000207 m          1.000000 m
       0.1 m          0.000000 m          0.100000 m
```

Ten centimeters are zero. The reason is the shape of the cosine: near zero it is flat. For two
places a meter apart, $\cos\sigma$ is $1 - 10^{-14}$, and of the difference to 1 only the first two
digits fit into the number. The arc cosine cannot bring back what is not there any more.

The cure is to ask for the sine, too. We stand at the first place, with the axes of its horizon:
east, up and north. In these axes the direction to the second place, as seen from the center, has
three parts. The two horizontal parts together are $\sin\sigma$, and the vertical one is
$\cos\sigma$. The arc tangent takes both, and near zero the sine is as sharp as it can be. The
direction to fly comes for free, because the horizontal parts are the first step of the way:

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

The way that begins in this direction does not keep it. On a great circle the course changes all the
time:

```text
the shortest way to some bases, from Cape Canaveral
                 shortest   sets out   arrives    always the same
Habana             645 km    196.1°    195.4°      645 km  195.7°
Edwards           3570 km    291.0°    270.8°     3588 km  281.3°
Kourou            3926 km    126.2°    134.6°     3930 km  131.4°
Baikonur         10969 km     24.4°    148.5°    12784 km   81.3°
Tanegashima      12648 km    330.4°    210.2°    14359 km  270.8°
```

To Baikonur you set out to the north, over Greenland, and you arrive from the northwest. A ship that
always steers the same course needs 1,800 kilometers more. To Habana, which is close, nobody would
notice the difference.

![From Cape Canaveral to Baikonur. The shortest way begins toward the north and is 1800 kilometers shorter than the one with a constant heading.](../images/ch13-great-circle.svg)

## Radio without waves

A real transmitter sends waves, and antennas of a clever shape make them different in each
direction. The receiver compares them and says: 212 degrees. We know where the station is and where
the ship is, and compute the direction. What remains of the radio is a question: does the ship hear
it?

Volume 2, Chapter 9 has the answer for ships that send to each other. The power spreads over a
sphere, so it falls with the square of the distance, and we count it in units of the weakest signal
that the receiver can use:

```rust
/// The range of a transponder, in meters. C++: `Nav_XPDR`.
pub const TRANSPONDER_RANGE: f64 = 1000e3;
/// The range of the radio beam of a port, if nobody says otherwise. C++: `Nav_IDS`.
pub const BEACON_RANGE: f64 = 20e3;
/// The range of the transmitters at landing pads and runways. C++: `Nav_VTOL`, `Nav_ILS`.
pub const GROUND_RANGE: f64 = 30e3;

/// How strong a transmitter is at a distance. From 1 on a receiver hears it.
/// C++: `Nav::FieldStrength`.
// DIVERGES: near the end of the range, between 0.9 and 1.1, the original throws dice.
pub fn strength(range: f64, distance: f64) -> f64 {
    (range / distance.max(1.0)).powi(2)
}

/// How many of the five bars on the screen are full. C++: `Instrument_Comms::UpdateDraw`.
pub fn bars(strength: f64) -> usize {
    (1..5)
        .take_while(|&bars| strength.ln() >= 2.0 * f64::from(bars))
        .count()
        + 1
}
```

On the ground there are three kinds of transmitters. A **VOR** is a beacon for everybody. It says
who it is and where it is, and most of them reach a few hundred kilometers. The name is short for *very
high frequency omnidirectional range*. A pad for vertical landings may have a transmitter, and so
may both ends of a runway. The last one is the **ILS**, the *instrument landing system*:

```rust
/// A transmitter on the ground of a body.
#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    /// What it is for.
    pub kind: Kind,
    /// Where it is, at the mean radius of the body.
    // DIVERGES: the original asks the terrain for the height of every antenna. The
    // Earth has more than three thousand of them, and all of them count as standing at
    // sea level here.
    pub place: Place,
    /// The channel on which it sends.
    pub channel: Channel,
    /// How far it can be heard, in meters.
    pub range: f64,
}

/// What a station on the ground is for.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// It says where it is, and everybody can fly there. C++: `Nav_VOR`.
    Beacon(String),
    /// It stands on a landing pad. C++: `Nav_VTOL`.
    Pad {
        /// The number of the pad.
        number: usize,
        /// The name of the base.
        base: String,
    },
    /// It stands at the beginning of a runway. C++: `Nav_ILS`.
    Runway {
        /// The course of a landing, in radians.
        course: f64,
        /// The name of the base.
        base: String,
    },
}

/// The name on the instruments. C++: `Nav::IdString`.
impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Beacon(id) => write!(f, "VOR {id}"),
            Self::Pad { number, base } => write!(f, "VTOL Pad-{number:02} {base}"),
            Self::Runway { course, base } => {
                write!(f, "ILS Rwy {:02.0} {base}", course.to_degrees() / 10.0)
            }
        }
    }
}
```

A runway has its name from its course. The one at Cape Canaveral points to 330 degrees, so from this
side it is runway 33, and from the other side, at 150 degrees, runway 15. The names on the
instruments follow from the numbers in the file, and nobody has to type them.

Most stations come from two lists. The file of a base has its own beacons, and the file of the Earth
has 3,250 of them, with real names, places and frequencies. An entity for each would be a waste,
because they only stand there and wait. So the planet gets one component with all of them, and
whoever tunes a radio looks through the list:

```rust
/// What a receiver hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Signal {
    /// Who sends.
    pub sender: Sender,
    /// How strong it is, from 1 on.
    pub strength: f64,
}

/// Who sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sender {
    /// The transponder of a ship.
    Transponder(Entity),
    /// A docking port.
    Port {
        /// The ship to which it belongs.
        ship: Entity,
        /// The port itself.
        port: Entity,
    },
    /// A station on the ground.
    Station {
        /// The body.
        body: Entity,
        /// The number of the station among all [`Stations`] of the body.
        number: usize,
    },
}

impl Sender {
    /// What the instruments call it. C++: `Nav::IdString`.
    pub fn name(self, cockpit: Cockpit) -> String {
        match self {
            Self::Transponder(ship) => format!("XPDR {}", cockpit.name(ship)),
            Self::Port { ship, port } => {
                let number = cockpit.ports(ship).position(|other| other == port);
                let number = number.map_or(0, |number| number + 1);
                format!("IDS D-{number:02} {}", cockpit.name(ship))
            }
            Self::Station { .. } => {
                let station = self.station(cockpit);
                station.map_or_else(String::new, |station| station.kind.to_string())
            }
        }
    }

    /// The station on the ground, if it is one.
    pub fn station(self, cockpit: Cockpit<'_>) -> Option<&Station> {
        let Self::Station { body, number } = self else {
            return None;
        };
        cockpit.world.get::<Stations>(body)?.0.get(number)
    }
}

impl<'w> Cockpit<'w> {
    /// The channels of the receivers in this cockpit.
    pub fn receivers(&self) -> &'w [Channel] {
        let receivers = self.world.get::<Receivers>(self.ship);
        receivers.map_or(&[], |receivers| &receivers.0)
    }

    /// What the cockpit hears on a channel: the strongest of all transmitters.
    /// C++: `Vessel::UpdateReceiverStatus`.
    // DIVERGES: the original looks for transmitters every few seconds.
    pub fn signal(self, channel: Channel) -> Option<Signal> {
        let ships = self.ships().into_iter();
        let ships = ships.flat_map(|ship| self.heard_from(ship, channel));
        let signals = ships.chain(self.heard_from_below(channel));
        signals
            .filter(|signal| signal.strength >= 1.0)
            .max_by(|one, other| one.strength.total_cmp(&other.strength))
    }

    /// The transmitters of another ship.
    fn heard_from(self, ship: Entity, channel: Channel) -> Vec<Signal> {
        let transponder = self.world.get::<Transponder>(ship);
        let own = transponder
            .filter(|sender| sender.0 == channel)
            .and_then(|_| {
                let away = self.motion(ship, self.ship)?.position;
                Some(Signal {
                    sender: Sender::Transponder(ship),
                    strength: strength(TRANSPONDER_RANGE, away.length()),
                })
            });
        let beams = self.ports(ship).filter_map(|port| {
            let beacon = self.world.get::<Beacon>(port)?;
            let beacon = Some(beacon).filter(|beacon| beacon.channel == channel)?;
            let away = self.port_from_here(port)?.origin;
            Some(Signal {
                sender: Sender::Port { ship, port },
                strength: strength(beacon.range, away.length()),
            })
        });
        own.into_iter().chain(beams).collect()
    }

    /// The transmitters on the body around which the ship flies.
    fn heard_from_below(self, channel: Channel) -> impl Iterator<Item = Signal> {
        let below = self.center(self.ship).and_then(|body| {
            let Stations(stations) = self.world.get(body)?;
            Some((body, DVec3::from(self.nearby()?.place), stations))
        });
        below.into_iter().flat_map(move |(body, here, stations)| {
            let stations = stations.iter().enumerate();
            stations
                .filter(move |(_, station)| station.channel == channel)
                .map(move |(number, station)| Signal {
                    sender: Sender::Station { body, number },
                    strength: strength(
                        station.range,
                        here.distance(station.place.into()),
                    ),
                })
        })
    }

    /// What the ship finds around itself, if it is near a body.
    pub fn nearby(self) -> Option<&'w Surroundings> {
        self.world.get::<Nearby>(self.ship)?.0.as_ref()
    }

    /// The way over the ground to a place.
    pub fn fix(self, there: Place) -> Option<Fix> {
        Some(Fix::new(self.nearby()?.place, there))
    }
}
```

If several stations send on one frequency, the strongest wins. On a runway this is more than an
emergency exit. Both ends of the runway at Cape Canaveral use 134.20 MHz:

```text
at a height of 3 km, along the axis of the runway to the northwest
            112.70 MHz                   134.20 MHz
   200 km   VOR KSCX ahead        7.9    nothing
    60 km   VOR KSCX ahead      177.6    nothing
    35 km   VOR KSCX ahead     1479.5    nothing
    25 km   VOR KSCX ahead    10335.8    ILS Rwy 33 ahead      1.5
    10 km   VOR KSCX behind    1370.5    ILS Rwy 33 ahead      8.7
     1 km   VOR KSCX behind     506.6    ILS Rwy 33 ahead     94.6
    -4 km   VOR KSCX behind     339.6    ILS Rwy 15 ahead     92.6
   -10 km   VOR KSCX behind     228.6    ILS Rwy 15 behind    25.3
   -25 km   VOR KSCX behind     108.6    ILS Rwy 15 behind     2.2
   -35 km   VOR KSCX behind      74.5    nothing
```

At 35 kilometers there is nothing. At 25 kilometers the receiver hears the near end. Over the middle
of the runway the other end becomes stronger, and the instrument changes to runway 15 by itself.
Whoever comes from the other side hears it the other way around. The pilot always gets the end that
is ahead, without touching the radio. The beacon `KSCX` is heard all the time. At 25 kilometers the
ship is nearly above it, and there it is ten thousand times as strong as the weakest signal.

> [!NOTE]
> **Different from the original.** The original asks the terrain for the height of every antenna.
> For us all of them stand at sea level. This changes the distance by a few meters, and three
> thousand questions less make the start faster.

## Two needles

Distance and direction are enough to find an airport. For a runway you need more. You have to come
in on its axis, and at the right angle.

![The localizer says if you are left or right of the runway's axis, the glide slope if you are too high or too low.](../images/ch13-ils.svg)

Imagine a line through the station with the course of the runway. The direction to the station is
the *bearing*. If it equals the course, the ship is on the line. If it is larger by an angle
$\delta$, the station is farther to the right than it should be, and so is the line. This angle
moves the first needle, the **localizer**:

$$
\delta = \text{bearing} - \text{course}.
$$

The needle reaches its end at ten degrees, and it works like a magnifying glass. The nearer you are,
the fewer meters make a degree. At 20 kilometers it is 350 meters, at 2 kilometers 35.

The second needle, the **glide slope**, is the angle of the ship above the horizon, seen from the
beginning of the runway. Only the distance along the runway counts for it. If you are beside the
axis, the distance $d$ to the station is longer than that:

$$
\tan\gamma = \frac{h}{d\cos\delta}.
$$

```rust
/// The way to a place on the ground, as a pilot sees it on the instruments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fix {
    /// How far it is over the ground, in meters.
    pub distance: f64,
    /// In which direction: 0 is north, and π/2 is east.
    pub bearing: f64,
}

/// Whether a course leads to a place or away from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    /// To the place.
    To,
    /// Away from it.
    From,
}

impl Fix {
    /// The way from one place to another one.
    pub fn new(here: Place, there: Place) -> Self {
        let way = here.course_to(there);
        Self {
            distance: way.angle * there.radius,
            bearing: way.bearing,
        }
    }

    /// The angle from a course to the station, between −π and π.
    fn off(self, course: f64) -> f64 {
        (self.bearing - course + PI).rem_euclid(TAU) - PI
    }

    /// On which side is the line that goes through the station with this course? The
    /// angle is positive if the line is on the right, and never more than a quarter of
    /// a turn.
    pub fn deviation(self, course: f64) -> f64 {
        match self.off(course) {
            off if off > FRAC_PI_2 => PI - off,
            off if off < -FRAC_PI_2 => -PI - off,
            off => off,
        }
    }

    /// Whether this course leads to the station. Beside it, nobody can say.
    pub fn leg(self, course: f64) -> Option<Leg> {
        match self.off(course).cos() {
            0.1.. => Some(Leg::To),
            ..-0.1 => Some(Leg::From),
            _ => None,
        }
    }

    /// The angle under which somebody at the beginning of the runway sees a ship at this
    /// height, if one looks along the runway.
    pub fn slope(self, course: f64, height: f64) -> f64 {
        height.atan2(self.distance * self.off(course).cos())
    }
}
```

`deviation` has two more cases, because the line has no beginning and no end. Behind the station the
bearing points backward, and $\delta$ is near 180 degrees. The line is where it was, so the angle is
folded back into a quarter of a turn. Whether the course leads to the station or away from it is
another question, and `leg` answers it with `TO` and `FROM`.

The instrument for all of this is the **HSI**, the *horizontal situation indicator*. It has two
dials with a compass card that turns with the ship. The arrow is the course. Its middle part is the
needle, and it moves to the side where the line is. A yellow bar shows the glide slope. In a cockpit
the rule is: fly toward the needle.

```rust
/// The angle at which one shall glide down, in degrees.
pub const GLIDE: f64 = 4.0;

/// How far the needle is from the middle, to the right. It stops at ten degrees.
fn needle(deviation: f64) -> f64 {
    deviation.to_degrees().clamp(-10.0, 10.0) * 0.06 * CARD
}

/// How far the bar is below the middle: the way to the beam in which one glides down. It
/// stops at two degrees.
fn bar(slope: f64) -> f64 {
    (slope.to_degrees() - GLIDE).clamp(-2.0, 2.0) * 0.3 * CARD
}
```

![2.7 kilometers before runway 15. The left display is the map, the right one the HSI. On its right dial the needle is in the middle. The bar says that the ship is too high for 4 degrees. The four lamps on each side of the axis say that it is just right for 20.](../images/screens/ch13-approach.png)

The bar expects 4 degrees at every runway of every planet. This is a good angle for an airplane with
engines. For a ship without engines it is far too flat, as we will see, and the bar stays at its
lower end as long as the path is steep. The original does it in the same way.

## Lamps

Doolittle's successors got help for the eye, too. Beside the runway there are four lamps in a row.
Each has a filter: seen from above it is white, from below it is red, and the border has another
angle for each lamp. The name is **PAPI**, *precision approach path indicator*.

![Four lamps beside the runway show red or white, depending on the angle at which you see them. These are the angles for the first runway of Cape Canaveral.](../images/ch13-papi.svg)

Two red and two white mean that the angle is right. The program needs no filters. It knows the angle
and counts:

```rust
impl Papi {
    /// How many of its four lamps are white for somebody who sees them at this angle
    /// above the ground, in radians.
    pub fn whites(&self, angle: f64) -> usize {
        // `as` cuts off the decimals and turns everything below zero into zero.
        (((angle - self.slope) / self.step + 2.5) as usize).min(4)
    }
}
```

At an airport for airliners the angle in the middle is about 3 degrees. The base file of Cape
Canaveral says `PAPI 20.0 3.0 -2000`: 20 degrees, 3 degrees from lamp to lamp, and a place 2,000
meters *before* the runway. These lamps are not for airliners. They are for the Space Shuttle.

For the last part there is a second aid, called `VASI` in the file: a red bar, and before it three
white lamps on high posts. When the lamps are in line with the bar, the ship is on a path of 1.5
degrees.

## A map of the next hour

The **Map** display shows the ground below a ship, with coasts from a file, bases and beacons. Its
most interesting line does not exist yet. It is the way over the ground during nearly two
revolutions.

The orbit itself stays where it is among the stars. The Earth turns below it. A low orbit takes
about an hour and a half, and in this time the ground moves on by 23 degrees. So each pass is 23
degrees farther to the west than the last one. In the program this is one line:

```rust
/// The way of a ship over the ground. C++: `Groundtrack`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    /// The places below the ship, beginning with the present one.
    pub places: Vec<Place>,
    /// Whether it ends because the orbit goes into the ground.
    pub ends_in_ground: bool,
}

/// The body below an orbit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Globe {
    /// Its mean radius, in meters.
    pub radius: f64,
    /// How it points now.
    pub attitude: DQuat,
    /// How fast it turns, in radians per second. See
    /// [`Spin::rate`](crate::system::Spin::rate).
    pub rate: f64,
}

impl Track {
    /// Where the ship will be if nobody touches the engines. The epoch of the orbit is
    /// now.
    /// C++: `Groundtrack::Update`, `CalcPoint`.
    pub fn ahead(orbit: &Orbit, globe: &Globe) -> Self {
        /// So many points, five degrees from each other: nearly two revolutions.
        const POINTS: usize = 128;
        const STEP: f64 = 5.0;
        /// High above, where the ship is slow, a point comes at least so often, in
        /// seconds.
        const LONGEST: f64 = 300.0;
        let to_globe = globe.attitude.inverse();
        let places = successors(Some(0.0), |time| {
            let state = orbit.state_at(*time);
            let radius = state.position.length();
            let rate = state.angular_momentum().length() / (radius * radius);
            Some(time + (STEP.to_radians() / rate).min(LONGEST))
        })
        .map(|time| {
            let place = Place::from(to_globe * orbit.state_at(time).position);
            Place {
                // Meanwhile the ground has moved on to the east.
                longitude: place.longitude - globe.rate * time,
                ..place
            }
        })
        .take(POINTS);
        let mut track = Self::default();
        for place in places {
            let last = track.places.last().copied();
            let is_below = place.radius < globe.radius;
            // The place where it goes through the surface, on the line between two
            // points.
            let place = match last.filter(|_| is_below) {
                Some(last) => {
                    let part =
                        (last.radius - globe.radius) / (last.radius - place.radius);
                    between(last, place, part)
                }
                None => place,
            };
            track.places.push(place);
            if is_below {
                track.ends_in_ground = true;
                break;
            }
        }
        track
    }
}

/// A place on the line from one place to another.
fn between(from: Place, to: Place, part: f64) -> Place {
    let east = (to.longitude - from.longitude + FRAC_PI_2).rem_euclid(TAU) - FRAC_PI_2;
    Place {
        longitude: from.longitude + part * east,
        latitude: from.latitude + part * (to.latitude - from.latitude),
        radius: from.radius + part * (to.radius - from.radius),
    }
}
```

The points are five degrees apart on the orbit, and not some seconds apart. An ellipse has its fast
part near the ground, and there the points have to come more often. Kepler's second law gives the
time for five degrees: the area per second is constant, so $\dot\theta = L/r^2$, with the angular
momentum $L$ of one kilogram. If the orbit goes into the ground, the line ends there. Before a
landing without air, this is the most useful point on the map.

Around the ship there is a circle: the horizon. From everywhere inside, somebody on the ground can
see the ship, and a station there could talk to it. From the center of the Earth, the ship and its
horizon are the angle $\alpha$ apart, with

$$
\cos\alpha = \frac{R}{R + h}.
$$

At 400 kilometers these are 20 degrees, or 2,200 kilometers. The border between day and night is a
circle, too, with 90 degrees around the place where the Sun is in the zenith.

A display is a small window, and zoomed in it shows a small part of these lines. We cut every line
at the edge of the screen. A line that leaves the map at 180 degrees east comes back at 180 degrees
west, so each one is drawn once more, a whole map farther to the side.

## The right minute

The turning Earth has another effect. A ship on its launch pad is carried around the pole once a
day. The plane of the space station stands still. A ship should start into the plane of its target
(Chapter 5), so it has to wait until the pad passes through it.

The distance of the pad from the plane is a wave: a constant, plus a cosine of the angle by which
the Earth has turned. It is zero twice a day:

```rust
impl Crossing {
    /// The same for a ship that stands on the ground and is carried around the pole of
    /// the body. Its state is seen from the center, in axes that do not turn.
    /// C++: `Instrument_OPlaneAlign::GetTimingsFromSurface`.
    // DIVERGES: the original tells the two nodes apart by the time between them, which
    // gives them the wrong names in the southern hemisphere.
    pub fn from_ground(now: StateVector, pole: DVec3, other: DVec3) -> Self {
        let normal = other.normalize_or_zero();
        // On its circle around the pole, the ship is at `out` now, and moves to `east`.
        let height = now.position.dot(pole);
        let (out, radius) = (now.position - height * pole).normalize_and_length();
        let (east, speed) = now.velocity.normalize_and_length();
        // Its distance from the plane, after a turn by an angle:
        // `middle + reach * cos(angle - highest)`.
        let middle = height * normal.dot(pole);
        let reach = radius * normal.dot(out).hypot(normal.dot(east));
        let highest = normal.dot(east).atan2(normal.dot(out));
        let node = |angle: f64| {
            let ahead = angle.rem_euclid(TAU);
            Node {
                ahead,
                time: ahead * radius / speed,
                speed,
            }
        };
        let part = -middle / reach;
        let is_through = part.abs() <= 1.0;
        let half = part.clamp(-1.0, 1.0).acos();
        Self {
            tilt: now.angular_momentum().angle_between(other),
            ascending: is_through.then(|| node(highest - half)),
            descending: is_through.then(|| node(highest + half)),
            closest: (!is_through).then(|| node(highest + half)),
        }
    }
}
```

`ch13_clock` asks this function for pads at six latitudes and for a plane with the inclination of
the space station:

```text
latitude   to the northeast   to the southeast    closest
    0.0°      11:58 h,  38°       0:00 h, 142°
   28.6°      13:40 h,  45°      22:14 h, 135°
   45.0°      15:27 h,  61°      20:27 h, 119°
   51.0°      17:10 h,  81°      18:44 h,  99°
   51.6°      17:57 h,  90°      17:57 h,  90°
   60.0°              never              never    17:57 h
```

From Florida there is one chance to the northeast, with a course of 45 degrees, and 8 and a half
hours later one to the southeast. This is the formula for the azimuth from Chapter 5, now with a
clock. The farther north the pad is, the closer together are both chances. At 51.6 degrees they are
the same moment, and north of it there is none. Then the display shows the moment when the plane is
closest.

> [!NOTE]
> **Different from the original.** A node is ascending if the ship crosses the plane to the north.
> The original tells the two apart by the time between them, and this gives them the wrong names
> south of the equator.

The Align Planes display (Volume 2, Chapter 12) has this clock now. On the ground it counts the time
to the launch. During the climb it shows how well the plane fits, and in orbit it goes back to its
old work. It changes the mode by itself, or with the button `MOD`.

## Steep and flat

An airliner comes in at 3 degrees, and its engines run. What happens to a glider on such a path?
Along the path two forces act: a part of the weight pulls it forward, the drag pulls it back. With
the drag $D$ and the weight $W$ its acceleration is

$$
a = g \left(\sin\gamma - \frac{D}{W}\right).
$$

A Delta-glider at its best has a drag of a fifth of its weight (Chapter 4). At 3 degrees the sine is
0.05, so the ship loses 1.4 meters per second in each second. After a minute it is too slow to fly.
At 11 degrees both are equal, but only at the best speed, with nothing in reserve. A ship that comes
in steeper than that is fast, and speed is the only thing it can use to correct a mistake.

This is how the Space Shuttle did it. It came down at up to 19 degrees, which NASA described as
seven times steeper than an airliner, and aimed at a point *before* the runway. Then it pulled the
nose up and used its speed for a flat path of 1.5 degrees. The Delta-glider can do the same:

![The approach of a glider like the Space Shuttle, and that of an airplane with engines. The vertical scale is stretched.](../images/ch13-approach.svg)

## Energy is distance

A long way before the runway there is another question: how far can the ship get? Height can be
changed into speed and back, so neither of them is a good measure. Their sum is. The **energy
height** is the height that the ship would reach if it gave all its speed for it:

$$
e = h + \frac{v^2}{2g}.
$$

At 26 kilometers and 750 m/s it is 55 kilometers, and more than half of it is speed. The air takes
from it. On a way $s$ the drag does the work $D\thinspace s$, so the energy height falls by $s\thinspace D/W$. For a
glider with $W/D = 2.4$, a meter of energy is 2.4 meters of way.

This turns the whole flight into book-keeping. The way to the runway has a length. The length needs
an energy. If there is more, the air brakes open. If there is less, they close.

But what is the length of the way? The ship comes from somewhere and has to end on the axis, with
the right course. The shortest way like this is a straight line and a curve. The Shuttle did it with
a circle, too, and it was called the *heading alignment circle*. The line has to touch the circle,
and this is a right triangle. The radius $r$ is opposite to the angle between the middle of the
circle and the line:

$$
\sin\beta = \frac{r}{d}.
$$

```rust
/// The way to the axis of the runway: straight ahead, and then a curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// The direction of the first part. The course of the runway is zero.
    pub heading: f64,
    /// Its length, in meters.
    pub straight: f64,
    /// The angle of the curve.
    pub turn: f64,
}

impl Way {
    /// The way that ends with a curve to this side.
    pub fn new(spot: Spot, side: Side) -> Self {
        let sign = side.sign();
        // The middle of the curve as the ship sees it: how far ahead, and how far to
        // the right.
        let middle = DVec2::new(spot.ahead - GATE, sign * CURVE - spot.aside);
        let distance = middle.length().max(CURVE);
        let heading = middle.y.atan2(middle.x) - sign * (CURVE / distance).asin();
        Self {
            heading,
            straight: (distance * distance - CURVE * CURVE).sqrt(),
            turn: (-sign * heading).rem_euclid(TAU),
        }
    }

    /// How far it is to the beginning of the runway, in meters.
    pub fn length(self) -> f64 {
        self.straight + CURVE * self.turn + GATE
    }
}
```

`Spot` is the place of the ship seen from the runway: how far ahead, how far aside. Everything comes
from the distance and the bearing of a radio station.

## In Orbiter

`Nav.h` has a class for each kind of transmitter, `MfdHsi.cpp`, `MfdMap.cpp` and `MfdLanding.cpp`
have the displays, and `Orthodome` in `Astro.cpp` is the great circle, with the arc cosine. A few
things are different in our program:

- The original's list of targets for the map is a menu with submenus. Ours is one list with bases,
  ships and moons, and the nearest is first.
- The map of the original keeps the past track of a ship. Ours shows what this display has watched.
- The **VOR/VTOL** display is for a landing on legs. It shows the pad as a cross in circles that
  grow by factors of ten, and beside them how fast the ship sinks. In the original a cross that is
  too far away runs over the other instruments. Ours stops at the edge of the largest circle.
- Under the compass of the head-up display, a mark shows the direction to the base that is the
  target of the map.

## At work

`approach.rs` is a pilot. It belongs to the programs of this volume and not to the simulator, where
you are the pilot. It uses the stations, the state of the ship and the rudders, as you could do it,
and it flies in four parts. The first one ends when the curve is done:

```rust
/// To the curve and around it, with the right energy.
fn curve(&self, flight: &mut Flight) -> Bend {
    let way = Way::new(self.spot(flight), self.side);
    let surplus = self.surplus(flight);
    // The nearer the runway, the smaller is the surplus that opens the brakes.
    flight.brake(surplus / (200.0 + way.length() / 50.0));
    // If they are not enough: denser air brakes more. And who is slow comes farther.
    let pressure =
        flight.glide_pressure() * (1.0 + (surplus / 5e3).clamp(-0.2, 1.0));
    let around = flight.around();
    let speed = around.speed();
    let energy = flight.energy();
    // The energy of a second ago tells how fast this height becomes smaller.
    let height = height_for(energy, pressure);
    let loss = flight.drag() * speed / STANDARD_GRAVITY;
    let climb = height - height_for(energy + loss, pressure);
    let climb = climb + 0.05 * (height - around.altitude);

    let ahead = around.velocity.x.hypot(around.velocity.z);
    let is_in_curve = way.straight < 2.0 * ahead;
    let round = if is_in_curve { ahead / CURVE } else { 0.0 };
    let error = wrapped(way.heading - self.heading(flight));
    Bend {
        right: ahead * (0.2 * error + self.side.sign() * round),
        up: (0.3 * (climb - around.velocity.y)).clamp(-4.0, 8.0),
    }
}
```

Two loops work here. The brakes look after the energy. The nose looks after the pressure of the air
at the wings, so that the speed is always one at which the ship glides well: `height_for` finds the
height that belongs to the present energy and this pressure. A ship that is too high dives, and
becomes faster.

Then it goes down along the axis. The path is a function of the place, with a steep line, a flat
line, and a parabola between them:

```rust
/// The height for a place before the runway, and how steep the path is there: first the
/// steep line, then a parabola that touches both, then the flat one.
pub fn profile(ahead: f64) -> [f64; 2] {
    /// So far before and behind the corner the parabola reaches, in meters.
    const ROUND: f64 = 700.0;
    let [[steep_end, steep], [flat_end, flat]] =
        [STEEP, FLAT].map(|[end, degrees]| [end, degrees.to_radians().tan()]);
    let corner = (steep_end * steep - flat_end * flat) / (steep - flat);
    let low = (ahead - flat_end) * flat;
    match ahead - corner + ROUND {
        ..0.0 => [low, flat],
        over if over < 2.0 * ROUND => {
            let bend = (steep - flat) / (2.0 * ROUND);
            [low + bend * over * over / 2.0, flat + bend * over]
        }
        _ => [(ahead - steep_end) * steep, steep],
    }
}
```

```rust
/// Along the axis, first down the steep path and then down the flat one.
fn glide(&self, flight: &mut Flight) -> Bend {
    let around = flight.around();
    if around.height() < 400.0 && flight.device(GEAR) == 0.0 {
        flight.operate(Device::Gear, Turn::Open);
    }
    let excess = around.stream.dynamic_pressure() / flight.glide_pressure() - 1.0;
    flight.brake(5.0 * excess);

    let ahead = around.velocity.x.hypot(around.velocity.z);
    let spot = self.spot(flight);
    let [height, slope] = profile(spot.ahead);
    let [_, soon] = profile(spot.ahead - ahead);
    let error = (0.3 * (height - around.height())).clamp(-20.0, 20.0);
    Bend {
        right: self.to_axis(flight),
        up: (slope - soon) * ahead
            + 0.8 * (error - slope * ahead - around.velocity.y),
    }
}

/// The bend that brings the ship to the axis of the runway.
fn to_axis(&self, flight: &Flight) -> f64 {
    let velocity = flight.around().velocity;
    let ahead = velocity.x.hypot(velocity.z);
    // The nose points to a place on the axis that the ship will reach in ten seconds.
    let wanted = -(self.spot(flight).aside / (10.0 * ahead)).atan();
    ahead * 0.4 * (wanted - self.heading(flight))
}

/// Over the runway: the lower the ship, the more slowly it sinks.
fn flare(&self, flight: &Flight) -> Bend {
    let around = flight.around();
    let sink = 0.5 + 0.2 * (around.height() - WHEELS);
    Bend {
        right: self.to_axis(flight),
        up: -sink - around.velocity.y,
    }
}
```

The slope a second ahead tells how strongly the path will bend, and the ship pulls before the bend
is there. Pilots do the same. Whoever waits until the height is wrong is too late. In the last 15
meters the rule is simple: the lower the ship, the more slowly it sinks.

`ch13_approach` begins where the entry of Chapter 6 has ended, 90 kilometers southwest of the
runway:

```sh
cargo run --release -p volume-3 --example ch13_approach -- data
```

```text
a glider of 12890 kg, to the runway with the course 150°, with a curve to the Right
  time       ahead     aside    height     speed  brakes    side   slope  lamps
  Curve
   0 s   -40.26 km   85296 m   25987 m   750 m/s     0 %
  30 s   -27.82 km   69437 m   25711 m   619 m/s   100 %
  60 s   -17.49 km   55916 m   22141 m   550 m/s    50 %
  90 s    -8.47 km   44094 m   19415 m   455 m/s    50 %
 120 s    -1.01 km   34307 m   17656 m   376 m/s    32 %
 150 s     5.12 km   26252 m   15518 m   314 m/s     0 %
 180 s    10.12 km   19674 m   13342 m   262 m/s     0 %
 210 s    14.51 km   13902 m   11810 m   236 m/s     0 %
 240 s    18.45 km    8734 m    9935 m   217 m/s    50 %
 270 s    19.19 km    3429 m    7536 m   194 m/s    50 %
 300 s    15.62 km     177 m    5256 m   173 m/s    50 %
  Glide
 302 s    15.38 km     109 m    5143 m   173 m/s    50 %   -0.4°  +14.5°  RRWW
 320 s    12.51 km      -3 m    3822 m   166 m/s    50 %   +0.0°  +13.0°  RRWW
 340 s     9.48 km      -0 m    2722 m   156 m/s    50 %   +0.0°  +12.0°  RRWW
 360 s     6.64 km      -0 m    1690 m   147 m/s    50 %   +0.0°  +10.3°  RRWW
 380 s     3.97 km       0 m     715 m   139 m/s    50 %   -0.0°   +6.2°  RRWW
 400 s     1.47 km       0 m      51 m   112 m/s     0 %   -0.0°   -2.0°
  Flare
 415 s    -0.00 km       0 m      15 m    81 m/s     0 %
 416 s    -0.05 km       0 m      14 m    79 m/s     0 %
 417 s    -0.13 km       0 m      11 m    77 m/s     0 %
 418 s    -0.21 km       0 m       9 m    75 m/s     0 %
 419 s    -0.28 km       0 m       6 m    73 m/s     0 %
 420 s    -0.35 km       0 m       4 m    70 m/s     0 %
 421 s    -0.42 km       0 m       3 m    67 m/s     0 %
 422 s    -0.49 km       0 m       3 m    65 m/s     0 %
  Roll
 423 s    -0.52 km       0 m       3 m    63 m/s     0 %
 430 s    -0.79 km       0 m       3 m     9 m/s     0 %
```

![The way to the runway from above. The dashed line is the plan at the first moment, the dots are the ship, every 30 seconds, with its height.](../images/ch13-way.svg)

The columns `side` and `slope` are what the two needles show, and `slope` counts from the 4 degrees
that the HSI expects. It is far too high all the way, and the lamps say `RRWW`: just right. The ship
begins to pull up three kilometers before the runway. On the flat path it loses two meters per
second in each second, and it touches the concrete 520 meters behind the beginning with 63 m/s,
which is 230 km/h.

![Its height and its energy height. The speed is the distance between both lines.](../images/ch13-energy.svg)

More than half of the energy is gone after two minutes, at heights where the ship is still far from
everything. This is how it should be. Energy can be thrown away at any time, but never be bought
back.

One landing could be luck. So the program tries four directions, each with nearly empty and with
full tanks:

```text
other ways home
  comes from          mass   course   curve     touches at   sinks   stands at
-81.60  28.60    12890 kg    330°   Left     529 m, 61 m/s  0.1 m/s    784 m, 0.0 m aside
-81.60  28.60    24500 kg    330°   Left     699 m, 135 m/s  1.3 m/s   3125 m, 0.2 m aside
-80.70  29.40    12890 kg    330°   Right    529 m, 61 m/s  0.1 m/s    782 m, 0.0 m aside
-80.70  29.40    24500 kg    330°   Right    671 m, 136 m/s  1.4 m/s   3141 m, 0.2 m aside
-79.80  28.60    12890 kg    150°   Left     525 m, 63 m/s  0.1 m/s    796 m, 0.4 m aside
-79.80  28.60    24500 kg    150°   Left     697 m, 136 m/s  1.3 m/s   3206 m, 1.6 m aside
-81.25  29.20    12890 kg    330°   Left     529 m, 61 m/s  0.1 m/s    783 m, 0.1 m aside
-81.25  29.20    24500 kg    330°   Left     669 m, 136 m/s  1.2 m/s   3137 m, 0.2 m aside
```

The pilot chooses the end of the runway and the side of the curve that fit best to the energy. A
heavy ship has to fly faster for the same lift, by the root of the ratio of the masses. It comes in
with more than twice the speed of the light one, because it is still faster than it has to be when
it touches the ground. It needs three kilometers of concrete. The runway of Cape Canaveral has five.

## How we know

- **Golden vectors.** The original's `Orthodome` and the colors of its lamps are compared with ours,
  at many places and angles.
- **The needle.** Four places around a station show that the needle points to the line on both
  sides, before and behind it:

  ```rust
  #[test]
  fn the_needle_shows_where_the_line_is() {
      let station = place(0.0, 0.0);
      let course = 0.0;
      let look = |longitude, latitude| {
          let fix = Fix::new(place(longitude, latitude), station);
          (fix.deviation(course).to_degrees(), fix.leg(course))
      };
      let near = |(angle, leg): (f64, _), other: f64, other_leg| {
          assert!((angle - other).abs() < 0.01, "{angle} is not {other}");
          assert_eq!(leg, other_leg);
      };
      // South of the station and left of the line: it is on the right.
      near(look(-0.1, -1.0), 5.71, Some(Leg::To));
      near(look(0.1, -1.0), -5.71, Some(Leg::To));
      // North of the station the course leads away, and the sides are the same.
      near(look(-0.1, 1.0), 5.71, Some(Leg::From));
      near(look(0.1, 1.0), -5.71, Some(Leg::From));
      // Beside the station it does neither.
      near(look(-1.0, 0.0), 90.0, None);
  }

  #[test]
  fn the_slope_counts_along_the_runway() {
      let station = place(0.0, 0.0);
      let fix = Fix::new(place(-0.1, -1.0), station);
      let along = 1_f64.to_radians() * EARTH;
      let slope = fix.slope(0.0, along * 4_f64.to_radians().tan());
      assert!((slope.to_degrees() - 4.0).abs() < 1e-3);
  }
  ```

- **The way.** A test walks along the plan in steps of one meter, from four places and with both
  curves, and has to arrive on the axis at the gate, with the right course.
- **The clock.** The time until the launch is put into a formula for the place of the pad. At this
  moment the pad has to be less than 50 meters away from the plane.
- **The eye.** The picture above is the same flight, ten seconds after the line with 380 s. The
  displays of the simulator agree with the table: the needle is in the middle, and on each side
  there are two red lamps and two white ones.

## What it leaves out

- **The horizon.** Waves of such a high frequency go straight ahead, and the Earth is in their way.
  Exercise 1 shows what this would mean.
- **Mistakes.** A real localizer trembles when a truck drives past its antenna, and above a VOR
  there is a cone in which the needle turns in circles. Our signals are perfect until they end.
- **Wind.** The path over the ground is the path through the air. With a crosswind the nose would
  have to point beside the runway, and the last second would be the hardest one.
- **A glide slope for each runway.** The base file has the angle of the lamps, but the HSI does not
  read it. Exercise 3 repairs this.
- **Marks on the map.** The original can show lists of cities and landing sites from the folder
  `Marker`. Our map has coasts, craters, bases and beacons.

## Summary

- The shortest way over a globe is a great circle. The arc tangent of the horizontal and the
  vertical part keeps all digits.
- A signal has a strength of (range/distance)². From 1 on it can be heard, and the strongest one
  wins.
- The localizer is the difference of bearing and course. The glide slope is the angle above the
  horizon, seen from the runway.
- An orbit stands still, and the ground moves away below it. This makes the track on the map, and
  the two chances for a launch each day.
- A glider needs a slope that is steeper than its drag divided by its weight, and speed for the
  pull-up.
- Height and speed together are the energy height. Each meter of it is good for a certain number of
  meters ahead, and the air brakes are the only throttle.

## Exercises

1. A station on a smooth globe can only be heard above its horizon. How high does a ship have to be
   to hear a beacon at a distance of 500 kilometers, and one at 30? How far could you hear a beacon
   at 10 kilometers? *Hint:* the formula with $\cos\alpha$ is all you need.
2. What name does our program give to a runway with a course of 2 degrees, and what should it be?
   Write a function that gives the right name, and find out how many runways in the files of the
   bases need it. *Hint:* there are 36 names, from 01 to 36.
3. Give the HSI a glide slope that fits the lamps. What should it measure, so that the bar is in the
   middle on the steep path? Print it for the flight of this chapter. *Hint:* the steep path does
   not lead to the beginning of the runway.
4. Your radio has two receivers and hears two beacons, but the instruments show only the bearings,
   rounded to whole degrees. Where are you? Compute it for a ship between Florida and Cuba, with the
   beacons `KSCX` and `UHA`. *Hint:* each bearing is a plane through the center of the Earth, and
   two planes meet in a line. But the bearing is measured at the ship, whose place you do not know.
   Guess, and correct.
5. The space station passes over Florida from the southwest to the northeast, and 8 and a half hours
   later its plane comes over the pad again. Why does the Shuttle's launch window last only a few
   minutes and not hours? Compute how many degrees the plane is away if you start ten minutes late,
   and what it costs to correct it at 7.7 km/s. *Hint:* a small turn by the angle $\theta$ costs
   $v\theta$.
6. How much can the pilot do? Start the flight of this chapter closer to the runway and farther
   away, on the same line, and find out where it can still land. *Hint:* `Approach::surplus` says
   how much energy is left over.
