// What the Atlas knows about somebody, as the profile window shows it. For the people of the World Lore those are the
// words of husbandoutworld.com, in every language it has (people/profiles/ in the Atlas). For whom the Atlas made up,
// it is what they do and what they are like.

/** One thing about somebody: "Birthday", and when that is. Without a name it is a line of its own. */
export interface Fact { name?: string; says: string; /** The language it is written in. */ lang: string }
export interface Section { facts: Fact[]; /** It tells what happens in the novels. */ spoils?: boolean }
export interface Profile { name: string; /** Paragraphs. */ about: Fact[]; sections: Section[] }

/** people/profiles/en.json, and the same file in another language: only its words. */
export interface English { people: { id: string; name: string; lines: { id: string; kind: string; name?: string; text: string; spoiler?: true }[] }[] }
export interface Told { language: string; people: { id: string; name: string; names?: Record<string, string>; lines?: Record<string, string> }[] }

/** Somebody's profile. What isn't translated yet is in English. */
export function read(id: string, english: English, told?: Told): Profile | undefined {
  const [en, mine] = [english.people.find((p) => p.id === id), told?.people.find((p) => p.id === id)];
  if (!en) return undefined;
  type Line = English['people'][number]['lines'][number];
  const fact = (l: Line): Fact => {
    const says = mine?.lines?.[l.id];
    return { name: (says && mine?.names?.[l.id]) || l.name, says: says || l.text, lang: says ? told!.language : 'en' };
  };
  // The World Lore repeats some lines, such as somebody's height in two volumes: one of them is enough.
  const said = (l: Line): string => `${l.name ?? ''}: ${l.text}`;
  const lines = en.lines.filter((l, i) => en.lines.findIndex((m) => !!m.spoiler === !!l.spoiler && said(m) === said(l)) === i);
  const of = (which: (l: Line) => boolean): Fact[] => lines.filter((l) => l.text && which(l)).map(fact);
  return {
    name: mine?.name || en.name,
    about: of((l) => l.kind === 'public' && !l.spoiler),
    sections: [{ facts: of((l) => l.kind !== 'public' && !l.spoiler) }, { facts: of((l) => !!l.spoiler), spoils: true }].filter((s) => s.facts.length),
  };
}

/** One of those whom the Atlas made up, as people/towns/ has them. */
export interface Resident { region: string; who: number; name: string; race: string; born?: number; trade?: string; traits?: string[] }

/** What there is to say about them. `t` has the page's word for a word of the Atlas, or nothing. */
export function made(p: Resident, year: number, t: (key: string) => string | undefined): Profile {
  const lang = document.documentElement.lang || 'en';
  const slug = (word: string): string => word.toLowerCase().replace(/[^a-z0-9]+/g, '-');
  const word = (kind: string, of: string): [string, string] => { const known = t(`${kind}-${slug(of)}`); return known ? [known, lang] : [of, 'en']; };
  const fact = (name: string, [says, its]: [string, string]): Fact => ({ name: t(`about-${name}`), says, lang: its });
  const facts: Fact[] = [fact('race', word('race', p.race))];
  if (p.trade) facts.push(fact('trade', word('trade', p.trade)));
  if (p.born) facts.push(fact('age', [String(year - p.born), lang]));
  const traits = (p.traits ?? []).map((w) => word('trait', w));
  if (traits.length) facts.push(fact('traits', [traits.map(([says]) => says).join(', '), traits.some(([, l]) => l === 'en') ? 'en' : lang]));
  return { name: p.name, about: [{ says: t('about-made') ?? '', lang }], sections: [{ facts }] };
}
