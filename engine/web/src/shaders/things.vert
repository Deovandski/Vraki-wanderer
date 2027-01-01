#version 300 es
// Everything that stands on the ground. The projection is `Camera`'s in the look crate.
precision highp float;

layout(location = 0) in vec3 at;
layout(location = 1) in vec2 uv;
layout(location = 2) in float side;
layout(location = 3) in vec2 skin;  // the texture's number, and the light on it
layout(location = 4) in float paint;  // a colour over the texture's, or 0
uniform vec3 eye;
uniform vec4 ways;
uniform vec4 view;
out vec3 texel;
out float shade;
out float deep;
out vec3 dye;
#ifdef CASTS
uniform vec4 casting[3];  // `extras.glsl` says what
#elif defined EXTRAS
out vec3 off;     // from the eye: east, up and south. For a flat picture, its middle
out float turns;  // is it a flat picture, which turns to whoever looks?
#endif

// `colour_of` in the look crate does the same in Rust: change both.
vec3 colour_of(float paint) {
  if (paint == 0.0) return vec3(1.0);
  float red = floor(paint / 2048.0);
  float green = floor((paint - red * 2048.0) / 32.0);
  float blue = paint - red * 2048.0 - green * 32.0;
  return vec3(red / 31.0, green / 63.0, blue / 31.0);
}

void main() {
#ifdef CASTS
  // As the sun sees it.
  vec3 off = vec3(at.x, at.y, at.z) + side * casting[0].xyz - eye;
  texel = vec3(uv, skin.x);
  shade = deep = 1.0;
  dye = vec3(1.0);
  gl_Position = vec4(
    (dot(off, casting[0].xyz) - casting[0].w) / SHADOWS_REACH,
    (dot(off, casting[1].xyz) - casting[1].w) / SHADOWS_REACH,
    -dot(off, casting[2].xyz) / SHADOWS_DEEP,
    1.0);
#else
#ifdef EXTRAS
  off = at - eye;
  turns = side == 0.0 ? 0.0 : 1.0;
#endif
  vec2 d = at.xz + side * ways.zw - eye.xz;
  float z = dot(d, ways.xy);
  float near = 0.12, far = view.w * 1.1;
  texel = vec3(uv, skin.x);
  shade = skin.y / 255.0;
  deep = z;
  dye = colour_of(paint);
  gl_Position = vec4(
    dot(d, ways.zw) / (view.x * view.y),
    (at.y - eye.y) / view.x - view.z * z,
    (z * (far + near) - 2.0 * far * near) / (far - near),
    z);
#endif
}
