---
title: Checking and publishing
order: 110
group: out
summary: What happens between a change and the live website.
chart:
  title: From a change to the website
  steps:
    - { kind: start, icon: "🌿", title: "A pull request" }
    - { icon: "🧪", title: "The tests of the engine" }
    - { icon: "🏘️", title: "Every town is raised and walked through" }
    - { icon: "🌐", title: "The website is built", text: "and the finished engine walks in it" }
    - { kind: decision, title: "All green, and Deovandski agrees?", branches: [
        { label: "Yes", steps: [{ title: "Merged and published" }] },
        { label: "No", steps: [{ kind: warn, title: "Back to work" }] } ] }
sheet:
  reads: "The repository"
  writes: "`_site/`, which goes to GitHub Pages, and pictures of six towns for whoever reviews"
  checked: "GitHub Actions, on every pull request"
  code: [".github/workflows/ci.yml", ".github/workflows/pages.yml", "engine/inspect/src/check.rs", "tools/engine-test.ts", "tools/engine.ts", "tools/engine-coverage.ts", "perf-budget.json"]
why:
  - { what: "Every change is a pull request", because: "Deovandski, 2026-12-27: “you should always do pull requests. I can override the pull requests but basically I use them for crosscheck”." }
  - { what: "The checks need no browser", because: "The engine runs on the command line with the same code as on the website. So a machine without a screen can walk through every town." }
  - { what: "Unsafe Rust is forbidden", because: "The compiler then rules out a whole family of faults, and nobody has to look for them." }
---

- **The engine:** its layout, the strictest hints of the Rust compiler, and all its tests. The programs for the graphics card are compiled too.
- **The towns and the land:** each town is raised, and so is the country around it. A check looks for houses in the water, for doors without a free side, and for places that one can’t walk to.
- **The website:** the types are checked, every page is built in every language, and each page has a budget for what a visitor downloads.
- **No photo with a location** can be merged, and neither can a key or a password.
- **After each merge**, the engine’s tests run once more and count which of its lines they use. The two badges on the project’s page on GitHub show the result.
