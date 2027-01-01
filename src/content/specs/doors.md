---
title: Doors and rooms
order: 80
group: walk
summary: How one opens a door by hand, sees the room behind it and walks in.
chart:
  title: At a door
  steps:
    - { kind: start, icon: "🚪", title: "Somebody stands near a door" }
    - { icon: "✋", title: "They open it", text: "with a key, a click or a tap" }
    - { icon: "👀", title: "The street and the room are painted together", text: "each in its own light" }
    - { icon: "🚶", title: "They walk through the gap" }
    - { kind: end, icon: "🔒", title: "It shuts once nobody is near" }
sheet:
  reads: "Which houses the Atlas names, how many floors each house has, and the inside views of the great buildings"
  checked: "Tests open every door, walk to the counter and out again, and climb every flight of stairs"
  code: ["engine/town/src/doors.rs", "engine/town/src/rooms.rs", "engine/town/src/homes.rs", "proposals/models/homes.json", "engine/town/src/insides.rs", "engine/look/src/doors.rs", "engine/look/src/doorways.rs", "engine/town/tests/doors.rs", "engine/town/tests/rooms.rs"]
why:
  - { what: "Doors before the open land", because: "Deovandski asked on 2026-12-30 how to “allow people to travel between places and go open doors and stuff like that”, and said yes to doors first." }
  - { what: "A real hole in the wall", because: "The room already lies where its house stands, and is as large. So one can see in, and there is no jump from the street into the room." }
  - { what: "Upper floors lie beside the town", because: "The engine has one ground at every spot, and that keeps both painters fast. Stairs lead there, and nobody sees the jump." }
decisions: [11, 12, 15, 21, 23]
see: { page: "walk/", name: "The walk" }
---

Every house that the Atlas names has a room. What stands in it goes by the kind of the place: a hearth and tables in an inn, beds in a hostel, benches in a workshop.

Every other house is somebody’s home, and opens too. A city has thousands of homes, so the engine makes the rooms of one when somebody opens its door. That takes about two milliseconds, and the same house always has the same rooms. The kitchen is downstairs, and one climbs real stairs to the bedrooms.

What stands in a home is a list of facts for each town or kingdom, in the format of the Atlas. The engine builds from that list, so new furniture needs no new code.

While a door is shut, it is a wall, and only one side is painted. That costs nothing extra. While it is open, both sides are painted, the street in daylight and the room in the light of its lamps. Rain and snow stay outside.

The castles, the palace and the embassies are larger inside than a hole in a wall can show. Whoever opens one of their front doors stands behind it at once.

Before every near door there is an icon that says whether one can go in: an open door with an arrow, or the same one with a red X.
