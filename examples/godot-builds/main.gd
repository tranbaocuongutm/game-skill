extends Node2D
## godot --headless --path . -- --info          what this build thinks it is, as one JSON line
## godot --headless --path . -- --soak=40       enter and leave the level; exit 1 when memory does not come back
## Add --leak (lost on entry) or --leak-despawn (lost during play) to see the soak test fail.
## Add --tier=low to force a quality tier.


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	for a in args:
		if a.begins_with("--soak"):
			_soak(int(a.get_slice("=", 1)) if "=" in a else 40)
			return
	print(JSON.stringify(info()))
	if "--info" in args:
		get_tree().quit()
		return
	var label := Label.new()
	label.text = JSON.stringify(info(), "  ")
	add_child(label)


func info() -> Dictionary:
	return {
		version = ProjectSettings.get_setting("application/config/version"),
		os = OS.get_name(),
		debug = OS.is_debug_build(),
		tier = Quality.tier,
		demo = OS.has_feature("demo"),
		last_level = ProjectSettings.get_setting_with_override("game/limits/last_level"),
	}


func _count() -> Dictionary:
	return {
		nodes = int(Performance.get_monitor(Performance.OBJECT_NODE_COUNT)),
		orphans = int(Performance.get_monitor(Performance.OBJECT_ORPHAN_NODE_COUNT)),
		resources = int(Performance.get_monitor(Performance.OBJECT_RESOURCE_COUNT)),
		static_kb = int(Performance.get_monitor(Performance.MEMORY_STATIC) / 1024.0),
	}


func _soak(rounds: int) -> void:
	var level: PackedScene = load("res://level.tscn")
	var first := {}
	var died := 0
	for i in rounds + 5:
		var n := level.instantiate()
		add_child(n)
		await get_tree().process_frame
		for s in 120:  # two seconds of play: a level that is only opened and closed hides most leaks
			n.step(1.0 / 60.0)
		died += n.died
		n.queue_free()
		await get_tree().process_frame
		await get_tree().process_frame
		if i == 4:  # caches fill during the first rounds: that is not a leak
			first = _count()
	var last := _count()
	var bad := PackedStringArray()
	if died < rounds * 10:
		bad.append("only %d things died: the test did not really play" % died)
	for k in ["nodes", "orphans", "resources"]:
		if last[k] > first[k]:
			bad.append("%s %d -> %d" % [k, first[k], last[k]])
	if last.static_kb - first.static_kb > 8 * rounds:
		bad.append("static memory grew %d KB a round" % ((last.static_kb - first.static_kb) / rounds))
	print(JSON.stringify({ rounds = rounds, died = died, first = first, last = last, leaks = bad }))
	get_tree().quit(1 if bad else 0)
