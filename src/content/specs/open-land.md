---
title: The land between the towns
order: 75
group: walk
summary: How one walks or rides out of a town and into the next one, with no loading in between.
chart:
  title: On the way to the next town
  steps:
    - { kind: start, icon: "🚶", title: "Somebody leaves a town" }
    - { icon: "⛰️", title: "The land comes piece by piece", text: "one more in every picture" }
    - { icon: "🏘️", title: "The next town is raised in the haze", text: "a little in every picture" }
    - { icon: "🧭", title: "Halfway there, metres are counted from it" }
    - { kind: end, icon: "🏰", title: "They walk in through its gate" }
sheet:
  reads: "The scenery, the heights and the roads of the world map"
  writes: "`land.json`, where each town lies and ends, at every build"
  checked: "A test over the whole map: no step between two pieces, all water level, a way out of every gate, every road open from end to end and none of them steep, every ride on a road or on water, and nobody who jumps"
  code: ["engine/land/src/", "engine/walk/src/open.rs", "engine/look/src/vista.rs", "engine/web/src/rides.rs", "engine/web/src/trip.rs", "engine/web/src/company.rs", "engine/inspect/src/out.rs"]
why:
  - { what: "An open world", because: "Deovandski, 2026-12-30: “make this truly open world and we allow people to travel between places”." }
  - { what: "Made piece by piece, and not stored", because: "One large file of the land would be tens of megabytes. A piece takes about a thousandth of a second, so it can be made when somebody comes near and forgotten afterwards." }
  - { what: "Much smaller than in the novels", because: "Deovandski chose the scale of Sanbi’s streets for the land. From Forway to Sanbi it is two hours on foot. The clock still counts the days of the Atlas." }
decisions: [6, 7, 16, 17, 18, 20, 22, 25, 26]
see: { page: "walk/#fork-point", name: "Fork-point, with a road out of town" }
---

A piece of land is 256 metres wide. Its place on the map alone decides how it looks, so the same hill is there on every visit.

How high the land is comes from the Atlas, with its lakes and its cliffs. The walk has it a tenth as high, so a mountain of 6 kilometres is 600 metres here. Hills too small for the Atlas are this engine’s own.

The city of Waterfall lies on two heights, as on the Atlas: its upper half stands on top of a cliff of 215 metres, and its rivers fall down in the middle of the city.

The Atlas says which places a road joins, and not where it runs. So the build looks for the easiest way over the Atlas’s own ground, around lakes and mountains, and puts a bridge where a road still comes to water. At each circle of the world map stand a signpost and a campfire.

A Shared Wagon waits before the gates and at the circles, and a Shared Boat lies at the docks. One picks a place, and the ride goes there by itself over roads and water. The roads, the days and the fares are the Atlas’s. A seat costs pearls, and you walk as Deovandski, whose purse never gets empty.

On the way from one town to the next, the small map gets larger and shows the whole trip, with a chevron where you are. You can zoom in and out.

Traders are on the way with their wagons and boats, and guards patrol the roads. The walk throws the same dice as the Atlas, so they are the same traders on the same days as on its map.

Some boats of the Atlas go where its map shows dry ground. The walk has a river there.

How far one sees depends on the painter: three times as far with a graphics card as without one.

Gandew and Sundeath lie in their mountains. Gandew’s three steps are open to the sky, so a Big Winga can fly out over their edges and land on them again, and whoever comes to its foot goes in by the gate. Before Sundeath’s door lies a desert, and from there one walks or flies on over the land, or over the mountain itself.
