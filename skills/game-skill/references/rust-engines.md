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
