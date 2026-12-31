# Run it like a studio

One agent can wear every hat, but only one at a time. Several agents can work at once if each owns its files.

## Desks

| Desk | Owns | Says no to |
|---|---|---|
| Director | the promise, the gates, the final word | anything off the promise |
| Designer | rules, levels, balance data | features without a decision in them |
| Engineer | core, saves, performance | code that cannot be tested |
| Artist | look table, art code, atlases | a second style |
| Sound | audio data, mix | noise without a cause |
| Writer | text, names, translations | text that repeats the picture |
| Tester | golden images, bots, bug list | "works on my machine" |
| Release | presets, versions, rollback | a release nobody can undo |

The Director is the human. Agents propose; taste, money, publishing and deletion are decided by a person.

## Files that hold the studio together

```
docs/pitch.md      one page from strategy.md
docs/look.md       the look table from sketch.md
docs/decisions.md  date, decision, reason, what would change our mind. One line each
docs/board.md      now | next | done, at most three things in "now"
data/              every number and text the designer may change
CREDITS.md         source and licence of everything not made here
```

A new agent reads `pitch`, `look` and the last ten decisions. That is under 1,500 tokens and replaces retelling.

## Splitting work between agents

- Split by **files**, never by "help with". Two agents never edit the same file.
- Agree on the border first: data format, function names, sprite names. Then work in parallel.
- A good task: one goal, the files allowed, what is known, a command that proves it, what to report.
- Good to run in parallel: assets of one kind, translations, tests, research. Keep with one mind: the core loop, the look, the architecture.
- The maker never approves. Someone else runs the check and looks at the picture.
- Two failed attempts: stop and rethink the task. The brief is usually at fault.

## Rhythm

1. **Pick** the biggest risk or the worst flaw.
2. **Build** the smallest thing that settles it.
3. **Play** the real build, not the editor.
4. **Judge** with numbers and [review](review.md).
5. **Note** the decision, then commit. The main branch can always be played.

Daily: one playable build. Weekly: watch someone play. At each gate: cut something.

## Bugs

Report: steps, expected, seen, build, device, picture. Order: loses progress, crashes, blocks, annoys, looks wrong. A fixed bug leaves a test behind. Fix the first two kinds before any new work.
