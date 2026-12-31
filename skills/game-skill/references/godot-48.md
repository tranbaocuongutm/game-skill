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
