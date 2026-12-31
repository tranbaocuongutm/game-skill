extends Node2D
## A stand-in for a real level: a crowd that stays, and sparks that come and go all the time.

const SPARKS_PER_SECOND := 60.0
const LIFE := 0.5

static var kept := []  # only for --leak: what a forgotten static cache does

var died := 0
var _due := 0.0
var _sparks: Array[Node2D] = []
var _ages: Array[float] = []
var _leak := "--leak" in OS.get_cmdline_user_args()
var _leak_despawn := "--leak-despawn" in OS.get_cmdline_user_args()


func _ready() -> void:
	for i in Quality.now.crowd:
		var s := Sprite2D.new()
		s.texture = ImageTexture.create_from_image(Image.create(64, 64, false, Image.FORMAT_RGBA8))
		add_child(s)
	if _leak:
		kept.append(Node.new())  # never added to the tree, never freed


func _process(delta: float) -> void:
	step(delta)


## Apart from _process, so that a test can play two seconds in an instant.
func step(delta: float) -> void:
	_due += delta * SPARKS_PER_SECOND
	while _due >= 1.0:
		_due -= 1.0
		var n := Node2D.new()
		add_child(n)
		_sparks.append(n)
		_ages.append(0.0)
	for i in range(_sparks.size() - 1, -1, -1):
		_ages[i] += delta
		if _ages[i] < LIFE:
			continue
		if _leak_despawn:
			remove_child(_sparks[i])  # the usual mistake: out of the tree is not freed
		else:
			_sparks[i].queue_free()
		_sparks.remove_at(i)
		_ages.remove_at(i)
		died += 1
