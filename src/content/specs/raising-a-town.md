---
title: Raising a town
order: 30
group: town
summary: How a list of streets and buildings becomes a whole town, the same one on every computer.
chart:
  title: What happens when a town opens
  steps:
    - { kind: store, icon: "📐", title: "The layout of a town", text: "a few KB", code: "atlas/drafts/layouts/" }
    - { icon: "🏞️", title: "The country around it", text: "from the world map" }
    - { icon: "🛤️", title: "Water, streets and named buildings" }
    - { icon: "🏘️", title: "Houses between the streets", text: "by the rules for that town" }
    - { icon: "🌳", title: "Trees, lamps and what one bumps into" }
    - { kind: end, icon: "🏰", title: "A town in metres" }
sheet:
  reads: "A layout, the scenery of the world map, `models/houses.json` and the shops"
  writes: "Nothing: the town is only in memory"
  checked: "`cargo test -p town`, and `inspect check`, which walks to every door of every town"
  code: ["engine/town/src/raise.rs", "engine/town/src/city.rs", "engine/town/src/dice.rs", "engine/town/src/hills.rs", "engine/town/src/check.rs"]
why:
  - { what: "Raised in the browser, and not stored", because: "Sanbi as a finished file came to 773 KB zipped, and its layout is about 4 KB. There is also no made file that has to keep up with the rules." }
  - { what: "Chance comes from a name", because: "With one run of dice for the whole town, moving one side street of Sanbi changed about two thirds of its houses. Now every house throws its own dice, by its own name." }
  - { what: "Everything has a source", because: "So that anybody who sees something wrong can find the line of the map that it comes from." }
  - { what: "Built level, and then lifted", because: "A town is built on flat ground, and a grid of heights lifts all of it at the end. So no house, person or door has to know about a hill." }
decisions: [3, 4, 10, 13, 24]
see: { page: "findings/", name: "What the engine finds wrong on the maps" }
---

The Atlas draws only the major roads of a city. The engine fills the blocks between them with houses, and the Atlas says how: in Sanbi they stand a little out of line and get lower away from the castle, and in Tolerideme they touch each other, all alike.

A house that nobody drew still has a name: its street, its side, its row and its number. That name decides its colour, its windows and its furniture. When its street moves, the house moves with it, and the rest of the city stays as it was.

Some buildings have a shape of their own, after the World Lore or after a model of the Atlas: Sanbi Castle, Forway’s palace, the Tastyleaf Tree and many more.
