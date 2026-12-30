#version 300 es
// `Soft::flat` in the soft crate does the same in Rust: change both.
precision highp float;
precision highp sampler2DArray;

in vec3 texel;
in float shade;
in float deep;
in vec3 dye;
uniform vec4 view;
uniform vec3 haze, sun, lamplight;
uniform vec2 lamps;  // whether windows are lit, and whether what shines in the rain is
uniform sampler2DArray textures;
out vec4 colour;

void main() {
  vec4 paint = texture(textures, texel);
  if (paint.a < 0.5) discard;
  bool halo = paint.a < 0.6;
  if (halo && lamps.x == 0.0) discard;
  paint.rgb *= dye;
  vec3 lit = paint.rgb * sun * shade;
  float faded = min(1.0, (deep / view.w) * (deep / view.w));
  // How it is painted: `textures` in the look crate.
  bool in_rain = paint.a > 0.87 && paint.a < 0.95;
  bool own = halo || paint.a > 0.81 && paint.a < 0.87;
  if (in_rain ? lamps.y > 0.0 : paint.a < 0.87 && lamps.x > 0.0) {
    // A lit window shines through the haze.
    lit = in_rain ? mix(paint.rgb, vec3(1.0), 0.25) : own ? paint.rgb : lamplight;
    faded *= faded;
  }
  colour = vec4(mix(lit, haze, faded), 1.0);
}
