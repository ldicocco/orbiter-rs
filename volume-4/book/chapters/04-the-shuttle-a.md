# Chapter 4 · The Shuttle-A

The Shuttle-A is a truck. It has a cabin in front, engines behind, and between them a skeleton that
carries six containers. It was made for places with little gravity and no air, such as the Moon and
Mars. On Earth it can lift itself, and with every engine that it has, its cargo as well.

It is also the first ship in this book whose *mass* is interesting. With fuel and cargo it weighs
sixteen times as much as without. That changes how fast it can become, where it can start, and, if
we want it to, whether it can fly straight at all.

And it is a test for us. The panels and the cockpit of the last two chapters were written for one
ship. Nobody knows what such a format is worth until a second ship uses it.

**In this chapter you will learn:**

- how to let an engine sit on a part that moves
- where a freighter can lift its cargo, and what the cargo costs in space
- what happens if cargo counts where it hangs
- how a parachute lands a container, and how fast
- how a ball shows the attitude of a ship, and why it needs two poles
- what a second ship teaches you about a format that was made for one

![The panel of a Shuttle-A with six containers, twelve kilometers above the sea. The gray ball shows the attitude. Below it are the dials that choose its frame, and to the left of it are the levers of the engines on their drums.](../images/screens/ch04-panel.png)

## Three jobs for one engine

Besides its main and hover engines, the ship has two *pods* on its sides, with 385 kilonewtons each.
They turn by 180 degrees.

![The pods of the Shuttle-A in three positions. The same two engines brake the ship, lift it, or push it forward.](../images/ch04-pods.svg)

At the angle $\varphi$ the force on the ship is

$$
\mathbf{F} = F\thinspace (0,\ \sin\varphi,\ -\cos\varphi),
$$

in Orbiter's axes: the second is up, the third is forward. Nobody has to write this formula into the
program. The pods are drawn, and to draw them, they are an animation: a part of the mesh that turns
around an axis by half a circle, with a state between 0 and 1 (Volume 2, Chapter 6). An engine that
sits on this part only has to go with it:

```rust
impl Engine {
    /// This engine where a moving part of the ship has carried it.
    /// C++: `VESSEL::SetThrusterDir`.
    #[must_use]
    pub fn moved(&self, change: &DAffine3) -> Self {
        Self {
            place: change.transform_point3(self.place),
            direction: change.transform_vector3(self.direction).normalize(),
            ..*self
        }
    }
}
```

`change` is the motion of the part since the mesh file, the same one that moves the triangles. So
the picture and the force cannot disagree. The design of the ship says which engine sits where, and
which of its parts the pilot can turn:

```rust
// Which engine sits on which moving part, and how the pilot turns these parts.
mounts: vec![(4, LEFT_POD), (5, RIGHT_POD)],
pods: [LEFT_POD, RIGHT_POD]
    .map(|animation| Pod {
        animation,
        angle: PI,
        speed: 0.2,
        hand: 0.4,
    })
    .into(),
```

The numbers 4 and 5 are engines, and the pods are animations. In the simulation, a small system
looks for ships whose animations have changed, and turns their engines before these push:

```rust
/// Turns the engines with the parts on which they sit. C++: `ShuttleA::clbkPostStep`.
// DIVERGES: the original turns them at the end of a step, and we before they push.
pub(crate) fn swivel(
    ships: Query<(&Parts, &Shape, &AnimationStates), Changed<AnimationStates>>,
    mut engines: Query<(&Mounted, &mut Swivel, &mut Thruster)>,
) {
    for (parts, shape, states) in &ships {
        if !parts.iter().any(|part| engines.contains(part)) {
            continue;
        }
        let changes = shape.animations.changes(&states.states());
        for part in parts.iter() {
            if let Ok((mounted, mut swivel, mut thruster)) = engines.get_mut(part)
                && let Some(&change) = changes.get(mounted.0)
                && change != swivel.change
            {
                thruster.0 = swivel.moved(change);
            }
        }
    }
}
```

There is nothing about the Shuttle-A in it. Every ship may have an engine on a part that moves.

A pod turns with 0.2 radians per second, which is a little more than 11 degrees. A pilot who hovers
and wants to fly away must know what happens on the way:

```text
the pods turn from "hover" to "ahead"
  after 0.0 s:   90°, 770 kN up and   0 kN ahead
  after 2.6 s:  120°, 667 kN up and 385 kN ahead
  after 5.2 s:  150°, 385 kN up and 667 kN ahead
  after 7.9 s:  180°,   0 kN up and 770 kN ahead
```

After a third of the way, the pods have lost only an eighth of their lift and already push with half
of their force. After that, the lift goes quickly. If the pods carry the ship alone, it falls before
they point ahead. So the pilot begins to turn them early, and lets the hover engines take over the
weight.

The buttons and switches of the panel do not set the angle itself. They set a wish, and the pod
follows. The wish moves twice as fast as the pod, and a small yellow mark on the panel shows where
it is:

```rust
/// The engines of a ship that the pilot can turn.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Pods(pub Vec<Pod>);

impl Pods {
    /// The angles of all pods, in radians.
    pub fn angles(&self, states: &AnimationStates) -> Vec<f64> {
        let state = |pod: &Pod| states.0.get(pod.animation).map(|now| now.state);
        let pods = self.0.iter();
        pods.filter_map(|pod| Some(state(pod)? * pod.angle))
            .collect()
    }

    /// The angles to which they turn, in radians. C++: `ShuttleA::pod_angle_request`.
    pub fn goals(&self, states: &AnimationStates) -> Vec<f64> {
        let goal = |pod: &Pod| states.0.get(pod.animation).map(|now| now.bound());
        let pods = self.0.iter();
        pods.filter_map(|pod| Some(goal(pod)? * pod.angle))
            .collect()
    }

    /// Asks for an angle in radians, of one pod or of all.
    /// C++: `ShuttleA::CommandPodAngle`.
    pub fn turn_to(
        &self,
        states: &mut AnimationStates,
        which: Option<usize>,
        angle: f64,
    ) {
        self.ask(states, which, |_, _| angle);
    }

    /// A hand on the lever: it moves the wanted angle for some seconds, faster than the
    /// pods can follow. C++: `AuxPodCtrl::ProcessMouse2D`.
    pub fn push(
        &self,
        states: &mut AnimationStates,
        which: Option<usize>,
        seconds: f64,
    ) {
        self.ask(states, which, |pod, goal| goal + pod.hand * seconds);
    }

    fn ask(
        &self,
        states: &mut AnimationStates,
        which: Option<usize>,
        wish: impl Fn(&Pod, f64) -> f64,
    ) {
        for (number, pod) in self.0.iter().enumerate() {
            if which.is_none_or(|which| which == number)
                && let Some(progress) = states.0.get_mut(pod.animation)
            {
                let angle = wish(pod, progress.bound() * pod.angle);
                let goal = (angle / pod.angle).clamp(0.0, 1.0);
                progress.send(goal, pod.speed / pod.angle);
            }
        }
    }
}
```

> [!NOTE]
> **Different from the original.** Orbiter turns the engines at the end of a step, after they have
> pushed. Here they turn first. The difference is one step. And the pods have a key in our program:
> `Alt`+`Numpad 0` turns them ahead and `Alt`+`Numpad .` back. In the original, this is possible
> only on the panel.

## How much can it lift?

A ship leaves the ground if its engines push harder than its weight pulls:

$$
F > (m_\text{ship} + m_\text{fuel} + n\thinspace m_\text{container})\thinspace g .
$$

The ship has 87.2 tonnes with full tanks, and each container has 20 more.

![Acceleration of the full Shuttle-A straight up in a vacuum, with zero to six containers of 20 tonnes. It must be larger than gravity.](../images/ch04-lift.svg)

In a vacuum, the figure allows three containers on Earth with the hover engines, and six if the pods
help. But the Earth has air, and air presses against the exhaust. At sea level these engines lose a
tenth of their thrust (Volume 2, Chapter 4). `ch04_freighter` asks our solar system for the gravity
and the pressure at each place:

```rust
let force = |groups: &[Group], pressure| -> f64 {
    let engines = groups.iter().flat_map(|&group| engines(ship, group));
    engines
        .map(|engine| engine.force(1.0, pressure).length())
        .sum()
};
let system = System::read(orbiter, "Sol")?;
for name in [
    "Earth", "Moon", "Mars", "Mercury", "Venus", "Ganymede", "Titan",
] {
    let body = &system.bodies[system.index(name).ok_or("a planet")?];
    let gravity = GRAVITATIONAL_CONSTANT * body.mass / body.radius.powi(2);
    let air = body.atmosphere().map(|air| air.on_the_ground());
    let pressure = air.map_or(0.0, |Air { pressure, .. }| pressure);
    let [alone, all] = [&[Group::Hover][..], &[Group::Hover, Group::Pods]]
        .map(|groups| force(groups, pressure));
    let count = |force: f64| ((force / gravity - full) / load).floor().min(6.0);
```

```text
how many containers it lifts from the ground, with full tanks
             gravity    pressure   hover engines   and pods   with six
  Earth      9.82 m/s²   101.3 kPa            2            6    1.01 g
  Moon       1.62 m/s²     0.0 kPa            6            6    6.72 g
  Mars       3.73 m/s²     0.6 kPa            6            6    2.93 g
  Mercury    3.70 m/s²     0.0 kPa            6            6    2.95 g
  Venus      8.87 m/s²  9200.0 kPa     it stays     it stays    0.00 g
  Ganymede   1.43 m/s²     0.0 kPa            6            6    7.65 g
  Titan      1.36 m/s²   146.0 kPa            6            6    6.98 g
```

With air, two containers are left for the hover engines. With the pods it is still six, and the last
column shows what that means: the engines push with 1.01 times the weight. The ship starts, but
after ten seconds it is not faster than somebody who walks.

Now look at Venus. Gravity is lower than on Earth, and still the ship stays on the ground without
any cargo. The air there has ninety times the pressure of ours. The thrust of an engine in our model
falls in proportion to the pressure, and it reaches zero at eleven times that of the Earth. Real
rocket engines have the same problem: their exhaust has to push the air out of the nozzle first.
Titan is the opposite. Its air is thicker than ours, too, but the moon is small, and six containers
are no problem.

In space, nothing pulls at the ship, and the cargo costs speed instead. The rocket equation needs
only the masses before and after:

```rust
let engine = &ship.thrusters[0].engine;
let fuel = ship.tanks[0].capacity;
let gains = (0..=6).map(|count| {
    let mass = full + load * f64::from(count);
    gain(engine.exhaust_speed, mass, mass - fuel)
});
```

```text
what the same fuel is worth, in km/s
  0: 56.6  1: 36.3  2: 27.3  3: 21.9  4: 18.4  5: 15.9  6: 14.0
```

The first container costs more than a third of the speed, and the last one little. This is how
freight works everywhere: the expensive thing is to go at all.

## Cargo is a number

What does the simulator do when a container is attached? In Volume 2, Chapter 16, a load went where
its carrier went, and the carrier did not notice it. For the original that is the rule, and a ship
that wants to feel its cargo has to add the masses itself. The Shuttle-A does that in its own code,
each time when a container comes or goes.

Here, a design says `feels_loads`, and the simulation does the rest:

```rust
/// Finds out what hangs on a ship.
pub(crate) fn stow(world: &mut World, carrier: Entity) {
    if !world
        .get::<Hull>(carrier)
        .is_some_and(|hull| hull.feels_loads)
    {
        return;
    }
    let member = |&(ship, frame): &(Entity, Frame)| {
        // What hangs on a load is in the list itself.
        let others = world.get::<Cargo>(ship).map_or(0.0, |cargo| cargo.0);
        Some(Member {
            frame,
            mass: world.get::<Mass>(ship)?.0 - others,
            body: world.get::<Rigid>(ship)?.0,
        })
    };
    let loads = with_loads(world, carrier);
    let members: Vec<_> = loads[1..].iter().filter_map(member).collect();
    let cargo = Cargo(members.iter().map(|load| load.mass).sum());
    let is_in_place = world.resource::<CargoInPlace>().0;
    let mut carrier = world.entity_mut(carrier);
    if members.is_empty() {
        carrier.remove::<(Cargo, Stowed)>();
    } else if is_in_place {
        carrier.insert((cargo, Stowed(members)));
    } else {
        carrier.insert(cargo).remove::<Stowed>();
    }
}

/// The same for a ship and for all that carry it, when something has come or gone.
/// C++: `ShuttleA::ComputePayloadMass`.
pub(crate) fn stow_again(world: &mut World, carrier: Entity) {
    let mut next = Some(carrier);
    while let Some(ship) = next {
        stow(world, ship);
        next = Cockpit { world, ship }.carrier_of(ship);
    }
    weigh_all(world);
}

/// Decides whether the places of cargo count, for all ships that carry something.
pub fn put_in_place(world: &mut World, is_in_place: bool) {
    world.insert_resource(CargoInPlace(is_in_place));
    let mut carriers = world.query_filtered::<Entity, With<Cargo>>();
    let carriers: Vec<_> = carriers.iter(world).collect();
    for carrier in carriers {
        stow(world, carrier);
    }
}
```

`Cargo` is a single number, the sum of the masses. It goes into the mass of the ship, and with it
into every acceleration. In the original this number is all there is. Six containers have their
common center far behind the middle of the ship, and the ship flies as if all of them were in its
center.

Is that good enough? We can compute what it hides. The scenario "Shuttle-A Drop" has a ship with six
containers, 12 kilometers above the sea, which hangs on its hover engines. The center of a loaded
ship is the average of the places, and each one counts as much as its mass:

$$
\mathbf{r}_c = \frac{\sum_i m_i \mathbf{r}_i}{\sum_i m_i} .
$$

```rust
// Where the center of the ship and its cargo is, and how the hover engines balance it.
let ship = shuttle_a();
let load = container().empty_mass;
let hook = container().attachments[0].place;
// A container hangs behind the hold, by the way from its hook to its middle.
let places = ship.attachments.iter().map(|hold| hold.place.z - hook.z);
let center = places.map(|place| place * load).sum::<f64>() / mass;
let [front, back] = [2, 3].map(|engine| {
    let engine = &ship.thrusters[engine].engine;
    (engine.place.z - center).abs()
});
let level = back / front;
```

![The Shuttle-A from the side. The center of ship and cargo is behind the center of the ship. The hover engine in front has the longer arm, and has to push with only three quarters of its force.](../images/ch04-balance.svg)

The center is 1.88 meters behind the middle. One hover engine is 13 meters in front of the middle
and the other one 13 meters behind it, and so the front one has the longer arm. With equal forces,
it lifts the nose. How much is that? 1.49 meganewtons on an arm of 1.88 meters are 2.8 meganewton
meters. The small thrusters have 4500 newtons each, on arms of 15 meters, and can give 0.135. The
autopilot has no chance.

So we have two answers to the question of what a container does, and both are in the program.
`CargoInPlace` decides:

```rust
/// The mass of everything that hangs on a ship, in kilograms, if the ship feels it.
/// C++: `ShuttleA::payload_mass`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Cargo(pub f64);

/// Whether the mass of cargo counts where it hangs. The original puts all of it into the
/// center of the ship.
// New: this is a choice of the pilot.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CargoInPlace(pub bool);

/// The same cargo with the places where it hangs, if these count.
#[derive(Component, Clone, Debug, PartialEq)]
pub(crate) struct Stowed(Vec<Member>);

impl Stowed {
    /// The ship and its cargo as one body, about its own center and its own axes. `ship`
    /// has the mass of both, but the inertia of the ship alone.
    pub(crate) fn with(&self, ship: Member) -> Member {
        let cargo: f64 = self.0.iter().map(|load| load.mass).sum();
        let empty = Member {
            mass: ship.mass - cargo,
            frame: Frame::default(),
            ..ship
        };
        let mut members = vec![empty];
        members.extend(&self.0);
        let whole = Composite::new(&members);
        let own = Frame {
            origin: whole.center,
            rotation: whole.principal,
        };
        Member {
            frame: ship.frame * own,
            mass: ship.mass,
            body: whole.body,
        }
    }
}
```

`Composite` is the type that we wrote for docked ships (Volume 2, Chapter 15). It takes members with
their masses, places and inertias, and gives one body with its own center and its own axes. A ship
with its cargo is nothing else.

The example flies the scenario in both ways:

```text
the scenario "Shuttle-A Drop": 194.0 t, six containers
their center is 1.88 m behind that of the ship
the nose, with the cargo in the center of the ship or in its place,
and without air for a front engine at 100 % and at 74.8 %
  seconds   in the center   in its place      100 %     74.8 %
        0           18.3°          18.3°      18.3°      18.3°
        1           18.2°          26.6°      25.9°      18.3°
        2           18.2°          46.4°      48.8°      18.3°
        3           18.1°          78.4°      86.8°      18.3°
        4           17.9°          56.1°      39.5°      18.3°
```

The first column is the original. The ship keeps its nose where it was. In the second column the
containers count where they hang, and between the third and the fourth second its nose goes through
the vertical and over to the back. There is air at 12 kilometers, and the pods are running, so the
third column removes both to be sure. It is the balance and nothing else.

The last column is the interesting one. The arms are 14.9 and 11.1 meters long, and
$11.1/14.9 = 0.748$. With the lever of the front engine at 74.8 percent, the ship hangs still. This
is why each hover engine of the Shuttle-A has its own lever, side by side with the other. In the
original there is no reason to separate them.

> [!NOTE]
> **Different from the original.** The rule of the original is the default, because its scenarios
> need it: "Shuttle-A Drop" begins with both levers at the top. With the option `--cargo-in-place`,
> each container counts where it is, for all ships that feel their loads. We thought about binding
> this to the "easy" flight model, but the two have nothing to do with each other. A pilot can want
> simple wings and honest cargo.

## Clamps

A container is held by a clamp. The panel above the head has a button for each of the six, and a
switch that protects them. Nobody wants to lose 20 tonnes because of a clumsy hand.

```rust
/// The clamps of a ship, and their safety.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Clamps {
    /// How near and how straight a load must be.
    pub grapple: Grapple,
    /// Whether they move at all. C++: `ShuttleA::cargo_arm_status`.
    pub is_armed: bool,
}

impl From<Grapple> for Clamps {
    fn from(grapple: Grapple) -> Self {
        Self {
            grapple,
            is_armed: false,
        }
    }
}

/// Lets the load at a hold go, or takes the nearest one that fits. Returns whether
/// something has happened. C++: `ShuttleA::ToggleGrapple`.
pub fn switch_clamp(world: &mut World, ship: Entity, number: usize) -> bool {
    let cockpit = Cockpit { world, ship };
    let hold = cockpit.holds(ship).nth(number);
    let (Some(hold), Some(clamps)) = (hold, world.get::<Clamps>(ship)) else {
        return false;
    };
    if !clamps.is_armed {
        return false;
    }
    if let Some(load) = cockpit.load_at(hold) {
        return release(world, load, 0.0);
    }
    let Grapple { reach, alignment } = clamps.grapple;
    let Some([ahead, up]) = cockpit.axes_in_space(hold) else {
        return false;
    };
    let is_straight = |hook: &Entity| {
        let axes = cockpit.axes_in_space(*hook);
        axes.is_some_and(|[direction, other]: [DVec3; 2]| {
            direction.dot(ahead) < -alignment && other.dot(up) > alignment
        })
    };
    let hook = cockpit
        .hooks_near(hold, reach)
        .into_iter()
        .find(is_straight);
    hook.is_some_and(|hook| catch(world, hold, hook))
}
```

The same button takes a container and lets it go. To take one, its hook has to be closer than 0.6
meters. It has to look at the clamp, and its upper side has to be up, both within 26 degrees,
because the cosine has to be larger than 0.9. A container that you want to pick up from the ground
is therefore exactly in its place, or it stays on the ground. The buttons show which clamps are
open, and which ones a hand can open at this moment.

What happens to the speed when 20 tonnes are suddenly part of the ship? In the original, the
container gets the velocity of the ship, and the ship does not notice. If cargo counts where it
hangs, we do it properly. Before and after, ship and container have the same momentum and the same
angular momentum:

```rust
/// Hangs a load on a ship. If its place counts, both have the momentum afterwards that
/// they had together. If not, the load gets the velocity of the ship, as in the original.
pub(crate) fn catch(world: &mut World, hold: Entity, hook: Entity) -> bool {
    let cockpit = |ship| Cockpit { world, ship };
    let ship_of = |point| cockpit(point).ship_of(point);
    let (Some(carrier), Some(load)) = (ship_of(hold), ship_of(hook)) else {
        return false;
    };
    let lead = lead_of(world, first_carrier(world, carrier));
    let is_in_place = world.resource::<CargoInPlace>().0;
    let flies = is_in_place && world.get::<Landed>(lead).is_none();
    let together = world.get::<Orbits>(lead).copied().filter(|_| flies);
    let together = together.map(|center| {
        let mut ships = company_of(world, lead);
        ships.push(load);
        (center, Together::new(&motions(world, &ships, center.0)))
    });
    if !attach(world, hold, hook) {
        return false;
    }
    if let Some((center, sum)) = together {
        start(world, lead, center, &sum);
        carry(world, lead);
    }
    true
}
```

`Together` computes these sums, and we know it from the moment when two ships dock.

Letting go is easier. The container keeps the velocity of the place where it hung. If the ship
turns, this is not the velocity of the ship's center, and the container flies off like a stone out
of a sling.

> [!NOTE]
> **Different from the original.** Orbiter takes the first hook that is near enough, in the order in
> which the scenario names the ships. We take the nearest one. Its container also gets the velocity
> of the ship's center, whether the ship turns or not.

## Down by parachute

"Shortly after re-entry, ready to drop the cargo and return to LEO." This is the description of the
scenario, and its idea is a good one: a truck that does not have to land. It brakes until it is slow
enough, drops its containers, and goes back to orbit with much less mass.

A container has two parachutes. It decides by itself when to open them:

```rust
/// What the bag feels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surroundings {
    /// Whether the load still hangs on a ship.
    pub is_held: bool,
    /// The dynamic pressure of the air, in pascals.
    pub pressure: f64,
    /// The height above the mean radius, in meters.
    pub altitude: f64,
    /// Whether the load touches the ground.
    pub touches: bool,
}

/// A load with parachutes on its way down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Descent {
    /// Where on its way it is.
    pub stage: Stage,
    /// For how many seconds it has been alone. C++: `timer`.
    pub alone: f64,
}

impl Descent {
    /// The same after a step of some seconds. C++: `ShuttleA_PL::clbkPostStep`.
    #[must_use]
    pub fn after(self, around: &Surroundings, seconds: f64) -> Self {
        /// The ship has to be far enough away first. C++: `DROGUE_DEPLOY_DELAY`.
        const PATIENCE: f64 = 8.0;
        let Self { stage, alone } = self;
        let Surroundings {
            is_held,
            pressure,
            altitude,
            touches,
        } = *around;
        let next = |is_time, next| if is_time { next } else { stage };
        match stage {
            Stage::Folded => {
                let alone = if is_held { 0.0 } else { alone + seconds };
                let is_fast = pressure > 50e3 || (pressure > 1e3 && altitude < 5e3);
                Self {
                    stage: next(alone >= PATIENCE && is_fast, Stage::Small),
                    alone,
                }
            }
            Stage::Small => Self {
                stage: next(altitude < 3e3, Stage::Large),
                alone,
            },
            Stage::Large => Self {
                stage: next(touches, Stage::Down),
                alone,
            },
            Stage::Down => self,
        }
    }
}
```

For eight seconds, nothing happens, so that the lines cannot get into the engines of the ship. Then
the bag waits for the air. The small parachute opens when the dynamic pressure is above 50
kilopascals, and below an altitude of 5 kilometers already above 1. It does not carry much, but it
stops the box from tumbling. Below 3 kilometers the large one opens. When the container touches the
ground, both are gone.

For the physics, a parachute is a wing with much drag and no lift. For the picture, it is a second
mesh. The first container of the scenario falls like this:

```text
  seconds   altitude   sinks with   ½ϱv²        parachute
      0.0   12.25 km     19.2 m/s   54.6 kPa   in the bag
      8.0   11.79 km     96.6 m/s   60.2 kPa   the small one
     60.0    3.26 km    199.2 m/s   18.2 kPa   the small one
     61.3    3.00 km    197.3 m/s   18.2 kPa   the large one
     95.5    0.00 km     71.6 m/s    3.1 kPa   gone
it arrives with 72.5 m/s, and weight and drag are equal at 71.6
```

![A container on its large parachute, above the runway of Cape Canaveral.](../images/screens/ch04-parachute.png)

On the large parachute, drag and weight are soon in balance. From $mg = \tfrac12\varrho v^2 c_D A$
follows

$$
v = \sqrt{\frac{2mg}{\varrho\thinspace c_D A}} .
$$

The product $c_D A$ is 62.5 square meters here, and at sea level this gives 71.6 meters per second.
The container arrives with 72.5, because it always lags a little behind: the air becomes denser on
the way down, and the speed that belongs to it lower.

72 meters per second are 260 kilometers per hour, and nothing in the container survives that. Look
at the picture: two canopies carry the box, and they are much larger than 62.5 square meters. The
mesh and the number in the code do not fit together. We keep both, because they are those of the
original, and Exercise 3 asks how large the parachute would have to be.

## A ball for the attitude

The Delta-glider has an artificial horizon. It is made for an airplane, and it answers one question:
where is down? In space there are other questions. Does the nose point along the orbit? Am I aligned
with the station? For these, the Shuttle-A has a ball, like the Apollo capsules and the real Space
Shuttle.

The ball carries a grid of all directions. It does not turn with the ship. The ship turns around it,
and what the pilot sees in the middle of the ball is the direction of the nose. The first question
is: a direction measured against what? The pilot chooses with a dial.

```rust
/// The frame against which an attitude is measured. C++: `AttitudeReference::mode`,
/// `navid`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Yardstick {
    /// The plane in which the Earth goes around the Sun.
    #[default]
    Ecliptic,
    /// The equator of the planet.
    Equator,
    /// The velocity of the ship around the planet, and the plane of its orbit.
    Orbit,
    /// North, and the ground below the ship.
    Horizon,
    /// The station that this receiver hears.
    Receiver(usize),
}

/// The direction to which two needles lead the pilot. C++: `AttitudeReference::tgtmode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aim {
    /// None.
    #[default]
    Nothing,
    /// The zero of the frame, or what the pilot has set.
    Fixed,
    /// Where the station is.
    Station,
    /// The velocity of the ship as somebody at the station sees it.
    Velocity,
}
```

Each of these frames is three perpendicular directions: right, up and ahead. For most of them we
know only one direction exactly and a second one roughly. The nose of the frame "orbit" is the
velocity. Its upper side is "away from the planet", but on an ellipse this is not perpendicular to
the velocity. Two cross products repair that:

```rust
/// The axes of a frame in space, for the direction that counts as ahead and for the one
/// that counts as up. The columns are right, up and ahead, like those of a ship.
/// C++: `AttitudeReference::GetFrameRotMatrix`.
pub fn axes(ahead: DVec3, up: DVec3) -> DMat3 {
    DMat3::from_cols(up.cross(ahead), up, ahead)
}

/// Ahead is where the ship flies, and up is away from the planet, as far as it goes.
pub fn along_the_orbit(position: DVec3, velocity: DVec3) -> DMat3 {
    let ahead = velocity.normalize_or(DVec3::X);
    let normal = ahead.cross(position);
    axes(ahead, normal.cross(ahead).normalize_or(DVec3::Y))
}

/// Up is away from the planet, and ahead is another direction, as far as it is level. For
/// north, this is the axis of the planet.
pub fn level(position: DVec3, toward: DVec3) -> DMat3 {
    let up = position.normalize_or(DVec3::Y);
    let ahead = up.cross(toward).cross(up).normalize_or(DVec3::X);
    axes(ahead, up)
}
```

If the frame is a matrix $\mathbf{R}$ and the ship another one, $\mathbf{S}$, then
$\mathbf{R}^{-1}\mathbf{S}$ is the ship as seen from the frame. Out of these nine numbers we take
three angles, and with the angles we turn the ball:

```rust
/// A ball with a picture of all directions. It floats in the panel, and does not turn with
/// the ship: the ship turns around it. C++: `ADIBall`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ball {
    /// How the ship lies.
    pub angles: Angles,
    /// Where the poles are.
    pub layout: Layout,
}

impl Ball {
    /// Where the places of the ball are, seen by the pilot: to the right, up, and toward
    /// the pilot. In its own axes, the upright ball has its poles on the second axis.
    pub fn turned(&self) -> DMat3 {
        let Angles { roll, pitch, yaw } = self.angles;
        let [(sr, cr), (sp, cp), (sy, cy)] = [roll, pitch, yaw].map(f64::sin_cos);
        let rows = match self.layout {
            Layout::Upright => [
                [cr * cy - sr * sp * sy, sr * cp, -cr * sy - sr * sp * cy],
                [-sr * cy - cr * sp * sy, cr * cp, sr * sy - cr * sp * cy],
                [cp * sy, sp, cp * cy],
            ],
            Layout::Lying => [
                [-sr * cp + cr * sy * sp, cr * cy, -sr * sp - cr * sy * cp],
                [-cr * cp - sr * sy * sp, -sr * cy, -cr * sp + sr * sy * cp],
                [-cy * sp, sy, cy * cp],
            ],
        };
        DMat3::from_cols_array_2d(&rows).transpose()
    }

    /// The place of a direction on the ball, in its own axes.
    pub fn place(layout: Layout, Angles { pitch, yaw, .. }: Angles) -> DVec3 {
        let [(sp, cp), (sy, cy)] = [pitch, yaw].map(f64::sin_cos);
        match layout {
            Layout::Upright => DVec3::new(sy * cp, sp, cy * cp),
            Layout::Lying => DVec3::new(-sp * cy, sy, cp * cy),
        }
    }

    /// Where on the ball the pilot sees a direction, as parts of its radius to the right
    /// and up, and whether it is on the side that can be seen.
    pub fn sees(&self, aim: Angles) -> (DVec2, bool) {
        let place = self.turned() * Self::place(self.layout, aim);
        (place.truncate(), place.z >= 0.0)
    }
}
```

Why the detour? The product of the two matrices would be enough to turn the ball. But the pilot
reads the angles as numbers, can add something to each of them, and sees how fast they change. They
have to exist anyway.

Angles have a weakness. On a globe, longitude means nothing at the poles, and near them it changes
wildly when you walk a few steps. A ball has the same two places. With poles above and below, a ship
whose nose goes through the zenith sees its yaw jump by 180 degrees. So there is a second layout,
with the poles at the sides. A ship that turns over its nose, from flying forward to flying
backward, never comes near them. But a ship that turns to the side does. No layout is without poles.
What one can choose is where to have them.

Two red needles lead to a goal: a direction of the frame, a station, or the velocity relative to the
station. They show where the goal would be on the glass if the ball were a window. Fly the needles
into the middle, and the nose points to it. The ball itself takes its time. It turns by at most 3
radians per second, because the one in the original does, and because a ball that jumps cannot be
read.

> [!NOTE]
> **Different from the original.** The marks at the edge of the ball can show how fast the three
> angles change. In Orbiter they jump to the end when a ship passes north, because 359 and 1 are far
> apart as numbers. Ours take the shorter way around. And for the frame "NAV", runways count as
> stations here, too.

## The second ship

Now to the test. The panel of the Delta-glider was a table of elements, and each of them had two
lists: what it shows, and what a hand does there. Can the same types describe a panel that somebody
else has designed?

Here is the part for the angles of the pods, with two needles, three buttons with lamps, and two
switches:

```rust
/// The angles of the engines that turn: two needles, three buttons, two switches.
/// C++: `AuxPodCtrl`.
fn pods(bench: &mut Workbench) -> Vec<Element> {
    let mut elements = Vec::new();
    // To the left is retro, down is hover, to the right is ahead.
    for (pod, x) in [(0, 417.0), (1, 481.0)] {
        let middle = dvec2(x, 282.0);
        let needle = on_its_side(strip(middle, PI, [4.0, 28.0], 1.7));
        let needle = bench.square(DIALS, needle, [2007.5, 939.5, 2012.5, 909.5]);
        let wish = on_its_side(strip(middle, PI, [26.0, 32.0], 5.0));
        let wish = bench.square(DIALS, wish, [2006.5, 932.5, 1992.5, 939.5]);
        let tilt = Reading::Engine(Lever::Tilt(None), pod);
        let element = Element::default()
            .showing(DIALS, needle, tilt, turn(middle, -PI, 0.0))
            .showing(DIALS, wish, Reading::Wish(pod), turn(middle, -PI, 0.0));
        elements.push(element);
    }
    for (degrees, x) in [(0, 390.0), (90, 413.0), (180, 436.0)] {
        let area = Area::flat([x, 348.0, x + 17.0, 364.0]);
        let order = Act::Order(Order::Tilt(None, degrees));
        // The lamp below shows a transparent pixel of the picture until it is lit.
        let lamp = Area::flat([x + 4.0, 369.0, x + 13.0, 371.0]);
        let lamp = bench.square(DIALS, lamp, [2002.0, 976.0, 2002.0, 976.0]);
        let light = large(0.0, [[-1452.0, -258.0], [0.0, 0.0]]);
        let button = Element::touched([(area, order)]);
        elements.push(button.showing(DIALS, lamp, Reading::Turning(degrees), light));
    }
    // A hand between the two switches takes both.
    let levers = [0, 1].map(|pod| Lever::Tilt(Some(pod)));
    let areas = [[467.0, 342.0, 497.0, 370.0], [476.0, 342.0, 506.0, 370.0]];
    let touch = areas.into_iter().zip(levers).flat_map(|(area, lever)| {
        let holds = [Control::Raise(lever), Control::Lower(lever)];
        halves(area, holds.map(Act::Hold))
    });
    let mut switches = Element::touched(touch.collect::<Vec<_>>());
    for (x, lever) in [466.0, 486.0].into_iter().zip(levers) {
        switches = flip(bench, switches, [x, 341.0], (Reading::Push(lever), FLIPS));
    }
    elements.push(switches);
    elements
}
```

It reads like the table of Chapter 2, and nothing in the code that draws or in the hand had to know
about pods. That is the good news. The rest of the test is a list of what was missing:

| The Shuttle-A has | The format needed |
|---|---|
| a panel without a mesh file | a mesh made in code, `Form::Made` |
| levers on drums that stick out of the panel | `Change::Drum` |
| other tapes, and a ball | `Face::Strip`, `Face::Globe` |
| switches that show a setting and not a device | `Reading::On` |
| buttons that count faster and faster while you hold them | `Act::Repeat` |
| pictures with 16 bits for a pixel | another way to read a file |
| areas and dark letters on a glass | another way to paint |

Seven gaps are not a small number. The format was made for one ship. But look at which kind they
are. Each one is a new variant of an enum or a new function. In the tables of the Delta-glider, only
two places changed: its meshes now say that they come from a file, and its lamps are optional,
because the Shuttle-A has none. The compiler showed every `match` that had to learn something new.
That is what we can expect of a good format: not that it is complete, but that it grows at its
edges.

The first row is the strangest. The original builds this panel in C++: it reserves an array of
corners, and every instrument writes its own into it. We do the same with a small tool:

```rust
/// A mesh on which somebody works. Its groups are drawn in the order in which they were
/// begun.
#[derive(Debug, Default)]
pub(super) struct Workbench {
    pictures: Vec<Picture>,
    groups: Vec<MeshGroup>,
}

/// A picture for a mesh, and its width and height in pixels.
pub(super) type Picture = (&'static str, DVec2);

impl Workbench {
    pub fn new(pictures: impl Into<Vec<Picture>>) -> Self {
        Self {
            pictures: pictures.into(),
            groups: Vec::new(),
        }
    }

    /// Begins a group that shows pieces of a picture. Returns its number.
    pub fn begin(&mut self, picture: usize) -> usize {
        self.groups.push(MeshGroup {
            texture: Some(picture),
            ..MeshGroup::default()
        });
        self.groups.len() - 1
    }

    /// Adds corners to a group, each with its place on the panel and on the picture, in
    /// pixels, and the triangles between them. Returns the numbers of the corners.
    /// C++: `PanelElement::AddGeometry`.
    pub fn add(
        &mut self,
        group: usize,
        corners: impl IntoIterator<Item = (DVec3, DVec2)>,
        triangles: &[[u16; 3]],
    ) -> Range<usize> {
        let group = &mut self.groups[group];
        let picture = group
            .texture
            .map_or(DVec2::ONE, |number| self.pictures[number].1);
        let first = group.corners.len();
        let corners = corners.into_iter().map(|(place, piece)| Corner {
            place,
            picture: piece / picture,
            ..Corner::default()
        });
        group.corners.extend(corners);
        let shift = u16::try_from(first).expect("a panel is small");
        let shifted = triangles.iter().map(|triangle| triangle.map(|n| n + shift));
        group.triangles.extend(shifted);
        first..group.corners.len()
    }

    /// Adds a rectangle that shows a piece of the picture, given by its left, upper, right
    /// and lower edge in pixels.
    pub fn square(
        &mut self,
        group: usize,
        area: Area,
        [left, top, right, bottom]: [f64; 4],
    ) -> Range<usize> {
        let ends = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
        let corners = ends.map(|[x, y]| {
            let place = area.corner + x * area.right + y * area.down;
            let piece = [left + x * (right - left), top + y * (bottom - top)];
            (place, piece.into())
        });
        self.add(group, corners, &SQUARE)
    }

    /// The finished mesh.
    pub fn finish(self) -> Form {
        let names = self.pictures.into_iter();
        Form::Made(Arc::new(Model {
            groups: self.groups,
            textures: names.map(|(name, _)| Some(name.to_owned())).collect(),
            ..Model::default()
        }))
    }
}

/// The triangles of a rectangle.
pub(super) const SQUARE: [[u16; 3]; 2] = [[0, 1, 2], [3, 2, 1]];
```

An instrument puts its corners on the bench and gets back their numbers, and with these it can say
later which corners are to move. The Delta-glider has the numbers in its table, because somebody
wrote them into a file. Here nobody ever sees them.

The levers are little sculptures. The original draws a handle with ten triangles on a drum that
turns behind the panel, and computes where an eye two thousand pixels in front of it would see each
corner. For an eye at $\mathbf{e}$ and a corner at $\mathbf{p}$, the point on the panel, where
$z = 0$, is

$$
\mathbf{e} + \frac{e_z}{e_z - p_z}\thinspace (\mathbf{p} - \mathbf{e}).
$$

This is the whole of perspective in one line, and it is the same division that a graphics card does
for every corner of every ship.

## The cockpit

The virtual cockpit is in the mesh of the ship. It has one seat and a narrow window, and its panels
hang around the pilot: the displays in front, the clamps and doors above the head.

![The virtual cockpit of the Shuttle-A. The instruments between the displays are sheets that the program paints. In the row above the left display, the button HLEVEL is lit.](../images/screens/ch04-cockpit.png)

There is no ball here, and there are no tapes. This cockpit uses an older technique than the panel,
and its instruments work in another way. In the original, they are pictures. When something changes,
a function copies pieces of one bitmap into another one: a needle, a digit, a lit button. For us,
each of them is a sheet, as the texts of Chapter 2 are, and a sheet is a sketch of lines, letters
and areas:

```rust
/// Everything that the original paints on pictures of the mesh.
fn sheets() -> Vec<Sheet> {
    // A sheet with the unit of a picture, which is so large.
    let sheet = |group, picture: [f64; 2], piece: [f64; 4], text| {
        let [left, top, width, height] = piece;
        let edges = [left, top, left + width, top + height];
        let sides = [picture, picture].as_flattened().to_vec();
        Sheet {
            spot: Spot::On {
                group,
                first: 0,
                piece: std::array::from_fn(|edge| edges[edge] / sides[edge]),
            },
            size: dvec2(width, height),
            text,
        }
    };
    const LARGE: [f64; 2] = [256.0; 2];
    let labels = Side::BOTH.into_iter().zip(KNOBS).zip([0.0, 82.0]);
    let labels = labels.flat_map(|((display, groups), left)| {
        (0..12).map(move |button| {
            let [side, row] = [button / 6, button % 6];
            let corner = [left + 41.0 * side as f64 + 8.0, 8.5 + 38.0 * row as f64];
            let piece = [corner[0], corner[1], 25.0, 18.0];
            sheet(groups[side], LARGE, piece, Text::Label(display, button))
        })
    });
    const DOOR: [&str; 3] = ["CLOSED", "OPEN", "ACTIVE"];
    // DIVERGES: in the original, legs that are down are "closed".
    const LEGS: [&str; 3] = ["UP", "DOWN", "ACTIVE"];
    let words = [
        (37, Reading::Stage(Device::NoseCone), DOOR),
        (38, Reading::Stage(Device::OuterLock), DOOR),
        (50, Reading::Stage(Device::Gear), LEGS),
        (55, Reading::On(Toggle::Clamps), DOOR),
    ];
    let words = words.into_iter().zip((0..).map(f64::from));
    // The pixels of two pictures are higher than wide.
    let words = words.map(|((group, reading, words), row)| {
        let piece = [0.0, 8.0 * row, 34.0, 8.0];
        let text = Text::State(reading, words);
        Sheet {
            size: WINDOW,
            ..sheet(group, [64.0, 32.0], piece, text)
        }
    });
    let lit = [0.0, 0.0, 262.0, 32.0];
    let lit = Sheet {
        size: dvec2(262.0, 32.0 * STRETCH),
        ..sheet(LIT, [512.0, 32.0], lit, Text::Programs)
    };
    let others = [
        sheet(GAUGES, LARGE, [0.0, 0.0, 131.0, 199.0], Text::Gauges),
        sheet(TILTS, [256.0, 64.0], [0.0, 0.0, 150.0, 51.0], Text::Tilts),
        lit,
        sheet(PIPES, LARGE, [118.0, 19.0, 136.0, 224.0], Text::Propellant),
        sheet(HOLDS, [128.0, 256.0], [0.0, 0.0, 84.0, 155.0], Text::Holds),
    ];
    labels.chain(words).chain(others).collect()
}
```

The `piece` says which part of the picture of the mesh the sheet covers, in the pixels of the
original.

> [!NOTE]
> **Different from the original.** The mesh has a switch for the inner door of the airlock, but the
> code of the original has forgotten to connect it. Ours works. Around the displays, a hand has to
> be where the picture shows the button; in the original, the lower half of the last button does
> nothing. The window for the legs says UP and DOWN, where the original writes CLOSED for legs that
> are down. On the flat panel, the buttons beside the right display listen on their whole width, and
> a dial has a left side that turns it back and a right side that turns it on. The window for the
> propellant shows the $\Delta v$ of the rocket equation. The original multiplies the share of the
> fuel by the speed of the exhaust, and says beside it "fix this".

## In Orbiter

The ship is in `Src/Vessel/ShuttleA`. `ShuttleA.cpp` has the flight model, the cargo and the virtual
cockpit, and each instrument of the flat panel has a file of its own. The container is a vessel of
its own in `ShuttleA_PL`. The models of the ship and of the Delta-glider were made by Roger "Frying
Tiger" Long, and the cockpit by Radu Poenaru. Next to the amount of fuel, the code has the remark
"oau !?", which tells you that the numbers of a ship are sometimes a matter of taste.

Our ship is `orbiter-core/src/ships/shuttle_a.rs`. The ball is `ball.rs`, the parachutes are
`parachute.rs`, both in the same crate. `orbiter-sim` has `pods.rs`, `cargo.rs` and `parachutes.rs`,
and in `panels/` the files `shuttle_a.rs`, `workbench.rs` and `ball.rs`.

> [!NOTE]
> **Different from the original.** Our ship stands on all four ends of its skids. The original lets
> every ship stand on its first three points, and leans the Shuttle-A until something wakes it. Its
> first three skids have friction to the side only, and slide ahead as if on ice; ours have friction
> in all directions. The flames of the thrusters that bank the ship point the other way, to where
> their gas goes.

## At work

Start "Shuttle-A/Shuttle-A Drop", press `F8` until you see the panel, and `Ctrl` with the arrow up
for the panel above the head. Turn the switch from SAFE to ARM, and press the buttons of the
containers. `F3` takes you to one of them, and `F1` outside. The keys do the same: `Alt`+`C` for the
safety, and `Alt` with `1` to `6` for the clamps.

Then try the same with honest cargo:

```sh
cargo run --release -- --scenario "Shuttle-A/Shuttle-A Drop" --cargo-in-place
```

You have about two seconds. Pull the lever of the front hover engine down by a quarter of its way,
and drop the containers in pairs, one on the right and one on the left. Begin with the two at the
back. The other four balance each other, and both levers can be at the same height again.

"Shuttle-A/Shuttle-A Launch" has a ship at Habana with six containers. Its description says that you
should just about be able to reach a low orbit before you run out of fuel. The pods have to lift at
first and push later. Now you know when to turn them.

## How we know

**The ship.** The oracle runs the original's own functions for the drag of the hull and of the
parachutes, for the directions of the pods, and for the decision when to open a parachute. Ours
agree, most of them to the last digits.

**The ball.** The oracle has 16 attitudes, in four frames and both layouts, and the test compares
the angles and the places of the needles on the glass. A second test does not need the original.
Wherever a ship points, the place of the ball that belongs to this direction has to be in front of
the pilot, and the ball may be turned but never mirrored:

```rust
/// Wherever the ship points, that place of the ball is in front of the pilot.
#[test]
fn the_ball_shows_where_the_nose_points() {
    let frame = axes(DVec3::X, DVec3::Y);
    for ship in ships() {
        for layout in [Layout::Upright, Layout::Lying] {
            let angles = layout.angles(frame, ship);
            let ball = Ball { angles, layout };
            let (place, is_seen) = ball.sees(angles);
            assert!(place.length() < 1e-9 && is_seen, "{layout:?} {place}");
            // The ball is only turned, and not deformed or mirrored.
            let turned = ball.turned();
            assert!((turned.determinant() - 1.0).abs() < 1e-12);
        }
    }
}

/// A direction that is above and to the right of the nose appears there on the ball.
#[test]
fn the_needles_lead_to_the_goal() {
    for ship in ships() {
        let goal = ship * DVec3::new(0.2, 0.1, 0.9).normalize();
        for layout in [Layout::Upright, Layout::Lying] {
            let angles = layout.angles(DMat3::IDENTITY, ship);
            let ball = Ball { angles, layout };
            let (place, is_seen) = ball.sees(layout.toward(goal));
            let expected = DVec3::new(0.2, 0.1, 0.9).normalize().truncate();
            assert!(is_seen);
            assert!((place - expected).length() < 1e-9, "{layout:?} {place}");
        }
    }
}
```

**The cargo.** A ship with three containers loses one, and has 20 tonnes less. A single container on
the left turns the ship to the left when the main engines burn. And a container that is caught while
it moves and turns leaves the sum of all momenta as it was.

**The hand.** The buttons for the ball count faster and faster. A test holds one and measures the
pauses:

```rust
#[test]
fn a_held_button_counts_faster_and_faster() {
    let (mut app, ship, panels) = ship_of(&shuttle_a());
    let console = &panels[0].console;
    let pitch = |app: &App| {
        let settings = app.world().get::<BallSettings>(ship).expect("a ball");
        settings.offsets.map(|offset| offset.pitch.to_degrees())
    };
    let up = at(816.0, 348.0);
    assert!(touch(app.world_mut(), ship, console, up));
    let mut seconds: f64 = 0.0;
    let mut times = vec![0.0];
    while times.len() < 8 {
        hold(app.world_mut(), ship, up, 0.001);
        seconds += 0.001;
        if pitch(&app)[0] > times.len() as f64 + 0.5 {
            times.push(seconds);
        }
    }
    let pauses: Vec<_> = times.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert!((pauses[0] - 0.27).abs() < 0.0015, "{pauses:?}");
    for pair in pauses.windows(2) {
        assert!((pair[1] / pair[0] - 0.9).abs() < 0.01, "{pauses:?}");
    }
    release(app.world_mut(), ship);
    hold(app.world_mut(), ship, up, 10.0);
    let [first, second] = pitch(&app);
    assert!((first - 8.0).abs() < 1e-9 && second == 0.0, "{first}");

    // Down is for the aim, and the button beside brings only that back to zero.
    assert!(click(&mut app, ship, &panels[0], 751.0, 364.0));
    assert!(click(&mut app, ship, &panels[0], 816.0, 364.0));
    assert!((pitch(&app)[1] - 359.0).abs() < 1e-9);
    assert!(click(&mut app, ship, &panels[0], 773.0, 350.0));
    assert_eq!(pitch(&app)[1], 0.0);
    assert!(pitch(&app)[0] > 7.9);
}
```

Another test sits in the cockpit, looks at each switch, and makes sure that no other one is in front
of it and that an arm is long enough. It also knows what is on the flat panel and not in the
cockpit, so that nothing can get lost without somebody noticing.

## What it leaves out

- **Other cargo.** A container has 20 tonnes, whatever is in it. A scenario cannot say anything
  else, and neither can the original.
- **The inertia of cargo that is only a number.** It grows in proportion to the mass, as if the
  cargo were spread over the whole ship like its steel. With honest cargo, a full ship with six
  containers is by a third easier to turn over its nose.
- **A landing that the cargo survives.**
- **An autopilot that knows its cargo.** With honest containers, a program could set both levers of
  the hover engines, and Exercise 4 has all that it needs. With Chapter 11, you can write it as a
  script.
- **The layout of the ball on the panel.** There is no switch for it, in the original either. A
  scenario can choose it.

## Summary

- An engine can sit on a part that moves. The motion that turns the triangles turns the force, too.
- A ship can start if its thrust is larger than its weight. In air, the thrust falls with the
  pressure; on Venus, these engines give nothing.
- In space, cargo costs $\Delta v$. The first container costs the most.
- In the original, cargo is a number that is added to the mass. If it counts where it hangs, the
  center of mass moves, and equal engines turn the ship over. The lever of the front one has to be
  at 75 percent.
- Drag and weight in balance give the speed on a parachute. It falls with the square root of the
  area.
- Three angles always have two poles, where one of them means nothing. A second layout moves the
  poles somewhere else.
- A format proves itself with the second user. Seven things were missing, and they changed the first
  tables in two places only.

## Exercises

1. On Earth, the hover engines alone cannot lift six containers and a full tank. With how much fuel
   in the main tank could they? For how many seconds would it last? *Hint:* The 2.7 tonnes in the
   tank of the small thrusters stay. At sea level the engines have 1355 kilonewtons, and they burn
   $F/v$ with their force and their speed of exhaust in a vacuum, 1490 kN and 33 km/s.
2. A full Shuttle-A without cargo hovers above the Moon on its pods, at full power. At which angle
   do they carry exactly its weight, and how fast does the ship accelerate ahead? *Hint:*
   $F\sin\varphi = mg$, and there are two such angles.
3. How large would $c_D A$ have to be for a landing with 5 m/s? A real parachute has a drag
   coefficient of about 1.5; how wide would it be? How fast would the container be on the two
   canopies of the picture, which are 25 m wide? And how fast is it on Mars, where the air has
   0.0200 kg/m³? *Hint:* The area grows with $1/v^2$.
4. Programming: there are 64 ways to load the six clamps of a full ship. With how many of them can
   the small thrusters keep the ship level while both hover levers are at the top? With how many, if
   each hover engine has its own lever? *Hint:* The number of a way, written in binary, says which
   clamps are loaded. Two thrusters with 4500 N on arms of 15 m control the pitch, and two on arms
   of 6 m the bank.
5. The nose of a ship points 85° up. It moves to the side by 1°. How much does the yaw change with
   the poles above and below, and how much with the poles at the sides? *Hint:* A step to the side
   is $\cos\theta$ times the step in longitude.
6. Programming: a ship with honest cargo hovers without air, its front lever at 74.8 percent, with
   the autopilot HLEVEL on. One second later, the first container falls. Can the autopilot hold the
   ship? Predict it, and then try it. *Hint:* `switch_clamp` lets it go, and `System::without_air`
   takes the air away.
