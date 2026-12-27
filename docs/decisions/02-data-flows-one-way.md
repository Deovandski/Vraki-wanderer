# 2. Data flows one way: copied, checked, never run

**Decided by Deovandski, 2026-12-27:** "it would behave like HusbandOutWorld where there is a data pipeline that flows from one repo to another", "this 3D render does not get in the way of the pipeline, but more like it's just another way to see the world", and "whatever you need for the atlas to add, create issues on that repo".

## How

1. Once a day, at the same minute as his other repositories, a workflow clones the Atlas and copies the files it knows by name into `atlas/`.
2. It reads them with the engine's own reader. A file in a new format, a missing file or a town that can't be walked stops the copy or leaves the town out, and says which.
3. If something changed, one pull request is opened or updated. Deovandski merges it, and the website follows.

Nothing of the Atlas is ever run here: no scripts, no build. HusbandOutWorld follows the same rule.

## What follows

- `atlas/` is never edited by hand. A wrong fact is an issue in the Atlas.
- A broken Wanderer can't hold up the Atlas, HusbandOutWorld or the games: none of them reads anything from here.
- The copy says which commit of the Atlas it is, so the debug screen can point at the exact line.
