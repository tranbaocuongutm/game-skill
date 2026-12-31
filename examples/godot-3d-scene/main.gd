extends Node3D
## One small place, built and lit by code, at five stages of finish.
## godot --path . -- --stage=5 --shot=/out.png          one picture
## Add --night for stage 5 by moonlight. Paths must be absolute.
## godot --path . -- --turn=/out/folder --frames=48      a turntable, frame by frame
## Stages: 1 blocks, 2 shapes, 3 colour, 4 light, 5 air.

const CLAY := Color("c9c2b8")

var stage := 5
var night := false
var _paint: ShaderMaterial
var _pivot: Node3D
var _water: MeshInstance3D
var _tris := 0


func _ready() -> void:
	var opt := {}
	for a in OS.get_cmdline_user_args():
		opt[a.get_slice("=", 0)] = a.get_slice("=", 1)
	stage = int(opt.get("--stage", "5"))
	night = opt.has("--night")
	var out: String = opt.get("--shot", opt.get("--turn", ""))
	if out and (DisplayServer.get_name() == "headless" or not out.is_absolute_path()):
		printerr("pictures need a window (no --headless) and an absolute path")
		get_tree().quit(1)
		return
	_paint = ShaderMaterial.new()
	_paint.shader = preload("res://toon.gdshader")
	_paint.set_shader_parameter("bands", stage >= 4)
	_light()
	_pivot = Node3D.new()
	add_child(_pivot)
	if stage == 1:
		_blocks()
	else:
		_place()
	print("triangles without the sea: ", _tris)
	if opt.has("--shot"):
		_time(0.3)
		await _settle()
		get_tree().quit(1 if _save(opt["--shot"]) else 0)
	elif opt.has("--turn"):
		var n := int(opt.get("--frames", "48"))
		await _settle()
		for i in n:
			_pivot.rotation.y = TAU * i / n
			_time(float(i) / n)
			await RenderingServer.frame_post_draw
			await RenderingServer.frame_post_draw
			if _save("%s/%02d.png" % [opt["--turn"], i]):
				get_tree().quit(1)
				return
		get_tree().quit()


func _process(delta: float) -> void:
	if not OS.get_cmdline_user_args().has("--still") and get_tree().get_frame() > 5 and OS.get_cmdline_user_args().is_empty():
		_pivot.rotation.y += delta * 0.3
		_time(fmod(Time.get_ticks_msec() / 4000.0, 1.0))


func _save(path: String) -> Error:
	return get_viewport().get_texture().get_image().save_png(path)


func _settle() -> void:
	for i in 4:
		await RenderingServer.frame_post_draw


## All motion reads one clock from 0 to 1, so a picture can be repeated exactly.
func _time(t: float) -> void:
	if _water:
		(_water.material_override as ShaderMaterial).set_shader_parameter("clock", t)
	_paint.set_shader_parameter("clock", t)


func _show(s: Shape) -> void:
	var m := MeshInstance3D.new()
	m.mesh = s.mesh()
	m.material_override = _paint
	_pivot.add_child(m)
	_tris += s.triangles()


func _c(hex: String) -> Color:
	return Color(hex) if stage >= 3 else CLAY


func _put(s: Shape, x: float, y: float, z: float, turn := 0.0, size := 1.0) -> void:
	s.at = Transform3D(Basis(Vector3.UP, turn).scaled(Vector3.ONE * size), Vector3(x, y, z))


## Stage 1: true sizes, nothing else. Is the place readable from the game camera?
func _blocks() -> void:
	var s := Shape.new("blocks")
	var b := func(x: float, y: float, z: float, size: Vector3, turn := 0.0) -> void:
		_put(s, x, y + size.y / 2.0, z, turn)
		s.box(size, CLAY, 0.0)
	b.call(0.0, -0.9, 0.0, Vector3(6.4, 0.9, 6.4))
	b.call(-0.9, 0.0, -0.9, Vector3(2.0, 1.3, 1.7), 0.35)
	b.call(-0.9, 1.3, -0.9, Vector3(1.5, 0.8, 1.2), 0.35)
	for t: Vector3 in [Vector3(1.7, 0, -1.6), Vector3(-2.4, 0, 0.9), Vector3(2.3, 0, 0.3)]:
		b.call(t.x, 0.0, t.z, Vector3(0.25, 0.8, 0.25))
		b.call(t.x, 0.8, t.z, Vector3(1.1, 1.4, 1.1))
	b.call(1.0, 0.0, 1.6, Vector3(0.7, 0.35, 0.6), 0.5)
	b.call(-1.0, -0.05, 2.9, Vector3(0.8, 0.12, 2.0))
	_show(s)


func _place() -> void:
	_island()
	_house()
	var s := Shape.new("trees")
	_pine(s, 1.75, -1.65, 1.15)
	_pine(s, 2.35, -0.55, 0.8)
	_pine(s, 0.75, -2.35, 0.85)
	_round_tree(s, -2.35, 0.95, 1.0)
	_show(s)
	s = Shape.new("props")
	_props(s)
	_show(s)
	if stage >= 3:
		_sea()


func _island() -> void:
	var s := Shape.new("island")
	# rock below, then sand, then grass: each ring a little smaller, none of them round
	s.lathe(PackedVector2Array([Vector2(1.2, -2.2), Vector2(2.5, -1.4), Vector2(3.3, -0.65)]), 13, _c("8c7f8f"), 0.09)
	s = _next(s, "sand")
	s.lathe(PackedVector2Array([Vector2(3.2, -0.75), Vector2(3.55, -0.42), Vector2(3.25, -0.2)]), 15, _c("e6cd94"), 0.05)
	s = _next(s, "grass")
	s.lathe(PackedVector2Array([Vector2(3.0, -0.3), Vector2(3.02, -0.08), Vector2(2.8, 0.0)]), 15, _c("7fb552"), 0.035)
	# a path from the door to the pier: flat stones, not a stripe
	for i in 7:
		var k := i / 6.0
		_put(s, lerpf(-0.42, -0.95, k) + sin(k * 5.0) * 0.16, -0.02, lerpf(0.35, 2.55, k), s.wobble(1.5))
		s.lathe(PackedVector2Array([Vector2(0.24, 0.0), Vector2(0.21, 0.07)]), 7, _c("d8cdb8"), 0.12)
	_show(s)


func _next(old: Shape, name: String) -> Shape:
	_show(old)
	return Shape.new(name)


func _house() -> void:
	var s := Shape.new("house")
	var root := Transform3D(Basis(Vector3.UP, 0.35), Vector3(-0.9, 0.0, -0.9))
	var panes: Array[Transform3D] = []
	for x: float in [-0.62, 0.62]:
		panes.append(root * Transform3D(Basis.IDENTITY, Vector3(x, 0.86, 0.85)))
	var part := func(p: Vector3, size: Vector3, color: String, bevel := 0.03) -> void:
		s.at = root * Transform3D(Basis.IDENTITY, p)
		s.box(size, _c(color), bevel)
	part.call(Vector3(0, 0.1, 0), Vector3(2.12, 0.24, 1.82), "9a93a3")
	part.call(Vector3(0, 0.75, 0), Vector3(1.9, 1.2, 1.6), "f3dfb8")
	for x: float in [-0.93, 0.93]:
		for z: float in [-0.78, 0.78]:
			part.call(Vector3(x, 0.75, z), Vector3(0.13, 1.24, 0.13), "8a5a3c")
	# gable walls and a roof that hangs over: the overhang gives the shadow that makes it a house
	s.at = root * Transform3D(Basis.IDENTITY, Vector3(0, 1.35, 0))
	for side: float in [-1.0, 1.0]:
		var x := side * 0.93
		if side > 0:
			s.tri(Vector3(x, 0, 0.8), Vector3(x, 0.95, 0), Vector3(x, 0, -0.8), _c("f3dfb8"))
		else:
			s.tri(Vector3(x, 0, -0.8), Vector3(x, 0.95, 0), Vector3(x, 0, 0.8), _c("f3dfb8"))
	for side: float in [-1.0, 1.0]:
		var slope := atan2(0.95, 0.8)
		for row in 4:
			var k := (row + 0.5) / 4.0
			s.at = root * Transform3D(Basis(Vector3.RIGHT, side * slope), Vector3(0, 1.3 + 1.03 * (1.0 - k) - 0.02 + 0.03, side * k * 0.98))
			s.at = s.at * Transform3D(Basis(Vector3.RIGHT, side * -0.06), Vector3(s.wobble(0.025), 0.05, 0))
			s.box(Vector3(2.3, 0.09, 0.37), _c("c8553d"), 0.03)
	part.call(Vector3(0, 2.36, 0), Vector3(2.36, 0.12, 0.2), "9c3f33")
	part.call(Vector3(0.55, 2.2, -0.4), Vector3(0.32, 0.85, 0.32), "9a93a3")
	part.call(Vector3(0.55, 2.62, -0.4), Vector3(0.42, 0.1, 0.42), "77707f")
	# door and windows stand proud of the wall, with a frame
	part.call(Vector3(0.0, 0.62, 0.81), Vector3(0.5, 0.9, 0.08), "6b4636")
	part.call(Vector3(0.0, 0.6, 0.845), Vector3(0.4, 0.82, 0.05), "3f7f86")
	part.call(Vector3(0.0, 0.14, 1.0), Vector3(0.66, 0.12, 0.34), "b5aebb")
	for x: float in [-0.62, 0.62]:
		part.call(Vector3(x, 0.84, 0.81), Vector3(0.44, 0.48, 0.07), "8a5a3c")
		part.call(Vector3(x, 0.56, 0.87), Vector3(0.5, 0.1, 0.16), "8a5a3c")
	# every side is seen once it turns: none may stay blank
	for v: Array in [[Vector3(-0.96, 0.84, 0.0), -PI / 2.0], [Vector3(0.96, 0.84, 0.0), PI / 2.0], [Vector3(-0.4, 0.84, -0.81), PI], [Vector3(0.45, 0.84, -0.81), PI]]:
		var spot := root * Transform3D(Basis(Vector3.UP, v[1]), v[0])
		s.at = spot
		s.box(Vector3(0.44, 0.48, 0.07), _c("8a5a3c"), 0.03)
		s.at = spot * Transform3D(Basis.IDENTITY, Vector3(0, -0.28, 0.06))
		s.box(Vector3(0.5, 0.1, 0.16), _c("8a5a3c"), 0.03)
		panes.append(spot * Transform3D(Basis.IDENTITY, Vector3(0, 0.02, 0.04)))
	_show(s)
	var glass := Shape.new("glass")
	for pane: Transform3D in panes:
		for dx: float in [-0.095, 0.095]:
			for dy: float in [-0.1, 0.1]:
				glass.at = pane * Transform3D(Basis.IDENTITY, Vector3(dx, dy, 0.0))
				glass.box(Vector3(0.155, 0.165, 0.03), Color("ffcf70") if stage >= 5 else _c("9fc6d6"), 0.0)
	_show(glass)
	if stage >= 5:
		(_pivot.get_child(-1) as MeshInstance3D).material_override = _glow_paint()
		var lamp := OmniLight3D.new()
		lamp.light_color = Color("ffb45a")
		lamp.light_energy = 1.1 if night else 0.35
		lamp.omni_range = 3.4 if night else 2.6
		lamp.position = root * Vector3(0, 0.9, 1.5)
		_pivot.add_child(lamp)
		_smoke(root * Vector3(0.55, 2.75, -0.4))


func _glow_paint() -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.vertex_color_use_as_albedo = true
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.albedo_color = Color(1.25, 1.15, 1.0)
	return m


func _smoke(from: Vector3) -> void:
	var s := Shape.new("smoke")
	for i in 5:
		var k := i / 4.0
		_put(s, from.x + sin(k * 4.0) * 0.18 + k * 0.35, from.y + k * 1.15, from.z)
		s.ball(Vector3.ONE * lerpf(0.09, 0.24, k), Color("f7ede2"), 0.1, 4, 7)
	_show(s)


func _pine(s: Shape, x: float, z: float, k: float) -> void:
	_put(s, x, 0, z, s.wobble(2.0), k)
	s.lathe(PackedVector2Array([Vector2(0.15, -0.05), Vector2(0.09, 0.6)]), 6, _c("7a5240"), 0.1)
	for i in 4:
		var r := 0.72 - i * 0.15
		var y := 0.42 + i * 0.42
		# the skirt turns under, so each tier throws a shadow on the next
		s.lathe(PackedVector2Array([Vector2(r * 0.5, y + 0.05), Vector2(r, y), Vector2(0.0, y + 0.78)]), 9, _c(["2f6f55", "38805c", "449063", "56a36c"][i]), 0.07, s.wobble(1.0))


func _round_tree(s: Shape, x: float, z: float, k: float) -> void:
	_put(s, x, 0, z, 0.4, k)
	s.lathe(PackedVector2Array([Vector2(0.2, -0.05), Vector2(0.11, 0.35), Vector2(0.09, 1.0)]), 6, _c("8a5a3c"), 0.1)
	var root := s.at
	for b: Array in [[Vector3(0.0, 1.45, 0.0), 0.62, "e0a144"], [Vector3(0.42, 1.15, 0.15), 0.42, "d98e3f"], [Vector3(-0.4, 1.2, 0.1), 0.45, "cf7f38"], [Vector3(0.05, 1.12, -0.4), 0.42, "d98e3f"]]:
		s.at = root * Transform3D(Basis.IDENTITY, b[0])
		s.ball(Vector3.ONE * (b[1] as float), _c(b[2]), 0.1, 5, 8)


func _props(s: Shape) -> void:
	for r: Array in [[1.15, 1.55, 0.42], [1.62, 1.3, 0.26], [-2.0, -2.0, 0.36], [2.55, 0.75, 0.3]]:
		_put(s, r[0], 0.08, r[1], s.wobble(3.0))
		s.ball(Vector3(1.0, 0.72, 0.85) * (r[2] as float), _c("8f8aa3"), 0.16, 4, 7)
	# pier: planks with gaps, on posts that reach the water
	for i in 8:
		_put(s, -1.0 + s.wobble(0.02), -0.05, 2.45 + i * 0.27, s.wobble(0.03))
		s.box(Vector3(0.85, 0.08, 0.22), _c("b07f55"), 0.02)
	for x: float in [-1.4, -0.6]:
		for z: float in [3.35, 4.25]:
			_put(s, x, -0.55, z)
			s.lathe(PackedVector2Array([Vector2(0.08, -0.6), Vector2(0.07, 0.75)]), 6, _c("7a5240"), 0.05)
	for i in 5:
		_put(s, 0.35 + i * 0.42, 0.0, 2.35 - i * i * 0.055, -0.12 - i * 0.12)
		s.box(Vector3(0.1, 0.9, 0.1), _c("e9dcc4"), 0.03)
		if i < 4:
			s.at = s.at * Transform3D(Basis(Vector3.UP, 0.02), Vector3(0.21, 0.28, 0.0))
			s.box(Vector3(0.44, 0.07, 0.05), _c("e9dcc4"), 0.02)
	for i in 26:
		var a := s.wobble(PI)
		var r := 1.5 + absf(s.wobble(1.2))
		var p := Vector2(cos(a), sin(a)) * r
		if p.distance_to(Vector2(-0.9, -0.9)) < 1.55 or (absf(p.x + 0.7) < 0.55 and p.y > 0.0):
			continue
		_put(s, p.x, 0.0, p.y)
		for b in 3:
			var d := Vector3(s.wobble(0.09), 0, s.wobble(0.09))
			s.tri(d + Vector3(-0.03, 0, 0), d * 1.6 + Vector3(0, 0.2 + s.wobble(0.05), 0), d + Vector3(0.03, 0, 0), _c("a5cf68"))
			s.tri(d + Vector3(0.03, 0, 0), d * 1.6 + Vector3(0, 0.2, 0), d + Vector3(-0.03, 0, 0), _c("5c9458"))


func _sea() -> void:
	_water = MeshInstance3D.new()
	var p := PlaneMesh.new()
	p.size = Vector2(48, 48)
	p.subdivide_width = 90
	p.subdivide_depth = 90
	_water.mesh = p
	_water.position.y = -0.55
	var m := ShaderMaterial.new()
	m.shader = preload("res://water.gdshader")
	m.set_shader_parameter("moving", stage >= 5)
	m.set_shader_parameter("sky", _air_color() if stage >= 5 else Color("8fc7dc"))
	if night:
		m.set_shader_parameter("shallow", Color("2b5f86"))
		m.set_shader_parameter("deep", Color("0f1f48"))
	_water.material_override = m
	_pivot.add_child(_water)  # the foam belongs to the island, so it turns with it


func _air_color() -> Color:
	return Color("26356b") if night else Color("f3b48e")


func _light() -> void:
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	var sun := DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-38, -52, 0)
	if stage < 4:
		# even light: judge shape and colour before light can flatter them
		env.background_color = Color("e9e4da")
		env.ambient_light_color = Color("c3c6d6")
		env.ambient_light_energy = 0.75
		sun.light_energy = 0.42
	else:
		# warm key from one side, cool fill from the sky: every shadow is a colour, never grey
		var air := stage >= 5
		env.background_color = _air_color() if air else Color("cfe3ea")
		env.ambient_light_color = Color("7f86c8") if air else Color("9fb2d8")
		env.ambient_light_energy = 0.8 if air else 0.72
		sun.light_color = Color("ffd3a0") if air else Color("fff3dc")
		sun.light_energy = 0.55 if air else 0.45
		sun.shadow_enabled = true
		sun.shadow_blur = 1.2
		sun.directional_shadow_max_distance = 26.0
		sun.directional_shadow_mode = DirectionalLight3D.SHADOW_ORTHOGONAL
		if air:
			env.fog_enabled = true
			env.fog_mode = Environment.FOG_MODE_DEPTH
			env.fog_light_color = _air_color()
			env.fog_depth_begin = 13.0
			env.fog_depth_end = 30.0
			env.fog_depth_curve = 1.0
			sun.rotation_degrees = Vector3(-27, -58, 0)
			if night:
				# the moon is the key: cool and weak. Warmth comes only from lamps, so they decide where we look
				env.ambient_light_color = Color("4a5aa8")
				env.ambient_light_energy = 0.62
				sun.light_color = Color("a9c4ff")
				sun.light_energy = 0.3
				sun.rotation_degrees = Vector3(-42, -58, 0)
				_paint.set_shader_parameter("rim_color", Color("8fb0ff"))
	var world := WorldEnvironment.new()
	world.environment = env
	add_child(world)
	add_child(sun)
	var cam := Camera3D.new()
	cam.fov = 28.0  # a long lens: calm lines, toy-like
	add_child(cam)
	cam.look_at_from_position(Vector3(4.2, 7.4, 13.2), Vector3(-0.05, 0.42, 0.45))
