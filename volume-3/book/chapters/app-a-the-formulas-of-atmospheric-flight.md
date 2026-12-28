# Appendix A · The Formulas of Atmospheric Flight

The formulas of this volume, with the chapters that derive them. Units are meters, kilograms,
seconds, kelvins and pascals. $r$ is the distance from the center of the planet, $z$ the
altitude, $R_p$ the radius of the planet, and $g = \mu/r^2$ the gravity at the place in
question.

## Air at rest

| Quantity | Formula | Chapter |
|---|---|---|
| equilibrium | $dp/dz = -\varrho g$ | 1 |
| ideal gas | $p = \varrho R T$ | 1 |
| scale height | $H = RT/g = p_0/(\varrho_0 g)$ | 1 |
| same temperature everywhere | $p = p_0\thinspace e^{-z/H}$ | 1 |
| geopotential altitude | $h = R_p z/(R_p + z)$ | 2 |
| layer with the gradient $\beta$ | $p = p_b\thinspace (T/T_b)^{-g_0/(R\beta)}$ | 2 |
| layer with $\beta = 0$ | $p = p_b\thinspace e^{-g_0 (h-h_b)/(R T_b)}$ | 2 |
| speed of sound | $c = \sqrt{\gamma R T}$ | 1 |

For the Earth $R = 287.05$ J/(kg K) and $\gamma = 1.4$ (in this table the ratio of the specific
heats; everywhere else $\gamma$ is the angle of the path).

## Forces

$$
q_\infty = \frac{1}{2}\varrho v^2, \qquad M = \frac{v}{c}, \qquad \mathrm{Re} = \frac{\varrho v c_w}{\mu_a}
$$

$c_w$ is the chord of the wing, and $\mu_a$ the viscosity of the air. The original uses the
constant $1.7894 \cdot 10^{-5}$ kg/(m s).

$$
L = c_L\thinspace  q_\infty S, \qquad D = c_D\thinspace  q_\infty S, \qquad M_y = c_M\thinspace  q_\infty S\thinspace  c_w
$$

With the velocity $(v_x, v_y, v_z)$ of the ship relative to the air, in the ship's own frame
($x$ right, $y$ up, $z$ forward):

$$
\alpha = \operatorname{atan2}(-v_y, v_z), \qquad \beta = \operatorname{atan2}(-v_x, v_z)
$$

| Sign | Meaning |
|---|---|
| $\alpha > 0$ | the nose is above the path, the air comes from below |
| $\beta > 0$ | the nose is to the right of the path, the air comes from the left |

Drag has the direction $-\mathbf{v}$, lift $(0, v_z, -v_y)$, and the force of a vertical fin
$(v_z, 0, -v_x)$, each divided by its length.

| Part of the drag coefficient | Formula |
|---|---|
| drag from lift | $c _{D,i} = c_L^2/(\pi A \epsilon)$ |
| waves, above the speed of sound | $c _{D,w} = c _\text{max}\sqrt{(M_3^2 - 1)/(M^2 - 1)}$ for $M > M_3$ |

$A$ is the span squared over the area, and $\epsilon$ the efficiency (0.7 for the
Delta-glider). The function for waves in the original is zero below the Mach number $M_1$,
rises evenly to $c _\text{max}$ at $M_2$, is constant to $M_3$, and falls from there. The
Delta-glider has $M_1 = 0.75$, $M_2 = 1$, $M_3 = 1.1$ and $c _\text{max} = 0.04$.

## Steady flight

| Quantity | Formula |
|---|---|
| terminal speed of a fall | $v = \sqrt{2mg/(\varrho\thinspace  c_D S)}$ |
| speed at which lift carries the ship | $v = \sqrt{2mg/(\varrho\thinspace  c_L S)}$ |
| glide angle, without engine | $\tan\gamma = -D/L$ |
| glide distance from the height $h$ | $s = h\thinspace L/D$ |
| coordinated turn with the bank $\varphi$ | $r_t = v^2/(g\tan\varphi)$ |
| load in this turn | $n = 1/\cos\varphi$ |
| period of the phugoid | $T \approx \sqrt{2}\thinspace \pi\thinspace  v/g$ |

The output of `appa_flight` for the Delta-glider:

```text
Delta-glider of 15 tonnes at the mean radius: lift equals weight at
             density    15 degrees    20 degrees
Earth      1.225 kg/m³     61.8 m/s      51.7 m/s
Mars       0.020 kg/m³    297.9 m/s     249.2 m/s
Venus     65.000 kg/m³      8.1 m/s       6.7 m/s
Titan      6.131 kg/m³     10.3 m/s       8.6 m/s

Delta-glider: the angle of attack for the longest glide
  Mach     angle    lift / drag    glide angle
  0.30      2.9°          7.11           8.0°
  0.80      4.1°          5.69          10.0°
  1.05      7.4°          3.62          15.5°
  1.50      5.1°          4.83          11.7°
  3.00      3.9°          5.89           9.6°
  6.00      3.4°          6.45           8.8°
 20.00      3.1°          6.90           8.3°

Entry without lift: largest deceleration, in units of 9.81 m/s²
                              2°      5°     10°     30°     90°
Earth, from low orbit        5.6    14.0    27.9    80.4   160.7
Earth, from the Moon        11.2    27.9    55.5   159.8   319.7
Mars, from low orbit         1.0     2.4     4.7    13.7    27.4
Mars, from the Earth         2.8     7.0    14.0    40.2    80.4

Launch to 200 km, northward branch: heading over the ground, gain in speed
                    latitude    orbit at 28.6°          51.6°          90.0°
Kourou                 5.24°     60.2°  405     35.8°  280     -3.4°  -14
Cape Canaveral        28.58°     88.8°  408     42.8°  283     -3.0°  -11
Baikonur              45.96°              –     62.2°  287     -2.4°   -7
```

The last two tables belong to the next sections. A few remarks:

- The Delta-glider with 15 tonnes needs 62 meters per second to stay in the air on Earth. On
  Mars it needs almost 300, more than the speed of sound there, and on Venus and Titan it could
  take off at the speed of a cyclist.
- The best glide is at three to seven degrees. The original has a wing that is nearly as good
  at Mach 20 as at Mach 0.3, which no real wing is.
- Entry without lift is only for steel balls if the angle is not small.

## Moving through the air

A ship as a point with the thrust $F$ at the angle $\alpha$ to its path, over a planet that
does not turn:

$$
\frac{dv}{dt} = \frac{F\cos\alpha - D}{m} - g\sin\gamma
$$

$$
\frac{d\gamma}{dt} = \frac{F\sin\alpha + L\cos\varphi}{m v} - \left(\frac{g}{v} - \frac{v}{r}\right)\cos\gamma
$$

$$
\frac{dz}{dt} = v\sin\gamma, \qquad \frac{ds}{dt} = \frac{R_p}{r}\thinspace  v\cos\gamma
$$

![Speed and altitude on Earth. The Delta-glider can fly level to the right of the violet line; far right, an orbit carries it without any air.](../images/appa-regimes.svg)

## Up

| Quantity | Formula | Chapter |
|---|---|---|
| gravity loss | $\int g\sin\gamma\thinspace  dt$ | 5 |
| drag loss | $\int D/m\enspace  dt$ | 5 |
| steering loss | $\int (F/m)(1 - \cos\alpha)\thinspace  dt$ | 5 |
| guidance to the height $h_t$ in the time $t$ | $a = 6(h_t - h)/t^2 - 4\dot h/t$ | 5 |

The azimuth $A$ of an orbit with the inclination $i$ over the latitude $\phi$, counted from
north to east, and the heading $A'$ over the turning ground with the speed
$v_g = (2\pi R_p/T _\text{sid})\cos\phi$:

$$
\sin A = \frac{\cos i}{\cos\phi}, \qquad \tan A' = \frac{v\sin A - v_g}{v\cos A}
$$

The second solution, $180° - A$, starts toward the south. In the table above the first number
is $A'$, and the second is what the turning Earth saves, in meters per second. To the pole it
costs a little.

## Down

For a body without lift, in air with the scale height $H$, on a straight path with the entry
angle $\gamma_E$ (positive here) and $B = m/(c_D S)$:

| Quantity | Formula |
|---|---|
| speed at the density $\varrho$ | $v = v_E \exp\left(-\varrho H/(2 B\sin\gamma_E)\right)$ |
| largest deceleration | $a = v_E^2 \sin\gamma_E/(2eH)$ |
| speed at that moment | $v = v_E/\sqrt{e} = 0.61\thinspace  v_E$ |
| density at that moment | $\varrho = B\sin\gamma_E/H$ |
| heating at the nose | $\dot q = k\sqrt{\varrho/r_n}\enspace  v^3$ |
| glide with lift in balance | $\frac{1}{2}\varrho v^2 c_L S\cos\varphi = m\thinspace (g - v^2/r)$ |
| range of this glide | $s = \frac{1}{2}R_p\thinspace (L/D)\thinspace \ln\left[1/(1 - v_E^2/(g R_p))\right]$ |

$k = 1.74 \cdot 10^{-4}$ for the Earth and $1.90 \cdot 10^{-4}$ for Mars (Sutton and Graves),
in SI units. The table of the program uses $H = 7.1$ kilometers for the Earth, which fits the
altitudes where ships brake, and 8.4 for Mars. The formula is useful above about four degrees.
Below that, gravity bends the path, and the real load is higher: 9 instead of 6 $g$ at two
degrees.

## On the ground

| Quantity | Formula | Chapter |
|---|---|---|
| normal force of a contact point | $N = kx + c\dot x \geq 0$ | 10 |
| frequency, damping ratio | $\omega = \sqrt{k/m}$, $\zeta = c/(2\sqrt{km})$ | 10 |
| friction | at most $\mu N$, against the motion | 10 |
| braking distance | $s = v^2/(2\mu g)$ | 10 |
| depth of the sphere below a plane | $d^2/(2R_p)$ | 12 |
| distance of the horizon | $\sqrt{2R_p z}$ | 9 |

Directions on a sphere, from the place 1 to the place 2:

$$
\tan\frac{\sigma}{2} = \sqrt{\frac{a}{1-a}}, \qquad a = \sin^2\frac{\Delta\phi}{2} + \cos\phi_1\cos\phi_2\sin^2\frac{\Delta\lambda}{2}
$$

$$
\tan\psi = \frac{\sin\Delta\lambda\thinspace \cos\phi_2}{\cos\phi_1 \sin\phi_2 - \sin\phi_1\cos\phi_2\cos\Delta\lambda}
$$

The distance is $R_p\sigma$, and $\psi$ is the heading at the start.

## Light

| Quantity | Formula | Chapter |
|---|---|---|
| light left after the way $s$ | $T = \exp(-\int\beta\thinspace ds)$ | 14 |
| scattering by molecules | $\beta \sim \lambda^{-4}$, $P_R = \frac{3}{16\pi}(1 + \cos^2\theta)$ | 14 |
| angular radius of a sphere | $\alpha = \arcsin(R/d)$ | 15 |
| light in the penumbra, as in the original | $f = (\theta + \alpha_s - \alpha_p)/(2\alpha_s)$ | 15 |
| power of the air per area | $\frac{1}{2}\varrho v^3$ | 16 |

The exact part of a disc of the radius 1 that is covered by a disc of the radius $\rho$ at the
distance $d$, when the two edges cross:

$$
u = \frac{d^2 + 1 - \rho^2}{2d}, \qquad w = d - u
$$

$$
C = \frac{1}{\pi}\left[\arccos u - u\sqrt{1-u^2} + \rho^2\arccos\frac{w}{\rho} - w\sqrt{\rho^2 - w^2}\right]
$$
