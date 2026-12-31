// The sky and a town's ground, after `pattern.glsl`. `Soft::sky_and_ground` in the soft crate does the same in Rust: change
// both.
// `field.w` is 0 where the ground goes on to the haze, 1 where it ends at its edge and the land begins, and 2 for
// another town, over what is in the picture already.

in vec2 spot;
uniform vec3 eye;
uniform vec4 ways;    // ahead (east, south), right (east, south)
uniform vec3 sky;
uniform vec3 sun_at, moon_at, moon;  // the ways to them, and the moon's colour
uniform vec4 heavens;                // how much night, the halo of the moon, the size of the moon, the size of the sun
uniform vec4 clouds;                 // their colour, and how much of the sky they cover
uniform vec2 drift;                  // how far they have drifted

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

void main() {
  float up = spot.y + view.z;
  float down = -up * view.x;
  gl_FragDepth = 1.0;
  if (down <= 0.0 || eye.y <= 0.0) {
    if (field.w > 1.5) discard;
    vec2 flat_way = ways.xy + ways.zw * (spot.x * view.x * view.y);
    colour = vec4(sky_at(up, vec3(flat_way.x, up * view.x, flat_way.y)), 1.0);
    return;
  }
  float deep = eye.y / down;
  vec2 at = eye.xz + ways.xy * deep + ways.zw * (spot.x * view.x * view.y * deep);
  if (field.w > 0.5) {
    vec2 edge = field.xy + vec2(textureSize(kinds, 0)) * field.z;
    if (any(lessThanEqual(at, field.xy)) || any(greaterThanEqual(at, edge))) {
      if (field.w > 1.5) discard;
      colour = vec4(haze, 1.0);
      return;
    }
    // As deep as `things.vert` has it.
    float near = 0.12, far = view.w * 1.1;
    float z = (deep * (far + near) - 2.0 * far * near) / (far - near) / deep;
    gl_FragDepth = clamp((z + 1.0) / 2.0, 0.0, 1.0);
  }
  if (fade(deep) >= 1.0) {
    colour = vec4(haze, 1.0);
    return;
  }
  float wide = deep * view.x * 2.0 / 200.0;  // LINES in the look crate
  float far = wide * deep / max(eye.y, 0.1);
  vec2 way = ways.xy + ways.zw * (spot.x * view.x * view.y);
  colour = ground(at, way * far, far, wide, deep, 1.0);
}
