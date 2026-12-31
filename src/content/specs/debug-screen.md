---
title: The debug screen and the findings
order: 100
group: out
summary: How anybody can find the line of the map behind the house they look at.
chart:
  title: From something odd to the line behind it
  steps:
    - { kind: start, icon: "🤨", title: "Something looks wrong" }
    - { icon: "🎯", title: "Look at it", text: "with the debug screen open" }
    - { icon: "📄", title: "The screen names its source", text: "the file, the line and the version" }
    - { kind: decision, title: "Where is the mistake?", branches: [
        { label: "In the map", steps: [{ title: "Report it to Vraki Atlas" }] },
        { label: "In the engine", steps: [{ title: "Report it here" }] } ] }
    - { kind: end, icon: "🔧", title: "It gets fixed at its source" }
sheet:
  reads: "The source that everything in a town carries with it"
  writes: "`findings.json`, the list for the Findings page, at every build"
  checked: "`tools/engine-test.ts` reads the debug screen of the finished engine"
  code: ["engine/web/src/debug.rs", "engine/look/src/pick.rs", "engine/inspect/src/findings.rs", "src/scripts/walk/debug.ts", "src/scripts/walk/frames.ts", "src/scripts/walk/issue.ts", "src/pages/findings.astro"]
why:
  - { what: "A debug screen for everybody", because: "Deovandski, 2026-12-27: “We're going to have something like the debug screen of Minecraft as well.” It is on from the start, as he asked." }
  - { what: "The engine looks for mistakes by itself", because: "To raise a town, it has to understand every line of the map. What it stumbles over is worth knowing for whoever draws the maps." }
  - { what: "A report is filled in, and never sent by itself", because: "The visitor sees what it says and sends it on GitHub, or doesn’t." }
see: { page: "findings/", name: "The findings of this build" }
---

The engine sends a ray through the middle of the view and takes the first thing that it meets. Everything knows where it came from: a line of a map, or a rule of this engine. The screen says which of the two it is.

A report takes the whole screen along: where one stood, on which floor and how high, which way one looked, and what the engine was doing.

Under the small map are the last 60 pictures, a bar for each: how long it took, and how much of that the engine needed. It is the performance counter of Sinoi the Fisherman.

The Findings page lists what is odd on the maps: a house in the water, a road that only one of two maps has, a place that nobody can walk to. It is made again at every build, so it is never older than the maps.
