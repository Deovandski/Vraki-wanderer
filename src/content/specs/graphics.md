---
title: How fine the picture is
order: 55
group: walk
summary: How every device gets a picture that it can paint in time, and what a visitor can change.
chart:
  title: Who picks the level
  steps:
    - { kind: start, icon: "📱", title: "Somebody presses Walk" }
    - { icon: "🔎", title: "A first guess", text: "by the graphics card, the memory and the processor", code: "src/scripts/walk/levels.ts" }
    - { icon: "⏱️", title: "The walk times its own pictures", code: "src/scripts/walk/watch.ts" }
    - { kind: decision, title: "Do they come in time?", branches: [
        { label: "Too late", steps: [{ title: "A level lower" }] },
        { label: "With time to spare", steps: [{ title: "A level higher" }] } ] }
    - { kind: end, icon: "🎚️", title: "Low, medium, high or Ultra", text: "unless somebody chose" }
sheet:
  reads: "What the browser tells about the device, and how long each picture takes"
  keeps: "What the visitor chose, and the level that was found, in the browser"
  checked: "`tools/graphics-test.ts` walks on pretended devices, from an old phone to a fast computer"
  code: ["src/scripts/walk/levels.ts", "src/scripts/walk/watch.ts", "src/scripts/walk/graphics.ts", "src/components/WalkGraphics.astro", "engine/look/src/quality.rs", "engine/look/src/extras.rs", "engine/web/src/extras.rs", "engine/land/src/distant.rs"]
why:
  - { what: "Settings, and a level that is found", because: "Deovandski, 2027-01-01: “propose a cluster of settings that allows the user to change, such as drawing distance, resolution, etc. And develop an auto-detection algorithm that has a low, medium, high range.”" }
  - { what: "The walk measures itself", because: "A browser tells little about its device, and some tell nothing. How long a picture takes is always true." }
  - { what: "The same pixel art on every level", because: "It is the look, not a way to save work. Whoever wants a sharper picture can choose it." }
  - { what: "Everybody gets all five extras", because: "Deovandski, 2027-01-01: “if there's additional shaders or something else that can improve the graphics, also offer that too”, and then, asked which of them everyone should see: “All five”." }
  - { what: "Ultra, for strong graphics cards", because: "Deovandski, 2027-01-01: “I think we can crank up graphs more. […] Maybe add a Ultra option and more rendering distance etc?”" }
decisions: [27, 28, 30]
see: { page: "walk/", name: "The walk, with Graphics in its menu" }
---

A level sets four things: how far one sees, how far away one sees people and animals, how soon things far away become simpler, and how smooth the ground is there.

A single slow picture changes nothing. The walk goes a level down only when most pictures of some seconds come too late.

It never tries a level again that was too slow, so it doesn’t go up and down all the time. On the next visit it begins with what it found.

The debug screen says which level it is and why.

Five extras make the picture finer on any level: shadows, darker corners, moving water, lamps that light the street, and a glow. They need a graphics card.

Everybody has all five. A device that is too slow for them first loses the shadows and the light of the lamps, then it sees less far, and at last it has none. Whoever picks their own extras keeps them.

Ultra is the highest level. It shows mountains ten kilometres away, in wide and simple pieces of land, and finer shadows. The walk only tries it by itself on a computer with a strong graphics card, and goes back to high when the pictures come clearly slower.
