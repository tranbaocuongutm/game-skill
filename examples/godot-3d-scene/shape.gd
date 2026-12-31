class_name Shape
## Draw in 3D with code. Collects triangles with a colour each, then makes ONE mesh: one material, one draw call.
## Flat faces come for free: no vertex is shared, so every triangle keeps its own normal.

var _v := PackedVector3Array()
var _n := PackedVector3Array()
var _c := PackedColorArray()
var at := Transform3D.IDENTITY  ## where the next part goes
var rough := 1.0  ## how much the tone differs from face to face; 0 = perfectly even
var smooth := false  ## round forms: faces that nearly agree share a normal
var _rng := RandomNumberGenerator.new()


func _init(seed_name: String) -> void:
	_rng.seed = hash(seed_name)  # the name decides the wobble, so each build is the same


func wobble(by: float) -> float:
	return _rng.randf_range(-by, by)


## Corners clockwise as seen from outside: Godot's front face.
func tri(a: Vector3, b: Vector3, c: Vector3, color: Color) -> void:
	a = at * a
	b = at * b
	c = at * c
	var n := (c - a).cross(b - a)
	if n.length_squared() < 1e-12:
		return
	n = n.normalized()
	# a little difference from face to face: flat areas look alive
	var k := color.lightened(maxf(0.0, wobble(0.05) * rough)).darkened(maxf(0.0, wobble(0.05) * rough))
	for p: Vector3 in [a, b, c]:
		_v.append(p)
		_n.append(n)
		_c.append(k)


func quad(a: Vector3, b: Vector3, c: Vector3, d: Vector3, color: Color) -> void:
	tri(a, b, c, color)
	tri(a, c, d, color)


## The most useful shape: rings of points stacked up. Trunk, pot, tower, bottle, roof, rock.
## profile: x = radius, y = height, from the bottom up.
func lathe(profile: PackedVector2Array, sides: int, color: Color, rough := 0.0, turn := 0.0) -> void:
	var rings: Array[PackedVector3Array] = []
	for p in profile:
		var ring := PackedVector3Array()
		for i in sides:
			var a := TAU * i / sides + turn
			var r := maxf(0.0, p.x * (1.0 + wobble(rough)))
			ring.append(Vector3(cos(a) * r, p.y + (wobble(rough) * p.x * 0.5 if p.x > 0.0 else 0.0), sin(a) * r))
		rings.append(ring)
	for k in rings.size() - 1:
		for i in sides:
			var j := (i + 1) % sides
			quad(rings[k][i], rings[k][j], rings[k + 1][j], rings[k + 1][i], color)
	var low := rings[0]
	var top := rings[-1]
	for i in range(1, sides - 1):
		tri(low[0], low[i + 1], low[i], color)
		tri(top[0], top[i], top[i + 1], color)


## A box whose upper edges are cut. The cut catches light; a perfect box looks like a mistake.
func box(size: Vector3, color: Color, bevel := 0.04) -> void:
	var h := size / 2.0
	var ring := func(x: float, y: float, z: float) -> PackedVector3Array:
		return PackedVector3Array([Vector3(-x, y, -z), Vector3(x, y, -z), Vector3(x, y, z), Vector3(-x, y, z)])
	var rings: Array = [ring.call(h.x, -h.y, h.z), ring.call(h.x, h.y - bevel, h.z), ring.call(h.x - bevel, h.y, h.z - bevel)]
	for k in 2:
		for i in 4:
			var j := (i + 1) % 4
			quad(rings[k][i], rings[k][j], rings[k + 1][j], rings[k + 1][i], color.lightened(0.18) if k == 1 else color)
	quad(rings[2][0], rings[2][1], rings[2][2], rings[2][3], color)
	quad(rings[0][0], rings[0][3], rings[0][2], rings[0][1], color)


## A blob: leaf ball, bush, cloud, stone.
func ball(radius: Vector3, color: Color, rough := 0.08, rings := 5, sides := 8) -> void:
	var before := at
	at = at * Transform3D(Basis.from_scale(radius), Vector3.ZERO)
	var profile := PackedVector2Array()
	for i in rings + 1:
		var a := PI * i / rings - PI / 2.0
		profile.append(Vector2(cos(a) if i > 0 and i < rings else 0.0, sin(a)))
	lathe(profile, sides, color, rough, wobble(1.0))
	at = before


func mesh() -> ArrayMesh:
	var custom := PackedFloat32Array()
	var normals := _n
	if smooth:
		var near := {}
		for i in _v.size():
			var k := Vector3i((_v[i] * 500.0).round())
			if not near.has(k):
				near[k] = PackedInt32Array()
			near[k].append(i)
		normals = _n.duplicate()
		custom.resize(_v.size() * 4)
		for k: Vector3i in near:
			for i: int in near[k]:
				var soft := Vector3.ZERO
				var whole := Vector3.ZERO
				for j: int in near[k]:
					whole += _n[j]
					if _n[i].dot(_n[j]) > 0.6:
						soft += _n[j]
				normals[i] = soft.normalized()
				whole = whole.normalized()
				# CUSTOM0: one normal for the whole corner, for outlines that must not tear
				for c in 3:
					custom[i * 4 + c] = whole[c]
	var a := []
	a.resize(Mesh.ARRAY_MAX)
	a[Mesh.ARRAY_VERTEX] = _v
	a[Mesh.ARRAY_NORMAL] = normals
	a[Mesh.ARRAY_COLOR] = _c
	var m := ArrayMesh.new()
	var flags := 0
	if smooth:
		a[Mesh.ARRAY_CUSTOM0] = custom
		flags = Mesh.ARRAY_CUSTOM_RGBA_FLOAT << Mesh.ARRAY_FORMAT_CUSTOM0_SHIFT
	m.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, a, [], {}, flags)
	return m


func triangles() -> int:
	return _v.size() / 3
