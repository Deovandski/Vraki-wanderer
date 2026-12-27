#version 300 es
// `Soft::flat` in the soft crate does the same in Rust: change both.
precision highp float;
precision highp sampler2DArray;

in vec3 texel;
in float shade;
in float deep;
uniform vec4 view;
uniform vec3 haze, sun, lamplight;
uniform float lamps;
uniform sampler2DArray textures;
out vec4 colour;

void main() {
  vec4 paint = texture(textures, texel);
  if (paint.a < 0.5) discard;
  vec3 lit = paint.rgb * sun * shade;
  if (paint.a < 0.9) lit = mix(lit, lamplight, lamps);
  float faded = min(1.0, (deep / view.w) * (deep / view.w));
  colour = vec4(mix(lit, haze, faded), 1.0);
}
