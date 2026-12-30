# Chapter 16 · Attachments and Payloads

In April 1984 the crew of the Challenger wanted to repair a satellite in orbit. Solar Max was
turning slowly, and it had a pin on its side, but no port. George Nelson flew to it with a jet pack
on his back and a clamp in front of him, and bumped into the pin. The clamp did not close. He tried
again, twice, and each time he bounced off, and the satellite began to wobble about all three axes.

Two days later they came back. This time the shuttle flew close to the satellite, and Terry Hart
took it with the robot arm at the first attempt. He put it into the payload bay like a box on a
shelf. A few days before, he had lifted another satellite out of the same bay, nine meters long, and
let it go so gently that it stayed upright without any thrusters.

None of this is docking. Something that hangs on an arm does not fly. It has no say in where it
goes, and it goes wherever the arm goes. The original has a second, simpler kind of connection for
this: a ship that carries, and one that is carried.

**In this chapter you will learn:**

- how an attachment differs from a docking port
- how to compute where the load is, also at the end of a moving arm
- why the load is moved last
- what a satellite gets along when it is let go, and why one stops the turn first
- why something that is pushed away gently may come back after one revolution
- how to find the angles of two joints for a place that the hand shall reach

## A place to hold on

![A satellite on an attachment point. The parent's point and two directions determine its place and attitude.](../images/ch16-frames.svg)

An attachment point is described like a docking port: a place $\mathbf{a}$, a direction $\mathbf{d}$
away from the ship, and a direction $\mathbf{u}$ that says which side is up. We call the point of
the ship that carries a **hold**, and that of the load a **hook**. When both meet, the places are
the same, the directions $\mathbf{u}$ are the same, and the directions $\mathbf{d}$ look at each
other. This is exactly the calculation of Chapter 14, and so the port uses it again:

```rust
/// An attachment point has the three vectors of a docking port.
impl From<&Attachment> for Port {
    fn from(point: &Attachment) -> Self {
        Self {
            place: point.place,
            direction: point.direction,
            up: point.up,
            channel: None,
        }
    }
}

impl Attachment {
    /// The axes of this point in those of its ship.
    pub fn frame(&self) -> Frame {
        Port::from(self).frame()
    }

    /// How a load sits here that hangs with its `hook` on this point: its axes in those
    /// of the point. A loose point lets it keep its `attitude` in the axes of the ship.
    /// C++: `Vessel::InitAttachmentToParent`.
    pub fn grip(&self, hook: &Attachment, attitude: Option<DQuat>) -> Frame {
        let load = match attitude.filter(|_| self.is_loose) {
            Some(rotation) => Frame {
                origin: self.place - rotation * hook.place,
                rotation,
            },
            None => mated(&self.into(), &hook.into()),
        };
        self.frame().inverse() * load
    }
}
```

With $R$ as the matrix that turns the axes of the load into those of the ship, the place of the load
is

$$
\mathbf{r} = \mathbf{a}_\text{hold} - R\thinspace \mathbf{a}_\text{hook}.
$$

There is one new thing. A hold can be *loose*. Then it does not turn the load, and $R$ is the
attitude in which the load was caught. This is what a robot arm needs: a hand takes a satellite as
it is, and does not twist it around.

The function does not return $R$ and $\mathbf{r}$, but the axes of the load in those of the *hold*.
We call this the **grip**. It never changes as long as the load hangs there, and that will be useful
in a moment.

## What is different from docking

| | Docked | Attached |
|---|---|---|
| connection | two equal partners | one carries, the other is carried |
| motion | one body, all forces count | the load follows, its forces are ignored |
| mass and inertia | added | not added |
| begins | when the ports meet | when a program says so |
| ends with | a push for both | a push for the load |

The third line surprises most people, and we come back to it. The fourth line explains what the
names of the points are for. Nothing happens by itself when two attachment points meet. A program
looks around whether there is a point with the right mark, and near enough. In the original, the
payload bay of Atlantis takes what is marked with `XS`, its arm takes `GS`, and the freighter
Shuttle-A takes `SH`.

A point can be described in the file of a ship. The capsule *Carina* of the original has two hooks,
one below and one above:

```text
BEGIN_ATTACHMENT
P 0 0 0  0 -1 0  0 0 1  XS
P 0 0.9 0.1  0  1 0  0 0 1  GS
END_ATTACHMENT
```

The letter `P` stands for *parent*: here the capsule hangs on something. A `C`, for *child*, is a
hold. Then come the three vectors and the mark.

## In Orbiter

Each `Vessel` has two lists of `AttachmentSpec`, one for each kind of point. `AttachChild` connects
two of them. `InitAttachmentToParent` computes the matrix `attach_rrot` and the vector `attach_rpos`
of the load, and in the update of every step, the function `UpdatePassive` gives it the position,
the attitude and the spin that follow from those of the parent. Loads can have loads. So the
function calls itself for everything that hangs on this load.

If the module of a ship moves a hold, it calls `SetAttachmentParams` with three new vectors. This
function finds out how the hold has turned, and turns `attach_rrot` in the same way. As this happens
again and again while an arm moves, the errors of rounding add up, and the function has to make the
matrix straight again each time.

The scenario of a load has a line such as

```text
ATTACHED 0:0,STS-41-C
```

with the number of the own point, the number of the point on the other ship, and the name of this
ship. The load needs no place of its own.

## The load is moved last

In the port, the points of a ship are entities, like its tanks and its ports. So a load does not
point to the ship that carries it, but to the hold:

```rust
/// A ship that another one carries. It goes where that one goes, and nothing else moves
/// it.
/// C++: `Vessel::attach`, `attach_rpos`, `attach_rrot`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[relationship(relationship_target = Load)]
pub struct AttachedTo {
    /// The point of the carrier.
    #[relationship]
    pub hold: Entity,
    /// The number of the own point. The first one is 0.
    pub hook: usize,
    /// The own axes in those of the hold.
    grip: Frame,
}

/// The ship that hangs at a point. C++: `AttachmentSpec::mate`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[relationship_target(relationship = AttachedTo)]
pub struct Load(Entity);

impl Cockpit<'_> {
    /// The points at which a ship can carry others.
    pub fn holds(self, ship: Entity) -> impl Iterator<Item = Entity> {
        self.points(ship, false)
    }

    /// The points at which others can take a ship.
    pub fn hooks(self, ship: Entity) -> impl Iterator<Item = Entity> {
        self.points(ship, true)
    }

    fn points(self, ship: Entity, to_parent: bool) -> impl Iterator<Item = Entity> {
        let parts = self.world.get::<Parts>(ship);
        parts
            .into_iter()
            .flat_map(Parts::iter)
            .filter(move |&part| {
                let point = self.world.get::<Attachment>(part);
                point.is_some_and(|point| point.0.to_parent == to_parent)
            })
    }

    /// The ship that hangs at a point.
    pub fn load_at(self, hold: Entity) -> Option<Entity> {
        self.world.get::<Load>(hold).map(|load| load.0)
    }

    /// The ship that carries a ship.
    pub fn carrier_of(self, ship: Entity) -> Option<Entity> {
        self.ship_of(self.world.get::<AttachedTo>(ship)?.hold)
    }
}
```

This is a relationship as in Chapter 15, with one difference. The other side, `Load`, has not a list
but a single `Entity`. If a second load came to the same hold, Bevy would take the first one off. A
hold cannot carry two things, and now the types say so. Our function `attach` does not let it come
so far: it refuses a hold that is taken.

And here is what happens in each step:

```rust
/// An attachment point where the animations of its ship have carried it.
fn point_now(world: &World, point: Entity) -> Option<vessel::Attachment> {
    let Attachment(at_rest) = world.get(point)?;
    let &PartOf(ship) = world.get(point)?;
    let shape = world.get::<Shape>(ship);
    let states = world.get::<AnimationStates>(ship);
    let changes = shape.zip(states).map(|(shape, states)| {
        // Most points sit on no moving part.
        at_rest.part?;
        Some(shape.animations.changes(&states.states()))
    });
    Some(at_rest.moved(&changes.flatten().unwrap_or_default()))
}

/// A ship, everything that it carries, and what that carries in turn, each with its
/// axes in those of the first ship.
pub(crate) fn with_loads(world: &World, carrier: Entity) -> Vec<(Entity, Frame)> {
    let mut found = vec![(carrier, Frame::default())];
    let mut next = 0;
    while let Some(&(ship, frame)) = found.get(next) {
        next += 1;
        let cockpit = Cockpit { world, ship };
        found.extend(cockpit.holds(ship).filter_map(|hold| {
            let load = cockpit.load_at(hold)?;
            let AttachedTo { grip, .. } = world.get(load)?;
            Some((load, frame * point_now(world, hold)?.frame() * *grip))
        }));
    }
    found
}

/// Puts everything that a ship carries into its place. C++: `Vessel::UpdatePassive`.
// DIVERGES: the original gives the load the velocity of its carrier, although a turning
// carrier swings it around.
pub(crate) fn carry(world: &mut World, carrier: Entity) {
    let ships = with_loads(world, carrier);
    let (Some(&center), Some(&Course(state)), Some(&Attitude(turning))) =
        (world.get(carrier), world.get(carrier), world.get(carrier))
    else {
        return;
    };
    place(world, &ships[1..], center, |frame| {
        carried((state, turning), frame)
    });
}

/// Lets all loads follow, when everybody else has moved.
pub(crate) fn follow(world: &mut World, holds: &mut QueryState<&PartOf, With<Load>>) {
    let carriers = holds.iter(world).map(|part| part.0);
    // Those that hang on another ship themselves come with that one.
    let mut carriers: Vec<_> = carriers
        .filter(|&ship| world.get::<AttachedTo>(ship).is_none())
        .collect();
    carriers.sort_unstable();
    carriers.dedup();
    for carrier in carriers {
        carry(world, carrier);
        if world.get::<Stowed>(carrier).is_some() {
            // An arm may have moved something.
            stow(world, carrier);
        }
    }
}
```

Look at the order. In Volume 1 we were strict: every system reads the old state and writes the new
one, and nobody sees the new state of anybody else before all are done. The load is an exception. It
cannot find out by itself where it will be. It must wait until its carrier has moved, and so
`follow` runs after everything else, when the new states are public. If it ran before, each load
would be one step behind its ship. At 7.7 kilometers per second, and 60 steps per second, that is
128 meters.

`with_loads` begins at a ship that nobody carries and collects everything that hangs on it, and what
hangs on that. It is the same search as in `regroup`, only simpler: here nobody can be found twice.

In `with_loads` three frames are multiplied: the ship, the hold in the axes of the ship, the load in
the axes of the hold. The third is the grip, and it never changes. Only the second can change, if
the hold sits on an arm. There is no matrix that is turned again and again, and so there is nothing
to make straight. (`Stowed` is for the freighters of Volume 4, which feel where their cargo is.)

> [!NOTE]
> **Different from the original.** A load on a turning ship swings around, so its velocity is not
> that of the ship. The original gives it the velocity of the ship all the same, until it is let go.
> Here it has its true velocity all the time.

## The load weighs nothing

The program `ch16_payload` puts the capsule on the back of a ShuttlePB. Then it burns the main
engines for a second:

```text
before      [0.0, 5.0, 0.0]
in reach    false
attached     true
after       [0.0, 3.1, -0.8]

One second with all main engines
the load has 5000 kg
without its mass  24.01 m/s
with its mass      4.80 m/s
```

At first the capsule is five meters above the center of the ship. The hook is then almost two meters
from the hold, so it is not in reach. `attach` takes it nevertheless, because it does not ask for
the distance, and the capsule jumps to its place.

The capsule has four times the mass of the ship, and the ship does not notice it. This is not a
mistake in the port. The original does not make the parent heavier. The *module* of the ship has to
do it: when the arm of Atlantis takes a satellite, its program adds the mass of the satellite to the
empty mass of the shuttle, and subtracts it when the satellite leaves. In the example this looks as
follows:

```rust
/// Burns the main engines for a second, and returns the change of the velocity without what
/// gravity does.
fn pull(flight: &mut Flight) -> f64 {
    let (before, mu) = flight.motion(flight.ship);
    let gravity = -before.position * mu / before.position.length().powi(3);
    for _ in 0..100 {
        let pilot = flight.app.world_mut().get_mut::<Pilot>(flight.ship);
        pilot
            .expect("a pilot")
            .hold(Control::Fire(Group::Main), 1.0);
        advance(flight.app.world_mut(), 0.01);
    }
    let (after, _) = flight.motion(flight.ship);
    (after.velocity - before.velocity - gravity).length()
}

/// Makes a ship heavier or lighter, as the program of Atlantis does it with its loads.
fn add_weight(flight: &mut Flight, mass: f64) {
    if let Some(mut hull) = flight.app.world_mut().get_mut::<Hull>(flight.ship) {
        hull.empty_mass += mass;
    }
    flight.wait(0.01);
}
```

Should we do better? We could treat the pair as a composite. Then the mass would be right, and the
center, and the inertia. But in the original each ship decides for itself what it feels, and the
scenarios count on that. So we keep this as it is: whoever writes a ship that carries something has
to think of its weight. The freighter of Volume 4 does it with one line in its design,
`feels_loads`.

It is still only half of the truth. The center of mass does not move, and the ship is as easy to
turn as before. An exercise shows what a real ShuttlePB would do with five tons on its back, and
Volume 4 shows what it means for a freighter.

## Letting go

![A satellite is released from a ship that turns. From outside it flies along a straight line, and from the ship it seems to curve away.](../images/ch16-release.svg)

At the moment of release the load is on its own, and it gets a new velocity. This is the velocity of
its place on the ship, plus a push along the direction of the hold. If the ship has the velocity
$\mathbf{v}$ and the spin $\mathbf{w}$, this is, with the signs of Orbiter's left-handed axes,

$$
\mathbf{v}_\text{load} = \mathbf{v} + R_\text{ship}\left(\mathbf{r}\times\mathbf{w} + v_\text{push}\thinspace \mathbf{d}\right).
$$

```rust
/// Lets go of a load and pushes it away from the hold, with a speed in m/s. The carrier
/// does not feel the push. Returns whether there was something to let go.
/// C++: `Vessel::DetachChild`, `DetachFromParent`.
pub fn release(world: &mut World, load: Entity, speed: f64) -> bool {
    let Some(&AttachedTo { hold, .. }) = world.get(load) else {
        return false;
    };
    let carrier = Cockpit { world, ship: load }.carrier_of(load);
    let turning = carrier.and_then(|ship| world.get::<Attitude>(ship).copied());
    let away = turning
        .zip(point_now(world, hold))
        .map_or(default(), |(Attitude(turning), hold)| {
            turning.attitude * hold.direction
        });
    world.entity_mut(load).remove::<AttachedTo>();
    // It has the velocity of its place already.
    accelerate(world, &[load], away * speed);
    if let Some(carrier) = carrier {
        stow_again(world, carrier);
    }
    true
}
```

A load that hung on a ship on the ground falls down, like everything that nobody holds any more.

The spin is easy to forget. The capsule is about three meters above the center of the ship. If the
ship pitches by one degree per second, the capsule swings with

$$
3.1\ \text{m} \cdot 0.0175\ \text{rad/s} = 0.054\ \text{m/s}.
$$

That does not sound like much. But Atlantis pushes a satellite out of its bay with only 0.1 m/s. Is
the swing important, then? Let the program find out. It turns the back of the ship to five
directions, lets the capsule go with 0.1 m/s, and waits for one revolution, about 93 minutes. Then
it does the same with a ship that pitches:

```text
Let go with 0.1 m/s, and then one revolution
              stopped                  pitch 1°/s
direction     farthest  forward   up    farthest  forward   up
forward           1723    -1679    1      1521    -1447    1
back              1723     1679   -1      1521     1446   -1
up                 381      -59    3       851      843    3
down               386       58   -3      1071      960   -3
aside               88       -1   -0       926      902    0
```

All numbers are in meters, as seen from the ship. First read the left half. From Chapter 13 we know
what to expect. Whoever is pushed forward is far *behind* after one revolution, here 1.7 kilometers.
For each revolution it is the same distance again, so this capsule will not come back for a long
time.

But "up" is different. This is the direction that looks natural, away from the Earth and from the
ship. The capsule leaves, flies around a small ellipse, is almost 400 meters away at the most, and
after 93 minutes it is back, only 59 meters away. With a little less luck it would hit the ship.
"Down" and "aside" are no better. In all three cases the push does not change the time for one
revolution, and so the capsule returns to where it was let go. A shuttle that releases a satellite
like this has to leave itself.

Where do the 59 meters come from? The capsule was not in the center of the ship, but three meters
higher, with the same velocity. There it needs a little more time for one revolution, and this is
worth $6\pi \cdot 3.1$ meters.

Now read the right half. The ship pitches with one degree per second, and nothing in the table is as
planned. The capsule that should have come back is almost one kilometer away. This may even be
better, but nobody has chosen it. The swing of five centimeters per second goes along the orbit, and
along the orbit every centimeter per second makes 167 meters in one revolution. So one stops the
turn first.

## A hand at the end of an arm

In Chapter 6 we have built animations: parts that turn around a hinge, and parts that hang on other
parts. A robot arm is nothing else. The arm of Atlantis has six joints, two in the shoulder, one in
the elbow and three in the wrist. All of them are turns that hang on each other.

What is missing is the hand. A hold can say on which part of the animations it sits, and then it
moves with this part:

```rust
impl Attachment {
    /// This point where the animations have carried it. `changes` are those of
    /// [`Animations::changes`](crate::animation::Animations::changes).
    /// C++: `Vessel::SetAttachmentParams`.
    pub fn moved(&self, changes: &[DAffine3]) -> Self {
        let Some(change) = self.part.and_then(|part| changes.get(part)) else {
            return self.clone();
        };
        let turned = |direction| change.transform_vector3(direction).normalize();
        Self {
            place: change.transform_point3(self.place),
            direction: turned(self.direction),
            up: turned(self.up),
            ..self.clone()
        }
    }

    /// Whether a hook has the mark for which this point looks: a point `X` takes `XS`.
    pub fn fits(&self, hook: &Attachment) -> bool {
        !self.to_parent && hook.to_parent && hook.name.starts_with(&self.name)
    }
}
```

That is all. `point_now` in the listing above calls `moved` with the present state of the arm, and
the load follows, because its grip is measured from the hold.

A program that wants to take something has the opposite question. It knows where the hand shall be.
How far must the joints turn? For six joints this is a chapter in books about robots. For two joints
it is a triangle:

![A robot arm with two joints. The two parts of the arm and the way from the shoulder to the hand make a triangle with two equal sides.](../images/ch16-arm.svg)

Both parts of the arm have the length $L$, and the way from the shoulder to the hand has the length
$s$. The triangle has two equal sides. Its height divides it into two right triangles with the
hypotenuse $L$ and the side $s/2$, so the angles at the shoulder and at the hand are both

$$
\beta = \arccos\frac{s}{2L}.
$$

If the direction to the hand is $\alpha$ above the direction in which the arm rests, the shoulder
has to turn by $\alpha - \beta$. The outer angle at the elbow is the sum of the two inner angles
that are not beside it, $2\beta$:

```rust
/// How far shoulder and elbow have to turn so that the hand comes to a place above the
/// ship, as parts of half a circle.
fn joints(place: DVec3) -> [f64; 2] {
    let way = place - SHOULDER;
    // Two equal sides and the way between their ends: the law of cosines.
    let half = (way.length() / (2.0 * LENGTH)).acos();
    [way.y.atan2(way.z) - half, 2.0 * half].map(|angle| angle / PI)
}

/// Moves both joints in ten seconds.
fn move_arm(flight: &mut Flight, goal: [f64; 2]) {
    let ship = flight.ship;
    let arm = |flight: &mut Flight, change: &dyn Fn(usize, &mut f64)| {
        let states = flight.app.world_mut().get_mut::<AnimationStates>(ship);
        let mut states = states.expect("an arm");
        let first = states.0.len() - 2;
        for (joint, progress) in states.0[first..].iter_mut().enumerate() {
            change(joint, &mut progress.state);
        }
    };
    for rest in (0..100).rev() {
        arm(flight, &|joint, state| {
            *state += (goal[joint] - *state) / f64::from(rest + 1);
        });
        flight.wait(0.1);
    }
}
```

There would be a second solution, with the elbow on the other side. The program takes the one that
keeps the elbow away from the ship.

## At work

The program gives a ShuttlePB such an arm, with two parts of three meters, and lets the capsule go
from the back of the ship into the hand:

```rust
let (mut flight, [back, hand, below, above]) = begin()?;
attach(flight.app.world_mut(), back, below);
// The upper hook of the capsule, in the axes of the ship.
let goal = place(&flight) + DVec3::new(0.0, 0.9, 0.1);
move_arm(&mut flight, joints(goal));
let found = flight.cockpit().hooks_near(hand, 0.5).first() == Some(&above);
println!("found the upper hook: {found}");
attach(flight.app.world_mut(), hand, above);
for degrees in [[60.0, 120.0], [60.0, 60.0], [60.0, 0.0], [20.0, 0.0]] {
    move_arm(&mut flight, degrees.map(|angle| angle / 180.0));
    let [shoulder, elbow] = degrees;
    println!("{shoulder:>4.0}° {elbow:>4.0}°  {:>5.2}", place(&flight));
}
release(flight.app.world_mut(), flight.station, 0.0);
flight.wait(60.0);
println!("a minute later {:>5.2}", place(&flight));
```

The function `hooks_near` does what the program of Atlantis does when the crew closes the hand. It
looks for hooks with the right mark, not more than half a meter away from the hand. The original
takes the first one that it finds. We sort them, and take the nearest:

```rust
impl Cockpit<'_> {
    /// Where an attachment point is in the global frame.
    pub(crate) fn point_in_space(self, point: Entity) -> Option<DVec3> {
        let ship = self.ship_of(point)?;
        let Attitude(turning) = self.world.get(ship)?;
        let place = point_now(self.world, point)?.place;
        Some(self.place(ship)? + turning.attitude * place)
    }

    /// The points of other ships that fit to a hold of this one and are nearer than
    /// `reach`, in meters. The nearest one comes first. C++: `Atlantis::ToggleGrapple`.
    // DIVERGES: the original takes the first point that is near enough.
    pub fn hooks_near(self, hold: Entity, reach: f64) -> Vec<Entity> {
        let own = self.world.get::<Attachment>(hold);
        let Some((Attachment(own), hand)) = own.zip(self.point_in_space(hold)) else {
            return Vec::new();
        };
        let ships = self.ships().into_iter().filter(|&ship| ship != self.ship);
        let mut near: Vec<_> = ships
            .flat_map(|ship| self.hooks(ship))
            .filter(|&hook| {
                let point = self.world.get::<Attachment>(hook);
                point.is_some_and(|point| own.fits(&point.0))
            })
            .filter_map(|hook| Some((hook, self.point_in_space(hook)?.distance(hand))))
            .filter(|(_, away)| *away < reach)
            .collect();
        near.sort_by(|(_, one), (_, other)| one.total_cmp(other));
        near.into_iter().map(|(hook, _)| hook).collect()
    }
}
```

If there is one, `attach` takes the capsule off the back and hangs it on the hand. This is the
output, with the angles of shoulder and elbow and the place of the capsule in the axes of the ship:

```text
The arm
found the upper hook: true
  60°  120°  [0.00, 3.12, 0.28]
  60°   60°  [0.00, 6.34, 1.13]
  60°    0°  [0.00, 7.22, 4.35]
  20°    0°  [0.00, 4.35, 7.54]
a minute later [-0.02, 4.37, 7.56]
```

The arm lifts the capsule over the ship and holds it seven and a half meters in front of the center.
The capsule turns with the hand. When it is let go, without a push, it stays there. After a minute
it has moved by three or four centimeters, because its orbit is not quite that of the ship.

You can also see a load in the simulator. A ship with a hold needs only a small file, because
everything else is as in a ShuttlePB:

```text
; Volume 2, Chapter 16: a ShuttlePB with a place for a load on its back
ClassName = Lorry
Module = ShuttlePB
BEGIN_ATTACHMENT
C 0 3.1 -0.8  0 1 0  0 0 1  X
END_ATTACHMENT
```

Copy it from `volume-2/code/Config/Vessels` into the folder `Config/Vessels` of your Orbiter, as in
Chapter 7. Then start this flight:

```sh
cargo run --release -- --scenario volume-2/code/scenarios/lorry.scn
```

![A ShuttlePB with a capsule on its back, in the simulator. The scenario has no place for the capsule, only the line ATTACHED.](../images/screens/ch16-lorry.png)

Turn the ship, and the capsule turns with it. You cannot let it go. In the original, there is no key
for that which works in every ship, since each module has its own. The ships that use attachments,
the Shuttle-A and Atlantis, come in Volume 4, and nineteen flights of the original begin with
something on one of them.

## How we know

**The numbers of the original.** The oracle contains the four functions of the original:
`InitAttachmentToParent`, `SetAttachmentParams`, `UpdatePassive` and `DetachFromParent`. In forty
cases a ship with a random attitude and a random spin takes a load, moves its hold to another place,
and lets go, half of them with a loose hold. The place, the axes and the velocity must be the same:

```rust
/// A ship is caught, carried to another place by an arm, and let go.
#[test]
fn a_load_goes_where_the_original_carries_it() {
    for case in cases(&section("docking", "attached")) {
        let is_loose = case["loose"] == true;
        let hook = point(&case["hook"], false);
        let hold = point(&case["hold"], is_loose);
        let moved = point(&case["moved_hold"], is_loose);
        let parent = Turning {
            attitude: axes(&case["parent"]),
            spin: vector(&case["spin"]),
        };
        let attitude = parent.attitude.inverse() * axes(&case["child"]);
        let grip = hold.grip(&hook, Some(attitude));
        for (hold, name) in [(&hold, "caught"), (&moved, "moved")] {
            let load = hold.frame() * grip;
            assert_near(load.origin, numbers(&case[name]["place"]), 1e-12);
            assert_axes(load.rotation, &case[name]);
        }

        let state = StateVector {
            position: vector(&case["position"]),
            velocity: vector(&case["velocity"]),
        };
        let (state, turning) = carried((state, parent), &(moved.frame() * grip));
        let push = number(&case["push"]) * (parent.attitude * moved.direction);
        let after = &case["released"];
        assert_near(state.position, numbers(&after["position"]), 1e-12);
        assert_near(state.velocity + push, numbers(&after["velocity"]), 1e-12);
        assert_near(turning.spin, numbers(&after["spin"]), 1e-14);
        assert_axes(turning.attitude, after);
    }
}
```

**Following.** A ship turns, burns its engine, and carries a load that burns its own engine, too. In
200 steps the load must not move on the ship by more than a micrometer:

```rust
#[test]
fn a_load_goes_where_its_carrier_goes() {
    let spin = DVec3::new(0.0, 0.0, 0.1);
    let (mut app, ship, [load]) = fleet(spin);
    assert!(hang_on(&mut app, ship, 0, load));
    // Both burn their engines, and only those of the carrier count.
    for it in [ship, load] {
        let mut pilot = app.world_mut().get_mut::<Pilot>(it).expect("a pilot");
        pilot.hold(Control::Fire(Group::Main), 1.0);
    }
    for _ in 0..200 {
        advance(app.world_mut(), 0.1);
        // The hook is one meter below the center of the box.
        let [place, velocity] = from_ship(&app, load, ship);
        assert!(place.distance(DVec3::Y * 3.0) < 1e-6, "{place}");
        // In this left-handed world, `place × spin` is the speed of a place.
        let swing = (DVec3::Y * 3.0).cross(spin);
        assert!(velocity.distance(swing) < 1e-6, "{velocity}");
    }
}
```

**The arm.** A box points somewhere, a hand takes it, and the arm goes up. The box must have turned
with the hand, from the attitude that it had, and not from any other.

**The table.** The equations of Clohessy and Wiltshire give 1664 meters for the push forward and 58
meters for the pushes up and down. The simulation says 1679, and 59 and 58. Most of the difference
is the place of the hold. It is 0.8 meters behind the center of the ship. When the ship points its
nose down to push the capsule forward, the capsule begins 0.8 meters higher, and Chapter 13 has
shown what height does in one revolution.

**All flights.** The test from Volume 1 that loads, saves and loads every scenario of the original
still passes, with the nineteen flights that have a load.

## What it leaves out

- The ship does not feel its load: neither the center of mass, nor the inertia, nor the push at the
  release. If it lets something go that is as heavy as itself, it should fly backward.
- An arm that moves gives its load no velocity. If the arm of a real ship swings and opens its hand,
  it throws.
- The arm has no motors that could be too weak, and it does not bend.
- `attach` can bring a load from anywhere, in no time. Whether the load is near is the question of
  the program that calls it.
- A docked ship cannot be carried. It has to undock first. Two ships cannot carry each other,
  either. The original does not check this.

## Summary

- A load hangs with its hook on a hold. Its place follows from the two points and their directions,
  as with two docking ports.
- The grip, the axes of the load in those of the hold, never changes. If the hold sits on an arm,
  the load moves with it.
- The load is moved after everything else, because it has to see the new state of its carrier.
- The simulator does not add the mass of a load to that of the ship. The program of the ship has to
  do it.
- When it is let go, a load has the velocity of its place, and this includes the swing of a turning
  ship.
- A push up, down or to the side brings a load back after one revolution. A push along the orbit
  does not.
- Two joints and a place for the hand make a triangle, and the angles follow from it.

## Exercises

1. A ship pitches with two degrees per second and lets a load go without a push. The center of the
   load is four meters away from that of the ship. How fast does it leave? Where is it after one
   revolution at an altitude of 400 kilometers, if the swing went along the orbit? *Hint: 6π times
   the velocity, divided by the angular velocity of the orbit.*
2. Where is the true center of mass of a ShuttlePB of 1250 kilograms with the capsule of 5000
   kilograms on its back? The main engines push with 30 kN through the center of the empty ship.
   Which torque would they produce, and what would the ship do? *Hint: Chapter 15.*
3. The function `joints` in this chapter returns something strange if the place is too far away.
   What? Change it so that the caller has to think about this case. Then find the angles for a hand
   that is straight above the shoulder, and for one half a meter in front of it. Can the arm of the
   example reach both places? *Hint: the arc cosine of a number above 1.*
4. `release` pushes only the load. Change it so that ship and load get their shares, as in `undock`.
   How fast do the ShuttlePB and the capsule become if they part with 0.1 m/s? *Hint: the momentum
   of both together stays zero.*
5. Add a second hold to `Lorry.cfg`, below the ship, and hang a second capsule on it. Which line
   does the scenario need for it? Where does the top of this capsule look? *Hint: a hook looks
   against the direction of its hold.*
