---
title: Sky, weather and seasons
order: 60
group: walk
summary: Why it rains here on the day that it rains in every other game of Vraki.
chart:
  title: What the sky looks like right now
  steps:
    - { kind: start, icon: "🕙", title: "A day, an hour and a town" }
    - { icon: "🌙", title: "Where the sun and the moon stand" }
    - { icon: "🌧️", title: "The weather of that day", text: "from the date alone" }
    - { icon: "🍂", title: "The season, and the snow of the last five days" }
    - { icon: "💡", title: "The colours of light, haze and lamps" }
    - { kind: end, icon: "🖼️", title: "Both painters use them" }
sheet:
  reads: "`daylight/`, `weather/` and `seasons/` of the Atlas"
  checked: "The Atlas’s worked examples: 400 for the weather and the wind, and 180 for the seasons"
  code: ["engine/atlas/src/daylight.rs", "engine/atlas/src/weather.rs", "engine/atlas/src/seasons.rs", "engine/look/src/light.rs", "engine/look/src/air.rs"]
why:
  - { what: "The date decides the weather", because: "Deovandski, 2026-12-26: “That way the weather is going to be the same for all games on all those days”." }
  - { what: "The steps are written again in Rust", because: "Storing the weather is what the Atlas avoids, and running the Atlas’s own code here would go against the one way that data flows. The examples prove that both give the same." }
  - { what: "Nights are green", because: "Deovandski, 2026-12-27: “the night color of the sky is not matching the actual moon color in the story”. The moon of Vraki is green." }
  - { what: "There is no lightning", because: "Flashes can harm people with photosensitive epilepsy." }
decisions: [8, 9, 14]
see: { page: "walk/?weather=storm#sanbi", name: "A storm in Sanbi" }
---

A visit begins on the day of Vraki’s calendar beside today’s, in the year 1039 A.G. The watch in the corner is the Time Keeper of HusbandOutWorld.

The sun rises earlier in the east and later in the west, and a full moon makes a brighter night than none. In a storm the lamps are lit by day.

Snow lies where the weather of the last days left it. Trees turn one kind after the other, so a wood changes tree by tree.
