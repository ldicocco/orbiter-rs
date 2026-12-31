# Chapter 12 · Ephemerides from SPICE

Where is the Moon? In Volume 1 we asked a theory: a sum of many waves that two astronomers in Paris
have worked out around 1980. Mission planners ask a file. Every few years the Jet Propulsion
Laboratory integrates the whole solar system, compares the result with radar, lasers and the signals
of spacecraft, and publishes it. The files are called *kernels*, and the system around them SPICE.

The original can use them since 2026, with a module by Alex Frost. It calls NASA's own library for
this, which is written in C. The idea behind the files is simple enough for a few pages of Rust, so
this chapter reads them without a library. At its end Pluto has its moons, Uranus has them at the
right places, and a flight does not stop when a file does.

![Pluto on 30 December 2026 with Charon, Nix and Hydra. The classic files of the original do not have any of them.](../images/screens/ch12-pluto.png)

**In this chapter you will learn:**

- how to store the path of a planet for centuries in a file
- why Chebyshev polynomials are the right pieces for this
- how to read an old binary format, and how not to trust it
- how to take 270 megabytes out of 7.5 gigabytes that are on somebody else's computer
- why one has to ask about Mars twice as often as one would think, because of a rock that moves it
  by 16 centimeters
- what happens to a ship when its planet leaps by 79 kilometers

## The best polynomial

Divide the time into pieces of some days. In each piece, each coordinate is a smooth curve, and a
smooth curve is almost a polynomial. But the polynomials you know, $1, x, x^2, \dots$, are bad
building blocks: near the ends they are all nearly the same. The *Chebyshev polynomials* are made
for the job. On the interval from $-1$ to $1$,

$$
T_n(\cos\theta) = \cos n\theta ,
\qquad
T_{n+1}(x) = 2x\thinspace T_n(x) - T_{n-1}(x).
$$

![The first Chebyshev polynomials. Each swings between −1 and 1 and never leaves this band.](../images/ch12-chebyshev.svg)

The left formula says what they are, waves that somebody has bent into polynomials. The right one
follows from the sum of two cosines, and computes them without any cosine. A path is then a sum

$$
x(t) = c_0 T_0(s) + c_1 T_1(s) + \dots + c_N T_N(s),
$$

where $s$ goes from $-1$ at the beginning of the piece to $1$ at its end. Because no $T_n$ is larger
than 1, a coefficient says how much its term can matter. You can leave out the last terms and know
what it costs.

To compute the sum one goes backward, from the last coefficient to the first. This is *Clenshaw's
method*. It needs one multiplication for each term, and the same line, differentiated, gives the
slope. The slope is the velocity, so position and velocity always fit together.

```rust
/// The sum `c₀ T₀(x) + c₁ T₁(x) + …` and its slope at `x`, by Clenshaw's method: from the
/// last coefficient to the first.
pub fn sum<T: Quantity>(coefficients: &[T], x: f64) -> [T; 2] {
    let Some((&first, others)) = coefficients.split_first() else {
        return Default::default();
    };
    let step = |[[b1, b2], [d1, d2]]: [[T; 2]; 2], &c: &T| {
        [
            [b1 * (2.0 * x) - b2 + c, b1],
            // The same line, differentiated.
            [(d1 * x + b1) * 2.0 - d2, d1],
        ]
    };
    let [[b1, b2], [d1, d2]] = others.iter().rev().fold(Default::default(), step);
    [b1 * x - b2 + first, d1 * x + b1 - d2]
}
```

Where do the coefficients come from? Measure the curve at $N + 1$ points, and there is exactly one
polynomial of degree $N$ through them. If the points lie closer together near the ends, like the
shadows of points on a half circle, the error spreads evenly over the whole piece:

```rust
/// The `count` coefficients of the series that follows a curve between -1 and 1. It meets
/// the curve at `count` points, which lie closer together near the ends.
pub fn fit<T: Quantity>(count: usize, curve: impl Fn(f64) -> T) -> Vec<T> {
    let angle = |k: usize| PI * (k as f64 + 0.5) / count as f64;
    let values: Vec<_> = (0..count).map(|k| curve(angle(k).cos())).collect();
    let coefficient = |n: usize| {
        let waves = (0..).map(|k| (n as f64 * angle(k)).cos());
        let sum: T = values.iter().zip(waves).map(|(value, t)| *value * t).sum();
        // The constant would be counted twice.
        let share = if n == 0 { 1.0 } else { 2.0 };
        sum * share / count as f64
    };
    (0..count).map(coefficient).collect()
}
```

`Quantity` is a small trait for things that one can add and multiply by a number. A coordinate is
one, and a vector is one, too. The next chapter fits all three coordinates at once.

A Taylor series is different. It is perfect in the middle and poor at the ends.

![The Moon on a circular orbit, four days of it in one polynomial. With degree 8 the Chebyshev series is exact to a few millimeters, a Taylor series only to less than a meter.](../images/ch12-fit.svg)

### How long may a piece be?

The answer needs only a circle. A body turns through the angle $\varphi$ while half a piece passes.
The term of degree $n$ in its Taylor series is about $a\thinspace \varphi^n x^n / n!$, where $a$ is the
radius of the orbit. The largest part of $x^n$ is $T_n / 2^{n-1}$. So the coefficient is about

$$
\lvert c_n\rvert \approx 2a\thinspace \frac{(\varphi/2)^n}{n!}.
$$

The factorial wins in the end, always. How soon depends on $\varphi$. In four days the Moon turns
through 53 degrees, so half a piece has $\varphi = 0.46$. Io is much faster. Its pieces are only 27
hours long, and it still turns through 114 degrees in half of one, $\varphi = 2.0$.

![The coefficients in JPL's files for one piece of the Moon and of Io, as points, and the estimate for circles, as lines. Both fall steeply, and they reach the ground at different degrees.](../images/ch12-terms.svg)

The points are from the real files. They follow the lines for a long time, and then they fall more
slowly, because the real orbits are no circles. JPL has chosen 13 coefficients for the Moon and 16
for Io. These are the numbers for one coordinate:

```text
The coefficients of x, in meters:
  n              Moon                Io
  0 -353831649.804593   88822985.138330
  1   34387969.310195 -142645074.727491
  2   18616656.038358 -284159661.050168
  3    -495478.875031   32579091.979520
  4     -66830.506354   27377786.808305
  5       2517.746228   -1963945.602685
  6        -13.631108    -976350.444739
  7         -0.769593      69792.808983
  8          0.379802      18576.407699
  9         -0.044066      -2310.673851
 10          0.001289       -204.574234
 11          0.000088         72.581300
 12         -0.000012         -2.696896
 13                           -0.850837
 14                            0.035371
 15                           -0.161492
```

The Moon's last number is a hundredth of a millimeter. Nobody knows where the Moon is to a hundredth
of a millimeter. But it makes the curve smooth, so that a program that differentiates it finds no
corners. Io's last ones are decimeters: whoever wrote this file has decided that this is enough.

## Inside a kernel

A kernel for positions (an *SPK*) consists of *segments*. A segment is the path of one body, as seen
from another one, for some time:

```rust
/// The path of one body, as seen from another, for some time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    /// The number that JPL gave the body, such as 301 for the Moon.
    pub body: i32,
    /// The number of the body or the barycenter from which it is measured.
    pub center: i32,
    /// The first and the last second for which it holds, counted from J2000.
    pub span: [f64; 2],
    /// How many pieces the path has.
    pub count: usize,
    /// The duration of a piece, in seconds.
    pub length: f64,
    /// When the first piece begins. This can be before `span`: a path that was cut out of a
    /// longer one consists of whole pieces.
    pub begin: f64,
    /// The word of the file where the first piece is. A word has eight bytes, and the first
    /// one has the number 1.
    place: u64,
    /// How many words a piece has.
    size: usize,
    /// Whether the velocity has coefficients of its own.
    has_rates: bool,
}
```

All pieces of a segment have the same length, in seconds and in bytes. So the piece for a time is
found by a division, without searching. A piece has the middle of its time, half its duration, and
then the coefficients for $x$, $y$ and $z$. Some segments have coefficients for the velocity as
well.

```rust
/// The state from the numbers of the right piece: the middle of its time, half its
/// duration, and the coefficients for x, y and z.
fn state(&self, piece: &[f64], seconds: f64) -> Option<StateVector> {
    /// The ends of neighbors do not meet in the last digit.
    const EDGE: f64 = 1e-6;
    let &[middle, half, ref coefficients @ ..] = piece else {
        return None;
    };
    let x = (seconds - middle) / half;
    // This also refuses a file whose piece belongs to another time.
    if x.is_nan() || x.abs() > 1.0 + EDGE {
        return None;
    }
    let series: Vec<_> = coefficients
        .chunks_exact(self.terms())
        .map(|coefficients| sum(coefficients, x))
        .collect();
    match series[..] {
        [x, y, z] => Some(StateVector {
            position: DVec3::new(x[0], y[0], z[0]),
            velocity: DVec3::new(x[1], y[1], z[1]) / half,
        }),
        [x, y, z, vx, vy, vz] => Some(StateVector {
            position: DVec3::new(x[0], y[0], z[0]),
            velocity: DVec3::new(vx[0], vy[0], vz[0]),
        }),
        _ => None,
    }
}
```

Everything else is bookkeeping. The format comes from the world of Fortran, where a file is a row of
records of the same length, here 1024 bytes. The first record says what the file is. It also says in
which order the bytes of a number are, because this is not the same on all computers. It points to
the first record of the table of contents, and this one to the next.

```rust
/// Reads the table of contents. Segments of a kind that we do not know are left out.
pub fn new(
    mut source: impl Read + Seek + Send + 'static,
) -> Result<Self, SpkError> {
    let records = source.seek(SeekFrom::End(0))? / RECORD;
    source.rewind()?;
    let mut head = [0; RECORD as usize];
    source.read_exact(&mut head)?;
    if !head.starts_with(b"DAF/SPK") {
        return Err(SpkError::NotAKernel);
    }
    let order = match &head[88..96] {
        b"LTL-IEEE" => Order::LowestFirst,
        b"BIG-IEEE" => Order::HighestFirst,
        // Computers of the 1980s had other numbers.
        _ => return Err(SpkError::NotAKernel),
    };
    // A copy as a text changes the ends of lines, and there are some in this mark.
    const MARK: &[u8] = b"FTPSTR:\r:\n:\r\n:\r\0:\x81:\x10\xce:ENDFTP";
    if head[699..].starts_with(b"FTPSTR") && !head[699..].starts_with(MARK) {
        return Err(SpkError::Damaged("somebody copied it as a text"));
    }
    // An entry has two real numbers and six whole ones.
    if order.wholes(&head[8..16]) != [2, 6] {
        return Err(SpkError::NotAKernel);
    }
    let source = Box::new(source);
    let mut file = File { source, order };
    let mut segments = Vec::new();
    let [first] = order.wholes(&head[76..80]);
    let mut next = f64::from(first);
    // No list is longer than the file, unless it bites its own tail.
    for _ in 0..records {
        if next == 0.0 {
            break;
        }
        if !(1.0..=records as f64).contains(&next) {
            return Err(SpkError::Damaged("its table of contents leads nowhere"));
        }
        next = file.contents(next as u64, &mut segments)?;
    }
    if next != 0.0 {
        return Err(SpkError::Damaged("its table of contents has no end"));
    }
    Ok(Self {
        pages: Mutex::new(Pages {
            file,
            last: vec![None; segments.len()],
        }),
        segments,
    })
}
```

One part of this looks strange, the mark with the line ends. If you send a binary file through a
program that thinks it is a text, the program may change `\n` into `\r\n`, and all later bytes are
at the wrong place. To find this out, each file has every kind of line end in its head, between two
words about FTP, the program that was known for it. When the mark is damaged, so is the rest, and
you know what somebody has done.

### Trust

A kernel comes from the internet and lies on a disk for years. It can be cut off or damaged. A
library in C that believes such a file reads memory that does not belong to it. In Rust the program
panics instead, which is better, but not good: a flight should not end because of a byte. So every
number is checked before it is used as an address or as a size:

```rust
/// Reads the last four words of a segment, which describe its pieces, and compares
/// them with everything else. `None` for a path of another kind.
fn segment(
    &mut self,
    span: [f64; 2],
    [body, center, axes, kind, first, last]: [i32; 6],
) -> Result<Option<Segment>, SpkError> {
    /// The number of the axes of the Earth's equator of J2000.
    const J2000: i32 = 1;
    let (2 | 3, J2000) = (kind, axes) else {
        return Ok(None);
    };
    let has_rates = kind == 3;
    let damaged = || SpkError::Damaged("a path does not fit its description");
    let [place, last] = [first, last].map(|place| u64::try_from(place).ok());
    let (Some(place @ 1..), Some(last)) = (place, last) else {
        return Err(damaged());
    };
    if last < place + 3 {
        return Err(damaged());
    }
    let trailer = self.bytes(last - 3, 4)?;
    let [begin, length, size, count] = self.order.reals(&trailer);
    let series = if has_rates { 6 } else { 3 };
    let (size, count) = (size as usize, count as usize);
    let is_whole = size > 2 && (size - 2).is_multiple_of(series);
    let words = (last + 1 - place - 4) as usize;
    let fits = size.checked_mul(count) == Some(words);
    let is_real = begin.is_finite() && length.is_finite() && length > 0.0;
    if !(is_whole && fits && is_real && count > 0) {
        return Err(damaged());
    }
    Ok(Some(Segment {
        body,
        center,
        span,
        count,
        length,
        begin,
        place,
        size,
        has_rates,
    }))
}
```

It is easy to write such checks and to forget one. The test writes a small kernel and then puts four
different values into every byte of its head and its table, one after the other. That makes 8192
damaged files. Each must be refused, or it must do no harm:

```rust
/// Whatever happens to a byte of the head or of the table, nothing panics, and no path
/// leads out of the file.
#[test]
fn a_damaged_kernel_is_refused_or_harmless() {
    let good = write(Order::LowestFirst, &[moon()]);
    for place in 0..2048 {
        for value in [0, 1, 0x7f, 0xff] {
            let mut bytes = good.clone();
            bytes[place] = value;
            if let Ok(kernel) = open(bytes) {
                for seconds in [-1.0, 0.0, 15.0, 30.0, 1e9] {
                    kernel.state_at(301, seconds);
                }
            }
        }
    }
    for length in 0..good.len() {
        assert!(open(good[..length].to_vec()).is_err(), "{length} bytes");
    }
}
```

What such a test cannot see is a wrong coefficient. The format has no checksum.

## A tree of centers

This is the table of contents of the small kernel that our tests use. It has 30 kilobytes, for
December 2026 and January 2027:

```text
body  from   pieces   days each   terms   MJD
   1     0        9           8      14   61375 to 61437
   2     0        5          16      10   61375 to 61437
   3     0        5          16      13   61375 to 61437
   4     0        3          32      11   61375 to 61437
   5     0        3          32       8   61375 to 61437
   6     0        3          32       7   61375 to 61437
   7     0        3          32       6   61375 to 61437
   8     0        3          32       6   61375 to 61437
   9     0        3          32       6   61375 to 61437
  10     0        5          16      11   61375 to 61437
 301     3       17           4      13   61375 to 61437
 399     3       17           4      13   61375 to 61437
 199     1        1      401792       2   61375 to 61437
 299     2        1      401792       2   61375 to 61437
 501     5        4       1.125      16   61406 to 61410
 599     5        2        2.25      16   61406 to 61410
```

The numbers are those of JPL. The planets with all their moons are 1 to 9, and what is meant is
their common center of mass, the barycenter. The Sun is 10. Then 399 is the Earth itself, the 99th
thing in the system 3, and 301 is its first moon. The barycenter of the whole solar system is 0.

Nothing here is measured from the Sun, and the Moon is not measured from the Earth. Each body has
the center that suits it best. So a question such as "where is the Moon, as seen from the Earth?"
goes up on both sides until the ways meet:

```rust
/// Where a body is, as seen from another one. `None` if the kernels do not know.
/// C++: `spkgeo_c` of CSPICE.
pub fn state_at(
    &self,
    body: i32,
    origin: i32,
    seconds: f64,
) -> Option<StateVector> {
    /// More steps are not necessary, and a damaged file could lead in a circle.
    const MOST: usize = 8;
    // From a body to its barycenter, and on to that of the solar system, with the
    // state of the body as seen from there.
    let climb = |body| {
        let up = move |&(station, state): &(i32, StateVector)| {
            let mut kernels = self.0.iter().rev();
            let (center, step) =
                kernels.find_map(|spk| spk.state_at(station, seconds))?;
            Some((center, state + step))
        };
        successors(Some((body, StateVector::default())), up).take(MOST)
    };
    let way: Vec<_> = climb(body).collect();
    climb(origin).find_map(|(station, origin)| {
        let (_, body) = way.iter().find(|(other, _)| *other == station)?;
        Some(*body - origin)
    })
}
```

`successors` builds a list in which each element follows from the one before, here a body and its
center. For the Moon and the Earth the two ways meet in 3, and the Sun never enters the calculation.
This is good for the last digits: whoever subtracts two distances from the Sun has thrown away two
or three of them.

`take` is there because of the same distrust as before. A damaged file could say that A is measured
from B and B from A.

The axes come last. JPL measures along the equator of the Earth, in kilometers and with right-handed
axes. We need the ecliptic, meters, and left-handed ones. The first is a turn by the tilt of the
Earth's axis, and the last one exchanges $y$ and $z$, as always (Volume 1, Chapter 2):

```rust
/// From the axes and units of the kernels to those of Orbiter: from the equator of J2000
/// to the ecliptic, from right-handed axes to left-handed ones, and to meters.
fn to_orbiter(state: StateVector) -> StateVector {
    /// The angle between equator and ecliptic that SPICE has for its `ECLIPJ2000`, in
    /// arcseconds.
    const TILT: f64 = 84381.448;
    let (sin, cos) = (TILT / 3600.0).to_radians().sin_cos();
    let turn = |v: DVec3| {
        let (y, z) = (cos * v.y + sin * v.z, cos * v.z - sin * v.y);
        DVec3::new(v.x, z, y) * 1000.0
    };
    StateVector {
        position: turn(state.position),
        velocity: turn(state.velocity),
    }
}
```

## From NASA to the simulator

The original names ten kernels for its planets and moons. Together they have 7.5 gigabytes, and most
of it is for centuries in which you never fly, or for moons that the program does not have. The
largest file, with 1.8 gigabytes, is needed for one small moon of Neptune.

But all of this is in good order, and a web server can send a part of a file. A request says
`Range: bytes=1000-1999`, and that is what comes. So our tool does over the network what the program
does on the disk: it reads the first record, then the table of contents, then the last words of each
segment. Now it knows where the pieces for your years are, and fetches only them.

![The way of the data. Without kernels, and outside of their time, the program uses the theories of Volume 1.](../images/ch12-files.svg)

```sh
python3 tools/kernels.py                        # every body, the years 2000 to 2050
python3 tools/kernels.py --sizes                # only tell how large that will be
python3 tools/kernels.py --from 1977 --to 1990 --without Proteus Phobos Deimos
```

For fifty years this makes 273 megabytes. Proteus alone needs 73 of them, because it goes around
Neptune in 27 hours and JPL gives it ten pieces each day. The Moon needs 1.5.

The result is a folder with a kernel and with the original's own configuration files for SPICE. They
have the same names as the classic ones, `Earth.cfg` and so on, and a list of the solar system that
is longer: Ceres, Amalthea, Himalia, Phoebe, Pluto and its three moons are new. In other words, the
folder is an add-on (Chapter 10):

```sh
cargo run --release -- --add-on data/Add-ons/SPICE
```

If you put it on your own shelf of add-ons, the launchpad shows a switch for it, and you can fly
with and without NASA.

May one do this? NAIF, the group at JPL that looks after SPICE, lets everybody use the kernels.
Whoever changes one has to give it a new name and to write into it who did it. Our tool does both.

### One more source

In Volume 1 each body had a theory. Now it can have a path as well, and the path counts more:

```rust
/// A theory for each body of a system.
pub struct Almanac(Vec<Entry>);

struct Entry {
    parent: Option<usize>,
    mass: f64,
    /// Its path from a file. It counts more than the theory, but it has an end.
    path: Option<Path>,
    theory: Box<dyn Ephemeris + Send + Sync>,
    /// How to follow the theory without asking it at every step, if it is a long sum.
    curve: Option<Curve>,
}

impl Entry {
    /// The state relative to the parent, and which point of the body it belongs to. If
    /// there is no file for this date, it comes from the `theory`.
    fn at(
        &self,
        date: f64,
        theory: impl FnOnce() -> StateVector,
    ) -> (StateVector, Point) {
        let from_file = self.path.as_ref().and_then(|path| path.state_at(date));
        from_file.map_or_else(
            || (theory(), self.theory.point()),
            |state| (state, Point::Center),
        )
    }
}
```

A theory for Jupiter describes the barycenter of Jupiter and its moons, a path the planet itself. So
the answer has to say each time which point it means. Everything that follows in `states_at` has
stayed as it was. `at` gets the theory as a function, which it calls only if there is no path.

## How good were the theories?

Until now we could compare the theories of Volume 1 with JPL on a few days only. With the kernels we
can do it for every fifth day of fifty years. The last column is the error divided by the velocity.
It says how much too early or too late the body is:

```text
The theories of Volume 1, compared with the kernel:
  body      theory       largest error   that is a delay of
  Sun       VSOP87             1365 km           123669 s
  Mercury   VSOP87              687 km               12 s
  Venus     VSOP87              813 km               23 s
  Earth     VSOP87               68 km                2 s
  Moon      ELP82                63 km               62 s
  Mars      VSOP87             1852 km               71 s
  Phobos    ellipse            2826 km             1323 s
  Deimos    ellipse            1484 km             1098 s
  Vesta     ellipse         4028939 km           192629 s
  Jupiter   VSOP87             1491 km              110 s
  Io        E15                 720 km               41 s
  Europa    E15                1200 km               88 s
  Ganymede  E15                1955 km              179 s
  Callisto  E15                1592 km              193 s
  Saturn    VSOP87             2885 km              312 s
  Mimas     TASS17             2869 km              203 s
  Enceladus TASS17             1063 km               84 s
  Tethys    TASS17              264 km               23 s
  Dione     TASS17              477 km               48 s
  Rhea      TASS17              443 km               52 s
  Titan     TASS17              442 km               80 s
  Hyperion  ellipse         3252797 km           731548 s
  Iapetus   TASS17             1333 km              418 s
  Uranus    VSOP87            19928 km             2867 s
  Miranda   ellipse          260003 km            38957 s
  Ariel     ellipse          382100 km            69402 s
  Umbriel   ellipse          533439 km           114739 s
  Titania   ellipse          872935 km           240031 s
  Oberon    ellipse          360848 km           114358 s
  Neptune   VSOP87            46378 km             8445 s
  Triton    ellipse          709927 km           161738 s
  Proteus   ellipse            2789 km              366 s
  Nereid    ellipse         1612026 km           655079 s
```

There are three groups. The planets as far as Saturn, our Moon, and the large moons of Jupiter and
Saturn are early or late by seconds or minutes. You will not notice it, unless you aim at one of
them from another planet. (The number for the Sun means little. It moves around the barycenter with
13 meters per second.) Uranus and Neptune are worse, Neptune by more than two hours. When VSOP87 was
made, no spacecraft had yet been there, and since its discovery the planet had not gone around the
Sun once.

Most of the third group is wrong. An ellipse that never changes does not stay good for long. The
moons of Uranus are somewhere on their orbits, sometimes on the other side of the planet. The
original has theories for them, too, but only as programs for 32-bit Windows, and we could not read
these. If you want to visit Titania, take the kernels.

And how good is the kernel? Horizons, JPL's service on the web, computes with newer or older files,
as it likes. On the two days that we have from it, the moons of the other planets agree to the last
decimeter:

```text
The kernel, compared with Horizons on 1 January 2000 and 28 December 2026:
  Mercury            0.9 m         8.2 m
  Venus              2.8 m        11.3 m
  Earth              3.2 m        18.0 m
  Moon               0.8 m         2.8 m
  Io                 0.0 m         0.0 m
  Titan              0.0 m         0.0 m
  Miranda            0.0 m         0.0 m
  Proteus            0.0 m         0.0 m
```

The planets and our Moon differ by some meters. This is how much JPL has changed its mind between
two versions.

## How often must one ask?

The original does not evaluate a kernel in every frame. It takes samples and puts a cubic curve
between them, the one from Volume 1, Chapter 11. The greatest error of such a curve is in the
middle. For a body on a circle with the radius $a$ and the rate $\omega$, and with the time $h$
between two samples, it is

$$
\varepsilon = \frac{a\thinspace (\omega h)^4}{384}.
$$

Each body has its own interval in its configuration file, and behind each one stands the comment
`Error < 0.5m`.

![The greatest error of the cubic for four bodies on circles. The dots mark the intervals in the original's configuration files.](../images/ch12-intervals.svg)

Three of the four dots lie on the line of half a meter: 300 seconds for Phobos, 600 for Io, and
10,000 for the Moon. Somebody has done the same calculation. But Mars has 30,000 seconds, and on a
circle it could have 56,000. For the other planets it is stranger still. We can measure the real
error with the kernels:

```text
            interval     error    half a meter, on
                 (s)       (m)      a circle (s)
Sun           100000      0.01
Mercury         6000      0.27             11502
Venus          20000      0.52             19886
Earth          25000      0.52             29440
Moon           10000      0.90              9645
Mars           30000      0.41             55998
Phobos           300      0.60               296
Deimos           900      0.44               929
Vesta         100100      0.77             95627
Ceres         100000      0.77             99759
Jupiter         7000      0.50            243626
Io               600      0.42               634
```

Jupiter needs twelve years for its orbit. A sample every three days should be enough, and the file
wants one every two hours. The reason is in the last lines of the same output:

```text
With the same intervals, in meters:
              of the   of the barycenter    the planet is so far
              planet     with the moons     from the barycenter
Mars           0.411             0.037                  0.21
Jupiter        0.497             0.005             220314.78
Saturn         1.314             0.004             309371.64
Uranus         5.339             0.002              43980.65
Neptune        2.805             0.003              74183.31
```

The barycenter of Jupiter and its moons goes around the Sun in peace. The planet does not. Its moons
pull it around by 220,000 kilometers, three times its own radius, in days and not in years. The
error grows with the fourth power of the rate, so it is the fast small motion that counts, not the
slow large one.

It even works for Mars. Phobos is a rock with a diameter of 22 kilometers. It moves Mars by 16
centimeters and the smaller Deimos by another 5, but Phobos does it three times a day. Without this
the error would be ten times smaller.

And Uranus? Its five meters are more than the comment allows. The greatest errors are all at the
places where two pieces of the path meet. There the kernel has the right position and the right
velocity, but it is a polynomial, and the higher derivatives of a polynomial are at their worst at
the ends. The cubic is not wrong about Uranus. It is wrong about the kernel's last wiggle (Exercise
5).

### Do we need this?

Samples are a way to do less work. How much work is it? For all 41 bodies the program has to add up
50 paths with 1764 coefficients. On the computer on which this was written, this takes 14
microseconds. A frame has 16,667. The theories of Volume 1 for 33 bodies need 55 microseconds,
because they compute some thousand cosines.

So we drop the samples. The program asks the file for every step, and the curve is the one that JPL
has made. The only thing that it remembers is the last piece of each path, because reading it from
the disk again would cost three times as much:

```rust
/// The numbers of a piece. `None` if the disk is gone in the middle of the flight.
fn piece(
    &mut self,
    segment: &Segment,
    index: usize,
    number: usize,
) -> Option<&[f64]> {
    let last = &mut self.last[index];
    if last.as_ref().is_none_or(|(old, _)| *old != number) {
        let place = segment.place + (number * segment.size) as u64;
        *last = Some((number, self.file.numbers(place, segment.size).ok()?));
    }
    last.as_ref().map(|(_, piece)| piece.as_slice())
}
```

> [!NOTE]
> **Different from the original.** It asks its kernels every few minutes and interpolates. This port
> asks in each step. The bodies differ by up to some meters, and the port has one state less that
> depends on when a flight began.

## Outside the file

Every kernel ends somewhere. The original stops the *whole program* when the date of a flight leaves
it. In its source stands code for something better, an ellipse, but it is switched off. A comment
gives the reason: there is no good way to tell the user what is happening.

Ours goes on, and it tells it. If there is a theory in Volume 1 for the body, this theory takes
over. If not, the body stays on the ellipse on which the kernel has left it:

```rust
/// What a body does before its kernel begins and after it has ended, if there is no other
/// theory: it stays on the ellipse on which it was last seen.
/// C++: `SpiceBody::elts_begin`, `elts_end`.
#[derive(Clone, Copy, Debug)]
pub struct Edges {
    dates: [f64; 2],
    orbits: [Orbit; 2],
}

impl Edges {
    /// The ellipses at both ends of a path, for two bodies with this mass together.
    pub fn new(path: &Path, mass: f64) -> Option<Self> {
        let dates = path.reach;
        let orbit = |date| {
            let state = path.state_at(date)?;
            Some(Orbit::from_state(state, GRAVITATIONAL_CONSTANT * mass))
        };
        let [first, last] = dates.map(orbit);
        Some(Self {
            dates,
            orbits: [first?, last?],
        })
    }
}

impl Ephemeris for Edges {
    fn state_at(&self, date: f64) -> StateVector {
        let [begin, end] = self.dates;
        let near = usize::from(date > (begin + end) / 2.0);
        self.orbits[near].state_at((date - self.dates[near]) * DAY)
    }
}
```

In the box with the time stands `No kernel` from then on. For this example a glider flies around the
Moon, 100 kilometers above the ground, while the small kernel ends:

```text
                        leap of     leap of      orbit of the ship
                      the Earth    the Moon    lowest        highest
Jan 31 23:59:59    0.000 km    0.000 km   1837531.0 m   1838200.0 m
Feb 01 00:00:00    0.000 km    0.000 km   1837531.0 m   1838200.0 m   no kernel
Feb 01 00:00:01   78.768 km   14.325 km   1837531.1 m   1838200.0 m   no kernel
Feb 01 00:00:02    0.000 km    0.000 km   1837531.1 m   1838200.0 m   no kernel
```

Within one second the Earth is somewhere else, 79 kilometers away, and the Moon has moved by 14
kilometers besides. The ship's orbit has changed by a decimeter.

It is worth understanding why. Our ships do not know where they are in space. They know where they
are *relative to their body*, and the forces are computed there as well (Volume 1, Chapter 17). The
place in space is a sum, and one of the two parts has changed. In a program that stores the absolute
position, the glider would now be up to 93 kilometers away from its place above the Moon, and
perhaps below the ground.

> [!NOTE]
> **Different from the original.** Its program ends with the kernel, when a flight begins outside of
> it and also when one passes its end. In orbiter-rs a theory or an ellipse takes over.

## In Orbiter

The module is `Src/Celbody/SPICE/spice.cpp`. It reads a body, an origin and an interval from the
configuration file, and calls `spkgeo_c` of CSPICE, NASA's library, with the frame `ECLIPJ2000`. The
kernels are named once, in the file of the Sun, because the library has one pool for all.

There are some things in the module that we do not need. Two of the three kernels in the list are
texts, one with leap seconds and one with how bodies turn. The library wants them for its calendar
and for the axes of bodies. We have a calendar (Volume 1, Chapter 3), and the original takes the
rotation from its configuration files anyway. The module can also estimate the mass of a system from
two states, for the ellipse that is switched off. We know the masses.

The configuration files are newer than the classic ones, and their masses and rotations are a little
different. So the same scenario gives slightly different flights with and without kernels, even
while the Moon is at the same place.

There is also a difference of clocks that both programs ignore. The time of the kernels is that of a
clock at the barycenter of the solar system. By the rules of relativity it runs a little unevenly
compared with a clock on Earth, by less than two milliseconds. Exercise 6 asks how far a planet
comes in this time.

## At work

```sh
python3 tools/kernels.py
cargo run --release -- --add-on data/Add-ons/SPICE --look-at Pluto
```

- This shows Pluto with its moons. Speed up the time, and see how Pluto itself goes around a point
  outside of it: Charon has an eighth of its mass.
- `--look-at Jupiter --date 2051-01-01T12:00` begins after the end of the file. The box with the
  time says so.
- `cargo run -p volume-4 --example ch12_kernels` prints what is in the small kernel. It needs no
  files from the internet.

## How we know

- The states are compared with those of CSPICE itself, for 81 pairs of bodies and moments and in
  both frames. They agree to four parts in $10^{15}$, which is the last digit of the numbers.
- All 54 names in the original's files and between them have the numbers that CSPICE gives them.
- CSPICE reads the files that our tool writes, and finds the same time in them.
- A damaged kernel is refused or harmless, whichever byte it is.
- The Moon is where Horizons has it, to three meters.
- A ship flies over the end of a kernel, and its orbit stays the same.

The first test is the strongest. Both programs read the same file, so there is nothing to argue
about:

```rust
/// Our states and those of NASA's library, from the same file.
#[test]
fn states_agree_with_cspice() {
    let kernels = winter();
    for case in cases(&section("spice", "states")) {
        let [body, center] = ["body", "center"]
            .map(|key| case[key].as_i64().expect("a number") as i32);
        let state = kernels.state_at(body, center, number(&case["seconds"]));
        let state = state.expect("a state");
        let golden = StateVector::from(numbers::<6>(&case["state"]));
        // Both compute the same, except for the last digits.
        if case["frame"] == "J2000" {
            assert_near(state.position, golden.position.into(), 4e-15);
            assert_near(state.velocity, golden.velocity.into(), 1e-13);
        } else {
            let turned = |v: DVec3| DVec3::new(v.x, v.z, v.y) * 1000.0;
            let state = to_orbiter(state);
            assert_near(state.position, turned(golden.position).into(), 4e-15);
            assert_near(state.velocity, turned(golden.velocity).into(), 1e-13);
        }
    }
}
```

## What it leaves out

- **Other kinds of paths.** JPL's planets and moons are Chebyshev series. The paths of spacecraft
  are often stored in other ways, as many small steps of the integration, for example. Such segments
  are left out.
- **Spacecraft.** There are kernels for Voyager, Cassini and many others. It would be a pleasure to
  fly beside them. They are not bodies with a mass and a surface, though, and the program has no
  place for them yet.
- **Rotation.** SPICE also knows how planets turn. We take this from the configuration files.
- **A library.** *ANISE* is a library in Rust that reads all of this and much more, and it is tested
  by people who fly spacecraft. If you need more than positions, take it. Our reader has some 380
  lines, needs nothing else, and you know now what is in it.

## Summary

- An ephemeris in a file is a row of polynomials, a new one for every few days.
- Chebyshev polynomials never leave the band from −1 to 1. So their coefficients say how exact the
  sum is, and the last ones can be left out.
- The velocity is the slope of the same series.
- On a circle the coefficients fall like $(\varphi/2)^n/n!$, where $\varphi$ is the angle in half a
  piece.
- A kernel has segments, a segment has pieces of equal length, and a division finds the right one.
- A number from a file is checked before it is used as an address.
- Moons shake their planets. This fast small motion decides how often one must ask.
- Asking for 41 bodies costs 14 microseconds, so nothing has to be interpolated.
- A ship that knows its place relative to its planet does not notice when the planet leaps.

## Exercises

1. **By hand.** Write $T_2$ and $T_3$ as ordinary polynomials. Then compute $3 + 2T_1(x) + T_2(x)$
   at $x = 0.5$ with Clenshaw's method, and check it with the cosines.
   *Hint:* $\cos\theta = 0.5$ belongs to $\theta = 60°$.
2. **Pieces for Titan.** Titan is 1,221,900 kilometers from Saturn and needs 15.95 days for its
   orbit. How long can a piece be if 13 coefficients shall be enough for a centimeter? JPL uses
   pieces of 3 days.
   *Hint:* use the estimate for the first term that is missing, and try some values for $\varphi$.
3. **A smaller file.** You can live with an error of one meter. How many coefficients of the Moon
   can you leave out? How much smaller would the segments of `winter.bsp` become?
   *Hint:* as many as possible from the end, as long as the sum of their sizes stays below a meter
   in every piece. The two times in each piece stay.
4. **Weigh the Moon.** The kernel has the Earth and the Moon as seen from their barycenter, and no
   masses. Find the ratio of the masses.
   *Hint:* what does "center of mass" mean?
5. **Uranus at the seams.** Halve the interval of Uranus three times. How should the greatest error
   change, and how does it? Do the same for Titan.
   *Hint:* `ch12_intervals` has a function `error`.
6. **Two clocks.** The time in the kernels differs from ours by $1.7\ \text{ms}\cdot\sin M$, where
   $M$ grows by 360 degrees in a year. How far is the Earth from its place at most, because we
   ignore this? How far is a ship in a low orbit?
   *Hint:* as seen from where?
