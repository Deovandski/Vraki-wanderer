---
title: The Atlas’s models
order: 40
group: town
summary: How 3D models of buildings, furniture, people and lamps get into the town, near and far.
chart:
  title: How one model is shown
  steps:
    - { kind: store, icon: "🧊", title: "A model of the Atlas", text: "plain colours, no textures", code: "atlas/models/made/" }
    - { icon: "📦", title: "Packed for the website", text: "a town fetches only the ones it needs" }
    - { kind: decision, title: "How far away is it?", branches: [
        { label: "Near", steps: [{ title: "The whole model" }] },
        { label: "Farther", steps: [{ title: "Its light version" }] },
        { label: "Far", steps: [{ title: "A few blocks", text: "cut from the model itself" }] } ] }
    - { kind: end, icon: "🖼️", title: "Painted with the town" }
sheet:
  reads: "`models/made/` and `models/places/` of the Atlas"
  checked: "The daily copy refuses a model that needs more than plain colours"
  code: ["engine/atlas/src/models.rs", "engine/town/src/models.rs", "engine/look/src/blocks.rs", "engine/look/src/bodies.rs"]
why:
  - { what: "A model of the Atlas comes before anything this engine would build", because: "Deovandski, 2026-12-30: “we should allow 3D models or something of the sort for a better pipeline structure”." }
  - { what: "Far models are made from the near ones", because: "A new model then needs nothing by hand, and a street with hundreds of lamps still paints fast." }
  - { what: "Colours sit on the corners of a model", because: "A model has more colours than there is room for among the engine’s textures." }
decisions: [12]
---

The Atlas says where a thing stands, which way it looks and what one bumps into. The engine only reads that.

The rooms of Sanbi Castle and its three towers come from there too, with their walls, windows, doors and every piece of furniture. What the Atlas has no model of yet is drawn by this engine, in the size that the Atlas gives.

A person is a model with joints. The engine bends its hips, knees, shoulders and elbows, and the feet decide how high the body is, so nobody sinks into the street.
