# 30. Ultra shows the mountains ten kilometres away

**Decided by Deovandski, 2027-01-01,** in the large: "I think we can crank up graphs more. My machine specs I am still at 120 fps at 17ms... Maybe add a Ultra option and more rendering distance etc?" His graphics card is an RTX 4080 SUPER, and on high the engine needed about a millisecond of each picture. What Ultra has, and who gets it, is Claude's choice.

## What it has

| | High | Ultra |
|---|---|---|
| Drawing distance | 1890 m | 10,080 m |
| People and animals | 240 m | 400 m |
| Detail of things far away | twice as far | four times as far |
| Smoothing of what is far away | 8 spots a dot | 16 |
| Shadows | up to 115 m before the eye, 2048 dots wide | the same 4096 dots wide, and coarser ones up to 740 m |
| Lamps that light the street | the 16 nearest within 90 m | the 48 nearest within 260 m |
| Resolution | 200 lines | 200 lines |

Each of them is also in the lists of the Graphics window, for whoever wants only some. The shadows and lamps are a sixth extra, "farther", because [decision 28](28-finer-pictures-are-extras.md) keeps how something is painted apart from how much there is. Low, medium and high are as they were, to the dot.

## Far land is coarse

In 200 lines a dot is 6 metres wide at 1500 metres, and 35 at 8 kilometres. A tree or a person is less than that, and a mountain of 500 metres is not. So farther out than 2520 metres the land comes in wide tiles (`engine/land/src/distant.rs`):

- **Tiles of 1024 metres** up to 5 kilometres, and **of 4096 metres** beyond. Each has as many corners as a piece of 256 metres, and 64 by 64 kinds of ground.
- **No trees, roads or rivers** in them. Their heights and colours are the same Atlas's.
- **A tile leaves out the parts** that are there in a finer way, a bit for each of its 16 parts. So nothing lies twice, and there is no hole while the finer ones are still on their way.
- **Houses** are raised from 3780 metres on, and only those of the nearest other town.

## Who gets it by itself

Only a computer whose graphics card has a lot to spare: GeForce RTX from 3060 and 4050, Radeon RX from 6700, Arc A750, A770 and B570 on, Apple's M Pro, Max and Ultra, and every M from the third. It also needs 8 GB of memory and 8 processor cores, where the browser tells. No phone has such a name, and an iPad only says "Apple GPU". A browser that only names a similar card, as Firefox does, never gets there by itself, and its visitor can still choose Ultra.

Such a device begins on high. The watch tries Ultra when the engine needs less than 4 milliseconds of a picture. It goes back to high when the pictures take a third longer than the best ones of the visit did, even if they still come 60 times a second. At 110 a second and more it stays.

## The hitches

To raise land was the slowest thing in a picture, and not to paint it. A piece with rivers or many roads took up to 10 milliseconds in one picture on the computer that measured, and a screen of 120 pictures a second has 8 for everything.

- **A piece is raised in strips,** 22 of them, and the walk does as many as fit in 2 milliseconds. Whatever comes onto the graphics card has 3 (`engine/web/src/clock.rs`). One strip always happens, so a slow device gets everything too, only later.
- **Arriving in Sanbi on high,** 12 of the first 300 pictures took longer than 8 milliseconds, and 44 before. In a flight over Forway the longest time for the land was 5 milliseconds, and 10 before.

That helps every level. What is left is the moment when a whole city comes into the walk: for Forway some 20 to 30 milliseconds, once.

## What it costs

Measured over Sanbi, against high: 30 MB more of triangles and 110 MB more of shadows on the graphics card, 15 MB more memory, and 1.5 to 2 times as long for the processor. Nothing more is downloaded than the engine itself, which is 16 KB larger for everybody, and a neighbour town some minutes earlier.

Nobody has measured it on a real graphics card yet. The card of these measurements was a processor that stood in for one.

## What was weighed

- **Pieces up to ten kilometres.** That are 5,000 of them, and their trees would be smaller than a dot.
- **One picture of the far mountains,** painted around the sky. It would be wrong as soon as one flies.
- **More lines.** The Atlas's pixel art is the look. Whoever wants more can have them on every level.
- **Mountains that throw shadows.** The sun's picture would have to hold kilometres, and its dots would be as wide as houses.

## What would change it

- Real numbers of real graphics cards: then the names in `STRONG` and the limits in `watch.ts` follow.
