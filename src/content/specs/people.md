---
title: People and their profiles
order: 90
group: walk
summary: How the streets fill with people whom nobody stores, and how one meets the people of the novels.
chart:
  title: Who is in the street right now
  steps:
    - { kind: start, icon: "🕙", title: "The town and the time" }
    - { icon: "🏷️", title: "Everybody has a name", text: "their street and a number" }
    - { icon: "📍", title: "The name and the time say where they are" }
    - { icon: "👗", title: "The Atlas says who lives here", text: "their race, their clothes, their guards" }
    - { kind: decision, title: "Is it somebody from the World Lore?", branches: [
        { label: "Yes", steps: [{ title: "Their name, and a profile to open" }] },
        { label: "No", steps: [{ title: "Somebody in the crowd" }] } ] }
sheet:
  reads: "`models/made/folk.json`, `models/made/roster.json` and `people/profiles/` of the Atlas"
  checked: "Tests that meet people at their hours, one that follows everybody in a street, and one that keeps what isn’t published out"
  code: ["engine/town/src/people.rs", "engine/town/src/routes.rs", "engine/town/src/watched.rs", "engine/town/src/folk.rs", "engine/town/src/guards.rs", "engine/town/src/named.rs", "engine/inspect/src/unread.rs", "src/scripts/walk/profiles.ts"]
why:
  - { what: "Names, and a profile on a click", because: "Deovandski, 2026-12-30: “Allow the player to see those names and click to interact to see their profile.”" }
  - { what: "Nobody is stored", because: "The same second always finds the same people in the same places, and an empty street costs nothing." }
  - { what: "Spoilers are closed at first", because: "What happens in the novels stays shut until somebody opens it." }
---

Few people are out at night. Guards walk in groups, and each place has its own: the cities without guards of their own have those of Forway.

Each street has lines for people and for wagons, around its lamps and walls. So nobody jumps where the street bends, and nobody disappears while you look at them. In the evening, people go home once you look away.

The people of the World Lore stand where the Atlas has them, at the hours that it gives. The king of Sanbi is in his office by day and in his living room in the evening.

The profiles are the words of HusbandOutWorld, in every language that it has. What isn’t published yet is left out before the files come here.
