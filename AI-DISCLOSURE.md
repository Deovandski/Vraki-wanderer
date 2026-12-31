# AI Disclosure

This repository was built with an AI assistant, **Claude** (by Anthropic), working from Deovandski's originals and direction. This page says plainly which parts are human work, which parts the AI wrote, and how the two fit together. Keep it up to date as the project grows.

## The short version
- **The ideas and the originals are human-made.** The world of Vraki, its novels and its map are Deovandski Skibinski Junior's, with artwork by Mitsukiven and Feiourm. The idea of walking through it in the style of Daggerfall, with an engine of its own in Rust, is his too.
- **No pictures from an image generator.** What the engine draws is drawn by its code, which the AI wrote. The town pictures on the minimap come from Vraki Atlas, whose own disclosure says how each was made.
- **Some things are AI-written, and they're labeled.** The engine, the website's code and its own text (menus, buttons, help), the build and translation tools, and the docs. How a building looks from the street, and which houses fill a city's side streets, are rules the AI wrote; none of it is lore.
- **The translations are AI-written, and every translated page says so.** The website is offered in Chinese, Japanese, Portuguese, Spanish, Arabic, Korean, Malay, Thai, German, Vietnamese, Italian, French, Hindi and Indonesian. Claude translated the English ahead of time (not machine translation on the fly), following the author's rules: names are written by sound, never translated. Each translated page carries a banner saying it was AI-translated from the original, with a link to the English. English is the source; if a translation and the English disagree, the English wins.
- **A human decides.** Deovandski directs the work, sets the rules and chooses what gets committed.

## Attribution statement
Modeled on the questions in IBM's [AI Attribution Toolkit](https://www.research.ibm.com/blog/AI-attribution-toolkit) (what AI was used, what it contributed, how much humans shaped it, and who is accountable):

> **AI system:** Claude, a large language model by Anthropic, used as an assistant with access to the repository files (December 2026).
> **Human contribution:** the world and its maps, the concept, the choice of language and look, the rules, and what gets built.
> **AI contribution:** designing and coding the engine, the website and their tools; translating the website; writing the docs.
> **Human modification:** Deovandski reviews and requests changes.
> **Accountability:** Deovandski Skibinski Junior.

## File by file

| Path | Where it comes from | What the AI did |
|---|---|---|
| [atlas/](atlas) | Copied from [Vraki Atlas](https://github.com/Deovandski/vraki-atlas). | Nothing here: a workflow copies it. The Atlas's own disclosure says who made what. |
| [engine/](engine) | Deovandski's concept: Rust, the Atlas's pixel art look, a debug screen like Minecraft's. The colours follow Vraki Atlas's. | Designed and written by the AI, tests included. |
| [sounds/](sounds) | Deovandski's wish for footsteps, Wingas, éguas and water. The sea, the rain and the fire are recordings by Carlvus, klangfabrik and Everard (CC0), the river and the fountain are one by Yuval (CC0), the steps in water are two by AGFX (CC BY 4.0), the bem-te-vi is one by German Leonel Sarmiento Cruz (CC BY 4.0), the Wingas are macaws and a parrot by felix.blume (CC0), and [sounds.json](sounds/sounds.json) has the source of each. | The other 23 are made by code that the AI wrote ([tools/sounds.ts](tools/sounds.ts)). No sound generator and no music. The AI also cut the recordings, and made the fountain out of a stream. |
| [src/](src) | Deovandski's website template and choices. | Designed and coded the layout, components, pages and the Settings menu. The site's own interface text is AI-written. |
| [tools/](tools) | `i18n.ts` is a TypeScript port of [HusbandOutWorld's](https://github.com/Deovandski/HusbandOutWorld) `tools/i18n.py`. | Written by the AI. |
| [public/icons/](public/icons) | Placeholders rendered from `public/icon.svg`. | Converted to app icons by the AI. Replace them with the project's own. |
| [public/link-preview.jpg](public/link-preview.jpg), [src/assets/walk/](src/assets/walk) | The towns of [Vraki Atlas](https://github.com/Deovandski/vraki-atlas). | Painted by the engine itself with `npm run pictures`, no image generator. The AI chose the spots. |
| [content/i18n](content/i18n) | The website's English. | **Translated by the AI**, segment by segment. Name spellings in each `glossary.json` follow the author's rule (by sound, never translated) and match HusbandOutWorld's. |
| [.github/](.github) | The workflows of Deovandski's other repositories. | Written by the AI. |
| [README.md](README.md), [CLAUDE.md](CLAUDE.md), [docs/](docs), [PRIVACY.md](PRIVACY.md), [SECURITY.md](SECURITY.md), this page | Patterns from Deovandski's other repositories. | Written by the AI, from [Deovandski-repo-template](https://github.com/Deovandski/Deovandski-repo-template). |

## Contributing
PRs are welcome, with or without AI help. If you used AI for a contribution, say so in the PR description and add a line to the table above.

Every issue, pull request or suggested code from anyone other than Deovandski is flagged (the `needs-deo-interview` label) for him to talk with you first. Nobody, human or agent, runs its code until he has reviewed and approved it.

© Deovandski Skibinski Junior.
