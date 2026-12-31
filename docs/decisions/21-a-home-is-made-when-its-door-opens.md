# 21. A home is made when its door opens

**Decided by Claude, 2026-12-31.** Deovandski said "Go for all of it. Roads first" to a proposal in which the homes open after the named houses. How they are made is Claude's choice.

## What was missing

Only the houses with a name had a room. Before every other door stood an icon with an X, and in a city that is thousands of doors.

## What was weighed

- **Rooms for every home when the town is raised.** Sanbi has 10,000 homes, most of them with one or two floors. A phone would wait for rooms that nobody visits.
- **One room for all homes,** the same behind each door. It would be cheap. It wouldn't fit the house that one sees from outside, and the door couldn't stand open to the street.
- **Rooms at the moment somebody opens the door,** by chance from the spot of the house.

## What was chosen

The last one. `Town::open_home` furnishes a home in about two milliseconds, less than a picture takes. The same house has the same rooms on every visit, and nothing is stored, because the chance comes from the spot it stands on.

The room downstairs is a real one, right where the house stands and as large as it, seen from the street through the open door. The stairs are real too. One climbs them step by step, and the hole in the ceiling shows the floor above. It lies beside the town, like every floor over the ground, and the change happens at a height where both floors look the same.

Houses stand wall to wall near a castle, and some stand partly in the next one. Such a home gets what is left of it, and no windows where the neighbour's wall is.

## What is this engine's own

All that is inside: the kitchen and the parlor behind the door, the bedrooms upstairs, the attic under the roof, every piece of furniture, its colours, and who is at home. The brick stove and the sink are as in the homes of volume 3. All of it is in one file, `engine/town/src/homes.rs`, and in the list of [rules](../atlas/rules.json), so that the Atlas can replace it.

## What would change it

- The Atlas gets rooms for homes: then `homes.rs` reads them.
- The Atlas says who may enter a home, or when it is locked. Today every home opens to everybody, at any hour.
