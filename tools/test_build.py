"""python3 tools/test_build.py: checks build.py with a fake engine, so no Godot is needed."""
import json, os, stat, subprocess, sys, tempfile, unittest
from pathlib import Path

TOOL = Path(__file__).with_name("build.py")
FAKE = """#!%s
import sys, pathlib
a = sys.argv[1:]
if "--version" in a: print("fake.1"); sys.exit()
stage = pathlib.Path(a[a.index("--path") + 1])
if "--import" in a: sys.exit()
preset, out = a[-2:]
if preset == "broken": print("\\x1b[31mERROR: no template\\x1b[0m"); sys.exit(0)
if preset == "silent": sys.exit(0)
pathlib.Path(out).write_text(preset + "".join(p.read_text() for p in sorted(stage.rglob("*.import"))))
""" % sys.executable


class Build(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.p = Path(self.tmp.name) / "my game"
        self.p.mkdir()
        self.engine = Path(self.tmp.name) / "godot"
        self.engine.write_text(FAKE)
        self.engine.chmod(self.engine.stat().st_mode | stat.S_IXUSR)
        (self.p / "project.godot").write_text('config/version="2.0.1"\n')
        (self.p / "a.png.import").write_text("process/size_limit=0\n")
        (self.p / "export_presets.cfg").write_text("".join(f'[preset]\nname="{n}"\n' for n in ("good", "broken", "silent")))

    def run_tool(self, builds, *args):
        (self.p / "builds.json").write_text(json.dumps({"builds": builds}))
        return subprocess.run([sys.executable, str(TOOL), str(self.p), *args], capture_output=True, text=True, env={**os.environ, "GODOT": str(self.engine)})

    def out(self, *parts):
        return self.p.joinpath("build", "2.0.1", *parts)

    def test_versions_do_not_disturb_each_other(self):
        r = self.run_tool([{"id": "full", "preset": "good", "file": "g"}, {"id": "small", "preset": "good", "file": "g", "size_limit": 256}])
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("size_limit=0", self.out("full", "g").read_text())
        self.assertIn("size_limit=256", self.out("small", "g").read_text())
        self.assertIn("size_limit=0", (self.p / "a.png.import").read_text())
        self.assertEqual(set(json.loads(self.out("manifest.json").read_text())["builds"]), {"full", "small"})

    def test_an_error_with_exit_code_zero_still_fails(self):
        r = self.run_tool([{"id": "x", "preset": "broken", "file": "g"}])
        self.assertEqual(r.returncode, 1)
        self.assertIn("no template", r.stdout)

    def test_a_missing_file_fails(self):
        self.assertIn("was not made", self.run_tool([{"id": "x", "preset": "silent", "file": "g"}]).stdout)

    def test_too_large_fails_and_keeps_the_last_good_build(self):
        good = {"id": "x", "preset": "good", "file": "g"}
        self.run_tool([good])
        r = self.run_tool([{**good, "max_mb": -1}])
        self.assertEqual(r.returncode, 1)
        self.assertTrue(self.out("x", "g").is_file())

    def test_a_released_version_is_never_overwritten(self):
        good = {"id": "x", "preset": "good", "file": "g"}
        self.run_tool([good])
        m = self.out("manifest.json")
        m.write_text(json.dumps({**json.loads(m.read_text()), "released": True}))
        r = self.run_tool([good])
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("is released", r.stderr)

    def test_bad_lists_are_refused(self):
        ok = {"id": "x", "preset": "good", "file": "g"}
        for bad in ([ok, ok], [{**ok, "id": "../x"}], [{**ok, "file": "../g"}], [{**ok, "preset": "none"}], [{"id": "x"}]):
            self.assertNotEqual(self.run_tool(bad).returncode, 0, bad)
        self.assertNotEqual(self.run_tool([ok], "other").returncode, 0)


if __name__ == "__main__":
    unittest.main()
