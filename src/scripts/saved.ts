// What this browser remembers for the visitor, as one object in its local storage, and nowhere else. The key is
// STORAGE_KEY in src/lib/site.ts, put on <html data-store> by Base.astro (its inline script reads the same attribute).
// A new choice goes in this object, and in PRIVACY.md and the home page's Privacy section.
import type { Choice } from './walk/levels';
import type { Spots } from './walk/waypoints';

export interface Saved {
  lang?: string;
  size?: number;
  /** The walk's debug screen: on unless somebody turned it off. */
  debug?: boolean;
  /** The walk's list of keys: shown unless somebody hid it. */
  keys?: boolean;
  /** The walk's sound: on unless somebody turned it off, and how loud, of 100. */
  sound?: boolean;
  volume?: number;
  /** The walk's graphics: what somebody chose, and the level that it found for this device. */
  graphics?: Choice;
  /** The spots somebody kept for the novels' pictures, until the Atlas has them. */
  spots?: Spots;
}

const KEY = document.documentElement.dataset.store ?? '';

export function load(): Saved {
  try { return JSON.parse(localStorage.getItem(KEY) || '{}') as Saved; } catch { return {}; }
}
export function save(patch: Saved): void {
  try { localStorage.setItem(KEY, JSON.stringify({ ...load(), ...patch })); } catch { /* private mode: lasts for this page only */ }
}
