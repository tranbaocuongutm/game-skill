class_name Swarm extends Node2D
## Thousands of sprites from one atlas in one draw call. Later items cover earlier ones, so add them back to front.

const FLOATS := 16  # 2D transform 8, colour 4, custom data 4
const SHADER := "shader_type canvas_item;
uniform float clock = -1.0;  // 0 and up: the shader sways the sprites, the buffer never changes
void vertex() {
	if (clock >= 0.0) VERTEX.x += sin(clock * 2.0 + mod(float(INSTANCE_ID) * 2.4, TAU)) * 3.0 / (INSTANCE_CUSTOM.z * 0.3);
	UV = (INSTANCE_CUSTOM.xy + UV * INSTANCE_CUSTOM.zw) * TEXTURE_PIXEL_SIZE;
}"

var mesh := MultiMesh.new()
var _tex: Texture2D
var _buf := PackedFloat32Array()
var _n := 0


func _init(capacity: int, atlas: Texture2D) -> void:
	_tex = atlas
	var shader := Shader.new()
	shader.code = SHADER
	material = ShaderMaterial.new()
	material.shader = shader
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
	var corner := PackedVector2Array([Vector2.ZERO, Vector2.RIGHT, Vector2.ONE, Vector2.DOWN])
	var arr := []
	arr.resize(Mesh.ARRAY_MAX)
	arr[Mesh.ARRAY_VERTEX] = corner
	arr[Mesh.ARRAY_TEX_UV] = corner
	arr[Mesh.ARRAY_INDEX] = PackedInt32Array([0, 1, 2, 0, 2, 3])
	var quad := ArrayMesh.new()
	quad.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
	mesh.transform_format = MultiMesh.TRANSFORM_2D
	mesh.use_colors = true
	mesh.use_custom_data = true
	mesh.mesh = quad
	mesh.instance_count = capacity
	_buf.resize(capacity * FLOATS)


## The mesh is a unit quad, so the engine would cull it by its own tiny box: give it a huge one, once.
func _draw() -> void:
	RenderingServer.canvas_item_set_custom_rect(get_canvas_item(), true, Rect2(-1e6, -1e6, 2e6, 2e6))
	draw_multimesh(mesh, _tex)


func begin() -> void:
	_n = 0


## `s` is an atlas entry: [x, y, w, h, anchor x, anchor y]. `at` is where its anchor (the feet) stands.
func add(s: PackedFloat32Array, at: Vector2, k: float, tint := Color.WHITE) -> void:
	var o := _n * FLOATS
	if o >= _buf.size():
		return
	_n += 1
	_buf[o] = s[2] * k
	_buf[o + 3] = at.x - s[4] * k
	_buf[o + 5] = s[3] * k
	_buf[o + 7] = at.y - s[5] * k
	_buf[o + 8] = tint.r
	_buf[o + 9] = tint.g
	_buf[o + 10] = tint.b
	_buf[o + 11] = tint.a
	_buf[o + 12] = s[0]
	_buf[o + 13] = s[1]
	_buf[o + 14] = s[2]
	_buf[o + 15] = s[3]


func finish() -> void:
	mesh.buffer = _buf
	mesh.visible_instance_count = _n
