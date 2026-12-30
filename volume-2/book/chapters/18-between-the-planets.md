# Chapter 18 · Between the Planets

In the summer of 2020 three nations sent a probe to Mars, all of them within eleven days. They had
not agreed on it. The planets had. Every 26 months a gate opens, and for a few weeks a ship that
leaves the Earth can reach Mars with little effort. Then the gate closes, and whoever was too late
waits for two years.

In this chapter we find the gates of the next twenty years. For this we need an answer to a question
that is more than 250 years old: which orbit leads from here to there in a given time? With the
answer we draw a map of all flights to Mars, choose the cheapest one, and fly it, from a low orbit
around the Earth to a low orbit around Mars, 300 days later.

**In this chapter you will learn:**

- where the windows come from, and when they open
- how to leave a planet so that the right speed remains
- how to find the orbit between two places for a given time
- how to read a map of all flights, and how to make one
- how to hit a planet after a flight of 300 days

## The window

Seen from the Sun, a flight to Mars looks like a flight to a higher orbit in Chapter 12. Half an
ellipse leads from the orbit of the Earth to that of Mars. It takes 259 days:

![The cheapest flight to Mars, if both orbits were circles in the same plane. At the start Mars must be 44 degrees ahead.](../images/ch18-window.svg)

In this time Mars goes on by 136 degrees. The ship arrives 180 degrees from its start, so at the
start Mars has to be 180° - 136° = 44° ahead of the Earth. This is not often the case. The Earth is
faster and overtakes Mars once in

$$
T_s = \left(\frac{1}{T_1} - \frac{1}{T_2}\right)^{-1},
$$

where $T_1$ and $T_2$ are the years of both planets. This is the race of the two ships in Chapter 13
again: whoever is on the inner orbit catches up. For the Earth and Mars it takes 780 days. The way
back has its windows, too, and they do not fit to those of the way out. Exercise 1 computes how long
the crew has to wait there.

The real windows are not all alike. The orbit of Mars is an ellipse, and it is tilted by 1.85
degrees. In some years Mars is near the Sun when the ship arrives, and in others far away from it.
So the circles tell us roughly when to look. For the exact date, we have to search.

## Leaving

A ship around the Earth cannot simply speed up along the Earth's path around the Sun. It is deep
down in the pull of the Earth, and it has to climb out first. What counts is the speed that is left
when the Earth is far away. This is the *excess speed*, $v _\infty$, and for the ellipse to Mars it
is 2.94 kilometers per second.

The energy of the ship stays the same on the way out, so the squares of the speeds are added. With
the speed of escape $v _\text{esc}$ at the place of the burn,

$$
v^2 = v_\infty^2 + v_\text{esc}^2, \qquad \Delta v = \sqrt{v_\infty^2 + v_\text{esc}^2} - v_\text{circ}.
$$

Put in the numbers for a circle at 400 kilometers. The burn is 3.57 kilometers per second. For the
Moon it was 3.08. So Mars, which is hundreds of times farther away, costs only half a kilometer per
second more! In a low orbit the ship is fast, and there a push is worth more than anywhere else.
This is the Oberth effect of Chapter 12, and exercise 2 plays with it.

![Leaving the Earth for Mars. The burn is far before the direction in which the ship finally flies, because the pull of the Earth still turns its way.](../images/ch18-escape.svg)

The path away from the Earth is a hyperbola. It bends toward a straight line, and this line has to
point in the right direction. So the burn does not take place where the ship already flies in this
direction. It has to be earlier by an angle $\theta$ that follows from the shape of the hyperbola:

$$
\cos\theta = -\frac{1}{e}, \qquad e = 1 + \frac{r v_\infty^2}{\mu}.
$$

Here $r$ is the radius of the circle. Between the place of the burn and the direction of the
flight are 151 degrees, seen from the center of the Earth. And the plane of the low orbit must
contain this direction. As on the way to the Moon, the plane is chosen before the launch.

## Lambert's problem

Now the real planets. For a date of the start and a date of the arrival, the tables of Volume 1 tell
us two places: where the Earth is when we leave, and where Mars is when we come. The flight has to
connect them in the time between both dates. Which orbit does this?

![Four flights between the same two places. The time of flight selects the orbit.](../images/ch18-lambert.svg)

Johann Heinrich Lambert wrote about this in 1761, and the problem has his name. In a chosen sense
around the Sun, there is exactly one orbit that takes less than a revolution. If you are in a hurry,
it is nearly a straight line, and if you have time, a wide arc. There is no formula for it. But all
possible orbits form a family that can be numbered by a single number, and the time of flight grows
with it. Then we can use the simplest method of all: try the middle, look whether the flight takes
too long or not long enough, and go on with the right half.

As this number, one can take

$$
z = \pm(\Delta E)^2,
$$

the square of the angle that the eccentric anomaly goes through during the flight. For a parabola it
is zero, and for a hyperbola we use the negative sign. So one number leads from the fastest
hyperbola through the parabola to the longest ellipse, without any gap. This is called a *universal
variable*. The formulas are in Appendix A. They use two functions, $C(z)$ and $S(z)$, that are made
of a cosine and a sine for ellipses, and of their hyperbolic sisters for hyperbolas. One function of
the program is enough for all cases.

When $z$ is found, the velocity follows with a nice idea. The orbit lies in a plane, and in this
plane every vector is a combination of two others. So the place at the end must be a combination of
the place and the velocity at the start:

$$
\mathbf{r}_2 = f\thinspace \mathbf{r}_1 + g\thinspace \mathbf{v}_1.
$$

The numbers $f$ and $g$ follow from $z$. Solve this for $\mathbf{v}_1$, and you know how fast
and in which direction you have to go.

There is one case without an answer. If both places are exactly on opposite sides of the Sun, the
line between them goes through the Sun, and every plane that contains this line is possible. Then
$g$ is zero, and we divide by zero. This is not a weakness of the method. The question itself has
no single answer.

## A map of all flights

With Lambert's problem solved, we can try *every* flight. Take all dates for the start and all dates
for the arrival. For each pair, compute the orbit, the excess speed, and the burn. Then draw lines
of the same price, as on a map of mountains:

![The burn in km/s that leaves a low orbit (blue) and the speed relative to Mars at the arrival (orange, dashed), for every pair of dates in the window of 2028 and 2029. The dot is the cheapest start. Computed from mean elements.](../images/ch18-porkchop.svg)

Engineers call this a *porkchop plot*, because it looks like a slice of meat. A point on it is a
flight. Go to the right, and you start later. Go up, and you arrive later. Lines from the lower left
to the upper right have the same time of flight.

There are two valleys, and between them is a steep ridge. In the lower valley are the flights that
take less than half a revolution around the Sun, the engineers call them *type I*. In the upper one
are those that take more, *type II*. On the ridge both places are almost opposite. The orbit of Mars
is tilted, so the goal lies a little above or below the plane in which the Earth flies. The plane of
the flight has to contain the start, the Sun and this goal, and if they lie almost on a line, it
must be very steep (exercise 6). That is terribly expensive, because the ship brings along the speed
of the Earth, 30 kilometers per second, and all of it has to be turned.

In a world of circles the cheapest flight is exactly half a revolution. In the real world, it is
just the one that nobody can fly.

## In Orbiter

The original has nothing that searches for a flight. But the Transfer MFD of Chapter 17 works
between planets as well. Press `REF` and choose the Sun, press `SRC` and choose the Earth, and then
take Mars as the target. Now the green line on the map is the Earth, with your ship on board. The
planned burn is a change of the Earth's own velocity, and `Dv` is the excess speed.

![The plan in the cockpit, on November 23, 2028. The left display plans a flight from the Earth to Mars. RInc is red, because the orbits are tilted by 1.85 degrees.](../images/screens/ch18-plan.png)

In the picture the burn is planned ten days from now, with 2700 meters per second. Both `TLi` agree
up to a tenth of a degree, and the yellow path reaches the orbit of Mars. For so long a path the
steps have to be longer, and `STP` has been pressed three times. But look at `Min`. The ship passes
Mars at a distance of three million kilometers.

If the source is a planet, the path begins in its center, and the pull of this planet is switched
off, as in the original. So far the plan is a good one. But three million kilometers are the limit
of the instrument. It can only make the Earth's velocity longer or shorter. For the tilted orbit of
Mars you need a part of the push upward or downward as well, and the display has no button for this.
A pilot of the original leaves with this plan and then corrects the rest on the way. It works, but
it costs. Other people have written better tools. *TransX*, with which you build a chain of plans
from planet to planet, is now part of the original's sources. It is a plugin, and these are a topic
of Volume 4.

> [!NOTE]
> **Different from the original.** A scenario can say that the path is on the screen. In the line
> `NUMERIC 3`, the number says how often `STP` has been pressed. The original forgets both.

## In Rust

Lambert's problem gets a module of its own in `orbiter-core`. The function returns both velocities,
because we need one at each planet:

```rust
/// A flight from one place to another around a body, on a part of an orbit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    /// The velocity at the start, in m/s.
    pub departure: DVec3,
    /// The velocity at the end, in m/s.
    pub arrival: DVec3,
}

impl Passage {
    /// The flight that takes `time` seconds and less than one revolution. There are two
    /// ways around the body, and the ship takes the one with its angular momentum on
    /// the side of `normal`.
    ///
    /// The answer is `None` if both places are exactly opposite, or in the same direction.
    /// Then nobody knows in which plane the ship shall fly.
    pub fn new(
        mu: f64,
        [from, to]: [DVec3; 2],
        time: f64,
        normal: DVec3,
    ) -> Option<Self> {
        let [r1, r2] = [from, to].map(DVec3::length);
        let side = to.cross(from).dot(normal);
        let plane = (r1 * r2 + from.dot(to)).max(0.0).sqrt().copysign(side);
        if time <= 0.0 || side == 0.0 {
            return None;
        }

        // Everything follows from one number `z`. For an ellipse it is the square of
        // the angle that the eccentric anomaly goes through.
        let size = |z: f64| {
            let [c, s] = stumpff(z);
            r1 + r2 + plane * (z * s - 1.0) / c.sqrt()
        };
        let duration = |z: f64| {
            let ([c, s], y) = (stumpff(z), size(z));
            // Where this is negative, not even an infinite speed would be enough.
            let flight =
                |y: f64| ((y / c).powf(1.5) * s + plane * y.sqrt()) / mu.sqrt();
            if y > 0.0 { flight(y) } else { 0.0 }
        };
        let [mut low, mut high] = [-1.0, TAU * TAU];
        while duration(low) > time {
            low *= 2.0;
        }
        for _ in 0..80 {
            let middle = f64::midpoint(low, high);
            if duration(middle) < time {
                low = middle;
            } else {
                high = middle;
            }
        }

        // The last place is f times the first one and g times the first velocity.
        let y = size(high);
        let g = plane * (y / mu).sqrt();
        let [f, g_rate] = [r1, r2].map(|radius| 1.0 - y / radius);
        let passage = Self {
            departure: (to - f * from) / g,
            arrival: (g_rate * to - from) / g,
        };
        passage.departure.is_finite().then_some(passage)
    }
}
```

Go through it with the text above. `size` and `duration` are the formulas of Appendix A. The first
loop looks for a lower limit, because a very fast flight has a very negative `z`. The second one
halves the interval 80 times. This is more than needed, and it still takes only a few microseconds.
There are faster methods, and they need a good first guess and a plan for the case that they fail.
This one cannot fail, and that is worth more to us.

The parameter `normal` decides between the two ways around the Sun. We do not ask for "less or more
than 180 degrees", because a caller does not know this. It knows on which side the angular momentum
of all planets is.

The two functions of Karl Stumpff need care near zero. There $1 - \cos\sqrt z$ is the difference of
two nearly equal numbers, and most digits would be lost. Series have no such problem:

```rust
/// The functions C and S of Karl Stumpff: for a positive `z` they are made of a cosine
/// and a sine, for a negative one of their hyperbolic sisters, and at zero both agree.
fn stumpff(z: f64) -> [f64; 2] {
    let root = z.abs().sqrt();
    if z.abs() < 1.0 {
        // Near zero the formulas lose their digits, and the series does not.
        [2.0, 3.0].map(|first| {
            let terms = (0..10).scan(1.0 / (first * (first - 1.0)), |term, count| {
                let now = *term;
                let next = first + 2.0 * f64::from(count);
                *term *= -z / ((next + 1.0) * (next + 2.0));
                Some(now)
            });
            terms.sum()
        })
    } else if z > 0.0 {
        [(1.0 - root.cos()) / z, (root - root.sin()) / root.powi(3)]
    } else {
        [(1.0 - root.cosh()) / z, (root.sinh() - root) / root.powi(3)]
    }
}
```

`scan` is an iterator with a memory. It keeps the last term, and makes the next one from it.

The way out of a planet is a small type in the module `maneuvers`, next to `Hohmann` and `Leap`:

```rust
/// A burn forward that leaves a body for good, or the same burn backward that catches a
/// ship.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Escape {
    /// The change of speed, in m/s.
    pub burn: f64,
    /// The angle from the place of the burn to the direction in which the ship finally
    /// flies, seen from the center.
    pub angle: f64,
}

impl Escape {
    /// From a circle with this radius, so that the speed `excess` remains far away.
    pub fn new(mu: f64, radius: f64, excess: f64) -> Self {
        let circular = (mu / radius).sqrt();
        // The energy of the escape and that of the remaining speed are simply added.
        let speed = excess.hypot(std::f64::consts::SQRT_2 * circular);
        let eccentricity = 1.0 + radius * excess.powi(2) / mu;
        Self {
            burn: speed - circular,
            angle: (-1.0 / eccentricity).acos(),
        }
    }
}
```

The search for a window is not part of the simulator, so it lives in the library of this volume. An
`Offer` is a flight with its price. To make one, look up the planets on both dates, solve Lambert's
problem, and subtract the velocities of the planets:

```rust
impl Route<'_> {
    /// The motion of both planets around the Sun at a date.
    pub fn planets(&self, date: f64) -> [StateVector; 2] {
        let states: Vec<_> = self.sky.at(date).collect();
        let state = |body| {
            let found = states.iter().find(|(other, _)| *other == body);
            StateVector::from(found.expect("a body of this sky").1)
        };
        self.harbors
            .map(|harbor| state(harbor.body) - state(self.sun))
    }

    /// The flight with these dates. The planets are points without attraction.
    pub fn offer(&self, starts: At, arrives: At) -> Option<Offer> {
        let [(start, [home, _]), (arrival, [_, goal])] = [starts, arrives];
        let places = [home.position, goal.position];
        // Everything flies around the Sun in the same sense.
        let normal = home.angular_momentum();
        let time = (arrival - start) * DAY;
        let passage = Passage::new(self.mu, places, time, normal)?;
        let excess = [
            passage.departure - home.velocity,
            passage.arrival - goal.velocity,
        ];
        let burns = [0, 1].map(|end| {
            let Harbor { mu, radius, .. } = self.harbors[end];
            Escape::new(mu, radius, excess[end].length()).burn
        });
        Some(Offer {
            dates: [start, arrival],
            excess,
            burns,
        })
    }
}

/// A date, and the motion of both planets then.
pub type At = (f64, [StateVector; 2]);
```

And `cheapest` finds the best offer of a window. It begins with a coarse net over the whole map,
with a point every four days. From the best point it walks downhill:

```rust
impl Route<'_> {
    /// Both planets on some days, one after the other.
    pub fn days(&self, range: Range<f64>, step: f64) -> Vec<At> {
        let dates = (0..).map(|count| range.start + f64::from(count) * step);
        let dates = dates.take_while(|date| range.contains(date));
        dates.map(|date| (date, self.planets(date))).collect()
    }

    /// The offer with the lowest price among all that start within some days.
    pub fn cheapest(
        &self,
        starts: Range<f64>,
        price: impl Fn(&Offer) -> f64,
    ) -> Option<Offer> {
        const TIME: Range<f64> = 100.0..450.0;
        let arrivals = starts.start + TIME.start..starts.end + TIME.end;
        let [starts, arrivals] = [starts, arrivals].map(|days| self.days(days, 4.0));
        let pairs = starts.iter().flat_map(|start| {
            let arrivals = arrivals.iter();
            let in_time = arrivals.filter(|end| TIME.contains(&(end.0 - start.0)));
            in_time.map(move |end| (*start, *end))
        });
        let offers = pairs.filter_map(|(start, end)| self.offer(start, end));
        let mut best = offers.min_by(|a, b| price(a).total_cmp(&price(b)))?;

        // From there, go to a better neighbor as long as there is one, in shorter and
        // shorter steps. The valleys are narrow and lie across the map, so look two
        // steps around.
        let mut step = 2.0;
        while step > 0.01 {
            let [start, end] = best.dates;
            let sides = [-2.0, -1.0, 0.0, 1.0, 2.0].map(|steps| steps * step);
            let starts = sides.map(|days| self.at(start + days));
            let ends = sides.map(|days| self.at(end + days));
            let pairs = starts
                .iter()
                .flat_map(|a| ends.iter().map(move |b| (*a, *b)));
            let offers = pairs.filter_map(|(start, end)| self.offer(start, end));
            let near = offers.min_by(|a, b| price(a).total_cmp(&price(b)))?;
            if price(&near) < price(&best) {
                best = near;
            } else {
                step /= 2.0;
            }
        }
        Some(best)
    }

    fn at(&self, date: f64) -> At {
        (date, self.planets(date))
    }
}
```

The price is a parameter, a function from an offer to a number. One customer wants the lowest burn
at the Earth, another one the lowest sum. A third one is in a hurry, and exercise 4 is about this
person.

## At work

The program `ch18_mars` first prints the windows of twenty years. The price is the sum of both
burns, from a circle at 400 kilometers above the Earth into one at 300 kilometers above Mars:

```text
                          leave with   burn  arrive with   burn    sum
start       arrival     days    km/s    m/s         km/s    m/s    m/s
2026-11-01  2027-09-07   310    3.04   3597         2.57   2053   5650
2028-11-23  2029-09-19   300    3.02   3590         2.97   2252   5842
2030-12-25  2031-10-04   283    3.27   3660         3.48   2538   6199
2033-04-17  2033-11-03   200    3.02   3591         3.32   2442   6033
2035-06-28  2036-01-16   202    3.23   3648         2.63   2080   5729
2037-08-14  2038-07-27   347    4.12   3934         2.74   2134   6069
2039-09-19  2040-08-24   340    3.55   3745         2.47   2007   5752
2041-10-21  2042-09-04   318    3.12   3619         2.48   2014   5633
2043-11-14  2044-09-14   305    3.01   3587         2.79   2162   5749
2045-12-11  2046-09-27   291    3.14   3623         3.27   2418   6041
```

Look at the first column. The windows are about 26 months apart, but not exactly. And they have
different prices. The years 2035 and 2041 are good ones, because the ship arrives with a low speed.
In 2030 one has to pay half a kilometer per second more.

The second part is the map of the window of 2028, drawn with digits. A 0 means that the first burn
is less than 3.6 kilometers per second, a 1 less than 3.7, and so on:

```text
2030-02-06  .........................................98765544332211111111111
2030-01-27  .......................................8766544332221111111111122
2030-01-17  ....................................9876544332221111111111122233
2030-01-07  .................................9876554332221111111111112223445
2029-12-28  ...............................877654433222111111111111223345679
2029-12-18  ............................987655443322111111111111122334568...
2029-12-08  ..........................987655433222111110001111122334578.....
2029-11-28  ........................987654433222111110000111122334579.......
2029-11-18  .....................987765543322211111000011112233467..........
2029-11-08  ...................988765543322211111000001111233467............
2029-10-29  ..................98765544332211111000000111223468..............
2029-10-19  ................98766544332221111100000111123458................
2029-10-09  ..............99876554433222111100000011122457..................
2029-09-29  .............9887655443322211110000011112357.........98899......
2029-09-19  ............987765544332221111100001112346........87777889......
2029-09-09  ...........98876654433322211111001111236.......76555667899......
2029-08-30  ..........99877655443332221111111112359.....7544444556789.......
2029-08-20  ..........988766554433322211111111248....7432223344556789.......
2029-08-10  ..........9887665544333222211111236....422111222334556789.......
2029-07-31  ..........98877665544333222211224...62111111122233455678........
2029-07-21  ..........9988766555443332222239..3111000011112233456679........
2029-07-11  ...........9988776655444333335.4211111111111122233456789........
2029-07-01  .............988776665544433.322221111111111222334456789........
2029-06-21  ...............99887766656.54433322222222222223334556789........
2029-06-11  ..................99989...76555444333333333333344556778.........
2029-06-01  ..........................98776665555444444444455667789.........
2029-05-22  .............................998887777666666666677889...........
            2028-09-04                                            2029-02-08
```

You can see both valleys and the ridge between them. This is the same picture as above, from a very
short program.

### Three hundred days

Now we fly. In the scenario `to-mars.scn` a Delta-glider is in a low orbit, 15 minutes before the
burn. The plane of its orbit contains the direction in which it has to leave, and it is the plane of
a launch from Florida to the east. The start is almost the same as on the way to the Moon. Only the
goal of the burn is new, the semi-major axis of a hyperbola, which is negative:

```rust
/// Leaves the Earth so that the right velocity remains.
fn leave(voyage: &mut Voyage, offer: &Offer) -> Option<()> {
    let start = voyage.date();
    let [excess, _] = offer.excess;
    let (_, orbit) = voyage.around(voyage.home);
    let radius = orbit.elements.semi_major_axis;
    let Escape { burn, angle } = Escape::new(orbit.mu, radius, excess.length());
    let wait = orbit.time_to(orbit.anomaly_toward(excess) - angle, 0.0)?;
    let time = voyage.duration(burn);
    println!(
        "\nburn of {burn:.1} m/s in {wait:.0} s, for {time:.0} s, {:.0}° before \
         the way out",
        angle.to_degrees()
    );
    voyage.flight.point(Direction::Prograde);
    voyage.coast(start + (wait - time / 2.0) / DAY);
    // With this semi-major axis, the speed far away is the right one.
    voyage.burn_to(voyage.home, -orbit.mu / excess.length_squared());
    Some(())
}
```

A plan with points for planets cannot be exact. The ship does not start in the center of the Earth,
and not at once with the excess speed. So the way needs corrections, and for them we use Lambert's
problem a second time. It says which velocity the ship *should* have, to be at the goal on the day
of the arrival. The difference to its real velocity is the push:

```rust
/// The push that leads a ship to a place at a date, both as seen from the Sun. The pull of
/// its goal does not count here.
pub fn steer(voyage: &Voyage, sun: Entity, date: f64, place: DVec3) -> Option<DVec3> {
    let world = voyage.flight.app.world();
    let (motion, orbit) = voyage.around(sun);
    let time = (date - voyage.date()) * DAY;
    let normal = motion.angular_momentum();
    let mut target = place;
    for _ in 0..10 {
        let ends = [motion.position, target];
        let velocity = Passage::new(orbit.mu, ends, time, normal)?.departure;
        // This is right if only the Sun pulls. The forecast knows all the others.
        let start = (sun, StateVector { velocity, ..motion });
        let without = Some(voyage.goal);
        let mut ship = Prediction::new(world, start, voyage.date(), without)?;
        ship.go_to(world, date, 40.0);
        let miss = place - ship.seen_from(sun)?.position;
        if miss.length() < 1e3 {
            return Some(velocity - motion.velocity);
        }
        // If it passes on the left, the next trial aims farther to the right.
        target += miss;
    }
    None
}
```

There is a trick in this loop. Lambert's answer counts only the pull of the Sun, so it is wrong. The
forecast of Chapter 17 knows all bodies, and says by how much. Now do what an archer does in the
wind: if the arrow lands a meter too far to the left, aim a meter to the right. After a few rounds
the forecast ends at the goal, although every single answer of Lambert was wrong.

The goal is not the center of Mars, but a place beside it. How far beside? At the lowest point the
distance times the speed is as large as far away, so

$$
b = r\thinspace \frac{\sqrt{v_\infty^2 + v_\text{esc}^2}}{v_\infty}.
$$

To pass at 300 kilometers above the ground, which is 3690 kilometers from the center, we have to aim
7034 kilometers beside the center. The pull of Mars does the rest.

This is the flight:

```rust
let place = route.beside(&offer);
let (sun, circle) = (route.sun, route.harbors[1].radius);
let start = voyage.date();
leave(&mut voyage, &offer).ok_or("no way out")?;
println!("   days push, m/s  Earth Gm   Mars Gm  passes Mars, km   on day");
report(&voyage, start, 0.0).ok_or("no forecast")?;
voyage.coast(start + 1.0);
for days in [3.0, 100.0, 200.0] {
    voyage.cruise(start + days, 600.0);
    let push = steer(&voyage, sun, offer.dates[1], place).ok_or("no way")?;
    voyage.flight.push(push);
    report(&voyage, start, push.length()).ok_or("no forecast")?;
}
voyage.cruise(offer.dates[1] - 2.0, 600.0);
let push = trim(&voyage, &offer, circle).ok_or("no way")?;
voyage.flight.push(push);
report(&voyage, start, push.length()).ok_or("no forecast")?;
```

```text
burn of 3590.1 m/s in 900 s, for 206 s, 150° before the way out
   days push, m/s  Earth Gm   Mars Gm  passes Mars, km   on day
   0.01      0.00     0.007   240.090         185645    290.76
   3.00     64.27     0.896   235.219           -108    300.26
 100.00      0.39    27.313    90.384          -1708    300.23
 200.00      0.34   127.938    25.282           -316    300.24
 298.37      4.55   244.523     0.498            300    300.24
```

The distances are in gigameters, which are millions of kilometers. Without any correction, the ship
would pass Mars at a distance of 186,000 kilometers. On the third day it pushes with 64 meters per
second, and from then on the forecast ends close to the planet. The next two corrections are a third
of a meter per second each. Two days before the arrival, 500,000 kilometers away, the last one
counts the pull of Mars, too. It uses the secant method, and is worth 4.55 meters per second.

At the lowest point the engine fires backward, as at the Moon:

```text
braked by 2250.3 m/s on 2029-09-19; around Mars: 292.3 to 307.6 km high, 3408 m/s, 16548 kg
```

![The Delta-glider above Mars, 300 days after its start.](../images/screens/ch18-mars.png)

You can begin here, too. The scenario `around-mars.scn` has the ship in its orbit.

## How we know

**The books.** Lambert's problem is in every textbook about orbits, and the textbooks have examples
with numbers. The test takes four of them, two from textbooks and two from a paper with difficult
cases. The velocities at the start agree up to the last digit that is printed.

**Kepler.** For six directions and four times of flight, from three weeks to two and a half years,
the ship starts with the velocity that Lambert's solution has. The functions of Volume 1 move it,
and after the given time it is at its goal, with an error of less than 100 meters.

**NASA.** For people who plan flights to Mars, NASA has published a handbook with tables for the
windows from 2026 to 2045. This is the best test that we can get, because other people have computed
the same thing with another program and other tables of the planets:

```rust
/// From NASA's "Interplanetary Mission Design Handbook: Earth-to-Mars Mission
/// Opportunities 2026 to 2045" (NASA/TM-2010-216764): start, arrival, the square of the
/// speed that remains behind the Earth in km²/s², and the speed before Mars in km/s.
const TABLE: [([i32; 3], [i32; 3], f64, f64); 27] = [
    ([2026, 11, 14], [2027, 8, 9], 11.11, 2.915),
    ([2026, 10, 31], [2027, 8, 19], 9.144, 2.729),
    ([2026, 11, 6], [2027, 9, 8], 9.646, 2.565),
    ([2028, 12, 10], [2029, 7, 20], 9.048, 4.892),
    ([2028, 12, 2], [2029, 10, 16], 8.928, 3.261),
    ([2029, 1, 17], [2029, 9, 2], 24.12, 3.593),
    ([2028, 11, 20], [2029, 9, 18], 9.315, 2.966),
    ([2031, 1, 28], [2031, 8, 6], 9.00, 5.541),
    ([2031, 2, 23], [2032, 1, 9], 8.237, 5.53),
    ([2031, 3, 1], [2031, 9, 27], 17.89, 3.777),
    ([2030, 12, 13], [2031, 9, 25], 12.48, 3.445),
    ([2033, 4, 6], [2033, 10, 1], 8.412, 3.956),
    ([2033, 4, 28], [2034, 1, 27], 7.781, 4.377),
    ([2033, 4, 20], [2033, 11, 6], 9.266, 3.311),
    ([2033, 1, 26], [2033, 10, 17], 17.78, 3.831),
    ([2041, 10, 31], [2042, 6, 20], 14.86, 4.016),
    ([2041, 10, 19], [2042, 8, 31], 9.818, 2.49),
    ([2041, 11, 12], [2042, 8, 31], 15.84, 2.489),
    ([2041, 10, 21], [2042, 9, 4], 9.819, 2.483),
    ([2043, 11, 23], [2044, 7, 20], 9.032, 4.263),
    ([2043, 11, 15], [2044, 9, 16], 8.969, 2.793),
    ([2043, 12, 31], [2044, 8, 29], 22.88, 3.386),
    ([2043, 11, 13], [2044, 9, 14], 9.006, 2.793),
    ([2046, 1, 8], [2046, 7, 27], 9.061, 5.512),
    ([2046, 1, 22], [2046, 12, 18], 8.587, 5.119),
    ([2046, 2, 11], [2046, 9, 17], 20.71, 3.767),
    ([2045, 12, 3], [2046, 9, 21], 10.84, 3.256),
];

#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_flights_of_nasas_handbook_cost_the_same() {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let orbiter = Installation::new(data);
    let voyage = Voyage::begin(&orbiter, TO_MARS, ["Earth", "Mars"]).unwrap();
    let route = Route::new(&voyage, [400e3, 300e3]).unwrap();
    let cockpit = voyage.flight.cockpit();
    let moon = voyage.flight.body("Moon").unwrap();
    let pair = [voyage.home, moon].map(|body| (body, cockpit.mu(body).unwrap()));
    // For NASA the flight begins at the common center of mass of the Earth and the
    // Moon. The Earth goes around it with 12 m/s.
    let center = |date: f64| {
        let states: Vec<_> = route.sky.at(date).collect();
        let state = |body| {
            let mut states = states.iter();
            StateVector::from(states.find(|(other, _)| *other == body).unwrap().1)
        };
        let sum: f64 = pair.iter().map(|(_, mu)| mu).sum();
        let [earth, moon] = pair.map(|(body, mu)| state(body) * (mu / sum));
        earth + moon - state(route.sun)
    };
    for (start, arrival, energy, speed) in TABLE {
        let [start, arrival] = [start, arrival]
            .map(|[year, month, day]| Date::new(year, month, day).mjd());
        let [_, mars] = route.planets(start);
        let start = (start, [center(start), mars]);
        let offer = route.offer(start, route.at(arrival)).unwrap();
        let [leave, arrive] = offer.excess.map(|excess| excess.length() / 1e3);
        assert!((leave.powi(2) - energy).abs() < 0.025, "{leave} {energy}");
        assert!((arrive - speed).abs() < 0.003, "{arrive} {speed}");
    }
}
```

The first comparison was a surprise. The speeds at Mars agreed within two meters per second for all
flights, and those at the Earth did not. They were wrong by up to 12 meters per second, sometimes
too fast and sometimes too slow. Which body wobbles with 12 meters per second? The Earth does,
because the Moon pulls it around. NASA counts the start from the common center of mass of both, and
we from the center of the Earth. With the same center, all 27 flights agree.

For the windows of 2035, 2037 and 2039, the tables of the handbook have dates that are two to three
months earlier than ours, with the same energies and the same times of flight. But the plots in the
same handbook have their valleys where we find them. So we have left out these three years, and
trust the plots.

**The flight itself.** The ship flies through the simulator with all bodies and real engines. It
arrives where the plan says, on the day that the plan says.

## What it leaves out

- **More than one revolution.** If the ship may go around the Sun once before it arrives, there are
  more orbits, two for each additional revolution. Faster methods, such as the one by Dario Izzo,
  find them as well.
- **A better start.** Our plan needs 64 meters per second on the third day. It would be better to
  put this into the first burn. For this one repeats the trick of the archer before the start, with
  the forecast from the low orbit.
- **Swinging by.** A ship can pass a planet on its way to another one and take some speed from it.
  This is how Voyager 2 has reached Neptune. Exercise 5 computes the effect at Jupiter.
- **Braking with air.** Real probes do not carry 2.25 kilometers per second for Mars. They brake in
  its thin atmosphere. This needs the aerodynamics of Volume 3.
- **Weak engines that push for months.** Their paths are spirals, and Lambert's problem does not
  help there.

## Summary

- The Earth and Mars are in the right position once in 780 days. The real windows differ, because
  the orbit of Mars is an ellipse and tilted.
- Leaving a planet, the squares of the speeds are added: $v^2 = v _\infty^2 + v _\text{esc}^2$. From a
  low orbit, Mars costs only half a kilometer per second more than the Moon.
- Lambert's problem asks for the orbit between two places in a given time. One unknown number is
  enough, and halving an interval finds it.
- A map of all flights has two valleys, with less and with more than half a revolution. Between them
  is a ridge, because the orbits are tilted.
- Correct early, and use a wrong but quick model together with a slow but right one: aim beside the
  goal by as much as the forecast misses it.
- Compare with other people's numbers. If they differ, look for the reason, and it may be the Moon.

## Exercises

1. A crew flies to Mars and back, and both flights are the cheapest ones on half an ellipse. How
   long does it have to stay? How long is it away in all? What would it be for Venus and for
   Jupiter? *Hint: at the start of the way back, the Earth must be at the right angle to the planet,
   ahead of it or behind it. Count angles in revolutions.*
2. Is it a good idea to climb to a higher orbit first, and to leave from there? Compare the sum of
   all burns for circles at 400, 2000 and 35,793 kilometers, and at the distance of the Moon. *Hint:
   `Hohmann` and `Escape`.*
3. Do the first correction on another day. When is it the cheapest? On day 1 and on day 30 the
   function `steer` finds nothing. Print the angle between the ship and its goal, seen from the Sun,
   and explain it.
4. Somebody is afraid of 300 days in a small ship, and wants to be there after 120. What does this
   cost in the window of 2028? *Hint: a price can be infinite.*
5. A ship comes to Jupiter on half an ellipse and passes it at 1.1, 2, 5, 10 or 30 radii from the
   center. How fast is it afterward, relative to the Sun, and how far does it get? *Hint: relative
   to Jupiter only the direction changes. The angle between the way in and the way out is
   $2\theta - 180°$.*
6. The goal is one degree above the plane of the Earth's orbit. By how much must the plane of the
   flight be tilted if the goal is 90, 150, 170, 175 or 178 degrees farther around the Sun? How
   large is the sideways part of the burn then? *Hint: in a tilted orbit, the height above the plane
   is largest after 90 degrees and zero again after 180: $\sin b = \sin i \sin u$.*
