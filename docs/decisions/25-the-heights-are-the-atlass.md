# 25. The heights of the land are the Atlas's

**Decided by Deovandski, 2026-12-31.** He asked the Atlas for "a default elevation system across the map on grid system that makes sense that retains just enough info for all the different users of the data to build from", and "Also go ahead and do the ocean/lake too". How the walk reads it is Claude's choice.

## What was missing

The walk had a height every 75 km, from a file that is there for the wind. The rest it made up by the kind of ground: grass lay 11 metres over the sea, and a mountain 56. All water lay at the height of the sea, so the Tolerideme Sea did too, which is 2,170 metres up on the Atlas.

## What was weighed

- **Going on from the old file,** with more rules for lakes and cliffs. Each of them would be a fact that only this engine has.
- **Reading the Atlas's grid as it is,** straight between its spots. Then the land has no hill smaller than 400 metres.
- **Reading it, and adding only what is smaller.** The Atlas says that a game may: "both are right as long as the spots of the grid keep their heights".

## What was chosen

The last one.

- `atlas::Heights` reads `elevation/made/elevation.json` and leaves out what lies past a cliff, as the Atlas's own reader does. A test holds it to the Atlas's examples.
- Everything is a tenth as high, as before ([decision 16](16-the-land-between-the-towns.md)).
- The hills in between are as high as the Atlas's `relief` says for the zone. Since [decision 29](29-each-range-has-its-own-shape.md) they are ridges and gullies in a rugged range. They are nothing where the grid has a spot, and a test over the whole map holds every such spot to the Atlas.
- Each water stands at its own height. A lake is level. A river that the walk digs falls evenly from one end to the other, and a bridge lies on the water under it.
- A town lies as high as the nearest water, because its own water goes on in that, and else where the Atlas has it.
- A cliff is about 30 metres wide, and nobody climbs it on foot. A road that the Atlas's line leads over the edge of one and back is laid anew on top of it.

The wind follows the same heights since 2027-01-01 (Deovandski's answer on the Atlas's [issue 157](https://github.com/Deovandski/vraki-atlas/issues/157)). It still reads `weather/ground.json`, which the Atlas now makes from `elevation.json`, so nothing changed in this engine.

## What would change it

- Waterfall has two heights since [decision 26](26-one-cliff-between-the-halves-of-waterfall.md), and the cliff of the Atlas runs between them here.
- The Atlas gets heights inside of towns. Then the two hills of [decision 24](24-a-town-is-built-level-and-then-lifted.md) come from there.
