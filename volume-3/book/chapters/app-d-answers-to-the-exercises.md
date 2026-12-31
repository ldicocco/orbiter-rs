# Appendix D · Answers to the Exercises

Most answers come with a small program. It is in the folder `volume-3/code/examples`, with the name
`appd_chapter_N`, and what it prints is in `volume-3/code/output`. If your own answer looks
different and gives the same numbers, it is just as good.

## Chapter 1

**1.** $e^{-10/7.98}$ is what is left:

```text
29 %, 4368 N
```

The force on the small window is the weight of more than 400 kilograms. The cabin of an airplane is
a pressure vessel, and its corners are round for a good reason.

**2.** From $\frac{1}{2}v^2 = gh$ follows

```text
12.7 km
```

This is one and a half scale heights, and that is no accident. The energy of the molecules comes
from the temperature: $\frac{1}{2}v^2 = \frac{3}{2}RT$ in the mean, so $h = \frac{3}{2}RT/g$. The
atmosphere is as high as its molecules can fly. They push each other up, but they cannot give each
other energy that they do not have.

**3.** The formula of the terminal speed, solved for the area:

```text
Earth     41 m², a circle of 7 m
Mars    8944 m², a circle of 107 m
```

A parachute of 7 meters is what paratroopers have. A parachute of 107 meters does not fit into a
rover. Curiosity's had 16 meters, and the last hundred meters per second were the work of rockets.

**4.** From $p = \varrho R T$:

```text
7.0e-9 kg/m³, 7.9 km
```

With the right density, Io has a scale height like the Earth.

**5.** At 20 kilometers, 34 percent of the air is left:

```text
3.41e-5 kg/m³, 17 Pa, 511 N, 0.051 m/s²
```

Two hundred times less than your weight on the Earth. The passengers would notice nothing, but an
accelerometer would show a clean step.

**6.** Titan's air is so dense that the person is at their terminal speed almost from the start. So
you need no integration of the motion at all, only a sum of times:

```rust
/// The time of a fall in which the drag equals the weight all the way, in seconds.
fn slow_fall(air: &Exponential, start: f64, heaviness: f64) -> f64 {
    const SLICE: f64 = 10.0;
    let slices = (0..(start / SLICE) as u32).map(|slice| f64::from(slice) * SLICE);
    slices
        .map(|altitude| {
            let density = air.at(altitude).density;
            SLICE / (2.0 * air.gravity * heaviness / density).sqrt()
        })
        .sum()
}
```

```text
45 minutes, 8.8 m/s at the end
```

At the end, the person falls as fast as somebody who has jumped from a wall of four meters on the
Earth. With a little training they need no parachute.

## Chapter 2

**1.** $101325 \cdot (255.65/288.15)^{5.26}$ gives

```text
54020 Pa
```

This is 53 percent of the pressure on the ground. So on Mont Blanc, a little lower, not quite half
of all air is below you. Pressure is weight, and the rest is above.

**2.** The search keeps two altitudes, one with too much air and one with too little, and always
tries the middle:

```rust
/// Where the density of the standard atmosphere has fallen to a part of that on the
/// ground.
fn altitude_with(part: f64) -> f64 {
    let ground = US_STANDARD_1976.at(0.0).density;
    let [mut low, mut high] = [0.0, 86e3];
    while high - low > 1.0 {
        let middle = (low + high) / 2.0;
        if US_STANDARD_1976.at(middle).density > part * ground {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}
```

```text
0.5     6.7 km
0.1    18.0 km
0.01   32.6 km
```

**3.** The table has the kilometers that the station would sink in a year, the change of speed that
lifts it again, and the propellant:

```text
flux 70: 12.4 km, 7.0 m/s, 1.0 t in a year
flux 140: 29.0 km, 16.4 m/s, 2.3 t in a year
flux 250: 94.2 km, 53.4 m/s, 7.5 t in a year
```

When the Sun is active, a freighter has to bring several tonnes of propellant in a year, only to
keep the station where it is.

**4.** The mean of a year needs a loop over days and hours:

```rust
/// The mean density of a year over the equator: 24 hours on each of 36 days.
fn mean_of_a_year(model: JacchiaGill, altitude: f64) -> f64 {
    let days = (0..36).map(|day| f64::from(day) / 36.0);
    let moments = days.flat_map(|part| {
        (0..24).map(move |hour| Daylight {
            date: MJD_J2000 + part * 365.25,
            // The Sun wanders between the tropics. The year begins 10 days after winter.
            sun: [
                f64::from(hour) / 24.0 * TAU,
                -(23.44f64.to_radians()) * (TAU * (part + 10.0 / 365.25)).cos(),
            ],
        })
    });
    let sum: f64 = moments
        .map(|daylight| model.at(altitude, [0.0; 2], &daylight).density)
        .sum();
    sum / (36.0 * 24.0)
}
```

```text
 200 km  +10 %
 400 km  +23 %
 600 km  +33 %
1000 km  +22 %
```

The mistakes take a fifth of the drag from the station. Compared with what the Sun does, this is
little: from a quiet to an active Sun, the density changes by a factor of more than seven, as
the third answer shows.

**5.** With the model of Mars from its layers:

```text
 80 km  33.7466 Pa   1.6873 m/s²
100 km   3.4894 Pa   0.1745 m/s²
120 km   0.3703 Pa   0.0185 m/s²
140 km   0.0403 Pa   0.0020 m/s²
```

So a little below 120 kilometers. Real probes have done exactly this for months, and saved the
propellant for a large burn. They did not trust any model: after every passage, the drag was
measured, and the next one planned from it.

## Chapter 3

**1.** The dynamic pressure, and the force on 0.012 square meters:

```text
473 Pa, 5.7 N
```

That is the weight of half a kilogram, enough to feel it well.

**2.** Ten kilometers times the glide ratio:

```text
Delta-glider    71 km
Shuttle         45 km
airliner       180 km
```

In 2001, an Airbus with empty tanks really glided 120 kilometers over the Atlantic Ocean, from about
11 kilometers, and landed on the Azores.

**3.** The best angle is the same everywhere, 2.9 degrees. The speed is not:

```text
 0 km    103 m/s at 2.9°, sinks 14 m/s
 5 km    133 m/s at 2.9°, sinks 19 m/s
10 km    177 m/s at 2.9°, sinks 25 m/s
```

The thinner the air, the faster the glider must be, and in the same proportion it sinks faster. The
dynamic pressure is the same in all three lines, and so is the glide ratio.

**4.** We look for the smallest value of $c_D/c_L = c_0/c_L + k\thinspace c_L$. Its derivative is
$-c_0/c_L^2 + k$, and it is zero for $c_0 = k\thinspace c_L^2$. So the lift is best when it costs as much as
the wing itself. The best glide ratio is then

$$
\left(\frac{c_L}{c_D}\right)_\text{max} = \frac{1}{2\sqrt{c_0\thinspace k}}.
$$

The Delta-glider has $c_0 = 0.015$ and $k = 1/(\pi \cdot 1.5 \cdot 0.7) = 0.303$. This gives 7.4.
The program finds 7.1, because the wing has some more drag when it is not parallel to the flow.

**5.** For example this one:

```rust
let sailplane = Profile {
    table: vec![
        [-180.0, 0.0, 0.0],
        [-20.0, -0.5, 0.0],
        [-4.0, 0.0, 0.0],
        [10.0, 1.4, 0.0],
        [25.0, 0.5, 0.0],
        [180.0, 0.0, 0.0],
    ],
    least_drag: 0.01,
    broadside_drag: 0.4,
    aspect_ratio: 22.0,
    efficiency: 0.95,
    has_waves: true,
};
```

```text
38 at 2.6°
```

The aspect ratio does nearly all of the work.

**6.** The vertical part of the lift is $L \cos\phi$ with the bank $\phi$, so $L = mg/\cos\phi$. The
slowest speed grows with the square root of the lift:

```text
30°: 1.2 times the weight, 56 m/s
60°: 2.0 times the weight, 73 m/s
75°: 3.9 times the weight, 102 m/s
```

Many accidents have happened like this, in the last curve before the runway: slow, low, and with a
steep bank.

## Chapter 4

**1.** $\sqrt{2}\thinspace \pi\thinspace v/g$:

```text
sailplane    11 s
airliner    113 s
```

The pilot of a sailplane sees the wave coming and stops it. In an airliner it takes two minutes, and
you would notice it only on the instruments.

**2.** Each surface pushes with $q _\infty S_c\thinspace \Delta c_L$, and the torque is this force times its
distance from the axis:

```text
elevator 252 kN m, both ailerons 113 kN m
```

A car of 1.5 tonnes at the end of a lever of one meter makes 15 kilonewton meters. The elevator is
as strong as 17 of them.

**3.** The air brakes sit far behind and in the middle, so they do not change the angle at which the
nose rests:

```rust
for (name, device) in [("clean", None), ("air brakes", Some(Device::AirBrake))] {
    let start = Start {
        notes: "TRIM 1",
        attack: 1.9,
        speed: 217.0,
        ..Start::default()
    };
    let mut flight = start.begin(&orbiter)?;
    if let Some(device) = device {
        for _ in 0..2 {
            let world = flight.app.world_mut();
            operate(world, flight.ship, device, Turn::Open);
        }
    }
    flight.wait(60.0, 0.1);
    let around = flight.around();
```

```text
clean       3195 m, 206 m/s, -44 m/s upward
air brakes  1148 m, 191 m/s, -91 m/s upward
```

With the same angle of attack, the ship keeps nearly the same speed. The brakes make the glide *steeper*,
not slower. This is what they are good for: a pilot who is too high opens them and still arrives at
the runway with the right speed. The clean ship sinks fast in this moment, too, because it is in one
of its slow waves.

**4.** With the other sign, the equation of the spring is $\ddot\alpha = w^2\alpha$. From rest it
has the solution $\alpha_0\cosh(wt)$, with $w = 2\pi/3.23$ per second. $\cosh(wt) = 60$ gives

```text
2.5 s
```

A human needs a third of a second to react, so perhaps a very attentive pilot could hold this ship.
Nobody could do it for an hour.

**5.** The torque of the thrusters does not depend on the air, so there is one dynamic pressure at
which both are equal:

```rust
let groups = &glider.groups;
let pitch = groups.iter().find(|(group, _)| *group == Group::PitchUp);
let (_, members) = pitch.ok_or("thrusters for the pitch")?;
let engines = members
    .iter()
    .map(|&member| glider.thrusters[member].engine);
let torque: DVec3 = engines
    .map(|engine| engine.torque(engine.force(1.0, 0.0)))
    .sum();
let pressure =
    torque.x.abs() / (elevator.area * elevator.lift * elevator.place.z.abs());
```

```text
40.0 kN m, the same at 2334 Pa
  200 m/s:  18.3 km
 1000 m/s:  39.0 km
 3000 m/s:  55.8 km
 7500 m/s:  70.0 km
```

A ship that comes home from orbit can fly like an airplane from 70 kilometers downward, long before
anybody would call it air.

## Chapter 5

**1.** The rocket stands upright, so $\sin\gamma = 1$, and gravity takes $g\thinspace t$, whether the rocket
moves or not:

```text
98 m/s and 13.6 t, 3.5 m/s² are left at the start
```

This is why no rocket waits on the pad with full thrust for longer than it takes to look at its
engines. The last number is the acceleration with which it leaves if nobody holds it: only a third
of a g.

**2.** With $v^2 = 2ah$ the dynamic pressure is $q = \varrho_0 a\thinspace h\thinspace e^{-h/H}$. Its derivative is
$\varrho_0 a\thinspace (1 - h/H)\thinspace e^{-h/H}$, which is zero at $h = H$. The acceleration $a$ is only a factor.
The maximum is $q = \varrho_0 a H/e$:

```text
 3.5 m/s²: 224 m/s, 11.4 kPa
   5 m/s²: 268 m/s, 16.2 kPa
  10 m/s²: 379 m/s, 32.4 kPa
the rocket: 406 m/s at 11.0 km
```

The acceleration of the rocket is not constant. It becomes lighter and leans over, so it becomes
fast later and higher than in the calculation. This moves the maximum up, from 7 to 11 kilometers.

**3.** From the first condition follows $b = -2(\dot h + at)/t^2$. In the second one this gives
$h + \dot h t + \tfrac12 at^2 - \tfrac13\dot h t - \tfrac13 at^2 = h_t$, so
$\tfrac16 at^2 = h_t - h - \tfrac23\dot h t$, and this is the law. The acceleration at the end is
$a + bt = -a - 2\dot h/t = -6(h_t - h)/t^2 + 2\dot h/t$. If it is negative, the ship brakes its
climb at the end. This is the usual case: first up, then stop. The rocket does not have to push down
for this. It only has to push up by less than gravity takes.

**4.**

```text
Kourou: 463 m/s from the ground
Cape Canaveral: 408 m/s from the ground
from 28.58° into the plane of the equator: 3842 m/s
```

The ground at Kourou gives only 55 m/s more. The real reason for a launch near the equator is the
last number. A satellite from Cape Canaveral gets an orbit with 28.58 degrees, and the turn to the
equator costs half as much as the whole orbit. Clever paths make the turn far out, where satellites
are slow, and there it is much cheaper.

**5.**

```rust
for altitude in [200e3, 300e3, 400e3] {
    let climb = Climb {
        altitude,
        inclination: 28.6,
        steepest: 40.0,
    };
    let start = Start {
        place: [-80.7, 28.6],
        altitude: 100.0,
        speed: 150.0,
        climb: 5.0,
        attack: 6.0,
        ..Start::default()
    };
    let mut flight = start.begin(&orbiter)?;
    let bill = climb.fly(&mut flight, |_, _| ());
```

```text
from 200 to 400 km with two burns: 58 + 58 m/s
directly to 200 km: 9702 m/s, gravity 1483, steering 346, 196 x 208 km
directly to 300 km: 10046 m/s, gravity 1763, steering 482, 293 x 312 km
directly to 400 km: 10439 m/s, gravity 1997, steering 706, 391 x 411 km
```

Every 100 kilometers of a direct climb cost 350 to 400 m/s, more for gravity than for steering. The
engines have to hold the ship up while it is still slow, and the higher the goal, the more they push
upward instead of forward. The Hohmann transfer to 400 kilometers costs 116 m/s for the whole
difference. So go low first, become fast, and then coast upward. All real launches do this, and the
User Manual, too.

## Chapter 6

**1.** The kinetic energy is $v^2/2$ with 7,784 m/s, and the potential energy is $g R h/(R + h)$:

```text
30.3 + 1.9 = 32.2 MJ, 12.4 kg of water
```

Nearly everything is motion. An orbit is a speed and not a place, and so is the way back.

**2.** Write $x = \varrho H/(\beta\sin\gamma_E)$. Then $v = v_E e^{-x/2}$, and the deceleration is

$$
a = \frac{\varrho v^2}{2\beta} = \frac{v_E^2\sin\gamma_E}{2H}\enspace  x\thinspace e^{-x}.
$$

The function $x e^{-x}$ has its maximum $1/e$ at $x = 1$. This gives
$a _\text{max} = v_E^2\sin\gamma_E/(2eH)$. The speed there is $v_E e^{-1/2}$.

**3.**

```text
11.1 g
 100 kg/m²: hardest at 0.0019 kg/m³
 350 kg/m²: hardest at 0.0066 kg/m³
1500 kg/m²: hardest at 0.0284 kg/m³
```

The load does not care that the air of Mars is thin, because $H$ is not very different there. But
the density of the moment does. A light probe is braked high above the ground. A lander with 1500
kg/m² would need 0.028 kg/m³ for its hardest moment, and there is no such air on Mars, not even at
the ground. It arrives there faster than a rifle bullet. This is why it is so hard to land people on
Mars: heavy ships need engines, lift, or something very wide.

**4.**

```text
a nose of 3 m       345 kW/m², 1.00 times
a nose of 0.3 m    1091 kW/m², 3.16 times
twice the density   488 kW/m², 1.41 times
half the speed       43 kW/m², 0.12 times
```

The factors are $\sqrt{10}$, $\sqrt{2}$, and $1/8$. A ship that has lost half of its speed has lost
its problem with heat, although a quarter of the energy is still there.

**5.**

```rust
for longitude in [-60.0, -30.0, 0.0] {
    let mut flight = Start {
        place: [longitude, 0.0],
        heading: 35.6,
        altitude: 370e3,
        speed: 7390.0,
        notes: "TRIM 1",
        ..Start::default()
    }
    .begin(&orbiter)?;
    let mut home = Homecoming::new([-80.7, 28.6], 90e3);
    home.leave_orbit(&mut flight, 100.0);
    let around = flight.around();
    let [distance, direction] = home.bearing(around.place);
    let course = around.velocity.x.atan2(around.velocity.z);
    let aside = (distance / RADIUS).sin() * (direction - course).sin();
    flight.fly(6000.0, |flight| home.wish(flight));
```

```text
-60°:  2511 km beside the path, ends 91 km before the runway
-30°:  5188 km beside the path, ends 90 km before the runway
  0°:  7893 km beside the path, ends 2892 km before the runway
```

The Delta-glider can turn to a runway that is more than 5,000 kilometers beside its path. Nearly
8,000 are too many. The burn was planned as if the way were straight, and the turn to the side costs
too much of it. A pilot in this orbit waits: with every turn the Earth carries the runway 23 degrees
closer or farther. The Space Shuttle, with less lift, could reach some 2,000 kilometers to the side,
and so it had to wait more often.

## Chapter 7

**1.** A tile on level 6 is 45 degrees wide. $(151.2 + 180)/45 = 7.36$, so the column is 7.
$(90 + 33.9)/45 = 2.75$ gives the row 2. The parent has half of both, without the remainder:

```text
06/000002/000007, and its parent 05/000001/000003
```

**2.**

```text
2147483648 tiles, 282 TB; 1424 are there, one in 1.5 million
```

Most of the Earth has pictures only to level 10. The fine levels exist where somebody wants to land.

**3.** With twice the rows, a pixel is half as wide, so $\tau$ is half as large, too. Every ring of
tiles moves out to twice the distance and has four times the area, so we expect four times as many
tiles:

```text
1080 rows: τ = 0.442, 212 tiles
2160 rows: τ = 0.221, 716 tiles
```

It is a little less, because the outer rings of the old window ended at the horizon already, and
there is nothing behind it.

**4.**

```rust
/// The way from the top to a tile, one digit for each level.
fn quadkey(tile: Tile) -> String {
    let digits: Vec<_> = tile
        .ancestors()
        .filter(|tile| tile.parent().is_some())
        .map(|Tile { row, column, .. }| {
            char::from(b'0' + (2 * (row % 2) + column % 2) as u8)
        })
        .collect();
    digits.into_iter().rev().collect()
}
```

```text
1202132303023 the Vehicle Assembly Building
1202132303032 three kilometers to the east
1202022202022 just east of 90° west
0313133313133 just west of it
```

Neighbors usually begin with the same digits, and the longer this common part is, the closer they
are in the tree. That is useful for a file: if you sort tiles by their keys, neighbors are close to
each other on the disk. But it does not always work. On both sides of a line that divides a large
tile, the keys differ from the first digits on, even if the places are only 200 meters apart.

**5.**

```rust
/// How many different tiles an orbit needs, and how often one is read that was there
/// before, if only `kept` tiles are remembered.
fn orbit(pictures: &Archive, kept: usize) -> [usize; 2] {
    const MOMENTS: u32 = 100;
    let tilt = 51.6f64.to_radians();
    let mut memory: VecDeque<Tile> = VecDeque::new();
    let mut times_read: BTreeMap<_, usize> = BTreeMap::new();
    for moment in 0..=MOMENTS {
        let angle = TAU * f64::from(moment) / f64::from(MOMENTS);
        let latitude = (tilt.sin() * angle.sin()).asin();
        let longitude = (tilt.cos() * angle.sin()).atan2(angle.cos());
        // The Earth turns below the orbit, by 23 degrees in each round.
        let longitude = longitude - 23f64.to_radians() * angle / TAU;
        let tiles = viewer([longitude, latitude], 400e3, 1080.0).cover(|tile| {
            if pictures.has(tile) {
                Supply::Ready
            } else {
                Supply::Missing
            }
        });
        for tile in tiles {
            match memory.iter().position(|&known| known == tile) {
                Some(index) => {
                    memory.remove(index);
                }
                None => {
                    *times_read
                        .entry((tile.level, tile.row, tile.column))
                        .or_default() += 1
                }
            }
            memory.push_front(tile);
        }
        memory.truncate(kept);
    }
    let read: usize = times_read.values().sum();
    [times_read.len(), read - times_read.len()]
}
```

```text
300 kept: 1721 different tiles, 146 times one was read again
700 kept: 1721 different tiles, 39 times one was read again
2000 kept: 1721 different tiles, 0 times one was read again
```

With 300 tiles, there is hardly more room than for one picture, and a tile that leaves the picture
for a moment is lost. The 700 of our renderer are a good compromise. In the end all 1721 tiles would
fit into 226 megabytes, but the orbit after that one is over other countries.

## Chapter 8

**1.** The lines show the piece before, the middle one, and the one after:

```text
[0.0, 0.0, 0.0, 10.0]: -0.05 at 0.1, -0.62 at 0.5, from -0.74 to 0.00
[0.0, 0.0, 10.0, 10.0]: 0.64 at 0.1, 5.00 at 0.5, from 0.00 to 10.00
[0.0, 10.0, 10.0, 10.0]: 10.41 at 0.1, 10.62 at 0.5, from 10.00 to 10.74
```

The middle piece does not overshoot. Its neighbors do, by 0.74 on each side. The curve has to leave
the plain with the slope 5 that it has in the next point, so it takes a run-up. At a steep cliff,
the simulator has a small ditch at the foot and a small wall at the edge.

**2.** The points are the corners of squares, so nothing is farther from a point than half a
diagonal:

```text
level 10: 864 m to the next point, 725 m too low
level 11: 432 m to the next point, 363 m too low
```

On level 10, the error could be 725 meters. We found 480, so the summit has two thirds of the bad
luck that it could have. One level more would not solve the problem, only halve it.

**3.** At the edge, the slope would be the difference to only one neighbor. The tile on the other
side does the same with *its* neighbor, and gets another slope. The heights still agree, because
both tiles have the point on the edge. But the ground has a kink at every edge of a tile. A wheel
that rolls over it feels a jerk, always in the same places, along straight lines from north to south
and from east to west. And a ship that stands there on three legs would be tilted by a little more
when its center crosses the line.

**4.**

```rust
/// Places along a great circle from one place to another.
fn way(from: Place, to: Place, pieces: u32) -> impl Iterator<Item = Place> {
    let [from, to] = [from, to].map(DVec3::from);
    let axis = from.cross(to).normalize();
    let angle = from.angle_between(to);
    (0..=pieces).map(move |piece| {
        let turned = angle * f64::from(piece) / f64::from(pieces);
        Place::from(DQuat::from_axis_angle(axis, turned) * from)
    })
}
```

```text
-77.030°  -12.050°    160 m
-76.594°  -12.280°   1362 m
-76.157°  -12.509°   4190 m
-75.720°  -12.738°   4677 m
-75.281°  -12.965°   4582 m
-74.842°  -13.192°   4652 m
-74.402°  -13.419°   3656 m
-73.961°  -13.644°   3250 m
-73.520°  -13.869°   4119 m
-73.077°  -14.093°   4400 m
-72.634°  -14.316°   4750 m
-72.190°  -14.539°   3881 m
-71.745°  -14.760°   4180 m
-71.299°  -14.981°   4222 m
-70.852°  -15.200°   4758 m
-70.404°  -15.419°   3909 m
-69.955°  -15.637°   3821 m
-69.505°  -15.854°   3815 m
-69.054°  -16.071°   3815 m
-68.603°  -16.286°   3830 m
-68.150°  -16.500°   3799 m
```

Within 100 kilometers, the ground rises from the sea to more than 4000 meters. After that comes the
plateau of the Andes. The two lines with 3815 meters in the end are Lake Titicaca.

**5.**

```rust
/// How far a ship has to climb to be above everything that it will meet in the next 30
/// seconds, in meters, and how many places were asked. The heading is in radians.
fn climb(
    body: &CelestialBody,
    ship: Place,
    heading: f64,
    speed: f64,
) -> Option<(f64, u32)> {
    let relief = body.relief.as_ref()?;
    let height = ship.radius - body.radius;
    let level = relief.level(height - relief.ground(ship, height).elevation);
    let cell = Tile::size(level).to_radians() * body.radius / 256.0;
    let horizon = ship.horizon();
    let ahead = horizon.rotation * DVec3::new(heading.sin(), 0.0, heading.cos());
    let axis = DVec3::from(ship).normalize().cross(ahead);
    let places = (30.0 * speed / cell).ceil();
    let highest = (0..=places as u32)
        .map(|step| {
            let turned = f64::from(step) * cell / body.radius;
            let below = DQuat::from_axis_angle(axis, turned) * DVec3::from(ship);
            relief.ground(Place::from(below), height).elevation
        })
        .fold(f64::NEG_INFINITY, f64::max);
    Some((highest - height, places as u32 + 1))
}
```

```text
to Mount Everest from the south: 376 m, 1259 places
the other way: -1887 m, 1259 places
along the runway in Florida: -85 m, 1259 places
```

At 200 meters per second, 30 seconds are six kilometers. Close to the ground, one cell has 4.8
meters, and that makes more than a thousand questions. A real warning system would first ask a
coarse level that keeps the *highest* point of each cell instead of the one in the corner, and look
closer only where this is too high. That is the idea of our quadtree once more.

## Chapter 9

**1.** Both distances are $\sqrt{2Rh}$, one for your eye and one for the summit:

```text
from the beach: 5 km + 336 km = 341 km
from 11 km: 374 km + 336 km = 710 km
```

The air bends the light a little and adds some percent. In practice, haze ends the view much
earlier.

**2.** The Sun is behind you, so its light comes straight down. A face with the slope $\theta$
throws it aside by $2\theta$. At the angle $\gamma$ from the point below you, the light has to go
back to your eye with the angle $\beta$ from the vertical. A flat sea would need $\theta = \beta/2$.
On the ball, the vertical there is inclined by $\gamma$ already, and to the wrong side, so
$\theta = \gamma + \beta/2$. The slope $\sigma = 0.169$ is an angle of 9.6 degrees. With twice this
angle for $\theta$, a few steps of trial and error give

```text
faces of 19.2°, a spot of 1520 km; on a flat sea 2536 km
```

The curved Earth makes the spot much smaller, but it is still as wide as the way from Berlin to Rome
and a bit more. The bright spot in the picture of Chapter 7 has this size.

**3.**

```text
the horizon is 2431 m away, and hides 1.9 m of a rim at 5 km
```

The horizon of an astronaut is a walk of half an hour away. Of the rim they saw all but the lowest
two meters. But without air and without trees, they could not say whether it was a high wall far
away or a low one nearby. The crews of Apollo misjudged distances again and again.

**4.** The circle in which a mountain can be seen depends on the height of the mountain. So the
function begins with the horizon of a ball, looks for the highest place there, makes the circle
larger for this mountain, and looks again:

```rust
/// The highest mountain that can look over the horizon, in meters above the ground below
/// the eye. A higher one can be farther away, so the circle grows until nothing changes.
fn highest(body: &CelestialBody, viewer: &Viewer) -> Option<f64> {
    const DIRECTIONS: u32 = 48;
    const RINGS: u32 = 24;
    let relief = body.relief.as_ref()?;
    let to_horizon = |height: f64| (viewer.ground / (viewer.ground + height)).acos();
    let eye = to_horizon((viewer.eye.length() - viewer.ground).max(1.0));
    let aside = viewer.eye.normalize().any_orthonormal_vector();
    let mut highest = 0.0_f64;
    loop {
        let reach = eye + to_horizon(highest);
        let rings = (1..=RINGS).flat_map(|ring| {
            let angle = reach * f64::from(ring) / f64::from(RINGS);
            (0..DIRECTIONS).map(move |direction| {
                [angle, TAU * f64::from(direction) / f64::from(DIRECTIONS)]
            })
        });
        let heights = rings.map(|[angle, direction]| {
            let axis =
                DQuat::from_axis_angle(viewer.eye.normalize(), direction) * aside;
            let place = Place::from(DQuat::from_axis_angle(axis, angle) * viewer.eye);
            // As coarse as from an altitude of 100 kilometers.
            body.radius + relief.ground(place, 1e5).elevation - viewer.ground
        });
        let found = heights.fold(highest, f64::max);
        if found <= highest {
            return Some(highest);
        }
        highest = found;
    }
}
```

```text
Florida,   100 m: 704 tiles for mountains of 9000 m, 474 for 33 m
Florida, 10000 m: 525 tiles for mountains of 9000 m, 458 for 77 m
Nepal,   100 m: 713 tiles for mountains of 9000 m, 666 for 4321 m
Nepal, 10000 m: 526 tiles for mountains of 9000 m, 501 for 4328 m
```

In Florida, a third of all tiles near the ground is saved, and in Nepal almost nothing. A few
hundred places are easily answered from the tiles in memory, but the function can miss a sharp
summit between two of them. Our renderer prefers the tiles that it does not need.

**5.**

```rust
/// The largest error in the middle of a cell, in pixels, if each tile is a net of so many
/// cells: that of the ball, and that of the mountains.
fn errors(
    body: &CelestialBody,
    viewer: &Viewer,
    tiles: &[Tile],
    cells: u32,
) -> Option<[f64; 2]> {
    let relief = body.relief.as_ref()?;
    let mut largest = [0.0_f64; 2];
    for &tile in tiles {
        let pixel = 0.00086 * viewer.distance(tile).max(1.0);
        let cell = Tile::size(tile.level) / f64::from(cells);
        let round = (cell.to_radians() * body.radius).powi(2) / (4.0 * body.radius);
        let heights = relief.below(tile)?;
        let [west, south] = tile.southwest();
        let height = |column: f64, row: f64| {
            let place = Place {
                longitude: (west + column * cell).to_radians(),
                latitude: (south + row * cell).to_radians(),
                radius: body.radius,
            };
            heights.ground(place, body.radius).elevation
        };
        let squares =
            (0..cells).flat_map(|row| (0..cells).map(move |column| (column, row)));
        let rough = squares.map(|(column, row)| {
            let [x, y] = [column, row].map(f64::from);
            // The two triangles of a cell meet in the line between two corners.
            let flat = (height(x, y) + height(x + 1.0, y + 1.0)) / 2.0;
            (height(x + 0.5, y + 0.5) - flat).abs()
        });
        largest[0] = largest[0].max(round / pixel);
        largest[1] =
            rough.fold(largest[1], |largest, error| largest.max(error / pixel));
    }
    Some(largest)
}
```

```text
Florida, 16 cells: 0.4 million triangles, the ball 0.012, mountains 12.7 pixels
Florida, 32 cells: 1.5 million triangles, the ball 0.003, mountains 5.2 pixels
Florida, 64 cells: 5.9 million triangles, the ball 0.001, mountains 2.2 pixels
Nepal, 16 cells: 0.4 million triangles, the ball 0.012, mountains 12.5 pixels
Nepal, 32 cells: 1.5 million triangles, the ball 0.003, mountains 5.5 pixels
Nepal, 64 cells: 5.9 million triangles, the ball 0.001, mountains 3.0 pixels
```

The ball does not matter at all, the mountains do. Each doubling of the cells halves the error and
costs four times the triangles. With 32 cells, every corner has exactly one point of the height
data, because a tile of heights with 256 cells belongs to $8 \times 8$ pictures. With 64 we would
draw curves that nobody measured. So 32 it is. The errors of a few pixels are the worst ones in the
whole landscape, on ridges near the eye.

## Chapter 10

**1.** The depth is proportional to the weight:

```text
glider on Moon: nose 0.4 cm, main 1.8 cm
glider on Earth: nose 2.2 cm, main 10.9 cm
glider on Jupiter: nose 5.5 cm, main 27.6 cm
ShuttlePB on Moon: nose 4.3 cm, main 2.9 cm
ShuttlePB on Earth: nose 26.3 cm, main 17.5 cm
ShuttlePB on Jupiter: nose 66.4 cm, main 44.3 cm
```

On a planet like that, a full ShuttlePB would sink in by about half a meter, and the ends of its
fins would touch the ground already.

**2.** Let $N_n$ and $N_m$ be the weights on the nose wheel and on the main wheels. The forces give
$N_n + N_m = mg$. The torques about the center of mass give $10\thinspace N_n = 1\thinspace N_m + 2.5\thinspace \mu N_m$.
Together, $N_m = 10\thinspace mg/(11 + 2.5\mu)$, and the ship slows down with $\mu N_m/m$:

```text
μ = 3: main wheels 0.54 of the weight, 15.9 m/s², 314 m
μ = 0.8: main wheels 0.77 of the weight, 6.0 m/s², 829 m
```

The simulator needed 329 meters. It is longer because friction becomes weak in the end, and because
the wing still carries a part of the ship in the beginning. The second line is for real rubber.

**3.** Solve the formula of the chapter for the angle: $\tan\alpha = \mu\sqrt{0.1 \cdot 0.03}$.

```text
glider with brakes: 9.3°
glider without brakes: 0.6°
ShuttlePB: 3.1°
```

For the glider without brakes, 0.19 is the mean of its wheels, weighted with what they carry. If you
want to stand in the mountains, turn the ship across the slope. To the side its $\mu$ is 3, and it
needs no brakes.

**4.** To turn over, the ship has to climb over the wheels of one side, until its center is above
them. The first line of the output is the speed with exactly this energy. Then the simulator:

```rust
for speed in [5.0, 10.0, 15.0, 20.0, 30.0, 40.0, 50.0] {
    let mut flight = Start {
        place: Parked::default().place,
        altitude: 4.0 + 2.47,
        speed,
        notes: "GEAR 1 0",
        ..Start::default()
    }
    .begin(&orbiter)?;
    flight.turn(|attitude| {
        attitude.0.attitude *= DQuat::from_rotation_y(90f64.to_radians());
    });
    let mut most = 0.0_f64;
    for _ in 0..1000 {
        flight.wait(0.01, 0.01);
        most = most.max(flight.around().angles.bank.abs());
    }
    let bank = flight.around().angles.bank.abs();
    println!(
        "  {speed:4.1} m/s sideways: leans over by {:.1}°, and lies at {:.1}°",
        most.to_degrees(),
        bank.to_degrees()
    );
}
```

```text
the center has to rise by 1.81 m, which takes 6.0 m/s
 5.0 m/s sideways: leans over by 1.7°, and lies at 0.0°
10.0 m/s sideways: leans over by 3.6°, and lies at 0.0°
15.0 m/s sideways: leans over by 22.0°, and lies at 0.0°
20.0 m/s sideways: leans over by 33.2°, and lies at 0.0°
30.0 m/s sideways: leans over by 180.0°, and lies at 180.0°
40.0 m/s sideways: leans over by 180.0°, and lies at 180.0°
50.0 m/s sideways: leans over by 179.7°, and lies at 0.0°
```

It needs much more than 6 meters per second. The estimate assumes that the wheels are nailed to the
runway, and that the whole energy goes into the climb. In fact most of it becomes heat, because the
ship slides. With 20 meters per second it leans on the end of its wing and falls back. With 30 it
lies on its back. With 50 it goes all the way around and stands on its wheels again, which looks
better than it is.

**5.**

```rust
/// A foot that knows where it stands. It pulls back to this place, in m/s², but not
/// harder than its grip. If it would have to, the place slides along.
fn remember(grip: f64) -> impl FnMut(f64, f64) -> f64 {
    const SPRING: f64 = 100.0;
    const DAMPER: f64 = 20.0;
    let mut place = 0.0;
    move |speed, way| {
        let wanted = -SPRING * (way - place) - DAMPER * speed;
        let friction = wanted.clamp(-grip, grip);
        if friction != wanted {
            place = way + (friction + DAMPER * speed) / SPRING;
        }
        friction
    }
}

/// The way of a block down a slope in two minutes, in meters.
fn slide(pull: f64, mut friction: impl FnMut(f64, f64) -> f64) -> f64 {
    const STEP: f64 = 0.001;
    let steps = 0..120_000;
    let [_, way] = steps.fold([0.0, 0.0], |[speed, way], _| {
        let speed = speed + (pull + friction(speed, way)) * STEP;
        [speed, way + speed * STEP]
    });
    way
}
```

```text
the law of the chapter: 11.37 m
with a memory: 0.0045 m
with a memory and μ = 0.2: 1035 m
```

With a memory, the block moves by half a centimeter, until the spring is long enough, and stands
there forever. If the grip is too small, the block slides like any other, here down half a mountain.
Many simulators of cars and robots do it this way. The price is that the state of a ship gets
longer: every foot has to remember a place, also in the saved scenario.

## Chapter 11

**1.** Seen from the common center, all energy of two bodies is $\frac{1}{2}\thinspace m\thinspace v^2$ with the
closing speed $v$ and the reduced mass $m = m_1 m_2/(m_1 + m_2)$. The masses do not change, and the
speed becomes $ev$. So $e^2 = 4$ percent are left, for every pair of masses:

```text
masses 1:1: 0.6000 and 0.4000 m/s, 4.0 % of the energy
masses 1:1000: 1.1988 and 0.9988 m/s, 4.0 % of the energy
```

What changes is who gets the energy. In the second line a heavy body hits a light one, which had
been at rest. It throws it away with $1 + e$ times its own speed and hardly slows down. This is how
a tennis racket works.

**2.** An impulse $J$ at the distance $s$ ahead of the center gives the ship the velocity $J/m$ and
the spin $Js/(mk^2)$, where $k^2$ is the moment of inertia per kilogram. A point at the distance $x$
behind the center gets $J/m\cdot(1 - sx/k^2)$. This is zero for $s = k^2/x$. For a thin rod of the
length $L$, $k^2 = L^2/12$ and $x = L/2$, so $s = L/6$. For the tail of the glider, ten meters
behind the center:

```rust
// A heavy stone comes down on the glider.
let glider = Solid {
    mass: 24_500.0,
    inertia,
    state: StateVector::default(),
    turning: Turning::default(),
};
for ahead in [0.0, hit_at, 5.0] {
    let place = DVec3::Z * ahead;
    let stone = Solid {
        mass: 1000.0,
        state: StateVector {
            position: place + DVec3::Y,
            velocity: DVec3::NEG_Y,
        },
        ..glider
    };
    let hit = Hit {
        normal: DVec3::Y,
        depth: 0.0,
        place,
    };
    let [kick, _] = bounce([&glider, &stone], &hit, Grip::HULLS, 0.01);
    let speed = |z: f64| (kick.velocity + (DVec3::Z * z).cross(kick.spin)).y;
    println!(
        "  {ahead:.2} m: the nose gets {:6.3} m/s, the tail {:6.3} m/s",
        speed(-tail),
        speed(tail)
    );
}
```

```text
k² = 15.5 m², hit 1.55 m ahead
0.00 m: the nose gets -0.047 m/s, the tail -0.047 m/s
1.55 m: the nose gets -0.094 m/s, the tail  0.000 m/s
5.00 m: the nose gets -0.187 m/s, the tail  0.099 m/s
```

A glider is not a rod. Its engines and tanks are near the center, so $k^2$ is small, and the point
is only one and a half meters ahead.

**3.** The motion across the plane of the orbit is a pendulum with the period of the orbit
(Volume 2, Chapter 13). The capsule comes back to the plane after half a revolution, with the same
0.1 m/s in the other direction. There is the lorry:

```rust
for ghosts in [true, false] {
    let (away, push) = (DVec3::Y * 3.1, DVec3::Y * 0.1);
    let mut pair = Pair::new(&orbiter, ["ShuttlePB", "Carina"], away, push)?;
    let world = pair.flight.app.world_mut();
    world.resource_mut::<Collisions>().enabled = !ghosts;
    let mut touched = false;
    println!("  ghosts: {ghosts}");
    for second in 1..=5820 {
        let before = pair.sums().velocity;
        advance(pair.flight.app.world_mut(), 1.0);
        let now = pair.sums();
        let jump = now.velocity.distance(before);
        if jump > 0.01 && !touched {
            touched = true;
            println!(
                "    {:.1} minutes: they touch, {:.2} m away, {:.3} -> {:.3} m/s",
                f64::from(second) / 60.0,
                now.away.length(),
                before.y,
                now.velocity.y
            );
        }
        if second == 5820 {
            println!("    after 97 minutes: {:.0} m away", now.away.length());
        }
    }
}
```

```text
ghosts: true
  after 97 minutes: 2 m away
ghosts: false
  47.5 minutes: they touch, 3.05 m away, -0.100 -> -0.002 m/s
  after 97 minutes: 235 m away
```

They touch when the centers are three meters apart, as at the beginning. That is a little before
half of the 97 minutes. In a world of ghosts the capsule flies through the lorry at this moment, and
comes back to its place at the end. With collisions the bump changes its orbit a little, and that is
enough to carry it away along the orbit. Next time, push forward.

**4.** A polygon grows where a new corner is farther out than its nearest side:

```rust
/// The corner of `a - b` that is farthest in a direction.
fn farthest(a: &[DVec2], b: &[DVec2], direction: DVec2) -> DVec2 {
    let end = |body: &[DVec2], direction: DVec2| {
        let along = |corner: &DVec2| corner.dot(direction);
        let corners = body.iter().copied();
        corners.max_by(|one, other| along(one).total_cmp(&along(other)))
    };
    end(a, direction).unwrap_or_default() - end(b, -direction).unwrap_or_default()
}

/// How `b` can leave `a` on the shortest way, or `None` if they do not touch.
fn way_out(a: &[DVec2], b: &[DVec2]) -> Option<DVec2> {
    // Begin with two corners at opposite ends, and give the polygon both of its sides.
    let mut corners = vec![farthest(a, b, DVec2::X), farthest(a, b, DVec2::NEG_X)];
    loop {
        // The nearest side, with its normal to the outside. The corners go around to the
        // left, so the outside is on the right.
        let next = corners.iter().cycle().skip(1);
        let sides = corners.iter().zip(next).map(|(&from, &to)| {
            let normal = -(to - from).perp().normalize();
            (normal, normal.dot(from))
        });
        let (index, (normal, distance)) = sides
            .enumerate()
            .min_by(|(_, (_, one)), (_, (_, other))| one.total_cmp(other))?;
        let corner = farthest(a, b, normal);
        if corner.dot(normal) < distance + 1e-9 {
            // Nothing is beyond this side. If the origin is, they are apart.
            return (distance >= 0.0).then_some(normal * distance);
        }
        corners.insert(index + 1, corner);
    }
}
```

```text
B has to go [0.903, -0.169], 0.918 m
0.99 of it: they touch: true
1.01 of it: they touch: false
```

This function does not need GJK at all. It begins with a polygon of two corners, whose two sides lie
on each other, and the origin may be outside of it. If the nearest side is final and has a negative
distance, the origin is beyond it, and the bodies are apart. In space one could do the same. GJK is
faster, because it stops as soon as it knows the answer.

**5.** Both have about 7.7 kilometers per second, and they overlap while their centers are less than
ten meters apart, on the one side or the other. That is a way of 20 meters:

```text
1.30 ms, 770 steps per second
```

This is the reason to sweep.

## Chapter 12

**1.** The fall is $h = d^2/2R$, so $d = \sqrt{2Rh}$:

```text
Earth    3570 m
Moon     1864 m
Mars     2604 m
Phobos    149 m
```

The formula says 149 meters for Phobos, and it is right for a ball of that radius. But Phobos is no
ball. It is a potato of 27 by 22 by 19 kilometers, and its craters are deeper than that. Whoever
builds there needs the terrain and not the radius.

**2.** With $v = v_0 + g s$ a zone takes $\ln(v_1/v_0)/g$, where $g$ is the difference of the speeds
divided by the length of the zone, here 190 meters. The cabin stops ten meters before the end of the
rail:

```rust
/// The seconds that a train needs for its slow zone if it is this slow at the stop, and
/// for the way between both zones.
fn ride(length: f64, slowest: f64) -> [f64; 2] {
    const TOP: f64 = 50.0;
    const ZONE: f64 = 200.0;
    const STOP: f64 = 10.0;
    let growth = (TOP - slowest) / (ZONE - STOP);
    [(TOP / slowest).ln() / growth, (length - 2.0 * ZONE) / TOP]
}
```

```text
the rail has 1260.0 m
slowest    1 m/s: 47.5 s, 15.2 s in each slow zone
slowest  0.1 m/s: 64.5 s, 23.7 s in each slow zone
slowest 0.01 m/s: 81.9 s, 32.4 s in each slow zone
```

At 50 m/s all the way, the 1,240 meters between the stops would take less than 25 seconds. So the
slow zones cost nearly half of the trip. Every time the slowest speed becomes ten times smaller,
each zone takes 8.5 seconds longer. For a train that really stops, this goes on forever.

**3.** The program knows the corners in the axes of the base. The picture needs those of the
building, so we turn them back:

```rust
/// Gives the front and the back of a barrel a picture. Its width is half a picture, as on
/// the other buildings.
fn paint(front: &mut Part, stand: &Stand) {
    for corner in &mut front.corners {
        // Back into the axes of the building.
        let away = corner.place - stand.place;
        let (sin, cos) = stand.turn.sin_cos();
        let x = away.x * cos + away.z * sin;
        let across = 0.5 + x / stand.size.x;
        // The top of a picture is 0.
        corner.picture = DVec2::new(across, 1.0 - away.y / stand.size.y);
    }
}
```

```text
[0.000, 1.000]
[0.146, 0.457]
[0.317, 0.116]
[0.500, 0.000]
[0.683, 0.116]
[0.854, 0.457]
[1.000, 1.000]
```

The seven corners of the back wall begin on the lower left side of the picture, go up along the
arch, and end on the lower right side. In the library, `front` could do the same while it makes the
corners. It already gets the place on the picture for each of them.

**4.** The ground at the four corners, compared with the ground at the center:

```rust
/// How far the lowest corner of the ground below a building is under its middle.
fn gap(site: &Site, stand: &Stand, height: impl Fn(Place) -> f64) -> f64 {
    let half = stand.size / 2.0;
    let ground = |x: f64, z: f64| {
        let corner = stand.turned(DVec3::new(x * half.x, 0.0, z * half.z));
        height(site.below(stand.place + corner))
    };
    let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    let lowest = corners
        .map(|(x, z)| ground(x, z))
        .into_iter()
        .reduce(f64::min);
    ground(0.0, 0.0) - lowest.unwrap_or_default()
}
```

```text
10.2 m  Brighton Beach, a house of 44 by 12 m at -1350 -690
 9.3 m  Brighton Beach, a house of 95 by 12 m at -1315 -775
 3.8 m  Brighton Beach, a house of 40 by 30 m at -1186.5 -685
 2.1 m  Cape Canaveral, a house of 17 by 65 m at 42 576
 1.7 m  Doberai, a house of 40 by 80 m at 20 -40
28 of 591 are more than a meter in the air
```

The three worst buildings are the ones at the far end of the monorail of Brighton Beach. They were
built when the Moon was smooth, and now one end of a hall is as high in the air as a house with
three floors. Few others have this problem.

**5.** A base on the highest mountain of the Earth, with two typing errors:

```text
Top of the World: 3 objects
line 12: `HIGHT 5` means nothing
line 14: `LAPD1` means nothing
line 15: `POS 60 0 0` means nothing
```

The tank is there, with its usual number of sides, and so is the second pad. Only the pad with the
wrong name is missing. The pad that is left gets the number 1, because the reader counts what it
knows.

## Chapter 13

**1.** The ship is above the horizon of the beacon if $\cos(d/R) = R/(R+h)$, so
$h = R/\cos(d/R) - R$:

```text
so high does a ship have to be to see a beacon
    30 km       71 m
   130 km     1327 m
   270 km     5726 m
   500 km    19671 m
from 10 km one sees it at 357 km
```

An airliner at 10 kilometers hears nothing beyond 357 kilometers, however strong the beacon is. In
Orbiter it would hear `KSCX` at 500. For a runway the difference does not matter: 71 meters are
enough at the end of its range.

**2.** Our program writes `ILS Rwy 00`, like the original. In the real world this runway is number
36:

```rust
/// The number of a runway: its course in tens of degrees, from 01 to 36.
fn number(course: f64) -> u32 {
    // North is 36 and not 0.
    match (course.to_degrees() / 10.0).round() as u32 % 36 {
        0 => 36,
        number => number,
    }
}
```

```text
runways with another name
  of 14 runways
  2°: 36  94.9°: 09  355°: 36  359.9°: 36
```

None of the 14 runways with a transmitter points to the north, and so nobody has noticed. The `% 36`
is there for courses between 355 and 360 degrees, which are 36 already.

**3.** The steep path leads to the lamps, 2,000 meters before the runway. The bar has to measure the
angle from there:

```rust
/// How much higher than the steep path a ship is, in degrees, seen from the place to
/// which this path leads.
fn above_the_beam(spot: Spot, height: f64) -> f64 {
    let [end, slope] = STEEP;
    height.atan2(spot.ahead - end).to_degrees() - slope
}
```

```text
above the 4° of the HSI, and above the beam to the lamps
  320 s  12.51 km  +13.0°  -0.01°
  340 s   9.48 km  +12.0°  -0.01°
  360 s   6.64 km  +10.3°  +0.00°
  380 s   3.97 km   +6.2°  -0.02°
```

With such a bar, the pilot of this chapter would have had it exactly in the middle. Behind the lamps
it has to change to the flat path, with 1.5 degrees and the other place.

**4.** We begin with a guess, look how wrong both bearings are there, and find out with two small
steps how the errors change. For a small area this is a system of two linear equations with two
unknowns. Its solution is a better guess. This is Newton's method (Volume 1, Chapter 6) with two
numbers instead of one:

```rust
/// The place from which two stations are seen in these directions.
fn locate(stations: [Place; 2], bearings: [f64; 2]) -> Place {
    let place = |guess: DVec2| Place {
        longitude: guess.x,
        latitude: guess.y,
        radius: RADIUS,
    };
    // How wrong the bearings are, if we are there.
    let error = |guess: DVec2| {
        let [one, two] =
            stations.map(|station| Fix::new(place(guess), station).bearing);
        let away = |angle: f64| (angle + PI).rem_euclid(TAU) - PI;
        DVec2::new(away(one - bearings[0]), away(two - bearings[1]))
    };
    // Between the stations, a little to the west.
    let middle = |of: fn(Place) -> f64| stations.map(of).iter().sum::<f64>() / 2.0;
    let mut guess = DVec2::new(middle(|at| at.longitude), middle(|at| at.latitude));
    guess.x -= 0.02;
    for _ in 0..10 {
        // A small step to the east and one to the north say how the errors change.
        const STEP: f64 = 1e-6;
        let now = error(guess);
        let change =
            [DVec2::X, DVec2::Y].map(|axis| (error(guess + axis * STEP) - now) / STEP);
        guess -= DMat2::from_cols(change[0], change[1]).inverse() * now;
    }
    place(guess)
}
```

```text
where two bearings meet
  -79.5° 25.5°: KSCX 343°, UHA 228°, wrong by 0 m, rounded 1.8 km
    -83° 26°: KSCX  41°, UHA 171°, wrong by 0 m, rounded 5.0 km
  -81.6° 25.6°: KSCX  18°, UHA 198°, wrong by 0 m, rounded 18.1 km
```

With exact bearings the place is exact, too. Half a degree of rounding makes a few kilometers, and
18 kilometers for the last ship. It is nearly on the line between both beacons, where both bearings
say the same, and the place on this line remains open. Navigators look for two stations that are
seen at a right angle.

**5.** The Earth turns by a quarter of a degree per minute. A plane with the same inclination, but
turned by the angle $\Delta\Omega$ around the pole, is the angle $\theta$ away, with
$\cos\theta = \cos^2 i + \sin^2 i\cos\Delta\Omega$:

```rust
let turn = minutes * 60.0 / 86_164.1 * TAU;
let (sine, cosine) = 51.6_f64.to_radians().sin_cos();
let between = (cosine * cosine + sine * sine * f64::cos(turn)).acos();
let cost = 2.0 * 7.7e3 * (between / 2.0).sin();
```

```text
if one starts too late into a plane of 51.6°
   1 min: the Earth turns  0.25°, the planes differ by  0.20°,    26 m/s
   5 min: the Earth turns  1.25°, the planes differ by  0.98°,   132 m/s
  10 min: the Earth turns  2.51°, the planes differ by  1.96°,   264 m/s
  60 min: the Earth turns 15.04°, the planes differ by 11.77°,  1580 m/s
```

Ten minutes cost as much as going from a low orbit to one that is 470 kilometers higher. After an
hour no ship could pay for it. This is why rockets to a space station start at a second and not at
an hour.

**6.** The pilot can do a lot:

```text
from other distances
  before the base   surplus   touches the ground
            10 km   25.7 km        524 m behind the beginning of the runway
            30 km   17.7 km        527 m behind the beginning of the runway
            60 km    5.1 km        525 m behind the beginning of the runway
            90 km    2.1 km        524 m behind the beginning of the runway
           130 km   -6.6 km        529 m behind the beginning of the runway
           170 km  -23.7 km        528 m behind the beginning of the runway
           180 km  -28.0 km        528 m behind the beginning of the runway
           190 km  -32.3 km       4758 m before it
```

Even ten kilometers from the base, at a height of 26, the ship gets rid of its energy: it dives into
dense air with open brakes. On the other side, a negative surplus does not mean that all is lost.
The plan counts with half-open brakes. Closed ones make the glider much better, and up to 180
kilometers it still arrives. At 190 kilometers this is not enough any more, and it lands almost five
kilometers before the runway, in the marsh.

## Chapter 14

**1.** The distance is $\ln 50 / \beta$, and $\beta$ counts everything that is lost, in the gas and
in the haze:

```text
1. how far a dark mountain can be seen, in km
   haze       red  green   blue
   none       807    341    137
   as here    145    116     77
   10 times    17     17     16
```

In pure air you would see mountains in red light at 800 kilometers, if the Earth were flat. The haze
makes 116 kilometers of 341 in green, and with ten times as much of it 17 are left, for all colors
alike. Then the view is not blue any more but white.

**2.** At the sea it is deep orange, with almost no blue left. The other two have most of the air
below them:

```text
2. the part of the Sun's light at an elevation of 2°
   sea        0.2152  0.0630  0.0058
   Everest    0.6754  0.3692  0.2071
   airliner   0.7107  0.4144  0.2939
```

**3.** The lowest point of the ray rises by 2.5 kilometers per second:

```text
3. sunrise in an orbit at 400 km
   lowest point of the ray   seconds   red   green    blue
                 0 km           0.0    0.0004  0.0000  0.0000
                10 km           3.9    0.3082  0.0523  0.0060
                20 km           7.8    0.4960  0.1510  0.2000
                30 km          11.8    0.7505  0.4546  0.6058
                50 km          19.9    0.9925  0.9824  0.9567
               100 km          41.2    1.0000  1.0000  1.0000
```

After 4 seconds the light is deep red, after 12 it is pink, and after 20 it is nearly white.
Look at the line for 20 kilometers. There is more blue than green in it: this ray goes through the
layer of ozone, which swallows green and red light but hardly any blue. In our model such a ray is
purple.

**4.** With five times as much air the sky is brighter and still blue. With twenty times as much it
is white with a touch of green:

```text
4. the sky straight up with more air, for a Sun at 60°
      1 times    0.0325  0.0514  0.1024
      5 times    0.0893  0.1662  0.2945
     20 times    0.2402  0.3151  0.1967
```

Blue light is scattered so often that most of it goes back into space or is lost on the way down.
Red light is scattered for the first time, and now it arrives.

**5.** Without ozone the sky above you would be pale, almost white with a touch of green:

```text
5. the sky straight up, for a Sun at −4°
   with ozone   0.6091  0.4294  1.0000
   without      0.7761  0.9331  1.0000
```

The sky of the day is blue because of the molecules. The blue of the late evening is mostly the work
of ozone. The light comes from the side then, through hundreds of kilometers of the ozone layer, and
loses its green and orange there.

## Chapter 15

**1.** If one disk is completely in front of the other, the part that it covers is the square of the
ratio of their radii. A Moon that is far away looks 7 percent smaller than the Sun, and a ring of 13
percent of the light remains. That is an annular eclipse. On Mars there is never anything else:

```text
1. in the middle of an eclipse
   in front of the Sun    its size   light that is left
   the Moon, near           1.067           0.0 %
   the Moon, far away       0.933          12.9 %
   Phobos, from Mars        0.608          63.1 %
```

**2.** The place has to move until the Sun has changed by its whole diameter, 0.53 degrees. At the
height $h$ this is $2\alpha_s h$:

```text
2. the shadow of a wing of 18 m
   altitude    soft edge   black part
        2 m      0.02 m       18.0 m
       20 m      0.19 m       17.8 m
      200 m      1.86 m       16.1 m
     1000 m      9.30 m        8.7 m
     2000 m     18.60 m        0.0 m
```

On the runway the shadow is sharp, and at 200 meters its edge is two meters wide. At 2,000 meters
nobody on the ground sees the whole Sun behind the wing. There is no black shadow any more, only a
place that is a little less bright.

**3.** The faster the ship goes around, the shorter it is:

```rust
let from_center = earth.radius + altitude * 1000.0;
let turn = (mass / from_center.powi(3)).sqrt();
let edge = 2.0 * SUN / turn;
let night = 2.0 * (earth.radius / from_center).asin() / turn;
```

```text
3. from the day into the night
    altitude    the edge   the night   all around
      200 km      7.8 s    37.2 min      1.5 h
      400 km      8.2 s    36.0 min      1.5 h
    20200 km     63.8 s    55.4 min     12.0 h
    35786 km    127.5 s    69.3 min     23.9 h
   378000 km   3510.3 s   208.6 min    658.8 h
```

For a television satellite it takes two minutes, and for the Moon an hour. Note the nights. A low
ship is in the dark for more than a third of its time, and a television satellite for 5 percent of
it, and only on the days when its orbit passes through the shadow at all.

**4.** The Earth's clouds in the file move with a gale, and those of Venus faster than any
hurricane. The real clouds of Venus are as fast as that:

```text
4. the wind of the clouds at the equator
   Earth  once around in  23.1 days,   20.0 m/s
   Venus  once around in   4.0 days,  111.0 m/s
   Triton once around in   5.7 days,   17.5 m/s
```

**5.** Let the Sun be at the angle $\eta$ over the rings, and let $\varphi$ be the angle on the
circle, counted from the point opposite the Sun. For a circle with the radius $r$, in radii of the
planet, the condition is $r^2(1-\cos^2\varphi\cos^2\eta) < 1$. So the piece is in the dark as long
as

$$
\cos\varphi > \frac{\sqrt{1-1/r^2}}{\cos\eta}.
$$

```rust
let cosine = (1.0 - edge.powi(-2)).sqrt() / height.to_radians().cos();
let part = cosine.min(1.0).acos() / PI;
```

```text
5. how long a piece of Saturn's rings is in the dark, in minutes
    radii   once around   Sun at 0°     15°   26.7°
    1.278        5.8 h          99      96      88
    1.600        8.1 h         104      97      78
    2.000       11.3 h         113      99      53
    2.200       13.0 h         117      99      19
    2.407       14.9 h         122      97       0
```

If the right side is larger than 1, there is no such angle. That is the case for the outer edge as
soon as $\sin\eta > 1/r$, and for $r = 2.407$ this means 24.5 degrees. In May 2017 the Sun was
higher than that. The shadow, a cylinder with the radius of the planet, cuts the plane of the rings
in an ellipse, and its far end was only $1/\sin\eta = 2.2$ radii away.

**6.** The function is `ember` with one more factor:

```rust
/// The light that is bent to a place in the shadow, if clouds stop every ray that comes
/// lower than this.
fn above(sky: &Sky, eclipse: Eclipse, clouds: f64) -> Colors {
    let Mixture { radius, top, .. } = sky.mixture;
    let Eclipse {
        distance,
        sun,
        apart,
    } = eclipse;
    let rings = (0..400).map(|step| {
        let lowest = top * (f64::from(step) / 400.0).powi(2);
        let next = top * (f64::from(step + 1) / 400.0).powi(2);
        let seen_at = (radius + lowest) / distance;
        let from = seen_at - sky.mixture.bending(lowest);
        let reach = (from * from + apart * apart - sun * sun)
            / (2.0 * from.abs() * apart).max(1e-12);
        let share = reach.clamp(-1.0, 1.0).acos() / PI;
        let part = (radius + lowest) / (radius + top);
        let grazing = Sight {
            altitude: top,
            up: -(1.0 - part * part).sqrt(),
        };
        let size = 2.0 * seen_at * ((next - lowest) / distance) / (sun * sun);
        sky.thinned(grazing) * share * size * f64::from(u8::from(lowest >= clouds))
    });
    rings.sum()
}
```

```text
6. clouds at the edge of the Earth, and the light in the shadow
   their top      in the middle       at 2300 km
        0 km     9.4 magnitudes   8.9 magnitudes
        2 km     9.6 magnitudes   8.9 magnitudes
        3 km    10.1 magnitudes   9.0 magnitudes
        4 km            nothing   9.1 magnitudes
        6 km            nothing   9.5 magnitudes
```

Clouds up to 4 kilometers make the middle of the shadow black, because only the lowest rays are bent
that far. In reality some rays find a gap, and some light is scattered into the shadow. So the color
and the brightness of an eclipse tell what the weather was like along the edge of the Earth. After
large eruptions of volcanoes, with dust at 20 kilometers, the Moon has almost disappeared.

## Chapter 16

**1.** The density falls by the factor $e$ every 7.2 kilometers, so the altitude is
$7.2 \ln(1.225/0.0001)$:

```text
1. where the trail ends
   with 7.2 km for a factor of 2.718: 68 km, and in the table 69 km
```

It is almost the altitude in the table, although the real air is not the same everywhere.

**2.** After a long time $e^{-kt}$ is zero, and $v_0/k$ remains. Half of the way is done when
$e^{-kt}$ is one half:

```text
2. how far a puff flies
   50 m/s / 2 per second = 25 m, half of it after 0.35 s
```

The slowdown does not change how far the puff flies in the first moments, only when it stops. At
three seconds it stands still in the air, and only the ship moves away from it.

**3.** Each of $n$ puffs has $1 - 0.3^{1/n}$:

```text
3. four thin puffs
    1 of them, 0.700 each: together 0.70
    4 of them, 0.260 each: together 0.70
   40 of them, 0.030 each: together 0.70
   the trail at 200 m/s: 4 puffs over every place
```

The result is the same, and forty puffs would even look smoother. But every point of the picture
that the trail covers must be painted forty times instead of four times. For smoke this is the real
price. The number of the puffs hardly counts, but their area does.

**4.** Solve the power for the speed:

```rust
let density = density(f64::from(kilometers) * 1e3);
let speed = (2.0 * plasma.limit / 60.0 / density).cbrt();
```

```text
4. how fast a ship must be to glow
    60 km:   1862 m/s
    70 km:   2890 m/s
    80 km:   4767 m/s
    90 km:   8305 m/s, faster than a satellite
   100 km:  14755 m/s, faster than a satellite
```

At 90 kilometers even a satellite is not fast enough. So every entry from a low orbit begins to glow
between 80 and 90 kilometers, however steep it is. A ship from the Moon, with 11 kilometers per
second, starts some kilometers higher. At 60 kilometers the second condition decides, because 1,862
meters per second are less than two kilometers per second.

**5.** The air of Mars is thin on the ground, but it becomes thinner more slowly than ours:

```text
5. at Mars with 5.5 km/s
    90 km:   9.4e-7 kg/m³    0.08 MW/m², glow 0.00
    80 km:   2.9e-6 kg/m³    0.24 MW/m², glow 0.00
    70 km:   9.2e-6 kg/m³    0.77 MW/m², glow 0.00
    60 km:   2.9e-5 kg/m³    2.42 MW/m², glow 0.22
    50 km:   9.3e-5 kg/m³    7.70 MW/m², glow 0.50
    40 km:   3.0e-4 kg/m³   24.68 MW/m², glow 0.78
    30 km:   9.5e-4 kg/m³   79.41 MW/m², glow 1.00
```

The glow begins between 70 and 60 kilometers, and at 30 kilometers it would be as strong as it can
get. By then a real ship has lost a part of its speed.

**6.** The field is `life` in `pb_jets`, in the file `ships.rs`:

```text
6. the ShuttlePB at 200 m/s
      1 s:   160 puffs, one every 1.2 m
      3 s:   480 puffs, one every 1.2 m
     10 s:   900 puffs, one every 2.2 m
     30 s:   900 puffs, one every 6.7 m
```

Up to some seconds only the number of puffs grows. Then the limit of 900 stops it, and the distance
grows. With thirty seconds the puffs are farther apart than they are large at the beginning. The
trail has holes near the ship, and older puffs, which have grown, close them.

## Chapter 17

**1.** The rocket equation gives the ratio, and the empty ship the rest:

```text
40.0 km/s:    1.5 times,     17 t
 4.4 km/s:   40.8 times,    449 t
 3.0 km/s:  230.5 times,   2536 t
```

The first line is the glider of this chapter. The others are no gliders any more. Apollo did not
carry its whole ship to the end. The Saturn V threw away each stage when it was empty, the ship for
the way home stayed in the orbit around the Moon, and only the small lunar module went down. Even
its landing engine and its legs did not come back. The price for this was a rocket of almost 3,000
tonnes, for a lunar module that stood on the Moon with about 7.

**2.** With $v = v_c(1 - t/T)$ the weight that is left is

$$
g(t) = g\left(1 - \left(1 - \frac{t}{T}\right)^2\right) = g\left(\frac{2t}{T} - \frac{t^2}{T^2}\right).
$$

Integrate once for the speed and once more for the way, both from $0$ to $T$:

$$
u = g\left(T - \frac{T}{3}\right) = \tfrac{2}{3}gT, \qquad
s = g\left(\frac{T^2}{3} - \frac{T^2}{12}\right) = \tfrac{1}{4}gT^2 .
$$

The small thrusters add $\frac{1}{2}at^2$ and $at$, with 5,000 newtons for 17.2 tonnes:

```text
98 s: 3890 m and 1397 m, 106 m/s and 29 m/s
127 s: 6532 m and 2346 m, 137 m/s and 37 m/s
```

The braking begins 17.5 kilometers above the pad. After 98 seconds the ship is 5.3 kilometers lower,
so it is 12.2 kilometers high and sinks with 135 m/s. After 127 seconds it is 8.6 kilometers high.
The table says 12.5 and 9.0. Our ship does not brake to zero but to 50 m/s, and it begins to brake a
little below the speed of the circular orbit.

**3.** First the ground, and then the flights:

```rust
for (lowest, share) in [
    (15e3, 0.38),
    (10e3, 0.45),
    (5e3, 0.55),
    (3e3, 0.65),
    (0.0, 0.9),
] {
    let mut log = Log::default();
    let other = Journey {
        lowest,
        share,
        ..journey
    };
    let (flight, _) = other.fly_to_the_gate(&mut log)?;
    let last = log.0.len() - 1;
    println!(
        "  {:>2.0} km, {:.0} %: {:>4.0} m/s, at the gate {:.0} m high",
        lowest / 1e3,
        100.0 * share,
        log.change(last - 2, last),
        flight.around().place.radius - goal.pad.radius
    );
}
```

```text
the highest ground on the last 500 km: -1054 m, the pad: -2565 m
15 km, 38 %: 1959 m/s, at the gate 502 m high
10 km, 45 %: 1911 m/s, at the gate 501 m high
 5 km, 55 %: 1856 m/s, at the gate 501 m high
 3 km, 65 %: 1823 m/s, at the gate 501 m high
 0 km, 90 %: 1764 m/s, at the gate 501 m high
```

A ship that is lower at the beginning has less to fall, so it may brake harder and hangs on its
engines for a shorter time. The best line saves 195 m/s, about 80 kilograms of fuel. But the
altitudes are measured from the mean radius. At an altitude of zero the ship flies one kilometer
above the highest ground on its way, with 1.7 km/s, and the autopilot does not look out of the
window. Fifteen kilometers were not a waste of fuel. They were the distance to the mountains that
nobody had measured exactly.

**4.** Ask for the next morning again and again:

```rust
let plane = goal.plane(&flight, journey.start);
let mut date = Date::new(2027, 1, 1).mjd();
for _ in 0..6 {
    let morning = goal.morning(world, date, 10.0).ok_or("a morning")?;
    print!("  {}", Date::from_mjd(morning));
    for start in goal.windows(world, plane, morning - 3.6) {
        print!("   {}", Date::from_mjd(start));
    }
    println!();
    date = morning + 20.0;
}
```

```text
Tue Jan 19 03:00:37 2027   Sat Jan 16 00:19:14 2027   Sat Jan 16 03:27:54 2027
Wed Feb 17 16:04:44 2027   Sun Feb 14 03:14:09 2027   Mon Feb 15 00:43:09 2027
Fri Mar 19 04:28:13 2027   Mon Mar 15 22:58:09 2027   Tue Mar 16 06:33:47 2027
Sat Apr 17 16:20:44 2027   Wed Apr 14 07:40:31 2027   Wed Apr 14 21:06:55 2027
Mon May 17 03:56:30 2027   Thu May 13 19:16:11 2027   Fri May 14 10:13:48 2027
Tue Jun 15 15:31:00 2027   Sat Jun 12 11:13:13 2027   Sat Jun 12 17:28:46 2027
```

The first column is the morning, the others are the two starts of a day. From one morning to the
next it takes 29.5 days. The Moon goes around the Earth in 27.3 days, but meanwhile the Earth has
moved on around the Sun, and the Sun stands in another direction. The Moon needs two more days to
catch up. For the same reason there are 29.5 days from one full Moon to the next.

**5.** The angle is $v/r$. The orbit after the burn follows from the log book, which says how high
and how fast the ship was when its engine stopped:

```rust
let mu = 3.986e14_f64;
let (radius, speed) = (6371.0e3 + 250.7e3, 10_892.0_f64);
let energy = speed.powi(2) / 2.0 - mu / radius;
let forward = radius * speed / distance;
let outward = (2.0 * (energy + mu / distance) - forward.powi(2)).sqrt();
let across = outward.atan2(moon.velocity.length() - forward);
```

```text
0.0678° on the orbit, 432 km at the Moon, which is 365206 km away
the ship: 622 m/s outward, 197 m/s forward, the Moon: 1075 m/s
the Earth turns by 0.0042°, so 406 km, seen at 35°: 235 km
```

The ship flies the same program one second later, but it burns at the old time. So it is behind on
its orbit by the way of a second. A small part comes back, because the runway has moved on with the
Earth in this second. At the distance of the Moon, 406 kilometers are left. But they are measured
along the Moon's orbit, and the ship does not cross this orbit at a right angle. The Moon itself
moves faster than the ship, so seen from the Moon the ship comes in at a slant of 35 degrees. What
counts is how far its line has moved to the side, and that is less. The table says 255. An estimate
with two flat orbits cannot do much better.

**6.** Take the numbers of the way out, and give the mass at the end of each burn to the next one:

```rust
let mut mass = 16_291.0_f64;
for (name, change) in [
    ("up to the orbit", 1880.0),
    ("away from the Moon", 914.0),
    ("corrections", 40.0),
    ("into an orbit of the Earth", 3151.0),
    ("out of it again", 100.0),
] {
    let after = mass * f64::exp(-change / 40e3);
    println!("  {name:<28}{change:>6.0} m/s{:>6.0} kg", mass - after);
    mass = after;
}
```

```text
up to the orbit               1880 m/s   748 kg
away from the Moon             914 m/s   351 kg
corrections                     40 m/s    15 kg
into an orbit of the Earth    3151 m/s  1150 kg
out of it again                100 m/s    35 kg
2992 kg of fuel left
```

The start from the Moon is a guess, a little cheaper than the landing. It is enough, and almost
three tonnes are left for the landing in Florida, where the wings do the work. The burn into the
orbit of the Earth is the largest one. A ship that enters the air directly, as Apollo did, saves it,
but it arrives with 11 km/s. The program is yours. Everything it needs is in this volume.
