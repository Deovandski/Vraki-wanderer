# 7. The walk starts in Sanbi, at the scale Deovandski settled

**Decided by Deovandski, 2026-12-27:** "sanbi city right outside the castle door will always by the starting point by default." After a first look he chose the spot himself, with a picture: the fountain in front, and the castle behind it. Earlier that day he said yes to Sanbi at about 26.9 metres a unit.

## The start

An address that names no place, or only `#sanbi`, begins on the square in front of the castle, 21 metres on the other side of Sanbi's Fountain, looking at it. So one sees the water, and behind it the wall, the gate, the house, the chimney and the towers. His picture was taken at the old scale, where the same spot of the layout lay close to the castle; at the new one it is 218 metres away, so the engine keeps the view and not the numbers. An address with another place or a spot in it still opens that.

The castle follows the Atlas's plan of its grounds: the oval wall, the one red gate in the north, the long white house with its chimney at the east end, the three striped towers in a row to the south, the paths between them, and flowers along the wall. The plan has no scale, so its size in metres (122 by 75, wall to wall) is a rule of this engine. The plan says that "only the guards outside open" the gate. There are no guards yet, so it stands open, and one can walk through the grounds.

## The scale

The Atlas still says 2.6 metres a unit, and [its issue 92](https://github.com/Deovandski/vraki-atlas/issues/92) asks for the change. Until it's made, `RULINGS` in `engine/town/src/plan.rs` puts his number in place of that one. It counts only while the Atlas says exactly 2.6, so it switches itself off when the Atlas changes, and the debug screen says whose number is in use. `atlas/` itself is still never edited.

A ruling goes in that list only with Deovandski's words and an open issue in the Atlas.

## What it costs

Every visitor loads Sanbi first, so it has to be quick. At the new scale it is 3.7 km long, with about 6,800 houses. It first took 1.5 seconds to raise here, and a throwaway test before that used about 200 MB. A country is now read block by block, and a large city's cells grow to at most 2 metres. In the same WebAssembly the website uses, Sanbi is on the screen in about a quarter of a second, with 39 MB. `npm run engine:test` prints both numbers on every run.
