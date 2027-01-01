# 26. One cliff between the two halves of Waterfall

**Decided by Deovandski, 2027-01-01:** "Build it", to the question whether Waterfall's upper half should be built on top of its cliff. Where exactly the wall runs is Claude's choice.

## What was missing

Both halves of Waterfall lay at one height. Between them was a strip of air, a kilometre wide: from the lower city it looked like a wall, and from the upper one like an edge. North of the upper city the land had the Atlas's cliff once more.

## What the Atlas says

- The layout of the city has the upper half 2,153 metres over the lower one: 10,764 steps of 20 cm. A tenth of that is 215.3 metres.
- The layout draws the face of the cliff between them from the front, so it is a wide strip on the map, with the Halfway Inn in the middle.
- The heights of the whole map have a cliff too. It went around both halves at first, so the upper city lay at the foot of it. Since the Atlas's pull request 159 (2027-01-01) it runs between them, from the corner of the plains through the Halfway Inn to their next corner.

## What was weighed

- **A slope over the whole strip.** It is a hill then, and no cliff with falls.
- **The wall right behind the lower city, or right under the upper one.** The other city is a kilometre away from it then, and the inn hangs in the air or stands on a meadow.
- **The wall where each city has it.** The upper city lies in the north west of the strip and the lower one in the south east.

## What was chosen

The last one. Nothing in either city moves.

- `town/src/falls.rs` lays one line from west to east: along the edge of the upper city, past the back of the Halfway Inn, and along the back of the lower city. `Town::rise` is 215.3 metres north of it, half of that on the ledge of the inn, and nothing south of it. [Decision 24](24-a-town-is-built-level-and-then-lifted.md) does the rest.
- The land beside the town has the Atlas's cliff. In the west it is the same line. In the east the wall of the town stands up to 27 pixels of the map farther south, at the back of the lower city, and the slope around the town joins the two. The picture has it before that on the left and now on the right, from the lower city to the east.
- The upper city is as high as the Tolerideme Sea, whose water goes on in its river. So the lower one lies 1.7 metres over the sea.
- The elevators are two stations a kilometre apart, as the Atlas draws them, with cables between them.
- No boat goes over the falls, and nobody walks over the edge. A Big Winga gets up the wall, and sinks slowly when it comes over the edge.

![The cliff east of the lower city, before and now, seen from two spots](../pictures/waterfall-cliff-east.png)

## What would change it

- The Atlas says where the face stands on the ground, and not only how it looks from the front.
