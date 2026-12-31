extends Node2D
## godot --path . -- --mode=swarm|shader|rust|nodes|loose --count=5000 [--shot=out.png] [--bench=300]
## nodes: Sprite2D sharing one atlas. loose: Sprite2D with a texture each. swarm: MultiMesh filled by GDScript.
## shader: MultiMesh filled once, moved by its shader. rust: MultiMesh filled by GDExtension (build rust/ first).
## --shot draws a fixed moment, so two runs give the same picture. --bench prints one JSON line.

var args := {}
var sprites := {}
var names: Array
var atlas: Texture2D
var items := []  # [name, x, y, phase], sorted by y once: these only sway
var swarm: Swarm
var mode := ""
var native: RefCounted
var nodes: Array[Sprite2D] = []
var frame := 0
var spent := 0
var started := 0


func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		var kv := a.trim_prefix("--").split("=", true, 1)
		args[kv[0]] = kv[1] if kv.size() > 1 else "1"
	var img := Image.load_from_file(ProjectSettings.globalize_path("res://art/atlas.png"))
	img.fix_alpha_edges()  # no dark rim when filtered
	img.generate_mipmaps()
	atlas = ImageTexture.create_from_image(img)
	var index: Dictionary = JSON.parse_string(FileAccess.get_file_as_string("res://art/atlas.json")).sprites
	for n in index:
		sprites[n] = PackedFloat32Array(index[n])
	names = sprites.keys()
	names.sort()

	var rng := RandomNumberGenerator.new()
	rng.seed = 7
	for i in int(args.get("count", "400")):
		items.append([names[rng.randi() % names.size()], rng.randf() * 1000.0 - 20.0, rng.randf() * 480.0 + 60.0, 0.0])
	items.sort_custom(func(a, b): return a[2] < b[2])
	for i in items.size():
		items[i][3] = fmod(i * 2.4, TAU)
	mode = args.get("mode", "swarm")
	if mode == "nodes" or mode == "loose":
		_make_nodes(img)
	else:
		swarm = Swarm.new(items.size(), atlas)
		add_child(swarm)
		_fill(0.0, 0.0)
	if mode == "rust":
		if not ClassDB.class_exists("RustFill"):
			push_error("build rust/ and copy swarm.gdextension.txt to swarm.gdextension first")
			get_tree().quit(1)
			return
		var flat := PackedFloat32Array()
		for it in items:
			flat.append_array([it[1], it[2], it[3]])
			flat.append_array(sprites[it[0]])
		native = ClassDB.instantiate("RustFill")
		native.set_items(flat)
	if args.has("bench"):
		DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)


func _fill(t: float, sway: float) -> void:
	swarm.begin()
	for it in items:
		swarm.add(sprites[it[0]], Vector2(it[1] + sin(t * 2.0 + it[3]) * sway, it[2]), 0.3)
	swarm.finish()


func _make_nodes(img: Image) -> void:
	var own := {}
	if mode == "loose":
		for k in names:
			var r: PackedFloat32Array = sprites[k]
			var part := img.get_region(Rect2i(int(r[0]), int(r[1]), int(r[2]), int(r[3])))
			part.generate_mipmaps()
			own[k] = ImageTexture.create_from_image(part)
	for it in items:
		var s: PackedFloat32Array = sprites[it[0]]
		var n := Sprite2D.new()
		n.texture = own.get(it[0], atlas)
		n.region_enabled = own.is_empty()
		n.region_rect = Rect2(s[0], s[1], s[2], s[3])
		n.centered = false
		n.offset = Vector2(-s[4], -s[5])
		n.scale = Vector2(0.3, 0.3)
		n.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS
		add_child(n)
		nodes.append(n)


func _process(_dt: float) -> void:
	frame += 1
	var t := 1.0 if args.has("shot") else Time.get_ticks_msec() / 1000.0
	var t0 := Time.get_ticks_usec()
	if native:
		native.fill(swarm.mesh, t, 0.3)
	elif mode == "shader":
		swarm.material.set_shader_parameter("clock", t)
	elif swarm:
		_fill(t, 3.0)
	else:
		for i in nodes.size():
			var it: Array = items[i]
			nodes[i].position = Vector2(it[1] + sin(t * 2.0 + it[3]) * 3.0, it[2])
	spent += Time.get_ticks_usec() - t0
	if args.has("shot") and frame == 4:
		_shot()
	if args.has("bench"):
		if frame == 30:  # the first frames compile shaders
			started = Time.get_ticks_usec()
			spent = 0
		elif frame == 30 + int(args.bench):
			var n := float(args.bench)
			print(JSON.stringify({
				mode = mode, count = items.size(),
				frame_ms = snappedf((Time.get_ticks_usec() - started) / n / 1000.0, 0.01),
				script_ms = snappedf(spent / n / 1000.0, 0.01),
				draw_calls = RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME),
			}))
			get_tree().quit()


func _shot() -> void:
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png(args.shot)
	get_tree().quit()
