---
title: Walking, and riding a Big Winga
order: 70
group: walk
summary: How a visitor moves, bumps into things and flies, at the same speed on every computer.
chart:
  title: What a key press does
  steps:
    - { kind: start, icon: "⌨️", title: "A key, the mouse or a finger" }
    - { icon: "⏱️", title: "Steps of 1/120 of a second", text: "as many as the time that went by" }
    - { kind: decision, title: "Is there something in the way?", branches: [
        { label: "Yes", steps: [{ title: "Slide along it" }] },
        { label: "No", steps: [{ title: "Go there" }] } ] }
    - { icon: "🕙", title: "The clock moves on" }
    - { kind: end, icon: "🖼️", title: "The next picture" }
sheet:
  reads: "What one bumps into in the town, and how a Big Winga flies from the Atlas"
  keeps: "Whether the debug screen and the list of keys are shown, and how loud the sound is"
  checked: "`cargo test -p walk`, and a walk through a few towns with the finished engine"
  code: ["engine/walk/src/walker.rs", "engine/walk/src/flight.rs", "engine/walk/src/land.rs", "src/scripts/walk/controls.ts", "src/scripts/walk/layout.ts", "src/scripts/walk/keys.ts"]
why:
  - { what: "Small steps that are always the same", because: "A slow phone and a fast computer then walk the same way." }
  - { what: "The walker doesn’t know what a town is", because: "Deovandski, 2026-12-27: “setup the engine to allow actually going outside the city and travel by wagon, foot, etc”. The land between the towns came later, and the walker stayed as it was." }
  - { what: "No Big Winga in buildings", because: "Deovandski, 2026-12-30: “make sure to not allow big winga inside of buildings”." }
decisions: [7]
see: { page: "walk/", name: "The walk" }
---

Every walk begins in Sanbi, by the fountain, in front of the castle. The map in the corner leads to any other place in one press, and the roads lead there on foot.

The walker only asks three things of the ground: may one stand here, how high is it, and what is in the way?

How high a roof is comes from the same triangles that are painted. So a Big Winga can’t fly through anything that one can see, and it can land on any roof.

On a phone, the left thumb walks and the right one looks around.

A phone that is held upright has two pads for that under the picture. The picture takes all the room that is left, and the debug screen gets a strip over it.
