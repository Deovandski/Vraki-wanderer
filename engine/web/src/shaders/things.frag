#version 300 es
// `Soft::flat` in the soft crate does the same in Rust: change both.
precision highp float;
precision highp sampler2DArray;

in vec3 texel;
in float shade;
in float deep;
in vec3 dye;
uniform vec4 view;
uniform vec2 quality;  // `pattern.glsl` says what
uniform vec3 haze, sun, lamplight;
uniform vec2 lamps;  // whether windows are lit, and whether what shines in the rain is
uniform sampler2DArray textures;
out vec4 colour;
#ifdef EXTRAS
in vec3 off;
in float turns;
vec3 lit_at(vec3 light, vec3 off, vec3 faces);  // `extras.glsl` has it
#endif

// The colour as the mean of what a pixel covers, where that is more than a texel: `Cover` in the look crate and `mean` in
// the soft crate.
vec3 mean(vec3 near, vec2 right, vec2 below) {
  float a = dot(right, right), b = dot(below, below);
  if (max(a, b) <= 1.0) return near;
  float most = sqrt(max(a, b)), least = sqrt(min(a, b));
  float taps = clamp(ceil(most / max(least, 1.0)), 1.0, quality.y);
  float size = min(log2(max(max(least, most / taps), 1.0)), 5.0);
  vec2 along = (a > b ? right : below) / 32.0;
  vec3 sum = vec3(0.0);
  for (float n = 0.5; n < taps; n++)
    sum += textureLod(textures, vec3(texel.xy + along * (n / taps - 0.5), texel.z), size).rgb;
  return mix(near, sum / taps, min(most - 1.0, 1.0));
}

void main() {
#ifdef CASTS
  float solid = textureLod(textures, texel, 0.0).a;
  if (solid < 0.6) discard;  // Nor does the light around a lamp throw a shadow
  colour = vec4(1.0);
#else
#ifdef EXTRAS
  // Which way it looks. A flat picture turns to the eye, so its light comes from everywhere.
  vec3 faces = turns > 0.0 ? vec3(0.0) : normalize(cross(dFdx(off), dFdy(off)));
  if (dot(faces, off) > 0.0) faces = -faces;
#endif
  vec2 right = dFdx(texel.xy) * 32.0, below = dFdy(texel.xy) * 32.0;
  vec4 paint = textureLod(textures, texel, 0.0);
  if (paint.a < 0.5) discard;
  bool halo = paint.a < 0.6;
  if (halo && lamps.x == 0.0) discard;
  // What shines in its own colour keeps it.
  if (lamps.x == 0.0 || !(halo || paint.a > 0.81 && paint.a < 0.87)) paint.rgb = mean(paint.rgb, right, below);
  paint.rgb *= dye;
#ifdef EXTRAS
  vec3 lit = paint.rgb * lit_at(sun * shade, off, faces);
#else
  vec3 lit = paint.rgb * sun * shade;
#endif
  float faded = min(1.0, (deep / view.w) * (deep / view.w));
  // How it is painted: `textures` in the look crate.
  bool in_rain = paint.a > 0.87 && paint.a < 0.95;
  bool own = halo || paint.a > 0.81 && paint.a < 0.87;
  if (in_rain ? lamps.y > 0.0 : paint.a < 0.87 && lamps.x > 0.0) {
    // A lit window shines through the haze.
    lit = in_rain ? mix(paint.rgb, vec3(1.0), 0.25) : own ? paint.rgb : lamplight;
    faded *= faded;
  }
  colour = vec4(mix(lit, haze, faded), 1.0);
#ifdef AFTER
  // What shines by itself: a lamp more than a window.
  if (lamps.x > 0.0 && !in_rain && paint.a < 0.87) colour.a = own ? faded : 0.5 + 0.5 * faded;
#endif
#endif
}
