# 16. The land between the towns is raised piece by piece

**Decided by Deovandski, 2026-12-31.** He asked on 2026-12-30 "to make this truly open world and we allow people to travel between places", and said "Yes on all of them" to four choices: the land is as large as Sanbi's streets, doors come first, every circle on a road costs a day, and named houses open before homes. After trying a test page on his phone he added: "We can definitely do 3x distance view." How the land is made is Claude's choice.

## How large it is

One pixel of the world map is 26.9 metres, what he settled for Sanbi ([decision 7](07-the-walk-starts-in-sanbi.md)), and not the 1,500 of the Atlas. From Forway to Sanbi it is 2 hours on foot instead of 111. The days on the clock stay the Atlas's: each circle that one comes by on the road is a day, and half a day on a Big Winga.

Towns keep their own size. So a few large ones don't fit where the map has them, and 12 of 125 move, the farthest 1.7 km: `land::Seat`.

## What was weighed

- **One large file of the land,** made beforehand. Simple to paint, but tens of megabytes, and the walk would have facts of its own beside the Atlas's.
- **A loading stop at the edge of every town.** Little work, and no open world.
- **Pieces, made from their place on the map alone.** Any piece can be made at any time in about a millisecond, and forgotten again.

## What was chosen

Pieces of 256 metres. `engine/land` makes one from the Atlas's scenery, its heights and its roads. As one goes on, one more piece is raised in every frame until all are there that one can see: 1,260 metres with a graphics card, or what the level of the graphics says ([decision 27](27-three-levels-and-a-watch.md)). Without one it is 420 as before, because the processor of a phone has no time for more.

- **A town ends in the land without a seam.** The land around it goes by what lies at the edge of its ground and turns into the map's own farther out. It is level there, and the hills begin behind that. A town with water near lies as high as that.
- **The next town is raised before one is there,** a little in every frame, and stands in the haze. The largest city takes about a second of work, and no frame has that. Halfway to it the metres begin to be counted from its middle. Nothing on the screen moves.
- **Roads go from gate to gate,** over the Atlas's circles.
- **Gandew and Sundeath** have a mountain of the land around them. Whoever comes to the foot of Gandew's goes in by the gate. Its steps are open to the sky, so one flies out of them and back in ([decision 10](10-gandew-is-three-rings.md)). Sundeath lies inside, and the desert before its door goes on into the land ([decision 13](13-sundeath-lies-under-its-mountain.md)).
- **Boats** aren't there yet. Islands can be reached on a Big Winga or by the map.

## What is this engine's own

- **The shape of the hills.** Mountains are a tenth as high as on the Atlas: 6 km are 600 metres. Since 2026-12-31 the Atlas has a height every 15 km, and the hills are only what is smaller ([decision 25](25-the-heights-are-the-atlass.md)).
- How a road runs between two circles ([decision 17](17-what-stands-on-the-road.md)), what it is made of out there and how wide it is.
- Which spot has a tree. How many there are is the Atlas's.
- How the few towns move apart.

## What would change it

- The Atlas gets the course of its roads, or its bridges and fords. Then those take the place of what is made up here.
- The boats sail, or a wagon drives: that is the next stage.
