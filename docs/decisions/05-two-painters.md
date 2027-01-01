# 5. Two painters behind one scene

**Decided by Claude, 2026-12-27.**

The engine turns a town into a scene: triangles, textures and light, with no word about who draws them. Two painters read it:

- **WebGL 2** draws it on the graphics card. It is the one visitors get.
- **Software** draws it on the processor, at the same low resolution, pixel by pixel.

The second one is there because it needs nothing. It runs in CI, where there is no graphics card, and paints each town from fixed spots, so a pull request can show before and after. It runs in a browser without WebGL 2, so nobody meets a black page. And on the debug screen one key swaps the two: if only one of them draws something wrong, the fault is in that painter, and if both do, it is in the town.

The picture is 200 lines high on purpose, so the software painter keeps up. Since 2027-01-01 a visitor can choose more ([decision 26](26-three-levels-and-a-watch.md)).

**What it costs:** the ground's pattern, the haze and the mean of what a dot covers are written twice, once in Rust and once in the shader. They are small, they sit next to each other in `engine/look`, and each says so.
