// The sky and a town's ground, after `pattern.glsl` and `sky.glsl`. `Soft::sky_and_ground` in the soft crate does the same in Rust: change
// both.
// `field.w` is 0 where the ground goes on to the haze, 1 where it ends at its edge and the land begins, and 2 for
// another town, over what is in the picture already.

in vec2 spot;
uniform vec3 eye;
uniform vec4 ways;    // ahead (east, south), right (east, south)

void main() {
  float up = spot.y + view.z;
  float down = -up * view.x;
  gl_FragDepth = 1.0;
  if (down <= 0.0 || eye.y <= 0.0) {
    if (field.w > 1.5) discard;
    vec2 flat_way = ways.xy + ways.zw * (spot.x * view.x * view.y);
    colour = vec4(sky_at(up, vec3(flat_way.x, up * view.x, flat_way.y)), 1.0);
#ifdef AFTER
    colour.a = 1.0 - shines;
#endif
    return;
  }
  float deep = eye.y / down;
#ifdef AFTER
  bool lies = true;
#else
  bool lies = field.w > 0.5;
#endif
  vec2 at = eye.xz + ways.xy * deep + ways.zw * (spot.x * view.x * view.y * deep);
  if (field.w > 0.5) {
    vec2 edge = field.xy + vec2(textureSize(kinds, 0)) * field.z;
    if (any(lessThanEqual(at, field.xy)) || any(greaterThanEqual(at, edge))) {
      if (field.w > 1.5) discard;
      colour = vec4(haze, 1.0);
      return;
    }
  }
  if (lies) {
    // As deep as `things.vert` has it.
    float near = 0.12, far = view.w * 1.1;
    float z = (deep * (far + near) - 2.0 * far * near) / (far - near) / deep;
    gl_FragDepth = clamp((z + 1.0) / 2.0, 0.0, 1.0);
  }
  if (fade(deep) >= 1.0) {
    colour = vec4(haze, 1.0);
    return;
  }
  float wide = deep * view.x * 2.0 / quality.x;
  float far = wide * deep / max(eye.y, 0.1);
  vec2 way = ways.xy + ways.zw * (spot.x * view.x * view.y);
#ifdef EXTRAS
  from_eye = vec3(at.x - eye.x, -eye.y, at.y - eye.z);
#endif
  colour = ground(at, way * far, far, wide, deep, 1.0);
}
