# The engine

How the Rust half of this repository is put together. Why it is so is in [decisions/](decisions/README.md).

## The crates

Each crate does one job and can't see the ones to its right.

```
atlas ──▶ town ──▶ look ──▶ soft
            │        │        │
            └▶ walk ─┼────────┼──▶ web      (the browser)
                     └────────┴──▶ inspect  (the command line and CI)
```

| Crate | Its job | Knows nothing about |
|---|---|---|
| `atlas` | Reads the Atlas's files, refuses what it doesn't understand, remembers the line of every item | Metres, pictures |
| `town` | Raises a town: ground, buildings, trees, what one bumps into. Checks that all of it can be walked to | Colours, triangles |
| `look` | Colours, textures, triangles, the camera, the light | How any of it reaches a screen |
| `soft` | Paints a scene on the processor | Browsers |
| `walk` | Moves a walker over any land, bumps into things, keeps the clock | Towns, pictures |
| `web` | WebGL 2, and what the page calls | |
| `inspect` | Raises and checks every town, paints pictures of them, packs the files for the website | |

## From a file to a frame

1. `atlas` reads a layout. Each item keeps its line, its basis and its source in the Atlas's words.
2. `town::raise` makes it metres. The country around the town comes from the world map, then water, streets, buildings, a city's lots, and trees, in that order.
3. `look` turns the town into triangles, in squares of 64 m, and only the squares near the camera.
4. A painter draws it 200 lines high. The page enlarges it with hard pixels.

`walk` runs between frames, in fixed steps of 1/120 of a second, so a slow phone and a fast computer walk the same way.

## Tracing a picture back to the Atlas

Everything a town holds has a source: an item of a layout, or a rule of this engine applied to one. The debug screen shoots a ray through the middle of the view, takes the first thing it meets, and shows its source: the file, the line and the commit, as a link. For the ground, the town asks which item laid it.

## Units and directions

Metres. x to the east, z to the south, y up. A turn of 0 looks north and goes clockwise. The Atlas's own y is this engine's z.

## Adding to it

| You want to… | Do this |
|---|---|
| Give a kind of building its own shape | A `Stand` in `town/src/thing.rs`, its triangles in `look/src/mesh.rs`, and its solid in `town/src/solid.rs` |
| Change how a town is laid out | The Atlas. Open an issue there |
| Read another file of the Atlas | A reader in `atlas/`, its name in the daily copy, and a test with half a file |
| Change a colour | The Atlas's palette in `look/src/palette.rs` |
| Add a line to the debug screen | `web/src/debug.rs` |
