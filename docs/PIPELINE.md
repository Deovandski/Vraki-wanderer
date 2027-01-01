# From the Atlas to the walk: what is a fact, and how it travels

By Claude, 2026-12-30, for Deovandski and for whoever works on Vraki Atlas.

Deovandski, 2026-12-30: "anything factual is stored on the Atlas, not on other places". The HusbandOutWorld project makes the Atlas's changes, and this repository only reads. **So the Atlas's format is the one that counts.** It is in its [`models/README.md`](https://github.com/Deovandski/vraki-atlas/blob/main/models/README.md), which came with [vraki-atlas pull request 98](https://github.com/Deovandski/vraki-atlas/pull/98) on 2026-12-30. The walk reads the lengths in `drafts/sides.json`, `models/houses.json` and the Atlas's models so far. This page says what is only in this engine now, how the walk reads the Atlas's files or will read them, what that costs, and what they don't say yet.

## What is only in this engine now

| File | What is in it |
|---|---|
| [`atlas/rules.json`](atlas/rules.json) | 101 rules and sizes, each with whether the World Lore says so, the file it is in, and where the Atlas could keep it. At its end is what isn't about Vraki and stays here. |
| [`atlas/kinds.json`](atlas/kinds.json) | 141 kinds of things. 20 look as they do in a picture, 35 go by the World Lore's words, and 86 are this engine's idea. 51 are one of a kind and need a model. For 67 it is enough to say that one stands there. The other 23 stand in Sanbi Castle where the Atlas has them, and only their shape is a pick. |
| [`atlas/placed.json`](atlas/placed.json) | What stands at 273 named places and in 26 rooms, with the Atlas's own ids, in metres. Made by `inspect facts`, never by hand. |

`at` in `placed.json` is metres to the right and to the back of the first thing of that place, for somebody who looks at its front. `turn` is degrees clockwise from the first thing's own direction.

To make `placed.json` again: `cd engine && cargo run --release -p inspect -- facts ../atlas ../docs/atlas/placed.json`. A test fails when a kind in it has no line in `kinds.json`.

## How the walk reads each file

As everything of the Atlas: the daily copy takes it, reads it, and never runs it ([decision 2](decisions/02-data-flows-one-way.md)).

| The Atlas's file | Since | What the walk does with it | What goes from this engine |
|---|---|---|---|
| `drafts/sides.json`, `measures` | 2026-12-30 | Works out the metres of a unit from a length and its two ends, and the height of a floor from `storey_of` | The 0.2 m a unit that made Sanbi Castle 68 m long |
| `models/houses.json` | 2026-12-30 | Fills a city's blocks by it: `strict` puts a block's houses in one line, all alike, `loose` leaves them a little out of line, `none` stands them wall to wall, `storeys` gives their floors, and `wide`, `deep` and `storey` their size. `walls`, `roofs` and `doors` give the nearest of this engine's own, before the colours of `pixel.json`. A `street-light` that is redder than blue is fire, so torches stand there. A town's own line comes first, then its kingdom's, then what is true everywhere | One rule for every city, for those that are in it. The list of Sanbi's villages, and the two towns with torches |
| `models/made/street-lamps.json` | 2026-12-30 | Stands the model at every spot, and keeps walkers and wagons beside the row. A town that isn't in it keeps this engine's own lamps | The lamps along Sanbi's streets |
| `models/places/<town>.json` | 2026-12-30, for things with a `point` and a `model` | Stands a thing at its `point`, in place of this engine's own. In a room that is `told`, nothing of this engine's own is left | A line of `placed.json` for each |
| `models/places/<view>.json`, `surfaces`, `openings`, `posts`, `holes` | 2026-12-31, for Sanbi Castle's two floors and its towers | Builds the rooms by them: see [Inside the castle](#inside-the-castle) | This engine's own walls, windows, doors and stairs there |
| `models/made/<model>.glb` | 2026-12-30, for files made from a shape | Reads its triangles and colours, and turns it by `faces`. From 60 m on it shows the light model |
| `models/made/index.json`, `solid` | 2026-12-30 | Stops the walker at those bodies, and at the whole box of a model without them | A drawing in `engine/look/` for each |
| `models/creatures.json` | 2026-12-30, for the creature that one rides | How fast and how high it flies, where its rider's eyes are and where its wings turn. How the wings beat is this engine's | This engine's own bird and its numbers |
| `shops/shops.json` | 2026-12-30 | Puts an awning, a board with its sign, and a smoking chimney on the house at every spot whose `kind` is a shop, and says on screen what kind it is. A town in its `at_market` gets a stall at the market for it | A plain house for each, and the plain stalls of four markets |
| `life/life.json`, `trader` | 2026-12-31 | Throws the same dice as the Atlas's map, so the same traders leave on the same days, by wagon or by boat | Nothing: the roads were empty |
| `life/life.json`, `town` | 2027-01-01 | Has somebody for every `person_every` metres of a street, and a wagon for every `wagon_every` of a wide one. The `ways` of `busier` have `times` as many | The same numbers, and Forway's three ring roads among its busy ones |
| `models/houses.json`, `styles` | 2027-01-01 | Builds the schools of Forway by it: black walls, red corners, a band at each floor, two steps and battlements | The plain houses that they were |
| `models/made/folk.json`, `patrol.zones` | 2026-12-31 | Sends each kind of guard along the roads of its zones, on one of `every` days | Nothing |
| `models/kinds.json` | not yet | A kind without a model gets this engine's own drawing, in the Atlas's `size` | Nothing |

- **What the walk doesn't know, it leaves out,** as the Atlas asks for these files, and the daily copy's pull request says what was left out. A new `format` stops the copy.
- **Near and far.** The Atlas leaves it to each game where "near the castle" ends. Here all of it is true within 150 metres of the spot, none past 520 metres, and in between ever fewer houses follow it, so that no line shows (`town/src/style.rs`).
- **A `.glb` made by hand** may have textures and transforms. The walk would take its transforms and one plain colour for each material, because a photo doesn't fit pictures of 32 by 32.

## What a `.glb` costs here

Tried first with the Atlas's fountain. On the left the fountain as the walk had it, on the right the Atlas's model:

![Sanbi's Fountain twice: a thin fish on a column of water, and the Atlas's model, a round fish with three whiskers in a basin of blue stone](pictures/models.png)

| | The fountain | What it means |
|---|---|---|
| To load | 133 KB, 44 KB as it is sent | One press on "Walk" loads about 900 KB, 54 KB of it for the fountain and its light model. A town loads only its own models, when somebody goes there |
| Triangles | 5,080 | All that one saw from that spot before was 26,808. The Atlas allows 20,000 for a model, so two of the largest would be more than all that is in sight in Sanbi |
| Colours | 7 paints | Every colour of this engine is a small texture, and 249 of 256 are taken. So a model needs its colours on its corners, in both painters. `Vertex::paint` in `engine/look/` is that |
| The reader | About 60 lines for a file made from a shape, without its checks | No new package. Files made by hand need more: transforms, and other sizes of numbers |

**Fewer triangles helped most,** and the Atlas has light models since pull request 100: the fountain's has 750. The walk's picture is 200 lines high, and the whiskers and the joints of the basin are thinner than one of its dots from a few steps away.

## What the Atlas's files don't say yet

Only what the walk would otherwise make up. The Atlas decides whether, where and how.

| What is missing | Why the walk needs it |
|---|---|
| **What a road is made of,** outside Sanbi | The Atlas says cobblestone for Sanbi's 28 roads since pull request 102, and how wide each is. Every other town keeps the sand and earth of this engine, and 612 of its 1,015 ways that one can walk on have no width |
| **Street lamps of the other cities** | Sanbi has 796, 15 m apart, since pull request 109. The rest have this engine's own: one every 26 m, or a torch |
| **Which place a thing belongs to** | A thing at an `at` in a town has no link to the house whose yard it is in. When the house moves, its barrels stay |
| **How high the castle's wall and gate are** | About 3.7 m by the gate, measured in Vol 2, picture 2_2. The walk takes one floor for the wall, 4 m, and one and a half for the gate |
| **How high the small places are** | `elevation/made/elevation.json` has how high 111 places lie since 2026-12-31. 54 of the 125 that one can walk in, the small ones with no name, aren't among them, so each lies as high as the water or the land there |
| **The cliff between the halves of Waterfall** | `elevation.json` leads the cliff of the Buhraies Plains around both halves and closes it at y 490, so the upper city lies at the foot there, while its layout has it 2,153 m higher. The walk leads the cliff between the halves instead, from x 2258, y 573 past the Halfway Inn at 2362, 601 to x 2422, y 629, and has everything north of that as high as the upper city, 2,170 m |
| **How a road runs between two circles** | And where it crosses water: on a bridge, by a ford, or not at all. The walk looks for the easiest way itself, and builds a bridge wherever that comes to water |
| **27 km of rivers** | Boats go there (`paths.json`), and `drafts/scenery.json` has dry ground: from Minala to Fork-point, from Sweetlake to its lake, from Freeish to circle 264, and 80 more stretches. The walk digs a river of 18 m along each |
| **Where the Shared Wagon and the Shared Boat stop,** and when | The Atlas has their roads, days and fares. Here a wagon waits at every gate and circle of theirs, and a boat at every dock, at any hour |
| **What the Shared Boat looks like** | That it has a bunk is in the World Lore. The wagon is described in Vol 2 |
| **What a trader's boat looks like** | That traders go by boat is in the World Lore, and `life/life.json` says where. The walk has a small one with a cloth and one Egua |
| **How far a patrol goes** | `folk.json` has its zones, how many go, and how rare it is. The walk lets it go three tenths of the way to the next circle and back in a day |
| **What stands at a circle** | The walk has a signpost and a campfire there. That there is a fire along every road is the World Lore's, and the rest is this engine's own |
| **What is heard where** | Which birds call near which ground and at which hours, how far a sound carries, and the 32 sounds with their authors and licenses: all of it is in `sounds/sounds.json`, for the Atlas to take over. Its own library was being written on 2026-12-31. `plays` in that file has the Atlas's names for what a sound fits. Once the daily copy brings the library, the walk reads that and the folder `sounds/` goes. One thing differs: there the call of the bem-te-vi is a Winga's, here it is a Benti's |
| **What a home looks like inside** | Its rooms, what stands in them, who is at home at which hour, and who may come in. All of that is proposed in the Atlas's own format, in [`proposals/models/homes.json`](../proposals/README.md), and the walk is raised from it. Once the daily copy brings `models/homes.json`, the walk reads that and the proposal goes |
| **What the road inns and the Sunpathing Towers look like** | The map has where they are. Their looks, and whatever is inside of them, are missing |
| **Where three roads lead** | Two exits of Sanbi (`road-1`, `road-3`) and one of Midridge have no `leads`, so they end at the edge of the town |
| **What moves** | Water that falls, a cog that turns. The walk can go by the material `water`, and has no word for the rest |
| **Who is there, and when** | Opening hours, animals, and how busy a street is: `rules.json` has them all. Races and guards are there since pull request 110 |

## Two places in Sanbi that show the gap

### The castle

![Sanbi's minimap with the castle's true size drawn on it: the walk's in red, the novels' in yellow, and the Atlas's spot for the fountain in pink](pictures/castle-size.png)

| | The house | The grounds |
|---|---|---|
| On the minimap | about 228 m long | 524 by 359 m |
| In the walk until 2026-12-30 | 68 m long | 122 by 75 m |
| In the walk now | 40 m long, floors of 4 m | 72 by 44 m |
| By the pictures in Vol 1 and Vol 2 | about 40 m long, floors of about 4 m | about 72 by 44 m |

Deovandski, 2026-12-30, about the house: "Yes, 40 metres". The Atlas has that length, and it gives 0.1176 m for a unit of the grounds. The walk reads it, so when the Atlas changes the length, the castle changes with it, inside too.

- **The spot is right,** and so is the scale of the town.
- **The minimap isn't to scale there.** The Atlas's picture draws landmarks as symbols, several times larger than life. That is why somebody who stands before the wall in the walk seems to stand inside the castle on the minimap. Whether the picture should draw it smaller is the Atlas's to decide.

### Inside the castle

Since its pull request 100 the Atlas has a list for each of the castle's two floors, `models/places/sanbi-castle-1.json` and `sanbi-castle-2.json`: more than 110 things, each in its room of the plan, with its size in metres and often its colour. The walk stands every one of them where the list has it (`town/src/insides.rs`), and has nothing of its own there but people. A chair that moves on the Atlas moves in the castle.

What a word means is in `models/kinds.json`. This engine knows 36 of those kinds and has a shape for each (`town/src/furniture.rs`, `look/src/pieces.rs`). A kind that it doesn't know is a plain block of the right size and colour, so a new word there can't break the walk.

The illustrations of volumes 1 to 3, by Mitsukiven and Feiourm, show some of these things closely, and the Atlas has no words for that yet. Until it has, `Look` in `town/src/furniture.rs` picks a drawing by the thing's id on the Atlas, and `look/src/novels.rs` draws it: the contract cabinet's drawers, the bottles behind the bar, the golden chairs with red seats, the royal couch, the round fost lamps, the king-maids' portraits and old uniforms, the royal family, the world map, the dart game, the kitchen's brick hood and Eiri's binders. Every one names its picture. Where a thing stands and how large it is stays the Atlas's.

![Eight corners of Sanbi Castle, each before on the left and now on the right: the contract cabinet, the bar, the family's painting, the dining room, the kitchen's hood, the king-maids, the binders and the two maps](pictures/castle-looks.png)

![Six rooms of Sanbi Castle: the parlor, the kitchen, the store room, the dining room, Eiri's office and the monarchy's office](pictures/castle-rooms.png)

What the same illustrations show of the rooms themselves is on the Atlas since its pull requests 114, 116 and 117, and the walk reads it from there (`town/src/told.rs`, `look/src/told.rs`):

| The list | What the walk does with it |
|---|---|
| `surfaces` | Builds every side of a room's outline as a wall, with its skirting, a floor and a ceiling, each in the Atlas's colour. `planks`, `tiles`, `stone` and `plaster` each have a texture that is nearly white and takes that colour, and `flowers` and `fish` are painted over it. A view without this list keeps the walls that this engine drew before |
| `openings` | Cuts a hole of the model's size and arch into the wall and puts the window or the door in it. Where there is none, a wall is closed. One opens a door between two rooms by hand. It turns around the edge that its handle is far from, and the kitchen's opens away from whoever opens it. One that is `shut` can't be opened. A door to the street is opened by hand too, and one is outside at once |
| `posts` | Stands a guard there, dressed as the Atlas says |
| `holes` | Leaves the floor and the ceiling under it open, and shows the other floor through it |
| A thing with a `model` | Stands that model there, in place of this engine's own drawing |
| A thing of the kind `stairs` | Makes every body of its model a step. One goes up those that are no more than 42 cm higher than one's feet, and walks under those that begin higher than one's head (`town/src/wells.rs`) |

![Eight corners of the castle's rooms, each before on the left and now on the right](pictures/castle-walls.png)

**The three towers** have four floors each since the Atlas's pull request 119, read in the same way. Their walls are round: 24 straight pieces, with one more in the place of a bend wherever a window or a door is wider than a piece. The winding stairs are three models, one for each floor that they begin on, and the floors have a hole over each other, so from the ground one sees up through the stairwell to the fourth floor. The landings that no picture shows have two doors that stay shut (Deovandski, 2026-12-31).

![Eight views of the towers: the south tower's stairs, the southeast tower's from a step, the monarchy's living room, the laboratory, the bedroom on the south tower's third floor, Harry's room, the laboratory on the fourth floor, and the southeast tower's living room](pictures/castle-towers.png)

The same pull request dresses the maids after the illustrations. They are models of the Atlas, so nothing had to change here.

![Four maids of Sanbi Castle, each before on the left and now on the right](pictures/castle-maids.png)

### The fountain

| | The World Lore and the novels | The walk until 2026-12-30 | The Atlas's model, which the walk has now |
|---|---|---|---|
| Where | Straight in front of the castle's only exit | 54 m east of the gate's middle, where the Atlas had it | Straight in front of the gate, 11 m from the wall, since the Atlas moved it (pull request 102). The walk's start moved with it |
| The fish | Large and round, pale blue, with three whiskers | Thin and small, on top of a column | As in the pictures |
| The water | Falls from its mouth into the basin | A column of it, with two bowls | As in the pictures |
| How wide the basin is | No picture shows both ends | 9 m | 4.6 m, a guess |

### The roads

![The castle from the walk's start, from above with the road around it, and the road along its wall](pictures/roads.png)

Deovandski, 2026-12-30: "there's road around the castle that then goes off in different directions. Bigger and smaller roads." The Atlas has them since pull request 102: a road of 6 m around the castle, a roundabout with the fountain, three roads of 6 m and three of 3 m that leave it, and all of Sanbi's roads of cobblestone. The walk lays each as wide as its `width` and of what its `surface` says. The square that this engine used to lay before the gate is gone, because the Atlas has none.

## Houses that stand as they do in each town

Deovandski, 2026-12-30: "the houses seem to be just randomly spread, but that's not how it needs to look." He is right:

| | What `houses.json` says | The walk before | The walk now |
|---|---|---|---|
| Sanbi, floors | Three near the castle, one or two far from it | One, and two for 17 of 100 houses, near and far | Three within 150 m, then 2.6, 1.8 and 1.5 on average from the castle out |
| Sanbi, order | Loose, and wall to wall near the castle | 0.6 m apart everywhere | Wall to wall near the castle, each a step in or out of the line |
| Tolerideme, floors | Five | One, and two for 17 of 100 | Five |
| Tolerideme, order | Strict, and wall to wall | As in every town, with widths from 7.5 to 11.5 m | Rows without a gap, every house 7 by 9 m, with the same roof and walls |
| Size | Sanbi 5 to 10 m wide and 4.5 to 9 deep, Tolerideme 7 by 9, 3 m for a floor | 7.5 to 11.5 m wide and 8 to 9.6 deep in every city | As the file says. Sanbi has a fifth more houses, and Tolerideme a third more |

![Before on the left, now on the right: Sanbi around its castle, Tolerideme from above, and the start of a walk in Tolerideme](pictures/houses.png)

![Houses in this engine's sizes on the left, and in the Atlas's on the right: Sanbi and Tolerideme from above](pictures/house-sizes.png)

A house that a layout draws keeps its size from there. In Tolerideme's villages those are 5 to 6 m wide since pull request 111, as `houses.json` says. The roads between the Atlas's major ones are still this engine's, and so are the one roof and the one wall that all houses of Tolerideme have. An inn or another named house without floors of its own gets those of its neighbours. Other towns stay as they were until the Atlas has a line about them: `models/houses.json` is all that has to change.

## In which order

1. The castle's size and the houses of Sanbi and Tolerideme: done on 2026-12-30.
2. Colours on the corners of a triangle, in both painters, the Atlas's fountain, and Sanbi's orange roofs: done on 2026-12-30.
3. How wide, deep and high a house is: done on 2026-12-30. The furniture of Sanbi Castle's two floors, 107 pieces: done on 2026-12-30.
4. The shops, and Sanbi's roads: done on 2026-12-30. The roads of other towns follow by themselves as soon as the Atlas says what they are made of.
5. The 51 things that are one of a kind, by how wrong they are, and what stands at each place, a town at a time. As the Atlas takes one over, its code leaves this engine, and its line leaves the lists here.
