# Proposals for Vraki Atlas

Everything factual about Vraki belongs on [Vraki Atlas](https://github.com/Deovandski/vraki-atlas). What the walk needs and the Atlas doesn't have yet is proposed here, in a file with the name, the folder and the format that it would have there. The engine reads the Atlas's own file as soon as the daily copy brings one, and the one here until then. So a proposal is never a second home for a fact: once the Atlas has it, the file here goes.

The Atlas's maintainers decide what they take over, and change it as they like. A line with a word that the engine doesn't know is left out, and the daily copy says which.

| File | What it says |
|---|---|
| [`models/homes.json`](models/homes.json) | What is inside of a house that has no name. Asked for by Deovandski, 2026-12-31, on [issue 105](https://github.com/Deovandski/Vraki-wanderer/issues/105): "let use a modular system where the facts are stored on atlas and you raise the towns from those facts" |
| [`elevation/rugged.json`](elevation/rugged.json) | How rugged each zone of the land is. Asked for by Deovandski, 2027-01-01: "maybe we need to make the mountains a bit more hilly/steepy", and round slopes are what he expects "of the nari mountains" ([decision 29](../docs/decisions/29-each-range-has-its-own-shape.md)) |

## `elevation/rugged.json`, format 1

**`relief`** is the list of that name in the Atlas's `elevation/made/elevation.json`, with one more number in a line: `rugged`, from 0 to 1. At 0 the hills of the zone are round, and at 1 they are sharp ridges, steep faces and gullies. It changes their shape and not how high they are, which `metres` says. A zone without the number is round. This is the one proposal that is a part of a file and not a file of its own: the engine reads the number in `elevation.json` as soon as any zone there has it.

## `models/homes.json`, format 1

**`woods`** and **`cloths`** are lists of `rrggbb`. Every household has one of each, for all of its furniture.

**`plans`** say which room is on which floor. The one with the town as its `place` comes first, then one with a `kingdom` that the town is in (those of `houses.json`), then one with neither.

| Word | |
|---|---|
| `walls` | `white` or `cream` |
| `only` | The room of a house with one floor |
| `ground` | The one behind the door of any other house |
| `over` | Each of the one or two rooms on the floors above it |
| `top` | The highest floor, from three floors on |

**`rooms`** have an `id` and their `things`, the most important first: what finds no room is left out.

| Word of a thing | |
|---|---|
| `kind`, `size`, `colour` | A word of the rooms in `models/places/`. Metres: along the wall, away from it, and up. `wood`, `cloth` or `rrggbb` |
| `one_of` | Several of those, and chance picks one |
| `at` | The walls it may stand at, the best first: `back` is across from the front door, `front` beside it, `inner` where the stairs are, `outer` across from them. Or `middle` |
| `each` | `true`: one at each of these walls |
| `along` | From where to where along the wall it looks for room, 0 to 1: from the outer wall to the inner one, or from the front to the back. `any` begins anywhere |
| `chance`, `times` | How often it is there at all, 0 to 1, and how many there are |
| `from_area`, `from_wide` | Only on a floor of so many square metres, or in a room this wide |
| `unless` | Only without a thing of this kind in the room |
| `room`, `with` | How much room it needs with all that belongs to it, and what that is: each `off` its middle, to the right and to the back, and which way it `faces` |
| `person`, `before` | `true`: somebody who is at home, before a thing of this kind or in the middle |

`say`, `basis` and `source` are for people, as everywhere on the Atlas.

A home of another kingdom needs a plan with that kingdom, and rooms of its own where it differs. Nothing in the engine changes for that.
