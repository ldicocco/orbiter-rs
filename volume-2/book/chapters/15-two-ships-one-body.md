# Chapter 15 · Two Ships, One Body

On March 16, 1966, Neil Armstrong and David Scott docked their Gemini 8 to an Agena, a rocket stage
without a crew. Nobody had docked in space before. Less than half an hour later the pair began to
roll and to yaw, and nobody touched the controls. The crew suspected the Agena, and let it go.

Now the Gemini rolled much faster than before, until it made about one turn per second. The fault
was on their own side: one of the small thrusters did not close anymore. As long as it had to turn
two ships, it was slow. Alone, there was only one ship to turn.

A docked ship is not a ship with a visitor. It is a new body, with another mass, another center and
another inertia, and the same thruster does something else on it. This chapter computes this body.

**In this chapter you will learn:**

- what happens to momentum and energy at the moment of docking
- how to add moments of inertia about different points
- why the axes of a composite are not those of its ships, and how to find them
- what a thruster does when another ship hangs on the nose
- how a relationship between entities replaces a class
- what the original loses when a third ship arrives

## The moment of docking

A moment ago there were two ships, each with thirteen numbers for its state: three for the place,
three for the velocity, four for the attitude and three for the spin. Now there is one body with
thirteen numbers. Where do they come from?

Between the ships act forces that we do not know, for a time that we do not know. But the forces
come in pairs. What one ship gets, the other one loses, and so two sums do not change. The first is
the **momentum**. With the masses $m_i$, the places $\mathbf{r}_i$ and the velocities
$\mathbf{v}_i$, the common center and its velocity are

$$
\mathbf{R} = \frac{\sum m_i \mathbf{r}_i}{\sum m_i}, \qquad \mathbf{V} = \frac{\sum m_i \mathbf{v}_i}{\sum m_i}.
$$

The velocity $\mathbf{V}$ is the same before and after. The second sum is the **angular momentum**
about the common center. Every ship has two parts of it: its own spin, and its flight past the
center. The second part is easy to forget. A ship that does not spin at all still has angular
momentum if it does not fly exactly toward the center, just like a skater who grabs the end of a
rope in passing.

```rust
/// What a group of ships has together, whether they touch each other or not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Together {
    /// The mass, in kilograms.
    pub mass: f64,
    /// Where the common center of mass is, and how it moves.
    pub center: StateVector,
    /// The angular momentum about this center, in kg·m²/s.
    pub momentum: DVec3,
}

impl Together {
    /// Adds up ships with a mass, a body, a motion and a turn. C++: the constructor of
    /// `SuperVessel` with `mixmoments`.
    pub fn new(ships: &[(f64, RigidBody, StateVector, Turning)]) -> Self {
        let mass: f64 = ships.iter().map(|(mass, ..)| mass).sum();
        let center = ships
            .iter()
            .map(|(own, _, state, _)| *state * (own / mass))
            .fold(StateVector::default(), |sum, state| sum + state);
        let momentum = ships
            .iter()
            .map(|(mass, body, state, Turning { attitude, spin })| {
                let StateVector { position, velocity } = *state - center;
                let turn = *attitude * body.angular_momentum(*spin);
                (turn + velocity.cross(position)) * mass
            })
            .sum();
        Self {
            mass,
            center,
            momentum,
        }
    }
}

impl Composite {
    /// The turn of a composite with this attitude and this angular momentum.
    pub fn turning(&self, attitude: DQuat, momentum: DVec3) -> Turning {
        let momentum = attitude.inverse() * momentum / self.mass;
        let axes = self.principal;
        Turning {
            attitude,
            spin: axes * (axes.inverse() * momentum / self.body.inertia),
        }
    }
}
```

The method `turning` goes the other way. It divides the angular momentum by the inertia of the new
body, and the result is the new spin. That is why a ship that docks off the center sets a station
turning, a little.

There is a third sum that does change: the energy. If two things stick together after they meet, a
part of their energy of motion becomes heat in the metal. This is always so, and a real port has
dampers for it.

## A body made of bodies

What is the inertia of the pair? Chapter 2 gave each ship three numbers $J_x$, $J_y$ and $J_z$, the
moments of inertia per kilogram about its three axes. For two ships that is not enough, for two
reasons.

First, the ships do not turn about their own centers anymore. A small mass that is far away from the
axis is harder to turn than one on the axis, and its share grows with the square of the distance. If
the center of a ship is at $\mathbf{d}$ from the common center, this adds its mass times
$d_y^2 + d_z^2$ to the moment about $x$, and in the same way for the other axes. This rule is called
the parallel axis theorem, or Steiner's theorem.

Second, the axes of the ships point in different directions. The ShuttlePB has its port on its back,
so it hangs on the nose of a Delta-glider like a flag on a pole.

And a third thing is new. If you push such a pair so that it should turn about the $y$ axis, it also
begins to turn a little about $z$. Three numbers cannot describe this. The full description has
nine, in a symmetric matrix, the **inertia tensor**:

$$
\mathbf{J} = \frac{1}{\sum m_i} \sum_i m_i \left( \mathbf{A}_i\thinspace  \mathbf{J}_i\thinspace  \mathbf{A}_i^T + d_i^2\thinspace \mathbf{1} - \mathbf{d}_i \mathbf{d}_i^T \right).
$$

Do not be afraid of it. $\mathbf{A}_i$ is the rotation of the ship $i$ in the pair. Read from right
to left, $\mathbf{A}_i\thinspace \mathbf{J}_i\thinspace \mathbf{A}_i^T$ says: take the spin into the axes of the ship,
multiply by its three numbers there, and take the result back. The other two terms are Steiner's
rule for all axes at once, where $\mathbf{d}\mathbf{d}^T$ is the matrix of all products $d_x d_x$,
$d_x d_y$ and so on. In Rust it looks like this:

```rust
impl Composite {
    /// Puts ships together. C++: `SuperVessel::ResetMassAndCG`, `CalcPMI`.
    // DIVERGES: the original keeps the three numbers on the diagonal of the tensor and
    // turns the composite about the axes of its first ship.
    pub fn new(members: &[Member]) -> Self {
        let mass: f64 = members.iter().map(|ship| ship.mass).sum();
        let mean = |value: &dyn Fn(&Member) -> DVec3| -> DVec3 {
            members
                .iter()
                .map(|ship| value(ship) * ship.mass)
                .sum::<DVec3>()
                / mass
        };
        let center = mean(&|ship| ship.frame.origin);
        let tensor = members
            .iter()
            .map(|ship| {
                let axes = DMat3::from_quat(ship.frame.rotation);
                let own =
                    axes * DMat3::from_diagonal(ship.body.inertia) * axes.transpose();
                (own + of_point(ship.frame.origin - center)) * (ship.mass / mass)
            })
            .sum();
        let damping = mean(&|ship| DVec3::X * ship.body.damping).x;
        let (inertia, principal) = principal_axes(tensor);
        Self {
            mass,
            center,
            tensor,
            principal,
            body: RigidBody { inertia, damping },
        }
    }

    /// The inertia about the axes of a ship in the composite, without what is beside the
    /// diagonal. C++: `SuperVessel::GetPMI`.
    pub fn inertia_for(&self, ship: &Frame) -> DVec3 {
        let axes = DMat3::from_quat(ship.rotation);
        let tensor = axes.transpose() * self.tensor * axes;
        DVec3::new(tensor.x_axis.x, tensor.y_axis.y, tensor.z_axis.z)
    }
}

/// The inertia of a mass of one kilogram at a place, about the origin.
fn of_point(place: DVec3) -> DMat3 {
    let along = DMat3::from_cols(place * place.x, place * place.y, place * place.z);
    DMat3::from_diagonal(DVec3::splat(place.length_squared())) - along
}
```

For a Delta-glider with some fuel in its tanks and a ShuttlePB on its nose, the result is

```text
the center: [0.000, -0.103, 0.790] m
the inertia per kilogram, in m²:
   23.08     0.00     0.00
    0.00    28.98     1.09
    0.00     1.09     7.47
```

The common center is 79 centimeters before the center of the glider and ten below it. The glider
alone has 15.5, 22.1 and 7.7. So the small ship, with only 7 percent of the mass, raises the first
number by a half and the second one by a third, because it is eleven meters away. And there is a
number beside the diagonal.

## The axes of the pair

Chapter 2 needed the axes for which nothing stands beside the diagonal. Only for them do Euler's
equations have the short form. Every rigid body has such axes, however crooked it is. They are
called the **principal axes**, and we have to find them.

![A ShuttlePB on the nose of a Delta-glider. The principal axes of the pair are not those of the glider.](../images/ch15-axes.svg)

Look at two axes, $x$ and $y$, and the number $J _{xy}$ between them. If we turn both axes by an
angle $\alpha$ about the third one, the number changes, and it becomes zero for

$$
\tan 2\alpha = \frac{2 J_{xy}}{J_{xx} - J_{yy}}.
$$

So we do this for one pair of axes after the other. Unfortunately, the turn for the second pair
brings back a little of what the first one had removed. But it is less than before, and in the next
round it is much less. After a few rounds nothing is left:

```rust
/// Turns the axes until nothing is left beside the diagonal of a symmetric tensor. Returns
/// the numbers on the diagonal, and the turn that takes the old axes to the new ones.
fn principal_axes(tensor: DMat3) -> (DVec3, DQuat) {
    /// Every round squares what is left. Five are enough for all digits, and one more.
    const ROUNDS: usize = 6;
    let mut axes = DQuat::IDENTITY;
    let mut now = tensor;
    for third in [2, 0, 1].into_iter().cycle().take(3 * ROUNDS) {
        let [first, second] = [(third + 1) % 3, (third + 2) % 3];
        let beside = now.col(second)[first];
        if beside == 0.0 {
            continue;
        }
        let difference = now.col(first)[first] - now.col(second)[second];
        let angle = (2.0 * beside / difference).atan() / 2.0;
        axes *= DQuat::from_axis_angle(DVec3::AXES[third], angle);
        let turned = DMat3::from_quat(axes);
        now = turned.transpose() * tensor * turned;
    }
    let diagonal = DVec3::new(now.x_axis.x, now.y_axis.y, now.z_axis.z);
    (diagonal, axes.normalize())
}
```

Carl Jacobi published this method in 1846, for the motion of the planets. For three axes there is
also a formula with the roots of a cubic equation. But it loses digits when two of the moments are
almost the same, and Jacobi's method does not.

```text
about the principal axes: [23.08, 29.04, 7.41]
they are turned by 2.91°
```

### Six points

The original does it without a matrix, and in a pretty way. A body with the moments $J_x$, $J_y$ and
$J_z$ turns like six points, each with a sixth of its mass, which lie on the axes. Those on the $x$
axis are at the distance

$$
\pm\sqrt{\frac{3}{2}\left(J_y + J_z - J_x\right)}
$$

from the center, and the others in the same way.

![A Delta-glider and the six equal masses that the original puts in its place. They have the same three moments of inertia.](../images/ch15-points.svg)

For a composite, the original places six points for every ship and adds $m\thinspace d^2$ for all of them.
This gives the three numbers on the diagonal of the tensor, and they are exact. What stands beside
the diagonal it never sees. It turns the pair about the axes of its first ship.

Is this bad? The angle is only three degrees. The last table of the program lets the pair roll about
the long axis of the glider with ten degrees per second, once with the full tensor and once with
three numbers, and compares:

```text
seconds  three numbers, °
     10               3.7
     60              19.0
    300              20.7
```

After a minute the attitudes differ by 19 degrees. With three numbers the pair rolls forever, as
quietly as a wheel. With the full tensor it wobbles, because it rolls about an axis that is not its
own.

> [!NOTE]
> **Different from the original.** We compute with the full tensor. The diagonal is still there, and
> a golden vector compares it with the original.

## The same thruster on another body

Each ship still computes its own forces, in its own axes, as if it were alone. The composite
collects them. It turns each force into the common axes, and gives it the lever arm from the common
center. (`loaded` are the ships with their cargo, for one that wants to feel it. That is a subject
of Volume 4.)

```rust
let whole = Composite::new(&loaded);
let push =
    members
        .iter()
        .zip(pushes)
        .fold(Push::default(), |sum, (member, push)| {
            let Frame { origin, rotation } = member.frame;
            let force = rotation * push.force;
            // The lever goes from the common center to the center of this ship.
            let lever = origin - whole.center;
            Push {
                force: sum.force + force,
                torque: sum.torque
                    + rotation * push.torque
                    + force.cross(lever),
                burned: sum.burned + push.burned,
            }
        });
```

Then the push goes into the principal axes, the integrator of Chapter 2 does its work, and the
result comes back. `Formation` collects what the air and the ground do to every ship of the
composite. In space it is empty:

```rust
// The equations of the turn are easy only about the principal axes.
let mass = mean_mass(whole.mass, push.burned);
let field = voyage.field();
let exposed = frames
    .iter()
    .zip(&members)
    .filter_map(|(&(ship, _), member)| {
        let ship = ships.get(ship).ok()?;
        Some((member, ship))
    });
let exposed: Vec<_> = exposed.collect();
let passage = voyage.passage(&flight, push.force.length() / mass);
let outside = exposed.iter().filter_map(|(member, ship)| {
    Some((
        **member,
        passage.as_ref()?.outside(&ship.winged, &ship.shod, member),
    ))
});
let formation = Formation {
    whole,
    ships: outside.collect(),
};
let axes = whole.principal;
let along = axes.inverse();
let craft = Craft {
    body: whole.body,
    push: along * push.force / mass,
    torque: along * push.torque / mass,
    tides: tides.0,
    load: (!formation.is_empty()).then_some(&formation),
};
let turning = Turning {
    attitude: turning.attitude * axes,
    spin: along * turning.spin,
};
let (flight, turning) =
    flight.after_with(turning, &craft, field, integration.0);
let flight = flight.from_strongest(field);
let turning = Turning {
    attitude: turning.attitude * along,
    spin: axes * turning.spin,
};
```

What does this mean for a pilot? The program computes the acceleration and the angular acceleration
for some groups of thrusters, first for the ship alone and then for the pair:

```text
                       alone            together
                   m/s²    °/s²      m/s²    °/s²
glider  main      19.09    0.00     17.77    4.56
glider  hover     10.89    0.00     10.13   19.86
glider  up         0.30    0.00      0.28    0.54
glider  nose up    0.00    8.82      0.00    5.51
glider  bank left   0.00   13.32      0.00   12.86
shuttle main      24.00    0.00      1.67   43.77
shuttle up         0.64    0.00      0.04    0.15
```

Alone, the main engines and the hover engines push through the center and do not turn the ship. That
is how a ship is built. For the pair the center is somewhere else, so every engine is beside it. The
hover engines turn the pair by 20 degrees per second in every second. Even the main engines, with
their ten centimeters of lever arm, make it spin so fast after some seconds that you will regret it.
And the pilot of the ShuttlePB, eleven meters away from the center, should not touch the main engine
at all.

Real pilots know this. The Space Shuttle had strong small thrusters and weak ones. When it was
docked to a station it used the weak ones, if possible.

The autopilots of Chapter 8 divide a torque by the inertia to know how strongly they must fire. If
they took the inertia of their own ship, they would be too weak. In the original only one of them,
"kill rotation", knows the pair. In our program all of them ask the composite.

## A third ship

In the original a composite is an object of the class `SuperVessel`, with a list of ships. If two
single ships dock, a new object is made, with the right momentum and the right angular momentum. If
a third ship comes, it is added to the list, and there something is missing. The method `Add`
computes the new spin, but not the new velocity. The composite flies on as if nobody had bumped into
it, and the ship that has just arrived takes over its velocity. The method `Merge`, for two
composites, corrects neither of the two.

Nobody notices this after a careful docking with five centimeters per second, and even less at a
station with 450 tons. But the momentum of the newcomer is gone, and one of the exercises asks how
far this moves an orbit.

> [!NOTE]
> **Different from the original.** Momentum and angular momentum do not change when ships dock,
> however many there are. And the lighter part moves into its place at the heavier one. In the
> original the ship that notices the contact first stays where it is. This can be the small one, and
> then the station jumps.

## In Orbiter

`SuperVessel` is a class beside `Vessel`, and both come from `VesselBase`. Each ship of a composite
has a pointer to it, and at many places in the code a function asks first whether there is one: for
the mass, for the forces, for the state. When a pair separates, `Detach` searches the list for ships
that are still connected, and leaves one or two smaller composites or single ships.

The mass of each ship changes while engines burn, and then the center moves inside of the composite.
`ResetMassAndCG` computes it again and shifts the state, so that the ships do not jump.

## In Rust

We have no class for the composite, and not even an entity. One of the ships is the *lead*, and the
others fly with it:

```rust
/// A ship that does not move by itself, because it is connected to another one.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[relationship(relationship_target = Company)]
pub struct FliesWith {
    /// The ship whose axes are those of the composite.
    #[relationship]
    pub lead: Entity,
    /// The own axes in those of the lead.
    pub frame: Frame,
}

/// All ships that fly with this one. C++: `SuperVessel::vlist`, without the first ship.
#[derive(Component, Debug)]
#[relationship_target(relationship = FliesWith)]
pub struct Company(Vec<Entity>);

impl Company {
    /// The ships.
    pub fn iter(&self) -> impl Iterator<Item = Entity> {
        self.0.iter().copied()
    }
}

/// The ship that moves the composite to which a ship belongs. A ship alone leads itself.
pub fn lead_of(world: &World, ship: Entity) -> Entity {
    world.get::<FliesWith>(ship).map_or(ship, |ride| ride.lead)
}

/// A lead and its company.
pub fn company_of(world: &World, lead: Entity) -> Vec<Entity> {
    let company = world.get::<Company>(lead);
    let others = company
        .into_iter()
        .flat_map(|ships| ships.0.iter().copied());
    once(lead).chain(others).collect()
}
```

This is a **relationship**, a feature of Bevy that we have used for the parts of a ship as well. We
only write one side, `FliesWith`, on the ship that follows. Bevy keeps the other side, the list
`Company` on the lead. If a ship disappears, it leaves the list by itself.

The systems do not have to ask whether there is a composite. A ship alone matches one query, and a
lead another one, because the type of the query says so: `Without<Company>, Without<FliesWith>` for
the first system, and `&Company` for the second. No ship is moved twice, and none is forgotten.

Who belongs together? This follows from the ports alone. If a port closes or opens, `regroup` begins
at one ship and goes from port to port until it finds nobody new:

```rust
/// Finds all ships that are connected to a ship, one port after the other, and puts them
/// under one lead. C++: `SuperVessel::Add`, `Merge`, `TransferAllDocked`.
pub fn regroup(world: &mut World, ship: Entity) {
    if world.get_entity(ship).is_err() {
        return;
    }
    let mut found = vec![(ship, Frame::default())];
    let mut waiting = VecDeque::from(found.clone());
    while let Some((ship, frame)) = waiting.pop_front() {
        for (partner, to_partner) in partners(world, ship) {
            if found.iter().all(|(known, _)| *known != partner) {
                found.push((partner, frame * to_partner));
                waiting.push_back((partner, frame * to_partner));
            }
        }
    }
    for old in company_of(world, ship) {
        world.entity_mut(old).remove::<FliesWith>();
    }
    world.entity_mut(ship).remove::<FliesWith>();
    for (partner, frame) in found.into_iter().skip(1) {
        // Who was a lead until now is one of many from now on.
        for old in company_of(world, partner) {
            world.entity_mut(old).remove::<FliesWith>();
        }
        let ride = FliesWith { lead: ship, frame };
        world.entity_mut(partner).insert(ride);
    }
}

/// The ships at the ports of a ship, with their axes in those of the ship.
fn partners(world: &World, ship: Entity) -> Vec<(Entity, Frame)> {
    let parts = world.get::<Parts>(ship);
    let ports = parts.into_iter().flat_map(Parts::iter);
    ports
        .filter_map(|own| {
            let &DockedTo(other) = world.get(own)?;
            let &PartOf(partner) = world.get(other)?;
            let [own, other] = [own, other].map(|port| world.get::<DockingPort>(port));
            Some((partner, mated(&own?.0, &other?.0)))
        })
        .collect()
}
```

This is a breadth-first search, the same as in a program that looks for a way through a maze. It
works for two ships, for a chain, and for a station with visitors at all five ports. On its way it
multiplies the frames, so at the end every ship has its place in the axes of the lead. One function
replaces `Add`, `Merge`, `Detach` and `TransferAllDocked` of the original. If the pair breaks in the
middle, it runs once for each half.

## At work

The scenario `two-ships.scn` shows a ShuttlePB, 30 centimeters before the nose of a Delta-glider. It
comes with 30 centimeters per second, and drifts to the side as well. The program `ch15_composite`
lets them dock, waits for a minute, and separates them again:

```text
            apart     spin, °/s    momentum   energy
              m/s  shuttle   glider   kg·m²/s        J
before        0.32    0.00     0.00   1337.5     59.6
docked        0.03    0.15     0.15   1337.5      1.7
ships in the composite: 2
a minute      0.03    0.15     0.15   1337.5      1.7
undocked      0.20    0.15     0.15   1414.8     25.1
```

The columns for momentum and energy are measured from the common center. At the moment of docking
the angular momentum stays the same, up to the last digit. The pair turns with 0.15 degrees per
second, because the small ship was drifting to the side. It is eleven meters away from the glider,
so it still has a velocity relative to it. Of the 59.6 joules, 1.7 are left. The rest has gone into
the port.

Then the pair flies on for a minute, and nothing changes.

The last line shows something odd. The energy grows, of course, because a spring in the port has
pushed the ships apart. But the angular momentum changes too, by six percent, and a spring between
two bodies cannot do that. The reason is a simplification of the original that we have kept. The
ships get their velocities, but the spring pushes at the port, beside their centers, and it should
also give each of them a spin. An exercise computes it.

![The pair in the simulator, some seconds after docking.](../images/screens/ch15-pair.png)

You can try this yourself:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/two-ships.scn
```

You are the pilot of the small ship. Wait for a moment until the ships are docked. Then touch the
key `+` on the number pad for a tenth of a second, and use `5` on the number pad to stop what you
have done. The program for this knows how heavy the pair is. With `Ctrl` and `D` you are free again.

## How we know

**The numbers of the original.** The oracle builds thirty composites of two to five ships with the
code of the original, and prints mass, center and moments. Ours have the same diagonal, and the same
place for every ship.

**The axes.** A test takes a body with known moments and turns it into a crooked position.
`principal_axes` must find the same three moments again. And for each axis that it finds, the tensor
times the axis must be the axis times its moment. Two of the bodies have equal moments, because this
is where such methods often fail.

**Momentum.** In the same thirty cases every ship has a spin and a velocity of its own. The test
adds up momentum and angular momentum, lets the ships become one body, and adds up again from the
new states of all ships. The sums are equal, and the spin is that of the original if one divides by
the diagonal:

```rust
#[test]
fn the_momentum_is_that_of_the_original() {
    for case in cases(&section("docking", "composites")) {
        let members = members(case);
        let whole = Composite::new(&members);
        // All ships are in their places already, but each still has its own motion.
        let ships = cases(&case["ships"]).iter().zip(&members);
        let ships: Vec<_> = ships
            .map(|(ship, member)| {
                let state = StateVector {
                    position: member.frame.origin,
                    velocity: vector(ship, "velocity"),
                };
                let turning = Turning {
                    attitude: member.frame.rotation,
                    spin: vector(ship, "spin"),
                };
                (member.mass, member.body, state, turning)
            })
            .collect();
        let together = Together::new(&ships);
        assert_near(together.center.position, whole.center.into(), 1e-12);
        // The original divides by the diagonal, and we by the whole tensor.
        let diagonal = whole.inertia_for(&Frame::default());
        let theirs = together.momentum / whole.mass / diagonal;
        assert_near(theirs, numbers(&case["spin"]), 1e-11);
        let turning = whole.turning(DQuat::IDENTITY, together.momentum);
        let back = whole.tensor * turning.spin * whole.mass;
        assert_near(back, together.momentum.into(), 1e-11);

        // From here on they move as one body, and the sums are the same as before.
        let center = (together.center, turning);
        let after: Vec<_> = members
            .iter()
            .map(|member| {
                let (state, turning) = whole.ship(center, &member.frame);
                (member.mass, member.body, state, turning)
            })
            .collect();
        let again = Together::new(&after);
        assert_near(again.momentum, together.momentum.into(), 1e-11);
        assert_near(
            again.center.velocity,
            together.center.velocity.into(),
            1e-12,
        );
        let first = (after[0].2, after[0].3);
        let (state, _) = whole.from_first(first);
        assert_near(state.velocity, together.center.velocity.into(), 1e-12);
    }
}
```

**Tumbling.** A pair tumbles for five minutes. Its angular momentum must stay the same, and the
ships must stay where they are on each other. This test would fail if the composite moved its ships
with two different spins, or if it forgot to turn the axes back:

```rust
#[test]
fn a_composite_tumbles_and_keeps_its_momentum() {
    let (mut app, planet, ships) = pair(DVec3::new(0.05, 0.1, 0.02));
    let before = sum(&app, &ships, planet).momentum;
    let frame = |app: &App| {
        let [glider, shuttle] = ships.map(|ship| app.world().get::<Attitude>(ship));
        let turned = glider.unwrap().0.attitude.inverse();
        let place = seen(app, ships[1], ships[0]).position;
        (turned * place, turned * shuttle.unwrap().0.attitude)
    };
    let start = frame(&app);
    for _ in 0..3000 {
        advance(app.world_mut(), 0.1);
    }
    let after = sum(&app, &ships, planet).momentum;
    let error = after.distance(before) / before.length();
    assert!(error < 1e-6, "{error}");
    // Five minutes later the ships are still at the same place on each other.
    let end = frame(&app);
    assert!(start.0.distance(end.0) < 1e-3, "{} {}", start.0, end.0);
    assert!((start.1 - end.1).length() < 1e-12);
}
```

**The engine.** The ShuttlePB fires its engine for a tenth of a second. The common center gets just
the velocity that the thrust gives to the mass of both ships, and the pair turns about one axis
only, because everything else is symmetric.

## What it leaves out

- The joint is stiff. Real stations bend and swing, and an autopilot that fires in the wrong rhythm
  makes it worse.
- Ports do not break. You can push as hard as you like.
- Fuel does not flow from ship to ship. Whoever needs some has to fly to a place where it is sold.
- Landed composites are treated as if the ground were soft. Volume 3 has more about contact with the
  ground.

## Summary

- Docking changes neither momentum nor angular momentum. Energy is lost.
- The angular momentum of a ship about a point has two parts: its spin, and its flight past the
  point.
- The inertia of a composite is a symmetric matrix. Each ship adds its own tensor, turned into the
  common axes, and its mass times the square of its distance.
- Every body has three principal axes. Jacobi's method finds them, one turn after the other.
- An engine that pushed through the center of its ship pushes beside the center of the pair, and
  turns it.
- One search from port to port finds out who flies together. Nothing else has to remember it.

## Exercises

1. A ShuttlePB with 1250 kilograms docks with 10 centimeters per second to a station of 450 tons.
   How fast does the station move afterward, and which part of the energy is lost? *Hint: only the
   momentum stays.*
2. Show that the six points of the original have the right moments of inertia. *Hint: two points on
   the $y$ axis and two on the $z$ axis count for $J_x$, each with a sixth of the mass.*
3. When the ports open, a spring pushes both ships where their ports are. Which spin does each of
   them get, if they part with 0.2 m/s? What is the angular momentum of both together after that?
   *Hint: the change of the angular momentum is the lever arm times the change of the momentum.*
4. A Delta-glider wants to tow a ShuttlePB on its nose to another orbit, with its main engines. How
   strongly do the small thrusters have to work against the turn? *Hint: look for two lines in the
   table of the thrusters.*
5. A Delta-glider docks with 10 centimeters per second to a pair like that of this chapter. In the
   original the velocity of the pair does not change. How large is the mistake? The glider came from
   behind, in the direction of the flight. How far is the pair from its right place after one
   revolution? *Hint: Chapter 13 has a formula for a push along the orbit.*
