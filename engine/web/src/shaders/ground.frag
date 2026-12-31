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
uniform vec4 clouds;                 // their colour, and how much of the sky they cover
uniform vec2 drift;                  // how far they have drifted
uniform vec3 tones[105];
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
  if (disc(way, sun_at, heavens.w).w > 0.0) c = mix(vec3(1.0, 0.9647, 0.7843), haze, heavens.x);
  vec4 face = disc(way, moon_at, heavens.z);
  if (face.w > 0.0) {
    float sea = sin(face.x * 7.0) + sin(face.y * 9.0 + 1.0) + sin(face.z * 8.0);
    float bright = dot(face.xyz, sun_at) <= 0.0 ? 0.12 : sea > 1.1 ? 0.78 : 1.0;
    c = mix(c, moon, bright * (0.4 + 0.6 * heavens.x));
  }
  return clouded(c, way);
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

// The colour of the ground there and 1, or nothing past its edge. `even` is how much of every tone's share one sees.
vec4 pattern(vec2 at, float even) {
  vec2 texel = floor(at * 4.0);
  uint h = chance(ivec2(texel));
  vec2 wobble = (vec2(float((h >> 8) & 255u), float((h >> 16) & 255u)) / 255.0 - 0.5) * 1.2 * field.z;
  ivec2 cell = ivec2(floor((texel / 4.0 + wobble - field.xy) / field.z));
  cell = clamp(cell, ivec2(0), textureSize(kinds, 0) - 1);
  int kind = int(texelFetch(kinds, cell, 0).r);
  if (kind == 25) return vec4(0.0);  // Kind::Air
  int tone;
  vec3 shares;
  if (kind == 34) {  // Kind::Cobble
    tone = cobble(ivec2(floor(at * 8.0)));
    shares = vec3(0.5475, 0.273, 0.1795);
  } else {
    uint blade = chance(ivec2(floor(at.x * 2.0), texel.y)) & 255u;
    tone = blade < 22u ? 1 : blade > 236u ? 2 : 0;
    shares = vec3(215.0, 22.0, 19.0) / 256.0;
  }
  mat3 all = mat3(tones[kind * 3], tones[kind * 3 + 1], tones[kind * 3 + 2]);
  return vec4(mix(all[tone], all * shares, even), 1.0);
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
  // The mean of what a pixel covers: `Spread` in the look crate and `floor` in the soft crate do the same in Rust.
  float wide = deep * view.x * 2.0 / 200.0;  // LINES in the look crate
  float far = wide * deep / max(eye.y, 0.1);
  float taps = clamp(ceil(far / 0.15), 1.0, 8.0);
  float even = clamp(max((far - 1.0) / 1.5, (wide - 0.25) / 0.5), 0.0, 1.0);
  vec2 way = ways.xy + ways.zw * (spot.x * view.x * view.y);
  vec4 sum = vec4(0.0);
  for (float n = 0.5; n < taps; n++) sum += pattern(eye.xz + way * (deep + far * (n / taps - 0.5)), even);
  if (sum.w == 0.0) {  // One looks past the edge
    colour = vec4(haze, 1.0);
    return;
  }
  colour = vec4(mix(sum.rgb / sum.w * sun, haze, faded), 1.0);
}
