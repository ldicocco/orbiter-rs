"""The books of this repository, and where each one keeps its files.

There are five: the four volumes of the book, for people who want to understand and build
the simulator, and the user manual, for people who want to fly it. All have the same
layout (`volume-N/` or `manual/`):

    README.md            the book's page: its contents (generated) and how to run its code
    book/OUTLINE.md      the scope of every chapter
    book/src/            chapter sources, part introductions and SUMMARY.md
    book/chapters/       generated: one .md per chapter, code included
    book/diagrams/       Graphviz sources of the concept diagrams
    book/images/         rendered diagrams, the figures drawn by figures/, and screens/
    book/*.pdf           generated: the whole book
    code/                the volume's examples (a Cargo package; not in the manual)

Outside the books, `crates/` is the simulator and `figures/` draws the figures with it.

Every tool takes `--volume N` (or `--volume manual`); without it, it works on all books.
"""

from __future__ import annotations

import argparse
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOOLS = ROOT / "tools"
FIGURES = ROOT / "figures"
TARGET = ROOT / "target" / "debug"

# The only place where the title is defined. The PDFs, their file names and the table in
# README.md take it from here.
SERIES_TITLE = "Falling Around the World"
SERIES_SUBTITLE = "Space Flight, Simulated Step by Step in Rust and Bevy"
MANUAL_TITLE = "Orbiter-rs User Manual"
AUTHOR = "Luciano Di Cocco"

# Windows would print in the character set of the country, which has no Greek letters.
for stream in (sys.stdout, sys.stderr):
    stream.reconfigure(encoding="utf-8")


@dataclass(frozen=True)
class Volume:
    """One of the five books. `key` is "1" to "4", or "manual"."""
    key: str
    title: str

    @property
    def is_manual(self) -> bool:
        return self.key == "manual"

    @property
    def name(self) -> str:
        """How the tools and the running headers call it."""
        return "User Manual" if self.is_manual else f"Volume {self.key}"

    @property
    def series(self) -> str:
        """The large title on the first page."""
        return MANUAL_TITLE if self.is_manual else SERIES_TITLE

    @property
    def running_title(self) -> str:
        return MANUAL_TITLE if self.is_manual else f"{SERIES_TITLE} · {self.name}"

    @property
    def dir(self) -> Path:
        return ROOT / ("manual" if self.is_manual else f"volume-{self.key}")

    @property
    def readme(self) -> Path:
        return self.dir / "README.md"

    @property
    def book(self) -> Path:
        return self.dir / "book"

    @property
    def src(self) -> Path:
        return self.book / "src"

    @property
    def chapters(self) -> Path:
        return self.book / "chapters"

    @property
    def images(self) -> Path:
        return self.book / "images"

    @property
    def screens(self) -> Path:
        """Screenshots, taken with tools/screenshot.py."""
        return self.images / "screens"

    @property
    def diagrams(self) -> Path:
        return self.book / "diagrams"

    @property
    def build(self) -> Path:
        return self.book / ".build"

    @property
    def pdf(self) -> Path:
        stem = self.series.replace(" ", "-")
        return self.book / (f"{stem}.pdf" if self.is_manual else f"{stem}-Volume-{self.key}.pdf")

    @property
    def code(self) -> Path:
        return self.dir / "code"

    @property
    def package(self) -> str:
        """The Cargo package with the examples."""
        return self.dir.name

    @property
    def has_code(self) -> bool:
        return (self.code / "Cargo.toml").exists()

    @property
    def output(self) -> Path:
        """Snapshots of the examples' output, included by the book."""
        return self.code / "output"

    @property
    def compile_fail(self) -> Path:
        """Programs that must be rejected, with their diagnostics."""
        return self.code / "compile_fail"


VOLUMES = [
    Volume("1", "Orbits"),
    Volume("2", "Ships"),
    Volume("3", "Air and Ground"),
    Volume("4", "The Program"),
]
MANUAL = Volume("manual", "How to Fly the Simulator")
BOOKS = [*VOLUMES, MANUAL]


def get(key: str) -> Volume:
    for vol in BOOKS:
        if vol.key == key:
            return vol
    raise SystemExit(f"there is no volume {key}")


def select(key: str | None) -> list[Volume]:
    """The book given with `--volume`, or every book."""
    return [get(key)] if key is not None else list(BOOKS)


def containing(path: Path) -> Volume | None:
    """The book whose directory contains `path`, if any."""
    path = path.resolve()
    for vol in BOOKS:
        if path == vol.dir or vol.dir in path.parents:
            return vol
    return None


def add_argument(parser: argparse.ArgumentParser, help: str = "only this book (default: every book)") -> None:
    parser.add_argument("--volume", "-v", choices=[v.key for v in BOOKS], help=help)
