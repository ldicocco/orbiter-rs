"""PDF generation for the books (called from tools/build_book.py).

Pipeline, inside a book's directory:
    book/src/NN-x.md --(expand includes)--> book/.build/NN-x.md
                     --(pandoc + tools/pandoc/filters.lua)--> book/.build/NN-x.typ
and the whole book is assembled from those Typst fragments (typst +
tools/typst/book.typ) into the PDF named in tools/volumes.py, the only one that is kept.
A single chapter can be typeset on its own as a preview, into book/.build/NN-x.pdf
(ignored by git).
"""

from __future__ import annotations

import datetime
import re
import shutil
import subprocess
import sys
from pathlib import Path

import build_book as bb
import volumes
from volumes import ROOT, TOOLS, Volume

try:
    from PIL import Image
except ImportError:
    Image = None  # the PDFs then keep the PNG files and can be four times as large

# Typst resolves paths that start with "/" against `--root` (the repository), so the
# generated files import the template the same way at any depth.
TEMPLATE_IMPORT = '#import "/tools/typst/book.typ": *'
FRAGMENT_IMPORT = '#import "/tools/typst/book.typ": callout, learn-box\n'
FILTER = TOOLS / "pandoc" / "filters.lua"


def run(cmd: list[str], cwd: Path | None = None) -> None:
    res = subprocess.run(cmd, cwd=cwd, capture_output=True, encoding="utf-8")
    if res.returncode != 0:
        sys.stderr.write(res.stdout + res.stderr)
        raise SystemExit(f"command failed: {' '.join(cmd)}")
    if res.stderr.strip():
        # typst/pandoc warnings: show them, they usually point at real problems
        sys.stderr.write(res.stderr)


def to_typst(build: Path, src_md: Path, stem: str, idprefix: str | None = None, includes: bool = True) -> Path:
    """Convert one Markdown source into a Typst fragment in `build`.

    `includes` expands `{{#include}}` directives (chapter sketches have none).
    """
    text = src_md.read_text(encoding="utf-8")
    if includes:
        text = bb.expand_includes(src_md, text)
    text = bb.normalize_fences(text)
    md = build / f"{stem}.md"
    md.write_text(text, encoding="utf-8", newline="\n")
    typ = build / f"{stem}.typ"
    run(
        [
            "pandoc",
            "-f", "gfm",
            "-t", "typst",
            "--wrap=preserve",
            "--lua-filter", str(FILTER),
            "-M", f"idprefix={idprefix or stem + '-'}",
            md.name,
            "-o", typ.name,
        ],
        cwd=build,
    )
    # Fragments are `#include`d, and included files do not see the importer's
    # definitions: give each fragment access to the template's blocks.
    body = fix_table_alignment(typ.read_text(encoding="utf-8"))
    body = compress_screenshots(body, build)
    typ.write_text(FRAGMENT_IMPORT + body, encoding="utf-8", newline="\n")
    return typ


def fix_table_alignment(typst: str) -> str:
    """Vertically center table cells (pandoc only sets horizontal alignment)."""

    def fix(m):
        items = [x.strip() for x in m.group(1).split(",") if x.strip()]
        items = [("left" if x == "auto" else x) + " + horizon" for x in items]
        return "align: (" + ", ".join(items) + ",)"

    return re.sub(r"align: \(((?:auto|left|center|right|,)+)\)", fix, typst)


def compress_screenshots(typst: str, build: Path) -> str:
    """Let the PDF show JPEG copies of the screenshots, where they are smaller."""

    def copy(m: re.Match) -> str:
        png = build / m.group(1)
        jpeg = build / f"{png.stem}.jpg"
        with Image.open(png) as picture:
            picture.convert("RGB").save(jpeg, quality=90, subsampling=0, optimize=True)
        smaller = jpeg.stat().st_size < png.stat().st_size
        return f'image("{jpeg.name}"' if smaller else m.group(0)

    if Image is None:
        return typst
    return re.sub(r'image\("([^"]*/screens/[^"]+\.png)"', copy, typst)


def compile_typst(main: Path, pdf: Path) -> None:
    run(["typst", "compile", "--root", str(ROOT), str(main), str(pdf)])


def split_part_title(title: str) -> tuple[str, str]:
    for sep in (" — ", " - ", ": "):
        if sep in title:
            a, b = title.split(sep, 1)
            return a.strip(), b.strip()
    return title.strip(), ""


def typst_str(s: str) -> str:
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def book_info(vol: Volume) -> str:
    """What the template needs to know about the book, as a Typst dictionary."""
    fields = {
        "series": vol.series,
        "subtitle": "" if vol.is_manual else volumes.SERIES_SUBTITLE,
        "author": volumes.AUTHOR,
        "name": "" if vol.is_manual else vol.name,
        "title": vol.title,
        "running": vol.running_title,
        "kicker": "For pilots" if vol.is_manual else "A hands-on course",
    }
    return "(" + ", ".join(f"{key}: {typst_str(text)}" for key, text in fields.items()) + ")"


def chapter_main(vol: Volume, entry: bb.Entry, typ: Path) -> Path:
    kind = entry.kind if entry.kind in ("chapter", "appendix") else "front"
    number = 1
    if entry.kind == "chapter":
        number = int(entry.label)
    elif entry.kind == "appendix":
        number = ord(entry.label) - ord("A") + 1
    main = vol.build / f"{typ.stem}.main.typ"
    main.write_text(
        f"{TEMPLATE_IMPORT}\n"
        f'#show: chapter-doc.with({book_info(vol)}, kind: "{kind}", number: {number})\n'
        f'#include "{typ.name}"\n',
        encoding="utf-8", newline="\n")
    return main


NOT_AFFILIATED = """
Orbiter is the work of Martin Schweiger and its contributors. Orbiter-rs is an
independent port of it to Rust. This book is neither affiliated with nor endorsed by the
authors of Orbiter, the Rust project or the Bevy project. Rust is a trademark of the Rust
Foundation.
"""

ABOUT_VOLUME = """
Every program shown in this volume is part of the repository: the simulator in
`crates/`, this volume's examples in `volume-{key}/code/`. Code excerpts are included
verbatim from those files, and the outputs of programs were captured from real runs. The
figures are drawn by programs too (`figures/`), most of them with the simulator's own
physics.

The text of this book, its diagrams and its figures are licensed under the Creative
Commons Attribution-NonCommercial-ShareAlike 4.0 International License (CC BY-NC-SA
4.0). The code, including the excerpts shown in the book, is available under the MIT
license or the Apache License, Version 2.0, at your option. Parts of it are translated
from the C++ code of Orbiter, Copyright © 2000--2026 Martin Schweiger, which is under the MIT
license.
"""

ABOUT_MANUAL = """
This manual describes a program in development. The first chapter says which parts work
today, and every chapter begins with the state of what it describes.

The instruments, keyboards and flight paths are drawings made by programs
(`figures/`), not photographs. Pictures of the running program say so in their captions.

The text of this manual and its figures are licensed under the Creative Commons
Attribution-NonCommercial-ShareAlike 4.0 International License (CC BY-NC-SA 4.0). The
behavior it describes is that of Orbiter, whose own user manual, by Martin Schweiger and
under the MIT license, was the main source.
"""


def about_page(vol: Volume, date: str) -> str:
    about = ABOUT_MANUAL if vol.is_manual else ABOUT_VOLUME.format(key=vol.key)
    subtitle = vol.title if vol.is_manual else volumes.SERIES_SUBTITLE
    volume = "" if vol.is_manual else f" \\\n{vol.name}: {vol.title}"
    return f"""
#page(header: none, footer: none)[
#set text(size: 9pt, fill: muted)
#set par(justify: false)
#v(1fr)
*{vol.series}* --- {subtitle}{volume}

Copyright © 2026 {volumes.AUTHOR}

Draft of {date}.
{about}{NOT_AFFILIATED}
#v(1cm)
]
"""


def book_main(vol: Volume, entries: list[bb.Entry], typs: dict[str, Path]) -> Path:
    date = datetime.date.today().strftime("%B %Y")
    lines = [
        TEMPLATE_IMPORT,
        f"#show: book-doc.with({book_info(vol)})",
        f"#title-page({book_info(vol)}, right: [Draft · {date}])",
        about_page(vol, date),
        "#toc()",
        "#set page(numbering: \"i\")",
    ]
    main_matter_started = False
    mode = None
    for e in entries:
        if e.kind == "part":
            if not main_matter_started:
                lines.append('#set page(numbering: "1")')
                lines.append("#counter(page).update(1)")
                main_matter_started = True
            label, title = split_part_title(e.title)
            intro = "[]"
            if e.part_intro and (vol.src / e.part_intro).exists():
                stem = Path(e.part_intro).stem
                if stem in typs:
                    intro = f'include "{typs[stem].name}"'
            lines.append(f"#part-page({typst_str(label)}, {typst_str(title)}, {intro})")
            continue
        stem = Path(e.file).stem
        if stem not in typs:
            lines.append(f"// missing: {e.file}")
            continue
        if e.kind == "preface":
            if mode != "front":
                lines.append("#set heading(numbering: none)")
                mode = "front"
        elif e.kind == "chapter":
            if mode != "chapter":
                lines.append("#set heading(numbering: chapter-numbering, supplement: [Chapter])")
                mode = "chapter"
            lines.append(f"#start-chapter({int(e.label)})")
        elif e.kind == "appendix":
            if mode != "appendix":
                lines.append("#set heading(numbering: appendix-numbering, supplement: [Appendix])")
                mode = "appendix"
            lines.append(f"#start-chapter({ord(e.label) - ord('A') + 1})")
        lines.append(f'#include "{typs[stem].name}"')
    main = vol.build / "book.main.typ"
    main.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    return main


def build(vol: Volume, entries: list[bb.Entry], only: str | None = None) -> int:
    """Build the book's PDF or, with `only`, a preview of the matching chapters."""
    for tool in ("pandoc", "typst"):
        if not shutil.which(tool):
            raise SystemExit(f"{tool} is required")
    if not any(bb.written(vol, e) for e in entries if e.kind != "part"):
        print(f"{vol.name}: no chapters written yet, no PDFs to build")
        return 0
    bb.cmd_diagrams(vol)
    vol.build.mkdir(parents=True, exist_ok=True)

    typs: dict[str, Path] = {}
    # Part introductions (optional files book/src/part-*.md).
    for e in entries:
        if e.kind == "part" and e.part_intro and (vol.src / e.part_intro).exists():
            stem = Path(e.part_intro).stem
            typs[stem] = to_typst(vol.build, vol.src / e.part_intro, stem)

    previews = 0
    for e in entries:
        if e.kind == "part" or not bb.written(vol, e):
            continue
        stem = Path(e.file).stem
        if only is not None and not stem.startswith(only):
            continue
        typs[stem] = to_typst(vol.build, vol.src / e.file, stem)
        if only is not None:
            pdf = vol.build / f"{stem}.pdf"
            compile_typst(chapter_main(vol, e, typs[stem]), pdf)
            previews += 1
            print(f"preview: {pdf.relative_to(ROOT)}")
    if only is not None:
        if not previews:
            print(f"{vol.name}: no written chapter starts with '{only}'")
        return 0 if previews else 1
    compile_typst(book_main(vol, entries, typs), vol.pdf)
    print(f"pdf: {vol.pdf.relative_to(ROOT)}")
    return 0
