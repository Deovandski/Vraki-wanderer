---
title: The daily copy
order: 20
group: town
summary: How the newest maps get here every night, and what happens when one of them is broken.
chart:
  title: Every night at 3:39 AM in Chicago
  steps:
    - { kind: start, icon: "🌙", title: "Fetch Vraki Atlas" }
    - { icon: "🔍", title: "Read every file with the engine’s own reader", code: "inspect copy" }
    - { kind: decision, title: "Can the engine read them all?", branches: [
        { label: "Yes", steps: [{ title: "Copy them", code: "atlas/" }] },
        { label: "No", steps: [{ kind: warn, title: "Stop, and say which file", text: "the website stays as it was" }] } ] }
    - { kind: decision, title: "Did anything change?", branches: [
        { label: "Yes", steps: [{ title: "One pull request" }] },
        { label: "No", steps: [{ title: "Nothing to do" }] } ] }
    - { kind: end, icon: "✅", title: "Deovandski merges it, and the website follows" }
sheet:
  reads: "The files of Vraki Atlas that the engine knows by name"
  writes: "`atlas/`, with the commit that it came from, and one pull request"
  checked: "The engine’s own reader, then every check that a pull request gets"
  code: [".github/workflows/atlas.yml", "engine/inspect/src/copy.rs", "engine/atlas/", "docs/PIPELINE.md"]
why:
  - { what: "Data flows one way", because: "Deovandski, 2026-12-27: “this 3D render does not get in the way of the pipeline, but more like it's just another way to see the world”. A broken walk can’t hold up the Atlas or a game, because none of them reads anything from here." }
  - { what: "Nothing of the Atlas is ever run here", because: "Files are read, and scripts are left alone. So a change in one repository can’t do anything in another." }
  - { what: "Every repository copies at the same minute", because: "They all take the same version of the world." , guess: true }
decisions: [2]
---

The copy is never edited here. A wrong fact is changed in Vraki Atlas, and the next copy brings it.

What the engine doesn’t know in a file, it leaves out, and the pull request says so. A file that it can’t understand at all is refused by name, with its line.

`docs/PIPELINE.md` lists what is still only in this engine, so that it can move to the Atlas.
