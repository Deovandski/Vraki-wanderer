#version 300 es
// Puts the picture on the page, with the extras that need all of it.
precision highp float;

in vec2 spot;
uniform sampler2D picture;  // the alpha is 1 for most, and less for what shines by itself
uniform vec4 view;          // as in `pattern.glsl`
#ifdef CORNERS
uniform sampler2D corners;
uniform highp sampler2D depths;

float ahead(ivec2 at) {
  float near = 0.12, far = view.w * 1.1;
  float z = texelFetch(depths, clamp(at, ivec2(0), textureSize(depths, 0) - 1), 0).r * 2.0 - 1.0;
  return 2.0 * far * near / (far + near - z * (far - near));
}
#endif
#ifdef GLOW
uniform sampler2D glow;
#endif
out vec4 colour;

void main() {
  ivec2 at = ivec2(gl_FragCoord.xy);
  vec4 c = texelFetch(picture, at, 0);
#ifdef CORNERS
  // The mean of four by four dots, which have a different spiral each, and only of those at the same skin.
  float here = ahead(at), sum = 0.0, all = 0.0;
  for (int y = -2; y < 2; y++)
    for (int x = -2; x < 2; x++) {
      ivec2 p = clamp(at + ivec2(x, y), ivec2(0), textureSize(corners, 0) - 1);
      float same = abs(ahead(p) - here) < 0.06 * here + 0.1 ? 1.0 : 0.001;
      sum += texelFetch(corners, p, 0).r * same;
      all += same;
    }
  float haze = min(1.0, here / view.w * (here / view.w));
  c.rgb *= mix(1.0, sum / all, 0.75 * (1.0 - haze) * c.a);
#endif
#ifdef GLOW
  vec3 more = textureLod(glow, spot * 0.5 + 0.5, 0.0).rgb * 0.9;
  c.rgb += more * (1.0 - c.rgb);
#endif
  colour = vec4(c.rgb, 1.0);
}
