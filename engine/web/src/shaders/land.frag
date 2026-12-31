// The ground of the land between the towns, after `pattern.glsl`. `Soft::patch` in the soft crate does the same in Rust: change
// both.

in vec2 own;         // from the north west corner of its piece
in vec2 off;         // from the eye
in float deep;
flat in float shade;
uniform vec4 towns[2];  // the edges of the towns, from the eye: west, north, east, south

void main() {
  // There the towns have their own ground.
  for (int i = 0; i < 2; i++)
    if (all(greaterThan(off, towns[i].xy)) && all(lessThan(off, towns[i].zw))) discard;
  colour = ground(own, deep, shade);
}
