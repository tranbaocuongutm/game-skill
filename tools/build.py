#!/usr/bin/env python3
"""Export every version of a Godot game with one command.

    python3 tools/build.py <project> [id ...] [--jobs 2] [--debug] [--list]

Reads <project>/builds.json. Each build is made from its own copy of the project, so versions cannot
disturb each other or your working folder. Results go to <project>/build/<version>/<id>/ together with
manifest.json: size, SHA-256, commit and engine of each. Exit 1 when any build fails or is too large.
Put "released": true into manifest.json after publishing: that version is then never overwritten.

builds.json: {"builds": [{"id", "preset", "file", "max_mb"?, "size_limit"?}]}
  size_limit  longest texture side in pixels for this version. A texture that shrinks also shrinks in a
              Sprite2D, so use it for 3D, or for 2D that sets its own size.
Set GODOT to the engine binary when `godot` is not on the PATH.
"""
import argparse, concurrent.futures as cf, hashlib, json, os, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path

SKIP = shutil.ignore_patterns("build", "target", ".git", ".godot")
BAD = re.compile(r"^(SCRIPT ERROR|ERROR|USER ERROR)\b.*", re.M)
ANSI = re.compile(r"\x1b\[[0-9;]*m")


def load(project):
    """The checked build list, or SystemExit with what is wrong."""
    builds = json.loads((project / "builds.json").read_text("utf-8"))["builds"]
    presets = set(re.findall(r'^name="(.+)"', (project / "export_presets.cfg").read_text("utf-8"), re.M))
    seen = set()
    for b in builds:
        for key in ("id", "preset", "file"):
            if not isinstance(b.get(key), str) or not b[key]:
                sys.exit(f"builds.json: {b} needs {key}")
        if not re.fullmatch(r"[a-z0-9][a-z0-9._-]*", b["id"]) or "/" in b["file"] or "\\" in b["file"]:
            sys.exit(f"builds.json: bad id or file in {b}")
        if b["id"] in seen:
            sys.exit(f"builds.json: {b['id']} appears twice")
        if b["preset"] not in presets:
            sys.exit(f"builds.json: no preset {b['preset']} in export_presets.cfg")
        seen.add(b["id"])
    return builds


def version(project):
    m = re.search(r'^config/version="([\w.+-]+)"', (project / "project.godot").read_text("utf-8"), re.M)
    return m[1] if m else sys.exit("set application/config/version in project.godot first")


def limit_textures(stage, side):
    n = 0
    for f in stage.rglob("*.import"):
        s = f.read_text("utf-8")
        t = re.sub(r"^process/size_limit=\d+", f"process/size_limit={side}", s, flags=re.M)
        if t != s:
            f.write_text(t, "utf-8")
            n += 1
    return n


def godot(engine, stage, *args):
    r = subprocess.run([engine, "--headless", "--path", str(stage), *args], capture_output=True, text=True, timeout=1800)
    log = ANSI.sub("", r.stdout + r.stderr)
    errors = [m[0] for m in BAD.finditer(log)]  # the exit code alone is not enough: it can be 0 after an error
    if r.returncode and not errors:
        errors = [f"exit code {r.returncode}"]
    return errors, log


def make(engine, project, out, b, debug):
    t0, dest = time.time(), out / b["id"]
    row = {"id": b["id"], "ok": False}
    with tempfile.TemporaryDirectory(prefix="build-") as tmp:
        stage = Path(tmp) / "project"
        shutil.copytree(project, stage, ignore=SKIP)
        if b.get("size_limit"):
            row["textures_limited"] = limit_textures(stage, int(b["size_limit"]))
        fresh = Path(tmp) / "out"
        fresh.mkdir()
        errors, log = godot(engine, stage, "--import")
        if not errors:
            errors, log = godot(engine, stage, "--export-debug" if debug else "--export-release", b["preset"], str(fresh / b["file"]))
        files = sorted(p for p in fresh.rglob("*") if p.is_file())
        if not errors and not (fresh / b["file"]).is_file():
            errors = [f"{b['file']} was not made"]
        row["mb"] = round(sum(p.stat().st_size for p in files) / 1048576, 1)
        if not errors and row["mb"] > b.get("max_mb", float("inf")):
            errors = [f"{row['mb']} MB is over the limit of {b['max_mb']}"]
        # the last good build stays until a new one is complete
        if not errors:
            if dest.exists():
                shutil.rmtree(dest)
            shutil.copytree(fresh, dest)
            (out / f"{b['id']}.log").unlink(missing_ok=True)  # of an earlier failure
            row["files"] = {str(p.relative_to(fresh)): hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
        else:
            out.mkdir(parents=True, exist_ok=True)
            (out / f"{b['id']}.log").write_text(log, "utf-8")
    row.update(ok=not errors, errors=errors[:5], seconds=round(time.time() - t0, 1))
    return row


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("project", type=Path)
    ap.add_argument("ids", nargs="*")
    ap.add_argument("--jobs", type=int, default=2)
    ap.add_argument("--debug", action="store_true")
    ap.add_argument("--list", action="store_true")
    a = ap.parse_args()
    project = a.project.resolve()
    builds = load(project)
    unknown = set(a.ids) - {b["id"] for b in builds}
    if unknown:
        sys.exit(f"unknown build: {', '.join(sorted(unknown))}")
    builds = [b for b in builds if not a.ids or b["id"] in a.ids]
    if a.list:
        for b in builds:
            print(b["id"], b["preset"], b["file"])
        return
    engine = os.environ.get("GODOT") or shutil.which("godot") or sys.exit("set GODOT to the engine binary")
    ver = version(project)
    out = project / "build" / (ver + ("-debug" if a.debug else ""))
    manifest = out / "manifest.json"
    before = json.loads(manifest.read_text("utf-8")) if manifest.is_file() else {}
    if before.get("released"):
        sys.exit(f"{ver} is released: raise config/version instead")
    run = lambda *c: subprocess.run(c, capture_output=True, text=True).stdout.strip()
    with cf.ThreadPoolExecutor(max(1, a.jobs)) as pool:
        rows = list(pool.map(lambda b: make(engine, project, out, b, a.debug), builds))
    old = before.get("builds", {})
    git = ["git", "-C", str(project)]
    commit = run(*git, "rev-parse", "--short", "HEAD") or None  # None: not in a repository
    stamp = {"commit": commit, "dirty": bool(run(*git, "status", "--porcelain", "--", ".")) if commit else None, "engine": run(engine, "--version")}
    for r in rows:
        if r["ok"]:
            old[r["id"]] = {"mb": r["mb"], **stamp, "files": r["files"]}
        print(f"{'ok  ' if r['ok'] else 'FAIL'} {r['id']:<12} {r['mb']:>7} MB {r['seconds']:>6} s  {'; '.join(r['errors'])}")
    out.mkdir(parents=True, exist_ok=True)
    manifest.write_text(json.dumps({"version": ver, "builds": old}, indent=1) + "\n", "utf-8")
    sys.exit(any(not r["ok"] for r in rows))


if __name__ == "__main__":
    main()
