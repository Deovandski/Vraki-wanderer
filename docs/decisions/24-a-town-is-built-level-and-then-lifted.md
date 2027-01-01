# 24. A town is built level and then lifted

**Decided by Claude, 2026-12-31.** That there are hills is Deovandski's: "I think you're close but we could put each one in a different hill", about OutBalls and InBalls ([issue 118](https://github.com/Deovandski/Vraki-wanderer/issues/118)), and "Build the hills".

## What was missing

The ground of a town was a plane. Both painters, everybody who walks, the doors, the rooms, the signs one reads and the Big Winga counted on that.

## What was weighed

- **A height for every thing.** Each of the many kinds of things, people, animals and doors would have to know of it, and whoever forgot one would leave it in the ground.
- **The town as a piece of the land around it,** which has heights already. Its ground is coarser than a street is wide, and a town's ground has its own pattern and its own cells.
- **Building on the level, and lifting all of it at the end.**

## What was chosen

The last one. A town is raised on a plane, as before. `Town::rise` says how much higher each spot really is, and there are only a few places that ask it:

- `Mesh::on_hills` lifts the corners of every square of the town and of whoever moves in it.
- `Scene::hills` is the ground of the hills, a mesh over the plane. Both painters paint it with the shader and the code that the land has.
- Whoever walks, flies, looks through the middle of the picture or stands in a room counts it in.

A hill is a grid of heights, one every 2 metres, and the ground is as flat between three of them as it is painted. So one walks on what one sees. A house stands on a level top, because a lifted house on a slope would lean. A town without hills pays nothing.

## What would change it

- The Atlas gets heights for its towns, which Deovandski asked for on the same day. They are read into the same grids, and `BATHS` in `town/src/hills.rs` goes away.
- Waterfall lies on two levels since [decision 26](26-one-cliff-between-the-halves-of-waterfall.md): a cliff is a line, and no grid.
- Houses on slopes: then a house needs a foot of its own, level under it.
