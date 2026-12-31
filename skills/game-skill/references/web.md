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
| Rust panic | ends the game, see [gdext](gdext.md) |

## Check

- Throttle to 9 Mbit/s, 170 ms, CPU 4x. Measure to the first **playable** screen, not to the first pixel.
- Test one real iPhone and one cheap Android. Desktop Chrome in phone mode hides memory limits and Safari bugs.
- Headless Chrome renders in software: fine for load time, useless for fps.
- Search the console for `error`, then play through every scene once. Missing packs show up only there.

Docs: https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html
