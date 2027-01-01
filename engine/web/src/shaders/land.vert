#version 300 es
// The ground of the land. The projection is `Camera`'s in the look crate, as in `things.vert`.
precision highp float;

layout(location = 0) in vec4 at;  // from the corner of its piece, and the light on it
uniform vec3 eye;                 // from there too
uniform vec4 ways;
uniform vec4 view;
out vec2 own;
out vec2 off;
out float deep;
flat out float shade;
#ifdef EXTRAS
out float high;
#endif

void main() {
  vec2 d = at.xz - eye.xz;
  float z = dot(d, ways.xy);
  float near = 0.12, far = view.w * 1.1;
  own = at.xz;
  off = d;
  shade = at.w;
  deep = z;
#ifdef EXTRAS
  high = at.y - eye.y;
#endif
  gl_Position = vec4(
    dot(d, ways.zw) / (view.x * view.y),
    (at.y - eye.y) / view.x - view.z * z,
    (z * (far + near) - 2.0 * far * near) / (far - near),
    z);
}
