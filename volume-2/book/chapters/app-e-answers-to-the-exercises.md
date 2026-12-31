# Appendix E · Answers to the Exercises

Most answers come with a small program. It is in the folder `volume-2/code/examples`, with the name
`appe_chapter_N`, and what it prints is in `volume-2/code/output`. If your own answer looks
different and gives the same numbers, it is just as good.

## Chapter 1

**1.** The right wing points to the south, up is up, and the nose is in the east. In the frame of
the horizon ($x$ east, $y$ up, $z$ north) the columns are $(0, 0, -1)$, $(0, 1, 0)$ and
$(1, 0, 0)$. The program agrees:

```text
right    [0, 0, -1]
up       [0, 1, 0]
forward  [1, 0, 0]
```

**2.** Bank by 90 degrees to the left. Your back points to the left now, so "nose up" is "nose
left". Pitch up by 90 degrees, and take the bank back:

```rust
let bank = |angle: f64| turn(-DVec3::Z * angle);
let left = bank(FRAC_PI_2) * turn(DVec3::X * FRAC_PI_2) * bank(-FRAC_PI_2);
let wanted = turn(DVec3::Y * FRAC_PI_2);
println!("  difference: {:.1}°", angle(left * wanted.inverse()));
```

Every turn is about an axis of the ship, so each new one stands on the right. Airplanes turn like
this all the time: they bank and pull. And if one kind of thruster fails in space, this is how you
live without it.

**3.** We want $2\arctan(k\thinspace x/2) = x$ with $x = w\thinspace \Delta t$, so
$k = \tan(x/2) / (x/2) \approx 1 + x^2/12$. The next term of the tangent is what remains. It makes
an error of $x^5/120$ in a step, and in a full turn an error with the fourth power of $x$:

```text
steps   as in the original   repaired
   10           11.1881102   0.4405689308
  100            0.1183652   0.0000467289
 1000            0.0011843   0.0000000047
```

With ten times as many steps, the repaired version gets ten thousand times better.

**4.** From $a\thinspace t = b$ follows $t = a^{-1} b$, and the inverse of a turn is `inverse()`:

```rust
let ship = |angles: [f64; 3]| attitude(DVec3::from(angles).map(f64::to_radians));
let station = ship([110.0, -10.0, 80.0]);
let shuttle = ship([-70.0, 10.0, 100.0]);
let between = station.inverse() * shuttle;
let axis = between.xyz().normalize();
println!("  {:.1}° about {axis:.3}", angle(between).to_degrees());
```

```text
180.0° about [0.000, 1.000, 0.000]
```

It is half a turn about the station's vertical axis. The Shuttle is parked the wrong way around
below the station.

**5.** Longer than you will wait. After ten million steps, two days of flight at 60 frames per
second:

```text
right side and nose: 3e-11 radians from 90°
the matrix makes a meter longer by 3e-10 m
length of the quaternion: 1 and 4e-10
```

The errors of rounding are not random here. Every step multiplies with the *same* rounded numbers,
whose length is not quite 1, and so the errors go in one direction and grow with the number of
steps. After a year they would still be small. The reason for dividing by the length is not
rounding. It is the original's step, which leaves the sphere on purpose.

## Chapter 2

**1.** The force points forward and the engine is one meter to the right, so the whole torque is
about $y$:

```rust
let push = DVec3::Z * 160e3 / 15e3;
let engine = DVec3::X;
let turn = GLIDER.angular_acceleration(push.cross(engine), DVec3::ZERO);
let time = (2.0 * FRAC_PI_2 / turn.y).sqrt();
```

```text
0.483 rad/s², so 90 degrees take 2.6 s
```

With a constant angular acceleration $a$, the angle is $\frac{1}{2}at^2$. You have less than three
seconds to notice that an engine has failed, and to switch off the other one.

**2.** The disturbance grows by the factor $e^{\lambda t}$, so it needs $\ln(100)/\lambda$ to make
up for the factor 100:

```text
expected: 48.0 s later
measured: 100.2 s instead of 52.3 s
```

A hundred times more care gives you 48 more seconds. To postpone the flip by another 48 seconds, you
need a hundred times more care again. No nut can be thrown well enough.

**3.** With the same $\mathbf{L}$, the energy $L^2/2J$ is smallest about the axis with the largest
moment. This is $y$, so in the end the glider spins flat, like a frisbee:

```rust
let spin = DVec3::new(-125.73, -37.25, 48.07) * DEGREE;
let momentum = GLIDER.angular_momentum(spin).length();
let last = DVec3::Y * momentum / GLIDER.inertia.y;
let lost = 1.0 - GLIDER.energy(last) / GLIDER.energy(spin);
```

```text
97.2 degrees per second about y, and 29 % of the energy are lost
```

Only a turn about this axis is safe for a body that bends. Explorer 1 was a thin pencil, and it spun
about its long axis, the one with the *smallest* moment. It had four thin antennas that bent, and
within hours it tumbled end over end.

**4.** The original makes ten parts at most:

```text
1667° in a frame: 10 parts of 167° in the original, 84 parts of 20° here
```

Almost half a turn in one look is far beyond what any integrator can do. Near a planet the original
would not even try: a step of 167 seconds is more than a hundredth of a low orbit, so the ship
follows its ellipse and stops tumbling.

**5.** To point to the Earth all the time, LDEF has to turn with the rate $n$ of its orbit. The
damper brakes this turn with $\frac{3\mu}{r^3} D\thinspace  J_x n$, where $D$ is its damping. The Earth can
balance it only if the satellite hangs a little askew, at the angle $\theta$ with
$\frac{3\mu}{r^3}(J_x - J_z)\sin\theta = \frac{3\mu}{r^3} D\thinspace  J_x n$. The strength of the tide
cancels:

$$
\theta \approx \frac{D\thinspace  n\thinspace  J_x}{J_x - J_z}.
$$

```text
0.84 degrees
```

The simulation at the end of the chapter arrives at the same angle.

## Chapter 3

**1.** Without the line, `Design::body` takes twice the size about $x$ and $y$, and once the
size about $z$:

```text
[110, 110, 55] instead of [395, 559, 290]: faster by [3.6, 5.1, 5.3]
```

The same torque would turn the station three and a half to five times faster. The guess grows with
the size of a ship, but a moment of inertia per kilogram grows with its *square*, so for a large
ship the guess is far off.

**2.** Thrusters 1, 3 and 6 are left: two that push up and one that pushes down. So one of the first
two has to go. Try both:

```text
1, 6    [0, 0, 0] N, [1200, 0, 0] N m
3, 6    [0, 0, 0] N, [1200, 0, 400] N m
```

Switch off thruster 3. Then the last two sit on the same side of the ship, one in front and one
behind, and nothing banks. The ship needs twice as long to reach the same spin, because half of the
torque is gone. The propellant for this spin is the same, since every newton still pushes with the
same lever arm.

**3.** The module only has to change the contents of the tank:

```rust
/// A ship whose first tank leaks.
#[derive(Component)]
struct Leaking;

fn leak(
    clock: Res<Clock>,
    ships: Query<&Parts, With<Leaking>>,
    mut tanks: Query<&mut Tank>,
) {
    for parts in &ships {
        if let Some(tank) = parts.iter().find(|&part| tanks.contains(part))
            && let Ok(mut tank) = tanks.get_mut(tank)
        {
            tank.contents = (tank.contents - 0.001 * clock.step()).max(0.0);
        }
    }
}

fn leaking_module(app: &mut App) {
    app.add_systems(SimStep, leak.in_set(Thrust::Command));
}
```

It belongs in the phase `Forces`. The ships are weighed at the end of each step, so the loss of a
step makes the ship lighter from the next step on. (Propellant that burns counts already in its own
step, but for this leak the difference is too small to matter.) We have put it into
`Thrust::Command`, although it commands nothing. The reason is that `burn` changes tanks, too, and
two systems that change the same thing need an order. In the other order, a tank that is nearly
empty would run dry at another moment, and flights would not be repeatable.

```text
after a minute 1249.940 kg
```

**4.** Two thrusters with 250 newtons each push at a distance of 12 meters:

```text
6000 N m, 51 mg
2.01 rad/s or 115 degrees per second
```

That is a third of a revolution per second, for 51 *milligrams* of propellant. With its strange
exhaust speed, LDEF could do this a million times.

**5.** What every ship has: `Ship`, a place (`State`, and `Orbits` with a `Course`), an `Attitude`,
a `Hull`, a `Mass` and a `Rigid`. The place is that of the old ship, plus the place of the tank
within it, turned by the attitude. The tank keeps the component `Tank`, but it is a part no longer,
so its `PartOf` has to be removed. And there is a trap. The engines of the old ship still have
`FedBy` with this tank. If you leave that as it is, they drink from a tank that flies kilometers
behind them, through a very long and quite invisible hose.

## Chapter 4

**1.** No. The second half of the propellant gives much more than the first:

```text
17834 m/s, then 27981 m/s
```

The first half had to push the second one along. A gauge that shows only kilograms is a bad adviser.
From Chapter 12 on we count in $\Delta v$.

**2.** One gain for each stage, and between them the empty shell of the first one falls away:

```rust
// A stage with this mass has nine tenths of propellant.
let stage = |total: f64, stage: f64| gain(4400.0, total, total - 0.9 * stage);
let one = stage(100.0, 99.0);
let two = [stage(100.0, 89.0), stage(11.0, 10.0)];
```

```text
one stage 9752 m/s
two stages 7104 + 7501 = 14604 m/s
```

The single stage reaches an orbit on paper, with a margin of 350 meters per second. A little more
structure, and it does not. The rocket with two stages has the same mass, the same propellant and
the same engines, and it can go on to the Moon.

**3.** The exhaust speed is $316 \cdot 9.80665 = 3099$ meters per second:

```text
2605 kg in 151 s
```

A fifth of the propellant that Atlantis carries for its work in orbit is needed to come home.
Whoever forgets this stays up there.

**4.** The thrust is equal to the weight, so the acceleration of the engine is $g$ all the time,
and after the time $t$ the engine has spent $\Delta v = g\thinspace t$:

```text
Moon    59 kg, 97 m/s
Earth  358 kg, 589 m/s
```

The ship has not moved at all. This is why a landing should be fast, and why a rocket climbs steeply
at first: each second in which the engine carries the weight costs almost ten meters per second on
the Earth.

**5.** With $x=b/m$, the exact gain is $-v_e\ln(1-x) \approx v_e\left(x + \frac12 x^2\right)$. The
original has $\frac{F}{m}\thinspace t = v_e x$. So $\frac12 v_e x^2$ is missing, and with $v_e x = a\thinspace t$ this
is $\frac{a\thinspace b}{2m}\thinspace t$. The acceleration $a = F/m$ grows by $\frac{a\thinspace b}{m}$ in each step. If we
add up all steps, the sum of these growths is the difference between the last and the first
acceleration, and the error is

$$
\frac{t}{2}\left(a_1 - a_0\right).
$$

```text
18 m/s
```

This is the number in the table for steps of one second, where the tank becomes empty exactly at the
end of a step. In the other lines, the last step adds its gift.

## Chapter 5

**1.** The first tap gives the ship a spin of $2400/2850 \cdot 0.1$ radians per second, and it rises
evenly until the second tap takes the spin away again:

```text
4.82 degrees per second, 18.6 s
```

The two taps themselves count as one tap at full spin, so you wait for a tenth of a second less than
$90/4.82$ seconds.

**2.** "Nose up" fires the thrusters 1, 3, 6 and 8, and "bank left" fires 1, 5, 4 and 8:

```text
1: 2  3: 1  4: 1  5: 1  6: 1  8: 2
[1200, 0, -400] N m
```

The first line shows how many wishes each thruster gets. Two of them get two, but they cannot do
more than fire. The other four are in pairs at the same place, and push against each other: 3 and 4
in front on the left, and 5 and 6 behind on the right. They only burn propellant. So the ship turns
about both axes with *half* the torque of a single key. If you want to turn quickly, press one key
after the other.

**3.** While you hold the key, only the retro engines burn, with full thrust. When you let it go,
the main engines burn again with 0.7, because nobody has moved the lever. In `obey`, a key for one
of the two groups holds the other one at $-1$. The level is the lever plus what is held,
$0.7 - 1 = -0.3$, and a level below zero is zero.

**4.** By a third of its way:

```text
0.33 in one frame
```

The lever can stand at 0, at a third, at two thirds and at the end. Whoever wants half thrust goes
back to real time first. This is a good habit for everything that you do by hand.

**5.** This is the part that needs thought:

```rust
/// What a stick says: nothing near the middle, and a full 1 at its end.
fn cured(value: f64) -> f64 {
    const DEAD: f64 = 0.15;
    let size = (value.abs() - DEAD).max(0.0) / (1.0 - DEAD);
    size.copysign(value)
}

/// Pulls and pushes of a stick, as wishes to a pilot. Both numbers are from -1 to 1.
fn steer(pilot: &mut Pilot, right: f64, back: f64) {
    for (value, minus, plus) in [
        (cured(right), Group::YawLeft, Group::YawRight),
        (cured(back), Group::PitchDown, Group::PitchUp),
    ] {
        let group = if value < 0.0 { minus } else { plus };
        pilot.hold(Control::Fire(group), value.abs());
    }
}
```

```text
 0.1 -> 0.00
 0.2 -> 0.06
-0.5 -> -0.41
   1 -> 1.00
```

Around the middle there is a **dead zone** in which the stick says nothing. Behind it, the value
starts again at zero. Without the subtraction, a stick that leaves the zone would begin with a jump
of 0.15. Without the division, it would never reach more than 0.85. The system around it asks each
gamepad for `left_stick()` and for `get(GamepadButton::RightTrigger2)`, and hands the numbers to the
pilot of the ship in `Focus`, just as `fly` does it for the keyboard. It has to run after `fly`,
which takes the hands off everything first.

## Chapter 6

**1.** The edges from the first corner are $(0,0,1)$ and $(0,1,0)$, and their cross product is
$(-1, 0, 0)$. In the axes of the ship, which are those of the original, it points out of the front.
So the front faces the left side, and somebody at $x > 0$ sees nothing there.

**2.** This is a file with everything that `Model::read` needs:

```rust
/// A corner at the origin, and one on each axis. Seen from outside, every triangle is
/// clockwise.
const PYRAMID: &str = "\
MSHX1
GROUPS 1
NONORMAL
GEOM 4 4
0 0 0
1 0 0
0 1 0
0 0 1
0 2 1
0 1 3
0 3 2
1 2 3
";
```

```text
corner  0.00  0.00  0.00   normal -0.58 -0.58 -0.58
corner  1.00  0.00  0.00   normal  0.92 -0.28 -0.28
corner  0.00  1.00  0.00   normal -0.28  0.92 -0.28
corner  0.00  0.00  1.00   normal -0.28 -0.28  0.92
```

The normal at the origin points away from the three axes, as it should. At the other corners it is a
mean of three sides, and the graphics card blends these means over all triangles, as if the pyramid
were a pebble. For sharp edges, each of the four triangles needs three corners of its own, which
makes twelve. Then every corner belongs to one triangle and gets the normal of that triangle.

**3.** Each joint has its middle in the state 0.5, so that it can turn both ways, and turns by a
full circle from 0 to 1:

```rust
/// Three joints, each at the end of the part before it: 4 meters, 3 meters and 1 meter.
fn arm() -> Animations {
    let lengths = [4.0, 3.0, 1.0];
    let joint = |index: usize| MovingPart {
        animation: index,
        during: [0.0, 1.0],
        mesh: 0,
        groups: vec![index],
        motion: Motion::Turn {
            hinge: DVec3::X * lengths[..index].iter().sum::<f64>(),
            axis: DVec3::Z,
            angle: TAU,
        },
        parent: index.checked_sub(1),
    };
    // In the middle, so that every joint can turn both ways.
    let straight = Animation {
        drawn: 0.5,
        start: 0.5,
        word: None,
    };
    Animations {
        list: vec![straight; 3],
        parts: (0..3).map(joint).collect(),
    }
}
```

```text
joints [0.0, 0.0, 0.0]: end at 8.00 0.00
joints [90.0, 0.0, 0.0]: end at 0.00 8.00
joints [90.0, -90.0, 0.0]: end at 4.00 4.00
joints [90.0, -90.0, -90.0]: end at 3.00 3.00
```

On paper: the first part goes 4 meters up. The second joint takes the turn back, so the second part
goes 3 meters to the right. The third part goes 1 meter down. The end is at $(3, 3)$. Note that no
joint knows where the others are. `changes` multiplies the movements, one after the other.

**4.** The ground reflects 30 % of 130,000 lux. A sphere that shines evenly looks from outside as if
its light came from its center, and it gets thinner with the square of the distance from there:

```text
light from below: 34528 lux, 27 % of the Sun's
```

This is a quarter of the sunlight, and far more than in any office. In photographs of real
spacecraft in low orbits, the dark side is seldom dark. The number is an upper limit: away from the
middle of the day side the ground gets less light, and an ocean without clouds reflects much less
than 30 %.

**5.** The function looks where the gear is going, or, if it stands still, where it is:

```rust
/// Starts the landing gear of a ship toward its other end, wherever it is.
/// C++: `GearControl::ToggleGear`.
fn switch_gear(mut states: Mut<AnimationStates>) {
    /// The part of the way in a second. C++: `GEAR_OPERATING_SPEED`.
    const SPEED: f64 = 0.15;
    if let Some(gear) = states.0.first_mut() {
        let comes_out = gear.speed > 0.0 || (gear.speed == 0.0 && gear.state == 1.0);
        gear.speed = if comes_out { -SPEED } else { SPEED };
    }
}
```

```text
gear: 0.00 0.15 0.30 0.45 0.60 0.75 0.60 0.45 0.30 0.15 0.00 0.00 0.00
```

After five seconds somebody changes their mind. The gear turns back from where it is, and it arrives
after another five seconds. The system `run` stops it there.

## Chapter 7

**1.** To escape, the ship needs $\sqrt{2}$ times the circular speed, which is 41 % more:

```text
circular speed 6900.5 m/s
to escape: 2858 m/s, 116 s, 9.3 % of the tank
```

This is less than a tenth of the tank. In the program, `High` grows faster and faster during the
burn, and after nearly two minutes a line stands there instead of a number. The formula for the
ideal push is good enough here: in these two minutes the ship rises by only 12 kilometers, so the
whole burn happens in nearly the same place.

**2.** The new orbit has its highest point at 2000 and its lowest at 100 kilometers, so half its
long axis is the mean of the two distances from the center. The equation from Volume 1, Chapter 5,
$v^2 = \mu\thinspace (2/r - 1/a)$, gives the speed at the highest point:

```text
to sink to 100 km: 457 m/s, 19 s, 1.5 % of the tank
```

Only 19 seconds. It takes little to fall out of a low orbit, but it takes heat shields to survive
it.

**3.** The two orbits touch only where you burned. So you have to wait for one full revolution of
the new orbit, 222 minutes. When you are back at the lowest point, you are as fast as you were right
after the burn, and 1000 m/s *backward* bring back the old orbit. Turn the ship during the long
wait, not in the last minute. If you burn backward anywhere else, you get a third orbit, which has
neither the old height nor the old shape.

**4.** On the way the ship rises, so it has to start with a small push toward the Earth. In the mean
it has to sink by 42 meters in 250 seconds, or 0.17 m/s. The example tries both, with orbits around
the Earth alone:

```text
[0.8, 0.0] m/s: 5.6 m ahead, -41.1 m above
[0.8, -0.17] m/s: -3.1 m ahead, 1.1 m above
```

The simple estimate is right to about a meter. The ship passes the station by 3 meters in the
direction of flight. In the ShuttlePB, 0.17 m/s are a tap of a quarter of a second on `Num 8`,
because four thrusters push at once. And do not forget the 40 meters to the right. Chapter 13 makes
a method out of this.

**5.** This file is enough:

```text
; Volume 2, Chapter 7: a ship that is only a file
ClassName = Tug
MeshName = ShuttlePB
Size = 3.5
Mass = 800
Inertia = 2.3 2.3 0.8
MaxFuel = 400
Isp = 30000
MaxMainThrust = 20000
MaxRetroThrust = 20000
MaxAttitudeThrust = 300
CameraOffset = 0 0.8 0
```

```text
20 engines in 14 groups, 12.2 km/s, 16.7 m/s² at the start
```

The twenty engines are one main and one retro engine and the 18 small ones that Chapter 3 places by
itself. The tug has less than a third of the speed of the ShuttlePB, because its exhaust is slower
and its tank is smaller. But it has a retro engine, and so it can brake before a station without
turning around.

## Chapter 8

**1.** The strongest torque divided by the moment of inertia is the change of the spin in one
second. The example computes it from the designs, about the three axes nose up, nose left and right
wing down:

```text
ShuttlePB     48.2 23.8 46.4 degrees per second in a second
Delta-glider   6.0  3.2  9.1 degrees per second in a second
```

The long axis is the last one. A ShuttlePB with 100 degrees per second needs $100/46.4 = 2.2$
seconds with full thrust, and the soft end takes a little longer. The Delta-glider stops all three
axes at the same time, and the slowest one decides: $10/3.2 = 3.1$ seconds. A large ship is a
patient one.

**2.** The direction turns by 360 degrees per orbit. The program turns by a quarter of the angle per
second, so it needs four times this rate as an angle:

```text
400 km: 0.0649 degrees per second, 0.260 degrees behind
2000 km: 0.0472 degrees per second, 0.189 degrees behind
```

**3.** When the angle is zero, the ship should turn as fast as the direction does, about the axis of
the orbit. The angular momentum divided by the square of the distance is just this spin,
$\mathbf{w} = \mathbf{r} \times \mathbf{v} / r^2$. The program brakes every spin that it did not ask
for. So we subtract the right spin before it looks:

```rust
/// Holds the nose prograde, and knows that the direction turns.
fn prograde_with_foresight(ship: &Steering, course: StateVector, spin: DVec3) -> DVec3 {
    let turning =
        course.position.cross(course.velocity) / course.position.length_squared();
    // The program works against the spin that is too much.
    ship.toward(Direction::Prograde, course, spin + turning)
}
```

```text
0.189 degrees behind, and with foresight 0.000
```

There is a plus sign in the code, because the spins of our library turn the other way round than the
cross product of a textbook. If you have a doubt about such a sign, let the ship fly: with the wrong
one, the error doubles.

**4.** `Outward` is `position`, and `Inward` is `-position`. The trouble is the third axis. When the
nose points away from the planet, the vertical is along the nose, and `up.y` is zero however the
ship is banked. The program is content with every position and lets the ship bank as it likes. It
needs another reference, and the prograde direction is a natural one: `velocity.y` instead of `up.y`
for these two directions. Then the wings lie along the path, or at a right angle to it, as you
prefer.

**5.** For the weight, the engine needs $mg/v_e$ kilograms per second:

```text
1.623 m/s², 2.43 kg in the first minute, 7.8 hours
```

With 2.43 kilograms per minute, 750 kilograms would last for 5.1 hours. But the ship becomes
lighter, and a lighter ship needs less. The time is $\frac{v_e}{g} \ln \frac{m_0}{m_1}$: hovering is
a burn that gives $g$ meters per second each second and gets nowhere. With an engine of today,
with an exhaust ten times slower, the same tank lasts for 47 minutes. This is why landers do not
hover for long.

## Chapter 9

**1.** First $f$, half the number of rows divided by the tangent of half the field of view, and
then $f$ times the tangent of the angle:

```text
50°:    772 px     136   281  1337 px
20°:   2042 px     360   743  3536 px
90°:    360 px      63   131   624 px
```

There are 640 columns on each side of the nose. With a field of view of 50 degrees, marks at 10 and
20 degrees are inside, and the one at 60 degrees is far outside. With a telescope of 20 degrees even
20 degrees are too much. With 90 degrees all three are inside, the last one by a few pixels.

**2.** The radius $R$ to the edge, the line of sight and the line from the center to the eye form
a triangle with a right angle at the edge. So the angle below the horizon has the cosine
$R/(R + h)$:

```text
  10 km:  3.2°
 100 km: 10.1°
 400 km: 19.8°
2000 km: 40.4°
```

The bar at −10 degrees lies on the edge from a height of nearly 100 kilometers, where space begins
by the usual definition. From the Space Station the edge is 20 degrees down. The long bar of the
ladder is the horizon of a sailor, not the edge of the picture.

**3.** The place on the ground below you moves to the east, and you see your velocity minus that of
the ground:

```text
 0.0°: GS 7179 m/s, 0.0° to the left
51.6°: GS 7376 m/s, 3.0° to the left
90.0°: GS 7688 m/s, 3.7° to the left
```

Over the equator both velocities have the same direction. The difference is only in the speed. An
orbit over the poles crosses the equator at a right angle to the motion of the ground, and
$\arctan(494/7673)$ is 3.7 degrees. Away from the equator the ground is slower, and the angle
becomes smaller.

**4.** Both ways work. If you bank first, the ladder stands upright, and from then on each pair of
keys moves the circle in one direction only, along the tape or along the ladder. This is easier for
the eye. If you begin with the nose, you need two keys at the same time, but the bank at the end
turns the ship around its nose, and the nose stays where it is. With bank first, a part of a degree
of bank comes back, because turns about different axes cannot be exchanged (Chapter 1).

**5.** The display is a `Sketch`, and `outline` is public. The function gets the direction to the
Sun, whatever its length:

```rust
/// Marks a direction with a square, if it is in front of the pilot.
fn mark_sun(sketch: &mut Sketch, finder: &Viewfinder, sun: DVec3) {
    /// Half the side of the square, in pixels.
    const HALF: f64 = 8.0;
    if let Some(place) = finder.direction(sun).map(DVec2::from) {
        let corners = [(-HALF, -HALF), (HALF, -HALF), (HALF, HALF), (-HALF, HALF)];
        sketch.outline(corners.map(|(x, y)| place + DVec2::new(x, y)));
    }
}
```

The example calls it twice, for a Sun ahead and for one that is behind the pilot. Only the first one
gets a square:

```text
a square at [794, 283]
```

In the simulator, the direction is the position of the Sun minus that of the ship.

## Chapter 10

**1.** The line covers half of a row above and half of a row below its middle:

```text
3.00: [0, 0, 128, 128, 0, 0]
3.50: [0, 0, 0, 255, 0, 0]
3.25: [0, 0, 64, 191, 0, 0]
```

At 3.0 the light is divided between the rows 2 and 3, and the line looks two pixels wide and dim. At
3.5 it is exactly on row 3, sharp and bright. At 3.25 it is in between. The sum is the same each
time, apart from the rounding. This is why the designer of a font likes to put horizontal strokes
into the middle of a row.

**2.** The display waits for seven frames of a sixtieth of a second:

```text
0.6 kg/s, 11.7 s, 7.0 kg
```

The number on the screen is up to 7 kilograms old, of 750 in a full tank. For a look at the gauge
this is enough. To stop an engine at the right moment it is not, but at this time warp a finger is
not fast enough either.

**3.** Each channel takes the brighter of the two values:

```text
[[255, 96, 96], [255, 96, 96], [255, 255, 96], [255, 96, 96], [255, 96, 96], [255, 96, 96]]
```

These are the pixels of the red line from top to bottom. The third one is at the crossing. It has
the red of one line and the green of the other, and this is yellow, as with two lamps that shine on
the same spot. If the new color replaced the old one, the crossing would be red, and the order of
drawing would matter. Worse, a line that covers a pixel only a little would darken a bright pixel
below it.

**4.** If there are up to 12 choices, one page. If there are more, every page except the last one
has 11, and the last one has up to 12. So $p$ pages have room for $11p + 1$ choices, and $n$
choices need $(n - 1)/11$ pages, rounded up:

```text
[(12, 1), (13, 2), (30, 3), (34, 3), (35, 4)]
```

**5.** Contents divided by flow. If nothing burns there is no answer, and the type says so:

```rust
/// The seconds until the tanks of a ship are empty, if the engines go on as they do now.
fn lasts(cockpit: Cockpit) -> Option<f64> {
    let Cockpit { world, ship } = cockpit;
    let parts = || {
        world
            .get::<Parts>(ship)
            .into_iter()
            .flat_map(|parts| parts.iter())
    };
    let contents: f64 = parts()
        .filter_map(|part| Some(world.get::<Tank>(part)?.contents))
        .sum();
    let flow: f64 = parts()
        .filter_map(|part| {
            let (Thruster(engine), throttle) =
                (world.get(part)?, world.get::<Throttle>(part)?);
            Some(engine.flow(throttle.level))
        })
        .sum();
    (flow > 0.0).then_some(contents / flow)
}
```

A full ShuttlePB has 1250 seconds with its main engine, about 21 minutes, and twice as long with the
hover engine, which has half the thrust:

```text
none  for ever
main  1.250k
hover 2.500k
```

## Chapter 11

**1.** A push forward leaves the lowest point where the ship is, and lifts the opposite side:

```text
 100 m/s: PeA 2.000M, ApA 2.503M
 726 m/s: PeA 2.000M, ApA 6.763M
-726 m/s: PeA -782.8k, ApA 2.000M
```

The main engine gave about 726 m/s in 30 seconds. The table of the burn ends with an apoapsis of
6.756M, and here it is 6.763M. The reason is the display, which rounds the speeds to whole meters
per second. The burn gave 725 and not 726, and one meter per second is worth more than eight
kilometers here. The push backward would be the last one: the periapsis is 783 kilometers below the
ground.

**2.** The width is the cosine of the tilt:

```text
[1.00, 0.62, 0.50, 0.00]
```

At 51.6 degrees it is 62 percent of the length. At 60 degrees it is exactly half, and at 90 degrees
you look at the edge of the orbit and see a straight line.

**3.** The pull of the Earth is $m_E/r^2$, and that of the Sun is $m_S/d^2$. Both are the same at
$r = d\sqrt{m_E/m_S}$:

```text
259.3M
```

This is where the curves in the figure cross, two thirds of the way to the Moon.

**4.** The time to the periapsis is negative after it, because an open orbit never comes back there:

```text
e 1.25, 3.450k m/s
  -30 min: PeT   1800 s, Rad 15.56M
    0 min: PeT      0 s, Rad 8.371M
   30 min: PeT  -1800 s, Rad 15.56M
  600 min: PeT -36000 s, Rad 171.0M
```

The first line has the eccentricity and the speed far away. The energy
$\frac{v^2}{2} - \frac{\mu}{r}$ is $-\frac{\mu}{2a}$ everywhere on the orbit, and far away the
second term is zero. So $v^2 = -\frac{\mu}{a}$, and for an open orbit $a$ is negative.

**5.** The Sun pulls the ship and the Earth, and only the difference changes the orbit around the
Earth:

```text
Earth 2.59e-3, Sun 5.93e-3, difference 3.12e-5
0.012
```

The difference is 190 times smaller than the pull itself, and only 1.2 percent of what the Earth
does. That is enough to change the periapsis by up to 70 kilometers per day, and too little to break
the ellipse. It is the same small difference that makes the tides of the oceans.

## Chapter 12

**1.** The type of the chapter has the answer:

```text
2428 + 1468 m/s, 5.27 hours
```

Together this is 3.9 kilometers per second. The way to the low orbit is a little more than half of
the climb, if you count the energy. The rest is still to come.

**2.** From $v^2 = \mu(2/r - 1/a)$ with a fixed $r$, a small change of $v$ gives
$2v\thinspace \Delta v = \mu\thinspace \Delta a/a^2$. On a circle $a = r$ and $\mu = v^2 r$, so
$\Delta a = 2r\thinspace \Delta v/v$. The length of the orbit is $2a$, and one end of it stays where the
ship is. So the other end moves by $2\thinspace \Delta a = 4r\thinspace \Delta v/v$. The program compares an orbit
computed from the changed velocity with the rule:

```text
Earth: 3.53 km, 3.53 km
Moon: 4.51 km, 4.50 km
```

Around the Moon the orbit is much smaller, but the speed is smaller still.

**3.** Leaving costs $(\sqrt 2 - 1)v$, and turning costs $2v\sin(i/2)$. The speed cancels out, and
the angle is the same for every circle around every body:

```text
23.9 degrees
  1°:    134    134 m/s, 1.000
 28°:   3712   3750 m/s, 1.010
 90°:  10851  12052 m/s, 1.111
```

The columns are the sudden push, the pilot's way and their ratio, 400 kilometers above the Earth.
For the angles that a pilot turns, the difference does not matter. A turn by 90 degrees costs
$\sqrt 2$ times the whole speed of the ship: it has to lose all of its old motion and gain the new
one.

**4.** The price is proportional to the speed, so take the node at the highest point:

```text
8355 m/s: 729 m/s
5948 m/s: 519 m/s
```

It saves 210 m/s, nearly a third.

**5.** The burns follow each other at the lowest point, and between them the tug goes around once
without its engine:

```rust
let mut tug = begin();
let mut cost = 0.0;
for part in [0.25, 0.5, 0.75, 1.0] {
    cost += tug.climb(from + part * (goal - from));
    if part < 1.0 {
        // Around once more. The next burn begins as long before the lowest point as it
        // will go on behind it.
        let wait = tug.orbit().time_to_periapsis(0.0) - 220.0;
        for _ in 0..wait.max(0.0) as u32 {
            tug.step(0.0);
        }
    }
}
println!("four burns: {cost:.0} m/s");
```

```text
sudden: 425 m/s
one burn: 467 m/s
four burns: 427 m/s
```

One long burn wastes 42 m/s, and four short ones waste only 2. The price is time: three more
revolutions, about five hours. Real probes that leave the Earth in this way take weeks for it.

## Chapter 13

**1.** The burn, the height of the opposite side and the time:

```text
  40°,  5 times around:  -58.1 m/s,   205 km,  7.5 h
-320°,  5 times around:  386.5 m/s,  1969 km,  9.1 h
-320°, 15 times around:  143.0 m/s,   937 km, 24.5 h
 -20°,  1 times around:  134.6 m/s,   905 km,  1.6 h
```

The first line is the way of the chapter. To let the station come around costs nearly seven times as
much with the same number of revolutions, and 15 revolutions still cost more than twice as much and
last a whole day. If you are ahead by only 20 degrees, a push forward is right. One revolution is
enough, because upward there is room.

**2.** Kepler's third law says $T \propto a^{3/2}$, so $\Delta T/T = \frac{3}{2}\thinspace \Delta a/a$. In
the time $\Delta T$ the station flies the distance $v\thinspace \Delta T$, and with $vT = 2\pi a$ this is

$$
\Delta s = v\thinspace \Delta T = 2\pi a \cdot \frac{3}{2}\thinspace \frac{\Delta a}{a} = 3\pi\thinspace \Delta a.
$$

```text
942 km, 8.0 degrees
```

**3.** The forward velocity is $(4\cos\tau - 3)\thinspace u_0$, with $\tau = nt$. It is zero when
$\cos\tau = \frac{3}{4}$:

```text
639 s, 422 m forward, 442 m up
```

So a push of one meter per second gets you 422 meters nearer, and not a meter more. The pilot in the
figure pushed with a quarter of this. One such push is good for 106 meters, and the station was 500
meters away.

**4.** The program lets the ship fly on after it has reached the goal, as if the engine did not
start:

```rust
let start = Relative {
    position: DVec3::new(-500.0, 0.0, 0.0),
    velocity: DVec3::ZERO,
};
let goal = DVec3::new(-100.0, 0.0, 0.0);
for (name, time) in [("toward the Earth", period / 2.0), ("backward", period)] {
    // After exactly one revolution the equations have no answer for a push upward.
    let velocity = start.velocity_to(goal, rate, 0.9999 * time);
    let ship = Relative { velocity, ..start };
    let there = ship.after(rate, time);
    println!(
        "{name:<17} {:.2} m/s, then as near as {:.0} m",
        velocity.length(),
        nearest(there, rate)
    );
    let after = there.after(rate, period).position;
    println!("  a revolution later {:.0} m forward", after.x);
}
```

```text
toward the Earth  0.11 m/s, then as near as 100 m
  a revolution later -100 m forward
backward          0.02 m/s, then as near as 73 m
  a revolution later 300 m forward
```

The push backward is five times cheaper, but the ship does not stop. In the next revolution it goes
past the station, and comes as near as 73 meters. A little error in the first burn, and it hits.
After a push toward the Earth the ship makes a loop that is closed. It never comes nearer than the
100 meters, and half a revolution later it is back where it started.

**5.** At a right angle to the plane the ship swings with the amplitude $r \cdot i$, and it goes
through the plane with the speed $v \cdot i$:

```text
0.1°: 12 km, 13 m/s
1.0°: 118 km, 134 m/s
```

At one degree, the ship can miss the station by 118 kilometers, although `DTmin` is zero. And to
stop the swing costs 134 m/s, more than the whole race. The best place to stop it is the node, so
the plane comes first.

## Chapter 14

**1.** The ports are at the same place, so the centers are twice as far apart as a center from its
own port, a bit more than 20 meters. The other ship looks at you, and up is up for both. Then its
right side must be your left side, as with somebody who stands in front of you:

```text
the center of the other one: [0.000, 0.000, 20.152]
  its right is our [-1, 0, 0]
  its up    is our [0, 1, 0]
  its ahead is our [0, 0, -1]
```

The port of the Delta-glider is 49 centimeters below its center. But this is so on both sides, and
therefore the centers have the same height.

**2.** If $\dot{s} = -s/100$, then $s = s_0\thinspace e^{-t/100}$, with the time in seconds. The way from
$s_0$ to five meters takes $100 \ln(s_0/5)$ seconds. The last five meters at five centimeters per
second take another hundred:

```text
from 250 m: 491 s
from 1000 m: 630 s
```

Four times the distance costs only 139 seconds more, because far away the ship is fast. The program
needed 518 seconds instead of 491. At the beginning it stood still, had to turn, and went forward
only when it was in the corridor.

**3.** The program puts a ship 20 meters before a port, moves it by the offset, and then turns it:

```rust
/// What the turn of a Delta-glider around its center does to its port, 20 meters before
/// another one.
fn turn_after_moving() {
    let own = delta_glider(false).ports[0];
    let other = Port {
        place: DVec3::Z * 30.076 + DVec3::Y * own.place.y,
        direction: DVec3::NEG_Z,
        up: DVec3::Y,
        channel: None,
    };
    let still = StateVector::default();
    let other = Site::new(&other, still, Turning::default());
    println!("nose, °  offset, m  after the turn");
    for degrees in [0.0_f64, 1.0, 3.0, 10.0] {
        let turned = turn(DVec3::Y * degrees.to_radians());
        let start = Turning {
            attitude: turned,
            spin: DVec3::ZERO,
        };
        let before = Approach::new(&Site::new(&own, still, start), &other);
        // Now the pilot moves the ship until the cross is in the middle, and then turns it.
        let aside = turned * before.offset.extend(0.0);
        let moved = StateVector {
            position: aside,
            ..still
        };
        let after = Site::new(&own, moved, Turning::default());
        let after = Approach::new(&after, &other);
        println!(
            "{degrees:>7} {:>10.2} {:>15.2}",
            before.offset.x, after.offset.x
        );
    }
}
```

```text
nose, °  offset, m  after the turn
      0       0.00            0.00
      1       0.18           -0.18
      3       0.53           -0.53
     10       1.78           -1.75
```

The offset is the same as before, only on the other side. When you turn the nose by three degrees,
the port moves by $10.08 \cdot \sin 3° = 0.53$ meters. The first movement was for nothing.

**4.** The transponder. Its range is 50 times as large, so at the same distance its signal is
$50^2 = 2500$ times as strong as that of the beam:

```text
 away     beam  transponder
20 km        1         2500  bars: 4
 2 km      100       250000  bars: 5
100 m    40000    100000000  bars: 5
```

This does not depend on the distance, so it never changes. The display shows `XPDR` and no port,
even right before it. Two transmitters on one channel are a mistake of the person who planned the
station. The five bars of the `COM/NAV` display do not help you to find it, because they show only
the strength of what the receiver hears.

**5.** Between two looks the ship flies the distance $v\thinspace \Delta t$. If this is less than half a
meter, one of the looks falls into the half meter before the port, and another one into the half
meter behind it. If it is more than one meter, the two looks can never both be within half a meter
of the port:

```text
warp  always, m/s  never, m/s
   1           25          50
  10          2.5           5
 100         0.25         0.5
1000        0.025        0.05
```

Between these limits it is luck. In the table of the chapter the ships flew 75 centimeters per step,
and one in three was caught. At a time warp of 1000 even an approach by the rule of thumb is too
fast at the end.

## Chapter 15

**1.** The momentum of the small ship moves 451 tons afterward:

```text
together 0.277 mm/s
energy 6.25 J, then 0.017 J
```

A quarter of a millimeter per second. The part of the energy that remains is $m/(m + M)$, less than
three thousandths. Nearly everything has to go into the dampers of the port. This is why the speed
matters even if the ship is small, and why it matters with its square.

**2.** Let the points on the $y$ axis be at $\pm b$ and those on the $z$ axis at $\pm c$. The
two points on the $x$ axis lie on the axis of the turn and do not count. With a sixth of the mass
for each point, the moment per kilogram is

$$
J_x = \frac{1}{6}\left(2b^2 + 2c^2\right) = \frac{b^2 + c^2}{3}.
$$

With $b^2 = \frac{3}{2}(J_x + J_z - J_y)$ and $c^2 = \frac{3}{2}(J_x + J_y - J_z)$ the sum is
$3 J_x$, and this is right. The other two follow in the same way. The formula needs
$J_y + J_z \ge J_x$, and every real body has this property.

**3.** The ships share the speed so that their momenta are equal, and the push acts at the port:

```rust
/// The speeds and the spins in °/s with which a glider and a ShuttlePB part, if the
/// spring in the port pushes them where the port is.
fn pushed_apart(speed: f64) -> ([[f64; 2]; 2], f64) {
    let ships = [(delta_glider(false), GLIDER), (shuttle_pb(), SHUTTLE)];
    let frame = mated(&ships[0].0.ports[0], &ships[1].0.ports[0]);
    // Both get the same push, in opposite directions.
    let push = speed / (1.0 / GLIDER + 1.0 / SHUTTLE);
    let parts = ships.map(|(design, mass)| {
        let port = design.ports[0];
        let inertia = design.inertia.unwrap_or(DVec3::ONE);
        let impulse = -port.direction * push;
        let spin = impulse.cross(port.place) / (inertia * mass);
        let body = RigidBody {
            inertia,
            damping: 0.0,
        };
        (mass, body, impulse / mass, spin)
    });
    // What the pair has together after this, if it had nothing before.
    let frames = [Frame::default(), frame];
    let motions: Vec<_> = parts
        .iter()
        .zip(frames)
        .map(|(&(mass, body, velocity, spin), frame)| {
            let state = StateVector {
                position: frame.origin,
                velocity: frame.rotation * velocity,
            };
            let turning = Turning {
                attitude: frame.rotation,
                spin,
            };
            (mass, body, state, turning)
        })
        .collect();
    let momentum = Together::new(&motions).momentum.length();
    let numbers = parts
        .map(|(_, _, velocity, spin)| [velocity.length(), spin.length().to_degrees()]);
    (numbers, momentum)
}
```

```text
glider   0.0139 m/s, 0.025 °/s
shuttle  0.1861 m/s, 4.677 °/s
momentum 0.0 kg·m²/s
```

The port of the ShuttlePB is one meter behind its center, and the ship is light, so it gets nearly
five degrees per second. The angular momentum of both together is zero, as it was before the push.
In the simulator it is not, because there the ships do not get these spins.

**4.** The center of the pair is below the main engines, so they push the nose down:

```text
main engines -4.56 °/s², small thrusters for nose up 5.51 °/s²
needed: 83 %
```

The small thrusters must fire with 83 percent of their strength all the time, and they have only 600
kilograms of fuel. It is better to use less thrust. With a fifth of the thrust of the main engines,
a fifth of the correction is enough.

**5.** The right velocity after the docking is the common one. The original keeps the old velocity
of the pair:

```text
missing velocity: 48.2 mm/s
after one revolution: 803 m
```

After one revolution a push $u$ along the orbit has moved a ship by $3uT$ (Chapter 13). Five
centimeters per second look harmless, and they are 800 meters.

## Chapter 16

**1.** Two degrees per second are 0.035 radians per second, and four meters away from the center
this is a speed of 14 centimeters per second. One revolution at this altitude takes 5545 seconds. A
push along the orbit moves something by $3uT$ in this time:

```text
0.140 m/s, one revolution takes 5545 s
after that 2323 m away
```

If the swing went forward, the load is behind the ship, and if it went backward, it is ahead.

**2.** The capsule has four fifths of the mass, so the common center is near to it, four fifths of
the way from the center of the ship to that of the capsule:

```text
common center [0.00, 2.48, -0.64] m
torque [74.4, -0.0, 0.0] kN·m
```

The engines push along a line that is two and a half meters below this center. The torque about the
$x$ axis is positive, and this turns the nose up. The ship would fly a loop instead of a straight
line. A real ship with such a load needs an engine that can be tilted, so that its thrust goes
through the common center, or a load that is not on its back.

**3.** For a place that is too far away, $s$ is greater than $2L$. The arc cosine of a number
above 1 does not exist, and `acos` returns `NaN`, "not a number". There is no error message. The
angles are `NaN`, then the place of the hand, and then the place of everything that hangs on it.
With an `Option` the caller has to think about it:

```rust
/// The angles of an arm with two parts of this length, for a hand that shall be so far in
/// front of the shoulder and above it. `None` if the arm is too short.
fn joints(length: f64, [ahead, above]: [f64; 2]) -> Option<[f64; 2]> {
    let half = ahead.hypot(above) / (2.0 * length);
    (half <= 1.0).then(|| {
        let half = half.acos();
        [above.atan2(ahead) - half, 2.0 * half]
    })
}
```

```text
[0.0, 6.0]: 90°, 0°
[-2.7, 2.6]: 85°, 103°
[0.5, 0.0]: -85°, 170°
[5.0, 4.0]: too far
```

The places are given as the distance in front of the shoulder and above it. For the first one the
arm is straight, and its angles are 90 and 0 degrees. The second is the place from the chapter. For
the third the arm has to be folded, and the shoulder would have to turn 85 degrees *down*. The arm
of the example cannot do this, because its shoulder turns only up, from 0 to 180 degrees. With the
elbow on the other side the elbow would have to turn backward, and it cannot do that either.

**4.** Both momenta have the same size, so each gets a share of the speed that belongs to the mass
of the other, as in `undock`:

```text
the load gets 0.02 m/s
the ship gets 0.08 m/s
```

It is the ship that flies away, not the capsule. In `release` you need the masses of both and a
second call of `accelerate`, with the opposite direction. Take care if the program of the ship has
added the mass of the load to its own: then it has to subtract it first.

**5.** The bottom of the ship is about one meter below its center, and the capsule needs 1.75 meters
of space. This line works:

```text
C 0 -2.9 -0.8  0 -1 0  0 0 1  X
```

It is the second hold, and the second one has the number 1. So the second capsule gets the line
`ATTACHED 0:1,PB-01`. It hangs upside down:

```text
above: at [0.0, 3.1, -0.8], its top looks to [0, 1, 0]
below: at [0.0, -2.9, -0.8], its top looks to [0, -1, 0]
```

The hook looks to the capsule's own "down", and it must look against the hold. The hold looks down,
so the hook looks up, and the top of the capsule is below.

## Chapter 17

**1.** From now until the intercept, the display shows `DTi` = 252.8 thousand seconds, which are
2.93 days. The Moon moves by 32.56 - 353.94 + 360 = 38.6 degrees in this time, or 13.2 degrees per
day. A whole revolution in 27.32 days gives an average of 13.18. But the speed changes along the
way:

```text
the Moon: 12.80° per day now, 13.57° at the arrival
```

The Moon is on its way to the lowest point of its orbit, and it gets faster. Between its slowest and
its fastest day, the difference is about three degrees.

**2.** It would pass farther away than that. Far from the Moon the ship has 1112 meters per second.
Without any pull it would fly along a straight line, and the angular momentum divided by the speed
is the distance between this line and the center of the Moon:

```text
1112 m/s, 4239 km aside, 1838 km at the lowest
1111 m/s, 4536 km aside, 2057 km at the lowest
```

The line moves by 297 kilometers in one second, and the lowest point by 219. The pull of the Moon
draws the paths together. It also means that the Moon catches ships from a circle that is much
larger than itself. Everything that comes nearer than about 4100 kilometers to the center hits the
ground, although the Moon has a radius of only 1738.

**3.** The burn has to begin 28 seconds earlier, so that the ship crosses the orbit of the Moon
later than the Moon:

```text
ahead  start after 918.6 s, brake 930 m/s; later 6281 km from the Earth
behind start after 890.6 s, brake 940 m/s; later 271856 km from the Earth
```

This sounds wrong: whoever starts earlier comes too late. But with the burn farther back on the
circle, the whole ellipse is turned back, and the ship reaches the orbit of the Moon at a place
where the Moon has already been. Braking costs nearly the same. But a ship that does not brake is
pulled forward by the Moon. It comes back only to 270,000 kilometers, and it needs its engine to get
home.

**4.** The difference is one variable, the base of the fourth look:

```rust
/// One step of the classic method for a ship that falls toward the Earth. `is_late` is the
/// original's order of the lines.
fn step(ship: StateVector, mu: f64, step: f64, is_late: bool) -> StateVector {
    let fall = |place: DVec3| pull(-place, mu);
    let StateVector { position, velocity } = ship;
    let half = step / 2.0;
    let a0 = fall(position);
    let v1 = velocity + a0 * half;
    let a1 = fall(position + velocity * half);
    let v2 = velocity + a1 * half;
    let a2 = fall(position + v1 * half);
    let v3 = velocity + a2 * step;
    let next = position + (velocity + 2.0 * (v1 + v2) + v3) * step / 6.0;
    let base = if is_late { next } else { position };
    let a3 = fall(base + v2 * step);
    StateVector {
        position: next,
        velocity: velocity + (a0 + 2.0 * (a1 + a2) + a3) * step / 6.0,
    }
}
```

```text
m/s per step  steps  error, km  in the original's order, km
          10   1659     0.0004                         2138
           5   3313     0.0000                         1081
         2.5   6621     0.0000                          544
```

With half the step, the error of the wrong order is half as large. This is a method of the first
order. The right order is so good that rounding hides the rest: with ten meters per second per step,
it is 40 centimeters away after 370,000 kilometers.

**5.** Both ends are bad. Far out there is no Oberth effect (Chapter 12), and the ship has to brake
away nearly all of its 1112 meters per second. And a low circle lies deep in the pull of the Moon.
There even a ship that comes with the speed of escape has to lose 41 percent of the speed of the
circle, and this speed is higher the lower the circle is. The best place is between them:

```rust
/// Exercise 5: where a circle around the Moon is cheapest.
fn circles(moon: &Body) {
    // The speed far away from the Moon, from exercise 2.
    let far = 1_112_f64;
    println!("altitude, km  burn, m/s");
    let best = 2.0 * moon.mu() / far.powi(2) - moon.radius;
    for altitude in [100e3, 1_000e3, 3_000e3, best, 12_000e3] {
        let circle = moon.circular_speed(altitude);
        let burn = far.hypot(circle * std::f64::consts::SQRT_2) - circle;
        println!("{:>12.0} {burn:>10.0}", altitude / 1e3);
    }
}
```

```text
altitude, km  burn, m/s
         100        930
        1000        857
        3000        801
        6192        786
       12000        799
```

The derivative is zero at $r = 2\mu/v^2$. At this distance the speed of escape is the same as the
speed far away. For a landing the high circle is no advantage, because the way down has to be paid
later.

**6.** The Moon flies about one kilometer per second. In 15 minutes, or 900 seconds, this is 900
kilometers, half of its radius. The orbit at 265 kilometers takes 5380 seconds, so at the beginning
of the last revolution the Moon in the forecast is 5400 kilometers away from the right place, three
times its radius. A plan that looks perfect on the screen would miss the Moon.

## Chapter 18

**1.** On the way out the ship needs 259 days, and the Earth goes through 0.709 revolutions in this
time, but Mars and the ship arrive only half a revolution from the start. So the Earth is 0.209
revolutions, or 75 degrees, ahead of Mars at the arrival. On the way back the ship needs 259 days
again, and it has to meet the Earth half a revolution later. For this the Earth must be 0.209
revolutions *behind* Mars when the ship starts. The Earth is faster, so its lead grows from 0.209 to
a whole revolution less 0.209. This is 0.582 of the 780 days:

```rust
/// Exercise 1: how long a visit takes if both flights are the cheapest ones.
fn visits() {
    let [home, home_year] = year(body("Earth"));
    println!("         every, days   flight   stay   away in all");
    for name in ["Venus", "Mars", "Jupiter"] {
        let [there, there_year] = year(body(name));
        let every = 1.0 / (1.0 / home_year - 1.0 / there_year).abs();
        let flight = Hohmann::new(body("Sun").mu(), home, there).time / DAY;
        // How far the planet is ahead of the Earth when the ship arrives, in
        // revolutions. When the way back begins, the Earth has to be ahead of the
        // planet by the same angle. Both are negative if the Earth is the faster one.
        let ahead = 0.5 - flight / home_year;
        let stay =
            (2.0 * ahead * every * (there_year - home_year).signum()).rem_euclid(every);
        println!(
            "{name:<8} {every:>11.0} {flight:>8.0} {stay:>6.0} {:>13.0}",
            2.0 * flight + stay
        );
    }
}
```

```text
         every, days   flight   stay   away in all
Venus            584      146    467           759
Mars             780      259    454           972
Jupiter          399      998    215          2210
```

A visit to Mars takes 972 days, more than two and a half years, and the crew spends almost half of
it waiting. For Venus the flights are shorter, but the crew has to wait even longer. And Jupiter is
a matter of six years.

**2.** It is not:

```text
altitude, km   to get there   burn    sum, m/s
         400              0   3571        3571
        2000            770   3293        4063
       35793           3857   2177        6034
      378000           3913   2260        6173
```

From a high circle the last burn is smaller, because the ship has climbed already. But the climb
costs more than it saves, and the ship arrives at a place where it is slow. In a low orbit the same
fuel does more work. Do everything at once, and as low as possible.

**3.** This is the table:

```text
day   angle to the goal, °   push, m/s
  1                  147.9        none
  3                  150.1        64.3
 10                  157.9        69.0
 20                  168.9        83.5
 25                  174.4       112.7
 30                  179.8        none
 35                  174.8       122.0
 50                  159.1        95.1
100                  114.1       135.5
200                   51.1       300.4
```

The third day is a good one. A correction gets more expensive the longer you wait, because the error
has less time to be repaired. But on the first day the trick of the archer fails. The ship is still
so near that the Earth bends its way strongly, and Lambert's answer, which knows only the Sun, is
too far from the truth. On day 30, the ship and its goal are 179.8 degrees apart. This is the ridge
of the map, seen from the ship. A small error above or below the plane would need a very large push.
The days before and after it suffer, too. Real flights avoid corrections of this kind at such a
time.

**4.** A price that is infinite for long flights:

```rust
let offer = route.cheapest(window.clone(), |offer| {
    let [start, arrival] = offer.dates;
    if arrival - start <= limit {
        offer.burns.iter().sum()
    } else {
        f64::INFINITY
    }
});
```

```text
at most, days   start       burns, m/s     sum
          300    2028-11-23   3590   2252    5842
          200    2029-01-10   4040   3158    7198
          150    2029-01-29   5001   4710    9710
          120    2029-02-08   5994   6589   12583
          100    2029-02-14   7115   8552   15666
```

For 120 days one has to pay more than twice as much. Most of the difference is due at Mars, where
the ship arrives like a bullet. With 12.6 kilometers per second the Delta-glider could still do it.
A rocket of today could not.

**5.** Seen from Jupiter, the ship arrives with the difference between Jupiter's speed and its own.
It leaves with the same speed, but in another direction:

```rust
/// Exercise 5: a ship comes to Jupiter on half an ellipse and passes it.
fn swing() {
    let [sun, jupiter] = ["Sun", "Jupiter"].map(body);
    let ([home, _], [there, _]) = (year(body("Earth")), year(jupiter));
    let planet = (sun.mu() / there).sqrt();
    // The ship is slower than Jupiter, so seen from there it comes from the front.
    let excess = Hohmann::new(sun.mu(), home, there).burns[1];
    println!(
        "\nbefore: {:.2} km/s around the Sun",
        (planet - excess) / 1e3
    );
    println!("escape: {:.2} km/s", planet * f64::sqrt(2.0) / 1e3);
    println!("radii   turn, °   after, km/s   gets as far as, au");
    for radii in [1.1, 2.0, 5.0, 10.0, 30.0] {
        let lowest = radii * jupiter.radius;
        // The way in is the mirror image of the way out.
        let turn = 2.0 * Escape::new(jupiter.mu(), lowest, excess).angle - PI;
        let [along, aside] = [planet - excess * turn.cos(), excess * turn.sin()];
        let speed = along.hypot(aside);
        let axis = 1.0 / (2.0 / there - speed.powi(2) / sun.mu());
        let momentum = there * along;
        let shape = (1.0 - momentum.powi(2) / (sun.mu() * axis)).sqrt();
        println!(
            "{radii:>5.1} {:>9.1} {:>13.2} {:>20.1}",
            turn.to_degrees(),
            speed / 1e3,
            axis * (1.0 + shape) / home,
        );
    }
}
```

```text
before: 7.41 km/s around the Sun
escape: 18.47 km/s
radii   turn, °   after, km/s   gets as far as, au
  1.1     157.6         18.40                747.0
  2.0     150.1         18.17                156.8
  5.0     133.6         17.44                 43.1
 10.0     116.5         16.38                 19.8
 30.0      81.8         13.47                  7.9
```

The ship was slower than Jupiter, so it came from the front, as seen from the planet. It is turned
around, and then it flies in the direction in which Jupiter flies. The two speeds, which were
subtracted before, are now nearly added. From 7.4 kilometers per second it goes up to 18.4, without
any fuel. This is almost the speed at which one leaves the solar system. Jupiter has paid for it,
but nobody will ever measure how much slower it has become.

**6.** The height of the goal is $\sin b = \sin i\thinspace \sin u$, and so the tilt $i$ follows from the
angle $u$:

```rust
/// Exercise 6: a goal one degree above the plane of the Earth's orbit.
fn ridge() {
    let [home, _] = year(body("Earth"));
    let earth = (body("Sun").mu() / home).sqrt() / 1e3;
    println!("\nturn, °   tilt, °   sideways, km/s");
    let above = 1_f64.to_radians();
    for turn in [90_f64, 150.0, 170.0, 175.0, 178.0] {
        let tilt = (above.sin() / turn.to_radians().sin()).asin();
        let sideways = 2.0 * earth * (tilt / 2.0).sin();
        println!("{turn:>7} {:>9.1} {sideways:>16.1}", tilt.to_degrees());
    }
}
```

```text
turn, °   tilt, °   sideways, km/s
     90       1.0              0.5
    150       2.0              1.0
    170       5.8              3.0
    175      11.6              6.0
    178      30.0             15.4
```

After a quarter of a revolution, a degree is a degree. But two degrees before the opposite point,
the plane must be tilted by 30 degrees to be one degree high there. The table takes a ship that has
the speed of the Earth and turns it, as in Chapter 12. This is the ridge between the two valleys.

## Chapter 19

**1.** While the ship climbs, it goes around by 180 degrees and the station by 176. So the ship has
to begin the climb when it is 4 degrees behind, and everything before that is waiting:

```rust
/// How long the ship waits in the low orbit, or in the ellipse between both orbits.
fn waiting() {
    let [low, high] = CIRCLES;
    let climb = Hohmann::new(MU, low, high);
    // While the ship climbs, the station goes on.
    let lead = PI - rate(high) * climb.time;
    println!("leaves {:.1}° behind", lead.to_degrees());
    let ellipse = f64::midpoint(low, high);
    // After a whole revolution of the ship, the station is not where it was.
    let gain = TAU - rate(high) * TAU / rate(ellipse);
    println!("degrees  circle, h  revolutions of the ellipse");
    for behind in [10.0, 60.0, 180.0, 350.0] {
        let rest = f64::to_radians(behind) - lead;
        let hours = rest / (rate(low) - rate(high)) / 3600.0;
        println!("{behind:>7} {hours:>10.1} {:>10.1}", rest / gain);
    }
}
```

```text
leaves 4.0° behind
degrees  circle, h  revolutions of the ellipse
     10        0.5        0.7
     60        5.1        6.9
    180       16.1       21.7
    350       31.6       42.7
```

In the ellipse, the ship is on average only half as far below the station as in the circle, so it
gains just half as much. For 60 degrees it needs seven revolutions of 90 minutes, about ten and a
half hours instead of five. But nobody has to compute an angle: the Sync Orbit MFD counts the
revolutions, and the first burn can be corrected at every passage. Nearly seven is a good number
here, because a small change of the ellipse makes seven out of it.

With 350 degrees the ship waits for more than a day. The station is then ten degrees *behind* it,
and going around the Earth is the long way. Above the station the ship would be slower, and the
station would come to it. This is why the start of a real mission is chosen with care: the angle
costs no fuel, but it costs time.

**2.** The two velocities before and after the burn have an angle of 0.7 degrees between them, and
the burn is the third side of the triangle:

```rust
/// The plane and the height, one after the other and with one burn.
fn combined() {
    let [low, high] = CIRCLES;
    let climb = Hohmann::new(MU, low, high);
    let circle = (MU / high).sqrt();
    let before = circle - climb.burns[1];
    let tilt = f64::to_radians(0.7);
    let early = sudden_turn((MU / low).sqrt(), tilt);
    // The third side of a triangle with these two speeds.
    let both =
        (before - circle).hypot(2.0 * (before * circle).sqrt() * (tilt / 2.0).sin());
    println!(
        "plane {early:.1} m/s, second burn {:.1} m/s",
        climb.burns[1]
    );
    println!("both at once {both:.1} m/s");
}
```

```text
plane 95.2 m/s, second burn 58.8 m/s
both at once 110.4 m/s
```

Together they cost 110 m/s instead of 154, because one diagonal is shorter than two sides. The first
burn must then be half a revolution before a node, so that the second one is at the node. With the
10 kilometers of the net, the program would have to wait until the time and the node fit together.
For a ship with little fuel this is worth the work. (The burn is 59 m/s here and not 56, because
this climb goes all the way up to the station.)

**3.** The program that prints the table flies the whole mission eight times:

```rust
/// The same mission, after first burns that aim too low or too high.
fn mistakes(orbiter: &Installation) -> Result<(), Failure> {
    println!("aims, km  burns   time, h    m/s");
    for mistake in [-40, -20, -10, 0, 10, 20, 40, 100] {
        let mut mission = Mission::begin(orbiter)?;
        mission.mistake = 1e3 * f64::from(mistake);
        mission.fly()?;
        let burns = mission
            .log
            .iter()
            .filter(|event| event.what.ends_with("burn"));
        let end = mission.log.last().ok_or("an end")?;
        println!(
            "{mistake:>8} {:>6} {:>9.1} {:>6.0}",
            burns.count(),
            end.time / 3600.0,
            end.spent,
        );
    }
    Ok(())
}
```

```text
aims, km  burns   time, h    m/s
     -40      4       7.9    391
     -20      4       7.9    280
     -10      2       7.9    236
       0      2       7.9    231
      10      4       9.4    242
      20      4      11.0    256
      40      4      12.5    277
     100      4      15.6    346
```

Below the zero, all flights take the same time, and the price rises quickly. Above it, the price
rises slowly, and the time grows.

If the burn aims 40 kilometers too low, the ship is fast and passes the station while it is being
repaired. In the log, `forward` is 140 kilometers then, with a plus sign. The program does not look
at the sign. It has waited long enough, says its formula, and so it flies back to the place behind
the station with the small thrusters. This works, but it takes an hour and costs 170 m/s. The
missing rule is: if you are ahead, go *above* the station. Ten kilometers above it, the ship falls
behind by 94 kilometers per revolution. The climb from ten kilometers below costs about eleven
meters per second, and so does the way back. Then begin the last part anew.

**4.** Over the equator, where the ring of the bulge is near, the Earth pulls differently than over
the north. The plane that follows from the place and the velocity of a moment therefore wobbles, by
some hundredths of a degree in every revolution. The planes of the ship and of the station wobble
differently, because the ships are at different places. The program turns the tilt to zero at one
node, and half a revolution later it is 0.04 degrees again. After three tries it gives up. No burn
can make the tilt smaller than this wobble, and nobody has to: at the distance of a few kilometers
both ships are at the same place, so they wobble together. A limit must not be stricter than the
world.

**5.** There is no list of answers here, but one hint. The easy finds are signs that cancel: a
mistake in a formula that is multiplied by zero in all our flights, as in the last line of the table
in the chapter. Look for quantities that are always zero, always one, or always the same in the
tests. If you find a change that no test notices, write the test.

**6.** The plane and the two burns of the climb can be made with one burn less (Exercise 2). This
saves 44 m/s. In the last kilometer, the program spends 10 m/s, because it is in a hurry. The single
push at the end of Chapter 13 covers 500 meters with 0.14 m/s, so one kilometer needs 0.3 m/s and as
much again to stop, if you have 46 minutes for it. This is true for the whole mission: whoever has
time needs less fuel.
