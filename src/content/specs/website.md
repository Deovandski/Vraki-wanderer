---
title: This website
order: 120
group: out
summary: The pages around the walk, their languages, and what they keep about a visitor.
chart:
  title: From one English page to every language
  steps:
    - { kind: start, icon: "📝", title: "A page in English", code: "src/pages/" }
    - { icon: "✂️", title: "Cut into sentences and headings" }
    - { kind: decision, title: "Is there a translation?", branches: [
        { label: "Yes", steps: [{ title: "Use it", code: "content/i18n/" }] },
        { label: "No", steps: [{ title: "Leave it in English" }] } ] }
    - { icon: "📚", title: "A copy of the page for each language" }
    - { kind: end, icon: "🌐", title: "GitHub Pages" }
sheet:
  reads: "`src/` and `content/i18n/`"
  writes: "Plain files, a Markdown copy of each page, and a list of them for AI tools"
  keeps: "The language, the text size, a few choices of the walk, and the pages that were visited, for when there is no connection"
  checked: "`npm run check`, `npm run build` and `npm run perf`"
  code: ["src/", "tools/i18n.ts", "tools/llms.ts", "tools/stats.ts", "public/sw.js", "PRIVACY.md"]
why:
  - { what: "Astro and TypeScript", because: "The type check finds a mistake before a page breaks. The whole discussion is in `docs/ARCHITECTURE.md`." }
  - { what: "Translations are written ahead of time", because: "A page then opens at once in any language, and nothing that a visitor reads goes to a translation service." }
  - { what: "No cookies, no analytics and no ads", because: "What the site remembers stays in the visitor’s own browser." }
see: { page: "#privacy", name: "Privacy" }
---

There is no server and no database. Whatever a page shows was built beforehand or is worked out in the browser.

A sentence that doesn’t change is never translated twice. When the English changes, only that sentence shows in English until it has a new translation.

The walk is a page like any other. Its engine is fetched only when that page opens, so the rest of the website stays light.
