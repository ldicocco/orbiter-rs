# Chapter 11 · Scripting with Lua

The scenario *ADI training* begins with a lesson. A text explains the attitude ball, the ball
blinks, the ship turns a little, and the next text comes. Nobody has compiled this lesson. It is a
file with 623 lines, and whoever finds a mistake in it corrects the file and starts again.

![A lesson about the attitude ball in the Shuttle-A. The text at the top and the orange light on the instrument come from a script.](../images/screens/ch11-lesson.png)

In the original a script can be a lesson, an autopilot, a tour through the solar system, or a whole
ship. Its language is Lua, which is small, easy to learn, and made for living inside of other
programs. This chapter gives our program the same language with the same names. At its end the
scripts of the original run here, as they are. One of them flies our Delta-glider.

**In this chapter you will learn:**

- how a script can wait without stopping the world
- how a script gets the world, and how it has to give it back
- how four hundred functions come from Rust to Lua, and what happens to those that are missing
- how to hold a height, and how often one has to look for this
- how to choose between three versions of a language
- what a script must not be able to do

## Waiting

A script says "wait until the altitude is 100 meters". For its author this is one line among others.
For the program it means to stop in the middle of a function, to compute some thousand frames, and
to come back to the same place with everything that the function knew.

![Three frames with one script. The original gives each script a thread and passes the control back and forth. A coroutine does the same without a second thread.](../images/ch11-threads.svg)

The original gives every script a thread of the operating system. A thread can stop anywhere. But
two threads that touch the world at the same time are a disaster, and so two locks pass the control
to the script and back, once in each frame. If a script does not come back within a second when the
program wants to end, its thread is killed.

Lua has something better: *coroutines*. A coroutine is a function that can pause. It calls
`coroutine.yield()`, and whoever has started it goes on. When it is resumed, it continues behind the
`yield`. If you know `async` functions in Rust, you know the idea: they pause at each `.await`.

Every function of the original that waits ends in one that skips a frame. So this is the only one
that has to change:

```lua
-- Everything that waits ends up here. The program resumes the script in the next step.
function proc.skip()
  coroutine.yield()
end

proc.Frameskip = proc.skip
```

All others are loops around it. The function `f` is something to do while one waits:

```lua
local function wait_until(is_over, f, ...)
  while not is_over() do
    if f then
      f(...)
    end
    proc.skip()
  end
end

function proc.wait_simtime(t, f, ...)
  wait_until(function() return oapi.get_simtime() >= t end, f, ...)
end

function proc.wait_simdt(dt, f, ...)
  proc.wait_simtime(oapi.get_simtime() + dt, f, ...)
end
```

The program keeps the coroutine and resumes it once in each step. What the script does between two
pauses happens at one place in the schedule, before the engines work. If there are several scripts,
they run one after the other, always in the same order. There is no lock, because there is nothing
to protect.

```rust
impl Interpreter {
    /// Begins with a script. The first part of it runs in the next step.
    /// C++: `Interpreter::RunChunk`.
    pub fn begin(&mut self, code: &[u8], name: &str) -> mlua::Result<()> {
        let chunk = self.lua.load(code).set_name(name).set_mode(ChunkMode::Text);
        self.trunk = Some(self.lua.create_thread(chunk.into_function()?)?);
        Ok(())
    }

    /// Lets the script work until it waits, and then, if time passes, each of its jobs. If
    /// it makes a mistake, this is its end, but not that of the jobs.
    pub fn step(&mut self, world: &mut World, time_passes: bool) -> mlua::Result<()> {
        if self.has_ended {
            return Ok(());
        }
        self.lua.set_app_data(Worked::default());
        let (trunk, idle) = (&self.trunk, &self.idle);
        let result = lend(&self.lua, Loan::Whole(world), || {
            let result = match trunk {
                Some(trunk) => trunk.resume::<MultiValue>(()).map(drop),
                None => Ok(()),
            };
            Ok((result, idle.call(time_passes)))
        });
        let (result, jobs) = result?;
        self.trunk.take_if(|trunk| !trunk.is_resumable());
        self.jobs = jobs.unwrap_or(0);
        if self.lua.remove_app_data::<Ended>().is_some() {
            (self.trunk, self.jobs, self.has_ended) = (None, 0, true);
            return Ok(());
        }
        result
    }

    /// Whether the script has not ended yet. C++: `Interpreter::IsBusy`.
    pub fn is_busy(&self) -> bool {
        self.trunk.is_some()
    }

    /// How many jobs run in the background.
    pub fn jobs(&self) -> usize {
        self.jobs
    }

    /// Takes away what the script has written.
    pub fn take_lines(&self) -> Vec<Line> {
        let transcript = self.lua.app_data_mut::<Transcript>();
        transcript.map_or_else(Vec::new, |mut it| mem::take(&mut it.0).into())
    }
}
```

A script can also start *jobs* with `proc.bg(f)`. These run beside it, and are coroutines, too. The
autopilots at the end of this chapter are such jobs.

`ch11_terminal` types some lines into a terminal, as a person would do it, and lets a few seconds
pass after each. The number in front is the time of the simulation:

```text
 4 s  > function count(n) for i = n, 1, -1 do print(i) proc.wait_simdt(1) end end
 6 s  > count(3) print('go')
 6 s  3
 7 s  2
 8 s  1
 9 s  go
12 s  > proc.bg(count, 2) print('this does not wait')
12 s  job id=1 (1 jobs)
12 s  2
12 s  this does not wait
13 s  1
```

The first call of `count` waits, and `go` comes three seconds later. The second one is a job, and
the line behind it does not wait.

### Where a coroutine cannot pause

A coroutine of Lua 5.1 can only pause while everything between it and the `yield` is written in Lua.
If a function in C is in between, there is a piece on the stack of the machine that nobody can put
aside. `dofile` is such a function, and so is `pcall`, which catches errors. Scripts use both, with
waiting inside. So we have written them again, in Lua. The second one runs its function in a new
coroutine. When this pauses, it pauses as well:

```lua
-- In Lua 5.1 a function that is called through `pcall` cannot wait. In a coroutine it can:
-- when it pauses, whoever called `pcall` pauses, too, and goes on with it afterwards.
local resume, status = coroutine.resume, coroutine.status
local is_overdue, count_resume = proc.is_overdue, proc.count_resume
proc.count_resume = nil

-- An error, or the news that the script has worked too long without a pause. Nobody can
-- catch the second one.
local function checked(ok, ...)
  if not ok and is_overdue() then
    error((...), 0)
  end
  return ok, ...
end

function coroutine.resume(co, ...)
  count_resume()
  return checked(resume(co, ...))
end

function coroutine.wrap(func)
  local co = coroutine.create(func)
  local function result(ok, ...)
    if not ok then
      error((...), 0)
    end
    return ...
  end
  return function(...)
    return result(coroutine.resume(co, ...))
  end
end

local function go_on(co, ok, ...)
  if ok and status(co) == 'suspended' then
    return go_on(co, coroutine.resume(co, coroutine.yield(...)))
  end
  return ok, ...
end

function pcall(func, ...)
  local co = coroutine.create(function(...) return func(...) end)
  return go_on(co, coroutine.resume(co, ...))
end

function xpcall(func, handler)
  local function result(ok, ...)
    if ok then
      return ok, ...
    end
    return ok, handler(...)
  end
  return result(pcall(func))
end
```

The functions `is_overdue` and `count_resume` belong to the cage for scripts, further down in this
chapter.

What remains are functions that call back, such as `table.sort` with a comparison of your own. A
script that waits in there gets an error, and with a thread it would work:

```text
29 s  > table.sort({2, 1}, function(a, b) proc.skip() return a < b end)
29 s  attempt to yield across metamethod/C-call boundary
```

We have not found anybody who waits while sorting.

## The world on loan

A script reads and changes ships. To do so its functions need the `World`, and Rust has only one
`&mut World` at a time. Nobody can put it into a variable of Lua and keep it there, and that is
good. What would a script do with it after the end of the flight?

So the world is lent. `mlua`, the library that connects Rust with Lua, has a *scope* for this. An
object that is made in a scope is only valid until its end. If somebody has hidden it in a table and
uses it later, they get an error and not a dead pointer:

```rust
/// The world, for as long as somebody lends it to a script.
struct Here(AnyUserData);

fn here(lua: &Lua) -> mlua::Result<AnyUserData> {
    let here = lua.app_data_ref::<Here>();
    let here = here.map(|here| here.0.clone());
    here.ok_or_else(|| Error::runtime("there is no flight yet"))
}

/// Whether there is a world at the moment.
pub(crate) fn has_world(lua: &Lua) -> bool {
    lua.app_data_ref::<Here>().is_some()
}

/// Lets a function that a script has called look at the world, or change it.
pub(crate) fn with_world<R>(
    lua: &Lua,
    act: impl FnOnce(&mut World) -> R,
) -> mlua::Result<R> {
    let changed = here(lua)?.borrow_mut_scoped(act);
    changed.map_err(|error| match error {
        Error::UserDataBorrowMutError => {
            Error::runtime("nothing can change while a flight is saved")
        }
        other => other,
    })
}

/// Lets such a function only look at the world.
pub(crate) fn see_world<R>(
    lua: &Lua,
    look: impl FnOnce(&World) -> R,
) -> mlua::Result<R> {
    here(lua)?.borrow_scoped(look)
}

/// How somebody lends the world to a script.
pub(crate) enum Loan<'a> {
    /// The script can change it.
    Whole(&'a mut World),
    /// The script can only look at it.
    Glance(&'a World),
    /// There is no world.
    Nothing,
}

/// Lends the world to a script. When `act` returns, nobody in Lua can reach it any more.
fn lend<R>(
    lua: &Lua,
    world: Loan,
    act: impl FnOnce() -> mlua::Result<R>,
) -> mlua::Result<R> {
    lua.scope(|scope| {
        let here = match world {
            Loan::Whole(world) => scope.create_any_userdata_ref_mut(world)?,
            Loan::Glance(world) => scope.create_any_userdata_ref(world)?,
            Loan::Nothing => return act(),
        };
        lua.set_app_data(Here(here));
        let result = act();
        lua.remove_app_data::<Here>();
        result
    })
}
```

One problem is left. The interpreter is a component of an entity, so it is a part of the world that
it gets. A thing cannot hold what holds it. We take it out for the time of its step, and put it back
afterwards:

```rust
/// Does something with a script and the world. For so long the script is not in the world,
/// because it gets the world. Whatever it writes, and its mistakes, go to its lines.
fn take<R: Default>(
    world: &mut World,
    entity: Entity,
    act: impl FnOnce(&mut Interpreter, &mut World) -> mlua::Result<R>,
) -> mlua::Result<R> {
    let script = world.get_mut::<Script>(entity);
    let interpreter = script.and_then(|mut script| script.interpreter.take());
    let Some(mut interpreter) = interpreter else {
        return Ok(R::default());
    };
    let result = act(&mut interpreter, world);
    // It can have deleted its own ship.
    if let Some(mut script) = world.get_mut::<Script>(entity) {
        for line in interpreter.take_lines() {
            script.write(line);
        }
        if let Err(error) = &result {
            script.complain(explain(error));
        }
        script.interpreter = Some(interpreter);
    }
    result
}
```

`Interpreter` and `World` both know how to be moved, and no line of this needs `unsafe`. The comment
in the middle is about a real case: a script can delete the ship to which it belongs. Then there is
no place to put the interpreter back, and it ends here.

## Four hundred functions

The interface of the original has 603 functions, 208 of them in the table `oapi` for the simulation
and 276 for a ship. In C++ each one looks like this:

```cpp
int Interpreter::v_get_mass (lua_State *L)
{
    static const char *funcname = "get_mass";
    AssertMtdMinPrmCount(L, 1, funcname);
    VESSEL *v = lua_tovessel_safe(L, 1, funcname);
    lua_pushnumber (L, v->GetMass());
    GetInterpreter(L)->term_echo(L);
    return 1;
}
```

It takes its arguments from a stack, puts its results there, and says how many there are. With all
its comments the interface has more than 20,000 lines.

In Rust the types can do this work. `mlua` has two traits, `FromLua` and `IntoLua`, for values that
come and go, and it knows numbers, texts, lists and tuples already. We add our own, such as a
vector, which in Lua is a table with three names:

```rust
/// A vector. In Lua it is a table with the fields `x`, `y` and `z`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Vector(pub(crate) DVec3);

impl IntoLua for Vector {
    fn into_lua(self, lua: &Lua) -> mlua::Result<Value> {
        let table = lua.create_table_with_capacity(0, 3)?;
        for (name, part) in ["x", "y", "z"].into_iter().zip(self.0.to_array()) {
            table.raw_set(name, part)?;
        }
        Ok(Value::Table(table))
    }
}

impl FromLua for Vector {
    fn from_lua(value: Value, lua: &Lua) -> mlua::Result<Self> {
        let table = value
            .as_table()
            .ok_or_else(|| expected("a vector", &value))?;
        let vector = vector_in(table, lua)?.ok_or_else(|| expected("a vector", &value));
        vector.map(Self)
    }
}
```

A function is then a closure with typed arguments. One helper gives all of them the same good
manners. If something is wrong, it says in which line of the script, in which function and with
which argument:

```rust
/// A table of Lua that gets its functions from Rust.
pub(crate) struct Functions<'a> {
    lua: &'a Lua,
    /// How a script writes the table, such as `oapi`.
    name: &'static str,
    table: Table,
}

impl<'a> Functions<'a> {
    pub(crate) fn new(lua: &'a Lua, name: &'static str, table: Table) -> Self {
        Self { lua, name, table }
    }

    /// Adds a function. Its arguments and its results are values of Rust, and `mlua`
    /// translates them.
    pub(crate) fn add<A: FromLuaMulti, R: IntoLuaMulti>(
        &self,
        name: &str,
        function: impl Fn(&Lua, A) -> mlua::Result<R> + Send + 'static,
    ) -> mlua::Result<&Self> {
        let full = match self.name {
            "" => name.to_owned(),
            table => format!("{table}.{name}"),
        };
        let function = self.lua.create_function(move |lua, values: MultiValue| {
            A::from_lua_multi(values, lua)
                .and_then(|arguments| function(lua, arguments))
                .map_err(|error| blame(lua, &full, &error))
        })?;
        self.table.set(name, function)?;
        Ok(self)
    }
}

/// The file and the line of a script, as they stand in front of a mistake.
pub(crate) fn place(debug: &Debug) -> String {
    let file = debug.source().short_src.map(Cow::into_owned);
    let place = file.zip(debug.current_line());
    place.map_or_else(String::new, |(file, line)| format!("{file}:{line}: "))
}

/// The line in which the script has called the function that is running.
pub(crate) fn caller(lua: &Lua) -> String {
    lua.inspect_stack(1, place).unwrap_or_default()
}

/// Says in which line of the script something went wrong, and in which function.
/// C++: `luaL_error`.
pub(crate) fn blame(lua: &Lua, function: &str, error: &Error) -> Error {
    let place = caller(lua);
    let problem = match error {
        Error::BadArgument { pos, cause, .. } => {
            format!("argument {pos}: {}", explain(cause))
        }
        other => explain(other),
    };
    // Lua has another opinion about what is outside of a script.
    if problem.starts_with(&place) && !place.is_empty() {
        return Error::runtime(problem);
    }
    Error::runtime(format!("{place}{function}: {problem}"))
}
```

What is left is often only a list. These are the clocks:

```rust
/// A question about time, which has no arguments.
type Question = fn(&World) -> f64;

const QUESTIONS: [(&str, Question); 7] = [
    ("get_simtime", |world| clock(world).now()),
    ("get_simstep", |world| clock(world).step()),
    ("get_simmjd", |world| clock(world).date()),
    ("get_tacc", |world| clock(world).warp()),
    ("get_systime", |world| elapsed(world).sum),
    ("get_sysstep", |world| elapsed(world).step),
    ("get_sysmjd", |_| {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        utc_to_tt(unix_to_utc(since.map_or(0.0, |since| since.as_secs_f64())))
    }),
];

fn clock(world: &World) -> &Clock {
    world.resource()
}

fn elapsed(world: &World) -> Elapsed {
    world.get_resource().copied().unwrap_or_default()
}

pub(super) fn add(oapi: &Functions) -> mlua::Result<()> {
    for (name, question) in QUESTIONS {
        oapi.add(name, move |lua, ()| see_world(lua, question))?;
    }
    oapi.add("time2mjd", |lua, time: f64| {
        see_world(lua, |world| {
            let clock = clock(world);
            clock.date() + (time - clock.now()) / DAY
        })
    })?;
    oapi.add("set_tacc", |lua, warp: f64| {
        with_world(lua, |world| {
            // During a film the film decides.
            if !decides_warp(world) {
                let [lowest, highest] = orbiter_core::time::SimClock::WARP_LIMITS;
                let warp = warp.clamp(lowest, highest);
                world.resource_mut::<Clock>().set_warp(warp, 0.0);
            }
        })
    })?;
    oapi.add("set_simmjd", |lua, (date, moves): (f64, Option<u32>)| {
        let moves = moves_of(moves.unwrap_or(0))?;
        with_world(lua, |world| jump(world, date, moves))
    })?;
    oapi.add("set_pause", |lua, is_on: bool| {
        with_world(lua, |world| {
            let mut requests = world.resource_mut::<Requests>();
            requests.add(Request::Pause(is_on));
        })
    })?;
    // Whoever asks is running.
    oapi.add("get_pause", |_, ()| Ok(false))?;
    Ok(())
}
```

Reading and writing need no detour. The script has the world, nobody else is working, and what it
writes counts for the rest of the step. This is also why it has its place before the engines: the
levers that it moves are read afterwards.

### Things that a script can hold

`vessel.get_handle('GL-01')` gives a *handle*: something that a script can keep, compare and give
back, but not look into. In the original this is an address in memory. If the ship does not exist
any more, a script that uses the handle can crash the program. Ours is the number of an entity:

```rust
/// Something that a script can hold in its hand and give back, but not look into: a ship, a
/// planet, a tank or an engine. C++: `OBJHANDLE`, `THRUSTER_HANDLE` and many others.
///
/// In Lua it is a *light userdata*, which is a number that looks like an address. The
/// original has real addresses there. We have the number of an entity, and nobody ever
/// follows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Handle(pub(crate) u64);

impl From<Entity> for Handle {
    fn from(entity: Entity) -> Self {
        Self(entity.to_bits())
    }
}

impl TryFrom<Handle> for Entity {
    type Error = Error;

    fn try_from(handle: Handle) -> mlua::Result<Self> {
        let entity =
            Self::try_from_bits(handle.0).filter(|_| handle.0 < Handle::OTHERS);
        entity.ok_or_else(|| Error::runtime("this is not the handle of an object"))
    }
}
```

An entity has a number for its place and one that says how often the place has been used. So the
handle of a deleted ship never means its successor. It means nothing, and the script gets an error.

### What is not there

We do not have all of the functions. Some belong to pictures that a script draws, others to engines
that appear in flight. `appb_names` counts:

```text
table     here  missing
oapi       141       68
v          207       85
vi          28        0
vessel       5        0
proc        13        0
term         2        0
vec         10        0
mat          5        0
bit         12        0
together   395      153  (without vi)
```

140 of the 208 names in `oapi` are there, one is new, and a ship has some words more, because the
Delta-glider and the Shuttle-A have their own. A missing name is not a mystery. The list with the
reasons is a part of the program:

```text
17 s  > v:get_mas()
17 s  line:1: attempt to call method 'get_mas' (a nil value)
19 s  > v:add_pointlight()
19 s  line:1: v.add_pointlight is not there yet: it needs lights that a script puts on a ship
```

The first line is a typing error, and Lua's own message. The second one is a function of the
original that needs something we do not have. Whoever has written the script knows what to do. A
test reads the tables in the C++ files and compares: every name of the original must be either in
our tables or in the list. Appendix B shows all of them.

## An autopilot

Now a script of our own. It shall hold a height with the hover engines, and we know from
Volume 2, Chapter 8 how such a thing is made. An acceleration in proportion to what is missing is a *spring*.
One against the speed is a *damper*. Together with the weight:

$$
a = g + k_p\thinspace (h_0 - h) - k_d\thinspace \dot h .
$$

```lua
-- The hover engines give at most this acceleration at the moment, in m/s².
function strongest(v)
  local thrust = 0
  for i = 0, v:get_groupthrustercount(THGROUP.HOVER) - 1 do
    thrust = thrust + v:get_thrustermax(v:get_groupthruster(THGROUP.HOVER, i))
  end
  return thrust / v:get_mass()
end

-- Goes to a height above the mean radius and stays there. For each meter that is missing it
-- wants an acceleration of `spring`, and for each meter per second against the motion one
-- of `damper`.
function hover(goal, spring, damper)
  local v = vessel.get_focusinterface()
  local body = v:get_gravityref()
  v:set_navmode(NAVMODE.HLEVEL)
  while true do
    local missing = goal - v:get_altitude()
    local climb = v:get_groundspeedvector(REFFRAME.HORIZON).y
    local distance = oapi.get_size(body) + v:get_altitude()
    local weight = GGRAV * oapi.get_mass(body) / distance ^ 2
    local wanted = weight + spring * missing - damper * climb
    v:set_thrustergrouplevel(THGROUP.HOVER, wanted / strongest(v))
    proc.skip()
  end
end
```

The first function asks all hover engines what they can do at most, and divides by the mass. So the
script works for every ship that has some, and it does not mind that the ship becomes lighter.
`REFFRAME.HORIZON` asks for the speed in a frame whose y axis points up.

`ch11_autopilot` hangs a Delta-glider over the Moon and lets it go up by 20 meters, with
$k_p = 0.25$ and without and with a damper:

```text
20 m up:  spring alone  with a damper
   0 s         0.00 m         0.00 m
   5 s        36.48 m        14.19 m
  10 s        54.91 m        19.18 m
  15 s        32.82 m        19.90 m
  20 s         0.07 m        19.99 m
  25 s        41.21 m        20.00 m
  30 s        56.43 m        20.00 m
  35 s        31.12 m        20.00 m
  40 s         0.25 m        20.00 m
  45 s        43.52 m        20.00 m
  50 s        58.23 m        20.00 m
  55 s        32.42 m        20.00 m
  60 s        -0.67 m        20.00 m
```

![The height over a minute. With the spring alone the ship swings between 0 and more than 55 meters. With a damper it arrives after 15 seconds and stays.](../images/ch11-hover.svg)

The spring alone never comes to rest. That it swings is no surprise. But a pendulum that begins 20
meters below its middle ends 20 meters above it, at 40 meters, and our ship flies to 55. The reason
is the Moon. At the goal the ship is as fast as it will ever be: $20 \cdot \sqrt{0.25} = 10$ meters
per second. Above the goal the spring wants to pull down. The engines can only push up, and what
they can do for it is to push less. At 6.5 meters above the goal the spring asks for the whole
gravity of the Moon, 1.62 m/s², and the engines are off. More is not to be had. From there the ship
flies like a stone and rises another 27 meters. Then it is 54 meters high.

With $k_d = 2\sqrt{k_p} = 1$ the ship comes to its goal as fast as it can without overshooting. This
is *critical damping*. The engines are never off on the way, and so nobody notices that they cannot
pull.

### How often one has to look

Look at the first experiment again. After 10, 30 and 50 seconds, near the top of each swing, the
height is 54.91, 56.43 and 58.23 meters. The swings grow. A spring does not do this. The script does
it, because it looks once in a step and then the engines do the same until the next look. They
always react to something that is a little old. A pull that comes late gives energy to a swing.

With a damper this does not matter, as long as the step is short. How short? Take the damper alone.
In a step $\Delta t$ it changes the speed by $-k_d\thinspace \dot h\thinspace \Delta t$, so that

$$
\dot h_\text{new} = (1 - k_d\thinspace \Delta t)\thinspace \dot h .
$$

If $k_d\thinspace \Delta t$ is a half, the speed is halved in each step. If it is one, the ship stops at
once. Between one and two it brakes too much and goes backward, a bit slower than before. Beyond two
it goes backward *faster* than before, and that is the end:

$$
k_d\thinspace \Delta t < 2 .
$$

The program lets the ship rise by one meter with longer and longer steps, and looks how far it is
from its goal in the third minute:

```text
1 m up, one look in every step:
 0.02 s:    0.000 m from the goal
  0.1 s:    0.000 m from the goal
  0.5 s:    0.000 m from the goal
    1 s:    0.000 m from the goal
  1.5 s:    0.000 m from the goal
  1.9 s:    0.000 m from the goal
  2.1 s:    0.860 m from the goal
  2.5 s:   10.426 m from the goal
    3 s:   31.709 m from the goal
```

The limit is as sharp as the formula says. With 1.9 seconds the ship stands still, with 2.1 it
begins to swing, and with 3 seconds it is 30 meters away. (Where the swings grow, every rounding
error grows with them. So your computer may print other numbers in the last three lines.) That the
spring does not change the limit is not obvious. Exercise 2 is about it.

![The way to the goal with two scripts. The one that looks every half second arrives. The one that looks every 2.1 seconds swings more and more, but at the moments when it looks, almost nothing is missing.](../images/ch11-looks.svg)

This picture is worth a second look. The dots are the moments at which the script looks. At the
beginning of the trouble it sees almost nothing of it: at every look the height is nearly right, and
only the speed is not. Between the looks the ship goes up and down. If an autopilot tells you that
all is well, ask how often it looks.

A frame at normal speed lasts a sixtieth of a second. With a time warp of 100 it lasts 1.7 seconds,
with 1000 it is 17, and no autopilot of this kind survives that. The original has the same problem.
A script can ask for the length of the step with `oapi.get_simstep()`, and slow the time down with
`oapi.set_tacc(10)`. A ship can also say how often it wants to be asked. This is the `LongestStep`
of the last chapter, and we need it again soon.

## Which Lua?

The original uses Lua 5.1, from the year 2006. `mlua` can use this one, *LuaJIT*, which speaks the
same language and translates it into machine code while it runs, or Lua 5.4 from 2020. We tried all
three.

| | Lua 5.1 | LuaJIT 2.1 | Lua 5.4 |
|---|---|---|---|
| 20 million times `math.sin` and some arithmetic | 0.59 s | 0.28 s | 0.54 s |
| 5 million calls of a function in Rust | 0.105 s | 0.083 s | 0.093 s |
| `arg` in functions with any number of arguments | yes | no | no |
| `math.mod`, `string.gfind` | yes | no | no |
| `unpack`, `table.getn`, `setfenv`, `loadstring` | yes | yes | no |
| `6 / 2` prints | `3` | `3` | `3.0` |
| a variable with the name `goto` | yes | yes | no |
| can wait inside of `pcall` | no | yes | yes |
| bits of a handle | 64 | 47 | 64 |

The scripts that come with the original do not decide it. Only one of them uses `arg`, and that is
the one which we have written again. All others would run with each of the three. But we do not only
want these. For many years people have written scripts for 5.1, and nobody will go through them.

The speed does not decide it either. A script that flies a ship makes some dozen calls in each
frame. One call takes 20 nanoseconds, with every version. This is a thousandth of a thousandth of a
frame for each.

So it is Lua 5.1. The strongest argument for the others was the waiting inside of `pcall`, and you
have seen that this costs some fifty lines. LuaJIT has two more arguments against it: our handles
are too long for it, and programs that make machine code while they run need a special permission on
macOS (Chapter 14).

## In a cage

A script comes from the internet and runs on your computer. The original opens the whole library of
Lua for it, with `os.execute` and `os.remove`, and adds a library for folders. A lesson about the
attitude ball could delete your photographs.

A cage needs three walls. The first one is around the files. A script can read everything in the
installation, and nothing else. What it writes goes into a folder of its own, under the same names.
If it reads such a file again, it gets its own version:

```rust
/// The files that a script can reach. By default there are none.
#[derive(Clone, Debug, Default)]
pub struct Cage {
    /// A script can read everything in here, but change nothing.
    pub orbiter: Option<Installation>,
    /// Whatever it writes goes into this folder, with the same names as in the
    /// installation. When it reads a file again, it gets its own.
    pub own: Option<PathBuf>,
}

/// The largest file that a script can read or write, in bytes.
const LARGEST: u64 = 16 << 20;

/// The parts of a path, if it leads nowhere out of the folder where it begins.
fn steps(path: &str) -> Option<Vec<&str>> {
    let steps = path.split(['/', '\\']);
    let steps = steps.filter(|name| !name.is_empty() && *name != ".");
    // On Windows a name with a colon can be another disk.
    let is_harmless = |name: &str| name != ".." && !name.contains(':');
    steps
        .map(|name| is_harmless(name).then_some(name))
        .collect()
}

impl Cage {
    /// Reads a file: that of the script if it has one with this name, or that of the
    /// installation.
    pub(crate) fn read(&self, path: &str) -> Option<Vec<u8>> {
        let path = steps(path)?.join("/");
        let own = self.own.as_ref().map(Installation::new);
        let folders = own.iter().chain(&self.orbiter);
        let mut files = folders.filter_map(|folder| folder.find(&path).ok());
        let file = files.find(|file| file.is_file())?;
        let size = fs::metadata(&file).ok()?.len();
        (size <= LARGEST).then(|| fs::read(file).ok()).flatten()
    }

    /// Where a script writes a file with this name.
    pub(crate) fn target(&self, path: &str) -> Option<PathBuf> {
        let steps = steps(path).filter(|steps| !steps.is_empty())?;
        Some(self.own.as_ref()?.join(steps.iter().collect::<PathBuf>()))
    }

    /// Deletes a file that a script has written.
    fn remove(&self, path: &str) -> Result<(), String> {
        let own = self.target(path).filter(|file| file.is_file());
        let own = own.ok_or_else(|| format!("{path}: the script has no such file"))?;
        fs::remove_file(own).map_err(|error| format!("{path}: {error}"))
    }
}
```

Everything dangerous in the library is replaced by a function that says so. `load` and its relatives
only take text: Lua also has a format for translated programs, which it does not check, and with
which a clever person gets out of every cage.

The second wall is around time. Lua can call a *hook* after a number of instructions. Ours counts
them, and stops a script that works for too long without a pause:

```rust
/// How many instructions a script has worked without a pause.
#[derive(Default)]
struct Worked(u32);

/// So many instructions are possible between two pauses. It takes about a tenth of a
/// second.
const PATIENCE: u32 = 10_000_000;
/// How often somebody looks.
const GLANCE: u32 = 10_000;
/// Every coroutine counts for itself, and nobody looks at one that is shorter. So it
/// counts as this many instructions when a script goes on with one.
const RESUME: u32 = 1_000;

const TOO_LONG: &str = "the script works without a pause, call proc.skip()";

fn is_overdue(lua: &Lua) -> bool {
    lua.app_data_ref::<Worked>()
        .is_some_and(|worked| worked.0 > PATIENCE)
}

/// Counts more instructions. The answer is whether these are too many.
fn count(lua: &Lua, instructions: u32) -> bool {
    if let Some(mut worked) = lua.app_data_mut::<Worked>() {
        worked.0 = worked.0.saturating_add(instructions);
    }
    is_overdue(lua)
}

/// Stops a script that works too long. It counts instructions and not seconds, so that the
/// same script stops at the same place on every computer.
fn limit(lua: &Lua) -> mlua::Result<()> {
    lua.set_app_data(Worked::default());
    let triggers = HookTriggers::new().every_nth_instruction(GLANCE);
    lua.set_global_hook(triggers, |lua, debug| {
        if count(lua, GLANCE) {
            return Err(Error::runtime(format!("{}{TOO_LONG}", place(debug))));
        }
        Ok(VmState::Continue)
    })
}
```

Lua begins to count anew in every coroutine. A script that starts one very short coroutine after the
other would never be noticed. That is why each start, and each time that a coroutine goes on, counts
as a thousand instructions.

To look at the clock would be easier than to count. But then the same script would be stopped on one
computer and not on another. The third wall is a limit for the memory, 64 megabytes, and it is a
line in the constructor. Lua does not count what is in an open file, so a script can only have 16 of
them at once. This is how it looks from inside:

```text
21 s  > os.execute('ls')
21 s  line:1: os.execute: a script cannot do this here
23 s  > print(io.open('../../secret.txt'))
23 s  nil	../../secret.txt: No such file or directory
25 s  > while true do end
25 s  line:1: the script works without a pause, call proc.skip()
27 s  > x = string.rep('x', 1e9)
27 s  the script needs too much memory
```

There is a hole in the second wall. Searching for a pattern in a text is one instruction, and with
the right pattern it takes years. Exercise 4 finds one. Such a script stops the program, but it does
not get out.

The cage has a second use. Our simulation is reproducible, and a script must not spoil this.
`math.random` therefore begins with the same number in every flight, unless the script says
something else. The order of the scripts is fixed. What remains are the functions that ask for the
real time. A script that uses them knows what it does.

## A ship that is a script

A class file with `Module = ScriptVessel` and `Script = …` makes a ship whose program is a script.
If the script has functions with certain names, the program calls them: `clbk_setclasscaps` to
describe the ship, `clbk_prestep` in every step, `clbk_consumebufferedkey` for a key. This fits well
with the last chapter. A module there had three functions, one that says what a ship is made of, one
that equips it, and one that writes its lines into a scenario. For a script they are always the same
three, and they ask Lua:

```rust
/// Adds ships whose program is a script.
pub(crate) fn plugin(app: &mut App) {
    app.add_ship(Module {
        design: Some(|brief| design(&Source::read(brief.config)?, brief)),
        rig: |ship, notes| rig(ship, notes, Source::read),
        write,
        needs_file: true,
        ..Module::new(MODULE)
    })
    .add_observer(part)
    .add_systems(
        SimStep,
        (
            before.in_set(Moment::Steer).before(air_pilot::tell),
            after.in_set(Moment::Watch),
        ),
    );
}
```

There was one difficulty. Our program wants the design of a ship before the ship exists, for example
to show its picture in the Launchpad. The script describes it when it is created, and keeps the
numbers of the engines in its variables. So we run every script twice: once without a world, only to
listen to what it says, and once more when the ship is there. The numbers are the same both times,
because the parts are counted in the order in which the script names them.

A wing is stranger. In the original one hands over a function which says how much lift there is at
an angle and a speed. Our wings are tables (Volume 3, Chapter 3), because tables can be compared,
drawn and used without asking anybody. So we do what engineers do with a wing that they do not
understand. We put it into a wind tunnel:

```rust
/// A wing in a wind tunnel: its coefficients at many angles and at many speeds. This is for
/// a wing that somebody knows only as a function.
// New: the original asks the function in every step.
#[derive(Clone, Debug, PartialEq)]
pub struct Tunnel {
    /// For every speed, the coefficients at every whole degree from −180 to 180.
    runs: Vec<Vec<Coefficients>>,
}

impl Tunnel {
    /// The speeds of the wind. They are close together where shock waves begin.
    const MACHS: [f64; 24] = [
        0.0, 0.3, 0.5, 0.6, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0, 1.05, 1.1, 1.15, 1.2,
        1.3, 1.5, 2.0, 3.0, 5.0, 8.0, 12.0, 20.0, 30.0,
    ];

    /// Measures a wing. The function gets an angle in radians and a Mach number, and its
    /// first mistake ends the experiment.
    pub fn measure<E>(
        wing: impl Fn(f64, f64) -> Result<Coefficients, E>,
    ) -> Result<Self, E> {
        /// A little less than half a turn: at −180 degrees exactly, some functions look
        /// for a row before the first one of their tables.
        const END: f64 = PI - 1e-9;
        let run = |&mach: &f64| {
            let angles = (-180..=180).map(|degrees| f64::from(degrees).to_radians());
            angles
                .map(|angle| wing(angle.clamp(-END, END), mach))
                .collect()
        };
        let runs = Self::MACHS.iter().map(run).collect::<Result<_, _>>()?;
        Ok(Self { runs })
    }

    /// The coefficients between the measured ones, which change evenly.
    pub fn at(&self, angle: f64, mach: f64) -> Coefficients {
        let place = (angle.to_degrees() + 180.0).clamp(0.0, 360.0);
        let next = Self::MACHS.partition_point(|&other| other < mach);
        let next = next.clamp(1, Self::MACHS.len() - 1);
        let [low, high] = [next - 1, next].map(|run| {
            let run = &self.runs[run];
            let first = (place as usize).min(run.len() - 2);
            run[first].toward(run[first + 1], place - first as f64)
        });
        let [slow, fast] = [next - 1, next].map(|run| Self::MACHS[run]);
        // Nobody has measured what is beyond the ends.
        low.toward(high, ((mach - slow) / (fast - slow)).clamp(0.0, 1.0))
    }
}

impl Coefficients {
    /// A part of the way from these coefficients to others.
    fn toward(self, other: Self, part: f64) -> Self {
        let mix = |from: f64, to: f64| from + (to - from) * part;
        Self {
            lift: mix(self.lift, other.lift),
            drag: mix(self.drag, other.drag),
            moment: mix(self.moment, other.moment),
        }
    }
}

/// How somebody has written down what a wing does.
#[derive(Clone, Debug, PartialEq)]
pub enum Section {
    /// As a table for lift and moment, and a formula for the drag.
    Formula(Profile),
    /// As measurements for everything.
    Measured(Arc<Tunnel>),
}

impl Section {
    /// The coefficients at an angle in radians and a Mach number.
    pub fn at(&self, angle: f64, mach: f64) -> Coefficients {
        match self {
            Self::Formula(profile) => profile.at(angle, mach),
            Self::Measured(tunnel) => tunnel.at(angle, mach),
        }
    }
}

impl From<Profile> for Section {
    fn from(profile: Profile) -> Self {
        Self::Formula(profile)
    }
}

impl From<Tunnel> for Section {
    fn from(tunnel: Tunnel) -> Self {
        Self::Measured(Arc::new(tunnel))
    }
}
```

It is asked at 361 angles and 24 speeds, and between them the line is straight. For a wing whose
table we know, the tunnel finds the lift again to nine digits.

> [!NOTE]
> **Different from the original.** There the function is asked in every step, and it also gets the
> Reynolds number, which says how thick the air is for this wing. In our tunnel it is always the one
> of a glider that lands. The scripts that we know do not use it.

### Four rotors

![The Quadcopter hovers in front of the Vehicle Assembly Building. In the terminal at the left, somebody has typed the height and the heading.](../images/screens/ch11-terminal.png)

The original has a small helicopter with four rotors. There it is a program in C++, with some
functions for scripts. We have turned this around. Here the whole ship is a script of 222 lines, and
it is a good example of what a script can be.

It has no engines, as far as the simulator knows. In every step the script computes the force of
each rotor from the density of the air, and pushes. Two rotors turn to the left and two to the
right. If all are equally fast, nothing turns the ship. To turn the nose, one pair becomes faster
and the other one slower, so that the lift stays the same. In the last chapter the four paddles of
the sail did the same thing.

```lua
-- The rotors, and the way in which each of them turns: 1 is to the left.
local ROTORS = {
    {pos = _V(-0.4, 0.15,  0.4), spin =  1}, -- in front, left
    {pos = _V( 0.4, 0.15,  0.4), spin = -1}, -- in front, right
    {pos = _V(-0.4, 0.15, -0.4), spin = -1}, -- behind, left
    {pos = _V( 0.4, 0.15, -0.4), spin =  1}, -- behind, right
}
local UP = _V(0, 1, 0)

-- The force of a rotor, in newtons. The air pushes it up, and holds it back while it
-- turns: this turns the ship the other way.
local function force_of(rotor, throttle, density)
    local lift = vec.mul(UP, 8.0 * density * throttle)
    local back = vec.crossp(UP, vec.unit(rotor.pos))
    return vec.add(lift, vec.mul(back, 0.5 * throttle * rotor.spin))
end
```

To fly forward it has to lean forward. So one loop sits inside another. The outer one looks at the
speed and decides how far to lean. The inner one looks at the angle and decides how much the rotors
at the front and at the back have to do. An inner loop must be much faster than the outer one, and
this one is very fast: the ship has a mass of two kilograms, and a small difference between the
rotors turns it within an instant. Its $k_d$ is about 38 per second. Our formula says that it has to
be asked at least every $2/38 = 0.05$ seconds. With a frame of a thirtieth of a second it flies.
With a time warp of 10 it would turn over at once. So it says `LongestStep(0.02)`, and it flies with
every warp.

The script also has functions that do not begin with `clbk_`. These become words of the ship:

```lua
-- What other scripts can say to this ship: `v:set_alt(50)`. Angles are in degrees, and
-- nothing, or nil, gives the control back to the pilot.
function set_alt(altitude)
    hold.altitude, hold.climb = altitude, nil
end

function set_vspd(speed)
    hold.climb, hold.altitude = speed, nil
end

function set_course(course, speed)
    hold.course = course and course * RAD
    hold.speed = speed or hold.speed
end

function set_hspd(speed)
    hold.speed = speed
end

function set_heading(heading)
    hold.heading, hold.follows = heading and heading * RAD, false
end

function set_autoheading(follows)
    hold.follows = follows and follows ~= 0
end

function set_directmode(is_direct)
    direct = is_direct and is_direct ~= 0
end
```

Now everybody can say `v:set_alt(50)`, in a terminal or in another script. Each script has a Lua of
its own, and a table of one means nothing to the other. So such a call packs its arguments into
values of Rust, goes through the world, and is unpacked on the other side.

## The autopilot of the Delta-glider

In Chapter 2 one instrument on the panel of the Delta-glider had nobody behind it: the autopilot for
the atmosphere, with its three numbers. The reason was that its program is a script. The file is
`Script/DG/aap.lua`, and the instrument only types into a terminal that nobody sees. If you set the
altitude to 3000 meters and press the button beside it, the ship writes `aap.alt(3000)`.

We can do the same now. The panel changes a component, and a system types what is new:

```rust
/// The file with the autopilot, in the folder `Script` of the original.
pub(crate) const FILE: &str = "DG/aap";

/// The script that flies a ship, and what the pilot has told it last.
#[derive(Component)]
struct Hired {
    script: Entity,
    told: AirPilot,
}

/// What somebody would type to change something, and nothing to turn it off.
fn line(pilot: &AirPilot, goal: Goal) -> String {
    let (word, value) = match goal {
        Goal::Altitude => ("alt", pilot.value(goal)),
        Goal::Speed => ("spd", pilot.value(goal)),
        Goal::Heading => ("hdg", pilot.value(goal).to_degrees()),
    };
    let value = if pilot.is_on(goal) {
        value.to_string()
    } else {
        String::new()
    };
    format!("aap.{word}({value})")
}

/// Types what the pilot has changed on the panel. The first change starts the script.
/// C++: `AAP::SetValue`, `AAP::SetActive`.
pub(crate) fn tell(world: &mut World) {
    let mut ships = world.query::<(Entity, &AirPilot, Option<&Hired>)>();
    let changed = ships.iter(world).filter_map(|(ship, pilot, hired)| {
        // Somebody can have ended the script, and a new one knows nothing.
        let hired = hired.filter(|hired| world.get::<Script>(hired.script).is_some());
        let old = hired.map_or_else(AirPilot::default, |hired| hired.told);
        let has_changed = |goal: &Goal| {
            let [old, new] = [&old, pilot].map(|it| (it.is_on(*goal), it.value(*goal)));
            // A number counts only while the autopilot holds it.
            old.0 != new.0 || new.0 && old.1 != new.1
        };
        let goals: Vec<_> = Goal::ALL.into_iter().filter(has_changed).collect();
        let script = hired.map(|hired| hired.script);
        (!goals.is_empty()).then_some((ship, *pilot, script, goals))
    });
    for (ship, pilot, script, goals) in changed.collect::<Vec<_>>() {
        if is_playing(world, ship) {
            continue;
        }
        let script = script.unwrap_or_else(|| {
            let name = world.get::<Name>(ship).map_or("", Name::as_str);
            let name = format!("{name} autopilot");
            scripts::open_for(world, &name, Some(ship))
        });
        if let Some(mut script) = world.get_mut::<Script>(script) {
            for goal in goals {
                script.enter(&line(&pilot, goal));
            }
        }
        let told = pilot;
        world.entity_mut(ship).insert(Hired { script, told });
    }
}

/// Without its ship, the script has nothing to do.
fn dismiss(ship: On<Remove<Hired>>, hired: Query<&Hired>, mut commands: Commands) {
    if let Ok(hired) = hired.get(ship.entity) {
        commands.entity(hired.script).try_despawn();
    }
}
```

And the script flies. `ch11_glider` starts at 3000 meters and asks for 5000 meters and 250 m/s.
After 200 seconds it asks for the heading 180:

```text
 time altitude     speed  heading     bank
  0 s    3000 m   200.0 m/s    90.0°     0.0°
 20 s    3710 m   250.0 m/s    90.2°     0.0°
 40 s    4403 m   250.0 m/s    90.3°     0.0°
 60 s    4739 m   250.0 m/s    90.5°     0.0°
 80 s    4887 m   250.0 m/s    90.7°    -0.1°
100 s    4952 m   250.0 m/s    90.9°    -0.1°
120 s    4979 m   250.0 m/s    91.1°    -0.1°
140 s    4991 m   250.0 m/s    91.3°    -0.1°
160 s    4996 m   250.0 m/s    91.6°    -0.1°
180 s    4998 m   250.0 m/s    91.8°    -0.1°
200 s    4999 m   250.0 m/s    92.0°    -0.1°
220 s    4970 m   250.0 m/s   142.1°   -54.0°
240 s    5009 m   250.0 m/s   175.6°    -9.1°
260 s    5013 m   250.0 m/s   179.3°    -9.8°
280 s    5007 m   250.0 m/s   180.3°    -0.3°
300 s    5003 m   250.0 m/s   180.3°     9.9°
320 s    5001 m   250.0 m/s   179.5°    -2.4°
340 s    5001 m   250.0 m/s   179.8°    -9.7°
360 s    5000 m   250.0 m/s   180.5°     5.8°
380 s    5000 m   250.0 m/s   180.0°     8.3°
400 s    5000 m   250.0 m/s   179.4°    -8.5°
```

This is the best test for the whole chapter. A script that somebody wrote for another program, with
the lift, the rudders and the engines of that program in mind, holds our altitude to a meter in
straight flight, and our speed to ten centimeters per second. If one sign in Volume 3 were wrong, it
would crash.

It also shows its character. Near the altitude it climbs with a slope in proportion to what is
missing, one degree for each 100 meters. The gap shrinks by the same factor in equal times, from
1290 to 597 to 261 meters. In the turn it banks by at most $0.3\pi$, or 54°. On the new course it
never comes quite to rest, and rocks by ten degrees to the left and to the right. A comment in the
script says that its damping "should really depend on atmospheric density". There is work left for
whoever wants it, and no compiler is necessary for this.

![The Delta-glider climbs over Florida on autopilot. The instrument at the left shows 3000 meters and 250 meters per second. The terminal shows what it has typed, and what the script has answered.](../images/screens/ch11-autopilot.png)

## The terminal

The window *Terminal* is in the list of the window *Functions* (`Ctrl`+`F4`). Each script has a tab
there, with everything it has written, and one can type into it. A line that you type is a script of
its own. It begins when the one before has ended, and also while the time stands still.

Some things a script cannot do by itself. It wants to move the camera, press a key, ask the pilot
something or save the flight. The crate `orbiter-script` knows no window, just as `orbiter-sim`
knows none. So it writes down what it wants:

```rust
/// Something that only the program with the window can do.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Looks at something from somewhere. C++: `oapiSetCameraMode`.
    View(Box<Preset>),
    /// Looks at another thing. C++: `oapiCameraAttach`.
    LookAt {
        /// A ship, a body or a base.
        target: Entity,
        /// From its cockpit, from outside, or as it is now.
        from_outside: Option<bool>,
    },
    /// Changes the opening angle of the camera, in radians from the middle to the upper
    /// edge. C++: `oapiCameraSetAperture`.
    Aperture(f64),
    /// Presses a key, together with others. The numbers are those of DirectInput.
    /// C++: `oapiSimulateBufferedKey`.
    Key {
        /// The key.
        key: u32,
        /// The keys that are held meanwhile.
        with: Vec<u32>,
    },
    /// Stops the time, or lets it go on. C++: `oapiSetPause`.
    Pause(bool),
    /// Shows a short message. C++: `oapiAddNotification`.
    Notice(String),
    /// Saves the flight under this name. C++: `oapiSaveScenario`.
    Save(String),
}

/// What scripts want at the moment. The program takes it away once in a frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Requests(Vec<Request>);

impl Requests {
    /// Writes a wish down.
    pub(crate) fn add(&mut self, request: Request) {
        self.0.push(request);
    }

    /// Takes all of them away, in their order.
    pub fn take(&mut self) -> Vec<Request> {
        mem::take(&mut self.0)
    }
}
```

The app reads the list once in a frame. For a question it has the window of Chapter 7, which waits
for the answer. In a flight without a window (Chapter 6) there is somebody else who reads it. This
one saves flights and prints notices, and for a camera it has no use. The same script runs in both.

## In Orbiter

`Interpreter.cpp` has the functions for the simulation, `lua_vessel_mtd.cpp` those for a ship, and
`oapi_init.lua` the part that is written in Lua. `LuaInline.cpp` runs scripts for others. The
console is a plugin, and so is a multifunction display with a terminal. We have only the window.
`ScriptMFD`, with which an instrument can be a script, is not here either.

Two scripts in `Script/Tests` call almost all functions and compare the results. We found them late
and were glad about them: they are 770 lines of questions with the right answers, and nobody has to
trust our reading of the documentation.

## At work

- `cargo run --release -- --scenario "Quadcopter/Quadcopter at KSC"`, then *Functions*, *Terminal*:
  `v = vessel.get_focusinterface()`, `v:set_alt(50)`, `v:set_course(90, 10)`.
- `--add-on volume-4/code/add-on --script hover` starts our own script with a scenario of your
  choice. Take one in which a ship with hover engines stands on the Moon.
- *Delta-glider/Atmospheric autopilot* is a tour with this autopilot. Where it speaks of a terminal
  in a multifunction display, use the window.

A script of your own belongs in the folder `Script` of an add-on (Chapter 10). It is found there
like every other file.

## How we know

- `nothing_is_forgotten` reads the tables of the C++ files. Every name is in our tables or in the
  list of what is missing.
- `the_test_of_the_general_functions_passes` runs the original's `GeneralApiTest.lua` without a
  change. One of its lines demands that a certain text, compressed, has 30 bytes. With our first
  library for this it had 42, so we took another one.
- `the_test_of_the_ship_functions_passes` runs `VesselApiTest.lua`, with one word changed. The test
  demands a mistake of the original. A foot of a ship has two coefficients of friction. A function
  copies them from one structure into another, and the first structure has a field more. So a script
  finds the first coefficient under the name of the second one, and somebody has written the test
  after the result. Our script gets the right names.
- `all_others_run_without_a_mistake` flies all twelve other scenarios of the original that start a
  script, for an hour each or until the script ends.
- `the_ship_in_lua_is_the_ship_in_rust`: the original has its Shuttle-PB twice, in C++ and in Lua.
  We have the one as a translation to Rust and run the other. Engines, tanks, meshes and hinges are
  the same. The elevator is not: its lift is 0.7 in C++ and 0.5 in Lua. Whoever changed the one has
  forgotten the other.
- `the_autopilot_on_the_panel_is_a_script_of_the_original` takes off from the runway at the Kennedy
  Space Center, with nobody at the stick.

## What it leaves out

- **Drawing.** A script cannot make panels, instruments, pictures or meshes of its own. These are
  most of the names that are missing. Our instruments are lists (Chapter 2), and a script that hands
  over such a list would be a better way than one that paints.
- **Changing a ship in flight.** Engines, tanks and wings are described at the beginning.
- **Sounds.** The 20 functions of XRSound are missing, although we have what they need (Chapter 9).
- **Instruments that are scripts**, the ScriptMFD of the original.
- **Patterns** in the second wall of the cage.

## Summary

- A coroutine lets a script wait. The world goes on, and there is only one thread.
- The world is lent for one step. The types see to it that it comes back.
- Traits translate the values, and a list with reasons replaces what is missing.
- A height needs a spring and a damper. Engines that cannot pull make every swing longer.
- A loop that looks every $\Delta t$ seconds is stable for $k_d\thinspace \Delta t < 2$.
- Take the version of a language that people have written for.
- A cage has walls around files, time and memory. Count instructions and not seconds.
- The best tests of an interface are the programs that were written for it.

## Exercises

1. **Warp.** A computer shows 60 frames per second. At which time warp does `hover` fail with
   $k_d = 1$? Change the script so that it slows the time down before this happens.
   *Hint:* `oapi.get_simstep()` is the length of the step, and it is not the same in every frame.
2. **The spring counts as well.** Show that a spring and a damper together are stable for
   $k_p\thinspace \Delta t < 2 k_d$ and $k_d\thinspace \Delta t < 2$. Which of them is broken first with critical
   damping?
   *Hint:* in a step with constant acceleration the height changes by
   $\dot h\thinspace \Delta t + a\thinspace \Delta t^2/2$. Look for solutions that are multiplied by a number $z$ in
   each step.
3. **A long way.** Let `hover` go up by 1000 meters on the Moon. What goes wrong? Limit the speed to
   20 m/s. How early does the ship have to begin to brake?
   *Hint:* the Quadcopter has a function `wanted_climb`. On the way up, a ship with hover engines
   has only one brake.
4. **The hole in the wall.** `string.find(('a'):rep(n), ('a*'):rep(k) .. 'b')` looks for something
   that is not there. In how many ways can Lua try it? How many are there for $n = 30$ and $k = 10$?
   *Hint:* it has to divide $n$ letters among $k$ stars, and some letters may be left over.
5. **Two at once.** Write a script that lets two Quadcopters fly side by side over the runway, 5
   meters from each other.
   *Hint:* `vessel.get_interface` with the name of a ship gives you each of them, and `get_equpos`
   tells where it is.
