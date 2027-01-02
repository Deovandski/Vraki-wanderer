# 27. Three levels, a first guess and a watch

**Decided by Deovandski, 2027-01-01,** in the large: "propose a cluster of settings that allows the user to change, such as drawing distance, resolution, etc. And develop an auto-detection algorithm that has a low, medium, high range." Which settings there are, their numbers and how the walk picks a level is Claude's choice. Since [decision 30](30-ultra-shows-the-mountains.md) there is a fourth level above these.

## The settings

| | Low | Medium | High | What it costs |
|---|---|---|---|---|
| Drawing distance | 630 m | 1260 m | 1890 m | The most. At Forway's start, 420 metres have 34,000 triangles in 93 draws, and 1260 have 122,000 in 420 |
| People and animals | 80 m | 160 m | 240 m | About a millisecond of the processor for every 80 metres, because they are built anew for every picture |
| Detail of things far away | half as far | as usual | twice as far | In Sanbi, twice as far takes half as long again, for its street lamps |
| Smoothing of what is far away | 2 spots a dot | 8 | 8 | The graphics card: 2 save it about a seventh |
| Resolution | 200 lines | 200 | 200 | The graphics card: 400 lines take it about half as long again, and 800 four times as long |
| Frame rate limit | none | none | none | A limit saves battery |

- **Medium is the walk as it was,** to the dot.
- **200 lines on every level,** because the Atlas's pixel art is the look and not a shortage. Whoever wants more can have up to 800, whatever the level.
- **The weather still takes its part** of the drawing distance, as in [decision 9](09-the-weather-is-the-atlass.md): a fifth is left in fog.
- **The processor's painter** still sees 420 metres at the most.

The times are from a processor that stood in for a graphics card, on one computer. They say which setting costs more than another, and not how fast a phone is.

## How the walk picks a level

1. **A first guess** (`levels.ts`), from what the browser tells: the name of the graphics card, the memory and the processor cores. A phone's or computer's card for games since about 2022 begins on high, an old or cheap one on low, and everything else on medium. Safari calls every card of Apple's "Apple GPU", and Firefox and Safari don't tell the memory. So it is only a guess.
2. **A watch** (`watch.ts`), which counts for more: it times the real pictures while somebody walks. Three slow windows of four lead a level down, and five in a row with time to spare a level up. A level that was too slow isn't tried again during the visit. When a lower one is no faster, as on a phone that saves its battery, the better one comes back. Since [decision 28](28-finer-pictures-are-extras.md) its steps are a level with its extras.

What it found stays in the browser for the next visit. The debug screen says which level it is and why.

## What was weighed

- **A list of every card with its speed.** [detect-gpu](https://github.com/pmndrs/detect-gpu) does that, with tiers at 15, 30 and 60 pictures a second. Its numbers come from a benchmark that is no longer kept up since December 2025, a page would have to fetch them, and this engine waits for the processor as often as for the card.
- **Measuring alone.** Then every slow phone begins with some seconds that stutter.
- **Changing the resolution all the time,** as many games do. With 200 lines there is nothing to win, and pixel art that changes its pixels is worse than a stutter.
- **The Battery and the Compute Pressure of a browser.** Too few browsers have them.

The watch follows what others learned: [the performance monitor of drei](https://drei.docs.pmnd.rs/performances/performance-monitor) (windows, three quarters of them, an end to going up and down), [a thread on the three.js forum](https://discourse.threejs.org/t/adaptive-pixel-ratio-on-phones-step-up-only-what-the-device-sustains/96534) (the slowest quarter of a window, a rest after every change, never twice the same failed step, and a test whether less helps at all), and [Unreal's device profiles](https://dev.epicgames.com/documentation/unreal-engine/customizing-device-profiles-and-scalability-in-unreal-engine-projects-for-android) (low, mid and high by the name of the card, with a fallback). [MDN](https://developer.mozilla.org/docs/Web/API/WebGL_API/WebGL_best_practices) recommends both a smaller picture and settings that a visitor can choose.

## What would change it

- Real numbers of real phones: then the limits and the names in `levels.ts` follow.
- Deovandski wants more than 200 lines on high.
