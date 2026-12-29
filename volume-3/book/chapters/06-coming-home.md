# Chapter 6 · Coming Home

Every kilogram of a ship in a low orbit carries 32 megajoules, about as much as a kilogram of coal.
To land, the ship has to give all of it away. Engines could do it, with as much fuel as the launch
took. The air does it for nothing, if you let it take the energy slowly.

A ship that comes in too steeply is crushed. A ship that comes in too flat from the Moon flies
through the air and out again. Between the two is a corridor, and without wings it is less than one
degree wide.

**In this chapter you will learn:**

- how large the deceleration becomes, and why it does not depend on the shape of the ship
- why a blunt nose stays cooler than a sharp one
- what lift changes: less load, more time, more heat in total
- how a ship that must keep its nose high steers by leaning to the side
- how to plan the burn that ends an orbit, and how to hit a runway from half a world away
- why a computer that flies must be able to look ahead

## The corridor

We begin with the simplest ship, a capsule without lift. It has a mass, a cross section and a drag
coefficient, and only the combination $\beta = m/(c_D A)$ counts. The larger it is, the less the air
can do to the ship. For ours it is 350 kilograms per square meter:

```rust
/// What the air does to a capsule: accelerations along and across its path. It has 350
/// kilograms for each square meter of drag area, and perhaps some lift.
pub fn capsule(lift_over_drag: f64) -> impl Fn(&Flight) -> DVec2 {
    move |now| DVec2::new(-1.0, lift_over_drag) * now.dynamic_pressure() / 350.0
}
```

`ch06_entry` lets it come home from the Moon. It arrives with 11 kilometers per second at 120
kilometers, where we let the air begin. The only choice is the angle:

```text
a capsule without lift comes from the Moon with 11 km/s
  angle    load    distance   seconds
   5.2°   2.3 g     2735 km      280  and out of the air
   5.3°   3.0 g     3371 km      373  and out of the air
   5.4°   7.8 g     2891 km      467
   5.6°   6.8 g     1937 km      341
     6°  10.4 g     1448 km      274
   6.5°  16.1 g     1182 km      237
     7°  21.0 g     1024 km      215
   7.5°  25.4 g      914 km      199
     8°  29.7 g      830 km      187
```

![Three returns from the Moon with 11 kilometers per second, for a capsule without lift. The numbers are the angle at 120 kilometers and the largest deceleration.](../images/ch06-corridor.svg)

At 5.3 degrees the capsule leaves the air again. It is slower than before, so it will come back, but
hours or days later and at some other place. At 7.5 degrees the crew is pressed into their seats
with 25 g. A healthy person who lies on their back can stand about 12 g for a short time. So we ask
for the flattest and for the steepest angle at which the capsule comes down with not more than this:

```text
lift/drag    0: from 5.3° to 6.1° with 12 g at most
lift/drag 0.15: from 5.0° to 6.9° with 12 g at most
lift/drag  0.3: from 4.9° to 7.5° with 12 g at most
```

Without lift, the corridor is 0.8 degrees wide. Now look at the second and the third line. If the
capsule gets a little lift, three tenths of its drag, the corridor becomes three times as wide. The
lift works in both directions: a capsule that is too steep points it up, and a capsule that is too
flat points it *down*, to stay in the air. The Apollo capsules did exactly this. Their center of
mass was a little beside the middle, so they flew a little inclined, and this was enough lift.

From a low orbit all this is easier. The ship cannot escape any more, and a flat path is no danger.

## How hard

It is remarkable how much one can say about the load without knowing the ship. Take a capsule that
is so fast and so steep that its path is a straight line, and air whose density becomes smaller by
the factor $e$ over the height $H$. Its speed changes with $dv/dt = -\varrho v^2/2\beta$, and its
altitude with $dh/dt = -v\sin\gamma_E$. Divide the first by the second, and the time disappears:

$$
\frac{dv}{dh} = \frac{\varrho\thinspace v}{2\beta\sin\gamma_E}
\quad\Longrightarrow\quad
v = v_E\thinspace  e^{-\varrho H/(2\beta\sin\gamma_E)}.
$$

The speed depends only on the density that the ship has reached. The deceleration
$\varrho v^2/2\beta$ is largest where $\varrho = \beta\sin\gamma_E/H$. Put this into both formulas:

$$
a_\text{max} = \frac{v_E^2 \sin\gamma_E}{2 e H}, \qquad v = \frac{v_E}{\sqrt{e}}.
$$

$\beta$ has disappeared! A heavy ship and a light one feel the same largest load. The heavy one only
feels it deeper in the air. And both have the same speed at this moment, 61 percent of the first
one. H. Julian Allen and Alfred Eggers found this in the 1950s, when the question was how a warhead
comes through the air.

```text
the same capsule comes from a low orbit with 7.8 km/s
  angle    load   formula   speed at this moment   km/s    heat    in all
     1°   8.4 g     2.8 g                40 %         3.2  1077 kW   180 MJ
     2°   9.1 g     5.6 g                45 %         3.5  1278 kW   147 MJ
     3°  10.7 g     8.4 g                50 %         3.9  1484 kW   126 MJ
     5°  15.5 g    14.0 g                55 %         4.3  1871 kW   101 MJ
    10°  30.1 g    27.9 g                58 %         4.5  2689 kW    73 MJ
    20°  60.3 g    55.0 g                60 %         4.7  3880 kW    52 MJ
    40° 115.2 g   103.3 g                60 %         4.7  5467 kW    38 MJ
```

![Deceleration of a capsule from a low orbit for three angles, and the values of the formula at the bottom. At 2 degrees the path is not straight, and the formula fails.](../images/ch06-deceleration.svg)

For steep paths, the formula is right to about ten percent, and the rest comes from the real
atmosphere, which becomes thinner a little faster up there. For flat paths it fails. At one degree
it promises 2.8 g, and the capsule feels 8.4. The path does not stay flat: as soon as the capsule is
slower than an orbit, it falls, and in the end it falls steeply. *Every* capsule without lift that
comes from an orbit has to stand about 8 g. No clever angle avoids it.

## How hot

Where does the energy go? If all of it went into the ship, the ship would evaporate, because 32
megajoules are many times what is needed to melt and boil a kilogram of iron. Fortunately, nearly
everything goes into the air. The question is what part of it does not.

At these speeds the air cannot step aside. It is compressed in front of the nose and becomes hotter
than the surface of the Sun. This is not friction. It is the same as in a bicycle pump. Between the
hot gas and the ship lies a thin layer through which the heat has to go. It is thicker in front of a
blunt nose, as the air there flows away slowly. Sutton and Graves gave a simple formula for it in
1971:

$$
\dot q = k \sqrt{\frac{\varrho}{r_n}}\enspace  v^3, \qquad k = 1.74 \cdot 10^{-4}
$$

in SI units for the air of the Earth. It is the heat per second and square meter at the foremost
point, and $r_n$ is the radius of the nose:

```rust
/// The heat that hot air gives to a round nose, in W/m²: the formula of Sutton and Graves
/// for the air of the Earth.
pub fn heat(density: f64, speed: f64, nose: f64) -> f64 {
    1.7415e-4 * (density / nose).sqrt() * speed.powi(3)
}
```

A large radius makes *less* heat. This was against all intuition. Fast things had been pointed until
then, like the rockets in the comics. Allen saw in 1951 that a pointed nose would burn. This is why
the capsules came home with the wide end first.

The formula says one more thing. The heat grows with the third power of the speed, but only with the
square root of the density. So it is hottest early, high up, when the ship is still fast. The load
comes later.

![Heating of a falling capsule and of a glider that stays high. The glider's nose stays cooler, but it is hot for twenty minutes.](../images/ch06-heating.svg)

The figure compares a capsule, whose nose has a radius of 3 meters, with a glider, whose nose has
one of 1 meter. The glider has a lower peak, but five times as much heat in all. This decides what
the ship is made of. A capsule can use a shield that burns away slowly and takes the heat with it.
The Space Shuttle flew again and again, so it needed tiles that stay as they are, glow, and send the
heat back into space.

## Flying on nothing

A glider stays high, where the air just carries it. At which altitude is this? The lift and the
curvature of the Earth together have to hold the weight:

$$
\frac{1}{2}\varrho v^2\thinspace  c_L S \cos\varphi = m\left(g - \frac{v^2}{r}\right).
$$

At the speed of an orbit the right side is zero. The slower the ship becomes, the more it weighs,
and the deeper it must fly. So each speed has its altitude. This is called **equilibrium glide**,
and the ship follows it nearly by itself.

The angle $\varphi$ is the bank. A ship that comes from orbit has to keep its nose at 40 degrees,
whatever it wants, because only its belly has the tiles for the heat. It cannot use the angle of
attack to change its lift. What it can do is lean to the side:

![A ship that must keep its nose high cannot use the angle of attack to choose its lift. It leans to the side.](../images/ch06-bank.svg)

Only $L\cos\varphi$ carries the ship. If it leans more, it needs denser air for the same lift. There
the drag is larger, and it comes less far. Banking is a throttle that works without an engine. The
example asks for the range of a Delta-glider:

```rust
let ship = delta_glider(false);
let mut controls = AirControls::default();
controls.set(AirControl::Elevator, 1.0);
controls.set(AirControl::ElevatorTrim, 1.0);
let forecast = Forecast {
    frame: &ship.airframe,
    mass: 24.4e3,
    controls,
    ground: 300.0,
};
for degrees in [0.0, 15.0, 30.0, 45.0, 60.0, 75.0] {
    let range =
        forecast.range([120e3, 0.0, 7.4e3, -200.0], f64::to_radians(degrees));
    println!("  {degrees:>2}° of bank{:>8.0} km", range / 1e3);
}
```

```text
how far a Delta-glider comes from 120 km with 7.4 km/s over the ground
   0° of bank   17039 km
  15° of bank   16566 km
  30° of bank   15043 km
  45° of bank   12652 km
  60° of bank    9610 km
  75° of bank    6242 km
```

The Delta-glider has marvelous wings. It can choose any place between 6,000 and 17,000 kilometers
ahead. For comparison, a third of the way around the Earth is 13,000.

There is a price. The other part of the lift, $L\sin\varphi$, pulls the ship to the side, and after
some minutes it flies in the wrong direction. So it leans to the other side, and later back again.
The Space Shuttle came home in such long S-turns.

## The plan

Let us bring a Delta-glider home, from an orbit at 370 kilometers to the runway in Florida, without
engines after the first burn. The program has three parts.

**The forecast.** The most important question of a pilot without an engine is "where will I end?"
There is no formula for it. But we have a computer that can fly the rest of the way in its head. It
uses a simpler world: the ship is a point, it always goes straight ahead, and the Earth is a ball
whose ground moves with a constant speed. The wings, however, are the real ones:

```rust
/// The accelerations by drag and by lift at an altitude and a speed.
pub fn push(&self, altitude: f64, speed: f64) -> [f64; 2] {
    let angle = attack(speed).to_radians();
    let load = self.frame.load(&Posture {
        stream: Stream {
            velocity: DVec3::new(0.0, -angle.sin(), angle.cos()) * speed,
            density: density(altitude),
            mach: speed / US_STANDARD_1976.speed_of_sound(altitude.min(86e3)),
        },
        spin: DVec3::ZERO,
        controls: self.controls,
        states: &[],
        stopping: DVec3::INFINITY,
        bulk: 0.0,
    });
    let along = DVec3::new(0.0, -angle.sin(), angle.cos());
    let across = DVec3::new(0.0, angle.cos(), angle.sin());
    [-load.force.dot(along), load.force.dot(across)].map(|force| force / self.mass)
}
```

The flight ends when the ship has only 750 meters per second. Then it is about 25 kilometers high,
and the approach to the runway begins (Chapter 13).

**The burn.** To leave an orbit, a ship does not have to fall from it. A hundred meters per second
against the motion lower the other side of the orbit into the air. From 370 kilometers the ship
arrives there with an angle of 1.4 degrees. The only question is *when*. The program computes how
far the ship would come if it slowed down now. This is a little less than around the world. Then it
waits until the runway is so far ahead.

It plans the forecast with a bank of 50 degrees, in the middle of what is possible. If the ship
comes too far later, it can lean more, and if it comes too short, it can lean less. A plan at the
edge of the possible would leave no room for mistakes.

**The entry.** Every 20 seconds, the program asks for the bank with which the ship arrives:

```rust
/// How far the ship comes until it has its speed of arrival, if it leans by `bank`.
pub fn range(&self, start: Point, bank: f64) -> f64 {
    let rate = |[altitude, _, ahead, climb]: Point| {
        let speed = ahead.hypot(climb);
        let push = self.push(altitude, speed);
        let up = push[1] * self.lean(bank, climb, speed, push);
        let radius = RADIUS + altitude;
        let over_stars = ahead + self.ground;
        let [cosine, sine] = [ahead / speed, climb / speed];
        [
            climb,
            ahead * RADIUS / radius,
            -push[0] * cosine - up * sine - over_stars * climb / radius,
            -push[0] * sine + up * cosine - gravity(altitude)
                + over_stars * over_stars / radius,
        ]
    };
    let mut point = start;
    for _ in 0..5000 {
        if point[2] < ARRIVAL || point[0] < 0.0 {
            break;
        }
        point = runge_kutta(point, if point[0] > 130e3 { 20.0 } else { 4.0 }, rate);
    }
    point[1]
}

/// The bank with which the ship comes as far as it shall, in radians.
pub fn bank_for(&self, start: Point, distance: f64) -> f64 {
    let [mut small, mut large] = [0.0, 75f64.to_radians()];
    for _ in 0..10 {
        let middle = (small + large) / 2.0;
        // Who leans more comes less far.
        if self.range(start, middle) > distance {
            small = middle;
        } else {
            large = middle;
        }
    }
    (small + large) / 2.0
}
```

It is the bisection of Volume 1 again. Who leans more comes less far, so ten tries give the angle to
a tenth of a degree. This method has the name *predictor–corrector*. It does not matter that the
forecast is a little wrong, because the next one starts from the real place. The closer the ship
comes, the less can go wrong.

## Not too firmly

If you hold the bank constant, the ship does not glide calmly. It comes from space with 200 meters
per second downward, falls too deep, is thrown up again, and bounces along the air like a flat stone
on a lake. This is the phugoid from Chapter 4, with periods of several minutes. Somebody has to damp
it.

In equilibrium glide the ship sinks slowly. With the drag $D$ and the lift $L$ the formula above
gives, after some lines, a vertical speed of

$$
\dot h = -\frac{2 g H}{v}\thinspace \frac{D}{L\cos\varphi},
$$

some 20 meters per second. The program compares this with the real vertical speed. If the ship sinks
faster, it leans less, and if it climbs, it leans more:

```rust
/// The cosine of the bank with which a ship sinks calmly, if it leans by `bank` on
/// average.
pub fn lean(
    &self,
    bank: f64,
    climb: f64,
    speed: f64,
    [drag, lift]: [f64; 2],
) -> f64 {
    /// How fast a wrong vertical speed disappears, per second.
    const FIRM: f64 = 0.05;
    /// The air becomes denser by the factor e over so many meters.
    const LAYER: f64 = 7e3;
    if lift < 0.1 {
        return 1.0;
    }
    let sink = 2.0 * STANDARD_GRAVITY * LAYER * drag / (speed * lift * bank.cos());
    (bank.cos() - (climb + sink) * FIRM / lift).clamp(0.2, 1.0)
}
```

It matters that the forecast uses the *same* function. A forecast must know how the pilot will
behave, or it predicts the flight of somebody else.

Which side the ship leans to is decided by the direction to the runway. If the runway is more than
17 degrees to the right of the path, it leans to the right, until the runway is 17 degrees to the
left:

```rust
/// What the pilot shall do now, or `None` at the end of the entry.
pub fn wish(&mut self, flight: &Flight) -> Option<Wish> {
    /// How far the goal may be to the side of the path before the ship turns to it.
    const WIDE: f64 = 0.3;
    let around = flight.around();
    let speed = around.speed();
    if speed < ARRIVAL {
        return None;
    }
    let (point, forecast) = Self::forecast(flight, 0.0);
    let [distance, direction] = self.bearing(around.place);
    if around.altitude < 120e3 && self.ticks.is_multiple_of(200) {
        self.bank = forecast.bank_for(point, distance - self.before);
    }
    self.ticks += 1;
    let course = around.velocity.x.atan2(around.velocity.z);
    let aside = (direction - course + PI).rem_euclid(TAU) - PI;
    if aside.abs() > WIDE && (aside > 0.0) != self.is_right {
        self.is_right = aside > 0.0;
        self.turns += 1;
    }
    let push = forecast.push(around.altitude, speed);
    let lean = forecast.lean(self.bank, around.velocity.y, speed, push);
    let side = if self.is_right { -1.0 } else { 1.0 };
    Some(Wish {
        attack: attack(speed),
        bank: side * lean.acos().to_degrees(),
    })
}
```

The result goes to the pilot from Chapter 4, who has only learned to hold an angle of attack and a
bank. The function `attack` says which angle:

```rust
/// The angle of attack for a speed, in degrees: high as long as it is hot.
pub fn attack(speed: f64) -> f64 {
    if speed > 5.8e3 { 40.0 } else { 11.0 }
}
```

The jump at 5.8 kilometers per second was not in the first plan. I wanted to keep the nose at 40
degrees much longer, but the glider did not do it. At 3.8 kilopascals its nose fell to 17 degrees,
although the elevator was up as far as it goes. This table shows why:

```text
what turns its nose up, at Mach 18 and 1 kPa, with the elevator all the way up
  5°: +11.6 kN m  10°: +3.2 kN m  15°: -5.6 kN m  20°: -17.3 kN m  25°: -14.0 kN m
  30°: -12.0 kN m  35°: -10.2 kN m  40°: -8.8 kN m  45°: -7.9 kN m  50°: -7.5 kN m
```

The lift attacks 0.3 meters behind the center of mass (Chapter 4). Above twelve degrees it turns the
nose down more strongly than the elevator can turn it up. At 40 degrees 8.8 kilonewton meters are
missing for every kilopascal, and only the thrusters can give them. They can do this in thin air,
but not for long. And once the nose begins to fall, it meets larger and larger torques, down to 20
degrees. So the ship has to change to a low nose before the air does it, and it is better to do this
on purpose.

## At work

```text
from an orbit at 370 km to the runway in Florida
  in the air 15686 km before the goal, with 7577 m/s and 1.4° downward
  time   altitude      speed     load   attack   bank   on average   to go
   0 s   128.8 km   7577 m/s   0.00 g    174°    +1°         50°   15686 km
 180 s    97.2 km   7614 m/s   0.01 g     40°    +0°         51°   14564 km
 360 s    75.4 km   7567 m/s   0.21 g     40°    -5°         50°   13359 km
 540 s    75.9 km   7379 m/s   0.18 g     40°   -81°         49°   12125 km
 720 s    74.5 km   7205 m/s   0.21 g     40°   -67°         49°   10884 km
 900 s    72.0 km   6979 m/s   0.28 g     40°   -61°         48°    9655 km
1080 s    69.0 km   6669 m/s   0.40 g     40°   -57°         48°    8455 km
1260 s    65.6 km   6236 m/s   0.55 g     40°   -55°         48°    7309 km
1440 s    62.4 km   5711 m/s   0.74 g     11°   -53°         47°    6248 km
1620 s    61.4 km   5377 m/s   0.75 g     11°   -31°         46°    5281 km
1800 s    59.5 km   5023 m/s   0.83 g     11°   +47°         47°    4381 km
1980 s    57.3 km   4622 m/s   0.92 g     11°   +48°         48°    3524 km
2160 s    55.2 km   4180 m/s   0.96 g     11°   -51°         48°    2754 km
2340 s    51.9 km   3703 m/s   1.11 g     11°   -47°         48°    2060 km
2520 s    48.9 km   3171 m/s   1.17 g     11°   +46°         47°    1458 km
2700 s    45.2 km   2595 m/s   1.27 g     11°   -56°         49°     949 km
2880 s    41.0 km   1982 m/s   1.34 g     11°   +53°         49°     547 km
3060 s    35.0 km   1346 m/s   1.51 g     11°   -50°         50°     253 km
3219 s    26.3 km    750 m/s   1.82 g     11°   +36°          0°      91 km
  9 turns, 2.0 g and 10 kPa at most
  heat at the nose: 518 kW/m² at most, 998 MJ/m² in all
```

Read this like a logbook. For six minutes after the edge of the air, nothing happens. At 75
kilometers the wings catch the ship, and for a quarter of an hour it glides at nearly the same
altitude, with a fifth of its weight on the wings, and the orbit still carries the rest. At 5.8
kilometers per second the nose comes down. Now it flies like an airplane, but at Mach 17. It becomes
slower and heavier, changes the side nine times, and never feels more than 2 g. After 54 minutes and
15,700 kilometers it is one kilometer from the place where it should be.

The capsule had 8 g and three minutes. The glider has 2 g and most of an hour, but its nose had to
stand 998 megajoules per square meter. You cannot have both.

Is this luck? Three other orbits lead to the same runway from other directions:

```text
other orbits
  starts at   turns   largest load    ½ϱv²   ends at     before the runway
      -180°      10          2.6 g   13 kPa   24.1 km           86 km
      -120°      10          3.0 g   15 kPa   23.3 km           83 km
       120°       8          2.0 g   10 kPa   25.6 km           88 km
```

The errors are between two and seven kilometers. A glider that is 25 kilometers high has no problem
with that.

With a second argument, the example writes the flight in its hottest phase into a scenario. Then you
can look at it, or fly the rest yourself:

```sh
cargo run -p volume-3 --example ch06_entry -- data entry.scn
cargo run --release -- --scenario entry.scn --cockpit
```

## In Orbiter

The original computes the forces of an entry, but no temperatures. A ship that comes in too fast
glows (Chapter 16), and nothing breaks, unless the ship itself checks this. The Delta-glider of the
original does, if damage is switched on in the Launchpad: a dynamic pressure above 300 kilopascals
or too much load on the wings damages it. In our flight the pressure was 10 kilopascals.

No instrument of the original predicts where an entry ends. The Map MFD shows the track of the orbit
over the ground, and pilots learn from tables how far before the runway they have to burn
(User Manual, Chapter 25). The port does it in the same way. A forecast like that of this chapter
would be a good MFD, but it is not a part of Orbiter, and so it belongs into a plugin
(Volume 4, Chapter 10).

The pilot of this chapter uses nothing that the simulator does not offer to everybody: it looks at
`Surroundings`, asks the airframe of its own ship for its forces, and moves rudders and levers.

## How we know

- The formula of Allen and Eggers is tested against a flight in the air for which it was made. The
  load agrees to 3 percent and the speed to one:

```rust
#[test]
fn a_steep_capsule_obeys_the_formula() {
    const LAYER: f64 = 7.1e3;
    let push = |now: &Flight| {
        let density = 1.225 * (-now.altitude / LAYER).exp();
        DVec2::NEG_X * 0.5 * density * now.speed * now.speed / 350.0
    };
    // So fast and so steep that gravity has no time to bend the path.
    for degrees in [30.0, 45.0, 60.0] {
        let [load, speed] = pass(Flight::entry(11e3, degrees), push).load;
        let formula = hardest(11e3, degrees, LAYER);
        assert!((load / formula - 1.0).abs() < 0.03, "{load} and {formula}");
        assert!((speed / 11e3 - (-0.5f64).exp()).abs() < 0.01, "{speed}");
    }
}
```

- The flights of the capsule use the standard atmosphere of Chapter 1, and those of the glider in
  the simulator use the airframe of Chapter 3, which is compared with the original's C++ code.
- The forecast is checked by the flight itself. Four orbits end within seven kilometers of the goal
  after more than 15,000. If the forecast were wrong by one percent all the way, this would be a
  hundred.
- The formula for the heat is not tested. Nothing in the simulator depends on it.

## What it leaves out

Our ships do not become hot. A real glider has to choose its bank for the *heat* in the first
minutes, and only then for the range. Its nose and the edges of its wings limit how deep it may
dive.

The air is still and always the same. In reality its density at 80 kilometers can differ by tens of
percent from the standard, and nobody knows it before. The corrections of the program would cope
with this, because they do not ask why the ship is not where it should be.

At more than about 3 kilometers per second, the molecules of the air break apart, and the gas in
front of the nose conducts electricity. No radio wave comes through. The coefficients of a wing
change, too. The Delta-glider of Orbiter has the same ones at Mach 5 and at Mach 25.

## Summary

- The largest load on a steep path is $v_E^2\sin\gamma_E/2eH$. It does not depend on mass and shape.
- From the Moon there is a corridor. Without lift it is less than a degree wide, and a little lift
  makes it three times as wide.
- From a low orbit, a capsule without lift feels about 8 g, a glider hardly 2. The glider gets less
  heat per second and more in all.
- Heat grows with $v^3\sqrt{\varrho/r_n}$. A blunt nose is a cool nose.
- A ship with a fixed angle of attack steers by its bank. It chooses the range with the size of the
  angle, and the direction with its sign.
- A forecast that is repeated often may be simple. It must know how the pilot will behave.

## Exercises

**1.** Compute the kinetic and the potential energy of one kilogram in an orbit at 200 kilometers.
How many kilograms of water of 20 degrees could it turn into steam?
*Hint:* To warm a kilogram by one degree takes 4.19 kilojoules, and to evaporate it 2,260.

**2.** Derive the two formulas of Allen and Eggers from
$v = v_E\thinspace e^{-\varrho H/(2\beta\sin\gamma_E)}$.
*Hint:* The deceleration is a function of $\varrho$ alone. Where is its derivative zero?

**3.** A probe reaches Mars with 5.6 kilometers per second and an angle of 12 degrees. The height
$H$ is about 11 kilometers there. How large is the load? At which density does it occur for $\beta$
= 100, 350 and 1500 kg/m²? Compare this with the air at the ground, 0.02 kg/m³. What does this mean
for heavy landers?
*Hint:* $\varrho = \beta\sin\gamma_E/H$.

**4.** By how much does the heating at the nose change if its radius is ten times smaller? If the
density is doubled? If the speed is halved?
*Hint:* You need no computer, but `heat` is there if you want to be sure.

**5.** Start above the longitudes −60, −30 and 0 degrees instead. How far is the runway beside the
path when the ship begins its entry? Does it always arrive?
*Hint:* `Homecoming::bearing` gives a distance and a direction. The angle between path and direction
tells the rest.
