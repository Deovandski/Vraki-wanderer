---
title: Sound
order: 95
group: walk
summary: How the walk knows what one hears, from which side and how loud.
chart:
  title: From a step to your ears
  steps:
    - { kind: start, icon: "👂", title: "The page asks the engine what one hears", text: "about 14 times a second" }
    - { icon: "📍", title: "The engine looks at what is near", text: "feet, wagons, Wingas, water, fires, doors" }
    - { icon: "🌧️", title: "The hour and the weather change it", text: "crickets at night, no birds in the rain" }
    - { icon: "📏", title: "Farther away is quieter and duller" }
    - { icon: "📥", title: "The page fetches a sound when it is first heard" }
    - { kind: end, icon: "🔊", title: "It comes from its side" }
sheet:
  reads: "`sounds/sounds.json`, until Vraki Atlas has a library of sounds"
  keeps: "Whether the sound is on, and how loud"
  checked: "Tests that walk over each ground, stand at the fountain, and wait for night and rain"
  code: ["engine/hear/src/lib.rs", "engine/hear/src/around.rs", "engine/hear/src/behind.rs", "engine/hear/src/calls.rs", "engine/town/src/covers.rs", "engine/hear/src/moving.rs", "engine/hear/src/places.rs", "engine/inspect/src/hearing.rs", "src/scripts/walk/sound.ts", "tools/sounds.ts"]
why:
  - { what: "Footsteps, Wingas, eguas and water", because: "Deovandski asked for them on 2026-12-31, with “Brazilian Amazon birds chirps like Bentivi”." }
  - { what: "Only sounds that are free to use, also commercially", because: "Deovandski, 2026-12-31: “ensure I can get free commercial license. If we need to display license it's okay for me.”" }
  - { what: "Most of them are made in code", because: "Many bird recordings may not be used commercially. Water, rain and fire sound wrong when code makes them, so those are recordings." }
decisions: [4, 19]
see: { page: "sounds/", name: "Every sound, with its author" }
---

A browser plays nothing before somebody presses something. The press on “Walk” is enough.

Steps go by the ground: stone, earth, grass, sand, snow, boards or shallow water. They follow one's own pace, and hooves follow the speed of their wagon.

A building between you and a sound makes it quieter and duller. It becomes clear again as you come around the corner.

Birds that nobody sees call from the trees by day, and crickets chirp at night. Birds and Wingas take turns, so there is quiet between two calls. Inside a house the street is quieter, and louder again while the door is open.

The key L turns the sound off, and the menu has the volume.
