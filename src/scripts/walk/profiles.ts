// What the Atlas knows about somebody, as the profile window shows it. The Atlas has no profiles yet, so these are this
// walk's own words for them; when they come in others, `read` is the one thing here to change.

/** One thing about somebody: "Birthday", and when that is. Without a name it is a line of its own. */
export interface Fact { name?: string; says: string }
export interface Section { title: string; facts: Fact[]; /** It tells what happens in the novels. */ spoils?: boolean }
export interface Profile { name: string; /** Paragraphs. */ about: string[]; sections: Section[]; /** The language it is written in. */ lang: string }

const text = (v: unknown): string => (typeof v === 'string' ? v.trim() : typeof v === 'number' ? String(v) : '');
const list = (v: unknown): Record<string, unknown>[] => (Array.isArray(v) ? v.map((x) => (x && typeof x === 'object' ? x : { says: x }) as Record<string, unknown>) : []);

/** Takes a profile as it is written in a file. Whatever is empty is left out. */
export function read(file: unknown, lang: string): Profile {
  const p = (file ?? {}) as Record<string, unknown>;
  const fact = (f: Record<string, unknown>): Fact => ({ name: text(f.name) || undefined, says: text(f.says) });
  const sections = list(p.sections).map((s) => ({ title: text(s.title), facts: list(s.facts).map(fact).filter((f) => f.says), spoils: s.spoils === true }));
  return {
    name: text(p.name),
    about: (Array.isArray(p.about) ? p.about : [p.about]).map(text).filter(Boolean),
    sections: sections.filter((s) => s.facts.length),
    lang,
  };
}
