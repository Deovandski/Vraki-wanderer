// The names over those whom one can know, and the window with what is known about them. The engine says who is in sight
// (`known`), and the Atlas who they are.
import { t } from '../i18n.ts'; // with its ending, for tools/engine-test.ts
import type { Fact, Profile, Section } from './profiles';

interface Parts { tags: HTMLElement; view: HTMLElement; dialog: HTMLDialogElement; title: HTMLElement; about: HTMLElement }
interface Hooks {
  /** What the Atlas has about somebody. */
  fetch: (id: string) => Promise<Profile>;
  /** The walk stops for the window. */
  before: () => void;
}
interface Seen { id: string; name: string; x: number; top: number; feet: number; far: number; /** Are they of the World Lore? */ lore: boolean }

/** So many names at once are enough to read. */
const MOST = 6;
/** How far from the middle somebody may be whom one looks at, in parts of the picture's width. */
const MIDDLE = 0.12;

export class Names {
  private el: Parts;
  private hooks: Hooks;
  private seen: Seen[] = [];
  private tags = new Map<string, HTMLButtonElement>();
  private asked = 0;

  constructor(el: Parts, hooks: Hooks) {
    [this.el, this.hooks] = [el, hooks];
  }

  /** Puts the names where the engine says that their owners are: once a picture. */
  show(known: string): void {
    if (!known && !this.seen.length) return;
    this.seen = known.split('\n').filter(Boolean).map((line) => {
      const [id, name, x, top, feet, far, lore] = line.split('\t');
      return { id, name, x: Number(x), top: Number(top), feet: Number(feet), far: Number(far), lore: lore === '1' };
    });
    const looked = this.looked();
    // Those of the novels have their names over them. Of everybody else one learns it by looking at them.
    const shown = this.seen.filter((s) => s.lore).slice(0, MOST);
    if (looked && !shown.includes(looked)) shown.push(looked);
    for (const [id, tag] of this.tags) if (!shown.some((s) => s.id === id)) { tag.remove(); this.tags.delete(id); }
    for (const s of shown) {
      const tag = this.tags.get(s.id) ?? this.tag(s);
      tag.style.left = `${(s.x * 100).toFixed(2)}%`;
      tag.style.top = `${(Math.max(0.04, s.top) * 100).toFixed(2)}%`;
      tag.toggleAttribute('data-looked', s === looked);
    }
  }

  private tag(s: Seen): HTMLButtonElement {
    const [tag, name, key] = [document.createElement('button'), document.createElement('span'), document.createElement('kbd')];
    tag.type = 'button';
    [name.textContent, name.translate] = [s.name, false];
    [key.className, key.textContent] = ['with-keys', 'I'];
    tag.title = t('who');
    tag.append(name, key);
    tag.addEventListener('click', () => void this.open(s.id, s.name));
    this.tags.set(s.id, tag);
    this.el.tags.append(tag);
    return tag;
  }

  /** Whom one looks at: the one nearest to the middle of the picture. */
  private looked(): Seen | undefined {
    const near = this.seen.filter((s) => Math.abs(s.x - 0.5) < MIDDLE && s.top < 0.75 && s.feet > 0.4);
    return near.sort((a, b) => Math.abs(a.x - 0.5) - Math.abs(b.x - 0.5))[0];
  }

  /** The key: whoever one looks at, or else the nearest. Says whether there was somebody. */
  ask(): boolean {
    const s = this.looked() ?? this.seen[0];
    if (s) void this.open(s.id, s.name);
    return !!s;
  }

  /** A click or a tap on somebody, at a spot of the page, or in the middle while the mouse is held. */
  hit(at?: [x: number, y: number]): boolean {
    const box = this.el.view.getBoundingClientRect();
    const [x, y] = at ? [at[0] - box.left, at[1] - box.top] : [box.width / 2, box.height / 2];
    const s = this.seen.find((p) => {
      const [top, feet] = [p.top * box.height, p.feet * box.height];
      // A finger is wider than somebody far away.
      return Math.abs(x - p.x * box.width) < (feet - top) * 0.2 + 12 && y > top - 12 && y < feet + 12;
    });
    if (s) void this.open(s.id, s.name);
    return !!s;
  }

  private async open(id: string, name: string): Promise<void> {
    const mine = ++this.asked;
    this.hooks.before();
    this.el.title.textContent = name;
    this.el.about.replaceChildren(words('p', t('fetching')));
    if (!this.el.dialog.open) this.el.dialog.showModal();
    try {
      const profile = await this.hooks.fetch(id);
      if (mine === this.asked) this.fill(profile);
    } catch (why) {
      console.error(why);
      if (mine === this.asked) this.el.about.replaceChildren(words('p', t('not-fetched')));
    }
  }

  private fill(p: Profile): void {
    if (p.name) this.el.title.textContent = p.name;
    const parts: HTMLElement[] = p.about.map((a) => said('p', a));
    parts.push(...p.sections.filter((s) => !s.spoils).flatMap(section));
    // What gives the story away stays closed until somebody opens it.
    const spoils = p.sections.filter((s) => s.spoils);
    if (spoils.length) {
      const closed = document.createElement('details');
      closed.append(words('summary', t('spoils')), ...spoils.flatMap(section));
      parts.push(closed);
    }
    if (!parts.length) parts.push(words('p', t('nothing-known')));
    this.el.about.replaceChildren(...parts);
    this.el.about.scrollTop = 0;
  }
}

function words(tag: string, says: string): HTMLElement {
  const el = document.createElement(tag);
  el.textContent = says;
  return el;
}

/** Somebody's words, in the language that they are in: some aren't translated yet. */
function said(tag: string, f: Fact): HTMLElement {
  const el = words(tag, f.says);
  if (f.lang !== document.documentElement.lang) [el.lang, el.dir] = [f.lang, f.lang === 'ar' ? 'rtl' : 'ltr'];
  return el;
}

/** Facts with a name are a list of names and what they are, and the others are lines. */
function section(s: Section): HTMLElement[] {
  const [named, lines] = [document.createElement('dl'), document.createElement('ul')];
  for (const f of s.facts) {
    if (f.name) named.append(said('dt', { ...f, says: f.name }), said('dd', f)); else lines.append(said('li', f));
  }
  return [lines, named].filter((el) => el.childElementCount);
}
