// The ground of the land between the towns, after `pattern.glsl`. `Soft::patch` in the soft crate does the same in Rust: change
// both.

in vec2 own;         // from the north west corner of its piece
in vec2 off;         // from the eye
in float deep;
flat in float shade;
#ifdef EXTRAS
in float high;  // over the eye
#endif
uniform vec4 towns[2];  // the edges of the towns, from the eye: west, north, east, south

void main() {
  vec2 right = dFdx(own), below = dFdy(own);
  // There the towns have their own ground.
  for (int i = 0; i < 2; i++)
    if (all(greaterThan(off, towns[i].xy)) && all(lessThan(off, towns[i].zw))) discard;
  float a = length(right), b = length(below);
#ifdef EXTRAS
  from_eye = vec3(off.x, high, off.y);
#endif
  colour = ground(own, a > b ? right : below, max(a, b), min(a, b), deep, shade);
}
