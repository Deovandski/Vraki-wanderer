# 17. What stands on the road goes by the Atlas's circles

**Decided by Deovandski, 2026-12-31.** Asked what comes after the land between the towns, he said "Go for all of it. Roads first". How the roads are made is Claude's choice.

## What was missing

A road ran almost straight from one circle to the next, over whatever lay between them. It crossed lakes on planks without a rail, went over mountains, and nothing on the way told anybody where they were.

## What was weighed

- **Draw every road by hand.** 261 of them, and a fact of the walk that belongs on the Atlas.
- **Find the way while somebody walks.** A second or more of work in the browser, for a road that is always the same.
- **Find it once, when the website is built.** The walk reads what came out.

## What was chosen

`inspect pack` looks for the easiest way over the Atlas's own ground (`land/src/course.rs`), and writes it to `land.json`. Water counts as five meadows and a mountain as four and a half, so a road goes around a lake unless a bridge is much shorter. Where it does come to water, it has a bridge.

What stands beside the roads goes by the Atlas:

- **Its circles.** One is a day of the way, and that is where people stop. So each has a signpost and a campfire.
- **Its road inns and its Sunpathing Towers,** where the map has them. An inn that a village already has stays in that village.
- **Its days.** A signpost says as many as the travel window does.

## What is this engine's own

That there is a signpost at all, the course of every road, its bridges, and what an inn or a tower looks like. All of it is in `land/src/course.rs`, `land/src/stops.rs`, `look/src/ways.rs` and `town/src/inns.rs`, and in the list of [rules](../atlas/rules.json).

## What would change it

- The Atlas gets the course of a road. A `Link` with spots of the Atlas (`over`) never gets a guess, so its own course takes the place of this one by itself.
- The Atlas says what stands at a circle, or what an inn looks like.
