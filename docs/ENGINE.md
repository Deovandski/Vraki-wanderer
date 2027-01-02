# The engine

How the Rust half of this repository is put together. Why it is so is in [decisions/](decisions/README.md).

## The crates

Each crate does one job and can't see the ones to its right.

```
atlas ──▶ town ──▶ land ──▶ look ──▶ soft
                     │        │        │
                     └▶ walk ─┼────────┼──▶ web      (the browser)
                              └────────┴──▶ inspect  (the command line and CI)

hear   sees `atlas` and `town`, and tells `web` what somebody hears
roads  sees only `atlas`, and tells `inspect` how many days it is between places
bind   makes the browser's file out of `web`
```

| Crate | Its job | Knows nothing about |
|---|---|---|
| `atlas` | Reads the Atlas's files, refuses what it doesn't understand, remembers the line of every item | Metres, pictures |
| `town` | Raises a town: ground, buildings, trees, what one bumps into. Checks that all of it can be walked to | Colours, triangles |
| `land` | Raises the land between the towns, a piece at a time, and says where each town lies on it | Colours, triangles |
| `look` | Colours, textures, triangles, the camera, the light | How any of it reaches a screen |
| `soft` | Paints a scene on the processor | Browsers |
| `walk` | Moves a walker over any `Land`, bumps into things, keeps the clock. `town.rs` makes a town one, and `open.rs` a town with the land around it | Pictures |
| `roads` | Joins the Atlas's roads and lanes, and counts the days between any two places | Towns, pictures |
| `hear` | Says what somebody hears at a spot: which sound, from which side, how loud and when | Colours, triangles, browsers |
| `web` | WebGL 2, and what the page calls | |
| `inspect` | Raises and checks every town, paints pictures of them, brings the Atlas's files in, packs them for the website | |
| `bind` | Makes the JavaScript around the WebAssembly, with the very version of wasm-bindgen that `web` uses | |

`walk` sees `town` and `land` but not `look`, and `inspect` uses everything but `web`.

## From a file to a frame

1. `atlas` reads a layout. Each item keeps its line, its basis and its source in the Atlas's words.
2. `town::raise` makes it metres. The country around the town comes from the world map, then water, streets, buildings, a city's lots, and trees, in that order.
3. `look` turns the town into triangles, in squares of 64 m, and only the squares near the camera.
4. A painter draws it 200 lines high, unless somebody chose more. The page enlarges it with hard pixels.

**A dot takes the mean of what it covers.** From the fountain, one dot of the picture covers several rows of tiles on Sanbi Castle's roof. Until 2026-12-31 it showed just one of them, and wide bands crawled over the roof as one turned. Now `Cover` (`look/src/sizes.rs`) says how many texels a dot covers and in which direction, and the painter takes the mean along that way, from a smaller size of the texture if need be. The ground has no texture, so `Spread` (`look/src/light.rs`) does the same with its pattern. Near by, a dot covers less than one texel and stays as hard as it was. What is see-through keeps its hard edge, and what shines at night keeps its own colour.

![Sanbi Castle from the fountain in four directions on a phone, before above and now below](pictures/bands.png)

On a phone that is held upright, the picture takes all the room over a row of buttons and two touch pads, and the debug screen gets a strip over it (`src/scripts/walk/layout.ts`). The left pad walks, and the right one turns the head: slowly near its middle, to aim, and fast at its edge. To see them on a computer, add `?pads` to the address: `/walk/?pads#sanbi`.

`walk` runs between frames, in fixed steps of 1/120 of a second, so a slow phone and a fast computer walk the same way.

## Tracing a picture back to the Atlas

Everything a town holds has a source: an item of a layout, or a rule of this engine applied to one. The debug screen shoots a ray through the middle of the view, takes the first thing it meets, and shows its source: the file, the line and the commit, as a link. For the ground, the town asks which item laid it.

## Great buildings

Most places of a layout become an ordinary building of a fitting size. The ones that the World Lore or the Atlas describe have a shape of their own: Sanbi Castle (`town/src/castle.rs`), Forway's palace on its yard with a moat and four bridges, the embassies, Tolerideme's castle, the Tastyleaf Tree (104 metres high, its trunk 45 across), Sanbi's Fountain, the Sweetlake Sting Hive, Sundeath's pyramid and its Trial Center, the statue of the Smart Ladies, the arch at Crossroads and the water mills. Their looks come from there. Where neither gives a size in metres, the size is this engine's.

The Atlas draws such a building many times larger than its scale, so that it can be seen on a map, and ends the streets at the edge of the drawing. In metres that left an empty field around Forway's palace, so its streets go on here until they meet the yard.

## The Atlas's own models

![Sanbi's Fountain, the Atlas's model of it, from across the square and from close by](pictures/fountain.png)

What the Atlas has a model of comes before anything that this engine would build (`town/src/models.rs`). `models/places/<town>.json` there says where it stands and which way it looks, and `models/made/` has its triangles. `atlas::Model` reads a `.glb` with nothing but plain colours, and refuses one that needs more. `Stand::Model` is its place in the town, and one bumps into the bodies that the Atlas gives it.

A model has too many colours for the 256 textures of this engine. So each corner has a colour of its own (`Vertex::paint`, 16 bits), over the one light grey `Layer::Grain`, and both painters multiply the two. From 60 metres on, `Scene` shows the light model. `inspect pack` writes into `places.json` which models a town needs. The page fetches them with the town, and gives them to the engine with `Wanderer::bring`.

What stands in rows is told by the road (`models/made/street-lamps.json`, `atlas::Rows`): the street lamps of Sanbi, 796 of them, 15 metres apart. The walk leaves out three right at the shore, because its own shore wanders a little and has water there. A light one has 696 triangles, and dozens of them are in sight, so `Scene` has a few ways to show one. Within 6 metres it is the whole model, and closer than 3.5 without the light around it. Up to 15 metres it is the light one. Farther off it is a few blocks, and from 110 metres on even fewer, all those of a square in one mesh. `look/src/blocks.rs` makes the blocks from the model itself: it cuts it into slices, and gives each the width and the colour that the model has at that height. So a new model needs nothing by hand. What glows in the Atlas's file (`emissiveFactor`) shines at night, with light around it.

![Sanbi's street lamps by day and by night, the city from a Big Winga, and a village of Sanbi](pictures/street-lamps.png)

## How a city's houses stand

The Atlas has only a city's major roads, and which rules its houses follow (`models/houses.json`, read by `atlas::Houses`). `town/src/city.rs` fills the blocks between the roads by them, and `town/src/style.rs` says what is true at a spot: in line and all alike, or a bit out of line; wall to wall, or with a gap; how wide and deep; and how many floors, each how high.

- **Sanbi** has houses 5 to 10 metres wide. Near its castle they have three floors and stand wall to wall. Farther out they go down to one or two, with gaps between them. None stands quite in line.
- **Tolerideme** has rows of houses of five floors that touch each other to the millimetre, each 7 metres wide, eight to a block, with the same roof and the same white wall.
- **Every other city** has one rule until the Atlas has a line about it: 0.6 metres between two houses, 7.5 to 11.5 metres for each, and one floor or two.

![Before on the left, now on the right: Sanbi around its castle, Tolerideme from above, and the start of a walk in Tolerideme](pictures/houses.png)

A fact that is true "near" a place is true for all houses within 150 metres of it, for none past 520, and in between for ever fewer, so that no line shows. An inn or another named house has as many floors as its neighbours. `town/tests/sanbi.rs` holds both towns to this.

A wall of five floors is as cheap to paint as one of a single floor: it is one piece with its texture repeated, except around the door.

## The light

`atlas::Sky` tells where the sun and the moon stand over a spot of the world at a moment, by the Atlas's own rules. `look::Light` makes the colours of the sky, the haze and everything else from that. The night has the green of the moon: [decision 8](decisions/08-the-sky-is-the-atlass.md).

## Units and directions

Metres. x to the east, z to the south, y up. A turn of 0 looks north and goes clockwise. The Atlas's own y is this engine's z.

## Adding to it

| You want to… | Do this |
|---|---|
| Give a kind of building its own shape | A `Stand` in `town/src/thing.rs`, its triangles in `look/src/mesh.rs`, and its solid in `town/src/solid.rs` |
| Change how a town is laid out | The Atlas. Open an issue there |
| Read another file of the Atlas | A reader in `engine/atlas`, its name in `WANTED` (`inspect/src/copy.rs`), and a test with half a file |
| Find another kind of mistake on the maps | A `Flaw` in `town/src/check.rs`, its code in `inspect/src/findings.rs`, and its words in `src/pages/findings.astro` |
| Change a colour | The Atlas's palette in `look/src/palette.rs` |
| Add a line to the debug screen | `web/src/debug.rs` |
| Add a key | One line in `src/scripts/walk/keys.ts`, and what it does in `main.ts`. The list on the screen follows by itself |
| Change what a report says | `src/scripts/walk/issue.ts`. The Atlas's form is its `change-request.yml`, filled in by the ids of its fields |
| Add a button or anything else around the picture | `src/pages/walk.astro` and `src/scripts/walk/`. The engine has no words and knows no keys |

## The land between the towns

![The road out of Fork-point, the mountains by Old Fuhrair, the beach south of Sanbi, and the woods around Sanbi from a Big Winga](pictures/land.png)

One walks or flies out of a town, over the land and into the next one: [decision 16](decisions/16-the-land-between-the-towns.md). A pixel of the world map is 26.9 metres there (`land::SCALE`).

- **A `Piece`** is a square of 256 metres: 33 by 33 heights, 128 by 128 kinds of ground, and its trees. `Land::piece` makes it from its place on the map alone, in about a millisecond. `Around` keeps those near the walker, the nearest first, and those behind are forgotten. While one walks it raises them in strips, as many in a frame as fit in two milliseconds (`engine/web/src/clock.rs`).
- **A `Tile`** is a wide square for the land farther away than 2520 metres, which only Ultra shows ([decision 30](decisions/30-ultra-shows-the-mountains.md)): as many heights as a piece has on 1024 or 4096 metres, and no trees or roads. `Distance` keeps them, and `land.frag` leaves out the parts of a tile that are there as pieces or smaller tiles.
- **Heights** are the Atlas's (`elevation/made/elevation.json`, read by `atlas::Heights`), a tenth as high: one every 10 pixels of the map, the surface of every lake, and the edges of its cliffs ([decision 25](decisions/25-the-heights-are-the-atlass.md)). `relief.rs` puts hills in between, as high as the Atlas says for the zone, and nothing at the spots that have a height. In a rugged zone those are ridges and gullies that run down the slope (`crags.rs`, [decision 29](decisions/29-each-range-has-its-own-shape.md)). The land rises from the water within five cells of the Atlas's scenery. `inspect pack` writes `heights.json` without the floors of the seas (467 KB, 68 KB as it is sent).
- **A slope steeper than 1.3 metres in one** is bare rock that nobody climbs on foot, and snow holds up to 2 (`bare` in `piece.rs`), so nobody falls off a cliff either. A Big Winga gets up there.
- **Towns** are in `site.rs`. `inspect pack` raises each once to measure it, and writes where its ground ends, what lies at its edge and where its gates are to `land.json` (190 KB, 45 KB as it is sent), with the roads, how high each lies, the inns and where each road leads. So the land around a town is right long before the town is raised. Where two would lie on each other, `seat` moves them apart, the smaller one farther. The ground of a city on the side of a mountain (`Country::steep`) ends right behind its houses, and the land climbs up to it.
- **Roads** are in `ways.rs`, from gate to gate over the circles. `course.rs` finds the easiest way for each around lakes and mountains, once, when `inspect pack` writes `land.json`. `Land::bridge` finds where they still come to water. Inside a town, `Raising::roads_out` takes a road from where its layout ends to the edge of the ground.
- **All metres are counted from the town that one is at.** On the way to the next one `Wanderer::cross_over` counts from that one, once it is the nearer. So numbers stay small, and nothing shakes far from the middle of the map. The floors over the ground lie beside their town, where the land is too. `Town::out` says which of the two is there for whoever walks: somebody out on the land finds no room, and somebody in a room no land.
- **To walk on it,** `walk::Open` is a `Land` too: inside its ground it asks the town, and outside the pieces. `web/src/out.rs` has the rest: the next town and the days of the circles.
- **To raise a town on the way to it,** `town::Rising` goes through the same code as `town::raise`, but stops at every `pause` in it, and `web/src/coming.rs` gives it 4 milliseconds of every frame. So whatever goes through all of a city's ground or houses is an `async fn` with a `pause` now and then. Nothing waits for anything there, and a town is the same however many steps it took.
- **To paint it,** `look::Beyond` says what there is besides the town: the land, and the next town in sight. The ground of a piece is a mesh of triangles with the same pattern as a town's flat ground (`pattern.glsl`, `Soft::ground`), coarser the farther away it is, and nothing of it is painted where a town has its own ground.
- **Trees far from a city's streets** aren't in the list of its things, because Forway alone would have some hundred thousand. They grow square by square when somebody comes near (`Town::wild_trees`).

- **Beside the roads** (`stops.rs`, [decision 17](decisions/17-what-stands-on-the-road.md)) stand a signpost and a campfire at every circle, the inns that no town has, and the seven Sunpathing Towers. `Land::built` gives them all, and the ground under each is level. `look/src/ways.rs` paints them. A signpost says on the screen where its boards lead (`look::read_beside_the_road`).

- **No road goes up a cliff** (`grades.rs`). Each is as high as the land on the average, and rises by 13 centimetres a metre at the most: through a cut where the land is higher, and on a bank where it is lower. Water, bridges and towns stay as high as they are. `inspect pack` works it out once for all roads together (`Laid`), so that two meet at the same height.
- **Rivers** (`rivers.rs`) are where the Atlas has the lane of a boat and its scenery has dry ground. They are as high as the water at their two ends, with a valley around them.
- **Rides** ([decision 18](decisions/18-one-ride-over-land-and-water.md)) are in `trips.rs`: `Land::stations` has where a Shared Wagon waits, `Land::moor` the boats at the docks, and `Land::trips` every place that one can ride to from there. A `Trip` is one line over roads and lanes. `web/src/rides.rs` moves whoever sits on it, and `look/src/rides.rs` paints the wagon and the boat.

- **Whom one meets** ([decision 20](decisions/20-the-atlass-dice-say-who-is-on-the-road.md)) is in `travellers.rs`. `Land::going` throws the Atlas's own dice for a day and gives everybody who is under way, and `Land::seen` says where one of them is at a moment. Traders go by wagon and by boat, and groups of guards patrol on foot. `web/src/company.rs` keeps those who are near: nobody comes or goes before one's eyes, and nobody jumps when a circle makes it a day later. A ride goes around whoever is slower, once nobody comes the other way.

- **The purse** (`walk::Purse`, [decision 22](decisions/22-a-seat-is-paid-from-an-endless-purse.md)) pays for a seat. Beside the clock the page shows the four balls and what is in it, which is ∞.
- **The map of a trip** (`journeys.rs`, `web/src/trip.rs`, `src/scripts/walk/trip.ts`): "when out in the wild goes into a extended mode to show the trip journey from one city to the next. The user can \"zoom in/out\" too" (Deovandski, 2026-12-31). For a ride it is the ride's own way. Whoever walks or flies by a road is on the way from the town they left to the next one with a name on that road, which `Land::journey` finds, and far from every road it is a straight line to the town ahead. What is behind one is yellow, what is left is white, and the bar under the map says the same. All of the trip shows at first. Each press on + or a turn of the wheel makes it twice as close, down to 3.5 metres a dot.

![Three small maps: on a wagon from Forway to Bahyum, the same from closer, and on a boat from Deltacross to Minala](pictures/trip-map.png)

![A Shared Wagon before Forway, the road from its roof, two Shared Boats at Deltacross, and the river from one of them](pictures/rides.png)

![A trader's wagon on the road, a patrol of Freeish, a camp beside a Shared Wagon in the evening, and a patrol of Forway](pictures/travellers.png)

![A signpost and its campfire, a road inn, a bridge, and the fires of the next Sunpathing Towers by night](pictures/on-the-road.png)

`inspect/src/out.rs` holds all of this to the whole of the Atlas: no town lies on another, there is no step between two pieces or between a town and the land, all water is level, every road goes on where a town ends, one walks out of every gate and every road from end to end, nothing stands on one, none is steep, every ride keeps to a road or to water, nobody on the road jumps, and every patrol is in a zone where the Atlas has it.

To see it without a browser: `inspect land atlas map.png` draws all of it from above, and `inspect land atlas map.png 66000 27000 14000` 14 km around a spot. With `OUTLINE=public/world/land.json`, `inspect picture` paints the land around a town, also from a spot far outside of it. `FAR=1260` sees as far as a graphics card does.

## Gandew

Gandew's layout is drawn from the front, as a mountainside. `town/src/terraces.rs` raises each of its three steps as a ring around the mountain: [decision 10](decisions/10-gandew-is-three-rings.md). Each lies as high over the lowest one as the Atlas has it, a tenth of that (`Terraces::rise`). The town has no ground between them: `land/src/steps.rs` makes the mountain there, from the foot of one step's edge down to the top of the wall behind the step below, and around all of them. It stays two metres under the ground of a step and keeps 25 metres away from where its height changes all at once, so no slope comes through a street, and pieces with a step in them are painted finely from afar too (`Piece::stepped`). Both painters paint the steps as they do hills.

A Big Winga flies over any edge and lands on any step. `inspect/src/out.rs` checks that the mountain fits its steps, and `npm run engine:test` flies out of each of them on four sides and back.

![Low Gandew from a Big Winga, the sheer rock under its edge, the same from higher up, and High Gandew](pictures/gandew-from-the-air.png)

Behind the doors of every step is a hall inside the mountain (`town/src/halls.rs`), and its elevators and stairs lead to the other two. They are `town::Passage`s: a line to walk over, where one stands then, and how long the way takes. A hall lies beside everything else on the same flat ground, so any place with something above or below it can be made this way: [decision 11](decisions/11-passages.md). Inside, `Plan::indoors` says so, and `Light::indoors` takes the place of the sky.

## The quarters of Forway and the Sweet Stings

Inside Forway's outer ring the ground between the houses has the colour of its quarter, and most roofs do too: brown, red, blue and green, clockwise from the north west. The ring and the roofs are the Atlas's (`quarters` in `drafts/pixel.json`), and `town/src/quarters.rs` paves what the houses and the streets leave open.

`town/src/stings.rs` lets the Sweet Stings of Sweetlake fly around their nests, among flowers as big as a person. The Atlas says where the nests are and how many stings and flowers its picture shows (`swarm` and `flowers`); one of those stands for three stings or six flowers here. A sting is never stored: like the people in the streets, its name and the time say where it is. They only fly.

![The quarters of Forway, and Sweetlake's nests](pictures/quarters-and-stings.png)

## A place with one house, and a house over the water

Aldemeri, Cruro, Endlessboil, Fuhrair and Hifuna are a landmark or two in open country, with no street. There a walk begins 13 metres before the first landmark, looking at it (`Raising::off_the_road`). A house that the Atlas has on posts over the water (`over_water` in a layout) gets a deck around it and a jetty to the nearest land, so one can walk to its door (`Raising::deck`).

![Six places, a house on its deck in Tastyleaf, and Freeish's Governor State on its island](pictures/new-places.png)

## Geysers, fireplaces and other sights

Some landmarks are in one town or two only: Flatland's geysers, Blood City's fireplaces and quarries, the mines, a camp. `town/src/sights.rs` says how each is laid out, with the words of the World Lore that it goes by, and `look/src/sights.rs` how it is built and what rises from it. Smoke, steam, water and flames are flat pictures that go by the time alone, like the rain, so nothing is kept from one frame to the next. The wind of the day bends them. Sizes are this engine's, unless the World Lore has one.

The Red Winga Statue and the ballista of Gandew's Goodbye Cliff are the Atlas's own models (`models/places/`). The ballista stands at the edge of its terrace and looks over it.

![The Red Winga Statue in Wingarest, and the ballista at the edge of the Goodbye Cliff](pictures/red-winga-and-ballista.png)

![The Skin Peeler Geyser, Blood City's fireplaces at night, a quarry and a mine, and the ballista and the statue as they were before the Atlas had models of them](pictures/sights.png)

What a landmark stands up as goes by the Atlas's drawing of it, then its kind, then a word in its id, in the Atlas's own order (`Place::of` in `town/src/raise.rs`). A landmark that none of them knows is a plain house. When the Atlas learns a new word, that list needs it too.

## Animals

`town/src/animals.rs` says where every animal is at a moment, and `look/src/animals.rs` builds it from a few boxes, so that one can walk around it. Like the people, none is stored. Their looks and sizes are the World Lore's (Fauna.md, with its drawings); how many there are and where they go is this engine's rule.

- **Eguas** pull covered wagons through every street that is wide enough, on its right side, and turn at its end. All wagons of a street go at one pace, so none drives into another. At night most are at home.
- **Wingas** fly over the roofs. Wingarest has the most, and Tolerideme's are pink and bigger.
- **Woolies** graze at Gandew's Central Herd, a pasture with a fence and a barn. Beside the Central Farm's barn grow rows of Rakuja. No house of the city takes that ground (`Raising::kept`).

- **Bentis** are small, round, puffy birds, black and blue, that hop beside the streets, sit on lamps and in trees, and fly from one to the other by day. Deovandski made them up on 2026-12-31. A family has a few perches with free air between them, which are found while a town is raised, and the time says on which one each bird is. Everything but their look is a guess, and `town/src/bentis.rs` has all of its numbers at its top. To see one near, `NEAR=0.6 EYE=0.18 AROUND=22 inspect picture atlas sanbi out.png benti/0`.

![An Egua with its wagon, a Winga over Wingarest, the Rakuja vines of Gandew's Central Farm, and the Woolies of its Central Herd](pictures/animals.png)

![A Benti near, two on a street lamp before Sanbi Castle, one in the air, and a street in Sanbi with some](pictures/bentis.png)

## Endlessfog and its Bruntos

"Mostly Bruntos with humans coordinating with them" (City.md): `town/src/bruntos.rs` puts them there, and `look/src/bruntos.rs` builds one after the picture in the World Lore.

- **In the streets** six of ten people have bonded with one, which walks behind them, and more are out on their own. They keep the same hours as the people (`Path::walker`).
- **The House of Bruntos** stands in a garden, with those that have no person yet. Beside it stands the statue of the one that taught people to plant Lonllows, 20 metres high and of wood. That it holds a young Lonllow is this engine's idea.
- **Lonllows**, the palms with blue fruits, grow in the open country, and in a field beside each guild that harvests them.

![The statue beside the House of Bruntos, Bruntos and people in a street, a field of Lonllows, and the same street in the fog](pictures/endlessfog.png)

## The Life 'n' Oasis Resort

"A large resort frequented by rich people" in Flatland (City.md) is all that is told of it, and the Atlas draws a large inn. `town/src/resort.rs` gives it three houses around a pool, with a bar, palms and sunshades. One wades into the pool as at the Delta Bar (`Kind::Shallows`), but here there are guests in every season. The main house has the usual rooms of an inn.

![The resort from its gate, its pool, all of it from above, and the pool at night](pictures/resort.png)

## Deltacross's crossings

`town/src/crossings.rs` builds what the World Lore tells of Deltacross (City.md), and `look/src/boats.rs` what it looks like.

- **Six crossing buildings** stand at the water, in pairs: the two nearest to each other with water in between. Each is a hall that the wagons drive through, onto a dock.
- **A big boat** goes back and forth between every two of them, with up to 15 wagons on it. Six Eguas in uniform pull it, three on each side, because they can walk on water. Whoever walks to the end of a dock is on the other side.
- **The Delta Bar** has no seats: its stands are in the water, and one wades there from the shore (`Kind::Shallows`). Its guests are there in summer only.

Where the Atlas marks no crossing, `town/src/boats.rs` still adds the small boats that every place needs to be within reach.

![A crossing building, a big boat with its Eguas and its wagons, and the Delta Bar](pictures/deltacross.png)

## Flatland's zip line

"A zip line from the mountain into the base of the Skin Peeler Geyser. Goes really fast" (the World Lore, City.md). `town/src/line.rs` hangs the Sorefaries Line between the two, and `look/src/line.rs` draws it.

- **The mountain** reaches the Atlas's spot with a spur of rock, 52 metres high, because the ground of a town was flat when it was built. Its top is a room beside the town, like the gallery of a lighthouse.
- **The ride** begins where one walks over the edge, under the frame. `Line::at` says where one is after so many seconds, at up to 130 km/h, and one can look around on the way. Whoever asks their device for less motion is at the bottom at once.
- **Houses** keep away from where the line hangs low, and a test looks for anything in its way.
- **Others** ride too, from 6 AM to 10 PM. Like the people in the streets, nobody of them is stored.

![The spur and its door, the view from the top, on the way, and the lower end at the geyser](pictures/zip-line.png)

## Waterfall

The Atlas draws Waterfall's cliff from the front, as a wide strip between the upper city and the lower one, and has the upper one 2,153 metres higher: the Cliff Walk has 10,764 steps of 20 cm. Here that is a tenth, 215.3 metres. The falls "are so big and tall that they create clouds over the entire region" (City.md). `town/src/falls.rs` turns the strip into one wall of rock, and `look/src/falls.rs` draws it ([decision 26](decisions/26-one-cliff-between-the-halves-of-waterfall.md)).

- **One line** (`Cliff::line`) goes along the edge of the upper city in the west, past the Halfway Inn, and along the back of the lower city in the east. North of it everything is as high as the upper city (`Town::rise`), and its ground is a mesh like that of a hill. The land goes on at both heights, and the river comes out of the Tolerideme Sea right at the height of the upper city.
- **From below** one looks up at the wall, with a fall wherever the map has water, and with clouds before its upper part.
- **From far away** the wall doesn't end where the haze hides a house. `Mesh::far_face` draws it nearer and as much smaller, so its picture on the screen is the right one, only pale.
- **From above** one comes to within a few metres of the edge, with clouds that drift by and spray where the rivers go over. Near it one sees as far as from a tower.
- **Half way** the Halfway Inn stands on a ledge, with rock under it down to the foot. The Cliff Walk is a way through the rock (`Passage`), from the foot to the inn and from there on to the top. It takes the four hours up and the two and a half down that the World Lore gives it, half of them on each side of the inn.
- **The elevators** have a station at each end, where the Atlas has them, and two cables between those. A Big Winga flies under them.

![The falls from a street of the lower city, the cliff with the inn on its ledge and the cables, the edge of the upper city from the air, and the lower city from the ledge of the inn](pictures/waterfall.png)

## The White Roundies

"Every winter, white roundies arrive" (City.md), and lie on the shores of Endlessfog, Freeish, Sanbi and Triangle until spring. `town/src/roundies.rs` finds the beaches: a shore with open sea before it, as near to the places of the town as there is room, and three to a city at most. From five to nine of them lie there and look at the sea, and three more swim. People stand with them by day, but not in Triangle, whose citizens "tend to keep them at bay". Who paints them asks for them only in winter (`Town::roundies` and `Town::with_roundies`), so a town knows nothing of the seasons.

They are built after the World Lore's picture: 4.6 metres long, and with their heads up as high as a person (`look/src/roundies.rs`).

![White Roundies on the shores of Freeish, Sanbi and Endlessfog](pictures/roundies.png)

## The Triangle Hall and the White Bell

`town/src/monuments.rs` builds two houses that the World Lore names and doesn't describe.

- **The Triangle Hall** stands where the Atlas has Triangle Central, because "they are the same building" (City.md). "People come here to touch" the original triangle, so it has pillars instead of walls. Seven people stand around the triangle by day, and two of them touch it (`Town::visitors`).
- **The White Bell's homestead** in Forway is "big" and "well known" (City.md), and the Atlas draws a bell. Here it is a house with two wings, and the bell hangs before its door.

![The Triangle Hall from outside and inside, and the White Bell's homestead](pictures/halls.png)

## The Saynas

"A highly sought-after companion for adventurers and traders alike", "worshiped in some sense by the Sundeath citizens" (Fauna.md). They go about in Sundeath's streets, two in five people with one beside them. `town/src/companions.rs` holds the rule, for them and for Endlessfog's Bruntos.

`look/src/saynas.rs` builds them after the World Lore's picture: "about 25 cm tall, to the ear tips", the males with spots and the females with stripes. The same shape in mud, three metres high, stands on both sides of the Fost Eye Inn's door: "Its mud protectors are Saynas: mud figures with Fost stone eyes" (City.md).

![Saynas in Sundeath, and those of mud at the Fost Eye Inn](pictures/saynas.png)

## Forway's sewer and its guards

End Lake is "a man-made lake where sewage from Forway is dumped" (City.md), so it is brown and has mud around it: the Atlas says so in `drafts/pixel.json`, and `Raising::foul` does it. The World Lore has two pictures of the pipe that the sewage comes out of. `town/src/end_lake.rs` stands it in a wall on the bank, by the Atlas's spot for the lake, with a ditch from there to the water. "Some fishers try it anyway", so three of them stand at the shore by day.

In one of those pictures two guards stand before the pipe. They do here, at every hour (`Town::guards`). "They always travel in groups" and are "somewhat slow" (City.md), so in the streets they walk in groups, slower than everybody else, in the middle of the street. Every other place has its guards too, by what the Atlas says: see [Races and guards](#races-and-guards).

![Forway's sewer by day and at night, and guards at the palace](pictures/guards.png)

## OutBalls and InBalls

Flatland's two famous bathhouses face each other, each on the Atlas's own spot for it, with a lane from gate to gate (`town/src/baths.rs`). OutBalls has "the biggest hot spring", InBalls the smaller one (City.md). One goes in under the banner and wades into the water, in every season. The screens, the houses and the banners are this engine's, and so is the way that leads there: where the map has a spot on a cliff, the findings page says so too. The table with ball-shaped soap is there because of the children who renamed the banner.

![OutBalls from its gate and by its hot spring, by day and at night, and both from above, when they still stood side by side](pictures/baths.png)

"We could put each one in a different hill" (Deovandski, 2026-12-31), so each has one, with a valley between them. They are the only hills inside a town so far, and Waterfall has its cliff: a town is built on level ground and lifted at the end ([decision 24](decisions/24-a-town-is-built-level-and-then-lifted.md)). Each is 6 metres high, its slopes go 22 metres out where there is room, and OutBalls has a steep bank to the lake behind it. Those numbers are this engine's, all in `BATHS` in `town/src/hills.rs`, until the Atlas has heights.

![OutBalls and InBalls on their hills from the valley, InBalls from the gate of OutBalls, and OutBalls with its bank from over the lake](pictures/bathhouse-hills.png)

## The Finger Cake Factory and the 300kg Club

`town/src/works.rs` builds both. The Atlas draws them as ordinary halls, in the colours of roof that they have here.

- **Waterfall's Finger Cake Factory** is "a large factory that makes all kinds of Finger Cakes" (City.md). They were thought of "after someone lost a finger on the cogs", so three cogs turn on its front, tooth in gap. On the table before it lie the eight kinds that City.md names. What each looks like is this engine's.
- **Tolerideme's 300kg Club** lets in only "citizens who weigh more than 300kg" (City.md). So a scale stands before its door. The walk lets everybody in.

![The factory from the street, its cogs and its cakes, and the club with its scale](pictures/works.png)

## Forway's schools and Triangle's mansions

`town/src/schools.rs` builds both. The Atlas draws the mansions as ordinary halls. How the schools are built is in its `models/houses.json` (`styles`): black stone with red corners in two steps, with a band at each floor and battlements, like an embassy made small (`look/src/gothic.rs`).

- **Forway's nine specialized schools** (Education.md, E1 to E9) have a fenced yard each, with a sign, a teacher with pupils by day, and what one learns with: pots over fires, cloth on lines, a crane, desks, a ruin, anvils, dummies of straw, a camp, Fost stones. All of that is this engine's, after the subjects that the World Lore names.
- **The mansions of Triangle's three guilds** (City.md) are great houses with two wings, like the White Bell's homestead, with a three-sided bed of flowers. Their roofs have the Atlas's colours.

No tree stands between a named house and the spot from where one looks at it (`town/src/plants.rs`).

![A school from the side, two more with their yards, and one at night](pictures/schools.png)

## Sanbi's harbour

The World Lore says what Sanbi lives from (Kingdoms.md), and `town/src/harbour.rs` builds it where the Atlas marks it:

- **The dockyard**, "where ships get built & repaired": one ship on the stocks, with its ribs still showing, and one at the quay under a crane.
- **The Old Wharf**, "now used chiefly by smaller boats to be taken ashore": an old pier with rowboats on both sides of the waterline. The Atlas marks it in the water, so it begins at the nearest shore.
- **The Fish Drier Factory**, with its "glass greenhouses used to dry fish in the sun".
- **The Fish Oil Extractor Factory**, with vats, barrels, and a scientist beside a block of Elemental Ice.
- **Ungandy's factory**, with crates of its "Deep blue non-explosive nari bombs".

`Raising::shore_near` finds the spot for the first two: the nearest shore with open water on one side and land on the other. How everything looks, and how many of it there are, is this engine's own.

![The dockyard, the Old Wharf, the three factories, and Sanbi from the water](pictures/harbour.png)

## Seven more trades

`town/src/trades.rs` has a table of what stands in the yard of each, after what the World Lore says of them (City.md and Kingdoms.md):

- **Tolerideme's Alcohol School**, where workers learn to "test alcohol": stills, and a table where a teacher lets them taste.
- **Its Alcohol District**, "where many small beer, ale & spirit crafting companies [...] compete for the popular vote": four breweries around a square, each with its vat and its own table.
- **Its Redtree Processing Center**, "the biggest place to buy Wood People-related paraphernalia": trunks and boards of redtree.
- **Sweetlake's Black Gold Trading**, a "corporate office": three floors, with jars of the black honey that Sweetlake lives from.
- **Ganyrami's fishery**, that "somehow never got robbed": fish on racks, and two who watch the door.
- **Blood City's Nari Extraction Coordination Office**, that "investigates and prosecutes": boards with notices.
- **Its Animal Part Extraction Facility**, which keeps things as fresh as can be: blocks of ice.

The Atlas gives them their spots and the colours of their roofs. The rest is this engine's own.

![The seven, in this order](pictures/trades.png)

## Freeish's villages and guilds

`town/src/farms.rs` gives eleven places of Freeish their fields, after what the World Lore says of each (Kingdoms.md). The plants have the size and the look of its drawings (Flora.md).

- **The two Carbeylands** have the same sign and the same fields of Carbey, because "neither side will bend the knee". A test holds them to it.
- **Big Gyut** shows the "oversized Gyut" it is named after, and **Sweet Siguash** grows Siguash "in mass".
- **Peaceful Life** grows Carbey and Gyut. **Endland**, "close to the water", grows Siguash and dries fish.
- **Farplace** and **Lishies Eater** belong to the group that relies "on hunting more than farming": hides in frames, and a fire.
- **The Gyut Farming Guild** has crates of fruit. **The Greenbread Farming Guild** has two trees of 15 metres, with fruits as large as a person.
- **Two Hearts**, a guild of adventurers, has two hearts on its banners, and dummies to train with.

The three guilds have their names over their doors.

The signs are in **the Vraki script**. `look/src/vraki.rs` reads the letters out of Deovandski's own font, `look/font/`, and paints them in texels. Nothing there draws a letter by hand, and the font has a licence of its own. `town/src/signs.rs` has all the words that are on a sign. The walk page has the same words, so that whoever looks at a sign reads it on screen in the language of the page: `look::read` finds the sign, and a test holds the two lists together.

A bush is a flat picture that turns to whoever looks, like every tree here. A field of Carbey is a wall of ears for each row, and one can walk through it.

The Atlas gives them their spots and the colours of their roofs. What the World Lore doesn't say, like the number of bushes, is this engine's own.

![Carbeyland, Big Gyut, Sweet Siguash, Endland, the Greenbread Farming Guild, Farplace, the Gyut Farming Guild and Two Hearts](pictures/farms.png)

## Taverns, and Ganyrami's Central Hut

`town/src/taverns.rs` gives fifteen taverns, bars, places to sleep and guilds their name in the Vraki script over the door, a sign with a picture of it, and guests in front. Four signs share one texture, like those of Forway's schools.

What stands in a yard follows the World Lore where it has a word on the place (City.md and Kingdoms.md): the Black Bathtub has its tub and two at the door who look at everybody, because "only certain ranks get in". At Randy's Payupfront one pays at a counter in front. Sleepy Jona shows its beds, and the Half-Cruros their boat.

A `Regular` has hours of its own. Most taverns are open from 11 until 2 at night, which is this engine's pick. Old Bert's Bar has guests from 17 to 23, because "they only open for dinner".

**The Central Hut**, "one of the biggest Lishies huts ever seen", is a roof of straw on a ring of posts. "The fire used to be a massive beacon", so it is open all around, and one walks in. Two are by the fire at every hour.

![Signs of the taverns, and the Central Hut](pictures/taverns.png)

## Shops

![Four shops: a blacksmith in Sanbi, a baker in Tolerideme, a fishmonger in Freeish and a toy store in Endlessfog](pictures/shops.png)

The Atlas lists the kinds of shops and what each looks like (`shops/shops.json`), and a town's layout has a spot for each shop, with that kind. `town/src/shops.rs` gives such a spot an ordinary house, as tall as its neighbours, and hangs a `Stand::Shop` on it. `Mesh::shop` paints its awning in the two colours, and the picture on its board dot by dot, with colours on the corners as for a model. So a new kind of shop needs no new texture and no change here.

Whoever looks at the board reads what kind of shop it is, in the page's language. The page's word for it is `kind-<id>`, the same as on the map. A kind that the page has no word for yet shows its id.

Where a town has no room for a shop, the Atlas has it sell at the market (`at_market`): 32 trades in Waterfall, Gandew, Deltacross and Tolerideme. `Raising::market` gives each a stall (`Stand::Stall`) in the same two colours and with the same picture. The stalls stand in a ring that looks inwards, with a seller behind each from 7 to 19, and one comes in from the south. The markets of the other towns keep the five plain stalls.

![The markets of Waterfall, Gandew, Deltacross and Tolerideme](pictures/markets.png)

## Names over the doors

Forway's nine schools, both bathhouses, and the factories and trades of eight towns have their names in the Vraki script over the door, 23 of them, as the Atlas writes them. Whoever looks at one reads it on the screen in the walk's language, as for every sign.

`Raising::name_over` hangs a name between the windows of two floors, or before the edge of a low roof, and makes it smaller where the house is not wide enough. A new one needs its word in `town/src/signs.rs` and the same word in `src/pages/walk.astro`; a test holds the two together.

Tolerideme's Alcohol District has no name anywhere: it is four breweries around a square, and the World Lore names none of them.

![Names over six doors](pictures/names.png)

**The inns, hostels and hotels** have theirs too, 54 of them, listed in `town/src/inns.rs` as the Atlas writes them. Three are in Aldemeri and Bahyum, which nobody can walk through until the Atlas has a scale for them. A test goes through every town: an inn that the Atlas adds or renames fails it until its name is in the list and on the walk page.

![Names over six inns](pictures/inns.png)

## The arenas

`town/src/arena.rs` builds two of them, with people in the seats by day (`Town::crowd`): how many come goes with the hour, as in the streets.

- **Lonida Stadium** in Forway is "a privately owned stadium where some big events occur" (City.md). The Atlas draws it round and of pale stone. That it is 92 metres wide, with two rows of arches, flags in the colours of Forway's quarters and a stage, is this engine's.
- **The Trial Center** in Sundeath is smaller and plain. "Often people are judged and executed in front of everyone else" (City.md): here one only sees who came to watch.

![Lonida Stadium from its gate, from the street and from above, and the Trial Center](pictures/arenas.png)

## Sundeath

Sundeath lies inside its mountain: [decision 13](decisions/13-sundeath-lies-under-its-mountain.md). `town/src/cavern.rs` measures how far every spot is from the streets and the houses, turns the rest into rock, and stands a wall along the edge and a roof over it. Both are ordinary things, so the painters know nothing of it. `Town::cave` says that there is neither sky nor weather anywhere in the town. The two public ways that begin at the main door, the Pathway, come from `drafts/sides.json`.

![Sundeath](pictures/sundeath.png)

Through the door one comes out before the mountain (`town/src/outside.rs`), where the roads to other places end. What stands there is the Atlas's second view of Sundeath: the two holes of the Pathway, the wall with the open door, a house at each end of it, and four beasts of mud with eyes of Fost stone. The Atlas draws it from the front, so where things are to the left and to the right is its own, and how far apart and how large they are is this engine's. It lies on the same ground as the town, right before the door, and `Town::before_the_mountain` says who is there: they have a sky and weather, and `Town::hides` keeps the town from being painted for them. The minimap shows the engine's own map there, because the Atlas's picture of the town ends at the door.

The edge of that desert is the edge of the town: beyond it is the land, on foot and in the air. `land/src/mountain.rs` makes the rest of the mountain, under the front and over the cavern, so for the land only the desert is the town's own ground (`Site::open`). `Scene::instead` leaves the land away only there. Inside there is no land at all, and no seasons. `inspect/src/out.rs` checks that nothing of the cavern comes out of the mountain, and `npm run engine:test` walks and flies out and comes back in.

![Before Sundeath's mountain on a Big Winga, the front from the desert, over the mountain, and its far side](pictures/sundeath-from-outside.png)

![The front of the mountain, the larger hole, the way out through the open door, and the wall at night](pictures/outside.png)

## Boats and elevators

Five cities lie on more than one shore: Deltacross, Freeish, Sweetlake, Tastyleaf and Waterfall. `town/src/boats.rs` finds the parts of a town that one can't walk between and joins them by boats, with the fewest and shortest crossings that begin near a dock, a street or a named spot. The elevators of Waterfall are the four lines that the Atlas draws, with a shaft at each end. All of them are passages, as inside Gandew ([decision 11](decisions/11-passages.md)). `inspect check` walks through every passage, so it says when a place can't be reached.

## Behind the doors

Every house that the Atlas names has a room behind its door, about 160 in all (`town/src/rooms.rs`). A room lies right where its house stands and is as large as its ground floor, so the map stays true. Between the two is a door that one opens by hand (`town/src/doors.rs`, and [decision 15](decisions/15-doors-are-opened-by-hand.md)). While it is shut, the painters get the squares of the street outside and only the room inside. While it stands open they get both, each with its own light (`Scene::in_sight`). `Town::push_out` and `Town::holds` answer for the street or for the room, whichever one is in. When a door would open onto the wall of another house or into the water, it moves to another side, and a house with no free side stays shut.

What stands in a room goes by the kind and the name of the place: tables and a hearth in an inn, beds in a hostel, benches in a workshop, a long counter at a lender's. Whoever keeps it is behind the counter. A test walks from every door to its counter and out again.

![The door of the Broken Beak Hotel, shut and open, the street from inside, and a door of the castle](pictures/doors.png)

An icon before every door that is near says whether one can go in: "Can you add a overlay in front of doors that shows if it is enterable or not?" (Deovandski, 2026-12-31). It is the same open door with an arrow either way, with a red X over it where one can't, and he picked it out of two. `look/src/doorways.rs` finds the doors. Every door that is painted in the street or in the room around the eyes counts, whatever thing it belongs to, and so does every door with a model of its own. One can go in by those of `Town::doors` and by those with a `Passage` right before them. The balconies of the castle, the doors that the Atlas calls `shut` and the few homes that don't open get the X, and an open door gets nothing. A new kind of door needs its layer in `is_door` and its thing in `has_doors`. `inspect/src/doorways.rs` stands before every way in of every town and asks whether its icon is right.

The page draws the icons over the picture, so both painters have the same (`src/scripts/walk/doorways.ts`). They come up between 14 and 10 metres, four at most, and grow for whoever is within 4 metres. Nobody sees one from a Big Winga. The two pictures are `src/assets/door-open.png` and `door-shut.png`, 16 by 16 dots.

![Three homes that one can go into, and the gallery of Sanbi Castle with the door to a balcony](pictures/door-icons.png)

![The rooms](pictures/rooms.png)

Inns and hostels have stairs in the corner behind the hearth, up to where the guests sleep (`town/src/guests.rs`): a corridor with a room behind every window in an inn, and one long room full of beds in a hostel. That floor lies beside the town like every floor over the ground, west of it, and `Town::really_at` still says which house one is in. A test climbs all of these stairs and walks to every bed.

![Upstairs](pictures/upstairs.png)

## At home

Every other house is somebody's home, and opens as well (`town/src/homes.rs`). There are about 109,000 of them in all towns, so none has rooms before somebody opens its door: `Town::open_home` makes them then, in about two milliseconds, and [decision 21](decisions/21-a-home-is-made-when-its-door-opens.md) says why. Chance from the spot of the house picks what stands where, so a home is the same on every visit.

Which rooms there are, what stands in them and who is at home are facts, and come from `models/homes.json` (`atlas::Homes`). The Atlas doesn't have that file yet, so the one in [`proposals/`](../proposals/README.md) stands in for it ([decision 23](decisions/23-what-the-atlas-lacks-is-proposed-in-its-own-format.md)). `homes.rs` builds a home from it, and what follows is what the proposal says.

- **Downstairs** are the kitchen and the parlor in one: a brick stove and a sink as in the homes of volume 3, a table, a couch, books. A home with a single floor has its beds there too.
- **The stairs** are climbed step by step. The hole over them shows the next floor, and a railing goes around it up there.
- **Upstairs** are bedrooms with a doorway each, and an attic under the roof when there are more than two floors.
- **Wall to wall:** a side with a neighbour right behind it has no windows. Where two houses stand in each other, each has its rooms in what is left of it (`Town::within`).

A home stays shut where its door opens into a wall or water, where less than 3.4 metres of it are left, or where it stands on posts: 453 in all. `inspect/src/homes.rs` opens 60 homes of every town, climbs all their stairs and walks to every bed. To paint one: `HOME_FLOOR=1 inspect picture atlas sanbi home.png 60 120 0` takes the home nearest to that spot, 0 is its door from the street and 2 its next floor.

![A home's open door, two kitchens, a bed, the way to the stairs, and an attic](pictures/homes.png)

## Up the lighthouses

A lighthouse has a door on the side of the street, and its stairs lead to the gallery around the lamp, 22 metres up (`town/src/lookouts.rs`). The gallery is a room beside the town, like every floor over the ground, so the walker stays on flat ground and can't walk off the edge. Only the eyes are elsewhere: `Town::sees_from` and `Town::height` put them over the lighthouse, and from there they see the town and not the room, twice as far as from the street. ![From the lighthouses](pictures/lookouts.png)

The three towers of Sanbi Castle have a walk around their upper half, and one climbs out to it beside the window on the fourth floor. Forway's palace has a terrace, 9 metres up, with a door from its third floor, because the Atlas keeps the floors over that for staff. Both are a `Roof` of their building (`town/src/insides.rs`). The buildings have rooms of their own right under them, so what one sees goes by the eyes and not by the spot: `Town::room_around` knows no room for eyes that high.

![From the southeast tower, the south tower, and the terrace of Forway's palace](pictures/towers.png)

## Inside the great buildings

The embassies, Forway's palace, Sanbi Castle with its three towers and Tolerideme's castle have their floors from the Atlas (`drafts/sides.json`, read by `atlas::Sides` and raised by `town/src/insides.rs`). Sanbi Castle's are plans from above, after Deovandski's own, so every room, doorway and front door is where he drew it. How large it is comes from `measures` in the same file: the house is 40 metres long (Deovandski, 2026-12-30), and `town/src/castle.rs` works out everything else from that. The towers are as wide as the Atlas measures them, 10 metres from outside to outside since 2026-12-31. The furniture in it is the Atlas's as well, from `models/places/` (see [the pipeline](PIPELINE.md#inside-the-castle)), and a wall between two rooms is as thick as the plan leaves room for. The others are cut open from the side: the Atlas says which floors there are and what stands on each, and how far to the right, and this engine picks how far to the back.

The ground floor lies in its building. The floors over it lie beside the town, out of sight, in rows of eight so that none is too far away for exact numbers, and the stairs are passages. `Town::really_at` says where somebody on such a floor really is, for the map and the debug screen. A floor that the Atlas keeps for staff has no stairs to it.

**Sanbi Castle's staircase is a real one.** One walks up it step by step, and sees the gallery from the atrium and the atrium from the gallery. The two floors still lie side by side on the flat ground. `town::Well` joins them: who comes up through the hole goes on at the same spot of the other floor, and nothing on the screen moves (`Town::climbs`, `Walker::step`). `Scene` paints the part of the other floor that one can see through the hole where it really is, four metres higher or lower, with whoever is in it. `Walker::up` is how high one's feet are, and `Land::step` which step they come to, so one can be on the stairs or walk under them at the same spot. `inspect/src/stairs.rs` walks up and down them as a visitor does. A floor in the middle of a tower has two of them, `Room::wells`, one up and one down, and `Scene::shaft` follows them to every floor that one sees from there. The next flight begins right over the hole that the last one came through, so one only goes down where no step is under one's feet. Whoever is on the stairs passes over what stands below them. To paint from a step: `UP=2.6 inspect picture atlas sanbi step.png sanbi-castle-1 271 247 25`: a view of the Atlas, a spot in its units, and which way one looks.

![The atrium from below, the stairs, and the atrium from the gallery](pictures/castle-stairs.png)

![Inside](pictures/insides.png)

To paint one of them: `inspect picture atlas sanbi hall.png sanbi-sanbi-embassy/1/inside`. The number is the floor, and Sanbi Castle has the ids of its views there, like `sanbi-sanbi-castle/sanbi-castle-2/inside`.

[Decision 12](decisions/12-the-insides-are-the-atlass.md) says what is the Atlas's and what is this engine's own.

## The weather

`atlas::Weathers` works out the weather of any spot on any day, from the date alone. The rules and the steps are the Atlas's (`weather/`), and a test holds this version to all 400 of the Atlas's worked examples, to the last digit they show. So a town here has the weather that the Atlas and the games give it on that day.

`look::Air` says what a weather does to the picture: how much of the sky the clouds cover, how much light comes through, how far one sees, and how much falls. The rain and the snow are in the same mesh as the people, so both painters draw them alike. The clouds are part of the sky, which each painter has its own version of. In a storm the lamps are lit by day, and the Tastyleaf Tree shines whenever it rains.

`Weathers::wind_over` gives the wind, in the Atlas's own steps too: what usually blows there in the month, swirls around the fronts, gusts in the rain, and the mountains of `weather/ground.json`, which the Atlas makes from its map of heights. The same 400 examples hold it. It slants the rain and carries the snow along. Down in the streets, 60 percent of it is left, which is this engine's own number. The debug screen shows the whole of it, and the side it comes from. The clouds drift as the Atlas's fronts do, not with the wind.

To look at one weather, whatever the day's is, add it to the address: `/walk/?weather=storm#sanbi`. The names are `clear`, `cloudy`, `rain`, `storm`, `fog` and `snow`.

[Decision 9](decisions/09-the-weather-is-the-atlass.md) says what is the Atlas's and what is this engine's own.

## The seasons

`atlas::Seasons` says which season a day has, how far a turn is, and how much snow lies. The days and the rules are the Atlas's (`seasons/seasons.json`), and a test holds this version to its 180 worked examples. Snow lies where the weather of the last five days left it, at the town's own spot on the map.

`look::Dress` turns that into textures and tones of the ground, with the Atlas's own colours (`look/src/seasons.rs`). They are made anew only when something changes that one can see, so a season costs nothing between two such moments, and the painters know nothing of it. Trees that lose their leaves come in four kinds that look the same in summer, and each kind turns at its own moment, so a wood turns tree by tree. Pines stay green, rock stays rock, and Endlessfog, where it never gets cold, has a little of every season and no snow. There is no season inside a mountain.

N goes to the middle of the next season. To look at one season whatever the day is, add it to the address: `/walk/?season=fall#sanbi`. `?hour=22` begins at that hour of the day. With `?weather=snow` the ground is white too.

[Decision 14](decisions/14-the-seasons-are-the-atlass.md) says what is the Atlas's and what is this engine's own.

![Spring, fall, winter and snow](pictures/seasons.png)

## What one hears

`hear::Ears` is asked about 14 times a second and answers in two kinds of lines. `on` is what goes on and on: the fountain, the sea, a wagon, the rain. `once` is what sounds within the next 160 ms: a step, a hoof, a bird. The page (`src/scripts/walk/sound.ts`) fetches a file when it is first heard, and mixes with the browser's own Web Audio. The crate knows no browser, so `inspect` tests it without one.

- **From where it happens.** Each sound has a spot. It gets quieter with the distance (`near` and `far` in `sounds/sounds.json`), comes from its side, and loses its high notes far away and behind a shut door.
- **Behind a building** a sound is quieter and duller (`behind.rs`). It takes the shortest way around the houses or over their roofs, and the longer that is than the straight one, the more is lost. So nothing jumps at a corner, houses that stand wall to wall are one wall, and from high up nothing is between. `town/src/covers.rs` says what is as high and as thick as a house. Rain, wind and the birds that nobody sees come from all around, and stay as they are. A sound takes some millionths of a second.
- **Feet and hooves** go by the ground under them: stone, earth, grass, sand, snow, boards or shallow water (`around.rs`). One's own steps are those that `walk` counts, so they follow the pace. Hooves go by the speed of the wagon.
- **Whoever rides** hears the Egua and the wheels of their own wagon, or the water along their boat (`ride.rs`), and no steps.
- **Wingas** beat their wings where one sees them, and call "Quil!" as in volume 1, with the voices of real parrots.
- **Bentis** have the call of the bem-te-vi, and nobody else has it: "when you hear the bem-te-vi call it's from an actual bird" (Deovandski, 2026-12-31). One calls from where it sits, up to 90 metres away, and once more if it is still there. Where no Benti lives, and at night, one hears none.
- **Birds that nobody sees** are the lines in `wild`: near which ground, from when to when, and how often. Rain and snow silence them, and at night there are crickets.
- **Calls take turns** (`calls.rs`): in every five seconds one Winga or one bird calls, or nobody. So two never call at once, and there is quiet between them. In a street of Sanbi that makes about 9 calls a minute, and more in the woods. Before, it was 55, which was too much for Deovandski.
- **Nothing is thrown by the clock.** Which bird calls in which second goes by the name of the town and that second, as everything that moves here ([decision 4](decisions/04-names-not-dice.md)).

All 32 files are 812 KB, and nobody loads one before hearing it. `npm run sounds` makes them again. L turns the sound off, and the menu has the volume.

[Decision 19](decisions/19-what-one-hears.md) says why most of it is made in code.

## People and lamps

Nobody in the street is stored. Everybody has a name (their street and a number), and `Town::people` works out from it and from the seconds gone by where they are, so the same second always finds the same people in the same places. Only those within 160 metres are worked out. Few are out at night. The painters get them as one more mesh, made anew for every picture (`Mesh::of_people`), and everything else stays in its squares.

**Nobody jumps, and nobody disappears while one looks at them.** A street is a line with bends. Whoever keeps some metres to one side of it would jump at every bend, and vanish wherever a lamp or a wall stands in their way.

- **Lines to go along.** `town/src/routes.rs` works out some for each street while the town is raised: around whatever stands there, and without a corner to jump over. Everybody in the street follows one of them. A group of guards changes sides on the way, before it turns back.
- **Wagons drive a loop,** up the right side and back down the other, with a bow at each end that is as wide as the street allows.
- **Animals walk behind their person,** on the same line.
- **The hour.** `town/src/watched.rs` remembers whom one sees. When the evening comes, whoever is in the picture stays until one looks away, and nobody new appears in it.
- **Close by.** A person is left out of the picture only within about a metre of the eye, where one would look into them, and a wagon only when one stands in it.

`town/tests/streets.rs` watches the streets of five towns twenty times a second, and fails as soon as somebody is farther away than they can walk, or gone. In three minutes in Sanbi, the way it was before had 1,485 such moments.

![The same street in Sanbi over five seconds: a wagon comes to its end, turns, and drives back](pictures/wagon-turns.png)

How many there are, and the fost lamps along the streets of every city but Sanbi (`town/src/lamps.rs`), are this engine's own rules, and the debug screen says so of a lamp. In Freeish and New Freeish the lights are old Soul Wood trees with one of the Trunk People in each, as the World Lore says of Freeish.

### Races and guards

![Sanbi's guards at the castle's gate, a pack of Tolerideme's, Freeish's guards, Forway's at the palace, Wozefaries in Flatland, and a Darfaries behind the counter of an inn](pictures/races-and-guards.png)

Who lives where is the Atlas's, in `models/made/folk.json`: how many of a hundred are of each race, how tall a woman and a man of it are, which colours of skin, hair, eyes and clothes they have, and its models of them. `town/src/folk.rs` gives everybody their race and their looks by their name, as all else about them, so nobody changes between two visits.

**Guards.** The Atlas says which kinds a place has, how many of them live there, how many go together, and at which gates, doors and roads some of them stand. "Cities uses Forway guards", and "within the region of a kingdom, you can see sometimes guards of the kingdom outside the main kingdom city as well" (Deovandski, 2026-12-30). So a kingdom's patrol comes by in its other towns now and then: `Town::rounds` works out from the day, in steps of three hours, whether one is there. `town/src/guards.rs` holds what is this engine's: a third of a place's guards are on duty at once, those who stand nowhere walk its wide streets, and a group goes two abreast.

**The models.** `look/src/bodies.rs` makes them walk. The Atlas says where a model bends (hips, knees, shoulders, elbows, a tail) and which of its paints is whose. The feet decide how high the whole body is, so nobody sinks into the street. Sorefaries fly, about a metre up. A light model has about 900 triangles, and a market can have a hundred people in sight, so one is whole within 13 metres only. Up to 45 metres it is a few boxes for each limb, and beyond that a few boxes for the whole of it, all made from the model itself. A light model has no eyes, so `atlas/src/faces.rs` takes the eyes, brows and mouths out of the full one when the files are packed: 45 bodies share a few faces.

Only the models that a place needs are fetched, after the town itself. Until they are there, everybody is this engine's own flat figure.

### Humans, and whom one knows by name

![Tolerideme's market, a Pharaoh of Sundeath, a Darfaries of Gandew, a face in Flatland, the queen in her office, Laura before the White Bell, Forway's market, and Akemi in Blood](pictures/people.png)

**What they wear.** "Dressed according to the region, plus taking into account who they are", and "fat humans included too ( a lot in Tolerideme)" (Deovandski, 2026-12-30). The Atlas dresses everybody of its World Lore and up to 30 people of each town: a body, hair, a hat, a beard, an apron, a tool, and a colour for each (`models/made/roster.json`). A crowd is many more, so whoever goes about without a name wears what one of those 30 wears, with skin, hair, eyes and clothes of their own out of the Atlas's colours. How many of them are fat is the Atlas's number for the town. A tool stays upright while the arm swings, and whoever stands at a counter has left theirs at home.

**Whom one knows by name.** Deovandski, 2026-12-30: "Allow the player to see those names and click to interact to see their profile." The Atlas says who they are, and `town/src/named.rs` stands them where it has them: at a spot of a room, beside the door of an inn or a guild, or, when nobody wrote that down, in a street of their town that is always the same. The hours and the days are the Atlas's too: the king is in his office by day and in the living room in the evening. `look::known` says who of them is in sight from 22 metres on, and `src/scripts/walk/names.ts` writes the names of those of the World Lore over their heads. Of whom the Atlas made up, one learns the name by looking at them. A click, a tap or the I key opens what is known about them. An address can lead to them: `#sanbi@neferteri-sanbi-royal`. What happens in the novels stays closed until somebody opens it.

**The profiles** are the words of husbandoutworld.com, in every language that it has, out of `people/profiles/` of the Atlas. Volume 4 isn't out, so `inspect/src/unread.rs` leaves out what they say about it, in every language, before the files come to this repository. When it is out, the number there is the one thing to change.

"Yes, use 1039" (Deovandski, 2026-12-31): the walk's year is the one that the Atlas has its people in (`year` in `roster.json`), and its day is the one beside today's. So who is where follows the novels' days, and an age in a profile fits the clock. The Atlas's own map begins on that same day, so both have the same moon and the same weather at the same hour.

### Lamps

![A village of Sanbi by day and by night, a street of Forway, and a room, all with fost stone lamps](pictures/lamps.png)

Every house has a fost stone lamp beside its door, in villages too, and its light is white, in the windows and in the rooms (Deovandski, 2026-12-30). `Building.lamp` says whether one hangs there, and `Mesh::door_lamp` hangs it. Its shine on the wall is a texture of its own (`Layer::Halo`), whose dots are only there at night: they have the alpha `HALO`, which both painters know. Rooms get about one lamp for every six metres of floor (`Mesh::hanging_lamp`). `Light::indoors` is white, and `Light::cave` stays warm, for the fires in a cavern.

Where the Atlas says that fire lights the streets, in Gandew and Sundeath, torches stand along them. Their homes have fost stones. The fourteen villages of Sanbi's region have the white plaster, the blue roofs and the blue doors that the Atlas gives them, as in Vol 2 (`Wall::Village`).

## A Big Winga, and one's own hands

![On foot with one's hands in front, the boots when one looks down, and Sanbi from the back of a Big Winga](pictures/big-winga.png)

Deovandski, 2026-12-30: "big winga" mode "puts the viewer on top of a big winga and allows them to float go up down", with "a bird flap animation", and "the player is seeing the world through me". B gets on and off, Space goes up and X down. On a touch screen three buttons do the same.

It comes to nobody in a building: "make sure to not allow big winga inside of buildings" (Deovandski, 2026-12-30). `Wanderer::winga` refuses it in a room, in a mountain and under a roof that one walks under without a door (`Roofs::covered`), and the walk says "A Big Winga needs the open sky". Nor does it get in later: it flies over whatever stands there, and only somebody on foot opens a door and goes through it.

- **Flying** is `walk/src/flight.rs`. A `Walker` with a `Flight` goes over a `Sky`, a trait like `Land`: whether there is air to fly in, how high what stands there is, and where one can get off. Whoever gets on goes up 4 metres at once and floats there. While it floats the bird keeps its way, so one can look around on its back, and it turns after its rider once it goes somewhere. It beats its wings hard to float and to climb, and hardly at all when it sinks or goes fast.
- **How high everything is** comes from the triangles that are painted (`look/src/roofs.rs`), a square of the town at a time when one comes near. So nothing that one sees can be flown through, a new kind of thing needs no height of its own, and one can land on a roof.
- **Getting off** takes one down to the nearest spot where one can stand, around whatever is in the way.
- **Not everywhere:** there is no flying in a house, in Gandew's halls or in Sundeath, which lies inside its mountain. Over the edge of a town one flies on over the land, and over Sundeath's mountain too.
- **The bird is the Atlas's:** its model in the air, its seat and its reins (`models/made/big-winga-flying.glb` and `big-winga-seat-flying.glb`), and from `models/creatures.json` where its wings turn, how high its rider's eyes are, and how fast and how high it flies (`town::Steed`, `Wings::of`). The light models are enough, about 900 triangles, because its rider never sees all of it at once. The page fetches them after the first town, so nobody waits for them.
- **How it moves is this engine's** (`look/src/rider.rs`). A wing isn't turned as one stiff piece: a wave runs out along it to the tip. On the ground the wings fold against its sides. The wind lays its crest back, for the crest of the model stands right before the eyes of its rider. On the ground it stays level too. The Atlas has a model of it standing up straight, but its rider sits behind the neck and would see nothing else. For the same reason the back of the seat isn't painted: it is right behind the eyes, and whoever looks around would see that alone.
- **Oneself** is in the same file, made anew for every frame like the bird. The camera slides its picture instead of turning it, so one's own body is small and close to the eyes, which looks the same as large and farther down and reaches into no wall. The hands of a rider are where the model has the reins.
- **From up there** one sees up to 2.6 times as far as on foot. Over Sanbi that is about 65,000 triangles at most, against 36,000 at the fountain.

To paint it without a browser: `WINGA=18 BEAT=0.25 HEADING=-20 PITCH=-0.2 inspect picture atlas sanbi out.png 309 135 180`, and `ME=0.25` for the hands and feet on foot. `WINGA` is how high it is, and `BEAT` how far its wings are in their beat.

## Where the novels' pictures were taken

The Atlas has a list of the 88 pictures of volumes 1 to 3, `world/waypoints.json`, and Deovandski sets for each where somebody would stand to see it. V, or "The novels' pictures" in the menu, opens that list in the walk. Picking one goes to its spot, or into its room or near its landmark while it has none. K keeps the spot one stands at, with the way one looks. O lays the picture itself over the walk, half seen through, to find the spot by: it comes from the HusbandOutWorld repository, and only then.

The kept spots stay in the browser. "Copy the spots for the Atlas" gives them as JSON, one line for each picture, with the fields that the Atlas's list has: `place`, `view`, `room`, `at`, `eye`, `bearing`, `pitch` and `fov`. The walk never writes to the Atlas, and its `basis` isn't in there: whether a spot counts is Deovandski's to say.

`town/src/chart.rs` turns a spot of the town into the Atlas's own numbers and back (`Town::pin`, `Town::unpin`). In the streets those are the layout's units, inside Sanbi Castle's walls and in its rooms the units of those plans. An embassy is cut open there, so the Atlas has the floor and how far to the right one stands, and no depth. A floor without a plan, like the upper ones of an inn, has no numbers, and the walk says so. The camera slides its picture instead of tilting it, so `pitch` is the angle of the middle of the picture.

## How much work a picture is

The menu of the walk has a Graphics window: a level, what the level sets, the resolution and a frame rate limit ([decision 27](decisions/27-three-levels-and-a-watch.md)). `Wanderer::graphics` takes the numbers, and `look::Quality` carries those that a painter needs: the lines of the picture, how much farther than usual things keep their full shape, and how many spots a dot takes the mean of. Both painters go by it.

- **The choices and the four levels** are in `src/scripts/walk/levels.ts`, once. Ultra is the highest ([decision 30](decisions/30-ultra-shows-the-mountains.md)), and only the names in `STRONG` get there by themselves. The window (`src/components/WalkGraphics.astro`) is made from the same list.
- **The level that a device gets** is a first guess by its graphics card, memory and processor, and then what `watch.ts` measures while somebody walks. The line "graphics" on the debug screen says both.
- **To try one,** choose it in the window. To have the walk look again, choose Automatic again.
- **The tests** pretend to be all kinds of devices: `tools/graphics-test.ts`.

![Above, Sanbi from a Big Winga on low, medium and high. Below, its fountain in 200, 400 and 800 lines](pictures/graphics-levels.png)

![Old Fuhrair and Sanbi from a Big Winga, left on high and right on Ultra](pictures/graphics-ultra.png)

## The extras of the picture

The same window has the extras: shadows, darker corners, moving water, the light of lamps, and a glow ([decision 28](decisions/28-finer-pictures-are-extras.md)). `Wanderer::extras` takes one bit for each, in the order of `look::Extras` and of `EXTRAS` in `levels.ts`. Only the WebGL painter has them. A sixth, `farther`, comes with Ultra: finer shadows and more lamps, farther away too. Everybody begins with the other five, or with the three light ones on an old or cheap card. `STEPS` in `levels.ts` is the ladder that the watch goes up and down, until somebody picks their own.

- **The shaders** get a `#define` for each, and `extras.glsl` at their end (`engine/web/src/shaders.rs`). With none, they have none of its lines. `sky.glsl` is the sky of `ground.frag`, which the water of the land needs too.
- **Shadows:** `Light::casts` says whether the sun or the moon throws them and how dark they are. `Shadows` paints what stands within 70 metres of a spot before the eye as the sun sees it, 2048 dots wide, and `lit_at` looks there whether something is nearer to the sun. `Scene::casters` also finds what stands behind the eye. With `farther` there is a second such picture of 420 metres around a spot farther out, which is painted anew only every eighth time.
- **Lamps:** `Scene::lamps` has the 16 nearest in sight, or 48, from the models that glow and the lamps beside doors. The last ones fade out.
- **Water:** `watered` turns the way one looks back at the waves and asks the sky for its colour there.
- **Corners and glow** need the whole picture, so it is painted beside the page first (`After`): `corners.frag` counts for each dot how much around it is behind something, `blur.frag` spreads what shines, and `finish.frag` puts all of it on the page. What shines has less than 1 as its alpha there.
- **Seen from the eye:** all of this counts in metres from the eye and not from a town's middle, because the land, its pieces and the towns each have metres of their own.

CI compiles the shaders of every choice of extras, but no test paints them, because it has no WebGL. Whoever changes a shader looks at the walk in a browser, by day and by night. The debug screen says which ones are on, and why if none can be.

![Left without, right with an extra: shadows, darker corners, the light of lamps with a glow, and moving water](pictures/graphics-extras.png)

## When the walk is slow

Under the small map the debug screen has the last 60 frames, a bar for each (`src/scripts/walk/frames.ts`). It is the performance counter of Sinoi the Fisherman, with the same colours and limits, because Deovandski asked on 2026-12-31 to "add a performance counter (steal the one from sinoi) that shows fps over time".

- **How high a bar is** says how long its frame took. Green is up to 17 ms, which is 60 frames a second, yellow is up to 33 ms, and red is a hitch. Two thin lines mark 60 and 30 frames a second.
- **What a bar is made of** says where the time went: blue at the bottom is the engine's own steps, purple is its painting, and the rest is outside the engine, so the graphics card, the browser, or waiting for the screen. With WebGL 2 the purple part is only how long it takes to tell the graphics card what to paint.
- **The numbers** are the frame rate of those frames, the longest frame, and how many hitches there were since one travelled here. The loading of a place doesn't count, and neither does the time when the page is out of sight.

It writes one bar a frame into a picture of 60 by 16 dots, which takes less than a thousandth of a millisecond, and changes the numbers four times a second. `tools/frames-test.ts` holds it to the cases of Sinoi's own test.

![The counter under the small map, on a phone's screen](pictures/performance.png)

## When a picture looks wrong

The whole map (**M**) has a dot for every place the Atlas names in a town. `Town::visit` picks where one stands to look at it: before its door, as far back as the way is free, up to where all of it is in sight. A place that stands in the water is looked at from the nearest dry ground.

With the debug screen open, **P** swaps the painter and **C** paints the same picture with both and counts the pixels that differ. If both are wrong, look at the file the debug screen names. If one is, it's in `soft` or in the shaders. **G** puts the engine's own ground in place of the Atlas's picture on the map, so the two can be laid side by side.

## What it finds wrong

`town::check` looks at every raised town: does a house stand in the water or on a street, does a named house have a side for its door, and can one walk to everything? `inspect/src/findings.rs` adds what only shows when the towns are laid side by side: a road that one map has and the other doesn't, or that leads to a place without a map. Two things are left out, because the Atlas means them: a `lane` that only joins the road between two other towns, which those towns needn't name, and a land past the edge of the world map (`off_map`), which has no map of its own. `inspect pack` writes it all to `findings.json`, and the [Findings page](https://wanderer.husbandoutworld.com/findings/) shows it with a link to each spot in the walk and to its line in the Atlas. The website is built again whenever the maps change, so the list is never older than they are.

The world map draws cliffs with a broad brush, and nobody can walk on one. Where a house stands on a cliff, `Raising::level_yards` makes the rock around it level. If that doesn't reach the walkable ground, it lays a path and the house goes on the list.

## Trying it

```sh
cd engine
cargo test                                                                        # everything, in a few seconds
cargo run --release -p inspect -- check ../atlas                                  # raise and check all the towns
cargo run --release -p inspect -- picture ../atlas cocona-island town.png         # paint one, from its start
HOUR=22 cargo run --release -p inspect -- picture ../atlas sanbi night.png 40 -60 90   # from a spot, looking east, at night (DAYS=15 for one without a moon)
cd .. && npm run build && npm run preview                                         # the website
```
