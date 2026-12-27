#version 300 es
// Everything that stands on the ground. The projection is `Camera`'s in the look crate.
precision highp float;

layout(location = 0) in vec3 at;
layout(location = 1) in vec2 uv;
layout(location = 2) in float side;
layout(location = 3) in vec2 skin;  // the texture's number, and the light on it
uniform vec3 eye;
uniform vec4 ways;
uniform vec4 view;
out vec3 texel;
out float shade;
out float deep;

void main() {
  vec2 d = at.xz + side * ways.zw - eye.xz;
  float z = dot(d, ways.xy);
  float near = 0.12, far = view.w * 1.1;
  texel = vec3(uv, skin.x);
  shade = skin.y / 255.0;
  deep = z;
  gl_Position = vec4(
    dot(d, ways.zw) / (view.x * view.y),
    (at.y - eye.y) / view.x - view.z * z,
    (z * (far + near) - 2.0 * far * near) / (far - near),
    z);
}
