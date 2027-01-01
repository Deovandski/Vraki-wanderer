// The sky: for `ground.frag`, and for the water of `extras.glsl`, which has it in it. `Light::sky_at` in the look crate does the
// same in Rust: change both.

uniform vec3 sky;
uniform vec3 sun_at, moon_at, moon;  // the ways to them, and the moon's colour
uniform vec4 heavens;                // how much night, the halo of the moon, the size of the moon, the size of the sun
uniform vec4 clouds;                 // their colour, and how much of the sky they cover
uniform vec2 drift;                  // how far they have drifted

float shines = 0.0;  // how much the last spot of the sky shines by itself: only the glow of the extras asks

// Where on a ball's near side one looks: the way its ground faces there, and whether one looks at it at all.
vec4 disc(vec3 way, vec3 at, float size) {
  float c = dot(way, at);
  vec3 off = (way - at * c) / size;
  float far = dot(off, off);
  return c > 0.0 && far < 1.0 ? vec4(off - at * sqrt(1.0 - far), 1.0) : vec4(0.0);
}

// Smooth chance between the corners of a grid, 0 to 1. `lumps` in the look crate.
float lumps(vec2 p) {
  ivec2 at = ivec2(floor(p));
  vec2 t = p - floor(p);
  t = t * t * (3.0 - 2.0 * t);
  vec4 c = vec4(
    float(chance(at) & 255u),
    float(chance(at + ivec2(1, 0)) & 255u),
    float(chance(at + ivec2(0, 1)) & 255u),
    float(chance(at + ivec2(1, 1)) & 255u)) / 255.0;
  return mix(mix(c.x, c.y, t.x), mix(c.z, c.w, t.x), t.y);
}

// `Light::clouds` in the look crate does the same in Rust: change both.
vec3 clouded(vec3 c, vec3 way) {
  if (clouds.w <= 0.0 || way.y <= 0.0) return c;
  vec2 p = floor((way.xz * (2.2 / (way.y + 0.12)) + drift) * 6.0) / 6.0;
  float thick = 0.65 * lumps(p) + 0.35 * lumps(p * 2.7);
  float edge = mix(0.2, 0.85, clouds.w);
  if (thick >= edge) return c;
  float dark = thick < edge - 0.12 ? 0.93 : 1.0;
  return mix(c, clouds.rgb * dark, 0.92 * min(4.0, ceil(way.y * 24.0)) / 4.0);
}

// `Light::sky_at` in the look crate does the same in Rust: change both.
vec3 sky_at(float up, vec3 way) {
  float t = floor(sqrt(clamp(up * 1.1, 0.0, 1.0)) * 12.0) / 12.0;
  vec3 c = mix(haze, sky, t);
  way = normalize(way);
  float near = 1.0 - dot(way, moon_at);
  if (near < 0.12) {
    float ring = ceil((1.0 - near / 0.12) * 5.0) / 5.0;
    c = mix(c, moon, ring * ring * heavens.y);
  }
  if (disc(way, sun_at, heavens.w).w > 0.0) {
    c = mix(vec3(1.0, 0.9647, 0.7843), haze, heavens.x);
    shines = 1.0 - heavens.x;
  }
  vec4 face = disc(way, moon_at, heavens.z);
  if (face.w > 0.0) {
    float sea = sin(face.x * 7.0) + sin(face.y * 9.0 + 1.0) + sin(face.z * 8.0);
    float bright = dot(face.xyz, sun_at) <= 0.0 ? 0.12 : sea > 1.1 ? 0.78 : 1.0;
    c = mix(c, moon, bright * (0.4 + 0.6 * heavens.x));
    shines = bright * 0.5 * heavens.x;
  }
  vec3 over = clouded(c, way);
  if (over != c) shines = 0.0;
  return over;
}
