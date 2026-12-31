shader_type spatial;
// Colour comes from the vertices. Light falls in steps, and the dark step keeps the cool colour of the sky.
uniform bool bands = true;
uniform float clock = 0.0;
uniform vec3 rim_color : source_color = vec3(1.0, 0.8, 0.62);

// Vertex colours are not converted for you. Compatibility wants them as they are, Forward+ and Mobile want
// them linear; without this the same scene looks bleached there.
vec3 paint(vec3 c) {
	return OUTPUT_IS_SRGB ? c : mix(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, lessThan(c, vec3(0.04045)));
}

void fragment() {
	vec3 c = paint(COLOR.rgb);
	ALBEDO = c;
	ROUGHNESS = 1.0;
	SPECULAR = 0.0;
	// a thin light edge separates things from what is behind them
	float rim = 1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0);
	EMISSION = bands ? c * rim_color * smoothstep(0.62, 0.95, rim) * 0.16 : vec3(0.0);
}

void light() {
	float d = dot(NORMAL, LIGHT);
	float lit = d;
	if (bands) {
		// step the angle only: stepping the falloff as well turns every lamp into a flat white patch
		// two soft steps rather than one hard one: form stays readable
		lit = smoothstep(0.02, 0.1, lit) * 0.62 + smoothstep(0.5, 0.62, lit) * 0.38;
	}
	DIFFUSE_LIGHT += max(lit, 0.0) * ATTENUATION * LIGHT_COLOR / PI;
}
