#!/usr/bin/env python3
"""Repository checker for Agent Skills."""

from __future__ import annotations

import math
import os
import re
import sys
from pathlib import Path

MAX_SKILL_TOKENS = 1500
MAX_REF_TOKENS = 1800
MAX_SKILL_LINES = 500
MAX_NAME_LEN = 64
MAX_DESC_LEN = 1024

NAME_RE = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")
FENCE_RE = re.compile(r"^\s*(`{3,}|~{3,})")
INLINE_CODE_RE = re.compile(r"`[^`]*`")
LINK_RE = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
SKIP_DIRS = {".git", ".work", "target", ".godot", "node_modules"}


def estimate_tokens(text: str) -> int:
    """Estimate token count as ceil(utf8_bytes / 4)."""
    return math.ceil(len(text.encode("utf-8")) / 4)


def parse_frontmatter(lines: list[str]) -> tuple[dict[str, tuple[str, int]] | None, str | None]:
    """Parse simple key: value YAML frontmatter between --- lines."""
    if not lines or lines[0].strip() != "---":
        return None, "missing opening '---' frontmatter delimiter"

    end_idx = None
    for idx in range(1, len(lines)):
        if lines[idx].strip() == "---":
            end_idx = idx
            break

    if end_idx is None:
        return None, "missing closing '---' frontmatter delimiter"

    fields: dict[str, tuple[str, int]] = {}
    for idx in range(1, end_idx):
        raw = lines[idx]
        if not raw.strip() or raw.lstrip().startswith("#"):
            continue
        if raw[0] in (" ", "\t"):
            continue
        if ":" not in raw:
            continue
        key, val = raw.split(":", 1)
        key = key.strip()
        val = val.strip()
        if len(val) >= 2 and val[0] == val[-1] and val[0] in ('"', "'"):
            val = val[1:-1]
        fields[key] = (val, idx + 1)

    return fields, None


def extract_links(lines: list[str]) -> list[tuple[int, str]]:
    """Extract markdown link targets outside fenced code blocks."""
    links: list[tuple[int, str]] = []
    fence_char = ""
    fence_len = 0

    for idx, line in enumerate(lines, start=1):
        match = FENCE_RE.match(line)
        if fence_char:
            if match and match.group(1)[0] == fence_char and len(match.group(1)) >= fence_len:
                if line[match.end():].strip() == "":
                    fence_char = ""
                    fence_len = 0
            continue
        if match:
            fence_char = match.group(1)[0]
            fence_len = len(match.group(1))
            continue

        cleaned = INLINE_CODE_RE.sub("", line)
        for m in LINK_RE.finditer(cleaned):
            raw_target = m.group(1).strip()
            if raw_target.startswith("<") and raw_target.endswith(">"):
                target = raw_target[1:-1].strip()
            else:
                target = raw_target.split()[0] if raw_target else ""
            if target:
                links.append((idx, target))

    return links


def is_ignored_link(target: str) -> bool:
    """Return True for external URLs, mailto links, and pure anchors."""
    lower = target.lower()
    return (
        lower.startswith("http://")
        or lower.startswith("https://")
        or lower.startswith("mailto:")
        or target.startswith("#")
    )


def find_markdown_files(root: Path) -> list[Path]:
    """Find all *.md files under root, skipping ignored directories."""
    md_files: list[Path] = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for filename in sorted(filenames):
            if filename.endswith(".md"):
                md_files.append(Path(dirpath) / filename)
    return md_files


def check_repo(root: Path) -> tuple[list[str], list[tuple[str, int, int]]]:
    """Run all checks on root. Return (problems, token_rows)."""
    root = root.resolve()
    problems: list[str] = []
    token_rows: list[tuple[str, int, int]] = []

    def add_problem(path: Path, line: int, msg: str) -> None:
        rel = path.relative_to(root).as_posix()
        problems.append(f"{rel}:{line}: {msg}")

    # Rules 1, 2, 4, 5: skills/*/SKILL.md and skills/*/references/*.md
    skills_dir = root / "skills"
    if skills_dir.is_dir():
        for skill_md in sorted(skills_dir.glob("*/SKILL.md")):
            skill_dir = skill_md.parent
            text = skill_md.read_text(encoding="utf-8")
            lines = text.splitlines()

            # Rule 1: Frontmatter
            fields, fm_err = parse_frontmatter(lines)
            if fm_err is not None or fields is None:
                add_problem(skill_md, 1, fm_err or "invalid frontmatter")
            else:
                if "name" not in fields or not fields["name"][0]:
                    line_no = fields["name"][1] if "name" in fields else 1
                    add_problem(skill_md, line_no, "missing required frontmatter field 'name'")
                else:
                    name, line_no = fields["name"]
                    if not (1 <= len(name) <= MAX_NAME_LEN) or not NAME_RE.match(name):
                        add_problem(
                            skill_md,
                            line_no,
                            f"invalid name '{name}' (must be 1-{MAX_NAME_LEN} chars matching {NAME_RE.pattern})",
                        )
                    elif name != skill_dir.name:
                        add_problem(
                            skill_md,
                            line_no,
                            f"name '{name}' does not match folder '{skill_dir.name}'",
                        )

                if "description" not in fields or not fields["description"][0]:
                    line_no = fields["description"][1] if "description" in fields else 1
                    add_problem(skill_md, line_no, "missing required frontmatter field 'description'")
                else:
                    desc, line_no = fields["description"]
                    if not (1 <= len(desc) <= MAX_DESC_LEN):
                        add_problem(
                            skill_md,
                            line_no,
                            f"description must be 1-{MAX_DESC_LEN} chars (got {len(desc)})",
                        )

            # Rule 2: SKILL.md token budget
            tokens = estimate_tokens(text)
            token_rows.append((skill_md.relative_to(root).as_posix(), tokens, MAX_SKILL_TOKENS))
            if tokens > MAX_SKILL_TOKENS:
                add_problem(
                    skill_md,
                    1,
                    f"token count {tokens} exceeds limit {MAX_SKILL_TOKENS}",
                )

            # Rule 5: SKILL.md max lines
            if len(lines) > MAX_SKILL_LINES:
                add_problem(
                    skill_md,
                    len(lines),
                    f"line count {len(lines)} exceeds limit {MAX_SKILL_LINES}",
                )

            # Collect resolved links from SKILL.md for orphan check
            linked_paths: set[Path] = set()
            for _, target in extract_links(lines):
                if is_ignored_link(target):
                    continue
                path_part = target.split("#", 1)[0]
                if path_part:
                    linked_paths.add((skill_dir / path_part).resolve())

            # Rule 2 (refs) & Rule 4 (no orphan files in references/)
            ref_dir = skill_dir / "references"
            if ref_dir.is_dir():
                for ref_file in sorted(p for p in ref_dir.rglob("*") if p.is_file()):
                    if ref_file.suffix == ".md":
                        ref_text = ref_file.read_text(encoding="utf-8")
                        ref_tokens = estimate_tokens(ref_text)
                        token_rows.append(
                            (ref_file.relative_to(root).as_posix(), ref_tokens, MAX_REF_TOKENS)
                        )
                        if ref_tokens > MAX_REF_TOKENS:
                            add_problem(
                                ref_file,
                                1,
                                f"token count {ref_tokens} exceeds limit {MAX_REF_TOKENS}",
                            )
                    if ref_file.resolve() not in linked_paths:
                        add_problem(ref_file, 1, "orphan file not linked from SKILL.md")

    # Rule 3: Relative markdown links in all *.md files
    for md_file in find_markdown_files(root):
        text = md_file.read_text(encoding="utf-8")
        lines = text.splitlines()
        for line_no, target in extract_links(lines):
            if is_ignored_link(target):
                continue
            path_part = target.split("#", 1)[0]
            if not path_part:
                continue
            if not (md_file.parent / path_part).exists():
                add_problem(md_file, line_no, f"broken link '{target}'")

    return problems, token_rows


def print_token_table(rows: list[tuple[str, int, int]]) -> None:
    """Print a summary table of estimated tokens."""
    if not rows:
        print("No skill files found.")
        return
    width = max(len("File"), *(len(path) for path, _, _ in rows))
    header = f"{'File':<{width}}  {'Tokens':>6}  {'Limit':>5}"
    print(header)
    print("-" * len(header))
    for path, tokens, limit in rows:
        print(f"{path:<{width}}  {tokens:>6}  {limit:>5}")


def main(argv: list[str] | None = None) -> int:
    args = sys.argv[1:] if argv is None else argv
    if len(args) > 1:
        print("Usage: check.py [root]", file=sys.stderr)
        return 2
    root = Path(args[0]) if args else Path(__file__).resolve().parent.parent
    problems, token_rows = check_repo(root)
    if problems:
        for problem in problems:
            print(problem)
        return 1
    print_token_table(token_rows)
    return 0


if __name__ == "__main__":
    sys.exit(main())
