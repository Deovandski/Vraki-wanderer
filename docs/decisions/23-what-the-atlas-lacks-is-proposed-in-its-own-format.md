# 23. What the Atlas lacks is proposed in its own format

**Decided by Deovandski, 2026-12-31**, on [issue 105](https://github.com/Deovandski/Vraki-wanderer/issues/105): "let use a modular system where the facts are stored on atlas and you raise the towns from those facts. Work with atlas to make the proposals." How that is done is Claude's choice.

## What was missing

The homes had their rooms in the engine's code ([decision 21](21-a-home-is-made-when-its-door-opens.md)). Whoever wanted another bed in Gandew had to change Rust, and the Atlas couldn't take any of it over.

## What was weighed

- **Waiting for the Atlas.** Then the homes would be shut again until it has rooms for them.
- **A list in words** of what the walk needs. That is what [PIPELINE.md](../PIPELINE.md) has, and somebody would still have to find a format for it.
- **The file itself,** as it would lie on the Atlas, read by the engine from the first day.

## What was chosen

The file itself. [`proposals/`](../../proposals/README.md) has the same folders as the Atlas. `inspect` takes the Atlas's own file when there is one and the proposal otherwise, so nothing in the engine changes on the day the Atlas has it, and the proposal is deleted.

`models/homes.json` is the first one. It has the rooms, what stands in them, their colours and who is at home. The engine keeps what is about building: where the stairs are, how the bedrooms lie beside them, and what there is room for.

## What would change it

- The Atlas takes the file with other words in it: `atlas::homes` learns them, or leaves those lines out and says so.
- The sounds of the walk move to the Atlas in the same way ([decision 19](19-what-one-hears.md)).
