# From the Atlas to the walk: what is a fact, and how a shape could travel

A proposal by Claude, 2026-12-30, for Deovandski and for whoever works on Vraki Atlas. Nothing here is decided. **The Atlas decides what it stores and in which form;** this page says what the walk needs, what it can read, and what each way costs.

## What was asked for

Deovandski, 2026-12-30: "we should allow 3D models or something of the sort for a better pipeline structure", and "anything factual is stored on the Atlas, not on other places". The HusbandOutWorld project makes the Atlas's changes. This repository only reads.

Today the Atlas says where a place is and what it is called. How it looks, how large it is and what stands around it is often in this engine's code, some of it from the World Lore and much of it made up. When one of those is wrong, it can't be corrected in the Atlas. That is the gap.

## What is only in this engine now

| File | What is in it |
|---|---|
| [`atlas/rules.json`](atlas/rules.json) | 57 rules and sizes, each with whether the World Lore says so, the file it is in, and where the Atlas could keep it. At its end is what isn't about Vraki and stays here. |
| [`atlas/kinds.json`](atlas/kinds.json) | 120 kinds of things. 21 look as they do in a picture, 35 go by the World Lore's words, and 64 are this engine's idea. 52 are one of a kind and need a shape. For the other 68 it is enough to say that one stands there. |
| [`atlas/placed.json`](atlas/placed.json) | What stands at 251 named places and in 18 rooms, with the Atlas's own ids, in metres. Made by `inspect facts`, never by hand. |

`at` in `placed.json` is metres to the right and to the back of the first thing of that place, for somebody who looks at its front. `turn` is degrees clockwise from the first thing's own direction.

To make `placed.json` again: `cd engine && cargo run --release -p inspect -- facts ../atlas ../docs/atlas/placed.json`. A test fails when a kind in it has no line in `kinds.json`.

## Four things the Atlas could store

They are in the order of how much they bring for how little.

### 1. Sizes, and what a road is made of

A few more keys in files that the walk copies already. No new format.

| Where | Key | Why |
|---|---|---|
| a side in `drafts/sides.json` | metres for one unit of its picture, with `basis` and `source` | Without it the walk has to guess how large a building is. Sanbi Castle came out too large that way (below). |
| a way in `drafts/layouts/` | `surface`: one word, such as `flagstone`, `earth`, `sand`, `planks` | Vol 1 and Vol 2 show irregular flagstones in Sanbi. The walk paves every street in every town with the same stones. |
| a way in `drafts/layouts/` | `width` in metres | 630 of 1,033 ways one can walk on have none. |
| a town in `drafts/pixel.json` | how its houses stand: a style ([below](#houses-that-stand-as-they-do-in-each-town)) | Every city's houses follow the same rule of this engine. |
| a place in `drafts/layouts/` | its size in metres, its floors, and which way its front looks | The walk goes by the kind of house. |

The walk would read a `surface` as the kind of ground under one's feet. A word it doesn't know stops the daily copy and says which word, so no road is ever paved with the wrong thing in silence.

### 2. What stands at a place

A list on a place: what, where, how large and which way, as in `placed.json`. For everything that isn't one of a kind: barrels, tables, nests, signs. Each line has its own `basis`, so a pick of this engine can go in as `proposed` and become `stated` when Deovandski says so.

### 3. Shapes

For what there is only one of. A shape is a small file of numbers: boxes, rings, balls and tubes, in metres, each with the name of a material.

This repository has a try at it: [`atlas/examples/sanbi-fountain.json`](atlas/examples/sanbi-fountain.json), and a reader that only `inspect` has. On the left the fountain as the walk has it, on the right the one in that file, which follows the picture in Vol 1:

![Sanbi's Fountain twice: a thin fish on a column of water, and a large round fish in its basin](pictures/shapes.png)

`SHAPE=../docs/atlas/examples/sanbi-fountain.json inspect picture ../atlas sanbi out.png 360 173.5 165` paints it.

### 4. Models

A `.glb` file (glTF 2.0), made in Blender or any other 3D program. For what numbers describe badly: a face, a statue of three people, a beast.

## What each way costs

| | Shapes | Models | Both |
|---|---|---|---|
| Who can make one | Claude, or anybody with a text editor | Whoever knows a 3D program | |
| What a change looks like in a pull request | One reads which number changed | "Binary file changed", so it needs a picture beside it | |
| The fountain's size | 3.5 KB, 1 KB as it is sent | About 90 KB for the same 1,252 triangles (worked out, not measured) | |
| What the walk needs | The reader is written: about 350 lines, no new package | A reader for glTF, and a way to fit its materials into this engine's 256 small textures, of which 249 are taken | the sum |
| Can the Atlas draw from it too? | Yes: its pixel pictures are drawn by code, from numbers | Only with a renderer of its own | |
| What can go wrong | A shape is never as fine as a drawing | Too many triangles, a texture that doesn't fit the pixel look, a model whose licence nobody wrote down | |

**What this page recommends: shapes for nearly everything, and room for a model where a shape isn't enough.** A shape file could name a `.glb` as one of its parts later, so beginning with shapes closes no door.

## Rules for either

The same as for all the walk takes from the Atlas ([ENGINE.md](ENGINE.md), [decision 2](decisions/02-data-flows-one-way.md)):

- **Copied and checked, never run.** The daily copy takes files, and refuses one with a word, a shape or a key it doesn't know. A `.glb` may hold triangles and names of materials, and nothing that points outside of the file, moves or runs.
- **Tied to the Atlas's ids.** A shape names the place it stands at. A place without a shape looks as it does today, so the Atlas can add them one at a time.
- **In metres,** with the middle of its foot at 0, and its front looking at whoever arrives.
- **`basis` and `source`,** once for how it looks and once for its size, because those often differ: the fountain is drawn, and its size is measured by eye.
- **What isn't known is written down.** The fountain's file says that no picture shows the back of the fish.
- **Materials are words with a colour,** so that a season, the night and the rain work on them as on everything else.
- **Limits:** 9,000 corners and 8 materials for one thing, for now. All of Sanbi that one sees at once is about 27,000 triangles.
- **What one bumps into** goes by its width and depth, unless the shape says otherwise.
- **A model names who made it, and its licence.**

## Two places in Sanbi that show the gap

### Sanbi Castle is too large, and the minimap draws it larger still

![Sanbi's minimap with the castle's true size drawn on it: the walk's in red, the novels' in yellow, and the Atlas's spot for the fountain in pink](pictures/castle-size.png)

| | The house | The grounds |
|---|---|---|
| On the minimap | about 228 m long | 524 by 359 m |
| In the walk | 68 m long | 122 by 75 m |
| By the pictures in Vol 1 and Vol 2 | about 40 m long, floors of about 4 m | about 72 by 44 m |

Deovandski, 2026-12-30, about the house: "Yes, 40 metres".

- **The spot is right,** and so is the scale of the town.
- **The walk's size is a guess.** The Atlas's plan of the grounds (`sanbi-castle-grounds`) has no size in metres, so this engine took 0.2 m for each of its units. With a house of 40 m it is about 0.118 m.
- **The minimap isn't to scale there.** The Atlas's picture draws landmarks as symbols, several times larger than life, so that one can see them. The castle is the largest of them. That is why somebody who stands before the wall in the walk seems to stand inside the castle on the minimap.

**What the Atlas would store:** the metres for a unit of that plan, stated. The walk then reads it, and nothing is changed by hand here. Whether the picture should draw the castle smaller is the Atlas's to decide.

### Sanbi's Fountain

| | The World Lore and the novels | The walk |
|---|---|---|
| Where | "Located by the castle's only exit" (Kingdoms.md), straight in front of the gate, where the main road meets the ring road | 54 m east of the gate's middle, where the Atlas has it |
| The fish | Large and round, pale blue, fills the middle of the basin, with white eyes, long pupils and three feelers on its head | Thin and small, on top of a column |
| The water | Falls from the fish into the basin | A column of it, with two bowls |
| The basin | Low, round, of pale blue cut stone | Low, round, of pale stone |
| The ground around it | Irregular flagstones | The same stones as in every town |

Deovandski takes the fountain's spot and the shared road to the Atlas himself. The inside of the castle comes later, as he asked.

## Houses that stand as they do in each town

Deovandski, 2026-12-30: "the houses seem to be just randomly spread, but that's not how it needs to look." In Sanbi they are "a bit disorganized", those near the castle are "usually three stories tall and get to one story or two stories the farther it goes from the center". In the Tolerideme Kingdom they are "very strictly organized and very neatly packed, almost down to the millimeter".

He is right about both, and the World Lore had half of it already:

| | Deovandski and the World Lore | The Atlas's map | The walk |
|---|---|---|---|
| Sanbi, floors | Three near the castle, two or one farther out | Two sizes, more of the tall ones towards the middle of the town | One, and two for 17 of 100 houses. The same 200 m from the castle and 800 m |
| Sanbi, order | A bit disorganized. "Close to the castle they are glued to each other" | Wall to wall | 0.6 m apart. Within 200 m of the castle, 25 of 100 neighbours stand more than 10 degrees askew |
| Sanbi, roofs | "Orange or blue" | Blue | Blue |
| Tolerideme, floors | "All constructions tend to be vertical (~5 floors) and nearly identical" | Two sizes, as in every town | One, and two for 17 of 100 |
| Tolerideme, order | Strict, and packed almost to the millimetre | As in every town | As in every town, with widths from 7.5 to 11.5 m |

**Does the walk ignore something of the Atlas's?** No data. The Atlas stores no small house of a city on purpose: only its major roads, how full its blocks are (`houses`) and the colours. Both the map and the walk then fill the blocks by a rule in their own code, and neither rule knows one town from another. In the villages of Tolerideme's kingdom every house is in the Atlas, laid out by Claude along the lanes, and the walk uses those as they are.

**What the Atlas would store** is a style: one for a kingdom, and one for a town where it differs. The names are only a suggestion.

```json
"sanbi": {
  "order": "loose",
  "gap": 0,
  "floors": { "from": "sanbi-sanbi-castle", "metres": [[0, 3], [250, 2], [700, 1]] },
  "alike": 0.3,
  "basis": "stated",
  "source": "Deovandski, 2026-12-30; Kingdoms.md"
},
"tolerideme": {
  "order": "strict",
  "gap": 0,
  "floors": 5,
  "alike": 1,
  "basis": "stated",
  "source": "Deovandski, 2026-12-30; Kingdoms.md"
}
```

- `order`: `strict` is one grid for a whole district, with every house in line. `loose` follows each road, a little off the line.
- `floors`: one number, or how many at which distance from a place. The distances above are made up. Only Deovandski can say where three floors end.
- `gap`: metres between two houses. 0 is wall to wall.
- `alike`: 1 is every house the same width, depth and colour, 0 is each its own.

The walk would read it where it fills the blocks (`engine/town/src/city.rs`), and the Atlas's map could use the same numbers, so that both show the same town. Without a style, a town stays as it is. That is one pull request here, once the Atlas has the first style.

## Shops, each at its own spot

Deovandski, 2026-12-30: "to have physical locations for the different type of markets", with the shops of Sinoi and "common medieval ones like blacksmith", so that "we establish all those points on the actual map". The Atlas gets those spots. This engine places none of them itself.

What the walk does today with a new spot in a layout's `places`:

- It stands a house there, gives it a room, puts it on the minimap's list and lets one travel to it. No change here is needed for that.
- What kind of house it is goes by the spot's `kind`. It knows `market`, `workshop`, `lender`, `restaurant`, `scientist`, `tailor`, `trader`, `food-stall` and `home`. A kind it doesn't know, such as `blacksmith`, becomes a plain house of two floors, and nobody is told.

What it needs to show each shop as what it is:

- **A list of the kinds in the Atlas,** with a name for each, so that the walk and the games mean the same thing by a word. The walk would then say so when a kind has no look here yet.
- **What stands at such a shop,** once for its kind, as in point 2 above: an anvil and a fire for a blacksmith. A single shop can say otherwise.
- **Its sign,** if there is one, and its opening hours, if there are any.

## In which order

1. The Atlas decides about 1 to 4, and about the form of each.
2. Sizes, surfaces and styles first: Sanbi Castle's scale, then the roads and the houses of Sanbi and Tolerideme. The walk learns to read each in one pull request.
3. The shops, as soon as the Atlas has their spots and kinds.
4. One shape, all the way through: the fountain. The reader moves from `inspect` into the walk.
5. The other 51 things that are one of a kind, by how wrong they are.
6. What stands at each place, a town at a time. As the Atlas takes one over, its code leaves this engine, and its line leaves the lists here.

## What only the Atlas's side can say

- Does the Atlas keep shapes beside its layouts, or with the drawings in `src/atlas/pixel/`, so that both pictures come from the same numbers?
- Where does a style of houses live: with a kingdom, with a town, or both?
- Which words for surfaces and materials? The walk takes whichever list the Atlas has.
- May something that this engine made up go in as `proposed`, or should it stay out until Deovandski has seen it?
