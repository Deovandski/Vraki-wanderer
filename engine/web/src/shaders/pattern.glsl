#version 300 es
// The pattern of the ground, for a town's own and for the land around it: the beginning of `ground.frag` and of
// `land.frag`. `Soft::ground` in the soft crate does the same in Rust: change both.
precision highp float;
precision highp int;
precision highp usampler2D;

uniform vec4 view;    // half a picture's height at one metre, width over height, pitch, far
uniform vec4 field;   // the raster's west edge, its north edge, the size of a cell, and how the picture uses it
uniform vec3 haze, sun;
uniform vec3 tones[105];
uniform usampler2D kinds;
out vec4 colour;

uint chance(ivec2 p) {
  uint h = uint(p.x * 374761393 + p.y * 668265263);
  h = (h ^ (h >> 13)) * 1274126177u;
  return h ^ (h >> 16);
}

// Cobblestones: which of a street's three tones a spot has, in eighths of a metre. `cobble` in the look crate does the same in Rust: change both.
int cobble(ivec2 p) {
  const int WIDE = 7;
  ivec2 at = ivec2(floor(vec2(p) / float(WIDE)));
  int first = 9999, second = 9999;
  ivec2 one = ivec2(0), other = ivec2(0);  // from the spot to the middles of the two nearest stones
  uint stone = 0u;
  for (int j = -1; j <= 1; j++)
    for (int i = -1; i <= 1; i++) {
      uint h = chance(at + ivec2(i, j));
      ivec2 off = p - (at + ivec2(i, j)) * WIDE - ivec2(int(h % 7u), int((h >> 8) % 7u));
      int far = off.x * off.x + off.y * off.y;
      if (far < first) {
        second = first;
        other = one;
        first = far;
        one = off;
        stone = h;
      } else if (far < second) {
        second = far;
        other = off;
      }
    }
  ivec2 between = one - other;
  int gap = second - first;
  return gap * gap <= between.x * between.x + between.y * between.y ? 1 : ((stone >> 19) & 3u) == 0u ? 2 : 0;
}

// How much of the haze lies over something this far away.
float fade(float deep) {
  return min(1.0, (deep / view.w) * (deep / view.w));
}

vec4 ground(vec2 at, float deep, float shade) {
  vec2 texel = floor(at * 4.0);
  uint h = chance(ivec2(texel));
  vec2 wobble = (vec2(float((h >> 8) & 255u), float((h >> 16) & 255u)) / 255.0 - 0.5) * 1.2 * field.z;
  ivec2 cell = ivec2(floor((texel / 4.0 + wobble - field.xy) / field.z));
  cell = clamp(cell, ivec2(0), textureSize(kinds, 0) - 1);
  int kind = int(texelFetch(kinds, cell, 0).r);
  if (kind == 25) return vec4(haze, 1.0);  // Kind::Air: one looks past the edge
  uint blade = chance(ivec2(floor(at.x * 2.0), texel.y)) & 255u;
  int tone = deep > 90.0 ? 0 : blade < 22u ? 1 : blade > 236u ? 2 : 0;
  if (kind == 34 && deep < 45.0) tone = cobble(ivec2(floor(at * 8.0)));  // Kind::Cobble
  return vec4(mix(tones[kind * 3 + tone] * sun * shade, haze, fade(deep)), 1.0);
}
