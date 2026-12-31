# 22. A seat is paid from a purse that never gets empty

**Decided by Deovandski, 2026-12-31**, on [issue 107](https://github.com/Deovandski/Vraki-wanderer/issues/107). He was asked whether a ride should cost pearls, and chose the purse: "Why not? It's just a wanderer project, but having that system makes sense for my end goal plan. Have a infinity icon with the balls icon to show that currently the player (playing as myself) has infinity balls to do whatever."

## What was weighed

- **Free rides,** with or without the fare on the stop. That was the smallest thing, and Claude's pick.
- **A purse with some pearls in it.** Then somebody could run out of them far from home, and the walk has no way to earn any.
- **A purse that never gets empty.** Every price is asked and paid, and nobody is ever stopped.

## What was chosen

`walk::Purse` is either `Endless` or `Holds` so many pearls, and `pay` is the only way to take something out. A ride asks it before anybody gets on. The walk begins with the endless one, because one walks as Deovandski.

All prices are in pearls, as the Atlas has them. The other three balls of Vraki are worth 50, 500 and 5,000 of them (`world/travel.json`). The four icons are Sinoi the Fisherman's.

## What would change it

- Somebody else than Deovandski walks: then `Holds` gets its first use, and the page has to say why somebody can't get on.
- Shops and inns sell something: they ask the same purse.
