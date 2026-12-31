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
- Writing safely: see [verify](verify.md). Autosave on events and when the app goes to the background; phones may give you no second chance.

## Randomness

Separate generators for world, loot and looks, all from one seed. Then a new particle effect cannot change what is in the chest.

## Done when

`cargo test` plays a full session with a bot in seconds, a balance change touches only `data/`, and old saves open.
