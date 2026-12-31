shader_type spatial;
render_mode cull_disabled;
// Three ideas: depth colour, a moving shore line, and the sky seen at a low angle.
uniform bool moving = true;
uniform float shore_radius = 3.45; // of your island, at the water line
uniform float edge = 24.0; // a round sea: a square one shows a slanting horizon
uniform float clock = 0.0; // 0..1, loops
uniform vec3 sky : source_color = vec3(0.96, 0.71, 0.55);
uniform vec3 shallow : source_color = vec3(0.36, 0.74, 0.74);
uniform vec3 deep : source_color = vec3(0.13, 0.36, 0.55);
varying vec2 at;

float wave(vec2 p) {
	float t = clock * TAU;
	return sin(p.x * 1.3 + t) * 0.5 + sin(p.y * 1.7 - p.x * 0.6 + t * 2.0) * 0.3 + sin((p.x + p.y) * 3.1 - t) * 0.2;
}

void vertex() {
	at = VERTEX.xz;
	if (moving) {
		VERTEX.y += wave(at) * 0.05;
	}
}

void fragment() {
	if (length(at) > edge) {
		discard;
	}
	float a = atan(at.y, at.x);
	// the island is a wobbly circle; foam follows it
	float shore = length(at) - shore_radius - sin(a * 5.0 + 1.0) * 0.08;
	float w = moving ? wave(at * 1.6) : 0.0;
	vec3 c = mix(shallow, deep, smoothstep(0.1, 3.2, shore));
	float pulse = moving ? 0.5 + 0.5 * sin(clock * TAU) : 0.5;
	float foam = 1.0 - smoothstep(0.10, 0.14, shore + w * 0.06);
	float ring = 0.42 + pulse * 0.16;
	foam = max(foam, (1.0 - smoothstep(0.025, 0.045, abs(shore - ring + w * 0.09))) * 0.6);
	float spark = moving ? smoothstep(0.80, 0.84, wave(at * 2.3 + 4.0)) : 0.0;
	float low = pow(1.0 - clamp(dot(normalize(NORMAL), VIEW), 0.0, 1.0), 3.0);
	c = mix(c, sky, clamp(low * 1.1 + spark * 0.35, 0.0, 1.0));
	ALBEDO = mix(c, vec3(1.0, 0.98, 0.94), clamp(foam, 0.0, 1.0));
	ROUGHNESS = 1.0;
	SPECULAR = 0.0;
}
