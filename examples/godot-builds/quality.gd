extends Node
## One table decides what every tier costs. Nothing else in the game asks which device it runs on.

const TIERS := {
	low = { fps = 30, particles = 0.25, crowd = 40, scale = 0.7, shadows = false },
	mid = { fps = 60, particles = 0.6, crowd = 120, scale = 0.85, shadows = true },
	high = { fps = 0, particles = 1.0, crowd = 300, scale = 1.0, shadows = true },
}
const CFG := "user://settings.cfg"

signal changed

var tier := ""
var now: Dictionary
var chosen := false  # by the player: then we never change it for them
var _slow := 0.0


func _ready() -> void:
	var cfg := ConfigFile.new()
	cfg.load(CFG)
	var saved: String = cfg.get_value("video", "tier", "")
	chosen = TIERS.has(saved)
	for a in OS.get_cmdline_user_args():  # --tier=low, for tests
		if a.begins_with("--tier=") and TIERS.has(a.get_slice("=", 1)):
			saved = a.get_slice("=", 1)
			chosen = true
	use(saved if chosen else guess())


## One tier down after 3 seconds over budget. Never up again by itself: that flickers.
func _process(delta: float) -> void:
	if chosen or tier == "low" or delta > 0.5:  # a long gap is a hidden window or a loading screen
		return
	var budget: float = 1.25 / (now.fps if now.fps > 0 else 60)
	_slow = _slow + delta if delta > budget else maxf(0.0, _slow - delta)
	if _slow > 3.0:
		_slow = 0.0
		use("mid" if tier == "high" else "low")
		print("quality dropped to ", tier)


## A first guess only. The player's choice, once saved, always wins.
func guess() -> String:
	if OS.has_feature("lowmem"):
		return "low"
	if OS.has_feature("mobile") or OS.has_feature("web"):
		return "mid"
	return "high"


func use(name: String) -> void:
	tier = name
	now = TIERS[name]
	Engine.max_fps = now.fps
	get_viewport().scaling_3d_scale = now.scale
	changed.emit()


func choose(name: String) -> void:
	chosen = true
	use(name)
	var cfg := ConfigFile.new()
	cfg.load(CFG)
	cfg.set_value("video", "tier", name)
	cfg.save(CFG)
