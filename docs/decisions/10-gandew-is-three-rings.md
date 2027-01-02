# 10. Gandew is three rings around its mountain

Claude's choice, 2026-12-27. Changed on 2027-01-01, after Deovandski "found an invisible wall in gandew low tier that does not let me travel by big winga out of the mountain".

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
- A step lies as much higher than the lowest one as the Atlas says, a tenth of it like all heights here, but never so little that the wall behind the step below has no room. So High Gandew is 180 metres up, as on the Atlas, and Mid Gandew 54 instead of 20.
- The shape of the rock between the steps (`land/src/steps.rs`), and how high the mountain is over High Gandew: 72 metres over its street. The Atlas's 200 are 20 here, less than the wall.
- Each step has four doors into the mountain, one of them in the middle of the front. The roads to Flatland, Sundeath and Sunland end at the nearest door of Low Gandew.
- One changes steps inside the mountain, by elevator or by stairs ([decision 11](11-passages.md)), or with the town's map.

## Since 2027-01-01 the steps stand on a mountain

At first all three steps lay at one height with nothing but air beyond their edges, and one left by the map. That was an invisible wall for whoever can fly. Now each has its own height, and the land is under, between and around them. A Big Winga flies out over any edge and back onto any step. On foot the low wall at the edge holds, and the gates are as they were.

Nothing in the town moved. `Town::rise` lifts each step, as it does the hills of the bathhouses ([decision 24](24-a-town-is-built-level-and-then-lifted.md)). The halls lie in the middle of the same circle, under the mountain's top: whether one is in a hall or flies over it depends on where one came from, as with the floors that lie beside a town.

## What would change it

- The Atlas draws Gandew from above, or gives each step a depth.
- The Atlas draws more of its second view, `gandew-inside` in `drafts/sides.json`. For now that has the three gates and no floor.
