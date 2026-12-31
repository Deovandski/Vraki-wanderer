# 18. One ride goes over land and water

**Decided by Deovandski, 2026-12-31.** He wants "people to travel between places", and said "Go for all of it. Roads first" to a proposal with a wagon to ride and boats. How a ride goes is Claude's choice, until he answers [issue 106](https://github.com/Deovandski/Vraki-wanderer/issues/106).

## What was missing

The Atlas has a Shared Wagon and a Shared Boat, with their roads, days and fares. The walk had neither. One got to an island only on a Big Winga or by the map.

Laying the lanes over the land showed two more things. 27 km of them ran over dry ground, because the Atlas's picture of the ground is too coarse for a river. And a road could go up a wall of rock, 77 metres in ten.

## What was weighed

- **A ride that skips the way,** as the map already does.
- **A wagon that one drives.** It would leave the road, get stuck between trees, and need rules that Vraki doesn't have.
- **A ride that goes by itself** while one looks around.
- **Wagons and boats apart,** with a change at every shore. Many ways on the Atlas change from one to the other several times.

## What was chosen

One picks a place, sits on the roof, and looks around. `land::Trip` is a line over roads and lanes. What carries one there goes by what is under it: four Eguas and a wagon on land, a boat on water. The days are the Atlas's, one for every circle.

- **A ride ends in the first towns** that one comes to. From there the next one goes on.
- **Only where the Atlas has public travel.** So nothing goes to Aldemeri, Cruro or Hifuna ([issue 108](https://github.com/Deovandski/Vraki-wanderer/issues/108)).
- **One can get off** anywhere on land.
- **Nobody pays.** The list says what a seat costs in Vraki ([issue 107](https://github.com/Deovandski/Vraki-wanderer/issues/107)).

A lane over dry ground gets a river (`land/src/rivers.rs`), because the Atlas says that boats go there. Where the Atlas itself calls a stretch dry there is a road. And every road rises slowly, through a cut or on a bank (`land/src/grades.rs`).

## What is this engine's own

Where a wagon waits, how fast both go, what the boat looks like, how wide a river is, and how steep a road may be. All of it is in the list of [rules](../atlas/rules.json).

## What would change it

- His answers to the issues above.
- The Atlas has these rivers in its scenery. Then a lane is on water by itself, and none is dug.
- The Atlas says where wagons and boats stop, and when they leave.
