#version 300 es
// One triangle over the whole picture. `spot` goes from -1 to 1, y up.
out vec2 spot;
void main() {
  spot = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2) * 2.0 - 1.0;
  gl_Position = vec4(spot, 0.0, 1.0);
}
