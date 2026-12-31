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
