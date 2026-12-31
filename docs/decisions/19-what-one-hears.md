# 19. The engine says what one hears, and most sounds are made in code

**Decided by Claude, 2026-12-31,** after Deovandski asked for "sounds of footsteps, wingas flying about (parrots, Brazilian Amazon birds chirps like Bentivi, etc)" and "Trots of éguas, water, etc. research to see if we can open source use or if we have to generate the whole thing". His rule for recordings: "ensure I can get free commercial license. If we need to display license it's okay for me."

## What was weighed

- **Recordings for everything.** Many bird recordings may not be used commercially or not be changed. So the first bem-te-vi and the first Wingas were made in code. Deovandski, 2026-12-31: "can you make the bem-te-vi call closer to the actual bird? It's such a specific signature. That alongside the parrot calls from wingas." Free recordings of macaws were then found in another open repository.
- **Code for everything.** Free, tiny, and it can call "Quil!". But rain, water and a fire are thousands of small noises at once, and code gets them wrong. The first fountain was made of 430 short tones a second. Deovandski, 2026-12-31: "It is rapidly shifting tones. Sounds alien. Not natural."
- **The sounds of Sinoi the Fisherman.** They are Deovandski's, and made for a game with chiptunes. A street would sound like a game.

## What was chosen

- **Eight recordings: the sea, the rain, the fire, the river, the fountain, the steps in water and the two calls of the Wingas.** Each is CC0 on its own page at freesound.org, but for the steps, which are CC BY. The first three were taken from the ESC-10 part of the ESC-50 collection, which is under CC BY, the calls of the Wingas from the game starcup, and the others from Minetest Game. The fountain is the same stream as the river, a little faster and three times over itself, since no free recording of a fountain was within reach.
- **The bem-te-vi** is made in code, by the pitch and the rhythm of real birds. Its call belongs to the Benti, a small bird that Deovandski made up on 2026-12-31. For a few hours it was a recording from iNaturalist, whose license only another project's catalog told. Neither that site nor xeno-canto lets a program read its pages, the one on freesound.org is NC, and those named from Wikimedia Commons are SA. So nobody could say for sure that a recording is free to use.
- **A Winga** has the voices of macaws in São Paulo and of a parrot in Venezuela, both recorded by felix.blume, a little slower and deeper because a Winga is larger. Filters move over the short cries of the macaws as a mouth does, so that they say "Quil!" as in volume 1.
- **Twenty-four sounds made in code** by `tools/sounds.ts`, under this repository's MIT license.
- **Only CC0 and CC BY,** and by the page of the recording itself, not by what a collection says. Never NC, ND or SA. `/sounds/` lists every one with its author.
- **The engine says what is heard** (`engine/hear`), and the page only plays it. So tests can listen without a browser.
- **No sound before a press,** as browsers want it. "Walk" is that press.

## What would change it

- The Atlas's own sound library. The walk then reads that.
- A better recording, with a license as free: its line in `sounds/sounds.json` is all that changes.
- Somebody listens and says what sounds wrong. Claude can measure a sound but not hear it.
