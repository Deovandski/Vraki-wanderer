# 29. Each range has its own shape

**Decided by Deovandski, 2027-01-01.** About the slopes of the Fuhrair Mountains: "maybe we need to make the mountains a bit more hilly/steepy as right now it seems almost too perfect hilly from the top to the bottom on both sides... I would expect this kind of behavior of the nari mountains rather than where I am looking, even more so at Fuhrair". And about Old Fuhrair: "I found one spot where desert into brow then snow are in the same level". How it is made is Claude's choice.

## What was wrong

- All hills between the Atlas's heights were the same soft waves ([decision 25](25-the-heights-are-the-atlass.md)), only higher in a range. They lay across a slope as they lay on a meadow, so a mountain was a round hill with bumps.
- A town's ground is level and goes on for 260 metres around the picture that the Atlas has of it. Then the land stayed level for 350 metres more. Old Fuhrair lay on a table three and a half kilometres wide, with the desert, the brown mountain and the snow all at 500 metres.
- What is steeper than 1.3 metres in one is bare rock, and that is brown, in the snow too.

## What was weighed

- **Higher or more of the same waves.** Then a mountain has more bumps, and still no ridge.
- **Letting rain run over the whole map** and wear it down, as programs for such land do. It takes minutes, and a piece of the land could no longer be made from its place alone ([decision 16](16-the-land-between-the-towns.md)).
- **Gullies that go by the slope.** Which way the ground falls is known at every spot, so a pattern of stripes can run down it.

## What was chosen

The last one.

- `land/src/crags.rs` has three sizes of gullies, 250, 118 and 56 metres apart. Each runs down the slope that the larger ones have made, so they branch. A ridge between two of them is sharp, and the bottom of a gully is round. On level ground there are none.
- How rugged a zone is, from 0 to 1, is a fact about Vraki, so the Atlas says it: `rugged`, beside `metres` in the `relief` of `elevation.json`, since its pull request 164 (2027-01-01). It is 1 for both zones of the Fuhrair Mountains, 0.2 for the Nari Mountains, and 0 for every other one, which looks as before. In between, both kinds of hills are mixed by that share.
- The same pull request of the Atlas made its grid steep there, with spurs and ravines, and closed the gap in the snow. Every spot that the Atlas has a height for keeps that height, and the walk adds only what is smaller. The ridges and gullies are as high as the Atlas's `relief` of the zone.
- The ground of a city on the side of a mountain ends 60 metres behind what is built there, and the land follows the mountain from there on. Those are Fuhrair, Old Fuhrair and Blood: the ones that were more than 50 metres higher or lower than the land at their edge. A city with a lake or a cliff of its own isn't one of them, and neither is a village.
- Snow holds on slopes of up to 2 metres in one, so no brown rock shows in it.

![Three spots before and after: the crest of the Fuhrair Mountains, the slope west of Old Fuhrair, and the Nari Mountains, which stay round](../pictures/ridges.png)

A piece of Fuhrair takes about a millisecond to raise, and one elsewhere a third of that.

## What would change it

- The Atlas changes how rugged a zone is. Nothing has to change here for that.
- Houses on slopes. Then a town on a mountain needs no level ground at all.
