# 10. Gandew is three rings around its mountain

Claude's choice, 2026-12-27.

## What was asked for

Gandew is one of the four kingdoms, and nobody could walk there. The Atlas draws it from the front, "as a mountainside: up is higher, not north", because that is how it looks best on a map. A walk needs the ground from above.

## What was chosen

The World Lore says what one would see from above: "near 90-degree steps cut into the mountain, each one a massive circle around it", and "there is no way to connect the three tiers from the outside". The Atlas's drawing gives the rest:

| From the drawing | In the walk |
|---|---|
| How wide a step is drawn | How wide its ring is: 3.4 km across for Low Gandew, 2.3 for Mid and 1.5 for High |
| Where something stands from left to right | How far around the ring it stands |
| How high something is drawn | Which step it is on |
| The front of the drawing | South |

Every spot of the walk has its place in the drawing again, so the minimap works as in any other town.

## What is this engine's own

- A step is 112 metres deep, and the wall behind it is 42 metres high before the mountain leans back.
- Each step has four doors into the mountain, one of them in the middle of the front. The roads to Flatland, Sundeath and Sunland end at the nearest door of Low Gandew.
- One changes steps inside the mountain, by elevator or by stairs ([decision 11](11-passages.md)), or with the town's map.
- All three steps lie at one height in the engine, because they are too far apart to see one from another. One looks up at the mountain, but not down at the step below.

## What would change it

- The Atlas draws Gandew from above, or gives each step a depth and a height.
- The Atlas draws more of its second view, `gandew-inside` in `drafts/sides.json`. For now that has the three gates and no floor.
