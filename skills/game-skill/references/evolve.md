# 10 Learn: make this skill better

Do this when a task ends, in a few minutes. Most tasks teach nothing new; then write nothing.

## What earns a line

All four must be true:

1. It cost real time, or changed a decision.
2. A capable agent would get it wrong **without** the line.
3. It holds for other games, not just this one.
4. You have evidence: a number, an error message, a picture, or a link to a primary source.

## How to write it

- Symptom, cause, remedy, in one or two sentences. Say the version it was seen in.
- Put it in the reference of the stage where it would have helped. New files only for a whole new topic, linked from `SKILL.md`.
- **Add one, remove one.** Look for a line that is now wrong, obvious or covered twice.
- Numbers come with machine, version and method. Replace old numbers; do not stack them.
- Never include names of private projects, people, keys, paths or unreleased ideas. This repo is public.

## Budget

`SKILL.md` 1,500 tokens, each reference 1,800, enforced by `python3 tools/check.py`. Over budget means cut or split, not raise the limit.

## Test the change

1. Take a task that failed before.
2. Give it to a **fresh** agent with the old skill, then to another with the new one. Same prompt, no hints.
3. Keep the change only if the result is better, or equal with fewer tokens.

Note the comparison in the pull request.

## Keep up with versions

When Godot, gdext, wgpu or Bevy release:

1. Read the official migration guide and changelog, not blog posts.
2. Update [godot-48](godot-48.md), [gdext](gdext.md) or [rust-engines](rust-engines.md). Rename the file if the version is in its name.
3. Run `examples/godot-one-draw` again and refresh the table in [render](render.md).
4. Delete workarounds the release made unnecessary.

## Split a skill when

Two groups of users never need each other's files, or `SKILL.md` can no longer route in one table. Until then one skill is cheaper: each installed skill costs its description in every conversation.
