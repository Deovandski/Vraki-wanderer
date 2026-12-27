#version 300 es
// `Soft::flat` in the soft crate does the same in Rust: change both.
precision highp float;
precision highp sampler2DArray;

in vec3 texel;
in float shade;
in float deep;
uniform vec4 view;
uniform vec3 haze, sun, lamplight;
uniform vec2 lamps;  // whether windows are lit, and whether what shines in the rain is
uniform sampler2DArray textures;
out vec4 colour;

void main() {
  vec4 paint = texture(textures, texel);
  if (paint.a < 0.5) discard;
  vec3 lit = paint.rgb * sun * shade;
  float faded = min(1.0, (deep / view.w) * (deep / view.w));
  bool in_rain = paint.a > 0.85 && paint.a < 0.95;
  if (in_rain ? lamps.y > 0.0 : paint.a < 0.85 && lamps.x > 0.0) {
    // A lit window shines through the haze.
    lit = in_rain ? mix(paint.rgb, vec3(1.0), 0.25) : lamplight;
    faded *= faded;
  }
  colour = vec4(mix(lit, haze, faded), 1.0);
}
