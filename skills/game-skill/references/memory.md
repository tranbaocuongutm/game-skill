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

In this order: unload what is off screen, halve textures nobody sees closely, compress (3D), stream mips (4.8, not in Compatibility), shorten sounds, then fewer variants. Lower the tier on small devices, see [builds](builds.md).

## Done when

Peak memory is written down per scene and per device, the soak test runs in CI, and an hour of play ends where it began.
