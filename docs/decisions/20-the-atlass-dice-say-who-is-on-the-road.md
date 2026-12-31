# 20. The Atlas's dice say who is on the road

**Decided by Claude, 2026-12-31.** Deovandski said "Go for all of it. Roads first" to a proposal with travellers on the roads. How they are made is Claude's choice.

## What was missing

The land had roads, bridges and campfires, and nobody on them. The Atlas's map already shows traders under way, by its rules in `life/life.json`.

## What was weighed

- **Travellers of the walk's own,** made around whoever walks. They would be easy to make, and on the Atlas's map somebody else would be there.
- **A list of everybody,** written at every build. It would be long, and end after some days.
- **The Atlas's own dice.** A name, a day and a chance say who leaves. Both sides work it out by themselves and get the same answer.

## What was chosen

`atlas::dice` gives the same numbers as the Atlas's, to the last digit, and a test holds it to them. So the trader who leaves Forway for Sanbi on a day of the map is also on the road of the walk, at the same circle that evening. Which guards patrol a road, how many of them and how often is the Atlas's as well.

A walker reaches a circle in minutes, and it counts as a whole day. By the date alone, everybody in sight would then be somewhere else at once. Deovandski had seen people "jump" in the streets the same day. So whoever is in sight goes on by the date that they had, and somebody new begins far away or behind one's back.

## What is this engine's own

Where exactly somebody rests at a circle, what a trader's boat looks like, and how far a patrol goes. All of it is in the list of [rules](../atlas/rules.json).

## What would change it

- The Atlas changes its rules for traders: the walk follows with the next daily copy. If it changes how its dice are thrown, the test fails.
- The Atlas says who else travels, such as Wingas with the mail.
