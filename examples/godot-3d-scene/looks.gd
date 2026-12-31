extends Node3D
## Six kinds of 3D game, one screen each, all from code.
## godot --path . looks.tscn -- --look=voxel|retro|hd2d|cel|realistic|kart --shot=/out.png

const PAINT := preload("res://toon.gdshader")
const W := 960
const H := 540

var look := "voxel"
var _ui: CanvasLayer
var _env := Environment.new()
var _cam := Camera3D.new()


func _ready() -> void:
	var opt := {}
	for a in OS.get_cmdline_user_args():
		var kv := a.split("=", true, 1)
		opt[kv[0]] = kv[1] if kv.size() > 1 else ""
	look = opt.get("--look", "voxel")
	var out: String = opt.get("--shot", "")
	if out and (DisplayServer.get_name() == "headless" or not out.is_absolute_path()):
		printerr("pictures need a window (no --headless) and an absolute path")
		get_tree().quit(1)
		return
	if not has_method("_" + look):
		printerr("no look called " + look)
		get_tree().quit(1)
		return
	var world := WorldEnvironment.new()
	_env.background_mode = Environment.BG_COLOR
	_env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	world.environment = _env
	add_child(world)
	add_child(_cam)
	_ui = CanvasLayer.new()
	add_child(_ui)
	call("_" + look)
	if out:
		for i in 12:
			await RenderingServer.frame_post_draw
		get_tree().quit(1 if get_viewport().get_texture().get_image().save_png(out) else 0)


func _view(from: Vector3, to: Vector3, fov: float) -> void:
	_cam.look_at_from_position(from, to)
	_cam.fov = fov


func _sun(deg: Vector3, color: Color, energy: float) -> DirectionalLight3D:
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = deg
	sun.light_color = color
	sun.light_energy = energy
	sun.shadow_enabled = true
	sun.shadow_blur = 0.6
	sun.directional_shadow_max_distance = 60.0
	add_child(sun)
	return sun


func _lamp(at: Vector3, color: Color, energy: float, size: float, shadow := false) -> void:
	var l := OmniLight3D.new()
	l.position = at
	l.light_color = color
	l.light_energy = energy
	l.omni_range = size
	l.shadow_enabled = shadow
	add_child(l)


func _air(sky: String, ambient: String, energy: float, fog := 0.0) -> void:
	_env.background_color = Color(sky)
	_env.ambient_light_color = Color(ambient)
	_env.ambient_light_energy = energy
	_env.fog_enabled = fog > 0.0
	_env.fog_light_color = Color(sky)
	_env.fog_density = fog


func _show(s: Shape, mat: Material) -> MeshInstance3D:
	var m := MeshInstance3D.new()
	m.mesh = s.mesh()
	m.material_override = mat
	add_child(m)
	return m


func _shader(code: String) -> ShaderMaterial:
	var m := ShaderMaterial.new()
	m.shader = Shader.new()
	m.shader.code = code
	return m


func _bar(x: float, y: float, w: float, h: float, c: String, slant := 0.0) -> void:
	var p := Polygon2D.new()
	p.polygon = [Vector2(x + slant, y), Vector2(x + w + slant, y), Vector2(x + w, y + h), Vector2(x, y + h)]
	p.color = Color(c)
	_ui.add_child(p)


func _word(x: float, y: float, text: String, size: int, c := "ffffff") -> void:
	var l := Label.new()
	l.text = text
	l.position = Vector2(x, y)
	l.add_theme_font_size_override("font_size", size)
	l.add_theme_color_override("font_color", Color(c))
	l.add_theme_color_override("font_outline_color", Color("1b1626"))
	l.add_theme_constant_override("outline_size", size / 4)
	_ui.add_child(l)


## Stands on its own floor: y = 0 is the underside.
func _box(s: Shape, size: Vector3, c: Color, bevel := 0.04) -> void:
	var before := s.at
	s.at = before * _at(Vector3(0, size.y / 2.0, 0))
	s.box(size, c, bevel)
	s.at = before


func _ball(s: Shape, r: float, c: Color, squash := 1.0, sides := 14) -> void:
	s.ball(Vector3(r, r * squash, r), c, 0.0, maxi(5, sides / 2), sides)


func _at(p: Vector3, turn := 0.0) -> Transform3D:
	return Transform3D(Basis(Vector3.UP, turn), p)


# ------------------------------------------------------------------ voxel: one unit, everything on the grid

func _voxel() -> void:
	_air("9fd3f2", "b9d2f5", 0.62, 0.006)
	_sun(Vector3(-48, -38, 0), Color("fff0cf"), 0.72)
	var hills := FastNoiseLite.new()
	hills.seed = 7
	hills.frequency = 0.045
	var top := {}
	for x in range(-26, 27):
		for z in range(-40, 14):
			top[Vector2i(x, z)] = int(roundf(hills.get_noise_2d(x, z) * 9.0 + maxf(0.0, -z - 14) * 0.32))
	for x in range(-6, 3):
		for z in range(-7, 0):
			top[Vector2i(x, z)] = 1
	var cells := {}
	for k: Vector2i in top:
		var h: int = top[k]
		for y in range(h - 5, h + 1):
			cells[Vector3i(k.x, y, k.y)] = ("6cb045" if h > -3 else "e6d59a") if y == h else ("8a5f3f" if y > h - 3 else "85858d")
	var put := func(x: int, y: int, z: int, c: String) -> void: cells[Vector3i(x, y, z)] = c
	for x in range(-5, 2):
		for z in range(-6, -1):
			for y in range(2, 6):
				if x in [-5, 1] or z in [-6, -2]:
					put.call(x, y, z, "6b4a30" if (x in [-5, 1] and z in [-6, -2]) else ("bfe6f2" if y == 4 and (x in [-3, -1] or z == -4) else "b98a56"))
	for i in 4:
		for x in range(-6, 3):
			put.call(x, 6 + i, -7 + i, "9a4038")
			put.call(x, 6 + i, -1 - i, "b04a3c")
	for y in [2, 3]:
		cells.erase(Vector3i(-2, y, -2))
	for t: Array in [[7, -6, 5], [10, -14, 6], [-11, -10, 6], [-15, -3, 5], [14, -4, 4], [4, -19, 6], [-6, -22, 5], [18, -18, 5]]:
		var g: int = top[Vector2i(t[0], t[1])]
		for y in t[2]:
			put.call(t[0], g + 1 + y, t[1], "6b4a30")
		for x in range(-2, 3):
			for z in range(-2, 3):
				for y in range(-1, 3):
					if absi(x) + absi(z) + maxi(y, 0) * 2 < 5 and Vector3i(x, y, z) != Vector3i(0, -1, 0):
						put.call(t[0] + x, g + t[2] + y, t[1] + z, "3f8a3a" if (x + y + z) % 2 else "4a9942")
	var s := Shape.new("voxel")
	var water := Shape.new("water")
	water.rough = 0.0
	for k: Vector2i in top:
		if top[k] < -2:
			water.at = _at(Vector3(k.x, -2.15, k.y))
			water.quad(Vector3(-0.5, 0, 0.5), Vector3(-0.5, 0, -0.5), Vector3(0.5, 0, -0.5), Vector3(0.5, 0, 0.5), Color("4aa3dc"))
	# only faces that touch air are made: that is the whole trick of voxel worlds
	var dirs := [Vector3i.UP, Vector3i.DOWN, Vector3i.LEFT, Vector3i.RIGHT, Vector3i.FORWARD, Vector3i.BACK]
	var half := Shape.new("half")
	half.rough = 0.0
	for k: Vector3i in cells:
		var c := Color(cells[k])
		for d: Vector3i in dirs:
			if cells.has(k + d):
				continue
			var n := Vector3(d)
			var u := (Vector3.RIGHT if absi(d.y) == 1 else Vector3.UP.cross(n)) * 0.5
			var v := n.cross(u)
			var m := Vector3(k) + n * 0.5
			# sixteen small squares per face stand in for a painted tile
			for i in 4:
				for j in 4:
					var a := m + u * (i * 0.5 - 1.0) + v * (j * 0.5 - 1.0)
					var tone := c if d.y == 1 or cells[k] != "6cb045" or j > 2 else Color("8a5f3f")
					if d.y == 0 and cells[k] == "6cb045" and absf((v * 1.0).y) > 0.1:
						tone = c if (a + v * 0.25).y > m.y + 0.18 else Color("8a5f3f")
					var r := float(hash(Vector3i(roundi(a.x * 8), roundi(a.y * 8), roundi(a.z * 8))) % 100) / 100.0
					tone = tone.darkened(r * 0.16)
					half.quad(a, a + v * 0.5, a + v * 0.5 + u * 0.5, a + u * 0.5, tone)
	_show(half, _plain())
	_show(water, _plain())
	_view(Vector3(6.5, 6.4, 11.5), Vector3(-1.4, 2.6, -5), 62)
	var hand := Shape.new("hand")
	hand.at = _cam.transform * Transform3D(Basis.from_euler(Vector3(0.42, -0.5, 0.16)), Vector3(0.86, -0.74, -1.25))
	_box(hand, Vector3(0.2, 0.2, 0.7), Color("b98058"), 0.0)
	hand.at = hand.at * Transform3D(Basis.from_euler(Vector3(-0.9, 0, 0.2)), Vector3(0, 0.12, -0.36))
	_box(hand, Vector3(0.05, 0.62, 0.05), Color("7a5230"), 0.0)
	hand.at = hand.at * _at(Vector3(0, 0.56, 0.0))
	_box(hand, Vector3(0.07, 0.1, 0.5), Color("9fb3c4"), 0.0)
	_show(hand, _plain())
	for i in 9:
		_bar(W / 2.0 - 225 + i * 50, H - 60, 46, 46, "ffffff" if i == 0 else "2a2a34cc")
		_bar(W / 2.0 - 221 + i * 50, H - 56, 38, 38, "8a8a94")
		if i < 6:
			_bar(W / 2.0 - 212 + i * 50, H - 47, 20, 20, ["9fb3c4", "8a5f3f", "6cb045", "b98a56", "85858d", "9a4038"][i])
	for i in 10:
		_bar(W / 2.0 - 223 + i * 20, H - 80, 15, 13, "e8413a" if i < 8 else "3a2a34")
		_bar(W / 2.0 + 25 + i * 20, H - 80, 15, 13, "d9934a" if i > 2 else "3a2a34")
	_bar(W / 2.0 - 10, H / 2.0 - 1, 20, 2, "ffffff")
	_bar(W / 2.0 - 1, H / 2.0 - 10, 2, 20, "ffffff")


func _plain() -> ShaderMaterial:
	return _shader("""shader_type spatial;
vec3 lin(vec3 c) { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }
void fragment() { ALBEDO = OUTPUT_IS_SRGB ? COLOR.rgb : lin(COLOR.rgb); ROUGHNESS = 1.0; SPECULAR = 0.0; }""")


# ------------------------------------------------------------------ retro: few pixels, trembling corners, thick fog

func _retro() -> void:
	# drawn small and blown up without smoothing
	get_viewport().scaling_3d_mode = Viewport.SCALING_3D_MODE_NEAREST
	get_viewport().scaling_3d_scale = 0.3334
	_air("0b0f14", "6a7f92", 0.75, 0.0)
	var mat := _shader("""shader_type spatial;
render_mode specular_disabled;
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5); }
varying vec3 at;
void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec4 v = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	v.xy = floor(v.xy / v.w * vec2(160.0, 90.0)) / vec2(160.0, 90.0) * v.w;
	POSITION = v;
}
void fragment() {
	vec3 n = abs(normalize(cross(dFdx(at), dFdy(at))));
	vec2 uv = n.y > 0.6 ? at.xz : (n.x > 0.6 ? at.zy : at.xy);
	vec2 cell = floor(uv * 14.0);
	vec3 c = COLOR.rgb * (0.66 + 0.5 * hash(cell)) * (0.8 + 0.3 * hash(floor(uv * 3.0)));
	float fog = clamp((length(VERTEX) - 2.5) / 12.5, 0.0, 1.0);
	ivec2 p = ivec2(FRAGCOORD.xy) % 4;
	int b[16] = int[](0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5);
	float d = (float(b[p.y * 4 + p.x]) / 16.0 - 0.5) / 14.0;
	ALBEDO = floor((c + d) * 22.0) / 22.0 * (1.0 - fog);
	EMISSION = vec3(0.035, 0.05, 0.06) * fog;
	ROUGHNESS = 1.0;
}""")
	var s := Shape.new("retro")
	s.rough = 0.0
	for z in range(-14, 3):
		for x in range(-2, 2):
			s.at = _at(Vector3(x + 0.5, 0, z))
			s.quad(Vector3(-0.5, 0, 0.5), Vector3(-0.5, 0, -0.5), Vector3(0.5, 0, -0.5), Vector3(0.5, 0, 0.5), Color("6a6258") if (x + z) % 2 else Color("565048"))
			s.quad(Vector3(-0.5, 2.9, -0.5), Vector3(-0.5, 2.9, 0.5), Vector3(0.5, 2.9, 0.5), Vector3(0.5, 2.9, -0.5), Color("4a4a44"))
		for side: float in [-1.0, 1.0]:
			for y in 3:
				s.at = _at(Vector3(side * 2.05, y * 0.97, z))
				_box(s, Vector3(0.1, 0.96, 0.98), Color("56705f") if y == 0 else Color("a39c7e"), 0.0)
			s.at = _at(Vector3(side * 1.98, 0.95, z))
			_box(s, Vector3(0.1, 0.08, 1.0), Color("4a3a2c"), 0.0)
	for d: Array in [[-1.96, -2.4], [1.96, -4.6], [-1.96, -7.4]]:
		s.at = _at(Vector3(d[0], 0, d[1]))
		_box(s, Vector3(0.12, 2.2, 1.12), Color("3d2c22"), 0.0)
		_box(s, Vector3(0.2, 2.08, 0.94), Color("7a4a34"), 0.0)
		s.at = _at(Vector3(d[0] * 0.94, 1.0, d[1] + 0.34))
		_box(s, Vector3(0.1, 0.09, 0.09), Color("d9b04a"), 0.0)
	# someone stands at the far end, and should not
	s.at = _at(Vector3(-0.3, 0, -7.2), 0.2)
	for x: float in [-0.12, 0.12]:
		s.at = _at(Vector3(-0.3 + x, 0, -7.2))
		_box(s, Vector3(0.16, 0.9, 0.18), Color("5a5266"), 0.0)
	s.at = _at(Vector3(-0.3, 0.88, -7.2))
	_box(s, Vector3(0.5, 0.72, 0.28), Color("c9c4b4"), 0.0)
	for x: float in [-0.34, 0.34]:
		s.at = _at(Vector3(-0.3 + x, 0.55, -7.16))
		_box(s, Vector3(0.13, 1.0, 0.16), Color("b9b0a0"), 0.0)
	s.at = Transform3D(Basis(Vector3.BACK, 0.34), Vector3(-0.27, 1.62, -7.2))
	_box(s, Vector3(0.3, 0.36, 0.3), Color("d8c8ac"), 0.0)
	s.at = _at(Vector3(1.35, 0, -1.7), 0.5)
	_box(s, Vector3(0.62, 0.62, 0.5), Color("8a6a44"), 0.0)
	s.at = _at(Vector3(1.3, 0.62, -1.75), 0.2)
	_box(s, Vector3(0.36, 0.3, 0.3), Color("a3824f"), 0.0)
	s.at = _at(Vector3(-0.7, 0, -3.1), 0.7)
	_box(s, Vector3(0.5, 0.05, 0.36), Color("c9b98a"), 0.0)
	_show(s, mat)
	var torch := SpotLight3D.new()
	torch.light_color = Color("ffe6b8")
	torch.light_energy = 11.0
	torch.spot_range = 13
	torch.spot_angle = 33
	torch.spot_attenuation = 0.7
	torch.shadow_enabled = true
	add_child(torch)
	_lamp(Vector3(1.2, 2.5, -5.0), Color("c9402f"), 2.2, 3.6)
	_view(Vector3(0.5, 1.5, 1.6), Vector3(-0.25, 1.15, -6), 62)
	torch.transform = _cam.transform.translated_local(Vector3(0.2, -0.15, 0))
	_bar(40, H - 58, 180, 20, "0b0f14aa")
	_bar(43, H - 55, 92, 14, "9a2f28")
	_word(40, H - 98, "It is still following you.", 22, "d9d2b8")


# ------------------------------------------------------------------ hd2d: pixel people in a deep, lit world

const FOLK := ["....kkkk....", "...krrrrk...", "..krrrrrrk..", "..kRRRRRRk..", "..kssksksk..", "..kssksksk..", "...kssssk...", ".kkyyyyyykk.", "k.kbbbbbbk.k", "kskbbbbbbksk", ".kkBbbbbBkk.", "..kBBBBBBk..", "..kpppkppk..", "..kppkkppk..", ".kwwwk.kwwk.", ".kkkk...kkk."]


func _folk(at: Vector3, hat: String, coat: String, flip := false) -> void:
	var pal := {"k": "241b33", "r": hat, "R": Color(hat).darkened(0.25).to_html(false), "s": "f6c79a", "y": "ffd257", "b": coat, "B": Color(coat).darkened(0.25).to_html(false), "p": "5b4a78", "w": "8d5233"}
	var img := Image.create(12, 16, false, Image.FORMAT_RGBA8)
	for y in 16:
		for x in 12:
			var c: String = FOLK[y][x]
			if pal.has(c):
				img.set_pixel(x, y, Color(pal[c]))
	var s := Sprite3D.new()
	s.texture = ImageTexture.create_from_image(img)
	s.pixel_size = 0.085
	s.position = at + Vector3(0, 0.67, 0)
	s.billboard = BaseMaterial3D.BILLBOARD_FIXED_Y
	s.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
	s.alpha_cut = SpriteBase3D.ALPHA_CUT_DISCARD
	s.shaded = true
	s.flip_h = flip
	s.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON
	add_child(s)


func _hd2d() -> void:
	_air("1b2348", "5a6ab0", 0.62, 0.012)
	_env.glow_enabled = true
	_env.glow_intensity = 0.7
	_env.glow_bloom = 0.12
	_sun(Vector3(-46, 42, 0), Color("9fb4ff"), 0.36)
	# surfaces carry the same pixel size as the people
	var mat := _shader("""shader_type spatial;
varying vec3 at;
vec3 lin(vec3 c) { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5); }
void vertex() { at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() {
	vec3 n = abs(normalize(cross(dFdx(at), dFdy(at))));
	vec2 uv = n.y > 0.6 ? at.xz : (n.x > n.z ? at.zy : at.xy);
	vec2 cell = floor(uv / 0.085);
	float r = hash(cell);
	vec3 c = COLOR.rgb * (r > 0.86 ? 1.22 : (r < 0.16 ? 0.76 : 1.0));
	vec2 brick = vec2(cell.x + mod(floor(cell.y / 5.0), 2.0) * 5.0, cell.y);
	if (mod(brick.x, 10.0) < 1.0 || mod(brick.y, 5.0) < 1.0) { c *= 0.68; }
	ALBEDO = OUTPUT_IS_SRGB ? c : lin(c);
	ROUGHNESS = 1.0; SPECULAR = 0.0;
}""")
	var s := Shape.new("town")
	s.rough = 0.0
	s.at = _at(Vector3(0, -0.5, 0))
	_box(s, Vector3(26, 0.5, 20), Color("6a6f8a"), 0.0)
	s.at = _at(Vector3(0, -1.6, 7.6))
	_box(s, Vector3(26, 1.2, 5), Color("4f5a78"), 0.0)
	var glass := Shape.new("glass")
	glass.rough = 0.0
	for h: Array in [[-6.4, -3.4, 4.2, 3.4, "b98f78", "7a3f4a"], [-1.2, -4.6, 4.6, 4.4, "a8958a", "4a5a86"], [4.6, -3.8, 4.4, 3.2, "c2a284", "8a4a3c"], [9.4, -2.4, 3.8, 3.8, "9a8a96", "5a4a7a"], [-10.8, -1.6, 3.6, 3.6, "a48c7a", "4a6a6a"]]:
		var at := Vector3(h[0], 0, h[1])
		s.at = _at(at)
		_box(s, Vector3(h[2], h[3], 3.0), Color(h[4]), 0.0)
		for i in 7:
			var k := i / 6.0
			s.at = _at(at + Vector3(0, h[3] + i * 0.26, 0))
			_box(s, Vector3(h[2] + 0.5, 0.28, 3.7 * (1.0 - k) + 0.34), Color(h[5]).lightened(k * 0.12), 0.0)
		s.at = _at(at + Vector3(0, 0, 1.52))
		_box(s, Vector3(0.95, 1.7, 0.1), Color("4a2f2a"), 0.0)
		for x: float in [-1.45, 1.45]:
			for y: float in [0.95, 2.5]:
				if y + 0.8 < h[3]:
					s.at = _at(at + Vector3(x, y - 0.08, 1.5))
					_box(s, Vector3(0.95, 0.95, 0.14), Color("4a2f2a"), 0.0)
					glass.at = _at(at + Vector3(x, y, 1.6))
					_box(glass, Vector3(0.7, 0.7, 0.05), Color("ffd98a"), 0.0)
	# well, stalls, crates, lamp posts
	s.at = _at(Vector3(0.6, 0, 0.4))
	s.lathe([Vector2(1.15, 0), Vector2(1.15, 0.7), Vector2(0.8, 0.7), Vector2(0.8, 0.3)], 10, Color("8a90a8"))
	for x: float in [-0.9, 0.9]:
		s.at = _at(Vector3(0.6 + x, 0.6, 0.4))
		_box(s, Vector3(0.16, 1.6, 0.16), Color("6a4632"), 0.0)
	s.at = _at(Vector3(0.6, 2.1, 0.4))
	_box(s, Vector3(2.5, 0.2, 1.3), Color("9a4038"), 0.0)
	_box(s, Vector3(2.1, 0.42, 0.7), Color("b04a3c"), 0.0)
	for c: Vector3 in [Vector3(-5.2, 0, 0.6), Vector3(-4.4, 0, 0.9), Vector3(-4.9, 0.72, 0.7), Vector3(6.6, 0, 0.8), Vector3(7.4, 0, 0.4)]:
		s.at = _at(c, c.x)
		_box(s, Vector3(0.72, 0.7, 0.72), Color("a06f42"), 0.0)
	for p: Vector3 in [Vector3(-3.1, 0, 2.0), Vector3(4.2, 0, 2.2)]:
		s.at = _at(p)
		_box(s, Vector3(0.4, 0.2, 0.4), Color("3a3f58"), 0.0)
		_box(s, Vector3(0.14, 2.6, 0.14), Color("3a3f58"), 0.0)
		glass.at = _at(p + Vector3(0, 2.55, 0))
		_box(glass, Vector3(0.36, 0.46, 0.36), Color("ffd98a"), 0.0)
		s.at = _at(p + Vector3(0, 3.0, 0))
		_box(s, Vector3(0.5, 0.12, 0.5), Color("3a3f58"), 0.0)
		_lamp(p + Vector3(0, 2.4, 0.35), Color("ffb35a"), 2.6, 6.5, true)
	for x: float in [-6.4, -1.2, 4.6]:
		_lamp(Vector3(x, 1.6, -1.3), Color("ffae5a"), 0.9, 3.4)
	_show(s, mat)
	var lit := StandardMaterial3D.new()
	lit.albedo_color = Color("ffd98a")
	lit.emission_enabled = true
	lit.emission = Color("ffc060")
	lit.emission_energy_multiplier = 1.6
	_show(glass, lit).cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_folk(Vector3(-1.75, 0, 0.9), "e2502f", "3f86c9")
	_folk(Vector3(-3.0, 0, 0.4), "f2c14e", "3fa37a")
	_folk(Vector3(2.7, 0, 1.4), "e9e2d6", "8a5fb8", true)
	_folk(Vector3(5.5, 0, 0.9), "5a9ad0", "c9643f", true)
	_folk(Vector3(-6.4, 0, -1.2), "8a5a3c", "d9c9a8")
	_view(Vector3(0.2, 5.4, 12.8), Vector3(0.0, 0.95, -0.6), 32)
	var lens := CameraAttributesPractical.new()
	lens.dof_blur_far_enabled = true
	lens.dof_blur_far_distance = 13.6
	lens.dof_blur_far_transition = 5.0
	lens.dof_blur_near_enabled = true
	lens.dof_blur_near_distance = 9.6
	lens.dof_blur_near_transition = 3.0
	lens.dof_blur_amount = 0.09
	_cam.attributes = lens
	_bar(120, 420, 720, 104, "f3e2c0")
	_bar(124, 424, 712, 96, "1f2444")
	_word(146, 428, "Lamplighter", 20, "ffd257")
	_word(146, 456, "Every light in this street has a name.\nAsk me again when the last one is lit.", 17)


# ------------------------------------------------------------------ cel: flat colour, one hard shadow, a drawn line

func _cel() -> void:
	_air("8fd3f0", "ffffff", 0.0, 0.0)
	_sun(Vector3(-40, -42, 0), Color.WHITE, 1.0)
	var mat := _shader("""shader_type spatial;
render_mode specular_disabled, ambient_light_disabled;
vec3 lin(vec3 c) { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }
void fragment() { ALBEDO = OUTPUT_IS_SRGB ? COLOR.rgb : lin(COLOR.rgb); ROUGHNESS = 1.0; EMISSION = ALBEDO * vec3(0.56, 0.6, 0.82); }
void light() { DIFFUSE_LIGHT += vec3(0.44, 0.4, 0.2) * smoothstep(0.18, 0.22, dot(NORMAL, LIGHT) * ATTENUATION); }""")
	# the line: the same body again, a little larger, inside out and dark
	mat.next_pass = _shader("""shader_type spatial;
render_mode unshaded, cull_front, shadows_disabled;
void vertex() {
	vec4 v = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	vec3 n = normalize(mat3(MODELVIEW_MATRIX) * CUSTOM0.xyz);
	v.xy += normalize(n.xy + vec2(0.0001)) * vec2(9.0 / 16.0, 1.0) * 0.0078 * min(v.w, 14.0);
	POSITION = v;
}
void fragment() { ALBEDO = vec3(0.09, 0.06, 0.13); }""")
	var flat := _plain_unlit()
	var ground := Shape.new("ground")
	ground.rough = 0.0
	ground.at = _at(Vector3(0, -3.0, 0))
	ground.lathe([Vector2(4.0, 0), Vector2(6.4, 1.6), Vector2(7.4, 2.4), Vector2(7.6, 2.9), Vector2(7.2, 3.0)], 26, Color("c79a6a"))
	ground.at = _at(Vector3(0, -0.12, 0))
	ground.lathe([Vector2(7.7, 0), Vector2(7.7, 0.1), Vector2(7.2, 0.14)], 26, Color("7ccf5a"))
	_show(_smooth(ground), mat)
	var clouds := Shape.new("clouds")
	clouds.rough = 0.0
	for c: Array in [[-13, 3.2, -22, 3.0], [-9.6, 2.4, -22, 2.2], [-16, 2.2, -22, 2.2], [12, 5.6, -24, 3.2], [15.5, 4.8, -24, 2.4], [8.6, 4.8, -24, 2.2], [2, -5, -20, 3.4], [6, -5.6, -20, 2.6], [-3, -6, -20, 3.0]]:
		clouds.at = _at(Vector3(c[0], c[1], c[2]))
		_ball(clouds, c[3], Color("ffffff"), 0.62, 16)
	_show(clouds, flat)
	var s := Shape.new("cel")
	s.rough = 0.0
	# tower
	s.at = _at(Vector3(-3.4, 0, -2.6))
	s.lathe([Vector2(1.7, 0), Vector2(1.5, 0.5), Vector2(1.25, 3.4), Vector2(1.7, 3.9), Vector2(1.7, 4.5), Vector2(1.3, 4.5)], 18, Color("f4e3c4"))
	s.at = _at(Vector3(-3.4, 4.45, -2.6))
	s.lathe([Vector2(2.0, 0), Vector2(1.2, 1.1), Vector2(0.55, 2.3), Vector2(0.0, 3.3)], 18, Color("e2583f"))
	s.at = _at(Vector3(-2.66, 0, -1.34), 0.52)
	_box(s, Vector3(0.9, 1.6, 0.3), Color("8a5636"), 0.06)
	s.at = _at(Vector3(-2.84, 2.4, -1.5), 0.42)
	_box(s, Vector3(0.6, 0.8, 0.3), Color("ffd257"), 0.05)
	for t: Array in [[4.4, -2.8, 1.25], [5.7, -0.9, 0.9], [-5.9, 0.4, 0.85], [2.2, -4.6, 1.05]]:
		var k: float = t[2]
		s.at = _at(Vector3(t[0], 0, t[1])).scaled_local(Vector3.ONE * k)
		s.lathe([Vector2(0.34, 0), Vector2(0.22, 0.7), Vector2(0.2, 1.7)], 10, Color("9a6440"))
		for b: Array in [[0, 2.5, 0, 1.15], [-0.75, 2.05, 0.2, 0.78], [0.8, 2.15, 0.1, 0.82]]:
			s.at = _at(Vector3(t[0], 0, t[1])).scaled_local(Vector3.ONE * k) * _at(Vector3(b[0], b[1], b[2]))
			_ball(s, b[3], Color("4fb35a"), 0.92, 14)
	for r: Array in [[3.0, 1.5, 0.5], [3.7, 1.1, 0.34], [-4.6, 2.2, 0.42]]:
		s.at = _at(Vector3(r[0], r[2] * 0.5, r[1]))
		_ball(s, r[2], Color("a7b2c8"), 0.8, 9)
	# hero: large head, large boots, a cape that says where the wind is
	var h := Vector3(0.7, 0, 2.2)
	for x: float in [-0.2, 0.24]:
		s.at = _at(h + Vector3(x, 0.02, 0.16 if x > 0 else -0.06))
		s.lathe([Vector2(0.2, 0), Vector2(0.21, 0.16), Vector2(0.15, 0.34), Vector2(0.13, 0.66)], 12, Color("6b4032"))
	s.at = _at(h + Vector3(0, 0.56, 0.02))
	s.lathe([Vector2(0.42, 0), Vector2(0.34, 0.3), Vector2(0.3, 0.52), Vector2(0.16, 0.72)], 14, Color("3f8fd8"))
	s.at = _at(h + Vector3(0, 0.84, 0.02))
	s.lathe([Vector2(0.37, 0), Vector2(0.36, 0.1)], 14, Color("7a4a30"))
	s.at = _at(h + Vector3(0, 1.62, 0.04))
	_ball(s, 0.5, Color("f7c9a0"), 0.94, 18)
	s.at = _at(h + Vector3(0, 1.72, -0.07))
	_ball(s, 0.55, Color("f0a63a"), 0.9, 12)
	s.at = Transform3D(Basis(Vector3.BACK, -2.2), h + Vector3(0.34, 1.2, 0.1))
	s.lathe([Vector2(0.11, 0), Vector2(0.1, 0.5)], 10, Color("3f8fd8"))
	s.at = _at(h + Vector3(0.77, 0.88, 0.12))
	_ball(s, 0.13, Color("f7c9a0"), 1.0, 10)
	s.at = Transform3D(Basis(Vector3.BACK, 0.62), h + Vector3(-0.32, 1.2, 0.1))
	s.lathe([Vector2(0.11, 0), Vector2(0.1, 0.52)], 10, Color("3f8fd8"))
	s.at = _at(h + Vector3(-0.64, 1.68, 0.12))
	_ball(s, 0.13, Color("f7c9a0"), 1.0, 10)
	s.at = Transform3D(Basis(Vector3.BACK, 0.3), h + Vector3(-0.66, 1.72, 0.14))
	_box(s, Vector3(0.34, 0.08, 0.12), Color("e2a83a"), 0.0)
	_box(s, Vector3(0.13, 1.35, 0.05), Color("eef4fb"), 0.02)
	# a slime with an opinion
	s.at = _at(Vector3(3.3, 0.42, 3.2))
	_ball(s, 0.62, Color("ff7ab0"), 0.8, 16)
	_show(_smooth(s), mat)
	var cape := Shape.new("cape")
	cape.rough = 0.0
	var a := h + Vector3(-0.3, 1.2, -0.2)
	for i in 6:
		var f := func(k: float, side: float) -> Vector3: return a + Vector3(side * (0.62 + k * 0.4) - k * 0.95, -k * 0.75 + sin(k * 5.0) * 0.1, -0.12 - k * 0.45)
		for flip in 2:
			var q := [f.call(i / 6.0, 0.0), f.call(i / 6.0, 1.0), f.call((i + 1) / 6.0, 1.0), f.call((i + 1) / 6.0, 0.0)]
			if flip:
				q.reverse()
			cape.quad(q[0], q[1], q[2], q[3], Color("e2502f"))
	_show(_smooth(cape), mat)
	var face := Shape.new("face")
	face.rough = 0.0
	for x: float in [-0.17, 0.2]:
		face.at = _at(h + Vector3(x, 1.56, 0.5))
		_box(face, Vector3(0.09, 0.17, 0.04), Color("241b33"), 0.0)
		face.at = _at(h + Vector3(x + 0.02, 1.65, 0.53))
		_box(face, Vector3(0.04, 0.05, 0.03), Color("ffffff"), 0.0)
	for x: float in [-0.2, 0.12]:
		face.at = _at(Vector3(3.3 + x, 0.44, 3.8))
		_box(face, Vector3(0.1, 0.18, 0.05), Color("241b33"), 0.0)
	_show(face, flat)
	_view(Vector3(1.6, 2.9, 9.8), Vector3(0.25, 1.75, 0), 44)
	for i in 5:
		_bar(34 + i * 34, 30, 26, 22, "e8413a" if i < 4 else "2a2338", 6)
	_bar(34, 62, 150, 10, "2a2338", 4)
	_bar(36, 64, 96, 6, "5fd07a", 3)


func _plain_unlit() -> ShaderMaterial:
	return _shader("""shader_type spatial;
render_mode unshaded;
vec3 lin(vec3 c) { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }
void fragment() { ALBEDO = OUTPUT_IS_SRGB ? COLOR.rgb : lin(COLOR.rgb); }""")


## Round forms need shared normals; the outline needs them even on hard edges, or it tears at the corners.
func _smooth(s: Shape) -> Shape:
	s.smooth = true
	return s


# ------------------------------------------------------------------ realistic: real materials, few lamps, reflections

func _realistic() -> void:
	_air("05070b", "7a8aa8", 0.1, 0.0)
	_env.tonemap_mode = Environment.TONE_MAPPER_ACES
	_env.tonemap_exposure = 1.7
	_env.glow_enabled = true
	_env.glow_intensity = 0.8
	_env.ssao_enabled = true
	_env.ssao_intensity = 3.0
	_env.ssr_enabled = true
	_env.ssr_max_steps = 96
	_env.volumetric_fog_enabled = true
	_env.volumetric_fog_density = 0.022
	_env.volumetric_fog_albedo = Color("b9c9e8")
	var make := func(color: String, metal: float, rough: float, bump: float, size: float, coat := 0.0) -> StandardMaterial3D:
		var m := StandardMaterial3D.new()
		m.albedo_color = Color(color)
		m.metallic = metal
		m.roughness = 1.0
		m.uv1_triplanar = true
		m.uv1_world_triplanar = true
		m.uv1_scale = Vector3.ONE * size
		var n := FastNoiseLite.new()
		n.frequency = 0.012
		n.fractal_octaves = 5
		var wear := NoiseTexture2D.new()
		wear.noise = n
		wear.seamless = true
		wear.generate_mipmaps = true
		var ramp := Gradient.new()
		ramp.set_color(0, Color(1, 1, 1) * maxf(rough - 0.22, 0.03))
		ramp.set_color(1, Color(1, 1, 1) * minf(rough + 0.25, 1.0))
		wear.color_ramp = ramp
		m.roughness_texture = wear
		var relief := NoiseTexture2D.new()
		relief.noise = n
		relief.seamless = true
		relief.as_normal_map = true
		relief.bump_strength = bump
		relief.generate_mipmaps = true
		m.normal_enabled = true
		m.normal_texture = relief
		m.clearcoat_enabled = coat > 0.0
		m.clearcoat = coat
		return m
	var concrete: StandardMaterial3D = make.call("6a6a6c", 0.0, 0.8, 5.0, 0.25)
	var wet: StandardMaterial3D = make.call("26282c", 0.0, 0.22, 1.6, 0.12)
	var steel: StandardMaterial3D = make.call("8a8d92", 1.0, 0.42, 1.2, 0.4)
	var paint: StandardMaterial3D = make.call("b9541c", 0.15, 0.45, 1.4, 0.35, 0.4)
	var rubber: StandardMaterial3D = make.call("17181a", 0.0, 0.75, 2.0, 0.6)
	var add := func(mat: Material, at: Vector3, size: Vector3, bevel := 0.03, turn := 0.0) -> void:
		var s := Shape.new(str(at))
		s.rough = 0.0
		s.at = _at(at, turn)
		_box(s, size, Color.WHITE, bevel)
		_show(s, mat)
	add.call(wet, Vector3(0, -0.2, -6), Vector3(12, 0.2, 24), 0.0)
	add.call(concrete, Vector3(0, 4.6, -6), Vector3(12, 0.4, 24), 0.0)
	for side: float in [-1.0, 1.0]:
		add.call(concrete, Vector3(side * 5.0, 0, -6), Vector3(0.4, 4.6, 24), 0.0)
		for z in range(-16, 4, 4):
			add.call(concrete, Vector3(side * 4.5, 0, z), Vector3(0.7, 4.6, 0.7), 0.06)
			add.call(steel, Vector3(side * 4.5, 0, z), Vector3(0.84, 0.5, 0.84), 0.04)
		for k: Array in [[3.9, 0.17], [3.45, 0.11], [3.2, 0.07]]:
			var pipe := Shape.new("pipe")
			pipe.rough = 0.0
			pipe.at = Transform3D(Basis(Vector3.RIGHT, -PI / 2.0), Vector3(side * 4.0, k[0], 5))
			pipe.lathe([Vector2(k[1], 0), Vector2(k[1], 22)], 20, Color.WHITE)
			_show(_smooth(pipe), steel if k[1] != 0.11 else paint)
	add.call(concrete, Vector3(0, 0, -17), Vector3(12, 4.6, 0.4), 0.0)
	# the door at the end, half open
	add.call(steel, Vector3(-2.05, 0, -16.5), Vector3(1.9, 3.6, 0.3), 0.05)
	add.call(steel, Vector3(2.05, 0, -16.5), Vector3(1.9, 3.6, 0.3), 0.05)
	add.call(paint, Vector3(0, 3.6, -16.5), Vector3(6.4, 0.5, 0.5), 0.05)
	for c: Array in [[-2.9, -2.2, 1.3, 0.2], [-2.7, -4.2, 1.0, -0.15], [3.0, -5.4, 1.4, 0.35]]:
		add.call(paint, Vector3(c[0], 0.05, c[1]), Vector3(c[2], c[2] * 0.86, c[2]), 0.05, c[3])
		for y: float in [0.0, 0.82]:
			add.call(steel, Vector3(c[0], y * c[2] + 0.02, c[1]), Vector3(c[2] + 0.06, 0.1, c[2] + 0.06), 0.03, c[3])
	for b: Array in [[2.6, -1.8], [3.35, -2.3], [2.75, -2.75]]:
		var drum := Shape.new("drum")
		drum.rough = 0.0
		drum.at = _at(Vector3(b[0], 0, b[1]))
		drum.lathe([Vector2(0.33, 0), Vector2(0.35, 0.03), Vector2(0.33, 0.06), Vector2(0.33, 0.34), Vector2(0.355, 0.37), Vector2(0.33, 0.4), Vector2(0.33, 0.68), Vector2(0.355, 0.71), Vector2(0.33, 0.74), Vector2(0.33, 1.0), Vector2(0.35, 1.03), Vector2(0.3, 1.05), Vector2(0.0, 1.03)], 36, Color.WHITE)
		_show(_smooth(drum), steel if b[0] > 3 else paint)
	var ball := Shape.new("tyre")
	ball.rough = 0.0
	for i in 3:
		ball.at = _at(Vector3(-3.4, i * 0.24, -0.4))
		ball.lathe([Vector2(0.24, 0.0), Vector2(0.42, 0.02), Vector2(0.47, 0.12), Vector2(0.42, 0.22), Vector2(0.24, 0.24), Vector2(0.22, 0.12), Vector2(0.24, 0.0)], 36, Color.WHITE)
	_show(_smooth(ball), rubber)
	for z in [0, -6, -12]:
		var tube := MeshInstance3D.new()
		tube.mesh = BoxMesh.new()
		tube.mesh.size = Vector3(2.0, 0.06, 0.16)
		tube.position = Vector3(0, 4.42, z)
		var glow := StandardMaterial3D.new()
		var on: bool = z != -6
		glow.albedo_color = Color("dfeeff")
		glow.emission_enabled = true
		glow.emission = Color("cfe4ff")
		glow.emission_energy_multiplier = 7.0 if on else 0.15
		tube.material_override = glow
		add_child(tube)
		if on:
			var l := SpotLight3D.new()
			l.position = Vector3(0, 4.3, z)
			l.rotation_degrees.x = -90
			l.spot_angle = 64
			l.spot_range = 9
			l.light_energy = 9.0
			l.light_color = Color("d3e4ff")
			l.shadow_enabled = true
			l.light_volumetric_fog_energy = 1.6
			add_child(l)
	_lamp(Vector3(0, 1.8, -19.0), Color("ff9a4a"), 12.0, 14.0, true)
	_lamp(Vector3(-4.3, 2.4, -7.6), Color("ff3a24"), 2.6, 5.0)
	var probe := ReflectionProbe.new()
	probe.position = Vector3(0, 2.2, -6)
	probe.size = Vector3(10, 4.8, 23)
	probe.box_projection = true
	probe.enable_shadows = true
	add_child(probe)
	_view(Vector3(0.7, 1.62, 3.6), Vector3(-0.15, 1.35, -8), 58)
	_bar(40, H - 50, 150, 5, "ffffff33")
	_bar(40, H - 50, 104, 5, "e9f1fa")
	_word(W - 150, H - 74, "24 / 96", 26, "e9f1fa")
	_bar(W / 2.0 - 1.5, H / 2.0 - 1.5, 3, 3, "ffffffcc")


# ------------------------------------------------------------------ kart: soft toys, strong colour, everything rounded

func _kart() -> void:
	_air("6fc3f7", "cfe4ff", 0.72, 0.003)
	_sun(Vector3(-50, -130, 0), Color("fff2d0"), 0.85)
	var soft := _shader("""shader_type spatial;
vec3 lin(vec3 c) { return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }
void fragment() { ALBEDO = OUTPUT_IS_SRGB ? COLOR.rgb : lin(COLOR.rgb); ROUGHNESS = 0.32; SPECULAR = 0.55; RIM = 0.25; RIM_TINT = 0.6; }""")
	var s := Shape.new("kart")
	s.rough = 0.0
	var flat := Shape.new("road")
	flat.rough = 0.0
	flat.at = _at(Vector3(0, -0.6, -40))
	_box(flat, Vector3(160, 0.55, 140), Color("7fd35a"), 0.0)
	var way := func(k: float) -> Vector3: return Vector3(sin(k * 0.05) * k * 0.21 - k * 0.02, 0.0, 6.0 - k)
	for i in 90:
		var a: Vector3 = way.call(i)
		var b: Vector3 = way.call(i + 1)
		var lift := Vector3(0, 0.01, 0)
		flat.at = Transform3D.IDENTITY
		var band := func(l: float, r: float, y: float, c: Color) -> void:
			flat.quad(a + Vector3(l, y, 0) + lift, b + Vector3(l, y, 0) + lift, b + Vector3(r, y, 0) + lift, a + Vector3(r, y, 0) + lift, c)
		band.call(-5.0, 5.0, 0.0, Color("6a6f86"))
		for side: float in [-1.0, 1.0]:
			s.at = _at((a + b) / 2.0 + Vector3(side * 5.2, 0, 0))
			_box(s, Vector3(0.6, 0.24, 1.04), Color("e8483f") if (i / 2) % 2 else Color("fff8ea"), 0.08)
		if i % 6 < 3:
			band.call(-0.12, 0.12, 0.01, Color("fff8ea"))
	# boost pads and floating boxes
	for i in 3:
		var p: Vector3 = way.call(15.0 + i * 1.3)
		for x: float in [-1.0, 1.0]:
			flat.quad(p + Vector3(2.4, 0.03, -0.6), p + Vector3(2.4, 0.03, -1.2), p + Vector3(2.4 + x * 1.1, 0.03, -0.3), p + Vector3(2.4 + x * 1.1, 0.03, 0.3), Color("ffd23f")) if x > 0 else flat.quad(p + Vector3(2.4 + x * 1.1, 0.03, 0.3), p + Vector3(2.4 + x * 1.1, 0.03, -0.3), p + Vector3(2.4, 0.03, -1.2), p + Vector3(2.4, 0.03, -0.6), Color("ffd23f"))
	for i in 4:
		s.at = Transform3D(Basis.from_euler(Vector3(0.5, i * 0.7, 0.4)), way.call(23.0) + Vector3(-3.3 + i * 2.2, 0.9, 0))
		_box(s, Vector3(0.95, 0.95, 0.95), [Color("ff8ac4"), Color("ffd23f"), Color("6ad0ff"), Color("a58aff")][i], 0.14)
	for t in 34:
		var side := 1.0 if t % 2 else -1.0
		var p: Vector3 = way.call(4.0 + t * 2.4) + Vector3(side * (8.0 + (t * 37 % 11) * 0.8), 0, 0)
		var k := 1.0 + (t * 13 % 7) * 0.1
		if t % 5 == 2:
			s.at = _at(p).scaled_local(Vector3.ONE * k)
			s.lathe([Vector2(0.42, 0), Vector2(0.34, 0.9), Vector2(0.36, 1.2)], 14, Color("fff2dc"))
			s.at = _at(p + Vector3(0, 1.15 * k, 0)).scaled_local(Vector3.ONE * k)
			s.lathe([Vector2(0.5, 0), Vector2(1.25, 0.08), Vector2(1.2, 0.5), Vector2(0.75, 0.95), Vector2(0.0, 1.12)], 18, Color("e8483f"))
		else:
			s.at = _at(p)
			s.lathe([Vector2(0.24, 0), Vector2(0.2, 1.4)], 10, Color("9a6440"))
			for b: Array in [[0, 2.2, 1.15], [0.1, 3.1, 0.86], [-0.05, 3.8, 0.55]]:
				s.at = _at(p + Vector3(b[0], b[1], 0) * k)
				_ball(s, b[2] * k, Color("35b36a").lightened((b[1] - 2.0) * 0.12), 0.82, 16)
	for i in 7:
		s.at = _at(Vector3(-52 + i * 18, -3, -78 - (i % 3) * 6))
		_ball(s, 13.0 + (i * 5 % 4) * 2.0, Color("5cc46e") if i % 2 else Color("6fd07a"), 0.9, 22)
	# arch
	var g: Vector3 = way.call(40)
	for x: float in [-6.2, 6.2]:
		s.at = _at(g + Vector3(x, 0, 0))
		s.lathe([Vector2(0.6, 0), Vector2(0.5, 5.2)], 16, Color("fff8ea"))
	s.at = _at(g + Vector3(0, 5.0, 0))
	_box(s, Vector3(14, 1.7, 0.8), Color("2f6fe0"), 0.25)
	for i in 12:
		s.at = _at(g + Vector3(-5.0 + (i % 6) * 2.0, 5.2 + (i / 6) * 0.65, 0.42))
		_box(s, Vector3(1.0, 0.65, 0.05), Color("fff8ea") if (i + i / 6) % 2 else Color("22253a"), 0.0)
	var car := func(at: Vector3, turn: float, body: Color, suit: Color) -> void:
		var o := _at(at, turn)
		var part := func(p: Vector3) -> Transform3D: return o * _at(p)
		for w: Vector3 in [Vector3(-0.78, 0.34, 0.62), Vector3(0.78, 0.34, 0.62), Vector3(-0.7, 0.28, -0.8), Vector3(0.7, 0.28, -0.8)]:
			var r := w.y
			s.at = o * Transform3D(Basis(Vector3.BACK, PI / 2.0), w + Vector3(0.18, 0, 0))
			s.lathe([Vector2(0.0, 0), Vector2(r * 0.8, 0), Vector2(r, 0.08), Vector2(r, 0.28), Vector2(r * 0.8, 0.36), Vector2(r * 0.42, 0.36), Vector2(0.0, 0.33)], 20, Color("25273a"))
			for e: float in [-0.2, 0.2]:
				s.at = part.call(w + Vector3(e, 0, 0))
				_ball(s, r * 0.4, Color("ffd23f"), 1.0, 10)
		s.at = part.call(Vector3(0, 0.36, -0.1)).scaled_local(Vector3(0.62, 1, 1.25))
		_ball(s, 0.86, body, 0.42, 22)
		s.at = part.call(Vector3(0, 0.44, 0.7))
		_box(s, Vector3(1.3, 0.3, 0.42), body, 0.12)
		s.at = part.call(Vector3(0, 0.98, 0.98))
		_box(s, Vector3(1.5, 0.1, 0.36), body.darkened(0.2), 0.04)
		for x: float in [-0.5, 0.5]:
			s.at = part.call(Vector3(x, 0.6, 0.96))
			_box(s, Vector3(0.1, 0.4, 0.12), Color("25273a"), 0.0)
			s.at = o * Transform3D(Basis(Vector3.RIGHT, PI / 2.0), Vector3(x * 0.6, 0.52, 0.9))
			s.lathe([Vector2(0.1, 0), Vector2(0.13, 0.32), Vector2(0.08, 0.3)], 12, Color("b9c2d4"))
		s.at = part.call(Vector3(0, 0.62, 0.12))
		s.lathe([Vector2(0.34, 0), Vector2(0.3, 0.4), Vector2(0.14, 0.58)], 14, suit)
		s.at = part.call(Vector3(0, 1.52, 0.08))
		_ball(s, 0.46, body, 0.94, 20)
		s.at = part.call(Vector3(0, 1.5, 0.3))
		_box(s, Vector3(0.14, 0.36, 0.3), Color("fff8ea"), 0.05)
	car.call(way.call(7.2) + Vector3(-0.6, 0.02, 0), 0.0, Color("e8483f"), Color("fff2dc"))
	car.call(way.call(15.5) + Vector3(-2.7, 0.02, 0), 0.05, Color("3fa9f5"), Color("ffd23f"))
	car.call(way.call(19.5) + Vector3(0.8, 0.02, 0), -0.1, Color("ffc22e"), Color("5a4a9a"))
	_show(_smooth(s), soft)
	_show(flat, _plain())
	var puffs := Shape.new("puffs")
	puffs.rough = 0.0
	for p: Array in [[-1.7, 0.3, 0.6, 0.3], [0.6, 0.3, 0.6, 0.3], [-2.0, 0.42, 1.4, 0.42], [0.9, 0.42, 1.4, 0.42]]:
		puffs.at = _at(way.call(7.2) + Vector3(p[0], p[1], p[2] + 0.7))
		_ball(puffs, p[3], Color("fff4e0"), 0.9, 12)
	for c: Array in [[-24, 20, -70, 5], [-18, 19, -70, 4], [22, 24, -80, 6], [30, 22, -80, 5], [2, 27, -90, 5]]:
		puffs.at = _at(Vector3(c[0], c[1], c[2]))
		_ball(puffs, c[3], Color("ffffff"), 0.6, 18)
	_show(_smooth(puffs), _plain_unlit())
	_view(Vector3(-0.3, 3.0, 4.6), Vector3(0.0, 1.05, -6.0), 60)
	_word(34, 20, "2", 76, "ffd23f")
	_word(84, 56, "/8", 32)
	_word(W - 190, 24, "LAP 2/3", 34)
	_bar(W / 2.0 - 36, 20, 72, 72, "fff8ea")
	_bar(W / 2.0 - 31, 25, 62, 62, "2f6fe0")
	_word(W / 2.0 - 13, 24, "?", 46, "ffd23f")
