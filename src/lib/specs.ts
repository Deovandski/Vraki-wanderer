// What the Tech Specs pages share (src/pages/tech-specs/): the specs in their order, checked, and the numbers over them.
// Numbers are counted at the build, never typed. From Vraki Atlas (its src/lib/specs.ts).
import fs from 'node:fs';
import path from 'node:path';
import { gzipSync } from 'node:zlib';
import { getCollection, type CollectionEntry } from 'astro:content';
import { REPO_URL } from './site';

export type Spec = CollectionEntry<'specs'>;

/** The headings of the list, in order. */
export const GROUPS: { id: Spec['data']['group']; title: string }[] = [
  { id: 'town', title: 'From the maps to a town' },
  { id: 'walk', title: 'In the walk' },
  { id: 'out', title: 'Checks, and this website' },
];

const DECISIONS = 'docs/decisions';
/** A decision by its number: its title, and its file on GitHub. */
export function decision(n: number): { title: string; href: string } {
  const file = fs.readdirSync(DECISIONS).find((f) => Number.parseInt(f, 10) === n);
  if (!file) throw new Error(`Tech Specs: there is no decision ${n} in ${DECISIONS}.`);
  const title = /^# \d+\. (.+)$/m.exec(fs.readFileSync(path.join(DECISIONS, file), 'utf8'))![1];
  return { title, href: `${REPO_URL}/blob/main/${DECISIONS}/${file}` };
}

/** Every spec in order. Stops the build on two with the same place, or on a file that isn't in the repository anymore. */
export async function specsInOrder(): Promise<Spec[]> {
  const all = (await getCollection('specs')).sort((a, b) => a.data.order - b.data.order);
  all.forEach((spec, i) => {
    if (i && all[i - 1].data.order === spec.data.order)
      throw new Error(`Tech Specs: ${all[i - 1].id} and ${spec.id} both have order ${spec.data.order}.`);
    for (const file of spec.data.sheet.code)
      if (!fs.existsSync(file)) throw new Error(`Tech Specs: ${spec.id} names ${file}, which isn't in the repository.`);
    spec.data.decisions.forEach(decision);
  });
  return all;
}

const ENGINE = 'engine';
/** Every Rust file of the engine, without what cargo makes. */
const rust = (): string[] =>
  fs.readdirSync(ENGINE)
    .flatMap((crate) => ['src', 'tests'].map((folder) => path.join(ENGINE, crate, folder)))
    .filter((folder) => fs.existsSync(folder))
    .flatMap((folder) => (fs.readdirSync(folder, { recursive: true }) as string[]).map((f) => path.join(folder, f)))
    .filter((f) => f.endsWith('.rs'))
    .map((f) => fs.readFileSync(f, 'utf8'));

/** The engine as a browser downloads it, in KB. Nothing when it isn't built yet (`npm run engine`). */
function download(): number | undefined {
  const built = 'public/engine/engine.json';
  if (!fs.existsSync(built)) return undefined;
  const { name } = JSON.parse(fs.readFileSync(built, 'utf8')) as { name: string };
  const bytes = [`${name}.js`, `${name}_bg.wasm`].map((f) => gzipSync(fs.readFileSync(path.join('public/engine', f))).length);
  return Math.round((bytes[0] + bytes[1]) / 1000);
}

/** How much there is of everything, counted now. */
export function counted(): { n: number; label: string }[] {
  const files = rust();
  const count = (what: RegExp): number => files.reduce((n, text) => n + (text.match(what)?.length ?? 0), 0);
  const folder = (f: string, fits: (name: string) => boolean): number => fs.readdirSync(f).filter(fits).length;
  const packed = 'public/world/places.json';
  const ready = fs.existsSync(packed)
    ? (JSON.parse(fs.readFileSync(packed, 'utf8')) as { places: { ready: boolean }[] }).places.filter((p) => p.ready).length
    : undefined;
  const all: { n: number | undefined; label: string }[] = [
    { n: ready, label: 'places one can walk in' },
    { n: folder('atlas/models/made', (f) => f.endsWith('.glb') && !f.endsWith('.light.glb')), label: 'models from the Atlas' },
    { n: count(/\n/g), label: 'lines of Rust' },
    { n: count(/#\[test\]/g), label: 'tests of the engine before every merge' },
    { n: download(), label: 'KB to download the engine' },
    { n: folder(DECISIONS, (f) => /^\d/.test(f)), label: 'decisions written down' },
    { n: folder('content/i18n', (f) => fs.statSync(path.join('content/i18n', f)).isDirectory()) + 1, label: 'languages' },
  ];
  return all.flatMap(({ n, label }) => (n === undefined ? [] : [{ n, label }]));
}

/** Text of a spec sheet or a reason as HTML: `code` between backticks, everything else as it is. */
export const inline = (text: string): string =>
  text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/`([^`]+)`/g, '<code translate="no">$1</code>');
