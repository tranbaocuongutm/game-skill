# game-skill, all pages in one file

For the AI: read the router first, then go only to the pages it names. A link such as #idea is the part titled `PAGE: idea` below.

---

<a id="SKILL"></a>

PAGE: SKILL

# Game skill

A studio in small pages. Find your row, open **only** that page (each under 1,800 tokens), do the work, check its "Done when".

**New game:** think, strategy, idea, sketch, then a playable slice, then the rest. **Existing game:** go straight to the row that hurts.

| Desk | Page: what it settles |
|---|---|
| **Direct** | [think](#think): why a game works or is dull · [strategy](#strategy): which game, how big, gates, when to stop · [idea](#idea): one sentence, one loop, one risk · [studio](#studio): roles, notes, several agents at once |
| **Design** | [levels](#levels): teaching, pacing, generation · [balance](#balance): economy, curves, simulation · [story](#story): world, dialogue · [feel](#feel): controls, forgiveness |
| **Build** | [code](#code): layers, state, saves · [memory](#memory): budgets, lifetimes, leaks · [actors](#actors): AI characters, crowds · [network](#network): multiplayer, servers |
| **Art** | [styles](#styles): 18 game looks · [sketch](#sketch): grey box, look · [draw](#draw): art by code · [draw2d](#draw2d): form, light, materials · [sprites](#sprites): characters, sides, states · [scenes](#scenes): backgrounds, mood · [draw3d](#draw3d): 3D by code · [models3d](#models3d): 3D assets · [action](#action): key poses · [effects](#effects): attacks, skills, dialogue boxes · [animate](#animate): timing, weight · [assets](#assets): names, atlases · [render](#render): fast, then beautiful · [motion](#motion): nothing pops |
| **Interface** | [ui-audio](#ui-audio): screens, sound · [access](#access): everyone, every language |
| **Ship** | [review](#review): score the picture · [verify](#verify): prove it runs · [builds](#builds): many versions, one command · [launch](#launch): page, rollout · [live](#live): after release |
| **Learn** | [evolve](#evolve): improve this skill |
| **Look up** | [Godot 4.8](#godot-48) · [Rust in Godot](#gdext) · [wgpu, Bevy](#rust-engines) · [web](#web) |

## Defaults

- **Engine:** Godot 4.8 for screens, input, audio and export. Rust for simulation, art baking and hot loops. GDScript for glue.
- **Renderer:** 2D or web: Compatibility. 3D on phones: Mobile. 3D on desktop: Forward+.
- **Split:** simulation is a plain Rust crate that does not know Godot exists. It is tested with `cargo test`; the engine draws a view of it.
- **Check versions first:** `godot --version`, `cargo tree -i godot`. Your memory is older than the engine. When an API is not in these files, read its page in the docs before you write it.

## Rules that always hold

1. **Measure, then change.** Write the number before and after. No number, no claim.
2. **Look at the picture.** Code that compiles is not a frame that looks right. Take a screenshot and view it before you say done.
3. **Same input, same output.** Seed all randomness, fix time in screenshots. Otherwise nothing can be compared.
4. **One source of truth.** Generated art, atlases and tables are rebuilt by a command, never edited by hand.
5. **Everything on screen came from somewhere and leaves to somewhere.**
6. **Test on the weakest target early,** not at the end.
7. **Report honestly.** Say what was not tested, and on which device it was.

## Spend few tokens

- Run numbers before eyes: `game-kit audit`, `game-kit diff`. Open an image only when a number is odd or taste is the question.
- Review many assets as **one** contact sheet, not one image each. 960x540 is enough for composition.
- Search logs for `ERROR|WARN`; read only the part of a file you need.
- Keep tunable values in one data file, so a balance change is one line and not a code read.
- Write each decision once, in the project's notes.

## Tools in this repo

`kit/` is a Rust command, `cargo run --release --` followed by:

| Command | Does |
|---|---|
| `demo <out>` | draws the sample art, atlas and contact sheet |
| `actions <out> [scale]` | one character: 13 actions from 5 sides |
| `style <in.png> <out>` | one drawing in 18 surfaces |
| `pack <png dir> <out>` | trims and packs PNG files |
| `sheet <png dir> <out.png>` | every PNG on one page |
| `audit <png>...` | contrast, palette, coverage as numbers |
| `look <in> <out>` | colour, grey, black and tiny side by side |
| `diff <a> <b> [max %] [map.png]` | exit 1 when the picture changed too much |
| `mem <dir> [limit MB]` | texture memory of a folder; exit 1 above the limit |

`tools/build.py` exports every version of a game. `examples/godot-one-draw/` draws one scene five ways with the cost of each. `examples/godot-3d-scene/` builds 3D places in code, in seven styles. `examples/godot-builds/` has quality tiers, a demo edition and a leak test to copy.

If only this skill folder was installed, the tools are at https://github.com/tranbaocuongutm/game-skill

---

<a id="access"></a>

PAGE: access

# For everyone, in every language

Cheap when planned from the start, expensive afterwards. Do both before art is final.

## Access

| For | Do |
|---|---|
| Low vision | text at least 18 px at 1080p on a desk, 28 px on a television, 12 pt on a phone (16 pt for reading); scalable to 200%; outline or plate behind text on pictures |
| Colour blindness | shape or symbol as well as colour; check with a filter |
| Deaf, or sound off | subtitles with speaker, on by default; direction of important sounds shown |
| Limited movement | remap all, hold becomes toggle, no fast tapping required, aim help, slower speed |
| Motion sickness | switch off shake, bob and blur; field of view slider in 3D |
| Photosensitivity | never more than 3 flashes a second over large areas |
| Reading, attention | short text, goal always available, pause at any time, even in cutscenes |
| Blind players | menus with names for screen readers (Godot's accessibility properties on `Control`) |

On first start follow the system's settings (text size, reduced motion, screen reader) and show one small button to this screen; do not make it a gate before play. Options are never punished: no lost achievements.

## Language

- No text in code or pictures. `tr("KEY")` with a CSV or PO file. Keys by meaning (`SHOP_BUY`), not by wording.
- Whole sentences with placeholders: `{name} found {count} shells`. Plurals through `tr_n`.
- German is about 30% longer than English, and Chinese shorter. Containers grow; nothing has fixed width.
- Fonts must hold **all** letters, stacked accents included (Vietnamese `ế`, `ặ`). Missing letters appear as boxes: test the whole table, set fallback fonts. Line height for accents.
- Arabic and Hebrew mirror the layout. Leave this on by using containers.
- Numbers, dates and currency by locale. Sort by language rules.
- Test with **fake translation** first: `[!!! Šéttîñgš !!!]`. It exposes fixed text, cut-off boxes and missing letters without any translator. Godot has pseudolocalization in the project settings.
- Translators get the note, the speaker, the limit and a picture. A native speaker plays the result. Machine translation is a draft.
- Culture: gestures, colours, religion, maps and flags. Ask someone from there.

## Check by machine

Each key in each language, same placeholders, length limit, all characters in the font, and one screenshot per screen and language on a sheet.

## Done when

The game can be finished without sound, without colour and with one hand, and the longest language shows no cut-off text.

---

<a id="action"></a>

PAGE: action

# Draw actions

Goal: one frozen frame says what is happening. Timing and flow: [animate](#animate). What flies off the blade: [effects](#effects).

![Key poses of run, jump, chop and throw. The telling pose is lit, with its line of action](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/actions.png)

## The telling pose first

1. **Say it with a verb and a weight**: "chops, heavy axe, tired".
2. **Line of action**: one curve from the back foot through the body to the head, and further into the tool. Bent back before the action, bent forward after it.
3. **Hips and shoulders turn against each other**, and tilt against each other.
4. **Weight**: the body's centre is above the feet when standing, outside them when moving. A figure that is balanced in the middle of a run looks frozen.
5. **Silhouette**: fill it black. Is the tool visible, are both arms? Turn the camera or the body until they are.
6. **Exaggerate by a third.** Small characters need more.

## Then four around it

| Pose | Job | Common mistake |
|---|---|---|
| **Ready** | where it starts and ends | stiff, symmetrical |
| **Wind-up** | opposite direction, gathers force | too small |
| **Contact** | the telling pose; the result happens **now** | shown too late |
| **Follow-through** | force runs out; hair and cloth arrive late | cut off at contact |

Then back to ready. Tests for each: reads alone, differs clearly from its neighbours.

## Recipes

| Action | What must be seen |
|---|---|
| Walk | contact with straight front leg, down, passing leg, up. Arms opposite to legs. Body lowest just after contact |
| Run | leans, both feet off the ground once per step, elbows at 90°, back foot kicks up |
| Jump | crouch, stretched take-off, tucked top, legs reach down, crouch on landing |
| Chop, strike | weight back and tool behind the head, hips lead, then arms, then tool. Weight ends on the front foot |
| Punch | guard up, shoulder goes back, hips turn, fist arrives with a straight arm, other hand stays at the chin |
| Cast | sinks, both hands gather at the hip, then push out from the back foot and hold |
| Throw | step, chest turned away, elbow before hand, release **in front of** the face, body falls into the step |
| Lift | looks at it, bends the **knees**, hands close, strains, then leans back against the load |
| Carry | leans back, short steps, no arm swing |
| Hurt | head and hips fly in opposite ways, one step catches the fall |
| Give, take | eyes first, hand, both hold it for a moment, one lets go |
| Sweep, row, dig | the tip leads, both hands stay on the shaft, weight moves from back foot to front, lift on the way back |
| Sit | looks back, hips go behind the feet, body leans forward, then settles |

The object matters as much: in the hand from contact, at the moment of release at the same place and speed as the hand.

## As data

```rust
vec![(0., ready, Smooth), (0.36, up, Smooth), (0.46, up, In), (0.58, hit, Out), (0.72, stuck, Smooth), (1., ready, Smooth)]
```

A pose is about 20 numbers: hip, lean, twist, head, feet, hands, tool. Elbows and knees are solved. `Smooth` stops at a key; to pass through at speed arrive with `In`, leave with `Out`. A loop ends on its first pose.

To add an action in `kit/src/rig.rs`: name in `Act` and `ALL`, one line in `row` (seconds, frames, loop, stride), its poses in `keys`, what it holds in `item`. About 10 lines, and it exists for all sides and costumes. A **new tool** costs about 30 more: an `Item` and its drawing. For two hands on one shaft give the position of the tip and solve the hands, as `on_broom` does; then the tool never bends or slips.

## Done when

`game-kit look in.png out.png` shows it in black and at 64 px. A stranger names each action from the lit pose alone, in black, at the size of the game.

---

<a id="actors"></a>

PAGE: actors

# Characters that seem to think

Goal: behaviour that is readable, fair and cheap. Not clever: *believable*.

## Choose the simplest

| Method | For | Turns bad when |
|---|---|---|
| State machine | up to about 7 states: guard, animal | transitions multiply |
| Behaviour tree | sequences with fallbacks: soldier, worker | long memory is needed |
| Utility: score every action, take the best | daily life, many needs | nobody can explain a choice: log the scores |
| Planner | puzzles made of actions | expensive, surprising |
| Flow field | hundreds walking to one goal | many different goals |

A language model at run time is slow, costs money and is unpredictable. Use one to write lines and variants beforehand.

## Sense, decide, act

- **Senses are limited**: a view cone, hearing by distance, memory that fades. No reading of the player's true position.
- **Decide rarely**: 2 to 5 times a second, spread over the *simulation* steps: `id % n == step % n`, with n = steps per second / 3. Counting drawn frames would give each machine a different game.
- **Act each frame**, smoothly.
- Add 0.2 to 0.4 s of reaction time. Perfect reactions feel like cheating.

## Fair and readable

- Each attack announces itself: pose, sound, then hit. The bigger the hit, the longer the warning.
- Only one or two attack at once; the others circle, threaten, wait. Hand out attack tokens.
- The first shot after appearing misses.
- They *say* what they do ("Behind the crates!"). Players then believe in teamwork that is barely there.
- Losing sight: go to the last seen place, look around, return. Never teleport, never forget at once.

## Everyday life

Needs (hunger, sleep, work, company) rise and fall; places offer to fill them; the score is need x offer / distance. Give each person slightly different weights. **Reserve** the bench before walking there, or two will sit on it. Every task can be interrupted and leaves the world tidy: what is carried gets put down.

React as a crowd: one notices, turns, then the neighbours. By nature some help, some flee, most stare.

## Moving

- One path search, then follow it with steering. Do not search every frame.
- Limit searches per frame and queue the rest.
- Avoid others by side steps, and set who gives way. Stuck for 1 s: search again; for 5 s: choose another goal.

## Test

Run 100 actors for a simulated day without graphics. Fail on: stuck for long, two in one place, through walls, starved beside food, more than 2 ms per step. Draw goal, path and top three scores above the head in debug builds.

## Done when

A tester describes what a character wanted, and is right.

---

<a id="animate"></a>

PAGE: animate

# Bring it to life

Goal: things move as if they had weight and will. What may appear and vanish: [motion](#motion). Poses: [action](#action).

![Walk, run, jump, chop, throw, lift, carry, hurt, sweep, all from key poses](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/actions.gif)

## Spacing is weight

![The same trip four times: constant, eased, with wind-up and overshoot, and with squash and stretch. Dots mark equal times](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/spacing.gif)

Dots close together are slow, far apart are fast. All four take the same time.

| Curve | Use |
|---|---|
| Constant | machines, conveyor belts, scrolling. Nothing alive |
| Slow, fast, slow | calm moves from rest to rest, camera |
| Fast then slow | arriving, menus opening, thrown dust |
| Slow then fast | falling, the strike itself |
| Back, then past, then settle | alive, cartoon, buttons |

## Timing

| Thing | Time |
|---|---|
| Answer to a press | begins within 1 to 2 frames |
| Wind-up of the player | 60 to 120 ms. Longer feels slow in the hand |
| Wind-up of an enemy | 300 to 800 ms. The player must be able to read it |
| Strike | 1 to 3 frames |
| Recovery | 150 to 400 ms, longer for heavy things |
| Walk, one cycle | 0.8 to 1.1 s |
| Run, one cycle | 0.5 to 0.65 s |
| Menu | 120 to 250 ms |

Heavy: long wind-up, long recovery. Light: short everything. Only the times change, not the poses.

## What sells it

- **Order.** Eyes, head, hips, shoulders, arm, hand, tool. Everything at once is a robot. 30 to 60 ms between.
- **Arcs.** Hands and heads travel on curves. Draw the path to check it.
- **Late parts.** Hair, scarf, bag: place them where their root was 50 to 150 ms ago, limit their length. No physics needed.
- **Squash and stretch** along the direction of travel, same volume. Stiff things (metal, wood) do not; they shake.
- **Hold.** A pose needs 80 ms or more to be seen. Freeze two or three frames at contact.
- **Never still.** Breath, blink every 2 to 6 s, shift of weight. Small and slow.

## Feet

While a foot is down, it moves back exactly as fast as the ground. Drive the cycle by **distance**: `t = travelled / stride`. The stride of walking and running is a number in the data (`Act::stride`), and a test checks that feet never slide.

## Joining actions

- Blend over 80 to 150 ms from the *current* pose, not from the start of the old clip.
- Actions that follow one another share a pose: lifting ends where carrying begins.
- Let the player break off recovery, not the strike.
- Between walk and run keep the phase, so the same foot stays in front.

## Stage it

One thing at a time. Before the important action everything else becomes calm. The camera arrives first. If two things matter, let the second wait 200 ms.

## Things without a body

A door overshoots and settles. A sign swings and dies away: `angle * exp(-3t) * cos(9t)`. Leaves use two sines of different speed. Fire is three shapes, each with its own beat. Water: see `examples/godot-3d-scene/water.gdshader`.

## In Godot

`Tween` for interface and single things, `AnimationPlayer` for authored scenes with sound and calls, `AnimationTree` for blending 3D characters, a shader for hundreds. Never two of them on one property.

## Check

Capture frames at fixed steps onto one sheet: read the outline, draw the arc of one hand, look for equal gaps. Then watch at quarter speed, and at last at full speed on the device.

## Done when

With sound off a viewer says how heavy it is and what the figure feels, and no loop shows where it begins.

---

<a id="assets"></a>

PAGE: assets

# 4 Sort

Goal: each asset has a name, a home and a moment when it loads.

## Name

`kind_subject_variant_state`, lowercase: `tree_oak_2`, `crate_wood_broken`, `ui_button_pressed`. The code builds names from data, so a missing one must fail loudly at build time, not show nothing at run time.

## Classes

| Class | Atlas | Filter, mipmaps | Compression |
|---|---|---|---|
| Characters, props, effects | one per scene | linear + mipmaps when scaled down | lossless or lossy WebP |
| Pixel art | separate | nearest, no mipmaps, whole scales | lossless |
| UI, icons | own atlas | linear, no mipmaps | lossless |
| Backgrounds, large and opaque | none | linear | lossy |
| 3D albedo | none | mipmaps, anisotropic | VRAM compressed |
| 3D normal | none | mipmaps, marked as normal map | VRAM compressed |
| Masks: roughness, metal, AO | channel packed | mipmaps, **not** sRGB | VRAM compressed |

PNG size on disk says nothing about memory: an uncompressed texture takes width x height x 4 bytes, plus a third for mipmaps. A 4096 atlas is 64 MB, or 85 MB with mipmaps.

## Atlas rules

- Sprites drawn **interleaved by depth** must share an atlas. That is what makes them one draw call; see [render](#render).
- Keep to 4096x4096 for phones. Split by **scene**, not by type.
- Trim empty borders and store the anchor. Leave a 2 px gap, more when small mip levels are used.
- Deduplicate identical images; many body parts are.
- Place sprites on even pixels if their rectangles travel in MultiMesh custom data. Half floats hold each integer only up to 2048 and each even one up to 4096. The symptom is a one-pixel shimmer on the far side of the atlas.
- Straight-alpha PNGs need their transparent pixels tinted, or a dark rim appears. Godot's importer does this (`process/fix_alpha_border`); at run time call `Image.fix_alpha_edges()`.

## Load groups

1. **Boot**: code, font, first screen, click sound. As small as possible.
2. **Scene**: loaded behind a transition.
3. **Late**: rare or large. The game must behave when it has not arrived yet.

Start the next group while the player is busy. Never load on the frame that needs it.

## Rights

Keep `CREDITS.md`: file, author, source, licence. No licence means do not ship it. Fonts and sounds count too.

## Done when

No file is unused, no name is missing, every texture has a class, and memory per scene is written down.

---

<a id="balance"></a>

PAGE: balance

# Balance and economy

Goal: choices stay interesting from the first hour to the last, shown by simulation, not by feeling.

## Draw the flow

`source -> pocket -> sink`. For each resource: where it comes from, what it is for, what stops it piling up. A resource with no sink becomes worthless; one with no source stops the game. Start with one or two; each further one must create a new decision.

## Curves

| Shape | Use for | Feels |
|---|---|---|
| linear `a + b*n` | early prices, health | steady |
| power `a * n^1.5` | most progress | slowing, fair |
| exponential `a * 1.15^n` | idle games, long tails | a wall unless income grows as well |
| S-curve | skills, difficulty | slow, quick, full |

Tune **time**, not prices: decide "the next upgrade every 2 minutes, later every 8", then price = income x time. Write the wished times in the data file beside the prices.

## Compare options

Give everything a cost in one unit, such as seconds of play. Value / cost should lie within about 20% between options, and each should be the best **somewhere**. Counters (A beats B beats C) are stronger than equal numbers.

## Chance

- Players feel 80% as "nearly always" and remember the misses. Show true odds.
- Limit bad luck: raise the chance after each miss, or draw from a shuffled bag.
- Random *before* the decision (which cards you hold) is interesting. Random *after* it (did the hit land) frustrates.

## Simulate

Run the core without graphics, with bots: **random**, **greedy**, **careful**. 1,000 games each, then look at:

| Measure | Alarm |
|---|---|
| time to each milestone, median and worst 5% | more than 2x the plan |
| share of wins per option | over 60%, or never chosen |
| resources in hand over time | grows without end, or zero for long |
| greedy against careful | no gap: skill does not matter |
| random bot wins often | decisions do not matter |

A bot finds broken numbers. Only people find boring ones.

## Change

One value at a time, by a factor of 2, then 1.5, then 1.2. Write down value, reason and result. After release prefer raising the weak to cutting the strong: people keep what they earned.

## Done when

The simulation table is in the repo and runs in CI, no option is always right, and the wished times are met within 25%.

---

<a id="builds"></a>

PAGE: builds

# Builds: one game, many versions

Goal: one project, one command, every version, and proof of which is which.

## Three kinds of difference. Do not mix them

| Kind | Example | Decided | Tool |
|---|---|---|---|
| **Platform** | web, Windows, Android | at export | preset |
| **Edition** | demo, full, shop X | at export | custom feature in the preset |
| **Quality** | low, mid, high | at run time | one tier table, changed by the player |

Never keep a branch or a copy of the project per version. They drift apart within a week.

## Features instead of forks

A preset's *custom features* (`demo`, `lowmem`) appear in `OS.has_feature("demo")` **and** choose project settings by suffix:

```ini
[game]
limits/last_level=20
limits/last_level.demo=3
```

Read them with `ProjectSettings.get_setting_with_override("game/limits/last_level")`; plain `get_setting` returns 20 everywhere. Ask for features in one or two places, not all over the code. A demo leaves the full content **out of the package** with the export filter; a hidden button protects nothing.

## Quality tiers

One autoload, one table, see `examples/godot-builds/quality.gd`:

| | low | mid | high |
|---|---|---|---|
| fps cap | 30 | 60 | none |
| 3D scale | 0.7 | 0.85 | 1.0 |
| particles | 25% | 60% | 100% |
| background crowd | 40 | 120 | 300 |
| shadows, bloom | off | on, off | on |

- Guess from the platform, then let the player choose, and remember that.
- Drop a tier after about 3 s above budget. Never climb back by itself in the same scene: it flickers.
- Tiers change looks only, so the crowd above is scenery. Rules, hit boxes and timing stay equal, or saves, scores and multiplayer break.

## Asset variants

Keep one master, make the rest by command. For art drawn in code: `game-kit demo out 1`, `... 2`. For textures: `process/size_limit` at import, set per build in a **copy** of the project. Watch out: a smaller texture is also smaller in `Sprite2D` and moves atlas rectangles.

## One command

`tools/build.py` exports all versions listed in `builds.json`, each from its own copy, several at a time, and writes `manifest.json` with size, SHA-256, commit and engine:

```bash
GODOT=/path/to/godot python3 tools/build.py examples/godot-builds --jobs 3
```

It fails on errors in the log even when Godot exits with 0, on missing files and on builds over `max_mb`, and keeps the last good one. Five versions took 17 s on a laptop.

By hand: `godot --headless --path . --export-release "web" out/index.html`. Presets must exist, export templates must match the engine **exactly**, and the output folder must exist.

## Numbers and names

- `1.4.2`: 1 breaks saves or protocol, 4 adds, 2 repairs. Phones also need an integer that only ever rises.
- Show version and commit on the settings screen and in each bug report.
- A released file is never replaced. A new fix is a new number. After publishing set `"released": true` in the manifest; `build.py` then refuses to touch that version.
- Keep debug symbols of every release. A crash log is unreadable without them.

## Patches

`--export-patch <preset> <file.pck> --patches base.pck` packs only what changed; load it with `ProjectSettings.load_resource_pack`. Packs can contain **code**: load only from your own server over HTTPS and check a signature. Shops with their own updater do this better.

## Per platform

| | Remember |
|---|---|
| Android | AAB for the Play shop, APK for testing. `arm64-v8a`. Back up the signing key: losing it can end the app |
| iOS, macOS | needs a Mac, a paid account, signing and notarisation. Test the signed build |
| Windows | unsigned programs trigger a warning. Set icon and version |
| Linux, handhelds | build against old system libraries. Read the controller by position |
| Web | see [web](#web) |

Keys and passwords live outside the repo, in the environment or a secret store.

## Prove it

Let each build say what it is, `game -- --info` prints version, tier and edition as JSON, then compare with what you meant to build. For another system's build run its data on your engine: `godot --headless --main-pack <file.pck or binary> -- --info` shows version, edition and limits (system, debug and tier are your own machine's). Give it a time limit: a wrong path can hang. Play the first minute of **every** version. They fail separately.

## Done when

A fresh checkout makes all versions with one command, each reports the right identity, and last month's release can be made again from its tag.

---

<a id="code"></a>

PAGE: code

# Architecture

Goal: change a rule in one place, test it without the engine, and never lose a save.

## Layers

```
data   numbers, texts, levels          files, checked when the game builds
core   rules and state                 plain Rust, no engine, no clock, no random of its own
view   sprites, sound, animation       reads core, never writes it
shell  input, saves, menus, platform   sends commands to core
```

Arrows go one way: `input -> command -> core -> events -> view`. The core returns **events** ("coin given", "wall broke") and the view turns them into motion and sound. Then the core can run a thousand games a second in a test.

## Fixed step

```rust
acc += frame_dt.min(0.25);            // after a pause do not simulate minutes at once
while acc >= STEP {
    prev = core.clone();
    core.step(&commands);
    commands.clear_presses();         // a press counts once, even when two steps run; what is held stays
    acc -= STEP;
}                                     // no step this frame: the presses wait for the next one
view.draw(&prev, &core, acc / STEP);  // blend between the last two states
```

For a large state, copy only positions into `prev`. 20 to 60 steps a second for action, 5 to 10 for simulation. Same commands and same seed give the same game: replays, bug reports and netcode come nearly free. Across different machines avoid platform `sin` and hash-map order (`BTreeMap`, `libm`, or fixed point).

## State

- One owner per fact. If two places know the money, one of them is wrong.
- Name states with an `enum`, not with five booleans. Impossible states should not compile.
- Refer to things by **id**, not by pointer or node path. Ids survive saves and deletion.
- Use an ECS when thousands of things share few behaviours. For fifty things a `Vec` of structs is clearer and fast.

## Godot side

- A scene is a component with a small script. Parents call down, children signal up.
- Autoloads only for true singletons: audio, save, quality, settings. More than six is a warning.
- Type everything in GDScript: safer, and faster in hot code.
- Nothing per frame that can be done on change. `set_process(false)` when idle.

## Saves

```
{ "version": 7, "seed": 1234, "time": 98122, "state": {...} }
```

- Save **facts**, not things that can be derived. Derived values go stale.
- Migrations are small steps: 5 to 6, 6 to 7. Keep a sample save of every released version and load all of them in a test.
- Unknown id in a save: skip it and log. Never crash, never wipe.
- Writing safely: see [verify](#verify). Autosave on events and when the app goes to the background; phones may give you no second chance.

## Randomness

Separate generators for world, loot and looks, all from one seed. Then a new particle effect cannot change what is in the chest.

## Done when

`cargo test` plays a full session with a bot in seconds, a balance change touches only `data/`, and old saves open.

---

<a id="draw"></a>

PAGE: draw

# 3 Draw

Goal: finished art that can be rebuilt by one command. How to make it good: [draw2d](#draw2d), [sprites](#sprites), [scenes](#scenes), [draw3d](#draw3d).

## Draw in code when you can

A drawing function costs an agent a few hundred tokens, never drifts in style, recolours for free and renders at any size. Use `tiny-skia` in Rust: pure CPU, same pixels on each run. See `kit/src/pen.rs` (pen) and `kit/src/demo.rs` (assets).

| Need | Use |
|---|---|
| Flat, cartoon, icons, UI, props | code, baked to PNG |
| Thousands of outfit or colour combinations | code: bake parts, combine at run time |
| Painterly or photo textures | a painter, licensed packs, or a generator you may legally use |
| 3D props | Blender script or CSG to glTF; the same look table applies |

Bake ahead of time. Drawing vectors every frame costs CPU and gives worse edges.

## Order for each asset

1. **Silhouette** in one colour. Must be recognisable at 48 px.
2. **Big planes**: 3 to 5 flat colours from the palette.
3. **One shadow side**, always the same side.
4. **Line**, thicker outside than inside.
5. **Two or three details** where the eye should land. Stop.

## What makes it look good

- Shadows shift hue toward blue or purple, lights toward yellow. Grey shadows look dirty.
- Seed the hand wobble from the **asset name**, so an asset looks the same in every build while no two are identical.
- Overlap parts instead of lining them up. Avoid equal sizes and equal gaps: small, medium, large.
- Break symmetry in anything alive.
- A contact shadow under everything that stands on the ground. Without it things float.
- Draw at 2x the size shown, with mipmaps when it will be scaled below about 0.7.

## Characters

- Build from parts: head, body, upper and lower arm, thigh, shin. Around 14 pieces cover all poses. Joints overlap by about half the limb width.
- Store the **anchor at the feet**. Depth sorting and placement then need no special cases.
- Faces, hair, clothes and held items are separate layers with fixed draw order.
- Side view alone looks stiff. Add three-quarter and back views for anything that walks toward or away.

## Every state has a picture

List states before drawing: seed, small, grown, ripe, withered; empty, building, done, damaged, ruined; full, half, out. A state without its own picture is a bug the player will report as "nothing happened".

## Done when

One command rebuilds all art, a second run gives identical bytes, and the contact sheet reads as one hand.

---

<a id="draw2d"></a>

PAGE: draw2d

# Draw in 2D

Goal: a form that reads at a glance and seems to have weight. Order of drawing an asset: [draw](#draw).

![A ball in six steps from silhouette to contact shadow, then the same ball as clay, metal, glass, wood, moss and water](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/draw2d.png)

## Six steps, on anything

1. **Silhouette.** One dark colour. If it cannot be named now, detail will not help.
2. **Flat colour.** Middle brightness: leave room above for light and below for shadow.
3. **Two tones.** One edge between light and dark, placed by the light's direction. Often this is enough for a game.
4. **Turn.** The edge is soft on round things, hard on corners. Darkest just past the turn, not at the rim.
5. **Bounced light.** The shadow side gets a little sky blue or ground colour from below, always darker than the lit side.
6. **Highlight and contact shadow.** Small and bright, large and dark. The contact shadow is darkest where it touches.

Light from **one** direction for the whole game. Here: upper left.

## Build from simple forms

Ball, cylinder, cone, box. Name the form of each part before shading it: an arm is a cylinder, a roof is two planes. Shade the form, then add the thing's detail on top, following its curve.

| Form | Edge between light and dark |
|---|---|
| Box | hard, each plane one tone |
| Cylinder | straight, along its length |
| Cone | a wedge toward the tip |
| Ball | a curve like a crescent |

## Materials are how light behaves, not colour

| Material | Tells |
|---|---|
| Clay, skin, cloth | wide soft turn, faint wide highlight or none |
| Metal | shows its surroundings: sky above, ground below, a **hard** line between, a tiny white spot |
| Glass | edge darkest, middle clear, light gathers on the side **away** from the lamp |
| Wood | grain follows the form, dull highlight |
| Leaves, fur, moss | broken outline, spots of light and dark, bright rim |
| Water | deep colour below, light bands, sharp glints |

## Colour

- Choose value first, in grey. Then hue. A picture with right values survives any palette.
- Warm light, cool shadow, or the reverse. Shift hue by 10 to 30 degrees between them.
- One saturated colour per picture, on what matters. The rest is quieter than you think.
- Neighbours change a colour: judge it in place, never in the swatch.

## Line

Thick outside, thin inside, thicker on the shadow side and where things touch. Break it where light hits. Dark version of the hue instead of black. Far things have no line.

## Curves

Straight against curve is lively; two parallel curves are a sausage. Limbs taper. Bulges on both sides never sit at the same height.

## Pixel art

Fix the pixel size and never mix sizes or rotate by free angles. 3 to 4 tones per colour. Steps in a curve change evenly (4, 2, 1, 1). Smooth by hand only inside, not against the background. Scale by whole numbers, filter off.

## In code

`kit/src/pen.rs`: `shape` (fill, shaded side, line), `limb` (bent, no seams), `glow` (soft light or shadow). Painting per pixel from the surface normal: `ball` in `kit/examples/art_guide.rs`.

## Done when

In grey and tiny (`game-kit look in.png out.png`) it is still recognisable, the light comes from one side everywhere, and a stranger names the material.

---

<a id="draw3d"></a>

PAGE: draw3d

# Draw in 3D with code

Goal: a small 3D place an agent can build, light and check without a modelling program. Models from outside and budgets: [models3d](#models3d).

![Blocks, shapes, colour, light, air, and the same place at night](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/draw3d.png)

![The finished place, turning](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/draw3d.gif)

```bash
godot --path examples/godot-3d-scene -- --stage=5 --shot=/tmp/a.png
```

3,006 triangles without the sea, no files from outside. Pictures need a window (`--headless` draws nothing) and an absolute path. `--night` changes only light. `shape.gd` makes the meshes, `main.gd` places and lights them.

## Five stages. Judge each before the next

1. **Blocks** at true size, from the game camera. Is the place readable? Move things now.
2. **Shapes** in one clay colour. Only outline and proportion count.
3. **Colour**, flat light, one palette. Still no shadow to hide behind.
4. **Light**: one warm key, cool fill from the sky, shadows on.
5. **Air**: haze, glowing windows, water, smoke. Small amounts.

## Four tools are enough

| Tool | Makes |
|---|---|
| `lathe(profile, sides)`: rings stacked from the bottom up | trunk, pot, tower, tier of a pine, rock, island |
| `box(size, color, bevel)` | walls, planks, roof rows, furniture |
| `ball(radius)`: a lathe with rough rings | leaves, stones, clouds |
| `tri`, `quad` | gables, grass, flags |

- **Cut the edges.** A 2 to 4 cm bevel, a bit lighter, catches light. Nothing real has a perfect edge.
- **Rough by seed**: each ring 5 to 15% off, faces 5% different in brightness. The name is the seed.
- One lathe looks like a cake. Build cliffs and large rocks from several that overlap.
- 6 to 9 sides look drawn, 32 look like plastic.
- Make parts overlap and stick out: roof beyond the wall, frame before the wall, sill before the frame. Their shadows are the detail.
- One mesh and one material per group, colour in the vertices: one draw call, no textures, no UV. Each shadow and each lamp draws it again, so count in the running game.
- For hundreds of the same thing: `MultiMesh`.

## Traps, all of them met here

| You see | Cause |
|---|---|
| You look **into** boxes | corners in the wrong order. Godot's front is **clockwise** seen from outside |
| Black or strangely lit faces | normal points inward: `(c - a).cross(b - a)` for clockwise corners |
| Pale, bleached colours in Forward+ only | vertex colours must be made linear there, and not in Compatibility: `OUTPUT_IS_SRGB ? c : to_linear(c)` in the shader. Measured: 7fb552 came out as bbdb9a |
| Brighter in one renderer than in the other | they add light differently: tune lamps in the one you ship |
| A lamp makes a flat white patch | the steps were applied to the falloff too: step the **angle**, then multiply by `ATTENUATION` |
| Smooth where it should be faceted | vertices are shared; give each triangle its own |
| Stripes of shadow on flat faces | raise `shadow_bias` or `shadow_normal_bias` a little |

## Light

- Key from the side and behind the camera's shoulder, 25 to 40° high. Straight from the camera flattens everything.
- Shadows are a **colour**: ambient light in blue or violet, 0.6 to 0.8.
- Steps instead of a smooth fade look drawn. Two soft steps keep the form, one hard step loses it. See `light()` in `toon.gdshader`.
- Thin light rim on edges facing away, 15%, to separate things.
- **Night**: turn it round. A weak cool key (moon), blue fill, and warm lamps small and near people; they decide where we look. Rim light turns blue.
- Haze in the colour of the horizon hides where the world ends.

## Camera

A long lens (25 to 35°) from further away looks like a model; 60 to 75° puts you inside. The horizon stays level; make a sea or plain round, the edge of a square one slants. The player never stands behind something for long: fade or cut what is in the way.

## Outlines

Cheap: a second pass, front faces hidden, pushed out along the normal. Works badly on faceted meshes, because the corners tear: use smooth normals for that pass. Often colour and shadow separate enough without it.

## 2D from 3D

Render the model from 5 to 8 sides with an orthographic camera and transparent background, pack as sprites. Good for vehicles and buildings in 2D games. Draw at 2x, then shrink.

## Done when

The clay stage is already recognisable, the turntable has no bad side, and one command makes the same picture again.

---

<a id="effects"></a>

PAGE: effects

# Attack, skill and dialogue effects

Goal: the player feels the hit, still sees the fight, and knows who speaks.

![Sixteen attacks: slash, thrust, smash, punch, volley, bomb, fire, ice, lightning, wind, beam, water, poison, gravity, shield, heal](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/fx/attacks.gif)

## Every effect has five moments

| Moment | Time | What is seen |
|---|---|---|
| **Warning** | 0.2 to 0.6 s, enemy longer | body winds up, light gathers, ground is marked |
| **Release** | 1 to 2 frames | the brightest shape, close to the hand |
| **Travel** | 0 to 0.3 s | a head that is bright, a tail that is dark |
| **Hit** | 2 to 4 frames | white flash on the victim, star, freeze of 0.05 to 0.12 s |
| **After** | 0.3 to 0.8 s | sparks, smoke, crack: smaller, darker, slower |

Damage counts on the first frame of **Hit**, never later. The victim answers: leans away, slides, flashes.

## Drawing

- **Three layers:** dark colour outside, pure colour, near-white core. The core is smallest and goes first.
- **Shrink, do not fade.** Thin out and break apart. Half-transparent mist looks cheap in flat art.
- **Shape names the element:** fire licks up, ice is straight and pointed, lightning bends sharply and flickers, water is round and falls, poison bubbles, wind turns, gravity pulls inward. It must read in grey.
- **A blade trail is a sickle:** thick at the head, the tail catches up. It follows the path of the tip, not a circle around the body.
- **Friend and enemy** differ in colour family in the whole game. Danger on the ground is never covered by anything pretty.
- **Size is importance:** normal hit under 1 body, skill 2, final skill the screen, for at most 1 second.

## Casting a skill

![A skill from button to smoke: circle, name band with face, dash, hit, falling health bar](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/fx/skill.gif)

1. **Button** jumps at once, before anything else. Cooldown wipes clockwise with a number; when ready, one ring.
2. **Gather:** circle under the feet, particles move **inward**, world darkens to 40%. The world, not the interface.
3. **Cut-in** (rare skills only): band with face, name, speed lines, 0.6 to 0.9 s. Can be skipped, and is short the second time.
4. **Strike:** 1 white frame, then 2 to 3 trails from different angles, not all at once.
5. **Numbers** jump above their size and settle; the largest is last. Critical: other colour **and** size.
6. **Health bar** drops at once; a pale part follows after 0.4 s.
7. **Return:** the light comes back, the body walks or jumps back. Nobody teleports.

Whatever can be interrupted must show it: circle breaks, particles fall.

## Dialogue

![Speech bubble, letters one by one, feeling, choice, answer](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/fx/talk.gif)

- The bubble grows **out of the speaker**, 5 to 10% too far, and settles: 0.15 to 0.25 s. Closing takes half as long.
- 30 to 45 letters a second, a pause of 0.1 to 0.2 s after comma and full stop. First press shows all, second goes on. Never the reverse.
- Break the lines **before** typing, or words jump. Size the box for the longest language.
- Speaker nods lightly while letters arrive, the listener is still. A feeling (!, heart, drop) comes 0.2 s **before** the answer.
- Arrow moves only when waiting for the player. Choices come one after another, 0.05 s apart; the chosen one blinks, the rest leave.

```gdscript
label.text = tr(line)
label.visible_ratio = 0.0
var tw := create_tween()
tw.tween_property(label, "visible_ratio", 1.0, label.get_total_character_count() / 38.0)
```

## Rewards

![Damage numbers, level up, item, coins that fly to the counter](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/fx/popups.gif)

Coins burst, wait 0.2 s, fly to the counter in an arc; the counter jumps for **each** and counts then, not before. The true amount is saved at once.

## Build and budget

| Way | For |
|---|---|
| Baked frames in the atlas | trails, stars, explosions: 8 to 16 frames, no surprise in cost |
| `GPUParticles2D`, or `CPUParticles2D` on weak web | sparks, smoke, dust: 8 to 40 each |
| Shader on one quad | beam, shield, circle, cooldown |
| Tween | boxes, numbers, bars |

- Pool them, and show each once behind the loading screen, or the first one stutters.
- Large transparent quads cost more than many small ones. Cap the number alive; drop the oldest sparks first, warnings never.
- Shake: under 1% of the screen height, gone in 0.3 s, can be switched off. No more than 3 flashes a second, see [access](#access).
- A pure function `draw(name, from, to, ground, t)` gives the same picture for the same `t`: it can be tested, baked and scrubbed. All sixteen are in `kit/src/fx.rs`.

```bash
cd kit && cargo run --release --example effects -- /tmp/fx
```

## Done when

Paused at any moment you can point at attacker, victim and danger. With sound off a stranger names each element. Twenty effects at once stay inside the frame budget on the weakest target.

---

<a id="evolve"></a>

PAGE: evolve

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
2. Update [godot-48](#godot-48), [gdext](#gdext) or [rust-engines](#rust-engines). Rename the file if the version is in its name.
3. Run `examples/godot-one-draw` again and refresh the table in [render](#render).
4. Delete workarounds the release made unnecessary.

## Split a skill when

Two groups of users never need each other's files, or `SKILL.md` can no longer route in one table. Until then one skill is cheaper: each installed skill costs its description in every conversation.

---

<a id="feel"></a>

PAGE: feel

# Controls and feel

Goal: the player forgets the controls. This is worth more than any effect.

## Response

- Something visible within **100 ms** of each press, and for action games within 50 ms.
- Read input as late as possible, act in the same frame.
- Animation follows the control, never the other way round. The start of an attack may be cancelled by a dodge.

## Forgiveness

The game should do what was *meant*:

| Trick | Typical |
|---|---|
| Jump still works after leaving an edge | 80 to 120 ms |
| Press remembered before landing | 100 to 150 ms |
| Short press, low jump | cut upward speed by half on release |
| Corner correction | slide up to 4 px around an edge |
| Hit boxes | the player's smaller than the picture, pick-ups larger |
| Aim help on gamepad and touch | slow down near targets |
| Drag threshold on touch | 8 to 10 pt before a tap becomes a drag |

## Movement

Design in the units you feel, then calculate:

```
gravity = 2 * height / time_to_top^2
jump_speed = 2 * height / time_to_top
```

Fall 1.5 to 2 times faster than you rise. Reach top speed in 60 to 120 ms, stop in 40 to 80 ms. Slower feels like ice, instant feels like a cursor.

## Devices

- Actions have names (`jump`), devices are mapped to them. All can be remapped.
- Switch prompts to the device used **last**, at once.
- Stick: radial dead zone about 0.15, and a curve for fine aiming.
- Touch: the thumb hides what is under it. Controls at the lower edges, the stick appears where the thumb lands, nothing needs two fingers of one hand.
- Each action needs **one** main input. Holding, double tapping and combinations are extras.
- Vibration: short, for contact, with a switch.

## Impact

See the table in [motion](#motion). Add effects one at a time and stop when the action becomes hard to read. Feel comes from **contrast**: if everything shakes, nothing hits.

## Tune

Put every value on a slider that works while the game runs. Record one input sequence and replay it against each version, so you compare the tuning and not your hands. Then give it to someone with no explanation.

## Done when

With every effect off and grey boxes only, moving around is still pleasant for a minute.

---

<a id="gdext"></a>

PAGE: gdext

# Rust inside Godot (gdext)

Current: crate `godot` **0.5.6** (Nov 2026), Rust 1.94 or newer. Highest feature is `api-4-7`; an extension built for an older API runs in Godot 4.8.

## Shape

```
rust/core    rules and simulation. No godot dependency. cargo test in milliseconds
rust/bake    draws art and sound to files. Runs on your machine only
rust/gdext   thin cdylib: takes input, steps core, hands back packed arrays
godot/       scenes, UI, audio, export
```

Cross the border **once per frame with one packed array**, not once per object. In our benchmark, filling 10,000 sprites took 0.2 ms in Rust and 6.1 ms in GDScript.

```rust
use godot::{classes::MultiMesh, prelude::*};

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
struct Fill { buf: PackedFloat32Array }

#[godot_api]
impl Fill {
    #[func]
    fn fill(&mut self, mut mesh: Gd<MultiMesh>, n: i64) {
        self.buf.resize(n as usize * 16);          // 2D: transform 8, colour 4, custom 4
        for o in self.buf.as_mut_slice().chunks_exact_mut(16) { o.fill(0.); /* write here */ }
        mesh.set_buffer(&self.buf);
    }
}
```

`as_mut_slice()` once, then plain Rust. Calling `buf[i] = x` per element is slower.

2D transform order in the buffer: `x.x, y.x, 0, origin.x, x.y, y.y, 0, origin.y`.

## Load it

```ini
[configuration]
entry_symbol = "gdext_rust_init"
compatibility_minimum = 4.6
[libraries]
macos.debug = "res://bin/libgame.dylib"
```

One line per platform and per debug/release. After adding it run `godot --headless --path . --import` once, or the classes are unknown.

## Traps

- **A script that names a missing Rust class does not compile at all.** For optional extensions use `ClassDB.class_exists` and `ClassDB.instantiate`.
- `bind_mut()` while Godot calls back into the same object panics. Collect results, drop the guard, then emit signals.
- `Gd<Node>` does not keep a node alive. After `queue_free`, test `is_instance_valid()`.
- Since 4.8 an extension class may not register a member with the same name as one in its base class. Rename it.
- Desktop keeps `panic = "unwind"`: gdext turns a panic into an error message and the game goes on.
- Pin the exact version (`=0.5.6`) for releases and commit `Cargo.lock`.

## Web build

Works, still marked experimental.

- Target `wasm32-unknown-emscripten`, nightly, `-Zbuild-std`. Features `experimental-wasm`, `experimental-wasm-nothreads`, `lazy-function-tables` for that target only.
- Seen in practice: **0.5.6 failed to compile for wasm32** on a `Variant` alignment check, and 0.5.5 worked. If you hit it, pin `=0.5.5`.
- Export with Extensions Support on. The docs ask for cross-origin isolation headers here; the build **without threads** ran without them in practice. The Emscripten version should match the one the export template was built with.
- Without WebAssembly exceptions in the template you need `panic = "abort"`. Then **one panic stops the whole game**, so the web build must not be able to panic: no `unwrap`, no unchecked index in code that runs each frame.

## Links

Book: https://godot-rust.github.io/book · API: https://docs.rs/godot · Changes: https://github.com/godot-rust/gdext/blob/master/Changelog.md

---

<a id="godot-48"></a>

PAGE: godot-48

# Godot 4.8 Reference

## 1. Version
Godot 4.8 stable (10 Dec 2026); C# requires .NET 10.0 (`net10.0`, C# 13/14) & Visual Studio 2026 (VS 2022 unsupported) (GH-123738).

## 2. Use These Now
**Rendering**
- **Texture mip streaming** (GH-113429): Camera-proximity mip load/unload to VRAM budget; **Forward+ & Mobile only** (not Compatibility). Enable: `Rendering > Textures > Streaming > Enabled` (check docs). Old `CompressedTexture` streaming removed (GH-122940).
- **`Trail3D`** (GH-117107): Built-in 3D trails (duration/distance lifetime, billboard, world-space UV pinning, custom spatial shader; check docs).
- **Contact shadows** (GH-118045): Directional-light screen-space contact shadows (foliage/debris/contact hardening; check docs for props & renderer support).
- **Multi-bounce AO** (GH-115426): **Forward+ only** (GH-122896). Colored bounce for SSAO/AO; ON in new projects (`rendering/lights_and_shadows/multi_bounce_occlusion/enabled`).
- **Decals in Compatibility** (GH-118070): `Decal` works in Compatibility/Web (feature parity, lower cap; check docs). `DrawableTexture` auto-updates `DecalAtlas` (GH-115653).
- **Mipmap alpha coverage** (GH-104289): Import option keeps foliage/alpha-scissor opacity across mips (match material threshold); `Image.generate_mipmaps()` adds optional `preserve_alpha_test_coverage`, `alpha_test_threshold`.
- **More**: `LightmapGI` directional specular (Specular Intensity, check docs; all renderers, GH-109737); ASTC 6x6 & auto mobile profiles (GH-115003); GDShader implicit `bool`->numeric (GH-120715).

**Nodes & UI**
- **Bulk child removal** (GH-120942): With interleaved tree reads: **6x** faster at 1,000 (6.4->1.1 ms), **220x** at 16,000 (3,134->14 ms).
- **Label font auto-fit** (GH-116791): `Label`/`RichTextLabel` auto-resize font within min/max bounds (check docs); scales `[font_size]` tags.
- **Theme sounds** (GH-111455): `Control` theme items/overrides play any `AudioStream` (incl. `AudioStreamRandomizer`) on UI events; custom: `Control.play_theme_sound()` (GH-123867). `SpinBox.format` deprecates `prefix`/`suffix` (GH-103998).

**Physics, Animation, C#**
- **Physics**: `PhysicsDirectSpaceState2D`/`3D` non-allocating object queries (over 10x faster in some scenarios, check docs, GH-113970); `RigidBody2D`/`3D` `get_velocity_at_(local)_position()` (GH-121142, GH-121122).
- **Animation/C#**: `BoneSpaceAdjuster3D` + `Skeleton3D` `skin_scale` (GH-120609, GH-122888); Makima interpolation (GH-123835); signals on `AnimationNodeOneShot`/`Transition`/`BlendSpace1D`/`2D` (GH-118789, check docs); C# `[IgnoreMember]` (GH-119746).

## 3. Breaking Changes (4.7 -> 4.8)
- **GDScript**: `Image.compress()`/`compress_from_channels()` replace `astc_format` with `profile` (breaks GDScript; C# compat, GH-115003). Own inner-class inheritance disallowed; use `extends "res://..."` (GH-121171). String comments warn (`Standalone Expression`, GH-121833).
- **C#**: `DisplayServer.orientation_changed` arg `int`->`DisplayServer.SensorOrientation` (breaks binary+source, GH-121895); `AnimationNodeBlendSpace2D.triangles` removed (breaks binary+source, GH-121318); .NET 10.0 min (GH-123738).
- **GDExtension**: `GDExtensionConstPtr`->`GDExtensionPtr<const T>`, `MovieWriter._write_frame`->`const int32_t*`, `AudioEffectInstance._process`->`const AudioFrame*` (GH-120749). Shadowing superclass members without `GDVIRTUAL` errors (GH-122751).
- **Harmless**: 7 methods gained optional parameters; GDScript and C# stay compatible (GH-119196, GH-104289, GH-121937, GH-120609, GH-121123).
- **Runtime**: `ClassDB.can_instantiate()` ignores global script classes; use `ProjectSettings.get_global_class_list()` (GH-123379). `Node3D._enter_world`/`_exit_world` removed; use `NOTIFICATION_ENTER_WORLD`/`NOTIFICATION_EXIT_WORLD` (GH-111504). Forward+ resolves post-transparent depth only if `access_resolved_depth` is true (GH-124378). `ui_toggle_fullscreen` (`Alt+Enter`, macOS `Ctrl+Cmd+F`) ON; opt-out `display/window/size/enable_toggle_fullscreen_shortcut` (GH-39708). Gyro auto-cal ON (resumes after manual cal); opt-out `Input.set_joy_motion_sensors_auto_calibration_enabled()` (GH-121487). Android custom builds: `GodotApp.java` moved to `res://android/build/dataLib/src/main/java/com/godot/game/`, `res` to `res://android/build/dataLib/src/main/res` (GH-123574).
- **New-project defaults**: Focus=Balloon (`gui/common/auto_focus_strategy`, GH-120631); ignore unfocused joypads (`input_devices/joypads/ignore_joypad_on_unfocused_application`, GH-120399); multi-bounce AO ON (GH-115426).

## 4. Renderer Choice
| Renderer | When (our advice) | 4.8 features lacked (per sources) |
| --- | --- | --- |
| Forward+ | Desktop/high-end 3D (SSAO, screen-space FX) | Web unsupported (no WebGPU) |
| Mobile | Mobile/lower-overhead native 3D | Multi-bounce AO (Forward+ only, GH-115426, GH-122896); Web unsupported |
| Compatibility | Web (WebGL 2.0, required) & low-end/GLES3 | Mip streaming (GH-113429); Multi-bounce AO (GH-115426, GH-122896); lower Decal cap (GH-118070) |

*Contact-shadow renderer support unstated (check docs). Lightmap specular: all renderers (GH-109737).*

## 5. Web Facts
- **WebGL 2.0 / Compatibility only**: Forward+/Mobile unsupported (no WebGPU). Safari has WebGL 2.0 issues; prefer Chromium/Firefox. 4.8 adds Compatibility decals (GH-118070) & WebXR non-multiview fallback (GH-120558).
- **No C#**: Godot 4 C# cannot export to Web.
- **Single-thread default**: Best for itch.io/Poki/CrazyGames/macOS/iOS (no `SharedArrayBuffer`). Thread/Extensions Support need HTTPS + `Cross-Origin-Opener-Policy: same-origin` & `Cross-Origin-Embedder-Policy: require-corp` (or Progressive Web App > Enable workaround), else fail.
- **Sample audio limits**: Default Sample mode (Web Audio API, low latency without threads) lacks `AudioEffect`s, reverb/doppler, procedural audio, reliable positional audio. Switch to Stream (`Audio > General > Default Playback Type.web` or per-player) for full features (higher latency without threads). 4.8 fixes Sample looping & MP3/Ogg (GH-123996), shares `AudioBuffer` across plays (GH-124857).
- **Browser limits**: Autoplay needs input; fullscreen/mouse capture need pressed `_input`/`_unhandled_input`; hidden tabs pause `_process`/`_physics_process`; `user://` needs cookies/IndexedDB; HTTP/WebSocket-client/WebRTC only; gamepads detect on first press.

## 6. Links
- https://godotengine.org/releases/4.8/
- https://docs.godotengine.org/en/stable/tutorials/migrating/upgrading_to_godot_4.8.html

---

<a id="idea"></a>

PAGE: idea

# 1 Idea

Goal: decide what the game is before anything is drawn. One page, no more.

## Fill this in

```
One sentence:   You are <who>, you <verb> <what> in order to <goal>, but <what stands in the way>.
Core loop:      <do> -> <get> -> <choose> -> back to do. One turn takes <seconds>.
First minute:   what the player sees, touches and feels. No text wall.
Only here:      the one thing no similar game has.
Look:           three words, plus one thing it must NOT look like.
Target:         weakest device, screen, input, session length.
Biggest risk:   the thing most likely to kill it -> the test that settles it in a day.
Not doing:      three tempting features that are out.
```

## Rules

- **Verb first.** If the verb is dull with grey boxes, art will not save it.
- Offer **three different** ideas, not three versions of one. Vary the verb, not the theme. Recommend one and say why.
- One new mechanic per game. Everything else should be familiar.
- A choice needs a cost. If one option is always right, it is not a choice.
- Every system must feed the core loop. If it can be removed and nobody notices, remove it.
- Size it honestly: list scenes, characters, animations and sounds. Then halve the list.
- Do not copy names, characters, art or level layouts from existing games. Study what a mechanic *does*, then build your own.

## Numbers

Put costs, rewards, timings and odds in one data file from day one. Then simulate: a headless loop that plays 1,000 sessions with a simple bot finds dead ends and runaway growth in seconds. Look at the median and at the worst 5%.

## Done when

A stranger can repeat the game back after reading one sentence, and the riskiest part has a test planned **first**.

---

<a id="launch"></a>

PAGE: launch

# Launch

Starts at the vertical slice, not at the end. An unknown good game sells like a bad one.

## Before anything public

- Is the name free? Search shops, trademarks and domains, and say it aloud in your main languages.
- Rights to everything: art, fonts, music, code licences, generated content (some shops ask you to declare it).
- Privacy page that matches what the game **really** sends. Consent before tracking. Children have stricter rules: look up the current ones for each country and shop.
- Age rating questionnaire. Terms, if there are accounts or purchases.

A person signs contracts, accepts terms and enters payment data. Agents prepare.

## Shop page

People decide in about 5 seconds: icon, first picture, first line.

- **Icon**: one shape, readable at 48 px, tested beside its competitors.
- **Cover**: one scene, one title of 2 to 6 words, title readable at 200 px wide. Wide, square and tall are three layouts, not one crop. `tools/covers.py` lays them out from game pictures, per language.
- **Pictures**: real play. The first one shows the promise, each next one a new reason. A short caption, the same look.
- **Trailer**: play in the first 3 seconds, no logos first. 30 to 60 s. Works without sound.
- **Text**: the promise, three things you *do*, then details. Use the words players search for.
- Everything pictured is in the game.

Make pictures by command from fixed seeds, in all sizes and languages, so that each update can renew them.

## Timeline

| When | What |
|---|---|
| Slice done | page online, one place for followers, a playable moment to show |
| 3 months before | regular short clips of *one* interesting thing; letters to people who cover this genre |
| 6 weeks | demo or open test; measure where people stop |
| 2 weeks | content frozen; build at the shop's review; press copies |
| Release day | early in the week, nobody on holiday, way back tried |
| First 72 h | only fixes and answers |

Short project (12 weeks or less): page at the slice, open test at beta, freeze 2 weeks before release.

Review by a shop takes days and may fail. Google Play asks new *personal* accounts for a closed test with 12 people over 14 days in a row before the first release (checked December 2026): start it early. Plan for one refusal.

## Release in steps

First release: test track, then one or two small countries, then all. Updates: 1%, 10%, 50%, 100% where the shop allows it; Apple has its own fixed 7 days, which you can only pause. Between steps look at crashes, first-session length and reviews. Going on needs numbers, not hope.

## Release day list

- [ ] Installed from the shop on a clean device, not from your computer
- [ ] Old save opens; purchase, restore and refund tried
- [ ] Servers stand 5x the expected load; alarms reach a person
- [ ] Known problems written, answers ready
- [ ] Way back known and tried: [live](#live), "Urgent repair"

## Done when

A stranger sees the page for 5 seconds and can say what they would do in the game.

---

<a id="levels"></a>

PAGE: levels

# Levels and teaching

## Teach by playing

Each new thing passes four steps: **safe** (meet it, cannot fail), **test** (use it once), **twist** (with something known), **exam** (under pressure). Then rest. Text is the last resort: a wall you can only pass by jumping teaches jumping.

- First minute: move, act, get a reward. Menus, story and settings can wait.
- One new idea at a time. If it needs a paragraph, it is two ideas.
- Help appears when the player is stuck for about 10 s, not before.
- Skipping the tutorial is always possible.

## Build

1. **Purpose**: one sentence. "The player learns that light keeps them away."
2. **Beats** on a line: calm, tension, peak, relief. Draw the curve before the map.
3. **Grey box** with final sizes. Measure in *player units*: jump height, dash length, seconds to cross.
4. **Play** it 10 times. Move walls while they are still boxes.
5. **Dress** it only now. Art may not change collisions.

## Guide the eye

- Light, contrast, motion and lines lead. The goal is visible early and reached late.
- A landmark in every region. If two places can be confused, change one.
- Danger has one look everywhere. So have things that can be climbed, opened or broken.
- Dead ends hold something, even if small.

## Difficulty

- Rises like a saw: up, then a step down after each peak.
- Make it harder with **new combinations** first, more enemies second, bigger numbers last.
- Restart in under 2 seconds, close to the failure.
- Offer help without shame: options, not an insult called "baby mode".

## Generated levels

Build from hand-made pieces with rules, not from noise. Fix the seed. Then check **by machine**: reachable, solvable, inside the length and difficulty range. Throw failures away. Make 1,000, look at 20 on one sheet, and look at the worst by number. Variety that nobody notices is wasted: change what the player *does*, not where the rocks are.

## Data

Levels are text files that a person and an agent can read and compare. A checker runs in the build: one start, exit reachable, no unknown names.

## Done when

A new player finishes the first level without any explanation, and you can say what each level teaches.

---

<a id="live"></a>

PAGE: live

# After release

## Measure little, and use it

Collect only what answers a question, with consent, without personal data:

| Question | Event |
|---|---|
| Does it start? | launch, first playable screen, seconds, device class |
| Do they understand it? | each tutorial step reached |
| Where do they stop? | last level or screen before leaving |
| Do they return? | day 1, 7, 30 |
| Is it stable? | sessions without a crash, share of frames over budget |

Compare with **your last version**, not with averages from the internet. Small numbers lie: below a few hundred players, watching five people tells you more.

Repair in this order: crashes, start, first minutes, middle, end. A better ending helps nobody who left in minute two.

## Listen

Sort feedback by *what happened to them*, count, and link to the build. Answer politely, briefly, without promises on dates. One loud person is not a trend. Ten quiet ones who left in the same place are.

## Urgent repair

1. Can it be switched off from the server? Do that first.
2. Otherwise go back to the last good version. Web and server: put the old one back. Phone shops do not let people downgrade: stop the rollout and send the old code under a **higher** number. Try first that it opens saves written by the newer version.
3. Smallest possible change from the **release tag**, not from the main branch.
4. All of [verify](#verify), then in steps, faster.
5. Say what happened, what is repaired and whether anything was lost. Give back what was lost.
6. Add the test that would have caught it.

Plan switches for risky features before release.

## Updates

- A fixed, slow rhythm you can keep beats a fast one you cannot.
- Each update: one thing for new players, one for old ones, repairs.
- Old saves open, always. Never take away what was earned or bought.
- Events come back; missing one is no punishment.
- Notes in the players' words: what changes for them.

## Look back

One hour after each release: plan against reality in hours, three things to keep, one to change. Lessons that hold for other games go through [evolve](#evolve).

## Ending well

Say so months ahead. Stop sales before service. Where possible leave a version that works offline, let people export their data, delete the rest. How you leave is remembered at the next launch.

---

<a id="memory"></a>

PAGE: memory

# Memory

Goal: know what is loaded, why, and when it leaves. Phones do not slow down when memory runs out; they kill the game.

## Budget

Set it before making art. Whole process, weakest device:

| Device | Aim below | Of that, textures |
|---|---|---|
| Handheld or phone with 1 GB | 250 MB | 100 MB |
| Phone with 3 to 4 GB, web on phones | 500 MB | 250 MB |
| Desktop, 8 GB | 2 GB | 1 GB |

These are starting points, not platform limits. Measure on the device, where the system decides.

## Where it goes

| Thing | Costs |
|---|---|
| Texture, uncompressed | width x height x 4, plus a third for mipmaps. 2048 x 2048 is 21 MB |
| Same, BC7 or ASTC 4x4 | a quarter of that |
| Sound, 16-bit stereo 44.1 kHz | 10 MB a minute. Stream music; keep only short effects decoded |
| Render target, 1080p | 8 MB each, 16 MB in HDR. MSAA multiplies it |
| Node | a few KB. 100,000 nodes are a design mistake |

`game-kit mem <dir> [limit]` adds up a folder and names the ten largest. Run it in CI.

## Lifetimes

Give everything exactly one:

| Lives as long as | Examples | Freed by |
|---|---|---|
| the game | font, UI atlas, player | never |
| the scene | level atlas, enemies, music | leaving the scene |
| the moment | bullets, sparks, text | `queue_free`, or a pool when there are many |

- **Ownership in Godot:** a `Node` must be freed (`queue_free`), and its children go with it. A `RefCounted`, including every `Resource`, goes when the last reference does. Two that refer to each other never go: use `weakref` for the way back.
- `remove_child` does **not** free. That is the usual orphan.
- `preload` ties an asset to the script for as long as the script lives. Large things: `load` on entry.
- Static variables, autoloads and lambdas held by signals keep things alive unseen.
- Rust: `Gd<T>` to a node does not own it; `Gd<Resource>` does. Use `Node::new_alloc()`, then `add_child` or `free`.

## Loading without a hitch

```gdscript
ResourceLoader.load_threaded_request(path)            # start early, behind a door or a cut
if ResourceLoader.load_threaded_get_status(path) == ResourceLoader.THREAD_LOAD_LOADED:
	next = ResourceLoader.load_threaded_get(path)      # only now, or it blocks
```

Between two large scenes free the old one **first**, wait two frames, then load. Otherwise both are in memory at once, and that peak is what kills phones. On the web without threads, loading still blocks: hide it behind a still picture.

## Pools

Plain nodes are fine up to roughly 100 births a second. Above that, or when the profiler shows it, pool. Keep the array, reuse the slot, set *every* field again on reuse. In Rust: `clear()` keeps capacity, so reuse one `Vec` per frame. For a few objects a pool only adds bugs.

## Find leaks

A leak is growth over **repeats**, not a large number. Enter and leave the same scene 45 times and compare round 5 with round 45. The first five only fill caches:

```bash
godot --headless --path examples/godot-builds -- --soak=40
```

It reads `Performance` monitors `OBJECT_NODE_COUNT`, `OBJECT_ORPHAN_NODE_COUNT`, `OBJECT_RESOURCE_COUNT`, `MEMORY_STATIC` and exits 1 on growth; `--leak` and `--leak-despawn` show it failing. Copy `_soak` from `main.gd`, and keep its two seconds of **play** per round: opening and closing a level misses everything that is lost while playing. It also fails when too little died. Headless has no GPU: read `RENDER_TEXTURE_MEM_USED` in a windowed run.

Then `Node.print_orphan_nodes()` for lost nodes, and the debugger's ObjectDB snapshots for the rest.

## When it is too much

In this order: unload what is off screen, halve textures nobody sees closely, compress (3D), stream mips (4.8, not in Compatibility), shorten sounds, then fewer variants. Lower the tier on small devices, see [builds](#builds).

## Done when

Peak memory is written down per scene and per device, the soak test runs in CI, and an hour of play ends where it began.

---

<a id="models3d"></a>

PAGE: models3d

# 3D assets

Goal: models that match the look table and stay in budget. The pipeline is a script; a scene that only one person can export is a risk.

## Budget, per object on screen

| | Phone | Desktop |
|---|---|---|
| Hero | 5 to 10k triangles | 30 to 80k |
| Others | 1 to 3k | 10 to 20k |
| Prop | 100 to 800 | 500 to 5k |
| Bones | up to 60 | up to 120 |
| Materials per object | 1 | 1 to 3 |

Triangles are rarely the limit. Materials, shadows and overlapping transparency are.

## Order

1. **Block** with cubes at true size, 1 unit = 1 metre. Test in the engine from the game camera.
2. **Shape**: silhouette first, bevel the edges that catch light.
3. **UV**: one density for all, for example 512 px per metre. Small stylised props can share one palette texture and need no unwrapping.
4. **Texture**: base colour without baked light, roughness with variation, normal map from the detailed model.
5. **Rig**: names by convention, at most 4 influences per vertex, test the extremes: squat, arms up, twist.
6. **Animate**: loops start and end on the same pose. Decide on root motion or in place once, for all.
7. **Export**: glTF binary (`.glb`), transforms applied, origin at the feet, Godot's front is -Z in code and +Z for imported models: check one before exporting fifty.

## Made by code

Blender runs without a window, so an agent can build, export and picture props:

```bash
blender --background --python make_props.py -- out/
```

Parameters in, `.glb` and a turntable picture out. Good for modular walls, rocks, furniture, plants, buildings. Poor for faces.

## In the engine

- Suffixes at import: `-col` adds collision, `-colonly` replaces the mesh by it, `-noimp` leaves it out.
- Collision from boxes and capsules. Triangle meshes only for static ground.
- LODs are generated at import; look at them. Make a simple shadow mesh for heavy objects.
- Modular kits: one grid (say 2 m), pivots at the corner, one shared material.

## Check

Look at a sheet with four sides, wireframe and textures off. Then by script: triangles, materials, missing UVs, flipped normals, scale other than 1, texture larger than its class. Fail the build, not the player.

## Done when

One command rebuilds the folder, the report is clean, and beside the hero model the new one does not look like a guest.

---

<a id="motion"></a>

PAGE: motion

# 6 Move

## Nothing appears, nothing vanishes

For each thing on screen answer: who does it and why, where it came from, what the pose and held tool are, what changes, where it goes. An empty answer means it is not finished.

| Thing | Arrives | Leaves |
|---|---|---|
| Person, animal | walks in from the edge or a door | walks out, goes indoors |
| Goods | carried or driven in, put down | picked up, eaten, driven off |
| Money | handed over | carried away, then counted |
| Building | foundation, frame, walls, roof | damaged, ruined, cleared |
| Plant | planted, grows by stages | cut, leaves a stump |

- The result comes **after** the action: the coin counts when the hand lets go, not on the click.
- Allowed to fade: interface marks attached to a person or thing. Also anything off screen.
- Slow device: fewer things, never missing steps.

To find gaps, search the code for every `push`, `spawn`, `remove`, `queue_free`, `visible =` and check each one against the table.

## Poses, not frames

How to draw them: [action](#action). How to time them: [animate](#animate).

Store a few key poses as data: time 0 to 1, hand and foot targets, lean, hip height. Solve elbows and knees with two-bone IK and ease between poses. One file of poses serves every outfit and body.

- Walk and run follow **distance travelled**, not time. Feet then never slide.
- Anticipate, act, follow through. A hit is about 80 ms of wind-up, 40 ms of contact, 200 ms of recovery.
- Offset each character's phase, so crowds do not march.
- Turning goes through a three-quarter view, not a mirror flip.

## Weight and impact

| Effect | Amount |
|---|---|
| Squash and stretch | 5 to 15%, volume kept |
| Hit stop | 40 to 90 ms |
| Screen shake | 2 to 8 px, dies in 0.25 s, can be switched off |
| Particles | from the contact point, along the force |
| Sound | on the contact frame, not the start |

## Depth

Sort by the **feet**, in one place, for everything: people, props, buildings. Something people walk *into* (a stall, a pen) is two pieces, back and front, with people between. Exceptions scattered through the code are where overlap bugs live.

## Camera

- One owner. Everything else sends requests.
- Look ahead in the direction of travel, up to about 12% of the screen width.
- Smooth independently of frame rate. Cut on teleport, never slide across the map.
- Move the camera in whole pixels for pixel art.

## Done when

You captured the **middle** of each action, not only its end, and a test steps the simulation and fails if anything appears or vanishes in view without a door, a vehicle or a hand near it.

---

<a id="network"></a>

PAGE: network

# Multiplayer and servers

First ask whether you need it. It roughly doubles the work, and an empty lobby is a dead game. Cheaper ways to be together: daily seeds, ghosts, shared scores, gifts, turns by message.

## Choose

| Game | Model | Note |
|---|---|---|
| Turns, cards, board | server keeps the state, clients send moves | easiest, allows long gaps |
| Slow shared world | server state, clients smooth it | 5 to 10 updates a second |
| Action, few players | server authority with prediction | 20 to 60 a second, the hardest |
| Fighting, 2 players | rollback | needs a deterministic core |
| Strategy, many units | lockstep: send only commands | deterministic on all machines |
| Co-op with friends | one player hosts | needs a relay; the host can cheat |

## Rules

1. **The client asks, the server decides.** "I want to buy 3", never "I now have 300".
2. Check every message: size, type, range, rate, ownership, order. Assume it was written by an attacker.
3. Secrets stay on the server. Do not send hidden cards or players behind walls.
4. Each action carries an id, and doing it twice has the effect of once. Networks repeat things.
5. Time is the server's. Clients' clocks lie.
6. Protocol version in the first message, with a kind answer for old clients: "please update".

## Smooth in spite of delay

- Others: draw them about two updates in the past (100 ms at 20 a second, 300 ms at 7), between two known states.
- Yourself: move at once, keep unconfirmed inputs, and when the server answers, start from its state and apply them again. Blend small errors, cut large ones.
- Hide delay with a wind-up animation or a sound, not with a spinner.

## Bandwidth

Send changes, only what is near, positions as 16-bit integers. Aim below 10 KB/s per player. JSON is fine for turns and wasteful for action.

## When it breaks

- Reconnect by itself: 1, 2, 4, 8 s with some randomness. The seat is kept for a minute or more.
- A bot takes over for who left. A server restart loses at most seconds.
- Test with 200 ms delay, 5% loss and a cable pulled out in the middle of a purchase.

## Server

Use a monotonic tick, one owner per room, state in memory and events in a database. Log who, what, when, without private content. Rehearse restoring the backup. Work out the monthly cost for 100 and for 10,000 players **before** building.

## People

Chat needs block, mute, report, a word filter and a person who reads reports. For children: ready-made phrases only. Names are chat too.

## Done when

Two real devices on different networks finish a session, one is unplugged and returns, and a modified client gains nothing.

---

<a id="render"></a>

PAGE: render

# 5 Render: fast, then beautiful

## Budget first

60 fps is 16.6 ms; plan for 12 on the weakest device. Find out **who** is late before changing anything:

- Halve the resolution. Much faster: pixels are the problem (fill, overdraw, shaders).
- Hide half the objects. Much faster: draw calls or scripts are.
- Neither: simulation, physics or loading.

## 2D: what 10,000 moving sprites cost

Measured with `examples/godot-one-draw`: Godot 4.8, Compatibility, Apple M-series laptop under other load, 960x540, vsync off, median of 3. Compare the rows; do not quote the values for your device.

| Way | Draw calls | Frame | Script |
|---|---|---|---|
| `Sprite2D`, a texture each | 8,773 | 26.4 ms | 3.4 ms |
| `Sprite2D`, shared atlas | 1 | 7.9 ms | 3.4 ms |
| `MultiMesh` filled by **GDScript** | 1 | 10.7 ms | 6.1 ms |
| `MultiMesh` filled by **Rust** | 1 | 4.4 ms | 0.2 ms |
| `MultiMesh` filled once, moved in the shader | 1 | 4.2 ms | 0.0 ms |

What follows:

1. **Share an atlas first.** It is most of the win, and Godot batches plain `Sprite2D` by itself.
2. A MultiMesh filled from GDScript is **slower** than nodes. Use it only with Rust or a shader.
3. Below about 1,000 sprites use nodes and stop.
4. Swaying grass, water, crowds, bobbing: put the motion in the vertex shader.

A batch breaks when the texture, material, blend mode or clip changes **between neighbours in draw order**. So: one atlas, one shared material, variation through `modulate` or instance data, not a new material per object.

## 3D

| Cost | Remedy |
|---|---|
| Many equal meshes | `MultiMesh`, one per area so culling still works |
| Many different meshes | merge static ones per area, share materials, automatic LOD on import |
| Hidden rooms | occlusion culling; `visibility_range_*` for small props |
| Shadows | one directional light, short distance, few casters |
| Static light | bake a `LightmapGI`; realtime GI is for desktop |
| Too many pixels | `scaling_3d` 0.7 to 0.8 with FSR on Forward+ |
| VRAM | VRAM compression, then mip streaming, see [godot-48](#godot-48) |

## Shaders

- Transparent layers over the whole screen are the usual phone killer. Count them: aim for 3 or fewer.
- Work in the vertex stage when the result is smooth. Avoid `discard` on phones.
- Reading the screen (`hint_screen_texture`) forces a copy. Do it once per frame.
- Compile before play: show each effect once behind the loading screen, or the first explosion stutters.

## Beautiful, for little

In order of value for cost:

1. **Values and palette.** Free. Fix these before any effect.
2. **Contact shadows**: a soft dark ellipse per object, in the atlas.
3. **One colour for the time of day**: multiply the world by it, not the UI.
4. **Light pools**: a small light texture sampled in the sprite shader, instead of real 2D lights.
5. **Depth haze**: far layers move toward the sky colour.
6. **Small life**: leaves, dust, birds, one moving thing in every part of the screen.
7. **Bloom, grain, vignette**: last, and hardly noticeable.

In 3D: tonemap with AgX or ACES, one warm key light against a cool sky, fog in the sky's colour, and roughness that varies. Uniform roughness is what looks like plastic.

## Settings that bite

- Frame-rate independent smoothing: `x = lerp(x, goal, 1.0 - exp(-k * delta))`, never `lerp(x, goal, 0.1)`.
- Phones: cap at 60, offer 30, and drop to it when nothing moves. Heat halves the speed after ten minutes.
- `MultiMesh` in 2D: set a huge custom rect once, or it vanishes when its origin leaves the screen.

## Done when

Frame time and draw calls are written down for the busiest scene on the weakest device, before and after.

---

<a id="review"></a>

PAGE: review

# 8 Review

Goal: judge the picture as a stranger would, and leave with at most three fixes.

## Capture

Fixed seed, fixed time, 960x540. Take: the busiest moment, the emptiest, the middle of an action, a dialog on the smallest screen. Combine them into one sheet.

## Numbers first

`game-kit audit shot.png`: weak contrast, nearly one colour, or too many colours are cheap to detect. Fix those before spending tokens on looking.

## Then score, 0 to 10 each

| | 3 | 7 | 10 |
|---|---|---|---|
| **Reads** | must search for the player | found in a second | found at 64 px |
| **Values** | all mid-grey | three clear layers | light leads the eye |
| **Colour** | many unrelated | one palette | accent only where it matters |
| **One hand** | mixed line, light, scale | small slips | could be one artist |
| **Depth** | flat, things float | shadows, overlap | air between layers |
| **Life** | frozen | main things move | every region breathes |
| **Truth** | things pop, float, clip | rare slips | each thing has a reason |

Rules for honest scoring:

- Describe what **is** in the image before judging it. If you cannot say where the light comes from, neither can the player.
- Each score names a place in the picture. "Nice colours" is not evidence.
- Score against the hero frame, not against the last attempt.
- Any 4 or lower blocks release, whatever the average.
- The author is a poor judge. Where possible use a fresh agent that sees only the picture and this page.

## Fix

Take the **lowest** score, make one change, capture again, compare. Stop when all are 7 or more, or when three rounds bring no gain. Then the idea is the problem, so return to [sketch](#sketch).

| Looks | Usually |
|---|---|
| Flat | values too close; darken the characters, lighten the back |
| Cheap | mixed line widths or scales; one light direction |
| Dirty | grey shadows; shift them to blue |
| Busy | detail everywhere; remove half from the background |
| Floating | no contact shadow, or anchor not at the feet |
| Blurry | scaled up, or half-pixel positions |
| Shimmering | scaled down without mipmaps |
| Dark rims | transparent pixels are black; fix the alpha border |

## Report

`Reads 8 · Values 5 (house and sky same grey) · ... -> fix 1, fix 2, fix 3`. One line, then the image.

---

<a id="rust-engines"></a>

PAGE: rust-engines

# Rust Game Rendering: wgpu 31 & Bevy 0.20

Crates (31 Dec 2026): `wgpu 31.0.1`, `bevy 0.20.1`, `glam 0.34.4`, `macroquad 0.4.16`, `rapier2d`/`rapier3d 0.36.1`, `kira 0.12.6`, `hecs 0.11.4`, `godot` (gdext) `0.5.6`.

## 1. Choose

| Stack | When | Cost |
|---|---|---|
| **Godot + Rust** | Editor for scene/UI/anim; Rust for sim/AI/netcode. | FFI glue, 2 runtimes, editor tree. |
| **Bevy** | Pure-Rust 2D/3D: ECS, renderer, assets, UI, audio. | Breaking upgrades, slow builds, code-first. |
| **wgpu direct** (`glam`/`hecs`/`rapier*`/`kira`) | Custom renderer (voxel, compute, stylized) or full GPU control. | Own window, batching, assets, UI. |
| **macroquad** | 2D jams/prototypes for desktop+WASM fast. | Immediate GL; weak 3D, no compute/mesh. |

## 2. wgpu 31 & 30 Breaking Changes

### v31.0.0 / v31.0.1
- `parking_lot` feature removed (`wgpu-sync` always uses it with `std`): drop `"parking_lot"`.
- `DeviceDescriptor`: add `default_queue` (`QueueDescriptor`).
- `TextureViewDescriptor`: add `swizzle` (`TextureComponentSwizzle::default()`; non-identity needs `TEXTURE_COMPONENT_SWIZZLE`).
- `TextureDescriptor`: add `texture_binding_view_dimension` (`None` infers; GLES/WebGL without `DownlevelFlags::ARBITRARY_BINDING_VIEW_DIMENSIONS` needs e.g. `TextureViewDimension::Cube`).
- `Queue::submit` -> `Option<SubmissionIndex>`: `Some(index)` -> `index` in `PollType::Wait`; WebGPU returns `None` (`Device::poll` -> `PollError::CantWait`).
- Metal alpha: `CompositeAlphaMode::PostMultiplied` -> `PreMultiplied` (else `UnsupportedAlphaMode`).
- Mapped buffers: `get_mapped_range` fails on `MapMode::Write` (incl. `mapped_at_creation: true` -> `get_mapped_range_mut`); `get_mapped_range_mut` fails on `MapMode::Read`. A live `BufferView`/`BufferViewMut` makes `Buffer::destroy`/`Device::destroy`/`Buffer::unmap` panic; do not hold one across `Device::poll`/`Queue::submit`/`Surface::configure` (can deadlock on device loss).
- Renames: `TextureFormat::is_srgb()` -> `has_srgb_suffix()`; `DepthStencilState::is_read_only` -> `is_depth_read_only`/`is_stencil_read_only`.
- Shaders: `f64`/`lf` needs `enable wgpu_f64;`; `@interpolate(linear)` needs `DownlevelFlags::LINEAR_INTERPOLATION`; `Device::create_shader_module` omits compiler logs -> `ShaderModule::get_compilation_info`.

### v30.0.0
- `SurfaceTexture::present()` -> `Queue::present(surface_texture)`.
- `VertexState` `buffers` is `&[Option<VertexBufferLayout>]` (`&vertex_buffer_layout` -> `Some(&vertex_buffer_layout)`).
- `SurfaceConfiguration` adds `color_space` (`SurfaceColorSpace::Auto`; HDR: `SurfaceCapabilities` `format_capabilities`, `Surface::display_hdr_info`).
- Integer I/O: `@location(1) index: i32` -> `@location(1) @interpolate(flat) index: i32` (GLSL: `flat in int index`).
- `dispatch`/`dispatch_indirect` -> `dispatch_workgroups`/`dispatch_workgroups_indirect`.
- `Buffer::get_mapped_range` -> `Result<_, MapRangeError>`; `buffer.slice(0..0)` ok; `BufferSlice::size()` -> `BufferAddress` (was `BufferSize`); `BufferBinding`/`BindingResource` use `TryFrom<BufferSlice>` (was `From<BufferSlice>`).
- `TextureUsages::TRANSIENT` -> `TextureUsages::TRANSIENT_ATTACHMENT`.

## 3. wgpu Fast-Path Rules

- **One instanced pipeline**: repeats of the **same mesh** (same pipeline and bind group) become 1 instanced `draw_indexed`; for sprites that mesh is one quad.
- **Sort draws**: pipeline -> bind group -> vertex/index buffer.
- **Storage buffer for instances**: pack transforms/UVs/tints by `instance_index` (fallback: instanced vertex buffer if `max_storage_buffers_in_vertex_stage == 0`).
- **`write_buffer` once/frame**: 1 contiguous slice/buffer/frame (v31 coalesces barriers).
- **`StagingBelt`**: stream uploads (`finish_and_recall_on_submit` + `discard_free_chunks`).
- **`RenderBundle`**: pre-record static passes (`RenderBundleEncoder`) to cut CPU encoding.
- **Depth prepass only if measured**: doubles vertex work; only for measured overdraw.
- **Premultiplied alpha**: RGB*A + `(One, OneMinusSrcAlpha)` (clean filtering, matches Metal `PreMultiplied`).
- **sRGB surface**: sRGB swapchain (`has_srgb_suffix()`), sRGB albedo, `Unorm` data maps, linear shading.
- **Timestamp queries**: profile GPU passes (`Features::TIMESTAMP_QUERY` + `QuerySet` + `resolve_query_set`).

## 4. Bevy 0.20: What Changed That Matters

- **Performance**: `#[component(summary_tick)]` adds column change ticks to skip unchanged columns (132x faster GPU mesh extraction; higher write cost). `despawn_all<F: QueryFilter>` speeds bulk despawns 1.30x-1.70x (`DespawnOnEnter`/`DespawnOnExit` auto). Solari: retained scene management, ReSTIR off by default (`SolariLighting::restir`), macOS/Metal (no denoiser), `dlss_wgpu` DLSS-RR 4.5.
- **2D Sprites & Materials**: Sprite backend unified on 3D infrastructure. Custom sprite shaders: `MaterialExtension2d` + `SpriteMaterial` + `SpriteMaterialPlugin`; helpers in `bevy_sprite_render::sprite_mesh::functions` (`sample_final_color`, `sample_sprite_texture`, `get_final_color`). `ExtendedMaterial2d` extends an existing 2D material (e.g. `ColorMaterial`) via `MaterialExtension2d`.
- **WESL Shaders (breaking)**: Custom Bevy Extended WGSL removed; uses WESL (`wgsl-analyzer`). Rename extended `.wgsl` -> `.wesl` (plain WGSL works). `#import bevy_pbr::forward_io::VertexOutput` -> `import bevy_pbr::render::forward_io::VertexOutput;`, `#import "shaders/util.wgsl"::hsv_to_rgb` -> `import super::util::hsv_to_rgb;`, `#ifdef VERTEX_COLORS` -> `@if(VERTEX_COLORS)`, `#{MATERIAL_BIND_GROUP}` -> `constants::MATERIAL_BIND_GROUP`.
- **Mesh Shaders**: Base pipeline-cache support (no web/`StandardMaterial`): `MeshPipelineDescriptor` -> `MeshPipeline` (optional task, mesh, fragment shaders) as `RenderPipeline`, drawn via `RenderContext::begin_tracked_render_pass` + `draw_mesh_tasks`.
- **Mipmaps & Compression**: `CompressedImageSaver` (`compressed_image_saver`) uses `ctt` for BCn (auto BC4/BC6H/BC7) or ASTC (`BEVY_COMPRESSED_IMAGE_SAVER_ASTC`: block size, e.g. `4x4`, `6x6`, `8x8`) + auto mip chains. Basis Universal (UASTC/WebGPU) -> `compressed_image_saver_universal`.
- **BSN & `Ready`**: Scene refs need `@` (`@scene_variable`, `@scene_function()`, `@SceneComponent`, `@{scene_expression}`). Drop `template_value`; enums need `Default`+`Clone` (no `VariantDefaults`/`FromTemplate`), all fields explicit. Lists use `--` (`()`/`,` deprecated); use `bsn_list! {}`. Bottom-up `Ready` (`On<Ready>`) fires after entity+descendants spawn.

## 5. Links

- https://github.com/gfx-rs/wgpu/blob/trunk/CHANGELOG.md
- https://bevy.org/news/bevy-0-20/

---

<a id="scenes"></a>

PAGE: scenes

# Backgrounds and places

Goal: a place with depth and mood that never hides the play.

![Six layers alone, then the whole scene by day, at dusk and at night](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/scenes.png)

## Layers, far to near

| Layer | Holds | Speed against camera | Haze | Detail |
|---|---|---|---|---|
| 0 Sky | gradient, sun or moon, clouds | 0 to 0.06 | | none |
| 1 Far | mountains, skyline | 0.12 | 60% | outline only |
| 2 Middle | woods, hills | 0.25 | 40% | shape only |
| 3 Near | houses, trees | 0.5 | 10 to 15% | shadow, line |
| 4 **Play** | ground, everything you touch | 1 | 0 | full |
| 5 Front | grass, branches at the edge | 1.6 | dark | silhouette |

![Walking past the layers at dusk](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/parallax.gif)

Haze: mix each colour toward the air colour by distance. This one step gives most of the depth. In Rust: `View` and `Light` in `kit/src/scene.rs` (`c` for haze and tint, `repeat` for endless rows, `ridge` for hills). In Godot: a `Parallax2D` per layer with `scroll_scale` and `repeat_size`.

## Compose

1. Decide where the eye goes, usually where the player goes. Put the strongest contrast **there**.
2. Three sizes: one large mass, a few medium, small accents. Empty space is part of it.
3. Horizon not in the middle. Low makes things grand; high shows the ground and suits play.
4. Lead with lines: path, fence, light, birds.
5. Frame the edge with the dark front layer, at most 15% of the height.
6. Groups of uneven number and spacing. A row of equal trees looks like a fence.

## Perspective

| View | Rule |
|---|---|
| Side | no vanishing point; depth only from layers and overlap |
| Three-quarter top | everything the same size; lower on screen is nearer; you see tops and fronts |
| Isometric | tiles 2:1, no shrinking |
| One vanishing point | corridors, streets, menus: all depth lines meet at the horizon |

Do not mix. A door drawn from the front in a top view is the usual mistake.

## Light is mood

Draw once, light many times. One small table per time: sky top, sky bottom, air colour, tint and its strength, sun, lamps on. **Every** layer reads it.

- Day: tint 5%, haze pale blue. Dusk: tint 25%, warm air, cool shadows. Night: tint 60% blue, never black. Tint **people** only a third as much and let them stand in lamp light, or they vanish.
- Night becomes beautiful through lamps: warm windows, a pool of light **on the ground**, a soft glow around.
- Weather is layers as well: rain in two depths, wet ground reflecting lights, clouds slowing the light.

## Make it live

Three slow things at different speeds are enough: clouds, leaves, smoke. Give each a phase by position. Someone lives here: laundry, a bicycle, a worn path.

## Reuse

Build from 10 to 20 pieces with variation by seed (colour, size, mirror). Repeating layers need a width well above the screen, and no striking object in them.

## Done when

In grey (`game-kit look`) the player is found in half a second, you can tell the time of day from a thumbnail, and scrolling shows no seam.

---

<a id="sketch"></a>

PAGE: sketch

# 2 Sketch

Goal: find the fun and the look cheaply. Throwing work away here is the point.

## Grey box, for fun

- Rectangles, one font, no art. Real speeds, real sizes, real input.
- Build the core loop only. Add a restart key and one slider per important number.
- Play it, or have a bot play it. Not fun after three rounds of tuning: change the verb, not the colours.

## Thumbnails, for look

1. Draw **6 small frames** (240x135) of the same moment, in code or as SVG, in **3 greys only**. Vary camera height, how much sky, where the player stands and how big.
2. Put them on one contact sheet. Pick by reading at a glance: where does the eye land first?
3. Colour the best two with different palettes. Pick one. Stop.

## Lock the look before mass production

Write these down; every asset must obey them:

| Choice | Example |
|---|---|
| Camera | side, top, three-quarter 30°, perspective 40° |
| Scale | character is 84 units tall, door 110, tree 130 |
| Light | from upper left, always |
| Line | 2.2 units, dark plum, never pure black |
| Palette | 5 base colours, 1 accent, 1 danger |
| Shape | round is friendly, sharp is dangerous |
| Detail | most on what the player uses, least on the background |

## Value plan

- Background light and low contrast, playground middle, characters darkest or most saturated. Squint, or shrink to 64 px: the player character must still be found.
- Keep the accent colour for things that can be touched or matter now.

## Hero frame

Make **one** finished screenshot at final quality before drawing the other hundred assets. It sets the bar, and exposes scale and palette mistakes while they are cheap. It is also the first golden image for [verify](#verify).

## Done when

The loop is fun in grey, the look table is filled, and the hero frame scores 7 or more in [review](#review).

---

<a id="sprites"></a>

PAGE: sprites

# Sprites

Goal: a character or thing that has every side, state and costume it needs, from one source.

![Skeleton, simple forms, finished character; five directions; six states of a plant; one body with four looks](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/sprites.png)

## Build a character

1. **Proportion** in heads. 2 to 3: cute and readable when small. 4 to 5: adventure. 7: realistic. Small on screen means big head and big hands.
2. **Joints** as dots: hip, chest, neck, shoulders, elbows, hands, knees, feet.
3. **Simple forms** around them: a bean for the body, a ball for the head, tubes for limbs.
4. **Outline test**: arms and tool must show in the silhouette. Move them away from the body.
5. **Look**: hair, clothes, one item that nobody else has. That item is how players recognise it.

## Directions

Bake five and mirror three: back, back-diagonal, side, front-diagonal, front. Side only for side-scrollers.

- Pose the body **in 3D** and turn it, then draw in 2D. One pose gives all directions, and nothing drifts between them. `kit/src/rig.rs` does this: `draw(pen, x, y, act, t, yaw, look)`.
- Sort the parts by depth **after** turning: the far arm goes behind the body, and in back views the face disappears by itself.
- Put eyes and cheeks on a ball and turn the ball.
- Mirrored characters swap hands. If the sword must stay in the right hand, bake all eight.
- Far limbs about 20% darker, otherwise the legs melt into one.

## States

Write the list first: each state the rules know has its own picture, and each neighbour pair looks different in **outline**, not only in colour. Example above: seed, sprout, young, bud, bloom, withered. Large changes get a moment between, see [motion](#motion).

## Sheets

| Rule | Why |
|---|---|
| Name `who_action_side_frame`: `hero_walk_side_03` | code finds it by name |
| Anchor at the feet, the **same** point in all frames | otherwise the figure trembles |
| Trim borders, keep the offset, 2 px gap | small sheet, no bleeding |
| One wobble seed for all frames of a character | otherwise lines boil |
| Loop: do not store the first frame twice | otherwise it stutters |

One character, 13 actions, 5 sides: 700 frames in one 2048 x 2000 sheet, 22 MB with mipmaps. For many costumes do not bake each: bake parts, or draw layers (body, clothes, hair) with the same frames.

```bash
cd kit && cargo run --release -- actions /tmp/hero
```

## Frames per action

Idle 6 to 8, walk 8 to 12, run 6 to 8, strike 6 to 12. More frames do not repair a weak pose, see [action](#action).

## Play in Godot

`AnimatedSprite2D` for few, a shader that picks the frame from `INSTANCE_CUSTOM` for crowds, see [render](#render). Pick the direction from the velocity, and change it only past about 5 degrees beyond the border, or it flickers.

## Done when

All sides stand on one contact sheet and look like one person, playing any action does not shift the feet, and each state is recognisable in black.

---

<a id="story"></a>

PAGE: story

# Story, world and words

Goal: meaning, without stopping the game.

## The smallest story that works

```
Someone   wants something   but something is in the way,
so they act (that is the gameplay), and it changes them or the place.
```

The player's verb must be the hero's verb. If the story says "peace" and the hands say "shoot", people believe the hands.

## Ways to tell, best first

1. **What the player does.**
2. **What the place shows**: a table set for two, one plate dusty.
3. **What characters do** when nobody speaks to them.
4. **Short lines during play.**
5. **Cutscenes.** Brief, can be skipped, never after a hard fight that may be repeated.
6. **Text to read.** Optional, always.

## World

Write one page: three rules of this world, what is scarce, who wants what, what happened just before. Then leave most of it out; show traces. Each name is easy to say in the languages you ship.

If you draw on a real culture, get details from people of it: clothing, food, work, gestures. Specific and correct beats exotic.

## Characters

One want, one fear, one habit, one way of speaking. Cover the names: can you tell who speaks? Shape and walk should say the same as the words.

## Lines

- At most 2 lines of about 40 characters at once. One thought per bubble.
- Start late, leave early. No greetings unless greeting matters.
- Say what the picture does not. Never describe what is visible.
- Read it aloud. If you stumble, rewrite it.
- Write 3 to 5 versions of anything heard often.

## Structure for choices

Real branches multiply cost. Use: **branch and rejoin**, **remember and mention later** (cheap and strong), and different **endings from sums** of earlier choices. A choice without any effect is noticed on the second play.

## Data

Texts in a table: key, speaker, text, note for translators. No sentences glued from pieces: grammar differs. See [access](#access). A checker finds missing keys, lines too long and dialogue that cannot be reached.

## Done when

A tester can say who they are, what they want and why, without having read a page.

---

<a id="strategy"></a>

PAGE: strategy

# Strategy: which game, how big, in what order

Goal: a plan that ends with a released game, and says early when to stop.

## One page

```
Player:      who, on what device, at what moment of the day
Promise:     the one sentence they would repeat to a friend
Why us:      what we can do that others cannot, or will not
Shape:       premium | free with ads | free with purchases | free, for learning
Size:        minutes per session, hours in total, screens, levels, characters
Capacity:    people or agents x weeks. Plan to use 60% of it
Strategy:    one row of the table below
Riskiest:    which gate, and its date
Will not:    three attractive things we leave out
Edge:        the one part that must be the best in its class. All else: good enough
Stop rule:   the number and date at which we stop or change course
```

## Pick a strategy, and only one

| Strategy | Fits when | The danger |
|---|---|---|
| **Small and sharp**: one mechanic, polished | first game, small team | too thin to be noticed |
| **Known genre, one twist** | players already search for it | compared with the leader |
| **Deep system, little content** | simulation, roguelike, strategy | slow to become fun |
| **World and story** | strong writer or artist | content costs grow without end |
| **Live game** | you can run servers for years | never finished; support is half the work |
| **Series on one engine** | several small games planned | reuse becomes the goal |

Default for a small team: small and sharp, or known genre with one twist.

## Gates

Each gate answers one question. No answer, no next stage. For 12 weeks that means: prototype 1, slice 3 to 4, alpha 7 to 8, beta 10 to 11.

| Gate | Question | Evidence | About |
|---|---|---|---|
| Prototype | Is the verb fun? | strangers restart unasked | 10% |
| Vertical slice | Can we make it *good*, and what does it cost? | 3 minutes at final quality, hours logged | 20% |
| Alpha | Is it whole? | start to end, rough art | 30% |
| Beta | Is it right? | no new features; fix, tune, optimise | 25% |
| Release | Is it safe? | [verify](#verify), way back tried | 15% |

The slice gives the only honest estimate: hours per level x levels, plus half again.

## Scope

- Must, should, could, will not. At least a third of the list belongs in the last two.
- Cut whole features, never the polish of all of them.
- Fixed date: cut scope. Never cut testing.
- Order by **risk times cost of finding out late**: fun, then technology, then content.
- Content multiplies: 10 characters x 8 actions x 3 directions is 240 animations. Work out the product before you agree to one more.

## Money, if any

- Decide before the prototype; it shapes the loop.
- Premium: price by the promise, not by the hours. A demo is the strongest advert.
- Purchases: sell looks, comfort and content. Never sell the way out of a pain you built.
- Ads: rewarded and chosen by the player; never in the middle of an action.
- Work out the break-even before you start: total cost / income per copy after shop fee, tax and refunds.

## Stop rule

Decide it while you are calm. "If fewer than 3 of 10 testers play a second round by the end of the prototype gate, we change the verb." What is already spent is not a reason to go on.

## Done when

The page is filled, one strategy is named, the riskiest gate has a date, and three attractive things are written under *will not*.

---

<a id="studio"></a>

PAGE: studio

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
4. **Judge** with numbers and [review](#review).
5. **Note** the decision, then commit. The main branch can always be played.

Daily: one playable build. Weekly: watch someone play. At each gate: cut something.

## Bugs

Report: steps, expected, seen, build, device, picture. Order: loses progress, crashes, blocks, annoys, looks wrong. A fixed bug leaves a test behind. Fix the first two kinds before any new work.

---

<a id="styles"></a>

PAGE: styles

# Choose a game art style

Goal: one style, chosen for this game and this team, written down as numbers before anything is drawn.

![Eighteen game screens, each in another style, numbered](https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/docs/styles/all.jpg)

A style is not a filter over a finished picture. It is **camera + resolution + palette + line + light + interface**, decided together.

## Choose

| Style | Gives | Costs | Engine settings that make it |
|---|---|---|---|
| 1 Pixel platformer | clear jumps, small team | every frame by hand or by code | 320x180, integer scale, nearest |
| 2 Top-down pixel RPG | large worlds from few tiles | many tiles and edges | tiles 16 px, y-sort, characters 16x16 to 16x24 |
| 3 Old handheld | charm, tiny files | colour cannot carry meaning | 160x144, 4 shades, 8 px grid |
| 4 Isometric | cities, tactics, overview | sorting, hidden places | 2:1 tiles, sort by x + y, no perspective |
| 5 Cosy outlined 2D | warmth, people | drawing and animation | one line width, one light side, atlas |
| 6 Glossy puzzle | pleasure in every touch | effects and polish | form **and** colour differ per piece, highlight, shadow |
| 7 Silhouette | mood with little detail | reading the danger | 4 to 6 fog layers, black front layer |
| 8 Neon vector | speed, hundreds of enemies | little character | black ground, additive lines, glow |
| 9 Versus fighter | strong poses | animation above all | large figures, side view, low horizon |
| 10 Text tiles | depth of rules | art sells it less | one font, 3 colours, colour = meaning |
| 11 Road by lines | speed, nostalgia | only roads | one strip per screen row, scaled sprites |
| 12 Early 3D maze | fast corridors | flat levels | one ray per column, sprites face the camera |
| 13 Voxel | players build | geometry | only faces that touch air, chunks of 16 |
| 14 Low-res 3D | fear, dream | comfort on long play | a third of the resolution, corners snap, dither, near fog |
| 15 Pixel people, 3D world | depth with sprite charm | two pipelines | nearest sprites, blur before and behind, warm lamps, cold night |
| 16 Cel shading | looks good for many years | outlines, clean forms | two tones, hard edge, dark back-face shell |
| 17 Realistic | immersion | the most money, ages fastest | PBR, reflections, few lamps, fog, tone mapping |
| 18 Toy 3D | friendly for all ages | roundness everywhere | big bevels, low roughness, saturated, rim light |

Ask in this order, and stop at the first "no":

1. Does the player see what they must decide on, at real size? Camera first.
2. Can this team make **all** of it? Make one enemy with all its states, time it, multiply.
3. Does it hold on the weakest target? See [render](#render).
4. Next to ten games of the genre, is it recognised at a glance?

Mixing is allowed on purpose (15), never by accident: a smooth icon in a pixel game is the most common mistake.

## Write it down

One page, `style.md`, in the project:

| | Example: 1 |
|---|---|
| Camera | side, no zoom |
| Canvas | 320x180, x3 to x12 |
| Tile, hero | 16 px, 12x16 px |
| Palette | 24 colours, named by job: ground, danger, reward |
| Line | dark edge on what moves, none on background |
| Light | from upper left, 3 tones |
| Motion | 12 fps, hold poses |
| Interface | same font and pixel size as the world |
| Never | blur, rotation of sprites, half pixels |

Then draw **one full screen with interface** and one object of each class. Everybody, person or agent, compares against that screen.

## Settings in Godot

- **Pixel:** window stretch `viewport`, scale mode `integer`, default texture filter Nearest, snap 2D transforms to pixel.
- **Low-res 3D:** `scaling_3d_mode` nearest with `scaling_3d_scale` 0.33. The interface stays sharp. Corners: round clip-space xy in the vertex shader.
- **Cel:** `light()` with `smoothstep` over a narrow range; the line is `next_pass` with `cull_front`, pushed out in clip space, so it is equally wide near and far. It needs **smooth** normals, or it tears at hard edges: store them in `CUSTOM0`.
- **Pixel people in 3D:** `Sprite3D`, fixed-Y billboard, alpha cut `discard` so that depth and shadow work. Depth of field needs Forward+ or Mobile.
- **Realistic:** needs Forward+ for SSR, SSAO and volumetric fog. Roughness that **varies** does more than any colour texture.

## See them run

```bash
cd kit && cargo run --release --example game_looks -- /tmp/looks
```

```bash
cd examples/godot-3d-scene && godot --path . --resolution 960x540 looks.tscn -- --look=cel
```

`--look=` voxel, retro, hd2d, cel, realistic, kart. Start `hd2d` and `realistic` with `--rendering-method forward_plus`.

To try 18 **surface** treatments (ink, paper, woodblock, chalk) on one drawing: `game-kit style in.png out/`. That is for icons, cards and cut-scenes. It does not replace the choice above.

## Done when

`style.md` has a number on every line, one real screen with interface exists, and somebody who has not seen it names the genre in three seconds.

---

<a id="think"></a>

PAGE: think

# How to think about games

Read this before proposing, judging or changing a design. The other pages say *how*; this one says *why*.

## A game is a feeling made by rules

Work backwards, the way the player meets it:

```
Feeling   what they should feel          "just escaped", "my garden, my order", "I outsmarted it"
  ^
Behaviour what they must do to feel it   take a risk late, arrange, notice a pattern
  ^
Rules     what makes them do that        shrinking light, limited space, tells before attacks
```

You can only edit the bottom line, and only the top line matters. State the feeling first. When a rule does not lead up to it, cut the rule.

## Questions that find the problem

| Ask | If the answer is weak |
|---|---|
| What did the player just **decide**? | they are watching, not playing: add a cost or a second option |
| What do they **expect** next, and are they right? | no expectation: show a goal. Always right: add a twist |
| What did they **learn** in this minute? | nothing: too easy or unclear. Fun fades when learning stops |
| Whose **fault** was the failure? | the game's: show the danger earlier |
| What would they tell a friend? | nothing: no moment is worth a story yet |
| What if this were **removed**? | nothing changes: remove it |

## Interest comes from

- **Tension between two good things.** Safe or fast, now or later, strong or flexible.
- **Rules that meet.** Fire burns grass, wind moves fire: two rules, many situations. Prefer one rule that touches five systems over five rules that touch nothing.
- **Rhythm.** Effort, relief, reward, quiet. Constant excitement is flat.
- **Mastery that shows.** The same first level should feel easy an hour later because the *player* is better.

## Players are not one person

Some want to win, some to explore, some to make things beautiful, some to be with others. Choose the one you serve first and one second. Serving all four serves none.

People say what they feel accurately and what to change badly. Take the complaint as true and the proposed remedy as a clue.

## Habits

1. **Smallest test of the largest doubt.** Do not build what you already know.
2. **Change one thing**, predict the effect in a number, then look.
3. **Double or halve.** Tuning by 10% teaches nothing. Overshoot, then come back.
4. **Subtract first.** Most weak designs have too much.
5. **Watch hands, not mouths.** Where do they pause, repeat, give up?
6. **Keep a graveyard.** Good ideas for another game go in one file, so they can be let go.
7. **Study, never copy.** Name the mechanic, the feeling it makes and the reason it works; then find your own way there.

## Respect

No tricks that work against the player: hidden odds, fake timers, guilt messages, punishment for leaving. If explaining the mechanic to the player would ruin it, do not ship it.

---

<a id="ui-audio"></a>

PAGE: ui-audio

# 7 Interface and sound

## Interface

- Design at 320x568 first, then 390x844, 844x390 and 1024x768. Dialogs scroll inside; they are never cut off.
- Touch targets are 44 pt or larger, even when the picture is smaller. Respect the safe area (`DisplayServer.get_display_safe_area`).
- One button style and one size per role, in a shared theme. Screens do not invent their own.
- The world is the interface: if a door can be tapped, do not add a "door" button.
- Actions in reach of the right thumb, status at the top, at most four permanent buttons.
- Show state on the thing itself: a ring that fills, a red number, a dimmed icon with the reason.
- Text contrast 4.5:1 or more. Never by colour alone.
- Real text in the longest language. Test accents and line breaks with the actual font.
- Gamepad: a visible focus, every control reachable, B never quits.
- Every press answers within 100 ms with movement and sound.

Check by machine: walk the visible controls and fail on any that is under 44 pt, outside the safe area, or overlaps another. Run it at each size above.

## Sound

**One owner** (an autoload). Scenes ask for sounds by name; they do not create players.

- Buses: Master, Music, Sfx, Ambient, Voice. Save volumes per bus.
- One music track at a time. Fade out 0.8 s, in 1.2 s. Asking for the current track does nothing.
- Pool about 12 players. Per sound: at most 2 at once, 60 ms apart. This prevents the ear-splitting stack when 30 coins drop.
- Vary pitch by 5% and volume by 2 dB on repeated sounds.
- Lower music to about 35% under speech.
- Pause on focus loss; stop scheduled sounds when leaving a scene.
- Loudness about -16 LUFS on phones, peaks under -1 dB. Mono for short effects.
- If you can see it happen, you should hear it. If you hear it, it should be on the contact frame.

Web: nothing plays before the first touch, and effects behave differently; see [web](#web).

## Done when

The size check passes at all four sizes, and the game is understandable with the sound off and pleasant with it on.

---

<a id="verify"></a>

PAGE: verify

# 9 Verify

Goal: proof, not belief. Run from cheap to costly and stop at the first failure.

| # | Check | How |
|---|---|---|
| 1 | Rules are right | `cargo test` on the simulation crate, no engine |
| 2 | Project loads | `godot --headless --path . --import`, then `--quit`; fail on `SCRIPT ERROR` or `ERROR` |
| 3 | Same picture | fixed-seed screenshot, `game-kit diff golden.png now.png 0.5` |
| 4 | Fast enough | benchmark scene, 150+ frames after a 30-frame warm-up, 3 runs, median |
| 5 | Survives | 10 minutes of a bot playing; memory and node count level off |
| 6 | Saves | old save opens in the new build; a killed write does not lose it |
| 7 | Real build | export, install, play the first minute on the weakest device |

## Traps

- **Godot can exit with 0 after a script error.** Search the output; do not trust the exit code.
- `--headless` draws nothing. Screenshots need a window: `--resolution 960x540 --audio-driver Dummy`.
- Wait for `RenderingServer.frame_post_draw` before reading the viewport.
- Turn vsync off when measuring, or every result is 16.6 ms.
- Compare A and B alternately, A B A B. A busy machine changes more than your patch does.
- Software renderers in CI (llvmpipe, SwiftShader) are fine for pictures and useless for speed.
- A golden image from another GPU differs slightly: allow 0.5%, and keep one per platform.
- Test the exported build. Missing files, case-sensitive names and stripped classes show up only there.

## Golden images

Update one only after looking at the new picture and saying why it changed. A golden updated to make a test pass is no test.

## Saves

Version number in the file, write to a temporary file then rename, keep the previous as `.bak`. Never delete a save that cannot be read; rename it.

## After release

Collect crash logs, frame time by device and load time, with consent and no personal data. Watch the first hour. Know the command that rolls back **before** you release.

## Report

```
Checked: 1 2 3 4 on <machine>, <engine version>
Numbers: frame 26.4 -> 7.9 ms, draw calls 8773 -> 1, picture diff 0.00%
Not checked: phone, 10-minute run
Risk: <one line>
```

---

<a id="web"></a>

PAGE: web

# Web export

Facts: WebGL 2 only, so the Compatibility renderer. No C#. Single-threaded is the default and the right choice: it needs no special headers and works in portals and on iPhone.

## First load is the whole game

Players leave after a few seconds, and the engine is most of the download.

| Step | Seen on one 2D game with a Rust core |
|---|---|
| Split assets out of the first pack, load per scene | 66 -> 11 MB first load |
| Own export template without 3D, XR and unused modules | engine 6.8 -> 4.4 MB (Brotli) |
| Fetch all first files in parallel, compile while streaming | first screen 17 -> 15 s on slow 4G, CPU slowed 4x |
| `wasm-opt -Oz` afterwards | under 1% smaller, 4 minutes more build: skip |

Order of work: split packs, compress with Brotli, slim the template, then tune.

- Serve `.wasm` as `application/wasm` with Brotli, hashed file names, cached for a year. Keep `index.html` uncached.
- Some hosts cap single files (often 25 MB). Check before choosing one.
- Preload in `<head>`: `fetch` every first file, **read the bodies**, and hand them to the engine. A response nobody reads stalls.
- Load a scene pack with `ProjectSettings.load_resource_pack`. Start it early and wait for it before entering.
- Slim template: `scons platform=web target=template_release disable_3d=yes optimize=size lto=full`, plus a build profile that removes unused classes. When a removed class is used later, the game breaks only on the web, so keep the list in the repo.

## Behaves differently

| Area | On the web |
|---|---|
| Sound | nothing before the first touch. Default "sample" playback has no bus effects or generated audio: set `playback_type` to stream for those players |
| Microphone, clipboard | need HTTPS |
| MSAA 2D | not available: override `msaa_2d.web = 0` |
| Text input on phones | accents and IME are unreliable: overlay a real HTML `<input>` |
| `HTTPRequest` | the browser already unzips: set `accept_gzip = false` or bodies break |
| WebSocket | custom headers are dropped: authenticate with a cookie or a short-lived ticket |
| `user://` | IndexedDB; the browser may delete it. Offer an account or an export |
| Vibration | Android only |
| Safe area | `viewport-fit=cover` and read `env(safe-area-inset-*)` |
| Hidden tab | the game stops. Use wall-clock time when it returns |
| Rust panic | ends the game, see [gdext](#gdext) |

## Check

- Throttle to 9 Mbit/s, 170 ms, CPU 4x. Measure to the first **playable** screen, not to the first pixel.
- Test one real iPhone and one cheap Android. Desktop Chrome in phone mode hides memory limits and Safari bugs.
- Headless Chrome renders in software: fine for load time, useless for fps.
- Search the console for `error`, then play through every scene once. Missing packs show up only there.

Docs: https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html
