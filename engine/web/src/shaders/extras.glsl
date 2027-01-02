// The extras that belong to the light and the water, after all the rest of `ground.frag`, `land.frag` or `things.frag`. None of
// this is there while they are off. The software painter has none of them.

#ifdef SHADOWS
uniform highp sampler2DShadow shadows;
// To the right, up and toward the sun, for whoever looks from there. Then the middle of the picture from there, to the right and
// up of the eye, and how dark a shadow is.
uniform vec4 casting[3];

#ifdef FAR_SHADOWS_REACH
// The same of what is farther away. Toward the sun it has its own middle, since it may be from a moment ago.
uniform highp sampler2DShadow far_shadows;
uniform vec4 far_casting[3];

float in_far_shadow(vec3 off) {
  vec3 p = vec3(dot(off, far_casting[0].xyz), dot(off, far_casting[1].xyz), dot(off, far_casting[2].xyz));
  p -= vec3(far_casting[0].w, far_casting[1].w, far_casting[2].w);
  float edge = max(abs(p.x), abs(p.y)) / FAR_SHADOWS_REACH;
  if (edge >= 1.0 || far_casting[2].xyz == vec3(0.0)) return 0.0;
  // Its dots are larger, so a skin is farther from its own shadow.
  float deep = 0.5 - 0.5 * (p.z + 0.35) / FAR_SHADOWS_DEEP;
  return (1.0 - texture(far_shadows, vec3(p.xy / FAR_SHADOWS_REACH * 0.5 + 0.5, deep))) * (1.0 - smoothstep(0.8, 1.0, edge));
}
#else
float in_far_shadow(vec3 off) { return 0.0; }
#endif

float in_shadow(vec3 off) {
  vec2 p = vec2(dot(off, casting[0].xyz) - casting[0].w, dot(off, casting[1].xyz) - casting[1].w) / SHADOWS_REACH;
  float edge = max(abs(p.x), abs(p.y));
  if (edge >= 1.0) return in_far_shadow(off);
  float deep = 0.5 - 0.5 * dot(off, casting[2].xyz) / SHADOWS_DEEP;
  float near = 1.0 - texture(shadows, vec3(p * 0.5 + 0.5, deep)), goes = smoothstep(0.8, 1.0, edge);
  return goes == 0.0 ? near : mix(near, in_far_shadow(off), goes);
}
#endif

#ifdef LAMPS
uniform vec4 lights[LAMPS];  // from the eye, and how much of its light each gives
uniform vec3 lamp_colour;
#endif

// What of the light comes to a spot. `faces` is the way it looks, or nothing for a flat picture.
vec3 lit_at(vec3 light, vec3 off, vec3 faces) {
  bool turns = faces == vec3(0.0);
#ifdef SHADOWS
  if (casting[2].w > 0.0) {
    // A little before its own skin, or everything would lie in its own shadow.
    vec3 at = off + (turns ? casting[2].xyz * 0.35 : faces * 0.12 + casting[2].xyz * 0.04);
    float dark = in_shadow(at);
    if (!turns) dark = max(dark, 0.85 * (1.0 - smoothstep(-0.02, 0.12, dot(faces, casting[2].xyz))));
    // The blue sky still lights a shadow.
    light *= 1.0 - dark * casting[2].w * vec3(1.0, 0.94, 0.8);
  }
#endif
#ifdef LAMPS
  float much = 0.0;
  for (int i = 0; i < LAMPS; i++) {
    if (lights[i].w <= 0.0) break;
    vec3 way = lights[i].xyz - off;
    float far = dot(way, way) / (LAMP_REACHES * LAMP_REACHES);
    if (far >= 1.0) continue;
    float meets = turns ? 0.6 : max(0.0, dot(faces, normalize(way)));
    much += (1.0 - far) * (1.0 - far) * meets * lights[i].w;
  }
  // Only as much as is missing: one sees little of a lamp by day.
  light += max(vec3(0.0), lamp_colour - light) * min(much * 1.2, 1.0);
#endif
  return light;
}

#ifdef WATER
uniform float seconds;

// How steep the waves are at a spot: east and south.
vec2 waves(vec2 at) {
  at = floor(at * 4.0) / 4.0;
  vec2 slope = vec2(0.0);
  slope += vec2(0.8, 0.6) * cos(dot(at, vec2(0.8, 0.6)) * 1.7 + seconds * 1.3) * 0.030;
  slope += vec2(-0.5, 0.87) * cos(dot(at, vec2(-0.5, 0.87)) * 2.9 - seconds * 1.9) * 0.028;
  slope += vec2(0.96, -0.28) * cos(dot(at, vec2(0.96, -0.28)) * 4.3 + seconds * 2.4) * 0.024;
  slope += vec2(0.1, 0.99) * cos(dot(at, vec2(0.1, 0.99)) * 7.1 + seconds * 3.1) * 0.020;
  return slope;
}

// Water of this colour with the sky in it.
vec3 watered(vec3 c, vec2 at, float wide) {
  // Far away a dot has many waves in it, and sees none of them.
  vec2 slope = waves(at) / (1.0 + wide * 2.0);
  vec3 way = normalize(from_eye);
  vec3 top = normalize(vec3(-slope.x, 1.0, -slope.y));
  vec3 back = reflect(way, top);
  back.y = max(abs(back.y), 0.01);
  float slant = 1.0 - max(dot(-way, top), 0.0);
  vec3 sees = sky_at(back.y / length(back.xz) / view.x, back);
  // The path of the sun and the moon on the waves.
  float clear = 1.0 - clouds.w;
  sees += vec3(1.0, 0.93, 0.75) * step(0.985, dot(back, sun_at)) * 0.5 * clear * (1.0 - heavens.x);
  sees += moon * step(0.985, dot(back, moon_at)) * 1.4 * clear * heavens.y;
  return mix(c, min(sees, vec3(1.0)), 0.08 + 0.5 * slant * slant * slant);
}
#endif
