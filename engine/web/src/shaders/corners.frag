#version 300 es
// How much less light corners get, from how deep the picture is: for each dot, how many spots around it are behind something.
precision highp float;

in vec2 spot;
uniform vec4 view;  // as in `pattern.glsl`
uniform highp sampler2D depths;
out vec4 colour;

const float NEAR = 0.12;
const int SPOTS = 12;

// How far ahead a dot is, in metres.
float ahead(vec2 at) {
  float far = view.w * 1.1;
  float z = textureLod(depths, at * 0.5 + 0.5, 0.0).r * 2.0 - 1.0;
  return 2.0 * far * NEAR / (far + NEAR - z * (far - NEAR));
}

// Where it is from the eye: right, up and ahead. The view only ever turns around what is upright, so up is up.
vec3 place(vec2 at) {
  float z = ahead(at);
  return vec3(at.x * view.y * view.x * z, (at.y + view.z) * view.x * z, z);
}

// The nearer one of two ways along the same skin.
vec3 along(vec3 p, vec3 a, vec3 b) {
  return abs(a.z - p.z) < abs(b.z - p.z) ? a - p : p - b;
}

void main() {
  vec3 p = place(spot);
  colour = vec4(1.0);
  if (p.z > 70.0) return;
  vec2 dot_wide = 2.0 / vec2(textureSize(depths, 0));
  vec3 x = along(p, place(spot + vec2(dot_wide.x, 0.0)), place(spot - vec2(dot_wide.x, 0.0)));
  vec3 y = along(p, place(spot + vec2(0.0, dot_wide.y)), place(spot - vec2(0.0, dot_wide.y)));
  vec3 faces = normalize(cross(x, y));
  if (dot(faces, p) > 0.0) faces = -faces;
  // Never less than some dots wide, or there is nothing to see far away.
  float reach = max(0.8, p.z * dot_wide.y * view.x * 4.0);
  ivec2 cell = ivec2(gl_FragCoord.xy) & 3;
  float turn = float((cell.x * 4 + cell.y * 9 + (cell.x ^ cell.y) * 2) & 15) / 16.0;
  float hidden = 0.0;
  for (int i = 0; i < SPOTS; i++) {
    // A spiral over the half ball before the skin.
    float n = (float(i) + 0.5) / float(SPOTS);
    float round_it = (float(i) * 0.618 + turn) * 6.2832;
    float up = 1.0 - n;
    float flat_ = sqrt(1.0 - up * up);
    vec3 way = vec3(cos(round_it) * flat_, sin(round_it) * flat_, up);
    vec3 side = normalize(abs(faces.y) > 0.9 ? cross(faces, vec3(1.0, 0.0, 0.0)) : cross(faces, vec3(0.0, 1.0, 0.0)));
    vec3 q = p + faces * 0.03 * p.z * view.x + (side * way.x + cross(faces, side) * way.y + faces * way.z) * reach * (0.25 + 0.75 * fract(n * 5.0 + turn));
    if (q.z < NEAR) continue;
    vec2 at = vec2(q.x / (view.y * view.x), q.y / view.x) / q.z - vec2(0.0, view.z);
    if (any(greaterThan(abs(at), vec2(1.0)))) continue;
    float there = ahead(at);
    // Something far before it hides it from the eye and not from the light.
    hidden += step(there, q.z - 0.02) * (1.0 - smoothstep(reach, reach * 2.0, p.z - there));
  }
  float less = hidden / float(SPOTS) * (1.0 - smoothstep(40.0, 70.0, p.z));
  colour = vec4(vec3(1.0 - less), 1.0);
}
