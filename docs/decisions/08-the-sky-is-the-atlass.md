# 8. The sky is the Atlas's

**Asked for by Deovandski, 2026-12-27:** "the night color of the sky is not matching the actual moon color in the story", "render the time keeper on the bottom left of the screen showing the time" and "the light inside houses at night is white instead of yellow".

## Where the light comes from

The first version had a table of hours with colours that this engine made up, and its nights were blue. The World Lore gives the night sky the colour of the moon, and the Atlas already has that as data: `daylight/daylight.json`, with the green `#61f878`, the length of a month, and how the sun crosses the world. The engine now reads that file, and `engine/atlas/src/daylight.rs` takes the same steps as the Atlas's `src/atlas/sun.ts`. Its tests compare it with the table of sunrises in the Atlas's `daylight/README.md`.

So the sun rises earlier in the east and later in the west, summer days are longer, and a full moon makes a brighter green than none. The moon is drawn where it stands, with the part of it that is lit. All of Vraki has one clock, as in the Atlas.

A visit begins on the Vraki day beside today's (`world/calendar.json`), at ten in the morning, in the year that the Atlas has its people in (1039 A.G.; Deovandski, 2026-12-31).

How dark each part of the picture gets is this engine's own rule, in `engine/look/src/light.rs`: the Atlas's numbers are for a shade that lies over a map.

## Windows

A window is dark blue by day and yellow at night. Mixing the two made it grey for an hour, which looked like white light. Now the lamps go on at once, when the sun is just under the horizon.

## The Time Keeper

It is HusbandOutWorld's own, not a copy that somebody keeps by hand. `npm run time-keeper` fetches its script and styles from that repository and the finished watch from its website, the way the Atlas does, and the walk tells it the time. Without a connection the build goes on and the walk shows only the numbers.
