# 13. Sundeath lies under its mountain

Claude's choice, 2026-12-28. Changed on 2027-01-01: "Yes" (Deovandski, to opening the edge of the desert before its door, on foot and flying).

## What was asked for

Nothing yet: Sundeath stood in the open, with sun, rain and palms. The World Lore has it otherwise: "A lot of Sundeath is inside the mountain, roads included. It has a main door on the front of the mountain, and it goes inside" (City.md). The Atlas draws it as one great cavern with that door in its wall.

## What was weighed

- **Two tunnels with houses along them.** The World Lore's Pathway is "two massive holes that go from the entrance all the way close to the other end of the mountain". But the Atlas has 23 more streets and a pyramid between them, and draws no rock there.
- **The Atlas's cavern**, as large as the town, with the Pathway as its two widest streets.
- **A roof drawn by the painters, like the sky.** Fast, but both painters would need the same new rule. A roof of things needs none.

## What was chosen

The Atlas's cavern. `cave` in `drafts/pixel.json` says which town has one, so a second one needs no code. The rock begins about 30 metres from a street or right behind the last house, as on the Atlas's picture. The Pathway begins at the main door (`drafts/sides.json`).

Since 2026-12-29 that door leads out, to the front of the mountain in the desert, as the Atlas draws it from the outside. The roads to other places end there.

## Since 2027-01-01 the desert goes on into the land

At first one was stopped about 120 metres from the door, on foot and in the air, with nothing there to see. Now only the desert before the mountain is the town's open ground (`Site::front`), and the land begins at its edge. The mountain over the cavern is the land's too (`land/src/mountain.rs`): it begins under the front that the town has, lies over every house and the roof of the cavern, and comes down on the other three sides. So one walks and flies out on every side, also over the mountain, and comes back in by the two holes. Whoever comes by a road walks up to the door, and isn't put inside any more.

Inside it is as before. Whether one is in the cavern or over it goes by where one came from, `Town::out`, as in Gandew's halls.

## What is this engine's own

- How high the roof is: 52 to 68 metres. The pyramid is 29 metres high.
- The spikes that hang from it.
- The size of the main door, 30 metres wide and 25 high.
- That it is as light at noon as at midnight, by lamps alone.
- That everybody may walk everywhere. Non-citizens may only use the Pathway in the World Lore.
- How high the mountain is: 250 metres over the door, about 110 behind that, and how it comes down on the other sides. How large the holes, the wall and the beasts are.
- That one still begins inside, for whoever comes by the map.
- How the Trial Center looks: an arena with five rows of seats. The Atlas draws it as a round one, too.

## What would change it

- The Atlas or the World Lore says how high the cavern is, or how light.
- The Atlas gets a view of the outside from above.
