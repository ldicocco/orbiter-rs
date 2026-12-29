#!/usr/bin/env python3
"""Fetch positions of planets and moons from JPL Horizons, to judge our theories by.

    tools/horizons.py            rewrite golden/horizons.json

The oracle (oracle/) says whether the port computes what the original computes. This file
says how far both are from the best knowledge of today, the ephemerides of the Jet
Propulsion Laboratory. The vectors are relative to the parent, in the axes of the ecliptic of
J2000, in meters and meters per second, with y and z exchanged as in all of Orbiter.

https://ssd-api.jpl.nasa.gov/doc/horizons.html
"""

from __future__ import annotations

import json
import re
import sys
import time
import urllib.parse
import urllib.request
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "golden" / "horizons.json"
URL = "https://ssd.jpl.nasa.gov/api/horizons.api"
# 1900-01-01, J2000, 2026-12-28 and 2090-03-26, as Modified Julian Dates (TDB).
CENTURIES = [15020.0, 51544.5, 61402.0, 84500.0]
# 1 January of 2010, 2011 and 2012. The original's files give the mean orbits of some moons
# for the first of these dates.
FROM_2010 = [55197.0, 55562.0, 55927.0]
ON_MEAN_ORBITS = [
    "Hyperion", "Miranda", "Ariel", "Umbriel", "Titania", "Oberon", "Triton",
]

# Name: the number of the body, the number of the center. 4 to 8 are barycenters.
SUN, EARTH, MARS, JUPITER, SATURN, URANUS, NEPTUNE = 10, 399, 499, 599, 699, 799, 899
BODIES = {
    "Sun": (10, 0), "Mercury": (199, SUN), "Venus": (299, SUN), "Earth": (399, SUN),
    "Mars": (4, SUN), "Jupiter": (5, SUN), "Saturn": (6, SUN), "Uranus": (7, SUN),
    "Neptune": (8, SUN), "Moon": (301, EARTH), "Phobos": (401, MARS), "Deimos": (402, MARS),
    "Io": (501, JUPITER), "Europa": (502, JUPITER), "Ganymede": (503, JUPITER),
    "Callisto": (504, JUPITER), "Mimas": (601, SATURN), "Enceladus": (602, SATURN),
    "Tethys": (603, SATURN), "Dione": (604, SATURN), "Rhea": (605, SATURN),
    "Titan": (606, SATURN), "Hyperion": (607, SATURN), "Iapetus": (608, SATURN),
    "Ariel": (701, URANUS), "Umbriel": (702, URANUS), "Titania": (703, URANUS),
    "Oberon": (704, URANUS), "Miranda": (705, URANUS), "Triton": (801, NEPTUNE),
    "Nereid": (802, NEPTUNE), "Proteus": (808, NEPTUNE),
}


def fetch(body: int, center: int, dates: list[float]) -> list[list[float]]:
    query = {
        "format": "text", "COMMAND": f"'{body}'", "OBJ_DATA": "NO", "MAKE_EPHEM": "YES",
        "EPHEM_TYPE": "VECTORS", "CENTER": f"'500@{center}'", "REF_PLANE": "ECLIPTIC",
        "REF_SYSTEM": "ICRF", "OUT_UNITS": "KM-S", "VEC_TABLE": "2", "CSV_FORMAT": "YES",
        "TIME_TYPE": "TDB", "TLIST_TYPE": "MJD", "TLIST": " ".join(f"'{d}'" for d in dates),
    }
    with urllib.request.urlopen(f"{URL}?{urllib.parse.urlencode(query)}", timeout=60) as reply:
        text = reply.read().decode()
    table = re.search(r"\$\$SOE\n(.*?)\$\$EOE", text, re.S)
    if not table:
        raise SystemExit(f"no vectors for {body}:\n{text[-1500:]}")
    states = []
    for line, date in zip(table.group(1).strip().splitlines(), dates, strict=True):
        cells = line.split(",")
        if abs(float(cells[0]) - 2400000.5 - date) > 1e-6:
            raise SystemExit(f"{body}: asked for {date}, got {cells[0]}")
        x, y, z, vx, vy, vz = (round(float(cell) * 1e3, 9) for cell in cells[2:8])
        states.append([x, z, y, vx, vz, vy])
    return states


def table(names: list[str], dates: list[float]) -> str:
    lines = []
    for name in names:
        body = {"name": name, "state": fetch(*BODIES[name], dates)}
        lines.append("  " + json.dumps(body))
        print(f"{name}: {len(dates)} dates")
        time.sleep(0.3)
    return f'{{"mjd": {json.dumps(dates)}, "bodies": [\n' + ",\n".join(lines) + "\n]}"


def main() -> int:
    centuries = table(list(BODIES), CENTURIES)
    from_2010 = table(ON_MEAN_ORBITS, FROM_2010)
    OUT.write_text(f'{{"centuries": {centuries},\n"from_2010": {from_2010}}}\n', encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
