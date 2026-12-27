#version 300 es
// The sky and the ground. `Soft::sky_and_ground` in the soft crate does the same in Rust: change both.
precision highp float;
precision highp int;
precision highp usampler2D;

in vec2 spot;
uniform vec3 eye;
uniform vec4 ways;    // ahead (east, south), right (east, south)
uniform vec4 view;    // half a picture's height at one metre, width over height, pitch, far
uniform vec4 field;   // the raster's west edge, its north edge, the size of a cell, 0
uniform vec3 sky, haze, sun;
uniform vec3 sun_at, moon_at, moon;  // the ways to them, and the moon's colour
uniform vec4 heavens;                // how much night, the halo of the moon, the size of the moon, the size of the sun
uniform vec3 tones[72];
uniform usampler2D kinds;
out vec4 colour;

uint chance(ivec2 p) {
  uint h = uint(p.x * 374761393 + p.y * 668265263);
  h = (h ^ (h >> 13)) * 1274126177u;
  return h ^ (h >> 16);
}

// Where on a ball's near side one looks: the way its ground faces there, and whether one looks at it at all.
vec4 disc(vec3 way, vec3 at, float size) {
  float c = dot(way, at);
  vec3 off = (way - at * c) / size;
  float far = dot(off, off);
  return c > 0.0 && far < 1.0 ? vec4(off - at * sqrt(1.0 - far), 1.0) : vec4(0.0);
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
  if (disc(way, sun_at, heavens.w).w > 0.0) c = mix(vec3(1.0, 0.9647, 0.7843), haze, heavens.x);
  vec4 face = disc(way, moon_at, heavens.z);
  if (face.w > 0.0) {
    float sea = sin(face.x * 7.0) + sin(face.y * 9.0 + 1.0) + sin(face.z * 8.0);
    float bright = dot(face.xyz, sun_at) <= 0.0 ? 0.12 : sea > 1.1 ? 0.78 : 1.0;
    c = mix(c, moon, bright * (0.4 + 0.6 * heavens.x));
  }
  return c;
}

void main() {
  float up = spot.y + view.z;
  float down = -up * view.x;
  if (down <= 0.0) {
    vec2 flat_way = ways.xy + ways.zw * (spot.x * view.x * view.y);
    colour = vec4(sky_at(up, vec3(flat_way.x, up * view.x, flat_way.y)), 1.0);
    return;
  }
  float deep = eye.y / down;
  float faded = min(1.0, (deep / view.w) * (deep / view.w));
  if (faded >= 1.0) {
    colour = vec4(haze, 1.0);
    return;
  }
  vec2 at = eye.xz + ways.xy * deep + ways.zw * (spot.x * view.x * view.y * deep);
  vec2 texel = floor(at * 4.0);
  uint h = chance(ivec2(texel));
  vec2 wobble = (vec2(float((h >> 8) & 255u), float((h >> 16) & 255u)) / 255.0 - 0.5) * 1.2 * field.z;
  ivec2 cell = ivec2(floor((texel / 4.0 + wobble - field.xy) / field.z));
  cell = clamp(cell, ivec2(0), textureSize(kinds, 0) - 1);
  int kind = int(texelFetch(kinds, cell, 0).r);
  uint blade = chance(ivec2(floor(at.x * 2.0), texel.y)) & 255u;
  int tone = deep > 90.0 ? 0 : blade < 22u ? 1 : blade > 236u ? 2 : 0;
  colour = vec4(mix(tones[kind * 3 + tone] * sun, haze, faded), 1.0);
}
