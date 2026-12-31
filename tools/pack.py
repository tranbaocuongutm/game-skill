#!/usr/bin/env python3
"""Pack the skill for AIs that have no skills folder.

dist/game-skill.zip  the folder, for apps that take an upload
dist/game-skill.md   every page in one file, to attach to a chat

Run it after changing a page. `--check` fails when dist/ is out of date.
"""

from __future__ import annotations

import io
import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKILL = ROOT / "skills" / "game-skill"
LINK = re.compile(r"\]\((?:\.\./|references/)?([\w-]+)\.md(?:#[\w-]+)?\)")
INTRO = (
    "# game-skill, all pages in one file\n\n"
    "For the AI: read the router first, then go only to the pages it names. "
    "A link such as #idea is the part titled `PAGE: idea` below.\n"
)


def pages(skill: Path) -> list[Path]:
    return [skill / "SKILL.md", *sorted((skill / "references").glob("*.md"))]


def one_file(skill: Path) -> bytes:
    parts = [INTRO]
    for page in pages(skill):
        text = page.read_text(encoding="utf-8")
        if page.name == "SKILL.md":
            text = re.sub(r"\A---\n.*?\n---\n", "", text, flags=re.S)
        text = LINK.sub(r"](#\1)", text)
        parts.append(f'\n---\n\n<a id="{page.stem}"></a>\n\nPAGE: {page.stem}\n\n{text.strip()}\n')
    return "".join(parts).encode("utf-8")


def zipped(skill: Path) -> bytes:
    """Stored, with a fixed date, so the same pages give the same bytes everywhere."""
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_STORED) as z:
        for page in pages(skill):
            info = zipfile.ZipInfo(f"{skill.name}/{page.relative_to(skill).as_posix()}", (2026, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            z.writestr(info, page.read_bytes())
    return out.getvalue()


def main(argv: list[str]) -> int:
    dist = ROOT / "dist"
    files = {"game-skill.zip": zipped(SKILL), "game-skill.md": one_file(SKILL)}
    if argv == ["--check"]:
        old = [n for n, data in files.items() if not (dist / n).is_file() or (dist / n).read_bytes() != data]
        for name in old:
            print(f"dist/{name}: out of date, run python3 tools/pack.py")
        return 1 if old else 0
    dist.mkdir(exist_ok=True)
    for name, data in files.items():
        (dist / name).write_bytes(data)
        print(f"dist/{name}  {len(data) // 1024} KB")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
