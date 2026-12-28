# 9. The weather is the Atlas's, worked out again here

Deovandski, 2026-12-26, about the Atlas: "I am thinking of using the date itself as a seed value to determine what the weather is... That way the weather is going to be the same for all games on all those days". How this engine follows that is Claude's choice, 2026-12-27.

## What was chosen

The steps of the Atlas's `src/atlas/weather.ts` are written again in Rust (`engine/atlas/src/weather.rs`), and its rules, `weather/weather.json`, are in the daily copy. The Atlas publishes 400 worked examples for exactly this. They are copied too, and a test compares every one.

The alternative was to store the weather, or to run the Atlas's TypeScript in the page. The first is what the Atlas's rules avoid, and the second would make this engine run code from the copy, against [decision 2](02-data-flows-one-way.md).

## What is whose

| The Atlas's | This engine's own |
|---|---|
| Which weather it is, how warm and how humid | How far one sees in it: 84 metres in fog, 190 in a storm, 420 on a clear day |
| The colour of each weather's clouds | How much of the sky they cover, seen from below |
| Which way the clouds drift, north west | How fast they do |
| That the Tastyleaf Tree lights up in the rain (the World Lore) | That lamps and windows are lit in a storm by day |
| Which way the wind blows and how strong it is, mountains included (since 2026-12-28) | That 60 percent of it is left between the houses, where it slants the rain and carries the snow |

There is no lightning: flashes can harm people with photosensitive epilepsy. Snow stays on the ground since [decision 14](14-the-seasons-are-the-atlass.md).

## What would change it

- The Atlas changes a step: the examples change with it, the copy's checks fail, and `weather.rs` follows.
