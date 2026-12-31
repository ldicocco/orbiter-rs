# Appendix D · Answers to the Exercises

Most answers come with a small program. It is in the folder `volume-4/code/examples`, with the name
`appd_answers_N`, and what it prints is in `volume-4/code/output`. If your own answer looks
different and gives the same numbers, it is just as good.

## Chapter 1: The Delta-glider

**1.** From $T_d/T_0 = 1 + 0.2\thinspace M^2$ follows $M = \sqrt{(T_d/T_0 - 1)/0.2}$:

```text
3200 K at Mach 8.29
3500 K at Mach 8.70
```

Three hundred kelvins more give the engine less than half a Mach number, because the heat grows with
the square of the speed. In both models the shocks end the ride earlier, at Mach 7.8.

**2.** At Mach 0 the air behind the intake has the temperature of the air in front of it,
$T_d = T_0$. Then $T_e = T_b\thinspace T_0/T_d = T_b$. The gas leaves the nozzle as hot as the burner has
made it, no heat has become speed, and $v_e = 0$. With $v_0 = 0$ nothing is left in the formula for
the thrust. The fire needs a pressure to push against, and only speed gives it one.

**3.** $p_0\thinspace e^{-kt/V} = p$ gives $t = \frac{V}{k}\ln\frac{p_0}{p}$, and here the pressure falls to
a hundredth:

```text
 0.2 m³/s: 92.103 s
1000 m³/s: 0.018 s
```

A minute and a half through the valve, or less than a fiftieth of a second through the door. The
original's number for the door is not realistic, by the way. At the speed of sound, a flow of 1000
cubic meters per second needs a hole of five square meters, and that is larger than the whole lock.

**4.** The probability of being whole after the time $t$ is $e^{-\alpha t}$. It is 0.9 for
$t = -\ln(0.9)/\alpha$:

```text
0.35 s, and the check: 10 % are broken
```

A third of a second. Ten percent too much pressure is not a warning. It is the end.

**5.** What the engine swallows is proportional to the area of its intake. So it is enough to make
the intake smaller until both numbers fit:

```rust
/// The ramjet of the DG-S with an intake that is as small as it has to be.
fn honest(mach: f64) -> Ramjet {
    let engine = glider::ramjet(FlightModel::Complex);
    let speed = mach * US_STANDARD_1976.speed_of_sound(HIGH);
    let in_front = US_STANDARD_1976.at(HIGH).density * speed * engine.intake;
    let swallowed = engine.run(&inflow(mach), 0.0).air;
    Ramjet {
        intake: engine.intake * (in_front / swallowed).min(1.0),
        ..engine
    }
}
```

For the drag, a search finds the angle of attack at which the wings carry 25 tonnes:

```rust
/// The drag of a ship of 25 tonnes that flies level, in newtons.
fn level_drag(mach: f64) -> f64 {
    let frame = delta_glider(true).airframe;
    let speed = mach * US_STANDARD_1976.speed_of_sound(HIGH);
    let load = |attack: f64| {
        let velocity = DVec3::new(0.0, -attack.sin(), attack.cos()) * speed;
        frame.load(&Posture {
            stream: Stream {
                velocity,
                density: US_STANDARD_1976.at(HIGH).density,
                mach,
            },
            spin: DVec3::ZERO,
            controls: AirControls::default(),
            states: &[],
            stopping: DVec3::INFINITY,
            bulk: 0.0,
        })
    };
    // The smallest angle that carries it.
    let weight = 25e3 * STANDARD_GRAVITY;
    let (mut low, mut high) = (0.0, FRAC_PI_4 / 3.0);
    for _ in 0..50 {
        let middle = 0.5 * (low + high);
        if load(middle).lift < weight {
            low = middle;
        } else {
            high = middle;
        }
    }
    load(high).drag
}
```

```text
5. an intake that takes only what it meets, 20 km high
   Mach    swallowed     thrust of both        with the honest one     drag
      3      44 kg/s             104 kN      44 kg/s     104 kN      85 kN
      4     152 kg/s             321 kN     105 kg/s     222 kN     140 kN
      5     405 kg/s             557 kN     131 kg/s     226 kN     208 kN
      6     805 kg/s             550 kN     157 kg/s     196 kN     291 kN
      7     973 kg/s             504 kN     184 kg/s     132 kN     386 kN
```

Up to Mach 3 the two engines are the same. At Mach 5 the honest one is only a little stronger than
the drag, and at Mach 6 it is weaker. The ship would stop accelerating at about Mach 5.2, and the
rockets would have to take over there. Going higher does not help, because both the thrust and the
drag fall with the density.

This is a normal result. For real engines of this kind, a thrust that is just larger than the drag
is already a success.

**6.** Give other numbers to `Corridor`, and add up the bill as in `ch01_ascent`:

```text
pressure   handover       main    ramjets     both
  40 kPa   Mach 3.5    4818 kg     627 kg  5445 kg
  70 kPa   Mach 3.5    4819 kg     618 kg  5438 kg
 100 kPa   Mach 3.5    4835 kg     654 kg  5489 kg
  70 kPa   Mach 3.0    4730 kg     761 kg  5491 kg
 100 kPa   Mach 3.0    4754 kg     775 kg  5529 kg
```

It hardly matters. All results lie within two percent. A lower pressure means less drag, but less
thrust as well, so the ship stays in the air for longer. A higher pressure brings more of both. If
the rockets stop earlier, the main tank keeps 90 kilograms more, but the ramjets are still weak at
Mach 3, they need more time, and they burn 140 kilograms more. The numbers of the chapter are close
to the best ones, and that is no surprise. We tried a few before we wrote it.

## Chapter 2: Panels

**1.** The mouse needs the inverse, and the button the formula for drawing:

```rust
let on_panel = place.on_panel(DVec2::new(500.0, 700.0));
let in_window = place.origin + place.scale * DVec2::new(1085.0, 20.0);
```

```text
the pointer is at [400.0, 222.0] on the panel
the button is at [1356.2, 447.5] in the window
```

The pointer is over the left display, and the button is the red one that silences the warning.

**2.** The window shows 50 pixels above its middle and 50 below. 15 pixels are 10 meters per second,
so 50 pixels are 33.3:

$$
12 \pm \frac{50 \cdot 10}{15} = 12 \pm 33.3.
$$

You see the tape from −21.3 to 45.3 meters per second.

**3.** They change 15 times. The first change comes at once, when the lever moves. A lamp that
blinks once in a second changes every half second, and 6.7 seconds have room for 13 of these
changes. The last one comes at the end, when the lamps stop blinking. The output of the chapter has
the same 15 lines.

**4.** Before and after, the pointer is over the same point of the panel:

$$
\frac{\mathbf{p}-\mathbf{o}}{s} = \frac{\mathbf{p}-\mathbf{o}'}{s'}
\quad\Rightarrow\quad
\mathbf{o}' = \mathbf{p} - (\mathbf{p}-\mathbf{o})\thinspace \frac{s'}{s}.
$$

That is the line with `zoom.around`. For the pointer of the first exercise and a panel that grows by
a half, the corner goes far to the left and up, and the point under the pointer is the same:

```text
the corner goes from [0.00, 422.50] to [-250.00, 283.75]
under the pointer is still [400.0, 222.0]
```

**5.** All places are in the lists of the elements, and the size of an area is the product of its
sides:

```rust
let touched = main
    .console
    .elements
    .iter()
    .flat_map(|element| &element.touch);
let mut places: Vec<_> = touched
    .map(|(area, act)| (area.right.length() * area.down.length(), act))
    .collect();
places.sort_by(|(one, _), (other, _)| one.total_cmp(other));
let mut kinds = BTreeMap::<_, usize>::new();
for (_, act) in &places {
    let kind = match act {
        Act::Order(_) | Act::Repeat(_) => "orders at once",
        Act::Hold(_) | Act::Wish(..) => "works while held",
        Act::Press(..) | Act::PressBelow(..) | Act::Page(_) => {
            "button of a display"
        }
        Act::Pull(_) => "lever that follows",
        Act::Dim(..) => "knob of a light",
    };
    *kinds.entry(kind).or_default() += 1;
}
```

```text
30 x button of a display
 3 x lever that follows
27 x orders at once
10 x works while held
the smallest one has 196 square units: Order(Follow(Altitude))
the largest one has 7420 square units: the lever Hover
```

30 of the 70 places are buttons of the two displays. The smallest places are those that switch on
the autopilot of Chapter 11, 14 units wide and 14 high. On a window with a width of 1280 points,
that is much smaller than a fingertip on a screen.

**6.** Before every step, the pilot holds the control:

```rust
if second == "thrust"
    && let Some(mut pilot) = world.get_mut::<Pilot>(ship)
{
    pilot.hold(Control::Fire(Group::PitchUp), 1.0);
}
```

```text
thrust: 113 to 126 corners in a picture, 120 in the middle
drift: 112 to 124 corners in a picture, 116 in the middle
```

It hardly matters whether the thrusters fire. A ship that has begun to turn goes on turning, and
then the horizon and the compass are never still. The two have 120 corners together, and these are
nearly all that change. Compare that with the 699 corners that could.

## Chapter 3: The Virtual Cockpit

**1.** With a field of view of 60°, one radian is $450/\tan 30° = 779$ pixels. The knob covers
$0.02/0.53 = 0.038$ radians. With 20°, one radian is 2552 pixels:

```text
29 pixels with a field of view of 60°
96 pixels with a field of view of 20°
```

`Z` makes a knob more than three times as large. That is easier than leaning forward by ten
centimeters, which makes it a quarter larger.

**2.** For a mark straight ahead, $\beta = 0$, and it leaves the glass when the eye is as far from
the middle as the edge: 7.5 centimeters. A mark 10° to the right goes through the glass at
$x = e + 30.8 \tan 10° = e + 5.4$ centimeters. It leaves the glass on the left side when $x = -7.5$,
and that is at $e = -12.9$ centimeters. To the right there are only 2.1 centimeters.

**3.** The step of a number between $2^k$ and $2^{k+1}$ is $2^{k-52}$. It is larger than
$10^{-4} \approx 2^{-13.3}$ from $k = 39$ on:

```rust
let mut power = 1.0_f64;
while power.next_up() - power < 1e-4 {
    power *= 2.0;
}
```

```text
from 5.498e11 m on, 3.7 au
```

That is between Mars and Jupiter. The cockpit of a glider at the moons of Jupiter would tremble a
little if we computed it among the planets.

**4.** The arc is $r\varphi = 20 \cdot 0.873 = 17.5$ centimeters long, and the chord
$2r\sin(\varphi/2) = 16.9$. The difference is so small that a flat area is good enough for a hand
that holds a lever.

**5.** The passengers win, and it does not help them:

```rust
let touched = room.console.elements.iter().flat_map(|e| &e.touch);
let middles: Vec<_> = touched.map(|(area, _)| middle(area)).collect();
for (seat, chair) in room.chairs.iter().enumerate() {
    let ahead = middles.iter().map(|middle| *middle - chair.eyes);
    let ahead =
        ahead.filter(|way| way.angle_between(DVec3::Z) < 60_f64.to_radians());
    let away = middles.iter().map(|middle| middle.distance(chair.eyes));
    let nearest = away.fold(f64::INFINITY, f64::min);
    println!(
        "   seat {seat}: {:>2}, and the nearest one is {nearest:.2} m away",
        ahead.count()
    );
}
```

```text
seat 0: 56, and the nearest one is 0.23 m away
seat 1: 93, and the nearest one is 1.37 m away
seat 2: 93, and the nearest one is 1.54 m away
seat 3: 93, and the nearest one is 2.50 m away
seat 4: 93, and the nearest one is 2.58 m away
```

From the seats behind, all switches are ahead, but they are far away and look small, and the back of
the pilot's seat is in the way. The pilot has 37 places outside of this circle: above the head and
beside the seat.

**6.** The distance of the center from the ray is the length of a cross product, if the direction is
a unit vector:

```rust
/// Whether a ray passes a center within a radius. The center has to be ahead.
fn meets_ball(ray: Ray, center: DVec3, radius: f64) -> bool {
    let way = ray.way.normalize();
    let to_center = center - ray.from;
    to_center.dot(way) > 0.0 && to_center.cross(way).length() <= radius
}
```

```text
both 24971, only the square 5029, only the ball 611
the ball misses 17% of the square
```

If we looked straight at the square, the ball would cover the part $\pi/4$ of it and miss 21% at the
four corners. But the pilot looks down on the buttons. The square looks lower than it is wide, and
the ball looks round from everywhere. So the ball misses a little less of the square, and reaches
out above and below it.

## Chapter 4: The Shuttle-A

**1.** The engines carry 137.9 tonnes. The ship, six containers and the tank of the small thrusters
have 135.7 of them:

```text
1355 kN carry 137.9 t, and 2.2 t of it may be fuel
it burns 45.1 kg/s: 50 s
```

That is 50 seconds, and in the first of them the ship does not even move. The pods are not a luxury.

**2.** $\sin\varphi = mg/F = 87.2 \cdot 1.62/770 = 0.183$. One angle is 10.6°, where the pods brake,
and the other one is 180° minus that:

```text
at 169.4° they carry the ship, and push it with 8.68 m/s²
```

Almost all of the force is left for the way ahead. Such a ship does not need its hover engines on
the Moon, except while the pods turn.

**3.** The area has to be larger by the factor $(71.6/5)^2$, which is about 205:

```text
Earth 1.2247 kg/m³    72 m/s
Mars  0.0200 kg/m³   345 m/s
for 5 m/s: 12826 m², a circle 104 m wide
two canopies of 25 m: 1473 m² and 14.8 m/s
```

One circle of 104 meters is not a parachute that anybody would like to fold. The two canopies of the
picture would bring the container down with 15 meters per second, like a jump from a height of 11
meters. On Mars, the original's number gives 345 meters per second. That is faster than sound there,
and it is why real landers on Mars use parachutes only for the first part of the way.

**4.** The number of a way has one bit for each clamp:

```rust
let hook = load.attachments[0].place;
// Where a container is, to the right and ahead.
let places = ship.attachments.iter().map(|hold| {
    let aside = hold.place.x - hook.x * hold.place.x.signum();
    DVec2::new(aside, hold.place.z - hook.z)
});
let places: Vec<_> = places.collect();
let center = |loaded: u32| {
    let held = places.iter().enumerate();
    let held = held.filter(|(hold, _)| loaded & (1 << hold) != 0);
    let moment: DVec2 = held.map(|(_, place)| load.empty_mass * *place).sum();
    moment / (mass + load.empty_mass * f64::from(loaded.count_ones()))
};
// What the small thrusters can hold: two of them on arms of 6 and of 15 meters.
let most = 9000.0 * DVec2::new(6.011, 15.0);
let ways = 0..1 << places.len();
let is_level = |way: &u32| (HOVER * center(*way)).abs().cmple(most).all();
let is_straight = |way: &u32| HOVER * center(*way).x.abs() <= most.x;
let level = ways.clone().filter(is_level).count();
let straight = ways.clone().filter(is_straight).count();
```

```text
4 of 64 with both hover levers together
20 with one lever for each
at most 0.85 m to a side: 1263 kN·m, and the pods have 2684
```

The four ways are: nothing, all four containers in front and in the middle, and one in front with
the one in the middle on the other side. The six containers of the scenarios are not among them. If
each hover engine has its own lever, it is enough to have as many on the right as on the left. And
for all the others there are the pods. Pointing up, each on its own side and with its own lever,
they have more than twice the torque that the worst loading needs.

**5.** The nose moves on a circle of latitude, which is smaller by the factor $\cos 85° = 0.087$:

```rust
for degrees in [0.0_f64, 60.0, 85.0, 89.0] {
    let (up, ahead) = degrees.to_radians().sin_cos();
    let (aside, rest) = 1_f64.to_radians().sin_cos();
    let nose = DVec3::new(aside, rest * up, rest * ahead);
    let [upright, lying] = [Layout::Upright, Layout::Lying]
        .map(|layout| layout.toward(nose).yaw.to_degrees());
    println!("   {degrees:>4}°{upright:>15.1}°{lying:>13.1}°");
}
```

```text
pitch    yaw, upright    yaw, lying
   0°            1.0°          1.0°
  60°            2.0°          1.0°
  85°           11.3°          1.0°
  89°           45.0°          1.0°
```

At 85° the yaw changes by more than 11°, and at 89° by 45. With the poles at the sides, the same
motion is an ordinary degree.

**6.** The autopilot loses:

```rust
let world = flight.app.world_mut();
put_in_place(world, is_in_place);
put_lever(world, ship, Lever::Pods, None, 0.0);
if is_in_place {
    put_lever(world, ship, Lever::Hover, Some(0), 0.748);
}
if let Some(mut autopilot) = world.get_mut::<Autopilot>(ship) {
    autopilot.start(Program::HoldLevel);
}
flight.wait(1.0, 0.02);
switch_clamp(flight.app.world_mut(), ship, 0);
```

```text
          in the center        in its place
seconds       nose    bank       nose    bank
      1       17.9°   -0.9°       17.8°   -0.9°
      2       17.4°   -0.6°       19.5°    7.5°
      3       16.8°   -0.4°       25.9°   32.6°
      4       16.2°   -0.2°       35.3°   76.6°
      5       15.6°   -0.0°       42.5°  143.4°
      6       15.1°   -0.0°       42.1° -130.5°
```

The container hung on the right side in front. Without it, the common center jumps to the left and
back, and the two levers are wrong at once. The ship goes over its left side and is on its back
after four seconds. If cargo is only a number, nothing jumps: the ship becomes lighter, and HLEVEL
goes on bringing the nose to the horizon.

## Chapter 5: The Space Shuttle Atlantis

**1.** Each step adds `felt` times its length to the sum. The speed has to be the one that an orbit
counts, with the center of the Earth at rest:

```text
the crew feels 8925 m/s in all
the speed grows from 408 to 7676 m/s
lost: 1657 m/s
```

A fifth of all that the engines give does not become speed. Most of it goes to gravity. As long as
the shuttle climbs, the engines have to carry it as well, and to carry a ship for a second costs up
to 9.8 meters per second. The rest goes to the drag of the air and to thrust that does not point
along the way. This is why a rocket hurries, and why it lies down early.

**2.** The function `inclination` is given, and its opposite is searched by cutting an interval into
halves:

```text
azimuth 42.9°, and 45.0° on a planet that does not turn
with this one, the orbit has 50.0°
```

Two degrees of azimuth are much. An orbit with 50.0 degrees and one with 51.6 cross each other at an
angle of at least 1.6 degrees, and to turn one into the other costs $2v\sin(0.8°) = 215$ meters per
second. The two small engines of the shuttle have less than 500 for the whole flight.

**3.** A part of a rocket is a burden if the others would be faster without it. As long as a booster
alone would accelerate more than the rest, it pushes. After that the rest has to carry it:

```rust
/// Compares what a booster could do alone with what the others can do without it.
fn burden() {
    const STEP: f64 = 0.1;
    let [orbiter, tank, solid] =
        [atlantis::orbiter(), atlantis::tank(), atlantis::booster()];
    let full = |ship: &orbiter_core::vessel::Design| {
        let fuel: f64 = ship.tanks.iter().map(|tank| tank.capacity).sum();
        ship.empty_mass + fuel
    };
    let engine = solid.thrusters[MOTOR].engine;
    let mut own = full(&solid);
    let others = full(&orbiter) + full(&tank);
    let times = (0..1260).map(|number| STEP * (f64::from(number) + 0.5));
    let mut pulls = times.map(|time| {
        let thrust = engine.thrust * booster(time);
        own -= thrust / engine.exhaust_speed * STEP;
        [time, thrust / own, MAIN[0] / (others - MAIN[1] * time)]
    });
    if let Some([time, alone, rest]) = pulls.find(|[_, alone, rest]| alone < rest) {
        println!(
            "   after {time:.0} s: {alone:.1} m/s² alone, {rest:.1} m/s² without it"
        );
    }
}
```

```text
after 125 s: 9.8 m/s² alone, 9.8 m/s² without it
```

The original lets them go one second later. The curve of the boosters falls so steeply at the end
that it hardly matters: they are strong, and a few seconds later they are nothing.

**4.** With full thrust, the acceleration is force divided by mass:

```text
at the end, 154 t and 4.3 g
from 440 s on, the engines run 47 s and not 53 s
```

It is only six seconds, so the limit costs almost nothing. It is there for the people and for the
structure of the ship.

**5.** The search is quick, and so we can simply try:

```text
per radian   away    aside
   0.0 m      1 mm  136.0°
   0.5 m      1 mm   51.2°
   1.0 m      1 mm   51.2°
   2.0 m      4 mm   48.0°
   4.0 m     15 mm    0.0°
   8.0 m    277 mm    0.0°
```

If the direction counts little, the hand reaches the satellite to a millimeter and comes from the
side, or even from below. From there no single joint can turn the hand without moving it away, and
to move it away is expensive. The search is stuck. If the direction counts too much, it is stuck in
the opposite way: the hand looks straight down, 28 centimeters beside the satellite, and does not
dare to move. A better search would turn two joints at the same time.

**6.** The orbit becomes worse with every longer step:

```text
0.10 s: -826 × 350 km, from 150.3 km with 7567 m/s
0.05 s: -530 × 351 km, from 142.8 km with 7676 m/s
```

With 0.02 seconds, it was −376 × 351 kilometers. The highest point is always right, because the
autopilot waits for it. But the longer the steps are, the higher and the slower the shuttle arrives,
and the lowest point pays for it. The reason is in `follow`. It learns how the shuttle turns only at
the end of a step, and its answer works only in the next one. If you let go of the stick, all other
ships in this book fly on as they are. The shuttle has to be balanced all the time, like a broom on
a hand, and with your eyes open only ten times per second this is harder.

## Chapter 6: The Launchpad

**1.** Half of the effect is at $z + \frac{1-z}{2} = 0.625$ of the way. The stick that is pushed to
0.3 in both directions is $\sqrt{0.18} = 0.42$ away from the middle. Two separate zones do not know
this:

```text
    stick         each axis      round zone
0.30  0.30    0.07  0.07    0.16  0.16
0.20  0.20    0.00  0.00    0.03  0.03
0.90  0.10    0.87  0.00    0.87  0.10
0.70  0.70    0.60  0.60    0.70  0.70
```

For them each direction is only a little outside, and the effect is less than half of what the round
zone gives. In the second row the stick is 0.28 away from the middle, outside a round zone, and the
separate ones still say nothing. The third row shows what a pilot feels: a stick that is pushed
almost straight to the right goes exactly to the right with separate zones. This helps with rolling,
where nobody wants to pitch by accident. So the original keeps them apart, and we do, too.

```rust
/// The way of a stick in two directions, with a round zone in the middle.
fn without_disk([x, y]: [f64; 2], dead_zone: f64) -> [f64; 2] {
    let way = x.hypot(y);
    let effect = without_middle(way, dead_zone);
    [x, y].map(|part| if way > 0.0 { part * effect / way } else { 0.0 })
}
```

**2.** The last digit is rounded, so the error is at most half of it: $\delta v = 5 \cdot 10^{-5}$
meters per second. Along the orbit it changes the semi-major axis by $\Delta a = 2a\thinspace \delta v/v$,
and in each revolution the ship gains or loses $3\pi\thinspace \Delta a = 6\pi a\thinspace \delta v/v$. A revolution
takes $T = 2\pi a/v$, so this is $3\thinspace \delta v\thinspace T$, and after the time $t$ it is $3\thinspace \delta v\thinspace t$.
For a day we get $3 \cdot 5\cdot 10^{-5} \cdot 86{,}400 = 13$ meters.

It is not much. But a ship that is saved 50 meters in front of a docking port and flies on for a day
is somewhere else, and two flights that should be the same are not. Our files have all digits, and
this costs only a few bytes.

**3.** The file still says `false` in the first case, and `true` in the second:

```text
file false, option Some(true), then None: file false
file false, option Some(true), then Some(false): file false
file true, option Some(false), then Some(true): file true
file false, option None, then Some(true): file true
```

At the start `damage` was `true` because of the option, and at the end it is `false`. This is a
change that somebody has made, so it goes into the file, where it was `false` anyway. If nobody
touches the switch, the option leaves no trace.

There is one case that this rule cannot see. Somebody starts with `--damage`, likes it, and wants to
keep it. The switch is already on, and switching it off and on again changes nothing either. For
this the option has to go, and then the switch works.

**4.** Whoever is there after the flight, and was not there before, is left behind:

```rust
/// The names of all entities that are there after a flight and were not there before it.
fn left_behind(
    world: &mut World,
    flight: impl FnOnce(&mut World) -> Result,
) -> Result<Vec<String>> {
    let all = |world: &mut World| -> BTreeSet<Entity> {
        let mut entities = world.query::<Entity>();
        entities.iter(world).collect()
    };
    let before = all(world);
    flight(world)?;
    let after = all(world);
    let names = after.difference(&before).map(|thing| {
        let name = world.get::<Name>(*thing).map(ToString::to_string);
        name.unwrap_or_else(|| thing.to_string())
    });
    Ok(names.collect())
}
```

```text
the second time: a forgotten lamp
```

Compare the second flight and not the first. The first one also creates what stays for good reasons.

**5.** The name ends with the number, after the last space. Files without a number are not ours:

```rust
/// The files that can go, if only the last few of every flight shall stay.
fn superfluous(names: &[&str], keep: usize) -> Vec<String> {
    let mut numbered: Vec<_> = names
        .iter()
        .filter_map(|name| {
            let (flight, number) = name.rsplit_once(' ')?;
            Some((flight, number.parse::<u32>().ok()?, *name))
        })
        .collect();
    numbered.sort();
    let flights = numbered.chunk_by(|one, other| one.0 == other.0);
    let old = flights.flat_map(|files| &files[..files.len().saturating_sub(keep)]);
    old.map(|(_, _, name)| (*name).to_owned()).collect()
}
```

The list in the program is short, so it keeps only the last two of every flight, and two of its six
files can go. As a number, 3 is smaller than 10. As a text, too, as long as it is written `0003`,
but after 9999 files this ends. Delete old files only when the new one is written, and not before.
If the disk is full, the old ones are the only ones.

**6.** Two letters are exchanged, and this counts as two changes. The distance of two words follows
from the distances between their beginnings. The last letter is either changed, or added, or taken
away, and the best of the three counts:

```rust
/// How many letters somebody has to change, add or take away to turn one word into the
/// other.
fn distance(one: &str, other: &str) -> usize {
    let other: Vec<char> = other.chars().collect();
    // The distances from the letters so far to every beginning of the other word.
    let mut row: Vec<usize> = (0..=other.len()).collect();
    for (i, letter) in one.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, expected) in other.iter().enumerate() {
            let changed = diagonal + usize::from(letter != *expected);
            diagonal = row[j + 1];
            row[j + 1] = changed.min(row[j] + 1).min(diagonal + 1);
        }
    }
    row.last().copied().unwrap_or_default()
}
```

```text
2  Delta-glider/Docked at ISS
2  Demo/Docked at ISS
9  Delta-glider/DG and DG-S
```

The next name has nothing to do with it and is nine changes away. A search that forgives one change
for every four letters would find what was meant and nothing else.

## Chapter 7: Dialogs and Tools

**1.** The glider moves on the circle of its latitude, and this circle is smaller than the equator
by the factor $\cos\varphi$. Two directions from the center of the Earth to two points of this
circle are closer together than the points are apart on the circle. For a turn by the angle
$\alpha$, half of the angle $\beta$ between them follows from

$$
\sin\frac{\beta}{2} = \cos\varphi\thinspace \sin\frac{\alpha}{2} .
$$

```text
latitude  0.0°: 75.21°
latitude 23.0°: 68.34°
latitude 51.6°: 44.55°
latitude 90.0°:  0.00°
```

Only on the equator are the two angles the same. At the poles nothing moves. For the station the
line with 51.6° is the wrong one: at the moment of the jump it is not at its northernmost point, but
at 44° north, and $\cos 44.13°$ gives the 51.95° of the table.

**2.** At the lowest point the square of the speed is $\mu\thinspace (1+e)/r_p$. From $e = 0$ to $e = 1$ it
doubles, so the speed grows by the factor $\sqrt 2$, at every height and for every planet:

```text
7673 m/s, 10851 m/s: 3178 more
factor 1.414214
```

This is the speed of escape. With 3.2 kilometers per second more you leave the Earth for good, and
with a little less you fly to the Moon (Volume 2, Chapter 17).

**3.** A jump costs less than a millisecond, so we can simply try every minute:

```rust
/// The angle between two ships, seen from the center of the body around which the first
/// one flies.
fn angle(world: &World, ship: Entity, other: Entity) -> Option<f64> {
    let cockpit = Cockpit { world, ship };
    let center = cockpit.center(ship)?;
    let [one, other] = [ship, other].map(|ship| cockpit.motion(ship, center));
    Some(one?.position.angle_between(other?.position))
}

/// When a ship is over somebody on the ground for the next time, and how large the angle
/// between them is at this moment. Afterward the world is as it was.
fn next_pass(
    world: &mut World,
    ship: Entity,
    ground: Entity,
    limit: f64,
) -> Option<(f64, f64)> {
    const MINUTE: f64 = 1.0 / 1440.0;
    let start = world.resource::<Clock>().date();
    let mut best: Option<(f64, f64)> = None;
    for minute in 1..=3 * 1440 {
        let date = start + f64::from(minute) * MINUTE;
        jump(world, date, Moves::default());
        let now = angle(world, ship, ground)?;
        match best {
            // It comes nearer, or is still too far away.
            _ if now > limit && best.is_none() => {}
            Some((_, nearest)) if now > nearest => break,
            _ => best = Some((date, now)),
        }
    }
    jump(world, start, Moves::default());
    best
}
```

```text
now        Wed Mar 14 00:40:41 2001
next pass  Wed Mar 14 06:24:41 2001, 1.5° away
the search has moved the station by less than a meter: true
```

At the end the function jumps back, and the world is as it was. This works because along an ellipse
there and back is the same way. With `Way::Vanish` it would not. In a minute the station flies
almost four degrees, so the best moment can be half a minute and two degrees away from the best
minute. Whoever needs it more exactly searches again around it, in steps of a second. And with the
real gravity of the Earth the answer becomes worse from hour to hour, as the table in the chapter
shows.

**4.** The way back is in the world as long as nobody has changed it. So read first, and change
afterward:

```rust
/// Changes a ship, and says with which changes everything becomes as it was.
fn change(world: &mut World, ship: Entity, new: Edit) -> Result<Vec<Edit>, Obstacle> {
    let cockpit = Cockpit { world, ship };
    let stands = world.get::<Landed>(ship).is_some();
    let turning = world.get::<Attitude>(ship).map(|turning| turning.0);
    let before = match new {
        Edit::Fly(..) if !stands => {
            let center = cockpit.center(ship);
            let motion =
                center.and_then(|body| Some((body, cockpit.motion(ship, body)?)));
            let motion = motion.map(|(body, state)| Edit::Fly(body, state));
            motion.into_iter().collect()
        }
        Edit::Turn(_) => {
            let old = turning.map(|turning| Edit::Turn(turning.attitude));
            old.into_iter().collect()
        }
        Edit::Spin(_) => {
            let old = turning.map(|turning| Edit::Spin(turning.spin));
            old.into_iter().collect()
        }
        Edit::Fill(..) => {
            let tanks = parts_with::<Tank>(world, ship).into_iter().enumerate();
            let levels = tanks.filter_map(|(number, tank)| {
                let tank = world.get::<Tank>(tank)?;
                Some(Edit::Fill(Some(number), tank.contents / tank.capacity))
            });
            levels.collect()
        }
        // How the ship stood on the ground, and who was at its port: one would have to
        // remember more than an `Edit` can say.
        Edit::Fly(..) | Edit::Stand(..) | Edit::Dock(..) | Edit::Undock(_) => {
            Vec::new()
        }
    };
    edit(world, ship, new)?;
    Ok(before)
}
```

`Fly`, `Turn` and `Spin` need one change to go back. `Fill` needs as many as there are tanks, for
they can be full to different heights. A ship that stood on the ground, or a port that was opened,
would need more than an `Edit` can say: how it stood on its wheels, who was docked to whom, and with
which speed they parted. For these cases it is simpler to save the scenario before every change, and
to load it again.

**5.** Split the line at the first space, and let `FromStr` read the rest:

```rust
/// What somebody can type.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Typed {
    Warp(f64),
    Later(f64),
    Date(Date),
    Pause,
}

/// What is wrong with a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NotACommand;

impl FromStr for Typed {
    type Err = NotACommand;

    fn from_str(line: &str) -> Result<Self, NotACommand> {
        fn read<T: FromStr>(text: &str) -> Result<T, NotACommand> {
            text.parse().map_err(|_| NotACommand)
        }
        let (word, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        match (word, rest.trim()) {
            ("pause", "") => Ok(Self::Pause),
            ("warp", warp) => read(warp).map(Self::Warp),
            ("date", date) => read(date).map(Self::Date),
            // Hours are more useful than days, and `+` is a sign that numbers can have.
            ("later", hours) => read(hours).map(Self::Later),
            _ => Err(NotACommand),
        }
    }
}
```

```text
warp 100               Ok(Warp(100.0))
later -2.5             Ok(Later(-2.5))
date 2026-12-31 18:00  Ok(Date(Date { year: 2026, month: 12, day: 31, hour: 18, minute: 0, second: 0 }))
pause                  Ok(Pause)
warp x                 Err(NotACommand)
```

A wrong line gives an error and never a wrong command. In Chapter 11 a whole language takes the
place of this enum.

## Chapter 8: Recording a Flight

**1.** The pause is $0.1/n$ with $n = \sqrt{\mu/r^3}$. The error is $r\cdot 0.1^4/384$, and this is
always the same part of the radius, one in 3.84 million:

```text
1. orbits around the Earth
   space station:     88 s    1.8 m
   geostationary:   1371 s   11.0 m
            Moon:  37749 s  100.1 m
```

For the Moon, one point in ten hours would do, and the film would be a hundred meters off. The Moon
has a diameter of 3,476 kilometers, and nobody would see it.

**2.** The engine makes two corners, and each needs a point. There is one difficulty. The recorder
looks at the end of a step and finds that the engine has worked. The corner was at the beginning of
this step. So the extra point needs the state from one step before:

```rust
/// A ship that flies ahead and lets its engine work for 1.2 seconds with 10 m/s².
fn burn(time: f64) -> StateVector {
    let [begin, end, thrust] = [3.1, 4.3, 10.0];
    let on = (time - begin).clamp(0.0, end - begin);
    let after = (time - end).max(0.0);
    let way = 100.0 * time + thrust * on * (0.5 * on + after);
    StateVector {
        position: DVec3::X * way,
        velocity: DVec3::X * (100.0 + thrust * on),
    }
}

/// How many places a recorder writes, and how far the film is from the flight, at worst.
/// If it `minds` the engine, it also writes a place whenever this changes.
fn record_burn(minds: bool) -> (usize, f64) {
    let mut pen = Pen::new(Style {
        path: Axes::Stars,
        turns: Axes::Stars,
        real_time: false,
    });
    let mut before = false;
    for step in 0..=200 {
        let time = f64::from(step) / 20.0;
        // The engine worked during the step that ends now.
        let works = burn(time).velocity.x > burn(time - 0.05).velocity.x;
        let has_changed = before != works;
        // The corner is where this step has begun, not where it ends.
        let time = if minds && has_changed {
            time - 0.05
        } else {
            time
        };
        before = works;
        let sight = Sight {
            time,
            real_time: time,
            date: 0.0,
            body: "Earth",
            seen_from: &|_| Some((burn(time), Spin::default())),
            attitude: DQuat::IDENTITY,
            is_landed: false,
            engines: &[f64::from(u8::from(works))],
            tanks: &[],
        };
        pen.note(&sight, step == 0 || step == 200 || (minds && has_changed));
    }
    let leg = &pen.finish().path[0];
    let errors = (0..=1000).filter_map(|step| {
        let time = f64::from(step) / 100.0;
        let state = leg.state_at(time, 0.0, &Spin::default())?;
        Some(state.position.distance(burn(time).position))
    });
    (leg.samples.len(), errors.fold(0.0, f64::max))
}
```

```text
2. a burn of 1.2 seconds
   the rules of the original: 6 places, 0.464 m
             with the engine: 7 places, 0.000 m
```

Between the corners the acceleration is constant. This motion is a polynomial of second degree, and
the curve gives it back exactly. In the end there is only one point more, because after each extra
point the two seconds begin anew. A real recorder would have to remember the last state of each ship
all the time. That is not much, but it is needed only for this.

**3.** The largest angular acceleration of a sway is $A\thinspace \omega^2$ with
$\omega = 2\pi/60\thinspace \text{s}$. Slerp is the straight line of rotations, so the error is at most
$A\thinspace \omega^2 h^2/8$:

```text
3. a ship that sways
    1.00 s: 0.007°, rule 0.007°
    2.00 s: 0.027°, rule 0.027°
    3.82 s: 0.100°, rule 0.100°
    8.00 s: 0.430°, rule 0.439°
```

For 0.1° the pause may be 3.8 seconds. Twice the pause means four times the error, not sixteen times
as with the places. If the files had the spin of the ship, one could do better, but they do not.

**4.** Reading needs no world at all. A track knows its state at each second, and `over_ground`
takes off the velocity of the ground:

```rust
/// The greatest altitude in meters and the greatest speed over the ground in m/s, each with
/// its time.
fn facts(track: &Track, start: f64, spin: &Spin) -> [(f64, f64); 2] {
    let end = track.end().unwrap_or_default();
    let seen = (0..end as u32).filter_map(|second| {
        let time = f64::from(second);
        let state = track.path.first()?.state_at(time, start, spin)?;
        let ground = over_ground(state, spin, start + time / 86_400.0);
        Some((
            time,
            state.position.length() - EARTH,
            ground.velocity.length(),
        ))
    });
    seen.fold([(0.0, 0.0); 2], |[high, fast], (time, altitude, speed)| {
        [
            if altitude > high.1 {
                (time, altitude)
            } else {
                high
            },
            if speed > fast.1 { (time, speed) } else { fast },
        ]
    })
}
```

```text
4. from Mojave to Edwards
  GL-01S: 336 s
    highest after 85 s: 2229 m
    fastest after 64 s: 381 m/s
        4.6 s  TAKEOFF Earth
       29.8 s  GEAR UP
      276.9 s  GEAR DOWN
      279.0 s  AIRBRAKE OPEN
      330.4 s  LANDED Earth
```

The flight lasts five and a half minutes. The heights are those above the mean radius of the Earth,
and the desert of Mojave lies several hundred meters above it.

**5.** Two samples, one at each end. Between them the old ones stay as they are:

```rust
/// The part of a track between two times. It begins at time 0.
fn cut(track: &Track, [from, to]: [f64; 2], start: f64, spin: &Spin) -> Track {
    let inside = |time: f64| from < time && time < to;
    let path = track.path.iter().map(|leg| {
        let ends = [from, to].map(|time| {
            let state = leg.state_at(time, start, spin)?;
            let date = start + time / 86_400.0;
            Some((
                time,
                match leg.axes {
                    Axes::Stars => state,
                    Axes::Ground => over_ground(state, spin, date),
                },
            ))
        });
        let [first, last] = ends;
        let middle = leg.samples.iter().copied().filter(|(t, _)| inside(*t));
        let samples = first.into_iter().chain(middle).chain(last);
        Leg {
            samples: samples.map(|(time, state)| (time - from, state)).collect(),
            body: leg.body.clone(),
            axes: leg.axes,
        }
    });
    let events = track.events.iter().filter(|(time, _)| inside(*time));
    Track {
        path: path.collect(),
        turns: Vec::new(),
        events: events.map(|(time, it)| (time - from, it.clone())).collect(),
    }
}
```

```text
5. a part of it
  40 of 216 places
  at most 0.0002 m apart
```

A part of a cubic is a cubic, and it has the same states at its ends. So the shorter film is as good
as the long one. The two tenths of a millimeter come from the date. It is a number of about 52,000
days, its last binary digit is worth 0.6 millionths of a second, and in this time the ground moves
by a quarter of a millimeter. For the attitudes, which are missing here, one does the same with
`attitude_at`.

## Chapter 9: Sound

**1.** The way takes $d/c$ seconds. Of the volume, $125/3000$ is left by the distance, which are
27.6 decibels less. The air decides about the rest:

```text
1. an engine three kilometers away
   Earth: 340.3 m/s, after  8.8 s, -27.6 dB
    Mars: 218.3 m/s, after 13.7 s, -52.0 dB
   Venus: 426.8 m/s, after  7.0 s, -27.6 dB
```

On the Earth and on Venus the air carries everything. That the air of Venus has 90 times the
pressure of ours changes nothing in our simple rule. On Mars the pressure is six percent of that
from which on the air carries everything, and so 24 more decibels are gone. That is quieter than
anything that the program still plays at this distance on the Earth. The carbon dioxide there is
cold and heavy, so the sound is also late.

**2.** The velocity of the ship along the way is $+c/2$ while it comes and $-c/2$ when it has
passed. So the pitch falls by the factor $\frac{1 + M}{1 - M} = 3$. In semitones, which are factors
of $2^{1/12}$, that is $12\log_2 3 = 19$, or an octave and a fifth:

```text
2. a ship flies past
Mach 0.10: 1.22 times,  3.5 semitones
Mach 0.33: 2.00 times, 12.0 semitones
Mach 0.50: 3.00 times, 19.0 semitones
Mach 0.80: 9.00 times, 38.0 semitones
```

For an octave, $1 + M = 2(1 - M)$, so $M = 1/3$. One can turn this around. Whoever hears by how much
the pitch falls knows how fast an aircraft is, without seeing it.

**3.** A function measures the loudness in the middle:

```rust
/// The loudness in the middle of a transition between two parts of a sound, compared
/// with the sound itself. Both parts have the volume `share` there.
fn middle(sound: &[f64], share: f64) -> f64 {
    let loudness = |samples: &mut dyn Iterator<Item = f64>| {
        let squares = samples.map(|sample| sample * sample);
        squares.sum::<f64>().sqrt()
    };
    // One part begins a hundred periods of the tone after the other.
    let shift = 5000;
    let count = sound.len() - shift;
    let pairs = sound.iter().zip(&sound[shift..]);
    let mixed = loudness(&mut pairs.map(|(one, other)| share * (one + other)));
    mixed / loudness(&mut sound[..count].iter().copied())
}
```

```text
3. in the middle of a transition
  a half of each: hiss -3.0 dB, tone  0.0 dB
      √½ of each: hiss  0.0 dB, tone  3.0 dB
```

Two parts of a tone that swing together are the same sound twice. Their pressures add up, and halves
are exactly right. With $\sqrt{1/2}$ of each the tone gets three decibels louder at every seam. For
a melody neither is good. Its two parts do not swing together, and depending on where one cuts, they
add up or cancel each other. One has to look for a place where the end fits to the beginning.

**4.** The cone touches the ground, and this place moves as fast as the aircraft. If that is slower
than the sound at the ground, the sound runs ahead of the cone, and there is no bang. So the limit
is the ratio of the two speeds of sound:

```rust
/// The lowest Mach number whose boom reaches the ground from an altitude.
fn limit(altitude: f64) -> f64 {
    US_STANDARD_1976.speed_of_sound(0.0) / US_STANDARD_1976.speed_of_sound(altitude)
}
```

```text
4. booms that never arrive
  3.0 km: up to Mach 1.04
  7.6 km: up to Mach 1.10
 11.0 km: up to Mach 1.15
 20.0 km: up to Mach 1.15
```

At 11 kilometers the air is cold, and an aircraft up to Mach 1.15 is not heard below. The waves are
bent up again before they reach the ground. The boom of our shuttle left it at Mach 1.14 at an
altitude of 7.6 kilometers, where the limit is 1.10. It has arrived in nature, too.

**5.** The part of the direction that points to the right is between −1 and 1. A quarter of a circle
turns it into two volumes whose squares add up to 1:

```rust
/// The volumes for the left and the right ear, if a sound comes along `way`. The energy of
/// both together is always the same.
fn ears(way: DVec3, right: DVec3) -> [f64; 2] {
    let side = way.normalize_or_zero().dot(right);
    let (right, left) = ((side + 1.0) * FRAC_PI_4).sin_cos();
    [left, right]
}
```

```text
5. two ears
        left: 1.00 and 0.00
       ahead: 0.71 and 0.71
  half right: 0.23 and 0.97
       right: 0.00 and 1.00
```

Straight ahead both ears get 0.71, and not a half. For Kira one number is enough. Its `Panning` goes
from −1 to 1. It takes the roots of the two parts of a straight line instead of sine and cosine,
whose squares add up to 1 as well. In `sound.rs` the direction is that from the ear to the *puff*,
not to the ship. A fast aircraft is heard where it was, and one looks for it at the wrong place in
the sky.

## Chapter 10: Vessels as Plugins

**1.** The weight on the rim is $w^2 r$, so the wheel needs a radius of $g/w^2$. Whoever is 1.8
meters tall has a head on a circle that is smaller by this length. The part that is missing there is
$1.8/r$, whatever the rate:

```text
1. a wheel that turns twice in a minute
   Earth: 223.6 m,  0.8 % less at the head
    Mars:  84.8 m,  2.1 % less at the head
    Moon:  36.9 m,  4.9 % less at the head
```

A wheel for the gravity of the Earth is 450 meters across. This is why so many plans for stations
are content with the gravity of Mars, or turn faster and hope that people get used to it. The
station of the original turns 1.89 times in a minute, if one believes its file. That is just slow
enough.

**2.** This function throws away a third of the interval in each round, always one that cannot have
the summit:

```rust
/// The place of the largest value between two numbers, for a function with one hill there.
fn summit([mut low, mut high]: [f64; 2], height: impl Fn(f64) -> f64) -> f64 {
    while high - low > 1e-9 {
        let third = (high - low) / 3.0;
        let [left, right] = [low + third, high - third];
        if height(left) < height(right) {
            low = left;
        } else {
            high = right;
        }
    }
    (low + high) / 2.0
}
```

```text
2. the best tilt of a sail
    ours: 35.26°, where ours has 0.385 to the side
original: 45.00°, where ours has 0.354 to the side
```

Now with a derivative. The push to the side is $\cos^2\theta\sin\theta$. Its derivative is
$\cos^3\theta - 2\cos\theta\sin^2\theta$, and that is zero for $\tan^2\theta = 1/2$. So the best
tilt is $\arctan\sqrt{1/2}$, which is 35.26°. With one cosine only, as in the original, the push is
$\cos\theta\sin\theta$, or half of $\sin 2\theta$, with its summit at 45°. A pilot who has learned
to sail in the original loses 8 percent with us.

**3.** The pressure in the hole is that outside, but never less than 0.528 of that inside. From it
follow the temperature, the speed and the density of the stream:

```rust
/// How strongly air pushes a ship when it streams out through a hole, for a pressure
/// outside. Both pressures are parts of that inside, and so is the push for each square
/// meter.
fn jet(outside: f64) -> f64 {
    /// The ratio of the heat capacities of air.
    const GAMMA: f64 = 1.4;
    if outside >= 1.0 {
        return 0.0;
    }
    // In the hole air cannot be faster than sound, and then its pressure is this part.
    let limit = (2.0 / (GAMMA + 1.0)).powf(GAMMA / (GAMMA - 1.0));
    let hole = outside.max(limit);
    let cooling = hole.powf((GAMMA - 1.0) / GAMMA);
    // Density times the square of the speed, and what is left of the pressure.
    let stream = 2.0 * GAMMA / (GAMMA - 1.0) * hole.powf(1.0 / GAMMA) * (1.0 - cooling);
    stream + hole - outside
}
```

```text
3. the hatch in air
    0.00 outside: 1.268
    0.30 outside: 0.968
    0.50 outside: 0.768
    0.60 outside: 0.660
    0.80 outside: 0.369
    0.95 outside: 0.098
    1.00 outside: 0.000
```

In a vacuum this is the 1.268 of the chapter. Up to 0.528 the push falls exactly by the pressure
outside, because the stream stays the same, and only the air outside presses against it. On the
Earth both pressures are the same, and nothing happens. For the plugin, `leak` needs the pressure of
the air around the ship, and the flow has to end as well when both are equal. Without that the lock
would become empty at sea level.

**4.** A mirror takes twice the momentum of the light:

```text
4. IKAROS
  a mirror near the Earth: 1.79 mN
  measured: 63 % of it
  400 m/s need 1281 days
```

IKAROS felt 63 percent of what a perfect mirror feels. Its sail was not only a mirror: it had solar
cells, and wrinkles, and it did not always face the Sun. With this push it needs three and a half
years for 400 m/s. It was launched in May 2010 and had them in 2013. The distance from the Sun is
not the same all the time, so do not expect more than this from a single division.

**5.** The engine is one more block in the ship file. It sits below the center and pushes up:

```rust
    let engine = r#"
[[engine]]
groups = ["hover"]
at = [0, -1, 0]
push = [0, 1, 0]
thrust = 3400
flames = [{ length = 3, width = 0.3 }]
"#;
    let design = format!("{CRICKET}{engine}").parse::<Blueprint>()?.design;
```

```text
5. a Cricket for the Moon
  thrust 3400 N, weight 1701 N
  it hovers at 50 %
```

The center of the engine lies exactly below that of the ship, so it does not turn it. The keys for
the hover engines work at once, because the program asks the design and not the class. To land, the
Cricket still needs feet. They come into the block `[ground]`, and Appendix C of the manual lists
its keys.

## Chapter 11: Scripting with Lua

**1.** One step is as long as the warp times a sixtieth of a second, and it must be shorter than two
seconds. This is the case up to a warp of 120. So 100 works, and 1000 does not. The script can look
at the length of the step in every step. This one takes half of the limit:

```lua
-- Slows the time down before a damper of this strength looks too seldom.
function be_careful(damper)
  if damper * oapi.get_simstep() > 1 and oapi.get_tacc() > 10 then
    oapi.set_tacc(10)
  end
end

-- Holds a height with any time warp.
function hover_with_care(goal, spring, damper)
  proc.bg(hover, goal, spring, damper)
  while true do
    be_careful(damper)
    proc.skip()
  end
end
```

`hover` itself did not have to change, because it can work beside another job. The program flies
both scripts:

```text
1. one meter up, and how far the ship is from its goal in the fourth minute
   hover(1001, 0.25, 1)
     warp    1, at the end    1:     0.000 m
     warp   10, at the end   10:     0.000 m
     warp  100, at the end  100:     0.000 m
     warp 1000, at the end 1000:   998.843 m
   hover_with_care(1001, 0.25, 1)
     warp    1, at the end    1:     0.000 m
     warp   10, at the end   10:     0.000 m
     warp  100, at the end   10:     0.000 m
     warp 1000, at the end   10:     0.001 m
```

At a warp of 1000, one step has 17 seconds. `hover` corrects so late that each correction is larger
than the error. The ship swings wider and wider until it hits the Moon, and there it lies on its
back, 999 meters below its goal. The first look of the other script comes too late as well. But
after that it has all the time it needs to come back.

**2.** Take the goal as the zero of the height $h$. The script looks, and then the acceleration
$a = -k_p h - k_d \dot h$ stays the same for a step $\Delta t$:

$$
h' = h + \dot h\thinspace \Delta t + \tfrac12 a\thinspace \Delta t^2, \qquad
\dot h' = \dot h + a\thinspace \Delta t .
$$

If both numbers are multiplied by $z$ in each step, this gives a condition for $z$. With
$p = k_p\thinspace \Delta t^2$ and $d = k_d\thinspace \Delta t$ it is

$$
z^2 + \left(d + \tfrac{p}{2} - 2\right) z + \left(1 - d + \tfrac{p}{2}\right) = 0 .
$$

The motion dies away if both solutions are smaller than one in size. For $z^2 + bz + c$ that means
$c < 1$ and $\lvert b\rvert < 1 + c$. The first condition is $p < 2d$, or $k_p\thinspace \Delta t < 2k_d$.
The second one gives $d < 2$, or $k_d\thinspace \Delta t < 2$. The program has tried it for five pairs:

```text
2. the longest step, by trying and by the two formulas
   spring  damper    tried  2 kd / kp   2 / kd
     0.25       1     2.00       8.00     2.00
        1       2     1.00       4.00     1.00
        1     0.5     1.00       1.00     4.00
     0.25     0.1     0.80       0.80    20.00
      0.1       1     2.00      20.00     2.00
```

With critical damping $k_p = k_d^2/4$, and the first condition becomes $k_d\thinspace \Delta t < 8$. So the
damper breaks first, long before the spring. The spring breaks first if the damper is weak. Without
any damper, no step is short enough. This was the first experiment of the chapter.

**3.** It flies three times as high as it should:

```text
3. 1000 meters up on the Moon
            hover(2000, 0.25, 1)         go(2000, 20, 1)
      0 s       0.0 m     0.0 m/s       0.0 m     0.0 m/s
     25 s    1439.2 m    70.7 m/s     461.6 m    20.0 m/s
     50 s    2702.0 m    30.3 m/s     811.1 m     8.0 m/s
     75 s    2954.5 m   -10.1 m/s     934.4 m     2.8 m/s
    100 s    2197.2 m   -50.5 m/s     977.2 m     1.0 m/s
    125 s     830.1 m   -13.5 m/s     992.1 m     0.3 m/s
    150 s    1131.5 m    -0.6 m/s     997.2 m     0.1 m/s
    175 s    1000.1 m     0.0 m/s     999.0 m     0.0 m/s
    200 s    1000.0 m     0.0 m/s     999.7 m     0.0 m/s
    225 s    1000.0 m     0.0 m/s     999.9 m     0.0 m/s
    250 s    1000.0 m     0.0 m/s    1000.0 m     0.0 m/s
    275 s    1000.0 m     0.0 m/s    1000.0 m     0.0 m/s
    300 s    1000.0 m     0.0 m/s    1000.0 m     0.0 m/s
   highest: 2986.0 m and 1000.0 m
```

1000 missing meters are a wish for 250 m/s², and the engines give what they have. When the damper
finally says stop, the ship is fast, and only the weight brakes it: 1.6 m/s² on the Moon. From 20
m/s this takes $v^2/2g = 123$ meters. A limit for the speed is not enough, because the spring of
`hover` begins to brake only 80 meters before the goal. So the speed has to fall in proportion to
what is missing, but never faster than the weight allows. For a speed $v = s\thinspace h$ the ship has to
brake with $s\thinspace v$, and this is at most half of the weight if $s = g/2v _\text{max}$:

```lua
local function limit(value, most)
  return math.max(-most, math.min(most, value))
end

-- Goes to a height, but never faster than `fastest`.
function go(goal, fastest, damper)
  local v = vessel.get_focusinterface()
  local body = v:get_gravityref()
  v:set_navmode(NAVMODE.HLEVEL)
  while true do
    local missing = goal - v:get_altitude()
    local climb = v:get_groundspeedvector(REFFRAME.HORIZON).y
    local distance = oapi.get_size(body) + v:get_altitude()
    local weight = GGRAV * oapi.get_mass(body) / distance ^ 2
    -- Without this limit it is a spring with critical damping. With it, the ship brakes
    -- with half of its weight, and on the way up it has nothing else.
    local slope = math.min(damper / 4, 0.5 * weight / fastest)
    local wanted = weight + damper * (limit(slope * missing, fastest) - climb)
    v:set_thrustergrouplevel(THGROUP.HOVER, wanted / strongest(v))
    proc.skip()
  end
end
```

**4.** Put the $n$ letters in a row, with $k$ marks between them that say where the next star
begins. Behind the last mark are the letters that are left over. That is a row of $n + k$ things,
and $k$ of them are marks, so there are $\binom{n+k}{k}$ ways. The program counts them one by one
for small numbers, and it agrees. For $n = 30$ and $k = 10$ there are 847,660,528.

This is only the search from the first letter. `string.find` then begins again at the second one,
and so on. All of them together are $\binom{n+k+1}{k+1}$, or three billion:

```text
4. in how many ways Lua can try it
     n   k  from the first letter   from everywhere
     5   2                     21                56
    10   3                    286              1001
    20   5                  53130            230230
    30  10              847660528        3159461968
   > print(string.find(('a'):rep(24), ('a*'):rep(7) .. 'b'))
   nil
   > for i = 1, 10518300 do end print('done')
   line:1: the script works without a pause, call proc.skip()
   the first line has tried 10518300 ways
```

The last lines are the point of the exercise. A loop with ten million rounds is stopped. A search
that tries just as many ways is not, because for the counter of the cage it is a single instruction.

**5.** The second ship gets a wish for its speed: that of the first one, and a bit more for each
meter that is missing:

```lua
-- Lets one Quadcopter lead, and the other one fly beside it, `gap` meters to the right.
function fly_beside(leader, follower, course, speed, gap)
  local one = vessel.get_interface(leader)
  local other = vessel.get_interface(follower)
  one:set_alt(20)
  other:set_alt(20)
  one:set_course(course, speed)
  one:set_autoheading(true)
  local east, north = math.sin(course * RAD), math.cos(course * RAD)
  while true do
    local here, there = one:get_equpos(), other:get_equpos()
    -- From where the other one is to where it should be, in meters.
    local right = (here.lng - there.lng) * math.cos(here.lat) * here.rad + gap * north
    local up = (here.lat - there.lat) * here.rad - gap * east
    -- The speed of the leader, and more if something is missing.
    local x = speed * east + 0.3 * right
    local z = speed * north + 0.3 * up
    other:set_course(math.atan2(x, z) * DEG, math.min(math.sqrt(x * x + z * z), 10))
    proc.skip()
  end
end
```

```text
5. two Quadcopters, seen from the first one
           height        speed      ahead   to the right
     0 s   0.3   0.3 m   0.0 m/s    -7.3 m   -10.5 m
     5 s  14.2  14.2 m   3.4 m/s    -7.3 m    -6.7 m
    10 s  19.7  19.7 m   5.6 m/s    -7.2 m     7.5 m
    15 s  20.0  20.0 m   5.0 m/s     2.6 m     9.2 m
    20 s  20.0  20.0 m   5.0 m/s     8.3 m     1.9 m
    25 s  20.0  20.0 m   5.0 m/s    -1.1 m     6.3 m
    30 s  20.0  20.0 m   5.0 m/s    -4.7 m     5.2 m
    35 s  20.0  20.0 m   5.0 m/s     2.5 m     4.9 m
    40 s  20.0  20.0 m   5.0 m/s     0.4 m     5.0 m
    45 s  20.0  20.0 m   5.0 m/s    -0.1 m     5.0 m
    50 s  20.0  20.0 m   5.0 m/s     0.0 m     5.0 m
    55 s  20.0  20.0 m   5.0 m/s     0.0 m     5.0 m
    60 s  20.0  20.0 m   5.0 m/s     0.0 m     5.0 m
```

It is a damper with a moving goal. Without the speed of the leader, the follower would always hang
behind. Only the leader turns its nose into the wind. In our first try both of them did, and the
second one swung more and more: whenever it corrected its course it also turned, and its autopilot
took the turn for a change of speed.

## Chapter 12: Ephemerides from SPICE

**1.** The recurrence gives $T_2 = 2x\cdot x - 1 = 2x^2 - 1$ and
$T_3 = 2x\thinspace (2x^2 - 1) - x = 4x^3 - 3x$. For the sum, go backward from $c_2 = 1$ with $x = 0.5$:

$$
b_2 = 1, \qquad
b_1 = 2x\thinspace b_2 + c_1 = 1 + 2 = 3, \qquad
x\thinspace b_1 - b_2 + c_0 = 1.5 - 1 + 3 = 3.5 .
$$

With the cosines it is $3 + 2\cos 60° + \cos 120° = 3 + 1 - 0.5 = 3.5$.

**2.** With 13 coefficients the last term has degree 12, and that of degree 13 is the first one that
is missing. In half a piece of $d$ days, Titan turns through $\varphi = \pi d / 15.95$, and the term
is $2a\thinspace (\varphi/2)^{13}/13!$. Trying some lengths gives:

```text
pieces of 3 days:  0.0000001 m
pieces of 6 days:  0.0004202 m
pieces of 7 days:  0.0031169 m
pieces of 7.5 days:  0.0076428 m
pieces of 8 days:  0.0176858 m
pieces of 9 days:  0.0817725 m
```

So pieces of seven and a half days would be enough, two and a half times as long as those of JPL.
The thirteenth power is why the border is so sharp: one day more, and the error is about five times
as large. JPL has chosen shorter pieces because the estimate is for a circle. Titan's orbit has an
eccentricity of 0.029 and its neighbors pull at it, and both add faster waves.

**3.** `fit` finds the coefficients in the file again, as in `ch12_kernels`. From the end of each
piece, the program leaves out as many as possible while the sum of their sizes stays below a meter:

```rust
println!("\n3. Coefficients in winter.bsp:\n  body  now   for one meter");
let mut words = [0; 2];
for path in kernel.segments() {
    let pieces = pieces(&kernel, path);
    // So many are necessary that the others together stay below a meter.
    let enough = |piece: &Vec<DVec3>| {
        let mut left_out = 0.0;
        let last = piece.iter().rposition(|coefficient| {
            left_out += coefficient.length();
            left_out > 1.0
        });
        last.map_or(0, |last| last + 1)
    };
    let enough = pieces.iter().map(enough).max().unwrap_or(path.terms());
    println!("  {:>4}{:>5}{enough:>10}", path.body, path.terms());
    for (words, terms) in words.iter_mut().zip([path.terms(), enough]) {
        *words += path.count * (2 + 3 * terms);
    }
}
let [before, after] = words.map(|words| words * 8);
println!("  {before} bytes before, {after} after");
```

The Moon gets along with 9 instead of 13, and the planets with a few less than they have:

```text
body  now   for one meter
   1   14        10
   2   10         8
   3   13         8
   4   11         8
   5    8         6
   6    7         5
   7    6         5
   8    6         4
   9    6         4
  10   11         5
 301   13         9
 399   13         8
 199    2         2
 299    2         2
 501   16        15
 599   16        16
24624 bytes before, 17568 after
```

The paths become shorter by not even a third. Whoever wants small files has to make the pieces
longer as well. The lines for Io and Jupiter say something else: their last coefficients are close
to a meter already. Fewer terms would not do.

**4.** In the center of mass, both sides of a seesaw are in balance: the mass of the Earth times its
distance is the mass of the Moon times its own. So the ratio of the masses is the inverse ratio of
the distances, on every day the same:

```text
4. The Earth is heavier than the Moon by a factor of
  81.3005684663 at least and
  81.3005684663 at most
  81.3006 in the original's files
```

You have weighed the Moon with a file that has no masses in it. The kernel has them, in a way: the
integration needed them, and this ratio is one of its results. The configuration files of the
original are made from the same numbers.

**5.** On a circle, half the interval makes the error 16 times smaller:

```text
5.         interval     error   smaller by   nearest seam
Uranus        15000    5.3389                       0.001
Uranus         7500    0.9461          5.6          0.002
Uranus         3750    0.1706          5.5          0.002
Uranus         1875    0.0418          4.1          0.001
Titan          4100    0.4895                       0.415
Titan          2050    0.0306         16.0          0.466
Titan          1025    0.0029         10.4          0.002
Titan         512.5    0.0024          1.2          0.149
```

For Titan this is what happens, until only the grain of the date is left: an `f64` with some 60,000
days has steps of 0.6 microseconds, and in this time Titan moves by three and a half millimeters.
For Uranus the factor is never larger than 6. The last column shows why. The worst place is always
within half a percent of a seam between two pieces. The curve through the samples needs position and
velocity, and these are right there. But the error of a cubic depends on the fourth derivative, and
in a polynomial of degree 15 this one runs away near the ends. The moons shake Uranus so fast that
16 coefficients are not quite enough for its pieces of four days:

```text
The last three coefficients in a piece, in meters:
Uranus        1.345323    2.412320    2.460914
Titan         0.484316    0.063350    0.049103
```

So what the comparison finds is a ripple of some meters in the kernel, and not a mistake of the
cubic. A finer interval follows the ripple more closely, and this is not worth it.

**6.** The Earth moves around the Sun with 30 kilometers per second, and in 1.7 milliseconds it
comes 51 meters far. As seen from the Sun, or from another planet, it is out of place by up to this
distance. A ship in a low orbit is out of place with it, by the same 51 meters, and so nobody on
board can notice. Relative to the Earth the ship does not use the kernel at all. What remains is the
Moon, which is 1.7 meters away from where it should be at its speed of one kilometer per second.

## Chapter 13: Performance

**1.** A frame took 20 milliseconds before and takes 16.7 now. The 3.3 milliseconds that are gone
are half of the part, so it took 6.7. If it disappeared completely, 13.3 milliseconds would be left:

```text
1. The part took 6.67 ms.
   Without it there would be 75 frames per second.
```

The first step has already brought half of the possible gain. This is *Amdahl's law*, and it says:
when a part has become small, look for another one.

**2.** From the smallest window to the largest one, 8.06 million pixels cost 15.7 milliseconds. That
is 1.95 for each million, and 3.95 are left for a picture without any pixels: the shadows, for
example, do not depend on the window. The two sizes in between lie within 0.3 milliseconds of this
line. A display with 5120 by 2880 has 14.7 million pixels and needs 33 milliseconds. This is 30
pictures per second, on a computer that shows more than 80 in a window of 1280 by 720. On such a
display, do not fill the whole screen.

**3.** The list needs one look at every body, and the pull after it only a few:

```rust
/// The bodies with more than a millionth of all pulls at a place, and always the center.
fn strong(field: &Field, center: usize, place: DVec3) -> (Field, usize) {
    let here = field.bodies[center].ends[0].position + place;
    let pull = |index: usize| {
        let body = &field.bodies[index];
        body.mu / body.ends[0].position.distance_squared(here)
    };
    let all: f64 = (0..field.bodies.len()).map(pull).sum();
    let chosen: Vec<_> = (0..field.bodies.len())
        .filter(|&index| index == center || pull(index) > 1e-6 * all)
        .collect();
    let new_center = chosen.iter().position(|&index| index == center);
    let bodies = chosen.iter().map(|&index| field.bodies[index].clone());
    let few = Field {
        bodies: bodies.collect(),
        ..*field
    };
    (few, new_center.unwrap_or(0))
}
```

```text
3. 3 of 33 bodies are left.
   The error is 4e-12 m/s².
```

These are the Earth, the Moon and the Sun. A pull then takes a sixth of the time. The error is this
small because the Earth falls together with the ship: what counts is only the *difference* between
the pulls of Venus or Jupiter on both. The original renews its list once in a minute, so the list
costs nothing. Is it worth it? For three ships the step gets a microsecond shorter, and the list
must be right after every jump through time and space. We did without.

**4.** Put the ships on top of each other, all with nearly the same $x$. Then each interval on this
axis meets all the others, nobody can stop early, and the function looks at every pair:

```text
4. A tower of 1000 ships:
   sorted by x: 499500 looks
   sorted by y: 0 looks
```

The repair is to sort by the axis along which the boxes are spread most:

```rust
/// How many pairs `neighbors` looks at if it sorts by this axis.
fn looks(spans: &[Span], axis: usize) -> usize {
    let mut sorted: Vec<_> = spans.to_vec();
    sorted.sort_by(|a, b| a.low[axis].total_cmp(&b.low[axis]));
    let looks = sorted.iter().enumerate().map(|(place, one)| {
        let after = sorted[place + 1..].iter();
        after
            .take_while(|other| other.low[axis] <= one.high[axis])
            .count()
    });
    looks.sum()
}

/// The axis along which the boxes are spread most.
fn longest(spans: &[Span]) -> usize {
    let low = spans
        .iter()
        .fold(DVec3::INFINITY, |all, it| all.min(it.low));
    let high = spans
        .iter()
        .fold(DVec3::NEG_INFINITY, |all, it| all.max(it.low));
    (high - low).max_position()
}
```

Ships at a base stand on a plane and can be spread along two axes, and one of them is good enough.
Somebody who has thousands of ships in a cube needs a grid of cells instead of a line.

**5.** Ten days are 51.8 million steps of a sixtieth of a second, and before, each of them asked the
theory. Now there are eleven pieces, and each asks 14 times:

```text
5. Ten days with Titan:
   in real time   51840000 steps,  154 calls
   100,000 times       518 steps,  154 calls
```

Why eleven? The pieces lie at fixed dates, and a flight that begins in the middle of a day ends in
the middle of another one. With a warp of 100,000, a step is 28 minutes long. There are only 518 of
them, so the curves save little. If a step becomes longer than a fourteenth of a piece, they even
cost more than they save, but then there are few steps.

**6.** Cut the list into pieces of a fixed size, for example 64 numbers. Threads may share the
pieces as they like. In the end, one thread adds the sums of the pieces, always in the same order:

```rust
/// A sum in pieces of 64 numbers, however many threads there are.
fn sum(numbers: &[f64], threads: usize) -> f64 {
    const PIECE: usize = 64;
    let count = numbers.len().div_ceil(PIECE).div_ceil(threads);
    let add = |part: &[f64]| -> Vec<f64> {
        part.chunks(PIECE).map(|piece| piece.iter().sum()).collect()
    };
    thread::scope(|scope| {
        let workers: Vec<_> = numbers
            .chunks(count * PIECE)
            .map(|part| scope.spawn(move || add(part)))
            .collect();
        // The sums of the pieces are added in order, by one thread.
        let sums = workers.into_iter().map(|worker| worker.join());
        sums.flat_map(|sums| sums.expect("no panic")).sum()
    })
}
```

```text
6. 1 result from 4 numbers of threads
```

The result is not the same as that of a simple loop. But it is the same on every computer, and this
is what counts.

## Chapter 14: macOS, Linux and Windows

**1.** The checksums do not help, because they are on the same page. Whoever can replace the package
can replace its checksum, too. They only show that a download was damaged on its way, or that a copy
from another place is the same. A signature with a name helps, if you or your system look at the
name: the burglar can sign another program, but not with a certificate that belongs to us. The weak
point is then the place where we keep our key.

**2.** The first one is allowed, because we can choose MIT. The second one is not, because we would
have to fulfill both. The third one is allowed: `either` calls `both` for each side of an `OR`, and
`both` collects everything that is joined by `AND`. So `AND` binds more strongly, as `*` does before
`+`, and the expression means `MIT OR (Zlib AND GPL-3.0-only)`. The standard for these expressions,
SPDX, wants it this way.

**3.** Eight bytes say what it is. Then every file has a head, with its name in the first 16 bytes
and its size at place 48:

```rust
/// The name and the content of each file in an `ar` archive, such as a `.deb` package.
fn members(archive: &[u8]) -> Option<Vec<(&str, &[u8])>> {
    const HEAD: usize = 60;
    let mut rest = archive.strip_prefix(b"!<arch>\n")?;
    let mut found = Vec::new();
    while !rest.is_empty() {
        let (head, content) = rest.split_at_checked(HEAD)?;
        let head = str::from_utf8(head).ok()?;
        let (name, size) = (head.get(..16)?.trim(), head.get(48..58)?.trim());
        let (content, after) = content.split_at_checked(size.parse().ok()?)?;
        found.push((name.trim_end_matches('/'), content));
        // Everything begins at an even place.
        rest = after.get(content.len() % 2..).unwrap_or_default();
    }
    Some(found)
}
```

```text
3. What is in an archive:
   debian-binary   4 bytes
   odd             3 bytes
   last            8 bytes
```

The question marks matter. An archive comes from somewhere else, and may be cut off or be something
quite different. `split_at_checked` answers `None` then, where a slice would stop the program.

**4.** A text is compared letter by letter, and 4 comes after 3 and after 1:

```text
4. The newest as text: 2.4, as numbers: 2.35
```

The package would ask for version 2.4, every system would have it, and the program would not start
on the older ones. This mistake is common, and it sleeps until a number gets a second digit.

**5.** The series is $x - x^3/3! + x^5/5! - \dots$ Between two terms lies a factor of
$-x^2/(n(n-1))$, so one can begin with the last term and work toward the first:

```rust
/// A sine for numbers from 0 to 1 that needs only `+`, `*` and `/`.
fn sine(x: f64) -> f64 {
    let square = x * x;
    let powers = [17.0, 15.0, 13.0, 11.0, 9.0, 7.0, 5.0, 3.0];
    // x − x³/3! + x⁵/5! − ..., from the smallest term to the largest.
    let sum = powers
        .iter()
        .fold(0.0, |sum, n| -square / (n * (n - 1.0)) * (1.0 + sum));
    x + x * sum
}
```

The small terms are added first, and $x$ itself at the very end. So nearly all roundings happen to
small numbers, and only the last one to the result:

```text
5. Our sine: 4.0 % are not the nearest number,
   by at most 1 in the last place, checksum 89b69634e77d4793
```

That is as good as the sine of a Mac. For other angles one has to subtract multiples of a quarter
turn first, and for large ones this is the hard part: the digits of π must reach far enough.

## Chapter 15: Keeping Up with Orbiter

**1.** In 27.3 days the Moon covers an angle of $2\pi$, so $\omega = 2.66\cdot 10^{-6}$ per second,
and

$$
\ddot r = 0.055\cdot(2.66\cdot 10^{-6})^2\cdot 3.844\cdot 10^{8}\thinspace \text{m} = 1.5\cdot 10^{-4}\thinspace \text{m/s}^2 .
$$

Half of it, times 71 seconds, is 0.005 meters per second. The table says 0.006. The Moon has no
fixed eccentricity, because the Sun changes it all the time, and on that day it was a little larger.
The other error is $\tfrac{5}{24}\theta^2 v$ with $\theta = 1.9\cdot 10^{-4}$, which is less than a
hundredth of a millimeter per second.

**2.** The two velocities at the ends have the length $v$, with the angle $\theta$ between them.
Their mean points in the right direction, but it is shorter:

$$
v\cos\frac{\theta}{2} \approx v\left(1 - \frac{\theta^2}{8}\right) .
$$

This is what the function says. Now what it does. The point on the chord crosses the middle with
$\frac{2r}{\Delta t}\sin\frac{\theta}{2}$, at a right angle to the direction from the planet. The
correction moves it outward, from the distance $r\cos\frac{\theta}{2}$ to $r$, and this makes its
speed larger by the same factor:

$$
\frac{2r}{\Delta t}\tan\frac{\theta}{2} \approx \frac{r\theta}{\Delta t}\left(1 + \frac{\theta^2}{12}\right)
= v\left(1 + \frac{\theta^2}{12}\right) .
$$

The curve is faster than the moon, and it says that it is slower. The difference is
$\left(\frac{1}{8} + \frac{1}{12}\right)\theta^2 v = \frac{5}{24}\thinspace \theta^2 v$. For Io this is six
centimeters per second.

Without the correction of the distance, by the way, the curve would have the constant velocity of
the chord, and it would be wrong by up to $\frac{1}{2}\theta v$. For Io that is 36 meters per
second. The author knew what the second step was for.

**3.** There are ten. For example:

- *Fix phantom vessel drag* is an error in ported code. Port it, with a test in which a ship without
  `CW` falls through the air as fast as through nothing.
- *Fixed up copyright notice dates* means nothing for us. Only the year in `LICENSE-ORBITER` should
  be the same.
- *Fix crashes in Orbiter's log code* repairs lines of C that write more letters into a text than it
  has room for. In Rust a `String` grows, so we have nothing to port. It is still worth a look:
  which long texts did they meet? They belong in our tests.
- *Mesh colliders* is a new ability of 4,299 lines. This is not a line in a list but a decision, and
  a chapter.

**4.** The script names `MfdTransfer.cpp` with the first of our modules "and 3 more": the forecast
in `orbiter-core`, the instrument in `orbiter-core` and in `orbiter-sim`, and the predictions. The
oracle says nothing, because it does not contain `CalcStep`. We never ported this function, and so
there was nothing to compare. Our forecast moves its ship with the integrator of the simulation, and
that would stay as it is. What has to change is the text. The note in Volume 2, Chapter 17 and the
figure about the wrong order of the lines would no longer speak about the original, but about its
past. This happens to books. It is another reason to say at the beginning which version a book is
about.

**5.** Here is one that would do:

```text
Transfer MFD: the numerical trajectory of a planned burn starts at the wrong time

Version:  2026 (df8e7281)
File:     Src/Orbiter/MfdTransfer.cpp, InitNumTrajectory

What happens:   The path begins at the place of the planned burn, but its clock
                begins now (step_t = td.SimT0). If the burn is 15 minutes away, the
                Moon is taken 15 minutes too early all the way.
What should
happen:         The clock begins at the time of the burn.
How to see it:  Plan a transfer to the Moon some time before the burn, and update the
                numerical trajectory every few minutes. Its end moves, although
                nobody has touched the plan. It stops moving at the burn.
How much:       In 15 minutes the Moon flies 900 km.
```

Before you send something like it, try the third point yourself. A description of what *should* be
seen is a guess, even if it is a good one.

## Chapter 16: The Verdict

**1.** Here are five. A header repeats what the `.cpp` file says, and Rust has no headers. A file
counts as ported if one function of it is, and nobody has counted the rest of it. Bevy, `egui`,
`serde` and the standard library do things that a program from the year 2000 had to do itself, such
as lists that grow, or a window with a slider. Two or three ships with nearly the same code have
become one table. And the longest files of the original contain comments with a history of 20 years,
which ours do not have yet.

None of this says that the C++ is bad. It says that the count compares two different things.

**2.** The program of this exercise prints:

```text
2. the way to the Moon with other steps
     1 s     1291.5 m
    10 s     1291.5 m
   100 s     1291.6 m
```

A step that is a hundred times as long changes ten centimeters. If the error of our steps were the
reason, the difference would grow by a large factor. This is the trick from Volume 1, Chapter 8: you
need not know the exact answer in order to see that the steps are short enough.

One change alone could deceive you. Between 10 seconds and 1 second nothing changes, but perhaps
both are far from the truth, for another reason, or because the program ignores your number. Only
when it changes at 100 seconds, even if by a little, do you know that the setting does something.
For such long steps our simulation divides each step by itself (Volume 1, Chapter 18), so it is less
than one would fear.

**3.** The program changes the first velocity in its own direction:

```rust
        state.velocity += trial.push * state.velocity.normalize();
```

```text
3. a little faster at the start
  -1.0 mm/s    3223 m
  -0.5 mm/s    2250 m
   0.0 mm/s    1292 m
   0.5 mm/s     448 m
   0.7 mm/s     392 m
   1.0 mm/s     813 m
```

From −1 to −0.5 the difference shrinks by 973 meters, so a whole millimeter per second is worth 1.95
kilometers. The estimate said two. The best value lies between 0.5 and 0.7. But the difference does
not become zero. More than 300 meters of it have another direction, and there a change of speed does
not help. To remove these, too, one would have to turn the first velocity a little. This is what a
correction on the way to the Moon does (Volume 2, Chapter 17).

**4.** With $R = 6371$ km, $a = 6743$ km and $n = \sqrt{\mu/a^3} = 1.140\cdot 10^{-3}$ per second,

$$
\dot\Omega = -\tfrac{3}{2}\cdot 1.0826\cdot 10^{-3}\cdot 0.8927\cdot 1.140\cdot 10^{-3}\cdot 0.621
= -1.03\cdot 10^{-6}\thinspace \text{per second}.
$$

In 7.96 hours, or 28,656 seconds, this is 0.0294, or 1.69 degrees. At the equator it is a way of 198
kilometers, but a station whose orbit is inclined by $i$ leaves its old plane only by $\sin i$ of
that, 155 kilometers.

This is not the whole difference. We can compute it without the simulator, with one function and an
integrator:

```rust
/// Where a station is after some time around an Earth without a Moon, which pulls with
/// these numbers of its bulge.
fn after(
    seconds: f64,
    start: StateVector,
    earth: &CelestialBody,
    numbers: &[f64],
) -> StateVector {
    let mu = GRAVITATIONAL_CONSTANT * earth.mass;
    let field = Harmonics::zonal(earth.radius, mu, numbers);
    // The bulge is the same all around, so the axes need not turn with the Earth.
    let pull = falling(|_, position: DVec3| {
        field.sum(position).1 - mu / position.length().powi(3) * position
    });
    let count = (seconds / 5.0).ceil();
    (0..count as u32).fold(start, |state, _| {
        Method::Rk4.step(state, seconds / count, &pull)
    })
}

/// The same station with the bulge and without it.
fn bulge(orbiter: &Installation) -> Result<(), Failure> {
    let film = Recording::read(orbiter, "Space Shuttle to ISS").ok_or("a recording")?;
    let system = System::read(orbiter, "Sol")?;
    let mut bodies = system.bodies.iter();
    let earth = bodies
        .find(|body| body.name == "Earth")
        .ok_or("the Earth")?;
    let leg = film.tracks["ISS"].path.first().ok_or("a path")?;
    let (time, _) = *leg.samples.first().ok_or("a sample")?;
    let date = film.start.ok_or("a date")?;
    let start = leg.state_at(time, date, &earth.spin).ok_or("a state")?;
    // From the axes of the stars to those of the Earth, with the north up.
    let start = earth.spin.attitude_at(date).inverse() * start;

    let seconds = 7.96 * 3600.0;
    let [ball, real] =
        [&[][..], &BULGE[..1]].map(|numbers| after(seconds, start, earth, numbers));
    let plane = |state: StateVector| state.position.cross(state.velocity).normalize();
    let [flat, turned] = [plane(ball), plane(real)].map(|normal| normal.with_y(0.0));
    let node = flat.angle_between(turned);
    let difference = (real.position - ball.position) / 1e3;
    let across = difference.dot(plane(ball));
    let along = difference.dot(ball.velocity.normalize());
    println!("the node turns by {:.2} degrees", node.to_degrees());
    println!("the station is {:.0} km away", difference.length());
    println!("  {:.0} km to the side", across.abs());
    println!("  {:.0} km along its way", along.abs());
    Ok(())
}
```

```text
the node turns by 1.68 degrees
the station is 255 km away
  154 km to the side
  202 km along its way
```

The formula was right about the plane. But the station is also 202 kilometers away along its orbit,
because the bulge pulls it more strongly on the average, and so its time for a revolution changes.
Together it is 255 kilometers, as in the table. This is a second check of the simulator by a program
that shares only the formula of the bulge with it.

**5.** The height of something over the horizon is the angle between the line to it and the ground.
The up direction is the one from the center of the Earth to you:

```rust
/// What somebody sees who stands on a planet.
struct Seen {
    /// The height of the station over the horizon, in degrees.
    station: f64,
    /// That of the Sun.
    sun: f64,
    /// Whether the Sun shines on the station.
    is_lit: bool,
}

/// The height over the horizon in degrees, for somebody at `eye`, as seen from the center.
fn height(eye: DVec3, target: DVec3) -> f64 {
    let up = eye.normalize();
    (target - eye).normalize().dot(up).asin().to_degrees()
}

fn look(world: &World, bodies: [Entity; 3], town: Place) -> Option<Seen> {
    let [station, earth, sun] =
        bodies.map(|body| world.get::<State>(body).map(|state| state.position));
    let (station, sun) = (station? - earth?, sun? - earth?);
    let date = world.resource::<Clock>().0.date();
    let planet = world.get::<Rotation>(bodies[1])?.0.attitude_at(date);
    let eye = planet * DVec3::from(town);
    let toward_sun = sun.normalize();
    // Behind the Earth, a body in the shadow is nearer to the axis than one radius.
    let is_behind = station.dot(toward_sun) < 0.0;
    let from_axis = station.reject_from(toward_sun).length();
    Some(Seen {
        station: height(eye, station),
        sun: height(eye, sun),
        is_lit: !is_behind || from_axis > town.radius,
    })
}
```

The shadow is a cylinder here. The true one is a cone with a soft edge (Volume 3, Chapter 15), but a
station crosses this edge in a few seconds. Then the program lets a day pass and remembers the
highest point of each pass:

```rust
let mut pass: Option<(f64, Seen)> = None;
for _ in 0..(DAY / 10.0) as u32 {
    advance(world, 10.0);
    let date = world.resource::<Clock>().0.date();
    let seen = look(world, bodies, town).ok_or("a view")?;
    pass = match pass {
        None if seen.station > 0.0 => Some((date, seen)),
        Some((rise, best)) if seen.station > 0.0 => {
            let is_higher = seen.station > best.station;
            Some((rise, if is_higher { seen } else { best }))
        }
        Some((rise, best)) => {
            let is_bright = best.is_lit && best.sun < -6.0;
            println!(
                "{} {:6.1} {:7.0}° {:9.0}°{}",
                Date::from_mjd(rise),
                (date - rise) * 1440.0,
                best.station,
                best.sun,
                if is_bright { "   look up!" } else { "" },
            );
            None
        }
        None => None,
    };
}
```

```text
5. the station over the town
rises                 minutes  highest    the Sun
Wed Mar 14 01:54:45 2001    7.7       9°       -36°
Wed Mar 14 03:28:25 2001    9.8      36°       -25°
Wed Mar 14 05:03:45 2001   10.0      87°       -12°   look up!
Wed Mar 14 06:39:05 2001   10.0      72°         3°
Wed Mar 14 08:14:35 2001    9.3      23°        17°
Wed Mar 14 09:51:05 2001    5.5       3°        29°
```

This is Greenwich on 14 March 2001. The station comes six times, always some 95 minutes later. In
the first two passes it is night for the station, too. In the last three the Sun has risen. At five
in the morning everything fits, and it passes nearly through the zenith. This pattern is always the
same: you see a station in the hours after sunset or before sunrise.

For tonight you need the orbit of tonight. The bulge of the Earth and the thin air change it all the
time, and now and then the station burns its engines. NASA and others publish new elements every
day. They refer to the equator, and the line `ELEMENTS` of a scenario refers to the ecliptic. So
compute a position and a velocity from them first, turn both (Volume 1, Chapter 7), and write them
into the lines `RPOS` and `RVEL`.

**6.** There is no answer here. But there is a way. Write down what the number means, and its unit.
Estimate it with one digit. Then compute it with a formula from a book that we did not write. If
your number is different, ask first whether you mean the same thing. Most errors that we thought we
had found were of this kind. The others were worth it.
