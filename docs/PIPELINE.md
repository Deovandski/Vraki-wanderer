# From the Atlas to the walk: what is a fact, and how it travels

By Claude, 2026-12-30, for Deovandski and for whoever works on Vraki Atlas.

Deovandski, 2026-12-30: "anything factual is stored on the Atlas, not on other places". The HusbandOutWorld project makes the Atlas's changes, and this repository only reads. **So the Atlas's format is the one that counts.** It is in its [`models/README.md`](https://github.com/Deovandski/vraki-atlas/blob/main/models/README.md), which comes with [vraki-atlas pull request 98](https://github.com/Deovandski/vraki-atlas/pull/98). That one is still open and can change, so the walk reads none of it yet. This page says what is only in this engine now, how the walk will read the Atlas's files, what that costs, and what they don't say yet.

## What is only in this engine now

| File | What is in it |
|---|---|
| [`atlas/rules.json`](atlas/rules.json) | 57 rules and sizes, each with whether the World Lore says so, the file it is in, and where the Atlas could keep it. At its end is what isn't about Vraki and stays here. |
| [`atlas/kinds.json`](atlas/kinds.json) | 120 kinds of things. 21 look as they do in a picture, 35 go by the World Lore's words, and 64 are this engine's idea. 52 are one of a kind and need a model. For the other 68 it is enough to say that one stands there. |
| [`atlas/placed.json`](atlas/placed.json) | What stands at 251 named places and in 18 rooms, with the Atlas's own ids, in metres. Made by `inspect facts`, never by hand. |

`at` in `placed.json` is metres to the right and to the back of the first thing of that place, for somebody who looks at its front. `turn` is degrees clockwise from the first thing's own direction.

To make `placed.json` again: `cd engine && cargo run --release -p inspect -- facts ../atlas ../docs/atlas/placed.json`. A test fails when a kind in it has no line in `kinds.json`.

## How the walk will read each file

As everything of the Atlas: the daily copy takes it, reads it, and never runs it ([decision 2](decisions/02-data-flows-one-way.md)).

| The Atlas's file | What the walk does with it | What goes from this engine |
|---|---|---|
| `drafts/sides.json`, `measures` | Works out the metres of a unit from a length and its two ends, and the height of a floor from `storey_of`. The walk copies this file already | The 0.2 m a unit that made Sanbi Castle 68 m long |
| `models/houses.json` | Fills a city's blocks by it: `strict` puts a block's houses in one line, all alike, `loose` leaves them a little out of line, `none` stands them wall to wall, and `storeys` gives their floors | One rule for every city |
| `models/places/<town>.json` | Stands a thing at its `point`, in place of this engine's own. In a room that is `told`, nothing of this engine's own is left | A line of `placed.json` for each |
| `models/made/<model>.glb` | Reads its triangles and colours, and turns it by `faces` | A drawing in `engine/look/` for each |
| `models/kinds.json` | A kind without a model gets this engine's own drawing, in the Atlas's `size` | Nothing |

- **What the walk doesn't know, it leaves out,** as the Atlas asks for these files, and the daily copy's pull request says what was left out. A new `format` stops the copy.
- **Near and far.** The Atlas leaves it to each game where "near the castle" ends. Here the floors would go down street by street, so that no line shows.
- **A `.glb` made by hand** may have textures and transforms. The walk would take its transforms and one plain colour for each material, because a photo doesn't fit pictures of 32 by 32.

The copy as it is today takes pull request 98 without a change: tried on 2026-12-30, all 119 towns come out ready, and the new files are passed over.

## What a `.glb` costs here

Tried with the Atlas's fountain in this engine's own painter, on the command line. The try isn't in this repository. On the left the fountain as the walk has it, on the right the Atlas's model:

![Sanbi's Fountain twice: a thin fish on a column of water, and the Atlas's model, a round fish with three whiskers in a basin of blue stone](pictures/models.png)

| | The fountain | What it means |
|---|---|---|
| To load | 133 KB, 44 KB as it is sent | One press on "Walk" loads about 750 KB now. A town would load only its own models, when somebody goes there |
| Triangles | 5,080 | All that one saw from that spot before was 26,808. The Atlas allows 20,000 for a model, so two of the largest would be more than all that is in sight in Sanbi |
| Colours | 7 paints | Every colour of this engine is a small texture, and 249 of 256 are taken. So a model needs its colours on its corners, in both painters. That is the largest piece of work |
| The reader | About 60 lines for a file made from a shape, without its checks | No new package. Files made by hand need more: transforms, and other sizes of numbers |

**What would help the walk most is fewer triangles.** Its picture is 200 lines high, and the whiskers and the joints of the basin are thinner than one of its dots from a few steps away. A second, simpler file for each model, or a lower limit for what stands in a street, would do. `shapes/` could give that too: the walk can build a model from its parts with fewer sides. That needs no new file, only a reader for five forms.

## What the Atlas's files don't say yet

Only what the walk would otherwise make up. The Atlas decides whether, where and how.

| What is missing | Why the walk needs it |
|---|---|
| **What a road is made of,** and how wide it is | Vol 1 and Vol 2 show irregular flagstones in Sanbi. The walk paves every town with the same stones. 630 of 1,033 ways that one can walk on have no width |
| **Sanbi's roofs** | "Orange or blue" (Kingdoms.md). `drafts/pixel.json` has only blue |
| **A list of the kinds of shops** | `models/kinds.json` has things such as a bed, and nothing lists the kinds of places. A shop of a new kind, such as `blacksmith`, becomes a plain house of two floors here |
| **What one bumps into** | The walk would take a model's whole box. That is wrong for an arch, a gate, a tree or a stall, which one walks under |
| **How large a house is** | `houses.json` has its floors, and not how wide, deep or high they are |
| **A kingdom's habits** | Deovandski said it of the Tolerideme Kingdom. A fact in `houses.json` is about one town, so its villages have none |
| **Which place a thing belongs to** | A thing at an `at` in a town has no link to the house whose yard it is in. When the house moves, its barrels stay |
| **Where Sanbi's metres are** | Things at an `at` are in the units of the layout. For Sanbi those are 2.6 m by its file and 26.9 m by its travel times ([issue 92](https://github.com/Deovandski/vraki-atlas/issues/92)) |
| **How high the castle's wall and gate are** | About 3.7 m by the gate, measured in Vol 2, picture 2_2. The walk has 5.5 m |
| **What moves** | Water that falls, a cog that turns. The walk can go by the material `water`, and has no word for the rest |
| **Who is there, and when** | Opening hours, guards, animals, and how busy a street is: `rules.json` has them all |

## Two places in Sanbi that show the gap

### The castle

![Sanbi's minimap with the castle's true size drawn on it: the walk's in red, the novels' in yellow, and the Atlas's spot for the fountain in pink](pictures/castle-size.png)

| | The house | The grounds |
|---|---|---|
| On the minimap | about 228 m long | 524 by 359 m |
| In the walk | 68 m long | 122 by 75 m |
| By the pictures in Vol 1 and Vol 2 | about 40 m long, floors of about 4 m | about 72 by 44 m |

Deovandski, 2026-12-30, about the house: "Yes, 40 metres". Pull request 98 has that length, and it gives 0.1176 m for a unit of the grounds. The walk will read it.

- **The spot is right,** and so is the scale of the town.
- **The minimap isn't to scale there.** The Atlas's picture draws landmarks as symbols, several times larger than life. That is why somebody who stands before the wall in the walk seems to stand inside the castle on the minimap. Whether the picture should draw it smaller is the Atlas's to decide.

The inside of the castle comes later, as Deovandski asked.

### The fountain

| | The World Lore and the novels | The walk | The Atlas's model |
|---|---|---|---|
| Where | Straight in front of the castle's only exit | 54 m east of the gate's middle, where the Atlas has it | At the same spot, until that moves |
| The fish | Large and round, pale blue, with three whiskers | Thin and small, on top of a column | As in the pictures |
| The water | Falls from its mouth into the basin | A column of it, with two bowls | As in the pictures |
| How wide the basin is | No picture shows both ends | 9 m | 4.6 m, a guess |

Deovandski takes the fountain's spot, the shared road and the kinds of roads to the Atlas himself.

## Houses that stand as they do in each town

Deovandski, 2026-12-30: "the houses seem to be just randomly spread, but that's not how it needs to look." He is right:

| | What `houses.json` will say | The walk now |
|---|---|---|
| Sanbi, floors | Three near the castle, one or two far from it | One, and two for 17 of 100 houses. The same 200 m from the castle and 800 m |
| Sanbi, order | Loose, and wall to wall near the castle | 0.6 m apart. Within 200 m of the castle, 25 of 100 neighbours stand more than 10 degrees askew, because each road turns its own rows |
| Tolerideme, floors | Five | One, and two for 17 of 100 |
| Tolerideme, order | Strict, and wall to wall | As in every town, with widths from 7.5 to 11.5 m |

The walk didn't pass over any data here: the Atlas stores only a city's major roads, on purpose, and until pull request 98 it had nothing about how its houses stand.

## In which order

1. Pull request 98 is merged in the Atlas.
2. The castle's size and the houses of Sanbi and Tolerideme: only numbers and words, no new way to draw. One pull request here for each.
3. Colours on the corners of a triangle, in both painters. Then the fountain as the Atlas has it.
4. Roads and shops, as soon as the Atlas has them.
5. The other 51 things that are one of a kind, by how wrong they are, and what stands at each place, a town at a time. As the Atlas takes one over, its code leaves this engine, and its line leaves the lists here.
