# Appendix B · Tables of Delta-v

What does it cost to go somewhere, and what can the ships pay? The tables are the output of one
program, `appb_delta_v`, which uses the bodies of Volume 1, Appendix B. A test compares every number
with the saved output.

All tables make the same assumptions: burns are sudden, orbits are circles in one plane, there is no
air, and flights between two bodies are put together from conic sections. Real flights cost a little
more. Use the numbers for plans and for checks, and keep some percent in the tank.

## The map

![What it costs from one place to the next, in kilometers per second. Add the numbers along the way.](../images/appb-map.svg)

The way down costs as much as the way up if there is no air. Where there is air, it brakes for
nothing: from Mars or the Moon back to the Earth only the start has to be paid.

The first step is an ideal number. A real rocket needs about 9.2 to 9.5 kilometers per second from
the ground into a low orbit around the Earth, because it fights gravity for some minutes and pushes
through the air. The rotation of the Earth gives back up to 0.46.

## Raising an orbit

From a circle 400 kilometers above the Earth to a higher one:

```text
    To       First     Second        Sum       Time
    km         m/s        m/s        m/s      hours
   500        28.1       28.0       56.0       0.78
   800       109.3      107.7      217.0       0.80
  1000       161.1      157.7      318.8       0.82
  2000       395.2      374.8      769.9       0.91
 10000      1453.7     1159.8     2613.4       1.72
 20200      2013.9     1404.8     3418.7       2.98
 35793      2399.5     1457.2     3856.7       5.29
378029      3083.8      828.8     3912.6     119.56
```

The altitude of 20,200 kilometers is that of the navigation satellites, 35,793 is the geostationary
orbit, and the last line is the distance of the Moon, without the Moon.

![The two burns of a transfer in units of the first circular speed. The sum has a maximum at a ratio of 15.6. Beyond it, going farther is cheaper.](../images/appb-costs.svg)

```rust
/// A flight between two circular orbits along half an ellipse, with a burn at each end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hohmann {
    /// The changes of speed at the start and at the end, in m/s: positive is forward.
    pub burns: [f64; 2],
    /// The time from one burn to the other, in seconds.
    pub time: f64,
}

impl Hohmann {
    /// From a circle with the radius `from` to one with the radius `to`, in meters.
    pub fn new(mu: f64, from: f64, to: f64) -> Self {
        let axis = (from + to) / 2.0;
        let circular = |radius: f64| (mu / radius).sqrt();
        let on_ellipse = |radius: f64| (mu * (2.0 / radius - 1.0 / axis)).sqrt();
        Self {
            burns: [
                on_ellipse(from) - circular(from),
                circular(to) - on_ellipse(to),
            ],
            time: PI * (axis.powi(3) / mu).sqrt(),
        }
    }
}
```

## Turning the plane

In meters per second, for circular orbits at the given altitudes in kilometers:

```text
Degrees      Earth 400    Earth 35793       Moon 100       Mars 300
    0.5             67             27             14             30
    1.0            134             54             29             59
    2.0            268            107             57            119
    5.0            669            268            142            297
   10.0           1337            536            285            594
   28.5           3777           1514            804           1677
   51.6           6679           2676           1422           2966
   60.0           7673           3075           1633           3407
   90.0          10851           4348           2310           4818
```

The angle 28.5° is the latitude of Cape Canaveral, and 51.6° is the inclination of the ISS. A ship
on the way from an orbit with 28.5° to the geostationary orbit turns the plane together with the
second burn. That costs 1825 meters per second instead of 1457 + 1514.

## Low orbits

```text
          Altitude   Speed   Period   1 m/s moves    Leave   Ground to orbit
                km     m/s      min    far side km      m/s               m/s
Mercury        100    2946     90.3          3.45     1220              3065
Venus          300    7152     93.0          3.55     2962              7502
Earth          400    7673     92.4          3.53     3178              8147
Moon           100    1633    117.8          4.50      677              1726
Mars           300    3407    113.4          4.33     1411              3702
Io             100    1761    114.2          4.36      730              1857
Europa         100    1387    125.8          4.80      574              1474
Ganymede       100    1902    150.5          5.75      788              1973
Callisto       100    1694    154.8          5.91      702              1763
Titan         1000    1587    235.8          9.01      658              2151
Triton         100     992    153.4          5.86      411              1063
```

- *1 m/s moves far side* is the change of the altitude on the opposite side of the orbit for a push
  of one meter per second forward or backward. For the Earth, remember 3.5 kilometers.
- *Leave* is the burn from the circle to the speed of escape.
- *Ground to orbit* is the ideal way from the surface: a start with circular speed at the height
  zero, half an ellipse, and a second burn.

The Moon's numbers are close to those of the landings: Apollo's lunar module needed about 1.85
kilometers per second for the ascent.

## To the Moon

From 400 kilometers above the Earth to the Moon, for different times of flight:

```text
Days     Leave   Arrive with   Capture, any   Circle at 100 km      Sum
           m/s           m/s            m/s                m/s      m/s
4.98      3084           835            146                823     3907
4.50      3084           844            149                826     3910
4.00      3087           878            161                838     3925
3.50      3094           954            189                866     3960
3.00      3107          1098            248                924     4031
2.50      3136          1346            364               1040     4176
```

*Arrive with* is the speed relative to the Moon before the Moon pulls, *capture* is the burn 100
kilometers above the Moon that is just enough to stay, and *circle* is the burn into a round orbit
at this altitude.

The table takes the mean distance of the Moon. When it is near or far, the first burn changes by
about five meters per second.

## To the planets

Along half an ellipse from a circle 400 kilometers above the Earth to a low orbit (100 kilometers
high at Mercury, 300 at Venus and Mars, 5000 at the giants):

```text
           Leave   Arrive   Capture     Circle     Time   Lead angle   Window every
             m/s      m/s       m/s        m/s     days      degrees           days
Mercury     5537     9611      6310       7530      105        108.3            116
Venus       3461     2707       356       3318      146        -54.0            584
Mars        3571     2649       680       2091      259         44.3            780
Jupiter     6293     5643       273      17307      998         97.2            399
Saturn      7280     5443       425      10570     2208        106.1            378
Uranus      7980     4659       548       6270     5857        111.3            370
Neptune     8251     4054       379       6672    11182        113.2            367
```

A negative lead angle means that the planet is behind the Earth at the start. The orbits are taken
as circles, so the real windows differ, for Mars between 3.5 and 3.9 kilometers per second for the
first burn. Nobody flies to Neptune in thirty years. Voyager 2 took twelve, with three planets on
the way that helped. And 17 kilometers per second for a low orbit around Jupiter is one reason why
probes there stay on long ellipses.

```rust
/// The burn that leaves a circular orbit so that `excess` m/s remain far away. The same
/// burn, turned around, catches a ship that arrives with this speed.
fn leave(body: &Body, altitude: f64, excess: f64) -> f64 {
    let circular = body.circular_speed(altitude);
    excess.hypot(circular * std::f64::consts::SQRT_2) - circular
}
```

## What the ships can do

```text
                Empty  Propellant  Exhaust   Delta-v   Acceleration   100 m/s take
                    t           t     km/s      km/s   full   empty         s     kg
ShuttlePB         0.5        0.75    50.00     45.81   24.0    60.0       4.2    2.5
Delta-glider     11.6       12.90    40.00     29.91   13.1    27.6       7.6   61.2
Delta-glider S   16.1       10.40    40.00     19.93   12.1    19.9       8.3   66.2
Shuttle-A        15.7       71.50    30.00     51.44   24.4   135.6       4.1  290.2
Atlantis, OMS    77.6       13.45     3.10      0.50    0.6     0.7     167.7 2890.0
```

The masses and engines are those of the original's ships. *Acceleration* is that of the main engines
in m/s², with full and with empty tanks. The last columns are the burn time and the propellant for
100 meters per second with full tanks.

Four of the five ships are science fiction. Their engines have exhaust speeds of 30 to 50 kilometers
per second and at the same time the thrust of a jet. Real engines have one or the other: chemical
ones reach 4.5 kilometers per second, ion engines 30 to 50 with the push of a sheet of paper.
Atlantis has the real numbers, and with 500 meters per second, planning begins to matter.

The propellant of the attitude thrusters is counted as part of the empty mass. The Delta-glider S
has a second kind of propellant for its ramjets, which is counted in the same way.
