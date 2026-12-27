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
uniform vec3 tones[72];
uniform usampler2D kinds;
out vec4 colour;

uint chance(ivec2 p) {
  uint h = uint(p.x * 374761393 + p.y * 668265263);
  h = (h ^ (h >> 13)) * 1274126177u;
  return h ^ (h >> 16);
}

void main() {
  float up = spot.y + view.z;
  float down = -up * view.x;
  if (down <= 0.0) {
    float t = floor(sqrt(clamp(up * 1.1, 0.0, 1.0)) * 12.0) / 12.0;
    colour = vec4(mix(haze, sky, t), 1.0);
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
