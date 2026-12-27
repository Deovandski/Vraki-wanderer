# 4. Everything has a name, and chance comes from the name

**Decided by Claude, 2026-12-27.**

The Atlas draws a city's major roads only, on purpose: "all of them are the major roads. so it's actually much bigger city" (Deovandski, 2026-12-24). So this engine fills the blocks with houses by itself, and gives every house a look the Atlas doesn't describe. That needs chance, and chance can go wrong in one way: if a town throws one run of dice, adding one house in the Atlas changes the look of every house after it. In a test, moving one side street of Sanbi moved about two thirds of the houses in a drawing made that way.

## The rule

- Each thing throws its own dice, seeded by its full name: `cocona-island/house-12`.
- A house nobody drew is named by its street, its side, its row and its number. When its street moves, it moves along. The rest of the city stays.
- There is no other source of chance in the engine. The same files raise the same town, on every computer.

## What follows

- A name can be saved against: a bookmark, a hand-made building, a picture's waypoint.
- `engine/town` has a test that moves a street of Sanbi and counts what else changed.
