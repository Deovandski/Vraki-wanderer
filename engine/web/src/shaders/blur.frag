#version 300 es
// The glow: first what shines in the picture, in a smaller one, and then that spread to the sides, and up and down.
precision highp float;

in vec2 spot;
uniform sampler2D picture;
uniform vec2 small;  // how large the smaller picture is
uniform vec2 way;    // from one spot to the next, or nothing for what shines
out vec4 colour;

void main() {
  vec2 at = spot * 0.5 + 0.5;
  if (way == vec2(0.0)) {
    vec2 off = 0.25 / small;
    vec3 sum = vec3(0.0);
    for (int i = 0; i < 4; i++) {
      vec4 c = textureLod(picture, at + off * vec2(i % 2 * 2 - 1, i / 2 * 2 - 1), 0.0);
      sum += c.rgb * (1.0 - c.a);
    }
    colour = vec4(sum / 4.0, 1.0);
    return;
  }
  vec3 sum = textureLod(picture, at, 0.0).rgb * 0.227;
  float much[4] = float[4](0.1946, 0.1216, 0.0541, 0.0162);
  for (int i = 0; i < 4; i++) {
    vec2 off = way * float(i + 1);
    sum += (textureLod(picture, at + off, 0.0).rgb + textureLod(picture, at - off, 0.0).rgb) * much[i];
  }
  colour = vec4(sum, 1.0);
}
