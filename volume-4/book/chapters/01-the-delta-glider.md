# Chapter 1 · The Delta-glider

The Delta-glider is Orbiter's ship for everything. It takes off from a runway, flies to orbit,
docks, goes to the Moon and hovers down onto a pad. No real ship can do that, because its engines
throw out their gas ten times faster than any chemical rocket. But apart from this one gift it obeys
all the rules, and it has more parts than any other ship in the original: 53 files of C++ with
18,600 lines.

You have flown it for two volumes. It has engines, tanks, wings, wheels and a docking port. What is
missing are the things that make a machine of it: doors that somebody has to open, air that somebody
has to breathe, lamps, and wings that break if the pilot asks too much of them. And its sister ship,
the DG-S, has two engines of a kind that we have not met yet.

This chapter ports all that, but not line by line. Most of the 18,600 lines move switches, and there
is a shorter way to say that. Here we want the machine.

**In this chapter you will learn:**

- how a jet engine without moving parts works, and why it needs speed
- why such an engine has a corridor in the sky, and what it is worth to fly there
- how to describe nine doors, flaps and ladders with one kind of record
- how air leaves a room, and how long an astronaut waits in front of an open valve
- how to let a wing break by chance, so that the frame rate does not matter
- how to divide a complicated ship into small systems that do not know each other

![A DG-S on its ramjets, 22 kilometers above the Atlantic, at five times the speed of sound.](../images/screens/ch01-ramjets.png)

## A ship in numbers

| | Delta-glider | with ramjets (DG-S) |
|---|---|---|
| empty mass | 11,000 kg | 13,000 kg |
| fuel for the main engines | 12,900 kg | 10,400 kg |
| fuel for the ramjets | – | 2,500 kg |
| fuel for the attitude thrusters | 600 kg | 600 kg |
| main engines | 2 × 160 kN | 2 × 160 kN |
| exhaust velocity in a vacuum | 40 km/s | 40 km/s |

With the rocket equation of Volume 2, Chapter 4, the first ship has a $\Delta v$ of 30 km/s. The
best chemical engines, with their 4.4 km/s of exhaust velocity, would give it 3.3. That is the gift.
Everything else in this table is a normal airplane of the size of a fighter jet.

The original has two sets of numbers for this ship, and calls them *flight models*. The "complex"
one is the default and is in the table. With the "easy" one, the main engines push with 200 kN each,
and the ramjets bear more heat. We keep both, because pilots are used to them. A flight model is a
parameter of the function that builds the design, and `--easy` on the command line selects it.

## An engine that breathes

A rocket carries its oxygen along. For a chemical rocket this is most of its mass. A **ramjet**
takes it from the air, as every jet engine does. But a normal jet engine has a compressor, a row of
fans that press the air together before it burns. A ramjet has none. At three times the speed of
sound, the air compresses itself when the intake slows it down.

How much? Moving gas has kinetic energy. If something stops it and no heat gets lost, this energy
becomes heat. A kilogram of gas needs the energy $c_p$ to get one kelvin warmer, so

$$
c_p\thinspace (T_d - T_0) = \tfrac{1}{2} v_0^2.
$$

Here $T_0$ and $v_0$ are the temperature and the speed of the air in front of the ship, and $T_d$ is
the temperature behind the intake. With the Mach number $M$ this becomes simple, because the speed
of sound depends on the temperature, too. The pressure follows from the law for a gas that is
pressed together without heat from outside:

$$
\frac{T_d}{T_0} = 1 + \frac{\gamma-1}{2}\thinspace M^2,
\qquad
\frac{p_d}{p_0} = \left(\frac{T_d}{T_0}\right)^{\gamma/(\gamma-1)}.
$$

For air, $\gamma$ is 1.4. At Mach 6 that is a factor of 8 in temperature and almost 1600 in
pressure. Now fuel burns in this hot, dense air, and the gas gets hotter still. Then it expands
through the nozzle until it has the pressure of the air outside. If you follow the same two laws
backward, its temperature falls by the same factor by which it rose before, and the heat that
disappears is speed again:

$$
v_e = \sqrt{2\thinspace c_p\thinspace (T_b - T_e)}, \qquad T_e = T_b\thinspace \frac{T_0}{T_d}.
$$

$T_b$ is the temperature in the burner and $T_e$ that at the exit. Since $T_b$ is larger than $T_d$,
the gas leaves faster than it came. The thrust is what it has gained in momentum. With $D$ kilograms
of fuel for each kilogram of air,

$$
F = \dot m_\text{air}\thinspace \bigl[(1 + D)\thinspace v_e - v_0\bigr].
$$

That is the whole engine. It has an intake, a place where fuel burns, and a nozzle.

### Three limits

The formulas also show why nobody flies to orbit with it.

**Too slow.** At rest, nothing presses the air together, and a fire in an open tube only makes it
warm. A ramjet needs another engine that brings it to its working speed.

**Too fast.** The faster the ship, the hotter the air is before any fuel burns. The burner of the
DG-S can bear 3200 kelvins. When the air alone brings that much, there is no room left for the fuel.
In the stratosphere that happens a little above Mach 8.

**Shocks.** A real intake does not slow the air down without losses. Supersonic air does not slow
down smoothly. It does so in shock waves, and in each of them pressure gets lost for good. In the
original's model, the part of the pressure that survives is

$$
1 - 0.075\thinspace (M - 1)^{1.35},
$$

and that is zero at Mach 7.8. So for the DG-S, the shocks end the ride before the heat does.

The way out is not to slow the air down so far. Then it stays colder and loses less in shocks, but
the fuel has to burn in a supersonic wind, in about a millisecond. Such an engine is a **scramjet**,
a *supersonic combustion ramjet*. People compare it with lighting a match in a hurricane. Two of
them have flown for more than a moment. NASA's X-43A burned hydrogen for about ten seconds in
November 2004 and reached Mach 9.6. The X-51A of the US Air Force burned kerosene for 210 seconds in
May 2013, at Mach 5.1.

The original calls the engine of the DG-S a scramjet, too. Its formulas slow the air down completely
before it burns, and so they describe a ramjet. We take the formulas as they are, and name the thing
for what it does.

## The engine in Rust

An engine consists of four numbers, and one more for the picture:

```rust
/// An engine that takes its oxygen from the air. C++: `Scramjet::THDEF`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramjet {
    /// The area of the intake, in m². C++: `Ai`.
    pub intake: f64,
    /// The heat in a kilogram of its fuel, in joules. C++: `Qr`.
    pub heat: f64,
    /// The temperature that its burner can bear, in kelvins. C++: `Tb_max`.
    pub hottest: f64,
    /// The most fuel that its pump delivers, in kg/s. C++: `dmf_max`.
    pub most_fuel: f64,
    /// The thrust at which its fire is as bright as it can be, in newtons.
    pub bright: f64,
}

/// The air in front of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inflow {
    /// The air at rest.
    pub air: Air,
    /// The speed of the ship as a part of that of sound.
    pub mach: f64,
    /// The heat capacity at constant pressure divided by that at constant volume.
    pub gamma: f64,
    /// The specific gas constant, in J/(kg K).
    pub gas_constant: f64,
}

/// What happens in the engine at the moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cycle {
    /// The thrust, in newtons.
    pub thrust: f64,
    /// The fuel, in kg/s.
    pub fuel: f64,
    /// The air, in kg/s.
    pub air: f64,
    /// The temperatures behind the intake, in the burner and at the exit, in kelvins.
    pub temperatures: [f64; 3],
    /// Why there is not more thrust.
    pub limit: Limit,
}

/// What keeps a ramjet from doing more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Limit {
    /// There is no air.
    #[default]
    Vacuum,
    /// The ship is too slow: the gas leaves the engine slower than it came.
    Slow,
    /// The burner is as hot as the throttle allows.
    Burner,
    /// The pump cannot deliver more fuel.
    Pump,
    /// Nothing of the pressure survives the shocks in the intake.
    Shocks,
    /// The air is too hot already before it burns.
    Heat,
}
```

`run` follows the text above from the intake to the nozzle:

```rust
impl Ramjet {
    /// Runs the engine with a throttle from 0 to 1. C++: `Scramjet::Thrust`.
    pub fn run(&self, inflow: &Inflow, throttle: f64) -> Cycle {
        /// The kilograms of air per second, for a pascal behind the intake and a square
        /// meter of it. C++: `dma_scale`.
        const SWALLOWED: f64 = 2.7e-4;
        let Inflow {
            air,
            mach,
            gamma,
            gas_constant,
        } = *inflow;
        if air.pressure <= 0.0 {
            return Cycle::default();
        }
        let capacity = gamma * gas_constant / (gamma - 1.0);
        let speed = mach * (gamma * gas_constant * air.temperature).sqrt();

        // The intake stops the air, which becomes hot and dense.
        let slowed = air.temperature * (1.0 + 0.5 * (gamma - 1.0) * mach * mach);
        let exponent = gamma / (gamma - 1.0);
        let squeezed = air.pressure * (slowed / air.temperature).powf(exponent);
        let survives = (1.0 - 0.075 * (mach.max(1.0) - 1.0).powf(1.35)).max(0.0);
        let swallowed = SWALLOWED * survives * squeezed * self.intake;
        if slowed >= self.hottest {
            return Cycle {
                temperatures: [slowed; 3],
                limit: Limit::Heat,
                ..Cycle::default()
            };
        }

        // The fuel may heat it up to the temperature that the burner bears.
        let warming = self.heat / capacity;
        let mixture = (self.hottest - slowed) / (warming - self.hottest) * throttle;
        let wanted = mixture * swallowed;
        let (fuel, mixture) = if wanted > self.most_fuel {
            (self.most_fuel, self.most_fuel / swallowed)
        } else {
            (wanted, mixture)
        };
        let burned = (mixture * warming + slowed) / (1.0 + mixture);

        // The nozzle lets it expand to the pressure outside.
        let ratio = (gamma - 1.0) / gamma;
        let cooled = burned * (air.pressure / squeezed).powf(ratio);
        let exhaust_speed = (2.0 * capacity * (burned - cooled)).sqrt();
        let gain = (1.0 + mixture) * exhaust_speed - speed;
        Cycle {
            thrust: (gain * swallowed).max(0.0),
            fuel,
            air: swallowed,
            temperatures: [slowed, burned, cooled],
            limit: match () {
                () if survives == 0.0 => Limit::Shocks,
                () if gain <= 0.0 => Limit::Slow,
                () if wanted > self.most_fuel => Limit::Pump,
                () => Limit::Burner,
            },
        }
    }
}
```

The mixture is computed backward. The pilot's throttle does not say how much fuel flows. It says how
close to its limit the burner gets, and the fuel follows from that. If the pump cannot deliver so
much, the burner stays colder.

Besides the thrust, the function returns *why* there is not more of it. The original does not have
this, and it costs nothing, because the program knows the reason at that moment anyway. It makes a
table readable:

```text
one ramjet 20 km high, at full throttle
         air in
  Mach    front   swallowed   fuel     intake   burner    exit   thrust   limit
   0.5   13 kg/s      2 kg/s 0.03 kg/s   227 K   3200 K  3048 K    1 kN   burner
   1.0   26 kg/s      3 kg/s 0.04 kg/s   260 K   3200 K  2667 K    2 kN   burner
   2.0   52 kg/s     11 kg/s 0.15 kg/s   390 K   3200 K  1778 K   12 kN   burner
   3.0   79 kg/s     44 kg/s 0.59 kg/s   607 K   3200 K  1143 K   52 kN   burner
   4.0  105 kg/s    152 kg/s 1.77 kg/s   910 K   3200 K   762 K  161 kN   burner
   5.0  131 kg/s    405 kg/s 3.00 kg/s  1300 K   2755 K   459 K  279 kN   pump
   6.0  157 kg/s    805 kg/s 3.00 kg/s  1777 K   2510 K   306 K  275 kN   pump
   7.0  184 kg/s    973 kg/s 3.00 kg/s  2340 K   2945 K   273 K  252 kN   pump
   7.5  197 kg/s    589 kg/s 1.64 kg/s  2654 K   3200 K   261 K  132 kN   burner
   7.9  207 kg/s      0 kg/s 0.00 kg/s  2921 K   3200 K   237 K    0 kN   shocks
   9.0  236 kg/s      0 kg/s 0.00 kg/s  3726 K   3726 K  3726 K    0 kN   hot air
```

Follow the rows. At Mach 1 the engine gives two kilonewtons, about as much as the propeller of a
small sports plane. At Mach 3 it begins to be useful. At Mach 5 the pump is at its limit, and each
engine has 279 kN. One of the big rocket engines has 160. At Mach 7.9 the last bit of pressure is
gone.

One thing in this table is not right, and you find it in the second and the third column. The intake
has an area of one square meter. The column *front* says how much air flies toward this square meter
in a second. The column *swallowed* says how much goes into the engine. From Mach 4 on, more goes in
than there is. At Mach 6 it is five times as much. The original does not compute the flow from the
speed. It takes it as proportional to the pressure behind the intake, and next to this line stands
the other one, with `rho * v0`, as a comment. We do not know why it was replaced, but Exercise 5
finds a good reason: with the honest line, the DG-S would have less thrust than drag from Mach 6 on.
So we keep what the pilots know, and tell you.

![Thrust of one ramjet of the Delta-glider at four altitudes, computed with the original's formulas. Each curve begins slowly, because the engine needs speed, and all of them end at Mach 7.8.](../images/ch01-scramjet.svg)

### What it is worth

Volume 2, Chapter 4 measured the quality of an engine by its *specific impulse*: how many seconds a
kilogram of fuel can push with its own weight on Earth.

```text
how long a kilogram of fuel pushes with its own weight, 25 km high
  Mach    full throttle   a tenth
     2          7973 s     13198 s
     3          9020 s     13416 s
     4          9203 s     12370 s
     5          9024 s     11095 s
     6          8702 s      9913 s
     7          8333 s      8896 s
  the main engines    4079 s
```

The ramjets are twice as good as the main engines, although their exhaust is much slower. The reason
is that they do not have to carry what they throw out. They take hold of the air, as an airplane
does.

And a tenth of the throttle is better than all of it. A small amount of energy, given to much air,
makes more momentum than the same energy in less air, because energy grows with the square of the
speed. That is why modern airliners have such large fans.

How good is this fuel? A kilogram of it delivers $2\cdot 10^8$ joules in the complex model. Hydrogen
delivers $1.2\cdot 10^8$ and kerosene $4.3\cdot 10^7$. So this is another small gift, but a modest
one.

## A corridor in the sky

More air means more thrust. It also means more force on the wings. What the wings feel is the
dynamic pressure $q _\infty = \tfrac{1}{2}\varrho v^2$ of Volume 3, Chapter 3. What the engine gets
depends on the speed and the density as well. So a ramjet has a corridor. Above it, the air is too
thin to push the ship. Below it, the air is too hard.

![Where the ramjets work. Along each upper curve an engine still gives the thrust written on it. In the shaded area below, the dynamic pressure damages the ship. The dashed line is the climb of this chapter.](../images/ch01-corridor.svg)

How does a pilot stay in it? By flying at a constant dynamic pressure. If it is too high, pull the
nose up. The ship climbs, the air gets thinner, the pressure falls. If it is too low, push the nose
down. An autopilot for that needs a few lines:

```rust
/// A climb at a constant dynamic pressure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corridor {
    /// The dynamic pressure that the pilot wants, in pascals: below the speed of sound,
    /// and for the ramjets.
    pub pressures: [f64; 2],
    /// The Mach number at which the ramjets begin to work.
    pub ignition: f64,
    /// The Mach number at which the rockets stop.
    pub handover: f64,
    /// The Mach number at which their work is done.
    pub end: f64,
    /// The angle of attack, in degrees.
    pub attack: f64,
}

/// The parts of the climb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    /// On the main engines.
    Rockets,
    /// On both.
    Both,
    /// On the ramjets.
    Ramjets,
}

impl Leg {
    /// Its engines.
    pub fn name(self) -> &'static str {
        match self {
            Self::Rockets => "rockets",
            Self::Both => "both",
            Self::Ramjets => "ramjets",
        }
    }
}

impl Corridor {
    /// Where the nose shall point: up if the air is too hard, and down if it is too thin.
    fn attitude(&self, flight: &Flight) -> DQuat {
        /// The path for a pressure that is right already, in degrees, and how much it
        /// changes for a pressure that is twice as large.
        const PATH: f64 = 4.0;
        const HASTE: f64 = 30.0;
        let around = flight.around();
        let pressure = around.stream.dynamic_pressure();
        let share = (around.stream.mach - 1.0) / (self.ignition - 1.0);
        let [gentle, hard] = self.pressures;
        let wanted = gentle + (hard - gentle) * share.clamp(0.0, 1.0);
        let path = PATH + HASTE * (pressure / wanted - 1.0);
        DQuat::from(Leveled {
            heading: around.angles.heading,
            pitch: (path.clamp(-2.0, 25.0) + self.attack).to_radians(),
            bank: 0.0,
        })
    }

    /// Flies along it, and calls `report` ten times per second.
    pub fn fly(&self, flight: &mut Flight, mut report: impl FnMut(Leg, &Flight)) {
        for (leg, until, levers) in [
            (Leg::Rockets, self.ignition, [1.0, 0.0]),
            (Leg::Both, self.handover, [1.0, 1.0]),
            (Leg::Ramjets, self.end, [0.0, 1.0]),
        ] {
            let [rockets, ramjets] = levers;
            flight.throttle(Group::Main, rockets);
            flight.throttle(Group::Ramjet, ramjets);
            flight.fly_as(1000.0, |flight| {
                report(leg, flight);
                let mach = flight.around().stream.mach;
                (mach < until && flight.around().altitude > 0.0)
                    .then(|| self.attitude(flight))
            });
        }
        flight.throttle(Group::Ramjet, 0.0);
    }
}
```

The rockets bring the ship to Mach 2. Then both kinds of engines push, and from Mach 3.5 the ramjets
do it alone. Below the speed of sound, the pilot wants much less pressure than above, because around
Mach 1 the drag has its peak. The first version of this program wanted 50 kilopascals there, and the
ship never got through.

```text
a DG-S climbs along the corridor
   time  altitude  Mach    ½ϱv²    rockets ramjets       fuel for them
    0 s    0.1 km  0.44   13.8 kPa   257 kN    0 kN   10399 kg   2500 kg   rockets
   20 s    1.5 km  0.68   27.6 kPa   267 kN    0 kN   10239 kg   2500 kg   rockets
   40 s    4.0 km  0.87   32.5 kPa   281 kN    0 kN   10079 kg   2500 kg   rockets
   60 s    6.7 km  0.96   27.7 kPa   293 kN    0 kN    9919 kg   2500 kg   rockets
   80 s    9.5 km  1.09   24.0 kPa   302 kN    0 kN    9759 kg   2500 kg   rockets
  100 s   10.6 km  1.47   36.3 kPa   305 kN    0 kN    9599 kg   2500 kg   rockets
  120 s   11.3 km  1.88   53.1 kPa   306 kN    0 kN    9439 kg   2500 kg   rockets
  127 s   11.5 km  2.00   58.1 kPa   307 kN    0 kN    9386 kg   2500 kg   both
  140 s   12.3 km  2.38   73.3 kPa   308 kN  146 kN    9280 kg   2481 kg   both
  160 s   15.1 km  3.11   80.3 kPa   313 kN  257 kN    9120 kg   2435 kg   both
  168 s   16.6 km  3.50   80.9 kPa     0 kN  326 kN    9057 kg   2410 kg   ramjets
  180 s   18.5 km  3.66   65.9 kPa     0 kN  290 kN    9057 kg   2370 kg   ramjets
  200 s   20.0 km  4.07   64.4 kPa     0 kN  344 kN    9057 kg   2301 kg   ramjets
  220 s   21.5 km  4.69   67.1 kPa     0 kN  447 kN    9057 kg   2214 kg   ramjets
  240 s   23.6 km  5.56   68.3 kPa     0 kN  509 kN    9057 kg   2103 kg   ramjets
  260 s   25.8 km  6.36   63.7 kPa     0 kN  385 kN    9057 kg   1995 kg   ramjets
  280 s   27.3 km  6.82   58.0 kPa     0 kN  244 kN    9057 kg   1921 kg   ramjets
  296 s   28.0 km  7.00   55.8 kPa   319 kN  185 kN    9057 kg   1882 kg   rockets
  356 s   68.3 km  8.18    0.3 kPa   320 kN    0 kN    8577 kg   1882 kg   rockets
  416 s  109.2 km          0.0 kPa   320 kN    0 kN    8097 kg   1882 kg   rockets
  476 s  141.8 km          0.0 kPa   320 kN    0 kN    7617 kg   1882 kg   rockets
  536 s  166.6 km          0.0 kPa   320 kN    0 kN    7137 kg   1882 kg   rockets
  596 s  184.2 km          0.0 kPa   320 kN    0 kN    6657 kg   1882 kg   rockets
  656 s  195.2 km          0.0 kPa   320 kN    0 kN    6177 kg   1882 kg   rockets
  716 s  199.8 km          0.0 kPa   320 kN    0 kN    5697 kg   1882 kg   rockets
in orbit: 197 x 204 km
```

For two minutes, the main tank stays at 9057 kilograms. In this time the ship gets from Mach 3.5 to
Mach 7 and eleven kilometers higher, with half a tonne of fuel. Then the rockets take over again.

Was it worth it? The same autopilot can fly to the same orbit on rockets alone, and so can the plain
Delta-glider:

```text
three ways to the same orbit
                              main    ramjets     both    empty mass
  DG-S, with its ramjets    4819 kg     618 kg  5438 kg      13000 kg
  DG-S, on rockets alone    5819 kg       0 kg  5819 kg      13000 kg
  Delta-glider              5276 kg       0 kg  5276 kg      11000 kg
```

The ramjets save 380 kilograms, seven percent of the fuel. But they weigh two tonnes. The plain
glider does not have to lift these, and it needs even less. This is the sad story of air-breathing
engines on the way to space, told in three lines. A rocket spends only a few minutes in the air, and
most of its speed comes later. The ramjets work for less than three of the twelve minutes, and for
the rest they are dead weight.

For a different job the result is different. If you want to fly from Florida to Australia *through*
the air, the DG-S is the better ship.

## Doors

A gear, a nose cone, an airlock, a radiator: all of them are a number between 0 and 1, a speed, and
a list of places where the thing stays when it arrives. In the original each has its own class with
its own methods, and they are almost the same. For us one record is enough:

```rust
/// The devices of the Delta-glider. The air brake has a place to rest in the middle.
/// C++: `GEAR_OPERATING_SPEED` and its neighbors, `Airbrake::Extend`.
fn glider_switches() -> Vec<Switch> {
    let switch = Switch::new;
    vec![
        switch(Device::Gear, GEAR, 0.15),
        switch(Device::NoseCone, NOSE, 0.05),
        Switch {
            rests: vec![0.0, 0.5, 1.0],
            ..switch(Device::AirBrake, AIR_BRAKE, 0.3)
        },
        switch(Device::RetroDoors, RETRO_DOORS, 0.3),
        switch(Device::OuterLock, OUTER_LOCK, 0.1),
        switch(Device::InnerLock, INNER_LOCK, 0.1),
        switch(Device::Hatch, HATCH, 0.15),
        switch(Device::Radiator, RADIATOR, 0.02),
        Switch {
            needs: vec![Need::Follow(Device::NoseCone)],
            ..switch(Device::Ladder, LADDER, 0.1)
        },
    ]
}
```

```text
what a pilot of the DG-S can open
                    seconds   rests at        needs
  landing gear          6.7   0, 1          
  nose cone            20.0   0, 1          
  air brake             3.3   0, 0.5, 1     
  retro doors           3.3   0, 1          
  outer airlock        10.0   0, 1          
  inner airlock        10.0   0, 1          
  top hatch             6.7   0, 1          
  radiator             50.0   0, 1          
  ladder               10.0   0, 1          nose cone
```

The air brake rests in the middle, too. The ladder sits behind the nose cone, so it `needs` it: it
moves only if the nose cone is open, and if somebody closes the nose cone, the ladder folds first.
This rule is a field in a table and not an `if` in a function.

The number exists once. The picture turns the door with it (Volume 2, Chapter 6), the drag grows
with it (Volume 3, Chapter 4), the lamp on the panel will blink with it (Chapter 2), and one more
thing depends on it. The retro engines sit behind two small doors in the leading edge of the wings.
They get fuel only if these are quite open:

```rust
/// The door in front of a thruster, as the index of its animation.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BehindDoor(pub usize);

/// Cuts off the engines whose doors are not quite open.
/// C++: `DeltaGlider::EnableRetroThrusters`.
fn cut_off(
    mut engines: Query<(&BehindDoor, &mut Throttle, &PartOf)>,
    ships: Query<&AnimationStates>,
) {
    for (door, mut throttle, part) in &mut engines {
        let states = ships.get(part.0).ok();
        let door = states.and_then(|states| states.0.get(door.0));
        if door.is_some_and(|door| door.state < 1.0) {
            throttle.set_if_neq(Throttle::default());
        }
    }
}
```

So from now on, whoever wants to brake with the retro engines has to open the doors first, with
`Ctrl`+`K`. It is easy to forget. Two programs of Volume 3 braked with these engines, and both had
to learn it.

## Orders

Who opens a door? In Volume 2 it was the keyboard. In the next chapters it is also a mouse on a
panel, a switch in the virtual cockpit, a script and a recorded flight. It would be a mistake to
give each of them its own way into the ship. So there is one list of things that anybody can ask of
a ship:

```rust
/// Something that a ship can do at once. What takes a hand for longer is a
/// [`Control`](crate::pilot::Control).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Order {
    /// Small thrusters turn the ship, or move it. C++: `Vessel::ToggleAttMode`.
    ChangeThrusterMode,
    /// Small thrusters off, or on again.
    SwitchThrusters,
    /// Connects the rudders with the stick, or not. C++: `Vessel::ToggleADCtrlMode`.
    SwitchRudders,
    /// Opens or closes something.
    Operate(Device, Turn),
    /// Moves a switch on the panel for the payload bay up or down.
    Bay(BaySwitch, bool),
    /// Starts or ends a program. C++: `Vessel::TglNavMode`.
    Autopilot(Program),
    /// Lets the autopilot for the atmosphere hold something, or no longer.
    /// C++: `AAP::ToggleActive`.
    Follow(Goal),
    /// Lets a docked ship go. C++: `Vessel::UndockInteractive`.
    Undock,
    /// Turns a light on or off.
    Light(Lamp),
    /// The lights that others shall see, all together.
    Beacons,
    /// The next search light: none, that for docking, that for landing.
    SearchLight,
    /// Turns a dial to its next position. At the last one it stays.
    Next(Dial),
    /// Turns it to the position before.
    Previous(Dial),
    /// Puts a switch to its position for on or for off.
    Put(Toggle, bool),
    /// Shows a mode of the head-up display.
    HeadUp(Mode),
    /// Turns this display off.
    HeadUpOff,
    /// The next color of the head-up display.
    HeadUpColor,
    /// Confirms that the pilot has seen a warning.
    Silence,
    /// Turns one of the pods, or all, to an angle in degrees.
    /// C++: `ShuttleA::CommandPodAngle`.
    Tilt(Option<usize>, u8),
    /// Arms the clamps for cargo, or makes them safe again.
    Arm,
    /// Lets the load at a hold go, or takes one. C++: `ShuttleA::ToggleGrapple`.
    Clamp(usize),
    /// Changes an offset of the attitude ball by some degrees.
    Shift(Axis, i8),
    /// Sets this offset to zero.
    NoOffset,
    /// Throws away the boosters, the tank, or the load. C++: the key `J` of `Atlantis`.
    Jettison,
    /// Begins the countdown, or gives the shuttle back to its crew.
    Ascent,
    /// Closes the hand of the arm, or opens it. C++: `Atlantis::ToggleGrapple`.
    Grapple,
    /// Takes the load from the hand into the bay, or pushes it out of there.
    /// C++: `Atlantis::ToggleArrest`.
    Arrest,
    /// Folds the arm, or stops it. C++: `Atlantis::center_arm`.
    FoldArm,
    /// Lets somebody leave the shuttle, or come back. C++: `Atlantis::SeparateMMU`.
    Walk,
}

/// A knob with several positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dial {
    /// Small thrusters: off, turning, moving. C++: `RcsModeDial`.
    Thrusters,
    /// The rudders that listen to the stick: none, the elevator, all.
    /// C++: `AerodynSelectorDial`.
    Rudders,
    /// The same in the virtual cockpit, in another order: none, all, the elevator.
    RudderDial,
    /// The search lights: landing, none, docking. C++: `LandDockLightSwitch`.
    SearchLight,
    /// The lamp in the cockpit: red, none, white. C++: `CockpitLightSwitch`.
    Flood,
    /// The frame of the attitude ball, see [`Yardstick::ALL`].
    /// C++: `ShuttleA::SetAttrefMode`.
    Yardstick,
    /// Where its needles lead, see [`Aim::ALL`]. C++: `ShuttleA::SetAttrefTgtMode`.
    Aim,
}

/// A switch that stays where it is put.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Toggle {
    /// That of a light.
    Lamp(Lamp),
    /// That of a valve for air.
    Valve(usize),
    /// That of the light behind the labels in the cockpit. C++: `InstrumentLightSwitch`.
    Labels,
    /// The safety of the clamps. C++: `PayloadArmSwitch`.
    Clamps,
    /// Whether an offset of the attitude ball is for its aim, and not for the ship.
    /// C++: `ShuttleA::SetAttOffsetMode`.
    AimOffset,
    /// Whether the marks beside the ball show how its angles change, and not how the ship
    /// turns. C++: `ShuttleA::SetAtttgtFrameMode`.
    AngleRates,
}

impl Order {
    /// Whether it changes only what the pilot sees. Everything else belongs to whoever flew
    /// a recorded flight. C++: `PANEL_MOUSE_ONREPLAY`.
    fn is_harmless(self) -> bool {
        match self {
            Self::HeadUp(_) | Self::HeadUpOff | Self::HeadUpColor => true,
            Self::Silence | Self::Shift(..) | Self::NoOffset => true,
            Self::Next(dial) | Self::Previous(dial) => {
                matches!(dial, Dial::Flood | Dial::Yardstick | Dial::Aim)
            }
            Self::Put(toggle, _) => matches!(
                toggle,
                Toggle::Labels | Toggle::AimOffset | Toggle::AngleRates
            ),
            _ => false,
        }
    }
}

/// Lets a ship do it. A ship that has no such thing does nothing, and neither does one that
/// follows a recording.
pub fn obey(world: &mut World, ship: Entity, order: Order) {
    if is_playing(world, ship) && !order.is_harmless() {
        return;
    }
    match order {
        Order::ChangeThrusterMode => change(world, ship, SmallThrusters::change),
        Order::SwitchThrusters => change(world, ship, SmallThrusters::switch),
        Order::SwitchRudders => change(world, ship, Rudders::switch),
        Order::Operate(device, turn) => {
            if device == Device::CargoDoors {
                turn_on_motors(world, ship);
            }
            operate(world, ship, device, turn);
        }
        Order::Bay(switch, is_up) => flip(world, ship, switch, is_up),
        Order::Autopilot(program) => {
            change(world, ship, |autopilot: &mut Autopilot| {
                autopilot.toggle(program);
            });
        }
        Order::Follow(goal) => {
            change(world, ship, |pilot: &mut AirPilot| pilot.switch(goal));
        }
        Order::Undock => {
            undock_first(world, ship);
        }
        Order::Light(lamp) => change(world, ship, |lamps: &mut Lamps| {
            lamps.toggle(lamp);
        }),
        Order::Beacons => change(world, ship, Lamps::toggle_beacons),
        Order::SearchLight => change(world, ship, Lamps::next_search_light),
        Order::Next(dial) => turn(world, ship, dial, 1),
        Order::Previous(dial) => turn(world, ship, dial, -1),
        Order::Put(Toggle::Lamp(lamp), is_on) => {
            change(world, ship, |lamps: &mut Lamps| lamps.switch(lamp, is_on));
        }
        Order::Put(Toggle::Valve(number), is_open) => {
            change(world, ship, |life: &mut LifeSupport| {
                if let Some(valve) = life.cabin.valves.get_mut(number) {
                    *valve = is_open;
                }
            });
        }
        Order::Put(Toggle::Labels, is_on) => {
            change(world, ship, |light: &mut CockpitLight| light.labels = is_on);
        }
        Order::Put(Toggle::Clamps, is_on) => {
            change(world, ship, |clamps: &mut Clamps| clamps.is_armed = is_on);
        }
        Order::Put(Toggle::AimOffset, is_on) => {
            change(world, ship, |ball: &mut BallSettings| ball.sets_aim = is_on);
        }
        Order::Put(Toggle::AngleRates, is_on) => {
            change(world, ship, |ball: &mut BallSettings| {
                ball.shows_change = is_on
            });
        }
        Order::Shift(axis, degrees) => {
            change(world, ship, |ball: &mut BallSettings| {
                ball.shift(axis, f64::from(degrees).to_radians());
            })
        }
        Order::NoOffset => change(world, ship, |ball: &mut BallSettings| {
            *ball.offset() = Angles::default();
        }),
        Order::Arm => change(world, ship, |clamps: &mut Clamps| {
            clamps.is_armed = !clamps.is_armed;
        }),
        Order::Clamp(number) => {
            switch_clamp(world, ship, number);
        }
        Order::Tilt(which, degrees) => {
            if let Ok((pods, mut states)) = world
                .entity_mut(ship)
                .get_components_mut::<(&Pods, &mut AnimationStates)>()
            {
                let angle = f64::from(degrees).to_radians();
                pods.turn_to(&mut states, which, angle);
            }
        }
        Order::HeadUpColor => {
            if let Some(mut display) = world.get_resource_mut::<HeadUp>() {
                display.change_color();
            }
        }
        Order::HeadUpOff => {
            if let Some(mut display) = world.get_resource_mut::<HeadUp>() {
                display.is_on = false;
            }
        }
        Order::HeadUp(mode) => {
            if let Some(mut display) = world.get_resource_mut::<HeadUp>() {
                display.is_on = true;
                display.mode = mode;
            }
        }
        Order::Silence => change(world, ship, Dashboard::silence),
        Order::Jettison => jettison(world, ship),
        Order::Ascent => {
            let pilot = world.get::<AscentPilot>(ship);
            if pilot.is_some_and(|pilot| pilot.is_on) {
                disengage(world, ship);
            } else {
                engage(world, ship);
            }
        }
        Order::Grapple => grapple(world, ship),
        Order::Arrest => arrest(world, ship),
        Order::FoldArm => change(world, ship, |arm: &mut Arm| arm.folds = !arm.folds),
        Order::Walk => walk(world, ship),
    }
}

/// Turns a dial by one position, but not beyond its ends.
fn turn(world: &mut World, ship: Entity, dial: Dial, way: isize) {
    /// The neighbor of a position, or the position itself at the end.
    fn after<T: Copy + PartialEq>(positions: &[T], now: T, way: isize) -> T {
        let place = positions.iter().position(|other| *other == now);
        let next = place.and_then(|place| place.checked_add_signed(way));
        next.and_then(|next| positions.get(next).copied())
            .unwrap_or(now)
    }
    match dial {
        Dial::Thrusters => change(world, ship, |mode: &mut SmallThrusters| {
            use SmallThrusters::{Move, Off, Turn};
            *mode = after(&[Off, Turn, Move], *mode, way);
        }),
        Dial::Rudders | Dial::RudderDial => {
            change(world, ship, |rudders: &mut Rudders| {
                let elevator = [true, false, false];
                let positions = match dial {
                    Dial::Rudders => [[false; 3], elevator, [true; 3]],
                    _ => [[false; 3], [true; 3], elevator],
                };
                rudders.listening = after(&positions, rudders.listening, way);
            });
        }
        Dial::SearchLight => change(world, ship, |lamps: &mut Lamps| {
            let positions = [Some(Lamp::Landing), None, Some(Lamp::Docking)];
            let is_on = |lamp: &&Option<Lamp>| {
                lamp.is_some_and(|lamp| lamps.lit.contains(&lamp))
            };
            let now = positions.iter().find(is_on).copied().flatten();
            match after(&positions, now, way) {
                Some(lamp) => lamps.switch(lamp, true),
                None => now.into_iter().for_each(|lamp| lamps.switch(lamp, false)),
            }
        }),
        Dial::Flood => change(world, ship, |light: &mut CockpitLight| {
            let positions = [Some(Flood::Red), None, Some(Flood::White)];
            light.lamp = after(&positions, light.lamp, way);
        }),
        Dial::Yardstick => change(world, ship, |ball: &mut BallSettings| {
            ball.yardstick = after(&Yardstick::ALL, ball.yardstick, way);
        }),
        Dial::Aim => change(world, ship, |ball: &mut BallSettings| {
            ball.aim = after(&Aim::ALL, ball.aim, way);
        }),
    }
}

/// Changes a component of a ship, if it has this one.
fn change<C: Component<Mutability = Mutable>>(
    world: &mut World,
    ship: Entity,
    change: impl FnOnce(&mut C),
) {
    if let Some(mut part) = world.get_mut::<C>(ship) {
        change(&mut part);
    }
}
```

An order does not say who gave it. It cannot fail either. A ship without a landing gear ignores the
order to lower it, and that is what a pilot expects of a key.

## Air to breathe

The DG-S has a cabin of 24 cubic meters for the pilot and four passengers, and an airlock of 4 cubic
meters behind the nose cone. There are three doors, five valves and bottles with fresh air. How fast
does the air flow?

The original's rule is simple. A valve lets $k$ cubic meters per second through, and what drives the
flow is the difference of the pressures. For a room with the volume $V$ that leads into space:

$$
\frac{dp}{dt} = -\frac{k}{V}\thinspace p, \qquad p(t) = p_0\thinspace e^{-kt/V}.
$$

An exponential function again. The original takes one step along the slope in each frame, and stops
where the pressures are equal. If the steps are long, the result depends on their length. We know
the solution, and so we use it. Each passage gets its exact exponential for a tenth of a second, one
after the other, and it does not matter whether a frame lasts a millisecond or a second.

Here somebody goes for a walk in space:

```text
a walk in space
     time       cabin        lock  inner  outer
    0.0 s  100.00 kPa  100.00 kPa   0.00   0.00   somebody sits in the lock, in a suit
   20.0 s  100.00 kPa   36.79 kPa   0.00   0.00   the valve to space is open
   40.0 s  100.00 kPa   13.53 kPa   0.00   0.00   the valve to space is open
   60.0 s  100.00 kPa    4.98 kPa   0.00   0.00   the valve to space is open
  100.0 s  100.00 kPa    0.67 kPa   0.00   0.00   ... almost nothing is left
  110.0 s  100.00 kPa    0.00 kPa   0.00   1.00   the outer door is open
  720.0 s  100.00 kPa    0.00 kPa   0.00   0.00   back, and the outer door is closed
  730.0 s  100.00 kPa   47.00 kPa   0.00   0.00   fresh air from the bottles
  740.0 s  100.00 kPa   88.48 kPa   0.00   0.00   fresh air from the bottles
  750.0 s  100.00 kPa  100.00 kPa   0.00   0.00   fresh air from the bottles
  760.0 s  100.00 kPa  100.00 kPa   1.00   0.00   home
```

The valve lets 0.2 cubic meters per second through, and the lock has 4. So after every 20 seconds,
the pressure is down to $1/e$, 37 percent. After 100 seconds, 0.7 percent is left, and now the outer
door can open without a bang. On the way back the bottles push with four times the pressure that the
cabin has, so this is faster, and the supply stops by itself at 100 kilopascals.

The hatch in the roof is another matter. It has no lock. This is what happens if it opens in space:

```text
the hatch, at the wrong moment
     time       cabin        lock  inner  outer
    0.0 s  100.00 kPa  100.00 kPa   0.00   0.00   
    0.2 s   98.14 kPa  100.00 kPa   0.00   0.00   
    0.4 s   93.94 kPa  100.00 kPa   0.00   0.00   
    0.6 s   87.70 kPa  100.00 kPa   0.00   0.00   
    0.8 s   79.85 kPa  100.00 kPa   0.00   0.00   
    1.0 s   70.91 kPa  100.00 kPa   0.00   0.00   
    1.2 s   61.42 kPa  100.00 kPa   0.00   0.00   
    1.4 s   51.88 kPa  100.00 kPa   0.00   0.00   
```

Half of the air is gone before the hatch is open for a quarter. The first tenths of a second are
slow, because the gap is small. Can this be true? Air cannot leave through a hole faster than sound
permits, and that is about 200 cubic meters per second for each square meter of the hole. The
original lets 100 through an open hatch, so the hatch has half a square meter. That is just enough
for an astronaut, and the numbers are good. Nobody dies in this simulator, though. The passengers
stay in their seats and look at the instruments.

## Breaking

The wings of the glider bear a load of 16 kilopascals from below and 10 from above, and a dynamic
pressure of 300. What happens above that? A simple rule would be that the wing breaks as soon as the
number is too large. But real things do not work like this. A wing that was built for 300
kilopascals does not know the number. It has small faults that nobody has found, and the more one
asks of it, the sooner one of them grows.

So the original rolls dice. From the overload it computes a *rate* $\alpha$, which says how often
something breaks in a second, on average:

```rust
/// What the wings of a ship can bear.
#[derive(Clone, Debug, PartialEq)]
pub struct Strength {
    /// The area that carries the lift, in m².
    pub area: f64,
    /// The largest load on it from below, in pascals. C++: `WINGLOAD_MAX`.
    pub most: f64,
    /// The largest load from above, a negative number. C++: `WINGLOAD_MIN`.
    pub least: f64,
    /// The largest dynamic pressure, in pascals. C++: `DYNP_MAX`.
    pub pressure: f64,
    /// The meshes and groups of the left and the right aileron, which can come off.
    pub ailerons: [Vec<[usize; 2]>; 2],
}

impl Strength {
    /// How many times in a second something would break, on average, at a lift in newtons
    /// and a dynamic pressure in pascals. Zero as long as the ship can bear them.
    /// C++: `DeltaGlider::TestDamage`.
    pub fn danger(&self, lift: f64, pressure: f64) -> f64 {
        let load = lift / self.area;
        let overload = (load - self.most).max(self.least - load);
        let overpressure = pressure - self.pressure;
        (5e-5 * overload).max(1e-5 * overpressure).max(0.0)
    }
}

/// The probability that something happens within so many seconds that happens `rate` times
/// in a second on average: 1 − e^(−rate · seconds).
pub fn chance(rate: f64, seconds: f64) -> f64 {
    -(-rate * seconds).exp_m1()
}
```

```text
too much pressure
    ½ϱv²      per second   whole after 1 s    10 s     60 s   half after
   300 kPa        0.00              100 %   100 %    100 %        never
   305 kPa        0.05               95 %    61 %      5 %       13.9 s
   310 kPa        0.10               90 %    37 %      0 %        6.9 s
   330 kPa        0.30               74 %     5 %      0 %        2.3 s
   360 kPa        0.60               55 %     0 %      0 %        1.2 s
   400 kPa        1.00               37 %     0 %      0 %        0.7 s
```

At 310 kilopascals a wing is safe for some seconds. At 360, half of the ships are broken after 1.2
seconds. This is the law of radioactive decay. Every nucleus of an unstable element has the same
chance to decay in the next second, however old it is, and so after a half-life half of them are
gone.

Why not simply say that a ship breaks with a probability of one percent in each frame? Because then
the danger belongs to the computer and not to the ship. Here are 10,000 gliders that fly for two
seconds at 350 kilopascals, on computers of different speeds:

```rust
for frames in [1, 10, 60, 144] {
    let broken = |risk: f64| {
        let mut dice = Dice(1);
        let breaks = |_: &u32| (0..2 * frames).any(|_| dice.hits(risk));
        (0..10_000).filter(breaks).count()
    };
    let [right, wrong] = [chance(rate, 1.0 / f64::from(frames)), 0.01].map(broken);
    println!("  {frames:>17}{right:>15}{wrong:>21}");
}
```

```text
10,000 gliders for two seconds at 350 kPa: how many are broken
  frames per second   1 − e^(−αΔt)   1 % in every frame
                  1           6438                  200
                 10           6243                 1809
                 60           6281                 6986
                144           6304                 9467
```

With the formula $1 - e^{-\alpha\thinspace \Delta t}$, always about 63 percent are lost. With "one percent",
it is 2 percent on a slow machine and 95 percent on a fast one. Whoever buys a better graphics card
loses more wings. The formula works because probabilities for *staying whole* multiply:
$e^{-\alpha\thinspace \Delta t}$ in each of $n$ frames gives $e^{-\alpha\thinspace  n\thinspace \Delta t}$, and $n\thinspace \Delta t$
is the time.

What breaks is decided by dice, too. Half of the time an aileron falls off, otherwise a wing loses a
part of its lift. Here is a pilot who wants to know it exactly:

```text
a pilot who stays at 10 km with all engines
    time   altitude   Mach      ½ϱv²   left wing   right   ailerons    bank
   0.0 s    10.0 km   3.01    167 kPa       100 %   100 %    yes yes      0°
   5.0 s    10.0 km   3.26    197 kPa       100 %   100 %    yes yes      0°
  10.0 s    10.0 km   3.51    230 kPa       100 %   100 %    yes yes      0°
  15.0 s     9.9 km   3.73    262 kPa       100 %   100 %    yes yes      0°
  20.0 s     9.9 km   3.93    292 kPa       100 %   100 %    yes yes      0°
  25.0 s     9.8 km   4.10    319 kPa       100 %   100 %    yes yes      0°
  26.7 s     9.8 km   4.15    328 kPa       100 %   100 %     no yes      0°
  30.0 s     9.8 km   4.23    343 kPa       100 %   100 %     no yes      0°
  30.6 s     9.8 km   4.25    345 kPa       100 %    66 %     no yes      0°
  35.0 s     9.8 km   4.36    366 kPa       100 %    66 %     no yes      0°
  35.4 s     9.7 km   4.37    368 kPa       100 %    60 %     no yes      0°
  37.4 s     9.7 km   4.41    377 kPa        55 %    60 %     no yes      0°
  38.0 s     9.7 km   4.44    382 kPa        55 %    60 %     no no       0°
  40.0 s     9.7 km   4.53    399 kPa        55 %    60 %     no no       0°
  42.7 s     9.6 km   4.63    420 kPa        27 %    60 %     no no       0°
```

The danger begins after about 21 seconds, and for five more seconds nothing happens. Then the first
aileron goes, and nobody in the cabin would notice, because the autopilot flies straight on. At the
end one wing has a quarter of its lift, the other has 60 percent, and there is no aileron left to
fight the roll. The bank is still zero, but only because the thrusters hold it.

The dice of this program are not real dice. They are a formula that makes numbers which look like
chance, and a flight with the same steps has the same accidents every time. The recorder of Chapter
8 depends on that.

As in the original, damage is off until you ask for it. The option is `--damage`.

## Lights

A ship at night has two kinds of lights. **Beacons** are there to be seen: red at the left wing tip,
green at the right one, white at the tail, two slow red flashes on the hull and two quick white ones
at the tips. Sailors invented the colors. If you see red and green, the ship is coming toward you.
If you see only red, it crosses your way from right to left.

A beacon has a trick that you need for every light in a picture. It is 60 centimeters large. From
ten kilometers away, that is less than a tenth of a pixel, and it would disappear. Real eyes and
cameras see it all the same, because it is so bright that it blinds a larger spot. So it shrinks
more slowly than other things do:

```rust
/// A light that others shall see. C++: `BEACONLIGHTSPEC`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beacon {
    /// The switch that turns it on.
    pub lamp: Lamp,
    /// Where it is, in the axes of the ship.
    pub place: DVec3,
    /// Its color: red, green and blue from 0 to 1.
    pub color: [f64; 3],
    /// Its radius, in meters.
    pub size: f64,
    /// How much of its size is left far away: 0 for a thing that shrinks like any other,
    /// 1 for a light that is always equally large in the picture.
    pub falloff: f64,
    /// When it flashes. Otherwise it is on all the time.
    pub flash: Option<Flash>,
}

/// The rhythm of a flashing light, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flash {
    /// From one flash to the next.
    pub period: f64,
    /// How long it lasts.
    pub duration: f64,
    /// When the first one begins.
    pub offset: f64,
}

impl Beacon {
    /// Whether it shines at a time in seconds, if somebody has turned it on.
    pub fn shines_at(&self, time: f64) -> bool {
        self.flash.is_none_or(|flash| {
            (time + flash.offset).rem_euclid(flash.period) < flash.duration
        })
    }

    /// Its radius in the picture from a distance, both in meters. A bright light far away
    /// looks larger than it is.
    pub fn seen_from(&self, distance: f64) -> f64 {
        /// Up to here it is as large as it is.
        const NEAR: f64 = 30.0;
        self.size * (distance / NEAR).max(1.0).powf(self.falloff)
    }
}
```

The other kind is there to light something: a lamp at the docking port, a search light for docking,
one for the runway, and the fire of the engines. Volume 3, Chapter 16 said that the flames do not
light the ground. Now they do.

![A DG-S on the runway after sunset, with its landing light, the lamp at the docking port and a red light at the wing tip.](../images/screens/ch01-lights.png)

Every surface in a picture asks how much light it gets from the Sun and from the sky. For a lamp it
asks once more. A small buffer on the graphics card holds the 16 nearest lights. For each of them,
the shader computes the distance, the angle at which the light falls onto the surface, and whether
the place is inside the cone. That is the same for the ground, for ships and for buildings, and so
the function exists once and both shaders call it.

How bright is a lamp compared with the Sun? The numbers of the original only say how it becomes
weaker: like $1/(a + b\thinspace d + c\thinspace d^2)$ over the distance $d$. For the landing light this is 1 at two
kilometers and much more at a hundred meters. We say that 1 is the light of a sunny day, and that
nothing gets brighter than that. No real lamp does this. But the camera of our pictures is set for
daylight, and a real landing light would be invisible in them.

## Small systems

The original divides the ship into fifteen *subsystems* for gear, docking, lights, cooling and so
on. Each is an object with its own state, its switches and its part of the scenario file. That is
good design, and an entity component system asks for the same, but the cut goes in another
direction. In the original a subsystem belongs to the Delta-glider. A `Shuttle-A` that wants an
airlock writes one of its own. Here a system belongs to a *kind of part*. The system for cabins
knows cabins and nothing about gliders, and any ship that has a cabin gets it for free.

![The parts of the ship as components. Systems change them, the physics and the picture read them.](../images/ch01-subsystems.svg)

So the ship itself becomes data. When it is built, each entry of its design turns into a component:

```rust
/// Everything in a ship that serves the people in it, or that they can break.
fn furnish(ship: &mut EntityWorldMut, design: &Design) {
    ship.insert(Crew::new(&design.seats));
    match design.transponder {
        Some(channel) => {
            let channel = Channel::new(channel).unwrap_or_default();
            ship.insert(Transponder(channel))
        }
        None => ship.remove::<Transponder>(),
    };
    install(ship, design);
    match &design.strength {
        Some(strength) => ship.insert(Fragile {
            strength: strength.clone(),
            damage: Damage::default(),
            whole: design.airframe.clone(),
        }),
        None => ship.remove::<Fragile>(),
    };
    match &design.cabin {
        Some(rooms) => ship.insert(LifeSupport {
            cabin: Cabin::from(rooms),
            design: rooms.clone(),
        }),
        None => ship.remove::<LifeSupport>(),
    };
    match design.grapple {
        Some(grapple) => ship.insert(Clamps::from(grapple)),
        None => ship.remove::<Clamps>(),
    };
    match &design.parachutes {
        Some(bag) => ship.insert(Canopies::from(bag.clone())),
        None => ship.remove::<Canopies>(),
    };
    ship.insert(Pods(design.pods.clone()));
    cast(ship, design.role);
}
```

The function also removes what is not in the design, because a ship can get a new design while it
flies. And then the systems do their work without knowing each other. This one is responsible for
the ramjets:

```rust
/// A thruster that takes its oxygen from the air.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Breathing {
    /// What it is made of.
    pub engine: Ramjet,
    /// What happens in it.
    pub cycle: Cycle,
}

impl Breathing {
    /// How bright its fire is, from 0 to 1. C++: `ScramSubsystem::scram_intensity`.
    pub fn glow(&self) -> f64 {
        (self.cycle.thrust / self.engine.bright).min(1.0)
    }
}

/// Finds out what the ramjets can do in this air at this speed. After that they are
/// engines like all others. C++: `ScramSubsystem::clbkPostStep`.
pub(crate) fn breathe(
    mut engines: Query<(&mut Breathing, &Throttle, &mut Thruster, &PartOf)>,
    ships: Query<(&Nearby, &Orbits)>,
    bodies: Query<&Envelope>,
) {
    for (mut breathing, throttle, mut thruster, part) in &mut engines {
        let inflow = ships.get(part.0).ok().and_then(|(nearby, orbits)| {
            let around = nearby.0.as_ref()?;
            let Envelope(atmosphere) = bodies.get(orbits.0).ok()?;
            Some(Inflow {
                air: around.air?,
                mach: around.stream.mach,
                gamma: atmosphere.gamma,
                gas_constant: atmosphere.gas_constant,
            })
        });
        let level = (throttle.lever + throttle.held).clamp(0.0, 1.0);
        let cycle = inflow.map(|inflow| breathing.engine.run(&inflow, level));
        let cycle = cycle.unwrap_or_default();
        breathing.cycle = cycle;
        // An engine has its full thrust at the level 1, and this one a part of it.
        let Thruster(engine) = &mut *thruster;
        (engine.thrust, engine.exhaust_speed) = if cycle.thrust > 0.0 {
            (cycle.thrust / level, cycle.thrust / cycle.fuel)
        } else {
            (0.0, 1.0)
        };
    }
}
```

It runs after the throttles have moved and before the engines burn fuel. When it is done, a ramjet
is a thruster like any other, whose full thrust happens to be a different number in each step. The
system that burns fuel, the one that adds up the forces and the one that draws flames did not have
to change.

All parts of the Delta-glider together, with its hull, its wings and its animations, are 945 lines
in `ships/glider.rs`. The rules for ramjets, cabins, lamps and damage are another 790 in
`orbiter-core` and 750 in `orbiter-sim`, tests included, and they will serve the next ships, too.

## In Orbiter

Look into `Src/Vessel/DeltaGlider`. `DeltaGlider.cpp` has the hull and the damage. `ScramSubsys.cpp`
is the ramjet, `PressureSubsys.cpp` the cabin, `LightSubsys.cpp` the lamps, and the two ships differ
in one line of their configuration files, `Scramjet = TRUE`.

> [!NOTE]
> **Different from the original.** Each exhaust flame belongs to its own ramjet. In the original
> both belong to the left one, which nobody sees, since both always have the same thrust. The air in
> the cabin follows the exact solution, so that long steps are as good as short ones. When the left
> aileron breaks, the left one is gone. In the original it is the right one that loses its force.
> Accidents can be repeated. And lamps have a brightness compared with the Sun.

## At work

Four programs belong to this chapter. `ch01_ramjet` prints what the engine does, `ch01_ascent` flies
along the corridor, `ch01_doors` lets the air out and `ch01_breaking` breaks wings.

In the simulator, load a scenario with a Delta-glider and try the new keys. `O` opens the outer door
of the airlock and `Ctrl`+`O` the inner one, `U` the hatch in the roof, `D` the radiator, `Ctrl`+`K`
the doors of the retro engines, and `Alt`+`K` the ladder. `Ctrl`+`L` turns on the beacons, and
`Alt`+`L` goes from one search light to the next. The throttle of the ramjets is `Alt`+`+` and
`Alt`+`-` on the number pad.

Then start with `--damage` and fly low.

## How we know

**The ramjet.** The oracle runs the original's `Scramjet::Thrust` for many speeds, altitudes and
throttles in both flight models. Our thrust and our fuel agree with it to twelve digits.

**The fuel.** A test flies the DG-S 25 kilometers high, once slowly with 100 meters per second and
once with 1.5 kilometers per second. In the first case the lever does nothing. In the second both
engines push equally, and the fuel comes out of their own tank and not out of that of the main
engines.

**The cabin.** The open valve empties the lock like $e^{-t/20}$, and one step of five seconds gives
the same pressure as a thousand small ones. When two ships dock and a lock opens into the empty
tunnel between them, the air of four cubic meters fills six, and the pressure falls to two thirds.

**The dice.** 10,000 ships are a measurement, and measurements scatter. The expected share is
$1-e^{-1} = 63.2\thinspace \%$. The scatter of such a count is
$\sqrt{10{,}000 \cdot 0.632 \cdot 0.368} \approx 48$ ships. The four results between 6243 and 6438
are up to 2.4 times this away, so there is no reason to distrust the formula.

## What it leaves out

- **Heat in the ship.** The original computes 13 temperatures in the hull and in the cabin, and a
  loop of coolant that brings the heat to the radiator. Our radiator opens, but it has nothing to
  do.
- **A hatch in the wind.** In the original, the hatch jams if it opens in dense air, and then the
  wind tears it off.
- **A jet of air** that leaves an open hatch and pushes the ship a little.
- **Heating by the air.** At Mach 7 the nose would glow. The engine is limited by heat here, the
  ship is not.
- **The honest intake.** The ramjets swallow more air than they meet, as described above.
- **People.** The passengers have a mass of 85 kilograms each, and no lungs.

## Summary

- A ramjet lets its own speed compress the air. It needs neither a compressor nor oxygen, but it
  needs at least Mach 2 or 3.
- The faster it is, the hotter the air gets before it burns. That ends every ramjet, and for the
  DG-S the shocks in the intake end it at Mach 7.8.
- Too high there is no thrust, and too low the air breaks the wings. A pilot follows the corridor by
  keeping the dynamic pressure constant.
- On the way to orbit, an engine that breathes saves fuel, but not enough to pay for its own mass.
- Everything that opens is a number between 0 and 1 with a speed. It exists once, and the picture,
  the drag, the air and the engines read it.
- Something that happens with the rate $\alpha$ happens in a step with the probability
  $1-e^{-\alpha\thinspace \Delta t}$. Then the frame rate does not matter.
- A system belongs to a kind of part, not to a ship. The ship is data.

## Exercises

1. At which Mach number does the air behind the intake reach 3200 kelvins, if it had 217 kelvins
   before? And 3500 kelvins, the limit of the easy model? *Hint:* Solve the formula for $T_d/T_0$
   for $M$.
2. A ramjet stands on a runway with its throttle open. Show with the formulas that its thrust is
   zero, however hot the fire is. *Hint:* What is $T_e$ if $M$ is zero?
3. The lock of 4 cubic meters shall be empty down to one kilopascal. How long does it take? What if
   the valve were as large as the door, 1000 cubic meters per second? *Hint:* Solve $p(t)$ for $t$.
4. How long does the DG-S survive at 330 kilopascals with a probability of 90 percent? *Hint:* The
   rate is in the table.
5. Programming: write the honest intake. Give `Inflow` and the area of the intake to a function that
   returns the air in front of it, limit what the engine swallows to that, and print the thrust at
   20 kilometers from Mach 3 to 7. Is it still more than the drag? *Hint:* What the engine swallows
   is proportional to the area of its intake, so a smaller intake does the job. For the drag, look
   for the angle of attack at which the wings carry 25 tonnes.
6. Programming: find a better corridor. How much fuel does the climb need in total with 40, 70 and
   100 kilopascals, and with the handover at Mach 3 instead of 3.5? *Hint:* `Corridor` has only five
   numbers, and `ch01_ascent` shows how to add up the bill.
