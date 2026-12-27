# 1. An engine of its own, in Rust, on WebGL 2

**Decided by Deovandski, 2026-12-27:** "could we do the render in Rust? I want to use that language, but if it conflicts with the pipeline then no", and "the whole idea of this is more for me to be able to test my technical prowess of architecting, show off skills, and be able to help fix issues."

## What was weighed

| Choice | For | Against |
|---|---|---|
| **Its own engine, Rust, WebGL 2** | The exact look, the smallest download, and it is ours to show | Culling, collision, controls and browser faults are ours too |
| three.js | The drawing groundwork is done and well tested | 137 KB zipped for the parts a town needs, and it isn't Rust |
| Bevy, or `wgpu` alone | Rust, and newer graphics | `wgpu` for WebGL 2 browsers came to 711 KB zipped, against 23 KB for WebGL 2 called directly (measured in the research) |
| Godot | He knows it from Sinoi and Lenders | A first download of about 10 MB, and it wouldn't be his engine |

The website template asks to pick a game's engine by its questions first. The answers here: the browser only, 3D, small enough to open on a phone, no store, and the engine itself is the point.

## What follows

- WebGL 2 is called straight from Rust through `web-sys`. No graphics library in between.
- `unsafe` is forbidden in every crate.
- The Atlas gives plain JSON and pictures, so the language never touches the pipeline.

**What would change it:** WebGL 2 being dropped by browsers, or the painter costing more work than the world does.
