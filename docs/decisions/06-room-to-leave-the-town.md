# 6. Room to leave the town later

**Decided by Deovandski, 2026-12-27:** "Do setup the engine to allow actually going outside the city and travel by wagon, foot, etc but we won't go there yet."

At first one goes between towns by fast travel only. Four things are in place so that this can change without a rewrite:

1. **A position is a place and metres in it,** as 64-bit numbers, and one function turns it into a spot on the world map. The painters get 32-bit numbers counted from the camera, so distance never makes a picture shake.
2. **The walker doesn't know what a town is.** It asks a `Land` whether it may stand somewhere, how high the ground is and what is in the way. A town is one such land. A stretch of road will be another.
3. **What moves is a `Gait`:** how fast, how it turns, how high the eyes are, how wide it is. Walking and running are two. A wagon is a third set of numbers and one more way to steer.
4. **There is one clock,** and travel moves it on.

The scale of a town lives in one place (`Plan` in `engine/town`). Outside the towns the map has its own: 1.5 km to a pixel. A city is drawn on the map far larger than it is, so its streets are never used as distances on the map.

**Asked for since, 2026-12-30:** "start doing research on how to make this truly open world and we allow people to travel between places and go open doors and stuff like that". The doors came first: [decision 15](15-doors-are-opened-by-hand.md). The land between the towns comes after them.

**Not built, on purpose:** streaming land, wagons, heights. The Atlas has heights only every 75 km.
