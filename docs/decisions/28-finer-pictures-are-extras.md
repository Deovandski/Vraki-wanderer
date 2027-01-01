# 28. What makes the picture finer is an extra, and off

**Decided by Deovandski, 2027-01-01,** in the large: "if there's additional shaders or something else that can improve the graphics, also offer that too". Which ones there are and how they work is Claude's choice. Which of them are on for everybody is his, and until he says so none is.

## The extras

| Extra | What it does | How much longer a picture took, in 200 and in 400 lines |
|---|---|---|
| Shadows of the sun and the moon | Houses, people, trees and wagons throw shadows, which turn with the day and fade under clouds | 15 to 85 percent, 20 to 60 |
| Darker corners | Less light in corners and at the foot of a wall | 10 percent, 25 |
| Moving water with the sky in it | Waves, the colours of the sky and the path of the sun and the moon | 5 percent, 15 |
| Lamps light the street at night | The 16 nearest street lamps and door lamps light the ground, the walls and whoever walks by | 75 percent at night, 105. Next to nothing by day |
| A glow around lamps and the sun | What shines has a soft light around it | 5 percent, 5 |

The times are from a processor that stood in for a graphics card, at the fountain of Sanbi, and each is from one short run. They say which one costs more than another. A real graphics card does such work side by side, so there the shares are others, and nobody has measured them yet.

## How they are kept apart

- **Off means as before.** Each extra is a `#define` in the shaders, and without one the shaders have none of its lines. Turning one on or off makes the programs anew, which takes one slow picture.
- **They don't belong to a level.** Low, medium and high ([decision 27](27-three-levels-and-a-watch.md)) set how much there is to paint, and an extra how it is painted. While the level is Automatic, the watch times the picture with its extras, so a device that they are too much for goes a level down.
- **Only with a graphics card.** The software painter has none of them. It is there to check the pictures of CI, and for whoever has no graphics card, who has no time to spare either. So the rule that both painters paint the same holds for everything but the extras, and the **C** key compares best without them.
- **A card that can't do one** leaves the picture as it was. The window says so, and the debug screen says why.

## What was weighed

- **Shadows that are painted once** and kept. They would cost less, but the sun moves, and so do the people.
- **Houses mirrored in the water.** The town would have to be painted twice.
- **A light for every window.** There are thousands. They glow, and the lamps light the street.
- **Colour grading and film grain.** They change the colours of the Atlas.

## What would change it

- Deovandski picks the ones that are on for everybody.
- Real numbers of real phones.
