#!/usr/bin/env python3
"""Unit tests for tools/check.py."""

from __future__ import annotations

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CHECK_SCRIPT = Path(__file__).resolve().parent / "check.py"


def write_text(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")


def run_checker(root: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(CHECK_SCRIPT), str(root)],
        capture_output=True,
        text=True,
        check=False,
    )


def make_valid_repo(root: Path) -> None:
    """Create a minimal valid Agent Skills repository."""
    write_text(
        root / "README.md",
        "# Repo\n\nSee [alpha](skills/alpha/SKILL.md#overview).\n",
    )
    write_text(
        root / "skills" / "alpha" / "SKILL.md",
        "---\n"
        'name: "alpha"\n'
        "description: A valid test skill.\n"
        "metadata:\n"
        "  author: test\n"
        "---\n\n"
        "# Alpha\n\n"
        "Read [guide](references/guide.md#top) and [site](https://example.com).\n"
        "Email [us](mailto:test@example.com) or jump to [section](#alpha).\n\n"
        "```md\n"
        "[ignored](references/does-not-exist.md)\n"
        "```\n",
    )
    write_text(
        root / "skills" / "alpha" / "references" / "guide.md",
        "# Guide\n\nHelpful notes.\n",
    )


class TestCheckRepo(unittest.TestCase):
    def test_valid_repo_passes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_valid_repo(root)
            # Broken link inside an ignored directory must not fail the check.
            write_text(root / "node_modules" / "pkg" / "README.md", "[bad](missing.md)\n")
            res = run_checker(root)
            self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
            self.assertIn("skills/alpha/SKILL.md", res.stdout)
            self.assertIn("skills/alpha/references/guide.md", res.stdout)

    def test_missing_frontmatter_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_valid_repo(root)
            write_text(root / "skills" / "alpha" / "SKILL.md", "# No frontmatter\n")
            res = run_checker(root)
            self.assertEqual(res.returncode, 1)
            self.assertIn("skills/alpha/SKILL.md:1:", res.stdout)

    def test_invalid_name_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_valid_repo(root)
            write_text(
                root / "skills" / "alpha" / "SKILL.md",
                "---\n"
                "name: wrong-name\n"
                "description: Valid description.\n"
                "---\n"
                "[guide](references/guide.md)\n",
            )
            res = run_checker(root)
            self.assertEqual(res.returncode, 1)
            self.assertIn("does not match folder", res.stdout)

    def test_missing_description_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_valid_repo(root)
            write_text(
                root / "skills" / "alpha" / "SKILL.md",
                "---\n"
                "name: alpha\n"
                "---\n"
                "[guide](references/guide.md)\n",
            )
            res = run_checker(root)
            self.assertEqual(res.returncode, 1)
            self.assertIn("description", res.stdout)

    def test_skill_token_budget_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_valid_repo(root)
            big_body = "word " * 1400  # > 6000 bytes -> > 1500 tokens
            write_text(
                root / "skills" / "alpha" / "SKILL.md",
                "---\n"
                "name: alpha\n"
                "description: Valid description.\n"
                "---\n"
                "[guide](references/guide.md)\n\n"
                f"{big_body}\n",
            )
            res = run_checker(root)
            self.assertEqual(res.returncode, 1)
            self.assertIn("token count", res.stdout)

    def test_reference_token_budget_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_valid_repo(root)
            big_ref = "word " * 1600  # > 7200 bytes -> > 1800 tokens
            write_text(root / "skills" / "alpha" / "references" / "guide.md", big_ref + "\n")
            res = run_checker(root)
            self.assertEqual(res.returncode, 1)
            self.assertIn("skills/alpha/references/guide.md:1: token count", res.stdout)

    def test_broken_relative_link_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_valid_repo(root)
            write_text(root / "README.md", "# Repo\n\n[missing](docs/nope.md#sec)\n")
            res = run_checker(root)
            self.assertEqual(res.returncode, 1)
            self.assertIn("README.md:3: broken link", res.stdout)

    def test_orphan_reference_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_valid_repo(root)
            write_text(root / "skills" / "alpha" / "references" / "orphan.md", "# Orphan\n")
            res = run_checker(root)
            self.assertEqual(res.returncode, 1)
            self.assertIn("skills/alpha/references/orphan.md:1: orphan", res.stdout)

    def test_skill_max_lines_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_valid_repo(root)
            header = (
                "---\n"
                "name: alpha\n"
                "description: Valid description.\n"
                "---\n"
                "[guide](references/guide.md)\n"
            )
            extra = "\n".join("x" for _ in range(500))
            write_text(root / "skills" / "alpha" / "SKILL.md", header + extra + "\n")
            res = run_checker(root)
            self.assertEqual(res.returncode, 1)
            self.assertIn("line count", res.stdout)


if __name__ == "__main__":
    unittest.main()
