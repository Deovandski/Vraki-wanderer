---
title: One scene, two painters
order: 50
group: walk
summary: How a town gets onto the screen, on a graphics card or without one.
chart:
  title: From a town to a picture
  steps:
    - { kind: start, icon: "🏘️", title: "A town" }
    - { icon: "🔺", title: "Triangles, textures and light", text: "only the squares near the camera", code: "engine/look/" }
    - { kind: decision, title: "Does the browser have WebGL 2?", branches: [
        { label: "Yes", steps: [{ title: "The graphics card paints", code: "engine/web/" }] },
        { label: "No", steps: [{ title: "The processor paints", code: "engine/soft/" }] } ] }
    - { icon: "🖼️", title: "A picture, 200 lines high" }
    - { kind: end, icon: "🖥️", title: "Enlarged with hard pixels" }
sheet:
  reads: "The town, the time and the weather"
  checked: "The processor’s painter runs in every check, and paints the pictures for a pull request"
  code: ["engine/look/src/scene.rs", "engine/look/src/mesh.rs", "engine/look/src/sizes.rs", "engine/web/src/gl.rs", "engine/web/src/shaders/", "engine/soft/src/lib.rs"]
why:
  - { what: "Two painters", because: "The second one needs no graphics card. It paints pictures where the checks run, and nobody with an old browser meets a black page." }
  - { what: "One key swaps them", because: "If only one of them paints something wrong, the fault is in that painter. If both do, it is in the town." }
  - { what: "A small picture with hard pixels", because: "It is the pixel art look that Deovandski chose, and it is small enough for the processor to keep up." }
decisions: [1, 5]
see: { page: "#pictures", name: "Pictures that the engine painted itself" }
---

A town is cut into squares of 64 metres. The engine builds the triangles of a square when somebody comes near and forgets them later.

The ground has no triangles for its pattern. Both painters work out for each dot of the picture which stone, plank or blade of grass lies there. So that rule is written twice, once in Rust and once for the graphics card, and the two have to give the same picture.

Far away, one dot of the picture covers many tiles of a roof or stones of a street. It gets the mean of them all. With only one of them it would flicker when somebody turns around.

With the debug screen open, C paints the same view with both and counts the dots that differ.
