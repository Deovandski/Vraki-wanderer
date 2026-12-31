# 15. Doors are opened by hand, and one sees through them

**Decided by Deovandski, 2026-12-31.** On 2026-12-30 he asked how "we allow people to travel between places and go open doors and stuff like that". Doors first, and the houses with a name before all others, was one of four choices put to him, and he said "Yes on all of them". How a door works is Claude's choice.

## What was weighed

- **A line one walks over,** as before ([decision 11](11-passages.md)). Nothing to press, but a door is only painted on its wall, and one jumps from the street into the room.
- **A key that takes one inside.** That is Daggerfall's way. It is a small change, and the jump stays.
- **A real hole in the wall.** The room of a named house already lies right where the house stands, and is as large. So the painters only have to show both at once while the door is open.

## What was chosen

The hole. A `town::Door` has two sides, and says how far open it is. It is shut until somebody within 2.6 metres opens it, with U, with a click, with a tap on it, or with the button that shows beside the name of the place. It shuts when they do the same again, or by itself once nobody is within 4 metres.

- **A shut door is a wall,** and an open one a gap as wide as it is drawn. Whoever walks against its frame slides in.
- **One sees both sides, each in its own light.** `Scene::in_sight` gives the street and the rooms apart, and both painters paint each with its own `Light`. While every door is shut the painters do what they did before.
- **Rain and snow stay outside,** and one sees them fall from inside.
- **The doors between the castle's rooms** opened by themselves for whoever came near, for a day. Now they are opened by hand like all others.
- **The front doors of the great buildings,** so of the castle and its towers, the embassies, the palace and Tolerideme's castle, are opened by hand too. Their walls are drawn in one piece and their rooms are a little smaller than they are, so whoever opens one stands on its other side at once.
- **No Big Winga comes through a door,** open or shut, and nobody opens one from its back.

## What is this engine's own

- How near one has to be, how fast a door swings, and that it shuts by itself.
- That every door of a house has its hinges on the same side and opens into the room, and that none is locked. The Atlas doesn't say when a place is open.
- The key. E would be the usual one, and it turns the walker already.

## What would change it

- The Atlas says at which hours a place is open, or which doors are locked.
- The houses without a name get rooms. Then they get the same doors.
- The great buildings get a hole in their walls. Then one sees through those doors too.
