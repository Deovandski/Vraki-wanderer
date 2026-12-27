# 3. Towns are raised in the browser, not stored

**Decided by Claude, 2026-12-27.** The first idea was a build step that raises every town and stores it as a finished file.

| | Raised at build time | Raised in the browser |
|---|---|---|
| Download for Sanbi (about 10,000 houses) | 773 KB zipped (measured in the research) | about 4 KB: the Atlas's own layout |
| Kept in git or in the build | A file per town, all of them made again when a rule changes | Nothing |
| Waiting | None | A blink for a village, under half a second for a city |
| A town that can't be raised | Found by the build | Found by the build too: CI raises every town with the same code |

**Chosen: in the browser.** The layouts are tiny, raising is fast, and there is no generated file to keep in step with the rules that made it. The same crate runs on a computer without a screen, so CI raises and checks every town on every pull request.

**What would change it:** a town that takes more than a second to raise on a phone.
