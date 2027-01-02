# Vraki Wanderer

[![Tests](https://raw.githubusercontent.com/Deovandski/Vraki-wanderer/badges/tests.svg)](https://github.com/Deovandski/Vraki-wanderer/actions/workflows/ci.yml) [![Engine coverage](https://raw.githubusercontent.com/Deovandski/Vraki-wanderer/badges/coverage.svg)](https://github.com/Deovandski/Vraki-wanderer/actions/workflows/ci.yml)

Walk through the towns of Vraki, the world of [#HusbandOutWorld](https://husbandoutworld.com/), in first person, in a browser. It is a small 3D engine of its own, written in Rust, in the spirit of *The Elder Scrolls II: Daggerfall*.

It draws nothing of its own invention. Every street, house and shore is raised from [Vraki Atlas](https://github.com/Deovandski/vraki-atlas), the home of the world's map, so when a town changes there, it changes here. That makes it a second way to look at the Atlas, and a good way to find what is wrong in it.

**Website:** https://wanderer.husbandoutworld.com/

| | |
|---|---|
| ![Sanbi Castle behind its wall and Sanbi's Fountain, with people in the square](src/assets/walk/sanbi.webp) | ![The same square at night, green in the light of the moon](src/assets/walk/sanbi-night.webp) |
| ![A street of Forway that leads to the black palace](src/assets/walk/forway.webp) | ![The drinking parlor of Sanbi Castle, with a red bar, a fire, a game table and a blue couch](src/assets/walk/castle.webp) |
| ![A tall nest of red earth in Sweetlake, with flowers and Sweet Stings around it](src/assets/walk/sweetlake.webp) | ![A street of Sundeath, in a cavern under its mountain](src/assets/walk/sundeath.webp) |

The engine painted these itself (`npm run pictures`).

## How it fits together

```
Vraki Atlas ──once a day, checked──▶ atlas/ ──▶ engine/ (Rust) ──▶ the website
 layouts, map,                        a copy,     raises the towns   WebAssembly and
 country, looks                       never       from it            WebGL 2, plus a
                                      edited                         software painter
```

- **Data flows one way.** Nothing here can hold up the Atlas or the games. What the Atlas should add or fix is an [issue there](https://github.com/Deovandski/vraki-atlas/issues).
- **Everything can be traced.** Press F3 (or the DEBUG button) and look at a house: the debug screen names the file, the line and the commit of the Atlas it came from. Press R, and all of that is filled into an issue, on the Atlas's own form or here.
- **The same files raise the same town,** on every computer. Moving one street in the Atlas moves its own houses and no others.

A short page for each part, with a flowchart: the [Tech Specs](https://wanderer.husbandoutworld.com/tech-specs/). The design is in [docs/ENGINE.md](docs/ENGINE.md), and why it is so in [docs/decisions/](docs/decisions/README.md).

What about Vraki is still only in this engine, and how the Atlas could take it over: [docs/PIPELINE.md](docs/PIPELINE.md).

## Layout

| Path | What it is |
|---|---|
| [atlas/](atlas) | The copy of the Atlas's files. Never edited here |
| [engine/](engine) | The engine, in Rust: one crate for each job ([docs/ENGINE.md](docs/ENGINE.md)) |
| [src/](src) | The website: Astro and TypeScript, from [Deovandski-repo-template](https://github.com/Deovandski/Deovandski-repo-template) |
| [tools/](tools) | The website's build, and the daily copy |
| [content/i18n/](content/i18n) | The website's translations |
| [docs/](docs) | The design, the decisions, and why the website is built the way it is |

## Commands

| Command | What it does |
|---|---|
| `cargo test --manifest-path engine/Cargo.toml` | Tests the engine |
| `npm run engine` | Builds the engine for the browser, and the town files it reads, into `public/` |
| `npm run pictures` | Paints the pictures of the front page, the README and shared links |
| `npm run icon` | Draws the site's icon in every size |
| `npm run time-keeper` | Fetches HusbandOutWorld's Time Keeper for the walk, into `public/` |
| `npm run dev` | Live English site while editing (run `npm run engine` first) |
| `npm run check` | Type check: TypeScript and `.astro` files |
| `npm run build` | The engine, then the site in every language, into `_site/` |
| `npm run preview` | Serves `_site/` the way GitHub Pages does |
| `npm run i18n -- status` | How much of each language is translated |
| `npm run perf` | What each page costs a visitor, against `perf-budget.json` |

It needs Node 22 or newer and Rust with the `wasm32-unknown-unknown` target.

## What it is not

It isn't a game, and nothing in it is lore. How a building looks from the street, and which houses stand on a city's side streets, are this engine's own rules, and the debug screen says so when you look at one. The lore is in [HusbandOutWorld](https://github.com/Deovandski/HusbandOutWorld), and it always wins.

## Disclosure

Written with Claude (Anthropic) at Deovandski's direction. See [AI-DISCLOSURE.md](AI-DISCLOSURE.md).

## License

The code is [MIT](LICENSE) © 2026 Deovandski Skibinski Junior. The world of Vraki, its map and its pictures, the copy in `atlas/` included, are not: see the end of [LICENSE](LICENSE). Nor is the Vraki typeface on the signs, © 2024 Deovandski Skibinski Junior: it has [a licence of its own](engine/look/font/LICENSE.md).
