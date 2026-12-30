#!/usr/bin/env python3
"""Fetch the paths of planets and moons from JPL, and make an add-on of them.

    tools/kernels.py                                every body, 2000 to 2050 (270 MB)
    tools/kernels.py --from 1977 --to 1990          other years
    tools/kernels.py --without Phobos Deimos Proteus     half the size: small moons are fast
    tools/kernels.py --only Sun Earth Moon          these bodies; the others get no kernel
    tools/kernels.py --into FOLDER                  somewhere else than data/Add-ons/SPICE
    tools/kernels.py --sizes                        what each body costs; fetches no paths
    tools/kernels.py --golden                       rewrite golden/winter.bsp and spice.json

The Jet Propulsion Laboratory publishes the paths as *kernels* of its SPICE system. The ten
files that the original's instructions name have 7.5 gigabytes together. This tool reads their
tables of contents and then only those pieces that you need, and writes them into one file,
Kernels/orbiter.bsp. Beside it come the configuration files that the original has
for SPICE, so that the folder is an add-on:

    cargo run --release -- --add-on data/Add-ons/SPICE

The file is described in "SPK Required Reading" and "DAF Required Reading",
https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/. NAIF's rules allow changed kernels, if
they have a new name and a comment that says who changed them.

`--golden` needs CSPICE, NASA's own library, by way of `pip install spiceypy`.
"""

from __future__ import annotations

import argparse
import json
import shutil
import struct
import sys
import time
import urllib.error
import urllib.request
from dataclasses import dataclass, replace
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONFIG = ROOT / "upstream" / "Src" / "Celbody" / "SPICE" / "Config"
ADD_ON = ROOT / "data" / "Add-ons" / "SPICE"
GOLDEN = ROOT / "golden"

NAIF = "https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk"
SSD = "https://ssd.jpl.nasa.gov/ftp/eph"
# The same files and bodies as in the original's Kernels/orbiter.mrg.
SOURCES = {
    f"{NAIF}/planets/de442.bsp": [10, 1, 199, 2, 299, 3, 399, 301, 4, 5, 6, 7, 8, 9],
    f"{NAIF}/satellites/mar099.bsp": [499, 401, 402],
    f"{NAIF}/satellites/jup365.bsp": [599, 501, 502, 503, 504, 505],
    f"{SSD}/satellites/bsp/jup344.bsp": [506],
    f"{NAIF}/satellites/sat441.bsp": [699, *range(601, 610)],
    f"{SSD}/satellites/bsp/ura182.bsp": [799, *range(701, 706)],
    f"{NAIF}/satellites/nep098_part-1.bsp": [899, 801, 802],
    f"{NAIF}/satellites/nep098_part-3.bsp": [808],
    f"{NAIF}/satellites/plu060.bsp": [999, 901, 902, 903],
    f"{SSD}/small_bodies/asteroids_de441/sb441-n16.bsp": [2000004, 2000001],
}
# The names of the configuration files, and the numbers that JPL gave the bodies.
BODIES = {
    "Sun": 10, "Mercury": 199, "Venus": 299, "Earth": 399, "Moon": 301, "Mars": 499,
    "Phobos": 401, "Deimos": 402, "Vesta": 2000004, "Ceres": 2000001, "Jupiter": 599,
    "Io": 501, "Europa": 502, "Ganymede": 503, "Callisto": 504, "Amalthea": 505,
    "Himalia": 506, "Saturn": 699, "Mimas": 601, "Enceladus": 602, "Tethys": 603,
    "Dione": 604, "Rhea": 605, "Titan": 606, "Hyperion": 607, "Iapetus": 608, "Phoebe": 609,
    "Uranus": 799, "Ariel": 701, "Umbriel": 702, "Titania": 703, "Oberon": 704,
    "Miranda": 705, "Neptune": 899, "Triton": 801, "Nereid": 802, "Proteus": 808,
    "Pluto": 999, "Charon": 901, "Nix": 902, "Hydra": 903,
}

RECORD = 1024
WORD = 8
SUMMARY = struct.Struct("<2d6i")
# So many bytes at once. A connection that breaks costs no more than this.
PORTION = 16 << 20


# --------------------------------------------------------------------------------------
# Reading a file that is on a server
# --------------------------------------------------------------------------------------
@dataclass(frozen=True)
class Segment:
    """The path of one body for some time, in pieces of equal length."""

    url: str
    begin: float
    end: float
    body: int
    center: int
    frame: int
    kind: int
    first: int  # the number of its first word, counted from 1
    start: float  # when the first piece begins
    length: float  # of a piece, in seconds
    size: int  # words in a piece
    count: int  # pieces

    @property
    def bytes(self) -> int:
        return self.size * self.count * WORD

    def between(self, begin: float, end: float) -> Segment:
        """The pieces that are necessary for these seconds."""
        begin, end = max(begin, self.begin), min(end, self.end)
        before = min(int((begin - self.start) // self.length), self.count - 1)
        last = min(int((end - self.start) // self.length), self.count - 1)
        return replace(
            self, begin=begin, end=end, first=self.first + before * self.size,
            start=self.start + before * self.length, count=last - before + 1)


def fetch(url: str, first: int, count: int) -> bytes:
    """So many bytes of a file, without the rest."""
    span = {"Range": f"bytes={first}-{first + count - 1}", "User-Agent": "kernel-reader"}
    for attempt in range(5):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers=span),
                                        timeout=120) as reply:
                if reply.status != 206:
                    raise SystemExit(f"{url}: the server sends only whole files")
                data = reply.read()
            if len(data) == count:
                return data
        except (urllib.error.URLError, TimeoutError, ConnectionError) as error:
            print(f"  {error}; once more", file=sys.stderr)
        time.sleep(2 ** attempt)
    raise SystemExit(f"{url}: gave up after five attempts")


def segments(url: str, wanted: set[int]) -> list[Segment]:
    """The table of contents of a kernel, as far as it is about these bodies."""
    head = fetch(url, 0, RECORD)
    numbers = struct.unpack("<ii", head[8:16])
    if not head.startswith(b"DAF/SPK") or head[88:96] != b"LTL-IEEE" or numbers != (2, 6):
        raise SystemExit(f"{url}: not a kernel that this tool can read")
    found = []
    record = struct.unpack("<i", head[76:80])[0]
    while record:
        table = fetch(url, (record - 1) * RECORD, RECORD)
        following, _, count = struct.unpack("<3d", table[:24])
        for number in range(int(count)):
            begin, end, body, center, frame, kind, first, last = SUMMARY.unpack_from(
                table, 24 + number * SUMMARY.size)
            if body not in wanted:
                continue
            if (frame, kind) != (1, 2):
                raise SystemExit(f"{url}: body {body} has another kind of path ({kind})")
            start, length, size, pieces = struct.unpack(
                "<4d", fetch(url, (last - 4) * WORD, 4 * WORD))
            found.append(Segment(url, begin, end, body, center, frame, kind, first,
                                 start, length, int(size), int(pieces)))
        record = int(following)
    return found


# --------------------------------------------------------------------------------------
# Writing a smaller one
# --------------------------------------------------------------------------------------
def comment(found: list[Segment], years: str) -> bytes:
    """What the rules want to know, in the part of the file for remarks."""
    names = sorted({Path(segment.url).name for segment in found})
    lines = [
        "This is NOT one of the files of the Jet Propulsion Laboratory.",
        "It was cut out of them by tools/kernels.py of orbiter-rs, for flights in a",
        f"simulator, on {date.today():%Y-%m-%d}, for {years}. The coefficients are unchanged.",
        "Do not ask NAIF about it. For work that matters, take the originals:",
        *names,
    ]
    return "\0".join(lines).encode("ascii") + b"\0\x04"


def write(path: Path, found: list[Segment], years: str) -> None:
    """Puts the pieces of all segments into one file: a head, the comment, the table of
    contents, and then the numbers."""
    # The original kernel has the last word where two segments overlap, and so has this one.
    remarks = comment(found, years)
    pages = [remarks[at:at + 1000].ljust(RECORD, b"\0") for at in range(0, len(remarks), 1000)]
    on_one = 25
    tables = [found[at:at + on_one] for at in range(0, len(found), on_one)]
    contents = 2 + len(pages)
    word = (contents - 1 + 2 * len(tables)) * RECORD // WORD + 1
    summaries, trailers = [], []
    for segment in found:
        words = segment.size * segment.count + 4
        summaries.append(SUMMARY.pack(
            segment.begin, segment.end, segment.body, segment.center, segment.frame,
            segment.kind, word, word + words - 1))
        trailers.append(struct.pack(
            "<4d", segment.start, segment.length, segment.size, segment.count))
        word += words
    path.parent.mkdir(parents=True, exist_ok=True)
    part = path.with_suffix(".part")
    total = sum(segment.bytes for segment in found)
    with part.open("wb") as file:
        last = contents + 2 * (len(tables) - 1)
        head = b"DAF/SPK " + struct.pack("<2i", 2, 6)
        head += b"cut by orbiter-rs from kernels of JPL".ljust(60)
        head += struct.pack("<3i", contents, last, word) + b"LTL-IEEE"
        head = head.ljust(699, b"\0")
        # Whoever copies the file as if it were a text damages this line first.
        head += b"FTPSTR:\r:\n:\r\n:\r\0:\x81:\x10\xce:ENDFTP"
        file.write(head.ljust(RECORD, b"\0"))
        file.writelines(pages)
        for number, table in enumerate(tables):
            place = contents + 2 * number
            following = place + 2 if number + 1 < len(tables) else 0
            before = place - 2 if number else 0
            at = number * on_one
            page = struct.pack("<3d", following, before, len(table))
            page += b"".join(summaries[at:at + on_one])
            file.write(page.ljust(RECORD, b"\0"))
            names = (Path(segment.url).name.encode()[:40].ljust(40) for segment in table)
            file.write(b"".join(names).ljust(RECORD, b" "))
        done = 0
        for segment, trailer in zip(found, trailers):
            first = (segment.first - 1) * WORD
            for at in range(0, segment.bytes, PORTION):
                file.write(fetch(segment.url, first + at, min(PORTION, segment.bytes - at)))
            file.write(trailer)
            done += segment.bytes
            if sys.stderr.isatty():
                print(f"\r{done / 1e6:7.1f} of {total / 1e6:.1f} MB", end="", file=sys.stderr)
        # The last record is full, too.
        file.write(b"\0" * (-file.tell() % RECORD))
    if sys.stderr.isatty():
        print(file=sys.stderr)
    part.replace(path)


# --------------------------------------------------------------------------------------
# What the simulator needs besides
# --------------------------------------------------------------------------------------
def configuration(folder: Path, names: list[str]) -> None:
    """The original's files for these bodies. The list of the solar system gets shorter if
    some of them have no path."""
    if not CONFIG.is_dir():
        raise SystemExit("run `tools/upstream.py fetch` first")
    shutil.copytree(CONFIG, folder, dirs_exist_ok=True)
    text = (CONFIG / "Sol.cfg").read_text(encoding="latin-1")
    counts: dict[str, int] = {}
    kept = []
    for line in text.splitlines():
        key, _, name = (part.strip() for part in line.partition("="))
        group = key.rstrip("0123456789")
        if group.endswith(("Star", "Planet", "Moon")):
            owner = group.partition(":")[0]
            if name not in names or (":" in group and owner not in names):
                continue
            counts[group] = counts.get(group, 0) + 1
            line = f"{group}{counts[group]} = {name}"
        kept.append(line)
    (folder / "Sol.cfg").write_text("\n".join(kept) + "\n", encoding="latin-1")


def seconds(year: float) -> float:
    """From the epoch J2000 to the beginning of a year."""
    return (date(int(year), 1, 1) - date(2000, 1, 1)).days * 86400.0 - 43200.0


def needed(names: list[str]) -> set[int]:
    """The bodies themselves, and the points from which JPL measures them."""
    numbers = {BODIES[name] for name in names}
    centers = {number // 100 for number in numbers if 100 <= number < 1000}
    return numbers | centers | {10}


def contents(numbers: set[int], begin: float, end: float) -> list[Segment]:
    found = []
    for url, bodies in SOURCES.items():
        if numbers.isdisjoint(bodies):
            continue
        print(f"{Path(url).name} ...", file=sys.stderr)
        inside = [segment.between(begin, end)
                  for segment in segments(url, numbers.intersection(bodies))
                  if segment.begin < end and segment.end > begin]
        missing = numbers.intersection(bodies) - {segment.body for segment in inside}
        if missing:
            raise SystemExit(f"{url} knows nothing about {sorted(missing)} in these years")
        found += inside
    return found


# --------------------------------------------------------------------------------------
# A small kernel for the tests
# --------------------------------------------------------------------------------------
def golden() -> None:
    """Two months of the large bodies and of one fast moon, and where CSPICE has them."""
    try:
        import spiceypy as spice
    except ImportError:
        raise SystemExit("this needs CSPICE: pip install spiceypy") from None
    month = 86400.0 * 31
    begin = seconds(2026) + 334 * 86400.0
    large = ["Sun", "Mercury", "Venus", "Earth", "Moon"]
    planets = set(range(1, 10)) | needed(large)
    found = contents(planets, begin, begin + 2 * month)
    # A few days of Jupiter with Io, which goes around it in less than two.
    found += contents({599, 501}, begin + month, begin + month + 4 * 86400.0)
    path = GOLDEN / "winter.bsp"
    write(path, found, "December 2026 and January 2027")
    spice.furnsh(str(path))
    asked = [
        (301, 399), (399, 301), (399, 10), (10, 0), (199, 10), (299, 10), (4, 10), (5, 10),
        (6, 10), (7, 10), (8, 10), (9, 10), (501, 599), (501, 301), (599, 10),
    ]
    moments = [begin, begin + 123456.789, begin + month, begin + month + 1.5 * 86400.0,
               begin + month + 2 * 86400.0, begin + 2 * month]
    answers = []
    for body, center in asked:
        for moment in moments:
            if {501, 599} & {body, center} and not 0 <= moment - begin - month <= 4 * 86400.0:
                continue
            for frame in ("J2000", "ECLIPJ2000"):
                state, _ = spice.spkgeo(body, moment, frame, center)
                answers.append({"body": body, "center": center, "seconds": moment,
                                "frame": frame, "state": [float(x) for x in state]})
    # Every name in the original's files, and the moons that JPL counts between them.
    keys = {"Body", "Origin", "Barycenter", "ParentBarycenter"}
    lines = [line.partition("=") for file in CONFIG.glob("*.cfg")
             for line in file.read_text(encoding="latin-1").splitlines()]
    named = {name.strip() for key, _, name in lines if key.strip() in keys}
    named |= {spice.bodc2n(number) for number in range(803, 808)}
    text = json.dumps({
        "library": spice.tkvrsn("TOOLKIT"),
        "states": answers,
        "names": {name: spice.bodn2c(name) for name in sorted(named)},
    }, indent=1)
    (GOLDEN / "spice.json").write_text(text + "\n", encoding="utf-8")
    print(f"{path.relative_to(ROOT)}: {path.stat().st_size} bytes; "
          f"spice.json: {len(answers)} states")


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--from", dest="first", type=int, default=2000, metavar="YEAR")
    parser.add_argument("--to", dest="last", type=int, default=2050, metavar="YEAR",
                        help="the first year that is not in the file any more")
    parser.add_argument("--only", nargs="+", choices=BODIES, default=list(BODIES),
                        metavar="BODY")
    parser.add_argument("--without", nargs="+", choices=BODIES, default=[], metavar="BODY")
    parser.add_argument("--into", type=Path, default=ADD_ON, metavar="FOLDER")
    parser.add_argument("--sizes", action="store_true")
    parser.add_argument("--golden", action="store_true")
    options = parser.parse_args()
    if options.golden:
        golden()
        return 0
    if not options.first < options.last:
        parser.error("--from must be before --to")
    names = [name for name in options.only if name not in options.without]
    # Without their planet, moons have nothing to go around.
    names = ["Sun", *(name for name in names if name != "Sun")]
    years = f"the years {options.first} to {options.last}"
    found = contents(needed(names), seconds(options.first), seconds(options.last))
    if options.sizes:
        labels = {number: name for name, number in BODIES.items()}
        sizes: dict[int, float] = {}
        for segment in found:
            sizes[segment.body] = sizes.get(segment.body, 0) + segment.bytes / 1e6
        for body, size in sorted(sizes.items(), key=lambda entry: -entry[1]):
            print(f"{size:8.2f} MB  {body:7}  {labels.get(body, 'barycenter')}")
    print(f"{sum(segment.bytes for segment in found) / 1e6:.1f} MB for {years}")
    if options.sizes:
        return 0
    path = options.into / "Kernels" / "orbiter.bsp"
    write(path, found, years)
    configuration(options.into / "Config", names)
    print(f"{path}\ncargo run --release -- --add-on {options.into}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
