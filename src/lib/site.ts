// Shared helpers for pages and components.
import config from '../../site.config.json' with { type: 'json' };

export const site = config;

// One source for what the site says about itself. Pages, the layout and the app manifest read these; don't type them
// again anywhere (see "One source" in CLAUDE.md).
/** The site's name: header, home page, browser tab and installed app. */
export const SITE_NAME = 'Vraki Wanderer';
/** One or two sentences: the home page's description for search engines and link previews, and the app's. */
export const SITE_DESCRIPTION = 'Walk through the towns of Vraki, the world of #HusbandOutWorld, in first person. A small 3D engine in Rust that raises every street and house from the maps of Vraki Atlas.';
/** What a shared link shows (LinkedIn, WhatsApp, Discord…): a 1200 × 630 picture in public/, made from
 *  tools/pictures.ts, and its description. */
export const LINK_PREVIEW = { src: 'link-preview.jpg', alt: "Sanbi Castle and Sanbi's Fountain in pixel art, with the words: Vraki Wanderer, walk through the towns of Vraki, in a 3D engine written in Rust" };
/** Browser bar and app colour: the icon's background. CSS can't import this, so --night in site.css repeats it. */
export const THEME_COLOR = '#07090a';
/** localStorage key for Settings. Base.astro puts it on <html data-store>, where its inline script and
 *  src/scripts/settings.ts both read it. */
export const STORAGE_KEY = 'Vraki-wanderer-site';

/** The base path without a trailing slash: "" at a domain root (wanderer.husbandoutworld.com), or "/<repo>" on github.io. */
export const BASE = (config.base || '').replace(/\/$/, '');

/** A link inside the site: url('walk/') -> "/walk/". tools/i18n.ts moves these into each language. */
export function url(path = ''): string {
  return `${BASE}/${path.replace(/^\//, '')}`;
}

/** The repository on GitHub, for "source" and "issues" links. */
export const REPO_URL = 'https://github.com/Deovandski/Vraki-wanderer';

/** The header menu (NavMenu in Base.astro): a row of links on wide screens, a drop-down on phones. Add a page by adding
 *  a file under src/pages/ and, if it belongs in the menu, a line here. An empty list shows no menu at all. */
export const NAV: { href: string; label: string }[] = [
  { href: url('walk/'), label: 'Walk' },
  { href: url('findings/'), label: 'Findings' },
  { href: url('tech-specs/'), label: 'Tech Specs' },
  { href: url('#privacy'), label: 'Privacy' },
  { href: REPO_URL, label: 'GitHub' },
];

/** Is this menu link the page you're on? A link to a page matches that page and the pages under it (Walk is
 *  current on /walk/); the home link only matches the home page. Links to a #section or another site never do. */
export function isCurrent(href: string, pathname: string): boolean {
  if (href.includes('#') || /^[a-z]+:/i.test(href)) return false;
  const path = (p: string) => p.replace(/\/?$/, '/');
  return path(href) === url() ? path(pathname) === url() : path(pathname).startsWith(path(href));
}
