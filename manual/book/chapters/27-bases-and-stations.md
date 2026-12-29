# Chapter 27 · Bases and Stations

> [!NOTE]
> **Status.** The bases and the stations work today, with their buildings, runways and pads, their
> docking ports and all their transmitters. The information window, the large map and the names on
> the ground are planned for M5. Positions, frequencies and orbits on these pages are read from the
> files of the original simulator; where those differ from the real places, the files count here.

Where can you start, and where can you land? This chapter is the address book: all bases of the
standard installation, their runways and frequencies, and the stations above them. Keep it next to
you when you plan a flight. How to tune a radio is in Chapter 20, how a landing works in Chapter 25.

## All bases of the Earth

![The bases of the Earth on a grid of longitude and latitude; the numbers are those of the table.](../images/ch27-world.svg)

Most of these places are launch sites with one simple pad. Six have a runway. Longitudes to the east
and latitudes to the north are positive, as in the scenario files.

| No. | Base | Longitude | Latitude | What is there |
|---:|---|---:|---:|---|
| 1 | Cape Canaveral | −80.65° | +28.58° | 2 runways, 10 landing pads |
| 2 | Habana | −82.40° | +23.00° | runway, 4 pads |
| 3 | White Sands | −106.42° | +32.94° | 3 runways |
| 4 | Edwards | −117.89° | +34.92° | runway |
| 5 | Baikonur | +63.33° | +45.92° | runway, 7 pads |
| 6 | Woomera | +136.80° | −31.10° | runway, 8 pads |
| 7 | Kourou | −52.73° | +5.20° | 4 pads |
| 8 | Alcantara | −44.38° | −2.28° | pad |
| 9 | Wallops Island | −75.48° | +37.83° | pad |
| 10 | Matagorda | −96.50° | +28.50° | pad |
| 11 | Vandenberg | −120.62° | +34.58° | pad |
| 12 | Gran Canaria | −15.20° | +27.60° | pad |
| 13 | Hammaguira | −3.08° | +34.00° | pad |
| 14 | Salto di Quirra | +9.65° | +39.50° | pad |
| 15 | Peenemünde | +13.90° | +54.10° | pad |
| 16 | Plesetsk | +40.35° | +62.00° | pad |
| 17 | Barent Sea | +35.30° | +69.30° | pad |
| 18 | Kapustin Yar | +45.80° | +48.51° | pad |
| 19 | Palmachim | +34.70° | +31.90° | pad |
| 20 | Al Anbar | +43.00° | +33.50° | pad |
| 21 | San Marco | +40.21° | −2.93° | pad |
| 22 | Overberg | +20.32° | −34.58° | pad |
| 23 | Sriharikota | +80.30° | +13.80° | pad |
| 24 | Jiuquan | +100.30° | +41.10° | pad |
| 25 | Taiyuan | +111.50° | +37.80° | pad |
| 26 | Wuzhai | +108.20° | +38.60° | pad |
| 27 | Xichang | +102.30° | +28.10° | pad |
| 28 | Jingyu | +126.50° | +42.20° | pad |
| 29 | Musudan | +129.50° | +40.50° | pad |
| 30 | Svobodniy | +138.50° | +51.50° | pad |
| 31 | Kagoshima | +131.10° | +31.25° | pad |
| 32 | Tanegashima | +131.00° | +30.40° | pad |
| 33 | Doberai | +132.50° | −1.00° | 6 pads |

> [!TIP]
> The latitude of a base decides about the orbits you reach cheaply. A launch straight to the east
> gives an orbit whose inclination equals the latitude. Every other direction makes it larger, none
> smaller. From Kourou you reach orbits above the equator, from Plesetsk you do not.

In the desert of California several fields lie close together. The standard installation knows
Edwards, Mojave, Palmdale, China Lake and Inyokern; number 4 stands for all of them:

![The Californian bases, true to scale: from Edwards to Mojave it is only 28 kilometers.](../images/ch27-california.svg)

## Runways

A runway is named after its compass direction, without the last digit: runway 33 leads toward 330°,
and the same concrete from the other end is runway 15. The ILS frequency belongs to one direction.
Its beam reaches 30 kilometers.

| Base | Length | Directions | ILS |
|---|---:|---|---|
| Cape Canaveral, SLF | 5,131 m | 33 / 15 | 134.20 for both |
| Cape Canaveral, Skid Strip | 3,055 m | 31 / 13 | 132.60 for both |
| Habana | 4,434 m | 060° / 240° | 110.50, one direction |
| Edwards | 4,594 m | 238° / 058° | 110.10 |
| White Sands | 11,000 m | 008° / 188° | 124.0 to 124.5 |
| White Sands | 11,000 m | 244° / 064° | 124.0 to 124.5 |
| White Sands | 3,900 m | 220° / 040° | 124.0 to 124.5 |
| Baikonur | 4,500 m | 246° / 066° | 124.0 and 124.1 |
| Woomera | 2,382 m | 006° / 186° | none |

For the first landing take White Sands: eleven kilometers of dry lake forgive everything. The
Delta-glider needs less than three; Atlantis wants more than four.

## Cape Canaveral

![Cape Canaveral, true to scale: the two runways, the landing pads and the radio beacon.](../images/ch27-cape.svg)

This is the home of most scenarios. In the north lies the long runway of the Space Shuttle (SLF),
where the missions of this manual start and end. Seven kilometers south of the position of the base
there are ten landing pads for vertical flight. The VOR beacon stands 17 kilometers to the south, 11
to the east; at the end of an approach do not fly to it, but to the runway.

| Radio | Frequency | Range |
|---|---|---|
| VOR `KSCX` | 112.70 MHz | 500 km |
| ILS runway 33 and 15 | 134.20 MHz | 30 km |
| ILS runway 31 and 13 | 132.60 MHz | 30 km |
| Landing pads (VTOL) | 128.10, 128.20 and 132.05 to 132.75 MHz | the last kilometers |

Besides the beacons of the bases, the original knows about 3,250 real VOR beacons on the whole
Earth. The map (`Ctrl`+`M`) shows them, and any of them helps you to find your way.

Habana, the neighbor in the south, has the beacon `UHA` on 116.10 MHz (400 km). The flight from the
Cape to Habana covers 640 kilometers. It is a good first journey in the air.

## Brighton Beach on the Moon

![Brighton Beach from above: six pads around a center, each with its own frequency.](../images/ch27-brighton.svg)

An invented base with a real position: 33.4° west, 41.1° north, at the edge of the Mare Imbrium. Six
pads stand in a circle, and you can ask each one on its own frequency:

| Pad | Direction from the center | VTOL |
|---:|---|---|
| 1 | south | 132.20 MHz |
| 2 | southwest | 132.30 MHz |
| 3 | northwest | 132.40 MHz |
| 4 | north | 132.50 MHz |
| 5 | northeast | 132.60 MHz |
| 6 | southeast | 132.70 MHz |

The beacon `LBB` on 116.30 MHz reaches 500 kilometers. Remember that the base lies about 2.5
kilometers *below* the Moon's mean radius. Chapter 24 tells how to land here.

## Olympus on Mars

The other base outside the Earth stands near the greatest volcano of the solar system: 135.4° west,
12.7° north. Its beacon `OSRB` transmits on 114.20 MHz, and its pads use 129.70, 132.20 and 132.10
MHz. Mars has thin air: wings carry little, and the hover engines must do the work. The scenario is
`Shuttle-A/Olympus spaceport on Mars`.

## The stations

![The planes of the two stations of the Earth: the ISS passes over most inhabited countries, Mir stays near the tropics.](../images/ch27-planes.svg)

| | ISS | Mir | Luna-OB1 |
|---|---|---|---|
| Around | Earth | Earth | Moon |
| Height | 364 km | 306 km | 500 km |
| Inclination | 51.6° | 26.9° | over the poles |
| One turn | 92 min | 90½ min | 158 min |
| Transponder (XPDR) | 131.30 | 132.10 | 132.70 |
| Docking ports (IDS) | 137.40, .30, .20, .10, 137.00 | 135.00, .10, .20 | 136.00, 136.20 |

The heights hold for the scenarios of this manual. Other scenarios may begin with other orbits,
since each one brings its own list of ships: in `Challenges/Challenge 2 - Lunar transfer` Luna-OB1
flies only 127 kilometers high, and near the Moon's equator.

**Getting there.** From Cape Canaveral, at 28.6° of latitude, you can launch directly into the plane
of the ISS, twice a day (Chapter 21). For Mir it is not quite possible: its plane is inclined by
26.9°, a little less than the latitude of the Cape. Launch straight east at the right moment and
turn the last two degrees in orbit. The real Mir flew at 51.6°; this one lies close to the plane of
the planets, so that flights to Mars can begin there.

![The orbit of Luna-OB1: it leads over the poles, and the Moon turns below it.](../images/ch27-lunar-orbit.svg)

**Luna-OB1** flies over the poles of the Moon. Therefore it passes over every place of the ground,
Brighton Beach included, and you can launch into its plane from there twice in each turn of the
Moon, that is, about every two weeks. The Moon turns so slowly that a missed window hurts. A plane
change of a few degrees is then the cheaper way.

## All frequencies on one page

| Station or base | Kind | MHz |
|---|---|---|
| ISS | XPDR / IDS | 131.30 / 137.40, 137.30, 137.20, 137.10, 137.00 |
| Mir | XPDR / IDS | 132.10 / 135.00, 135.10, 135.20 |
| Luna-OB1 | XPDR / IDS | 132.70 / 136.00, 136.20 |
| Cape Canaveral | VOR / ILS | 112.70 / 134.20, 132.60 |
| Habana | VOR / ILS | 116.10 / 110.50 |
| Edwards | ILS | 110.10 |
| White Sands | ILS | 124.0 to 124.5 |
| Baikonur | ILS | 124.0, 124.1 |
| Brighton Beach | VOR / VTOL | 116.30 / 132.20 to 132.70 |
| Olympus | VOR / VTOL | 114.20 / 129.70, 132.10, 132.20 |

## Finding a base in the simulator

`Ctrl`+`I` opens the information window: choose a planet, then the base, and you see its position,
its runways, its pads and its frequencies. `Ctrl`+`M` shows the map with all bases. For the ship,
the Map MFD does the same: `Shift`+`T`, then the name (Chapter 16). In the planetarium (`F9`) the
names stand directly on the planet.

How a base becomes a place on a turning planet is told in Volume 3, Chapter 12, and how beacons and
beams lead you to the runway in Chapter 13 there.
