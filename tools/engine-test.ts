// Runs the built engine the way the walk page does, without a browser: `npm run engine:test`, after `npm run engine`.
// A canvas that only takes pictures stands in for the page's, so the processor paints. WebGL needs a real browser.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { gunzipSync, gzipSync } from 'node:zlib';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { parseHTML } from 'linkedom';
import type { Days, Wanderer, World } from '../src/scripts/walk/engine.ts';
import { Doorways } from '../src/scripts/walk/doorways.ts';
import { Names } from '../src/scripts/walk/names.ts';
import { made, read, type Fact, type Profile, type Resident } from '../src/scripts/walk/profiles.ts';
import { seen, toAtlas, toWalk } from '../src/scripts/walk/issue.ts';
import { read as readHeard, type Heard, type SoundList } from '../src/scripts/walk/sound.ts';
import { lines, pictureOf, toAtlasList, words as told, type Shot, type Spots, type Waypoint } from '../src/scripts/walk/waypoints.ts';

const PUBLIC = path.join(path.dirname(path.dirname(fileURLToPath(import.meta.url))), 'public');
const world = (file: string): string => fs.readFileSync(path.join(PUBLIC, 'world', file), 'utf8');

// The few things of a browser that the engine asks for.
let shown: Uint8ClampedArray = new Uint8ClampedArray();
class ImageData { data: Uint8ClampedArray; constructor(data: Uint8ClampedArray) { this.data = data; } }
class CanvasRenderingContext2D { putImageData(image: ImageData): void { shown = image.data.slice(); } }
class HTMLCanvasElement { width = 320; height = 200; getContext = (kind: string): unknown => (kind === '2d' ? new CanvasRenderingContext2D() : null); }
Object.assign(globalThis, { ImageData, CanvasRenderingContext2D, HTMLCanvasElement });

const { name } = JSON.parse(fs.readFileSync(path.join(PUBLIC, 'engine/engine.json'), 'utf8')) as { name: string };
const module = await import(pathToFileURL(path.join(PUBLIC, 'engine', `${name}.js`)).href);
const wasm = await module.default({ module_or_path: fs.readFileSync(path.join(PUBLIC, 'engine', `${name}_bg.wasm`)) });
const module_memory = (): number => (wasm.memory as WebAssembly.Memory).buffer.byteLength;
const index = JSON.parse(world('places.json')) as World;
/** Gives the engine a place's models, as the page does. */
const bring = (w: Wanderer, id: string): void => {
  const file = (name: string): Uint8Array => gunzipSync(fs.readFileSync(path.join(PUBLIC, 'world/models/made', `${name}.gz`)));
  for (const m of index.places.find((p) => p.id === id)?.models ?? []) w.bring(JSON.stringify(m), file(m.file), m.light && file(m.light.file));
  for (const m of index.places.find((p) => p.id === id)?.folk ?? []) w.meet(m.id, file((m.light ?? m).file));
  for (const m of index.ride) w.bring(JSON.stringify(m), file((m.light ?? m).file), undefined);
};
const make = (webgl: boolean): Wanderer => new module.Wanderer(new HTMLCanvasElement(), webgl, world('drafts/scenery.json'), world('drafts/pixel.json'), world('country.json'), 2026, 360);

assert.throws(() => make(true), 'without WebGL 2 the engine says so, and the page takes the other painter');
const w = make(false);
w.spread(world('land.json'), world('heights.json'));
const colours = (): number => new Set(new Uint32Array(shown.buffer)).size;

for (const id of ['cocona-island', 'cliffbay', 'sanbi', 'unnamed-16']) {
  const place = index.places.find((p) => p.id === id);
  assert.ok(place?.ready, `${id} is packed`);
  const started = performance.now();
  w.open(world(`drafts/layouts/${id}.json`), place.picture ? world(`views/${id}.json`) : undefined, undefined, () => performance.now());
  w.paint();
  assert.equal(shown.length, 320 * 200 * 4);
  assert.ok(colours() > 20, `${id} is more than sky: ${colours()} colours`);
  const [x, z] = w.at();
  let far = 0;
  for (let way = 0; way < 4 && far < 1; way++) { // one of the four ways is open
    for (let i = 0; i < 60; i++) w.go(1 / 60, 1, 0, 0, false);
    const [a, b] = w.at();
    far = Math.max(far, Math.hypot(a - x, b - z));
    w.look(Math.PI / 2, 0);
  }
  assert.ok(far > 1 && far < 12, `${id}: one walks ${far} m in a few seconds`);
  const lines = w.debug().trimEnd().split('\n').map((l) => l.split('\t'));
  assert.ok(lines.every((l) => l.length === 3), 'every line of the debug screen has a side, a name and words');
  const file = lines.find((l) => l[1] === 'file')?.[2];
  assert.match(file ?? '', /^drafts\/[a-z0-9/-]+\.json(#L\d+)?$/, `${id} is traced to a file of the Atlas`);
  assert.equal(w.on_picture().length, place.picture ? 3 : 0);
  assert.ok(w.ground_map().length > 8);
  console.log(`${id}: raised, painted, walked ${far.toFixed(1)} m, looked at ${file}, ${Math.round(performance.now() - started)} ms`);
}

// Somebody chooses other graphics: a finer picture, and how far one sees. What they don't choose stays.
{
  const w = make(false);
  w.open(world('drafts/layouts/cocona-island.json'), undefined, undefined, () => performance.now());
  const line = (name: string): string | undefined => w.debug().split('\n').find((l) => l.split('\t')[1] === name)?.split('\t')[2];
  w.paint();
  const usual = shown;
  assert.equal(line('people')?.split(' within ')[1], '160 m');
  for (const [lines, people] of [[400, 80], [200, 160]]) {
    w.graphics(lines, 1260, people, 1, 8);
    w.resize(lines * 1.6);
    w.paint();
    assert.equal(shown.length, lines * 1.6 * lines * 4, `a picture of ${lines} lines`);
    assert.equal(line('picture'), `${lines * 1.6} x ${lines}`);
    assert.equal(line('people')?.split(' within ')[1], `${people} m`);
  }
  assert.deepEqual(shown, usual, 'and back to the same picture');
  w.extras(0);
  assert.throws(() => w.extras(1), 'only a graphics card has extras');
  w.graphics(5, 9e9, -1, NaN, 0);
  w.resize(160);
  w.paint();
  assert.equal(shown.length, 160 * 100 * 4, 'nobody gets a picture without lines');
}

// Whom one can know by name has a name over them, and a window with what is known.
{
  const people = world('people/towns/sanbi.json');
  w.know(people);
  w.open(world('drafts/layouts/sanbi.json'), world('views/sanbi.json'), undefined, () => performance.now());
  assert.ok(w.enter_view('sanbi-castle-2', 'monarchy-office'), 'one stands in the office of the monarchy');
  const known = w.known();
  const [id, who, x, top, feet, far, lore] = known.split('\n').find((l) => l.startsWith('neferteri'))?.split('\t') ?? [];
  assert.deepEqual([id, who, lore], ['neferteri-sanbi-royal', 'Neferteri Sanbi Royal', '1'], known);
  assert.ok(Math.abs(Number(x) - 0.5) < 0.4 && Number(top) < 0.55 && Number(feet) > 0.5 && Number(far) < 12, `she is ahead: ${known}`);
  w.look(Math.PI, 0);
  assert.ok(!w.known().includes(id), 'and not behind one\'s back');
  // An address can name somebody, as the front page's does.
  const { pictures } = JSON.parse(fs.readFileSync(path.join(PUBLIC, '../src/data/pictures.json'), 'utf8')) as { pictures: { town: string; spot?: (string | number)[] }[] };
  const met = pictures.filter((p) => typeof p.spot?.[0] === 'string').map((p) => { assert.equal(p.town, 'sanbi'); return String(p.spot![0]).replace(/^who\//, ''); });
  assert.ok(met.includes(id));
  for (const one of met) {
    assert.ok(w.stand_before(one), `${one} is in town`);
    const near = w.known().split('\n').find((l) => l.startsWith(`${one}\t`))?.split('\t') ?? [];
    assert.ok(Math.abs(Number(near[2]) - 0.5) < 0.1 && Number(near[5]) < 2.5, `one looks at ${one}: ${near}`);
  }
  assert.ok(!w.stand_before('nobody'));

  const { document } = parseHTML('<html lang="en"><body><div id="tags"></div><div id="view"></div><dialog><h2></h2><section></section></dialog><div id="ui-strings"></div></body></html>');
  Object.assign(globalThis, { document, CSS: { escape: (v: string) => v } });
  const $ = (what: string): HTMLElement => document.querySelector(what)!;
  const dialog = $('dialog') as HTMLDialogElement;
  dialog.showModal = () => dialog.setAttribute('open', '');
  $('#view').getBoundingClientRect = () => ({ left: 0, top: 0, width: 960, height: 600 }) as DOMRect;
  const [english, german] = ['en', 'de'].map((l) => JSON.parse(world(`people/profiles/${l}.json`)));
  const [en, de] = [read(id, english)!, read(id, english, german)!];
  assert.equal(en.name, who);
  const all = (p: Profile): Fact[] => [...p.about, ...p.sections.flatMap((s) => s.facts)];
  assert.ok(all(en).length > 8 && all(en).length === all(de).length, 'every line is there in both languages');
  assert.ok(all(de).some((f) => f.lang === 'de') && all(en).every((f) => f.lang === 'en'));
  for (const p of english.people) {
    const spoilers = new Set(p.lines.filter((l: { spoiler?: true }) => l.spoiler).map((l: { name?: string; text: string }) => `${l.name}: ${l.text}`)).size;
    const profile = read(p.id, english)!;
    assert.equal(profile.sections.find((s) => s.spoils)?.facts.length ?? 0, spoilers, `${p.id}: what gives the story away is apart`);
    assert.ok(!/\bvol(ume)?s?\.? ?4\b/i.test(JSON.stringify(profile)), `${p.id}: volume 4 isn't out`);
    const lines = all(profile).map((f) => `${f.name}: ${f.says}`);
    assert.equal(new Set(lines).size, lines.length, `${p.id}: nothing is said twice`);
  }
  let stopped = 0;
  const names = new Names({ tags: $('#tags'), view: $('#view'), dialog, title: $('h2'), about: $('section') }, { fetch: async () => en, before: () => stopped++ });
  const at = (id: string, x: number, lore: number): string => `${id}\t${id}\t${x}\t0.4\t0.8\t5\t${lore}`;
  names.show([at('ann', 0.5, 1), at('bob', 0.2, 1), at('cid', 0.8, 0)].join('\n'));
  const tags = (): (string | null)[] => [...document.querySelectorAll('#tags button span')].map((e) => e.textContent);
  assert.deepEqual(tags(), ['ann', 'bob'], 'only those of the novels have their name over them');
  assert.ok($('#tags button').hasAttribute('data-looked'));
  names.show(at('cid', 0.52, 0));
  assert.deepEqual(tags(), ['cid'], 'unless one looks at them');
  assert.ok(!names.hit([5, 5]) && !stopped, 'a click beside them is none on them');
  assert.ok(names.hit(), 'a click in the middle is');
  await new Promise((done) => setTimeout(done));
  assert.equal(stopped, 1);
  const about = $('section');
  assert.equal(about.querySelectorAll('dd, li, p').length, all(en).length);
  assert.equal(about.querySelectorAll('details dd, details li').length, en.sections.find((s) => s.spoils)!.facts.length, 'what gives the story away is closed');
  assert.ok(!about.querySelector('details')!.hasAttribute('open'));

  // Whom the Atlas made up has a window too, in the page's words.
  const page = fs.readFileSync(path.join(PUBLIC, '../src/pages/walk.astro'), 'utf8');
  const words = (key: string): string | undefined => new RegExp(`data-k="${key}">([^<]+)<`).exec(page)?.[1];
  const roster = JSON.parse(people) as { year: number; places: { people: Resident[] }[] };
  for (const p of roster.places[0].people) {
    const facts = made(p, roster.year, words).sections[0].facts;
    assert.ok(facts.length >= 3 && facts.every((f) => f.name && f.says && f.lang === 'en'), p.name);
    for (const key of [`race-${p.race}`, ...(p.traits ?? []).map((t) => `trait-${t.replace(/[^a-z]+/g, '-')}`)]) assert.ok(words(key), `the page has no word for ${key}`);
  }
  names.show('');
  assert.equal($('#tags').childElementCount, 0);

  // Every door that is near has an icon before it, with an X where one can't go in.
  const layer = $('#tags');
  const doorways = new Doorways(layer);
  const icons = (): string[] => [...layer.querySelectorAll('i')].map((i) => `${i.style.left} ${i.style.opacity} ${['data-goes', 'data-near'].filter((a) => i.hasAttribute(a)).join(' ')}`);
  doorways.show('0.5\t0.4\t2\t1\n0.25\t0.4\t12\t0');
  assert.deepEqual(icons(), ['50.00% 1.00 data-goes data-near', '25.00% 0.50 ']);
  doorways.show(Array(9).fill('0.5\t0.4\t5\t0').join('\n'));
  assert.deepEqual(icons(), Array(4).fill('50.00% 1.00 '), 'four at once are enough');
  doorways.show('');
  assert.deepEqual(icons(), []);
  console.log(`sanbi: met ${who} in the castle, ${far} m away, and read the profile`);
}

// One walks out of a town and into the next one, and nothing is opened anew on the way.
{
  const files = (id: string): [string, string | undefined] => [world(`drafts/layouts/${id}.json`), index.places.find((p) => p.id === id)?.picture ? world(`views/${id}.json`) : undefined];
  const w = make(false);
  w.spread(world('land.json'), world('heights.json'));
  w.open(...files('fork-point'), undefined, () => performance.now());
  assert.ok(!w.outside() && w.place() === 'fork-point');
  w.stand(225, 92, Math.PI / 2);
  let [step, there, slow, rises] = [0, false, 0, 0];
  const day = w.day();
  for (; step < 60 * 90 && w.place() === 'fork-point'; step++) {
    const started = performance.now();
    w.go(1 / 60, 1, 0, 0, true);
    slow = Math.max(slow, performance.now() - started);
    rises += Number(w.debug().includes('\ton its way\tforway'));
    if (step % 30) continue;
    w.paint();
    there ||= w.outside();
    const next = w.wants();
    if (next) w.prepare(...files(next), () => performance.now());
  }
  assert.equal(w.place(), 'forway', `one is still at ${w.place()} after ${step / 60} seconds`);
  assert.ok(there && w.outside(), 'the land is between the two');
  assert.ok(rises > 50, `Forway rises a little in every frame, in ${rises} of them`);
  const [x, z] = w.at();
  assert.ok(x < -4000 && Math.abs(z) < 2000, `one comes to Forway from the west: ${x}, ${z}`);
  assert.ok(w.day() - day <= 1, 'one circle at the most');
  assert.equal(w.land_map(...w.on_land().slice(0, 2) as unknown as [number, number], 7, 170, 120).length, 8 + 170 * 120 * 4);
  // The small map shows the way from the one town to the other, and how much of it is behind one.
  const trip = w.trip().split('\t');
  assert.deepEqual(trip.slice(0, 2), ['fork-point', 'forway']);
  assert.ok(Number(trip[2]) > Number(trip[3]) / 3 && Number(trip[2]) < Number(trip[3]), `one is ${trip[2]} of ${trip[3]} m on the way`);
  assert.ok(w.trip_line().length === 4 && w.towns().split('\n').length === index.places.filter((p) => p.ready).length);
  assert.match(w.debug(), /\tland\tsquare \d+, \d+/);
  for (let i = 0; i < 60 * 40; i++) w.go(1 / 60, 1, 0, 0, true);
  assert.ok(!w.outside(), 'and into the town');
  assert.equal(w.trip(), '', 'there one is on no trip');
  w.paint();
  assert.ok(colours() > 20);
  console.log(`fork-point to forway: ${(step / 60).toFixed(0)} seconds of running, Forway rose in ${rises} frames, the slowest took ${slow.toFixed(1)} ms`);
}

// A sign is in the Vraki script, and whoever looks at it gets the page's words for it.
{
  const page = fs.readFileSync(path.join(PUBLIC, '../src/pages/walk.astro'), 'utf8');
  w.open(world('drafts/layouts/freeish.json'), world('views/freeish.json'), undefined, () => performance.now());
  const looking = (x: number, z: number, degrees: number): string => { w.stand(x, z, (degrees * Math.PI) / 180); return w.sign(); };
  assert.equal(looking(-948, 602, 65), 'sign-carbeyland');
  assert.ok(page.includes(`data-k="${w.sign()}"`), 'the page has words for the sign');
  assert.equal(looking(-948, 602, 65 + 180), '', 'behind one\'s back there is nothing to read');
  assert.equal(looking(722, -133, -1), 'sign-greenbread-farming-guild');
  assert.ok(w.visit('fishmonger-1'), 'the map leads to a shop');
  assert.equal(w.sign(), 'kind-fishmonger', 'its board says what it is');
  assert.ok(page.includes('data-k="kind-fishmonger"'));
}

// Out on the land a signpost says where each of its roads leads and how many days that is, and the page has the names.
{
  const page = fs.readFileSync(path.join(PUBLIC, '../src/pages/walk.astro'), 'utf8');
  const land = JSON.parse(world('land.json')) as { sites: { id: string; at: number[] }[]; circles: { id: number; at: number[] }[] };
  w.open(world('drafts/layouts/forway.json'), undefined, undefined, () => performance.now());
  const from = land.sites.find((s) => s.id === 'forway')!.at;
  const read = new Set<string>();
  for (const id of [114, 129, 134]) {
    const [x, z] = land.circles.find((c) => c.id === id)!.at.map((v, i) => (v - from[i]) * 26.9);
    for (let turn = 0; turn < 12; turn++) {
      w.stand(x, z, (turn * Math.PI) / 6);
      w.paint();
      // A wagon that waits there has its name on it too.
      for (const line of w.sign().split('\n').filter((l) => l.includes('\t'))) read.add(line);
    }
  }
  assert.ok(read.has('sanbi\t3') && read.has('blocked-road-inn\t0'), `the signposts: ${[...read].join(', ')}`);
  for (const line of read) {
    const [to, days] = line.split('\t');
    assert.ok(index.places.some((p) => p.id === to) || page.includes(`data-k="sign-${to.replace(/-\d+$/, '')}"`), `the page has a name for ${to}`);
    assert.match(days, /^\d+$/);
  }
}

// One gets on a wagon beside the road or a boat at a dock, looks around while it goes, and gets off in the next town.
{
  const files = (id: string): [string, string | undefined] => [world(`drafts/layouts/${id}.json`), index.places.find((p) => p.id === id)?.picture ? world(`views/${id}.json`) : undefined];
  const page = fs.readFileSync(path.join(PUBLIC, '../src/pages/walk.astro'), 'utf8');
  const w = make(false);
  w.spread(world('land.json'), world('heights.json'));
  w.open(...files('forway'), undefined, () => performance.now());
  w.stand(2723, -3460, 0);
  assert.equal(w.door(), 'board', 'a wagon waits north of Forway');
  const goes = w.rides().split('\n').map((l) => l.split('\t'));
  assert.equal(goes[0].join(), 'bahyum,9,45', `it goes to ${goes[0].join()} first`);
  assert.ok(goes.every(([id]) => index.places.some((p) => p.id === id)), 'the page has a name for each of them');
  assert.ok(!w.board('sanbi'), 'it goes nowhere else');
  assert.ok(w.board('bahyum') && w.rides_to() === 'bahyum');
  assert.equal(w.purse(), undefined, 'the purse never gets empty');
  assert.match(w.trip(), /^forway\tbahyum\t/);
  for (let i = 0; i < 60 * 25; i++) w.go(1 / 60, 1, 1, 0, false);
  const before = w.at();
  assert.ok(Math.hypot(before[0] - 2723, before[1] + 3460) > 100, 'it drives by itself');
  assert.equal(w.winga(), 'no sky', 'nobody gets on a Big Winga while they sit on a wagon');
  assert.equal(w.door(), 'leave');
  assert.ok(w.use_door() && !w.rides_to(), 'one gets off');
  w.go(1 / 60, 0, 0, 0, false);
  assert.ok(Math.hypot(w.at()[0] - before[0], w.at()[1] - before[1]) < 12, 'right beside it');
  for (const k of ['door-board', 'door-leave', 'ride-to', 'ride-there', 'pearls', 'paid']) assert.ok(page.includes(`data-k="${k}"`), k);

  // Whom one meets: a trader comes to rest beside the circle before evening, without a jump on the way.
  const near = () => {
    const line = w.debug().split('\n').find((l) => l.includes('on the road')) ?? '';
    const told = /near, (trader|patrol) .* (\d+) m away/.exec(line);
    return told ? { who: told[1], far: Number(told[2]) } : undefined;
  };
  const hour = () => {
    const [h, m] = w.time().split(':').map(Number);
    return h + m / 60;
  };
  w.stand(4570, 1842, 0);
  w.pass((17.5 - hour() + 24) % 24);
  w.go(1 / 60, 0, 0, 0, false);
  // One leaves on three days in ten.
  let nights = 0;
  for (; nights < 20 && !(near()?.who === 'trader' && near()!.far < 40); nights++) {
    w.pass(24);
    w.go(1 / 60, 0, 0, 0, false);
  }
  assert.ok(nights < 20, 'a trader rests at the circle on one of twenty evenings');
  let last = near()!.far;
  for (let i = 0; i < 60 * 20; i++) {
    w.go(1 / 60, 0, 0, 0, false);
    const now = near()?.far ?? 999;
    assert.ok(Math.abs(now - last) < 3, `somebody jumps from ${last} to ${now} m`);
    last = now;
  }

  w.open(...files('deltacross'), undefined, () => performance.now());
  w.stand(-125, -1262, 0);
  assert.equal(w.door(), 'board', 'a boat lies at Deltacross');
  assert.ok(w.board('minala'));
  const day = w.day();
  let [step, slow] = [0, 0];
  for (; step < 60 * 400 && w.rides_to(); step++) {
    const started = performance.now();
    w.go(1 / 60, 0, 0, 0, true);
    slow = Math.max(slow, performance.now() - started);
    const next = step % 30 ? '' : w.wants();
    if (next) w.prepare(...files(next), () => performance.now());
  }
  assert.equal(w.place(), 'minala', `one is at ${w.place()} after ${(step / 60).toFixed(0)} seconds`);
  assert.equal(w.day() - day, 3, 'a day for every circle');
  assert.ok(!w.outside(), 'one stands on its shore');
  console.log(`deltacross to minala: ${(step / 60).toFixed(0)} seconds by boat, the slowest frame took ${slow.toFixed(1)} ms`);
}

assert.throws(() => w.open('{"format": 99}', undefined, undefined, () => 0), /format 99/, 'a file in a new format is refused in words');
w.paint(); // and the engine goes on
// The start screen says how much one press loads. GitHub Pages sends everything but pictures packed.
const says = Number(/Sends about (\d+) KB/.exec(fs.readFileSync(path.join(PUBLIC, '../src/pages/walk.astro'), 'utf8'))![1]);
const loads = [`engine/${name}.js`, `engine/${name}_bg.wasm`, ...['places.json', 'country.json', 'land.json', 'heights.json', 'drafts/scenery.json', 'drafts/pixel.json', 'drafts/layouts/sanbi.json', 'people/towns/sanbi.json', 'views/sanbi.json', 'views/pixel/sanbi.png', ...index.places.find((p) => p.id === 'sanbi')!.models!.flatMap((m) => [m.file, m.light!.file]).map((f) => `models/made/${f}.gz`), ...[...index.ride, ...index.places.find((p) => p.id === 'sanbi')!.folk!].map((m) => `models/made/${m.light!.file}.gz`)].map((f) => `world/${f}`)]
  .map((f) => ({ f, bytes: fs.readFileSync(path.join(PUBLIC, f)) }))
  .reduce((sum, { f, bytes }) => sum + (/\.(png|gz)$/.test(f) ? bytes : gzipSync(bytes)).length, 0) / 1000;
assert.ok(Math.abs(loads / says - 1) < 0.1, `one press loads ${loads.toFixed(0)} KB, and the walk page says ${says}`);
console.log(`one press loads ${loads.toFixed(0)} KB, and the page says ${says}`);

// What every visitor loads first: Sanbi, with its fountain in front and the castle behind that.
// The fountain is the Atlas's own model of it.
const started = performance.now();
bring(w, 'sanbi');
w.open(world('drafts/layouts/sanbi.json'), world('views/sanbi.json'), 'sanbi-sanbi-castle', () => performance.now());
w.paint();
const took = performance.now() - started;
assert.match(w.debug(), /\titem\tsanbi-sanbi-fountain\n/);
assert.match(w.debug(), /\tclock\t1\d:\d\d, day 1, Adrian 81st, 1039 A\.G\.\n/);
assert.match(w.debug(), /\tweather\t(clear|cloudy|rain|storm|fog|snow)( and fog)?, -?\d+ °C, \d+% humid\n/);
// One hears the fountain, and every sound that the engine names is one that the page can play.
{
  const all = world('sounds/sounds.json');
  const list = JSON.parse(all) as SoundList;
  assert.equal(w.heard(), '', 'without its sounds the engine is silent');
  w.hears(all);
  const heard: Heard[] = [];
  for (let n = 0; n < 60 * 20; n++) {
    w.go(1 / 60, n % 600 < 300 ? 1 : 0, 0, 0.3, false);
    if (n % 4 === 0) heard.push(...w.heard().split('\n').filter(Boolean).map((l) => readHeard(l)!));
  }
  assert.ok(heard.some((h) => h.on === 'fountain-0') && heard.some((h) => h.sound === 'step-stone'), 'the fountain, and steps on cobblestones');
  for (const h of heard) {
    const listed = list.sounds.find((s) => s.id === h.sound);
    assert.ok(listed && (h.on === undefined ? listed.takes![h.take] : listed.loop) && h.gain > 0 && h.gain <= 1 && Math.abs(h.side) <= 1, JSON.stringify(h));
    assert.ok(fs.existsSync(path.join(PUBLIC, 'world/sounds', listed.file)), listed.file);
  }
  console.log(`one hears ${new Set(heard.map((h) => h.sound)).size} different sounds in 20 seconds at Sanbi's fountain`);
  w.open(world('drafts/layouts/sanbi.json'), world('views/sanbi.json'), 'sanbi-sanbi-castle', () => performance.now());
  w.paint();
}
// A report about the fountain: the Atlas's form with its fields filled in, and this repository's own.
const here = 'https://example.com/walk/#sanbi@378.0,173.5,0';
const form = new URL(toAtlas(seen(w.debug()), index.atlas, here)).searchParams;
const fields = fs.readFileSync(path.join(PUBLIC, '../atlas/version.json'), 'utf8');
assert.ok(fields.includes(index.atlas.commit));
assert.equal(form.get('template'), 'change-request.yml');
assert.equal(form.get('title'), 'Sanbi: ');
assert.match(form.get('where')!, /^Sanbi \(sanbi\), x \d+\.\d, y \d+\.\d$/);
assert.match(form.get('issue')!, /`sanbi-sanbi-fountain`[^]*\/blob\/[0-9a-f]{40}\/drafts\/layouts\/sanbi\.json#L\d+[^]*sanbi@378/);
const ours = toWalk(seen(w.debug()), index.atlas, here, 'https://github.com/Deovandski/Vraki-wanderer');
assert.match(new URL(ours).searchParams.get('body')!, /\*\*Painter:\*\* software[^]*\*\*Atlas:\*\* [0-9a-f]{7} of \d{4}-/);
assert.ok(ours.length < 6000, 'GitHub takes no address that is much longer');
assert.match(new URL(ours).searchParams.get('body')!, /\*\*Facing:\*\* [^]*<details>[^]*\nin the layout: [^]*<\/details>/);
assert.ok(shown[2] > shown[1] && shown[1] > shown[0], 'the sky is blue by day');
assert.match(w.debug(), /\twind\t(calm|\d+ km\/h from the (north|south)?(east|west)?)\n/);
console.log(`Sanbi's weather: ${/\tweather\t(.*)/.exec(w.debug())?.[1]}, wind ${/\twind\t(.*)/.exec(w.debug())?.[1]}`);
const own = shown;
assert.ok(w.show_weather('storm'));
w.paint();
assert.ok(own.some((v, i) => v !== shown[i]), 'a storm looks different');
assert.equal(w.show_weather(''), false);
w.pass(14);
// A clear night, since fog hides the moon.
assert.ok(w.show_weather('clear'));
w.paint();
assert.ok(shown[1] > 1.5 * shown[2] && shown[1] > 1.5 * shown[0], 'and has the green of the moon at night');
assert.equal(w.show_weather(''), false);
w.pass(10);
const memory = (module_memory() / 2 ** 20).toFixed(0);
console.log(`Sanbi, where every walk begins: on the screen in ${Math.round(took)} ms, with ${memory} MB of memory.`);
// The day of this test is in winter. Its moon is behind us, so the clock may go on by a year. Four times the next season is that season again, a year later.
const season = (): string => /\tseason\t(.*)/.exec(w.debug())![1];
assert.match(season(), /^winter, \d+% white$/);
w.paint();
const winter = shown;
assert.ok(w.show_season('fall'));
w.paint();
assert.ok(winter.some((v, i) => v !== shown[i]), 'fall looks different');
assert.equal(w.show_season(''), false);
const year = ['spring', 'summer', 'fall', 'winter'].map((name) => {
  w.next_season();
  w.paint();
  assert.ok(season().startsWith(`${name}, `), `${season()} and not ${name}`);
  return shown;
});
assert.equal(new Set(year.map((p) => Buffer.from(p).toString('base64'))).size, 4);
console.log(`the four seasons of Sanbi: back in ${season()}`);
const boat = index.places.find((p) => p.id === 'cocona-island')!.leads![0];
w.open(world('drafts/layouts/cocona-island.json'), world('views/cocona-island.json'), boat, () => 0);
assert.match(w.near(), /\tboat\t/, `who comes from ${boat} arrives by boat`);
const [x, z] = w.at();
w.stand(1e6, 1e6, 0);
assert.deepEqual([...w.at()].slice(0, 2), [x, z], 'nobody stands outside of the world');
// Gandew is drawn from the front. Its three steps are rings here, and every spot still has its place in the drawing.
w.open(world('drafts/layouts/gandew.json'), world('views/gandew.json'), undefined, () => 0);
const drawn = (JSON.parse(world('views/gandew.json')) as { points: { id: string; at: [number, number] }[] }).points;
for (const [id, , kind, u, v] of w.spots().trimEnd().split('\n').map((l) => l.split('\t'))) {
  assert.ok(w.visit(id), `one can go to ${id}`);
  w.paint();
  const at = drawn.find((p) => p.id === id)?.at;
  if (kind !== 'level' && kind !== 'hall') assert.ok(at && Math.hypot(Number(u) - at[0], Number(v) - at[1]) < 26, `${id} is at ${u}, ${v} and drawn at ${at}`);
}
// Inside the mountain, straight ahead, is an elevator to the next step.
assert.ok(w.visit('inside-level-1'));
const below = w.at();
let words = '';
for (let n = 0; n < 60 && Math.hypot(w.at()[0] - below[0], w.at()[1] - below[1]) < 60; n++) {
  words = w.near() || words;
  w.go(0.25, 1, 0, 0, false);
}
w.paint();
assert.match(words, /^\tMid Gandew\televator\t/);
assert.ok(Math.hypot(w.at()[0] - below[0], w.at()[1] - below[1]) > 60, 'the elevator goes somewhere');
console.log('gandew: took the elevator from Low Gandew to Mid Gandew');
// Into the embassy of Sanbi, and up its stairs. The map still shows the embassy then.
w.open(world('drafts/layouts/sanbi.json'), world('views/sanbi.json'), 'sanbi-sanbi-embassy', () => 0);
w.stand(w.at()[0], w.at()[1], w.at()[2] + Math.PI);
const within = () => w.debug().includes('drafts/sides.json');
for (let n = 0; n < 60 && w.door() !== 'open'; n++) w.go(0.1, 1, 0, 0, false);
assert.ok(!within(), 'nobody walks through a shut door');
assert.ok(w.use_door(), 'its door is before one');
assert.ok(within(), `one can go into the embassy, from ${w.at().join(' ')}`);
w.paint();
const hall = w.at();
const onMap = w.on_picture();
for (let n = 0; n < 5; n++) w.go(0.1, 0, 1, 0, false);
for (let n = 0; n < 100 && Math.abs(w.at()[0] - hall[0]) < 1000; n++) w.go(0.1, 1, 0, 0, false);
assert.ok(Math.abs(w.at()[0] - hall[0]) > 1000, `the stairs go up, from ${hall.join(' ')} by ${w.at().join(' ')}: ${w.near()}`);
assert.ok(Math.hypot(w.on_picture()[0] - onMap[0], w.on_picture()[1] - onMap[1]) < 30, 'the map shows the embassy');
w.paint();
console.log('sanbi: climbed the stairs of the embassy');
// Where a picture of the novels was taken: near it, then the spot in the Atlas's own numbers, and back from those alone.
{
  const all = (JSON.parse(world('world/waypoints.json')) as { waypoints: Waypoint[] }).waypoints;
  assert.ok(all.every((p) => p.volume <= 3 && index.places.some((o) => o.id === p.place && o.ready) === (p.place !== null)), 'every picture with a place is of one that one can walk in');
  w.open(world('drafts/layouts/sanbi.json'), world('views/sanbi.json'), undefined, () => 0);
  const spots: Spots = {};
  let far = 0;
  for (const p of all.filter((o) => o.place === 'sanbi')) {
    const there = p.view && w.enter_view(p.view, p.room ?? '');
    if (p.room) assert.ok(there, `one can go to ${p.view}, ${p.room}`);
    if (!there && p.near) assert.ok(w.visit(p.near), `one can go near ${p.id}`);
    w.go(0.3, 0.6, 0, 0.7, false);
    w.tilt(12);
    const shot = JSON.parse(w.shot()) as Shot;
    assert.ok(shot.place === 'sanbi' && shot.at.every(Number.isFinite) && shot.bearing >= 0 && shot.bearing < 360 && shot.pitch === 12 && shot.fov > 40, w.shot());
    const [x, z, yaw] = w.at();
    spots[p.id] = { ...shot, stand: [x, z, yaw] };
    w.visit('sanbi-sanbi-fountain');
    assert.ok(w.stand_at(shot.view, shot.room ?? '', ...shot.at, shot.bearing, shot.pitch), `one can stand at ${w.shot()}`);
    // Of a building that is cut open the Atlas has no depth.
    if (shot.view !== 'embassy') far = Math.max(far, Math.hypot(w.at()[0] - x, w.at()[1] - z));
    assert.equal((JSON.parse(w.shot()) as Shot).pitch, 12);
  }
  assert.ok(far < 0.05, `the spot is the same one: ${far} m`);
  const list = JSON.parse(lines(all, spots)) as Record<string, unknown>[];
  assert.equal(list.length, Object.keys(spots).length);
  assert.deepEqual(Object.keys(list[0]), ['id', 'place', 'view', 'room', 'at', 'eye', 'bearing', 'pitch', 'fov']);
  const few = new URL(toAtlasList(all, { [all[0].id]: spots[all[0].id] }, index.atlas));
  assert.match(few.searchParams.get('issue')!, /"id":"vol-1-0-1"/);
  assert.ok(toAtlasList(all, spots, index.atlas).length < 7000, 'GitHub takes no address that is much longer');
  assert.match(pictureOf(all[0]), /^https:\/\/raw\.githubusercontent\.com\/[^ #?]+\/Vol1\/0_1\.png$/);
  assert.match(told(all[0]), /^Prologue, /);
  assert.equal(w.stand_at('tolerideme-castle', '', 0, 0, 0, 0), false);
  console.log(`the novels' pictures: ${list.length} of ${all.length} are of Sanbi, and each spot is found again within ${(far * 100).toFixed(1)} cm`);
}
// Up in a tower of the castle a report says which floor that is and how high, although all floors lie on the same ground.
{
  w.open(world('drafts/layouts/sanbi.json'), world('views/sanbi.json'), undefined, () => 0);
  assert.ok(w.stand_at('sanbi-castle-southeast-3', 'common', 300, 110, 145, 0));
  const up = new URL(toWalk(seen(w.debug()), index.atlas, here, 'https://github.com/Deovandski/Vraki-wanderer'));
  const body = up.searchParams.get('body')!;
  assert.match(body, /\*\*Position:\*\* .*, 8 up\n- \*\*Floor:\*\* \S+southeast-3 \(.+\), 8\.0 m up, feet 0\.00 m over it\n- \*\*On the plan:\*\* [\d.]+, [\d.]+ of sanbi-castle-southeast-3\n/);
  assert.ok(up.href.length < 6000, 'GitHub takes no address that is much longer');
}
// On the back of a Big Winga over the castle, and down again.
w.open(world('drafts/layouts/sanbi.json'), world('views/sanbi.json'), undefined, () => 0);
const ground = w.at();
const height = (): number => Number(/\tposition\t.*, (\d+) up\n/.exec(w.debug())?.[1] ?? 0);
assert.equal(w.flies(), false);
assert.equal(w.winga(), 'rides');
for (let n = 0; n < 100; n++) w.go(0.05, 0, 0, 0, false);
assert.ok(height() >= 3 && height() < 6, `it floats: ${height()} m`);
for (let n = 0; n < 100; n++) w.go(0.05, 0, 0, 0, false, 1);
assert.ok(height() > 25, `it goes up: ${height()} m`);
w.paint();
assert.ok(colours() > 40, `one sees the town from up there: ${colours()} colours`);
let slowest = 0;
for (let n = 0; n < 160; n++) {
  const before = performance.now();
  w.go(0.05, 1, 0, 0, n > 80);
  slowest = Math.max(slowest, performance.now() - before);
}
const flown = Math.hypot(w.at()[0] - ground[0], w.at()[1] - ground[1]);
assert.ok(flown > 120, `it flies: ${flown} m`);
assert.equal(w.winga(), 'lands');
for (let n = 0; n < 500 && w.flies(); n++) w.go(0.05, 0, 0, 0, false);
assert.ok(!w.flies() && height() === 0, 'it lets its rider off on the ground');
w.paint();
console.log(`sanbi: flew ${Math.round(flown)} m on a Big Winga, ${slowest.toFixed(1)} ms at most to look out for roofs`);
w.open(world('drafts/layouts/sundeath.json'), world('views/sundeath.json'), undefined, () => 0);
assert.equal(w.winga(), 'no sky', 'nobody flies inside a mountain');
// Out of Gandew over the edge of each of its steps, down to the land, and up to the step again. On foot the edge holds.
{
  const w = make(false);
  w.spread(world('land.json'), world('heights.json'));
  bring(w, 'gandew');
  w.open(world('drafts/layouts/gandew.json'), world('views/gandew.json'), undefined, () => performance.now());
  const { steps } = (JSON.parse(world('land.json')) as { sites: { id: string; steps?: { wall: number; edge: number; up: number }[] }[] }).sites.find((s) => s.id === 'gandew')!;
  assert.equal(steps!.length, 3);
  const far = (): number => Math.hypot(w.at()[0], w.at()[1]);
  const up = (): number => Number(/\tposition\t.*, (-?\d+) up\n/.exec(w.debug())?.[1] ?? 0);
  for (const [n, step] of steps!.entries()) {
    for (const degrees of [20, 110, 200, 290]) {
      const way = (degrees * Math.PI) / 180;
      const spot = (r: number): [number, number] => [Math.sin(way) * r, -Math.cos(way) * r];
      const name = `step ${n + 1}, ${degrees} degrees`;
      w.stand(...spot(step.edge - 5), way);
      assert.ok(Math.abs(far() - step.edge + 5) < 3 && !w.outside(), `one stands on ${name}`);
      for (let i = 0; i < 60 * 10; i++) w.go(1 / 60, 1, 0, 0, true);
      assert.ok(far() < step.edge && !w.outside(), `${name}: on foot one stops at the low wall`);
      assert.equal(w.winga(), 'rides', name);
      const rises = (seconds: number, ahead: number, climb: number): void => {
        for (let i = 0; i < 60 * seconds; i++) {
          const before = [...w.at(), up()];
          w.go(1 / 60, ahead, 0, 0, true, climb);
          assert.ok(Math.hypot(w.at()[0] - before[0], w.at()[1] - before[1]) < 1 && Math.abs(up() - before[3]) < 3, `${name}: nothing jumps at ${w.at()}`);
        }
      };
      rises(3, 0, 1);
      const from = far();
      rises(10, 1, 0);
      assert.ok(far() > from + 250, `${name}: one flies out, ${Math.round(far() - from)} m`);
      // From the highest step one may be over the next one by now.
      for (let n = 0; n < 20 && !w.outside(); n++) rises(1, 1, 0);
      assert.ok(w.outside() && w.on_land().length === 3, `${name}: and is out on the land`);
      w.paint();
      assert.equal(w.winga(), 'lands');
      for (let i = 0; i < 60 * 30 && w.flies(); i++) w.go(1 / 60, 0, 0, 0, false);
      assert.ok(!w.flies(), `${name}: one gets off out there`);
      // And back: up as high as one gets, and towards the mountain until the step is under one.
      assert.equal(w.winga(), 'rides', `${name}: and on again`);
      w.look(way + Math.PI - w.at()[2], 0);
      rises(14, 0, 1);
      for (let i = 0; i < 60 * 60 && far() > step.edge - 30; i++) w.go(1 / 60, 1, 0, 0, true, 1);
      assert.ok(far() < step.edge && far() > step.wall, `${name}: one is over it again: ${far()}`);
      w.winga();
      for (let i = 0; i < 60 * 30 && w.flies(); i++) w.go(1 / 60, 0, 0, 0, false);
      assert.ok(!w.flies() && !w.outside() && Math.abs(up() - step.up) < 2, `${name}: and gets off on it, ${up()} up`);
    }
  }
  console.log('gandew: flew out of its three steps on four sides, and back');
}
// Out of Sundeath's mountain by its main door, over the edge of the desert before it on foot and in the air, over the
// mountain, and back in by one of its two holes.
{
  const w = make(false);
  w.spread(world('land.json'), world('heights.json'));
  bring(w, 'sundeath');
  const open = (): void => { w.open(world('drafts/layouts/sundeath.json'), world('views/sundeath.json'), undefined, () => performance.now()); };
  open();
  const near = (): string => w.near().split('\t')[2];
  const inside = (): boolean => w.on_picture().length > 0;
  const walks = (seconds: number, until: () => boolean): void => { for (let i = 0; i < 60 * seconds && !until(); i++) w.go(1 / 60, 1, 0, 0, true); };
  assert.ok(inside() && !w.outside() && w.on_land().length === 0, 'one begins inside, where there is no land');
  assert.equal(w.winga(), 'no sky', 'no Big Winga inside');
  // Out by the door: it is right before whoever stands a few steps to the north of it.
  w.stand(89.5, 860, Math.PI);
  assert.equal(near(), 'outside');
  walks(10, () => !inside());
  assert.ok(!inside() && !w.outside(), 'one is in the desert before the mountain');
  const door = w.at();
  // On foot over its edge, to the south, the east and the west.
  for (const [x, z, way] of [[150, 1230, Math.PI], [-300, 1230, Math.PI], [1200, 1100, Math.PI / 2], [-1200, 1100, -Math.PI / 2]]) {
    w.stand(x, z, way);
    walks(20, () => false);
    assert.ok(w.outside() && Math.hypot(w.at()[0] - x, w.at()[1] - z) > 60, `on foot from ${x}, ${z}: ${w.at()}`);
    w.paint();
    w.look(Math.PI, 0);
    walks(30, () => !w.outside());
    assert.ok(!w.outside() && !inside(), 'and back into the desert');
  }
  // Nobody walks through the front of the mountain.
  w.stand(600, 960, 0);
  walks(20, () => false);
  assert.ok(w.at()[1] > 900, `the mountain holds: ${w.at()}`);
  // In the air to all four sides, over the mountain too.
  for (const degrees of [0, 90, 180, 270]) {
    w.stand(300, 1150, (degrees * Math.PI) / 180);
    assert.equal(w.winga(), 'rides');
    for (let i = 0; i < 60 * 14; i++) w.go(1 / 60, 0, 0, 0, true, 1);
    const from = w.at();
    for (let i = 0; i < 60 * 130 && Math.hypot(w.at()[0] - from[0], w.at()[1] - from[1]) < 2600 && w.place() === 'sundeath'; i++) {
      const before = w.at();
      w.go(1 / 60, 1, 0, 0, true, degrees ? 0 : 1);
      assert.ok(Math.hypot(w.at()[0] - before[0], w.at()[1] - before[1]) < 1, `nothing jumps at ${w.at()}`);
      assert.ok(!inside(), `one never gets into the cavern from above: ${w.at()}`);
      if (i % 1200 === 600) w.paint();
    }
    assert.ok(w.outside() && Math.hypot(w.at()[0] - from[0], w.at()[1] - from[1]) > 1500, `${degrees} degrees: one flies on, ${w.at()}`);
    if (w.place() !== 'sundeath') open();
  }
  // And in again on foot.
  w.stand(door[0], door[1] + 90, 0);
  w.stand(56, 955, 0);
  walks(20, inside);
  assert.ok(inside() && !w.outside() && w.on_land().length === 0, 'through a hole one is inside again');
  assert.equal(w.winga(), 'no sky');
  w.paint();
  assert.ok(colours() > 20);
  console.log('sundeath: went out of its desert on foot and in the air, over its mountain, and in again');
}
// From the end of a landing stage a boat goes to the other side.
w.open(world('drafts/layouts/deltacross.json'), world('views/deltacross.json'), undefined, () => 0);
const landing = w.spots().split('\n').map((l) => l.split('\t')).find((l) => l[2] === 'ferry')!;
assert.ok(w.visit(landing[0]));
const shore = w.at();
for (let n = 0; n < 40 && Math.hypot(w.at()[0] - shore[0], w.at()[1] - shore[1]) < 40; n++) w.go(0.25, 1, 0, 0, false);
w.paint();
assert.ok(Math.hypot(w.at()[0] - shore[0], w.at()[1] - shore[1]) > 40, 'the boat goes somewhere');
console.log(`deltacross: took the boat to ${landing[1]}`);
// Up the spur of the mountain, over its edge, and down the zip line to the geyser.
const toTheLine = (): void => {
  w.open(world('drafts/layouts/flatland.json'), world('views/flatland.json'), undefined, () => 0);
  assert.ok(w.visit('flatland-sorefaries-line'));
  for (let n = 0; n < 400 && w.near().split('\t')[2] !== 'lookout-down'; n++) w.go(0.1, 1, 0, 0, false);
  assert.match(w.debug(), /\tposition\t.*, 52 up\n/, 'one can walk up the spur');
};
toTheLine();
let seconds = 0;
let fastest = 0;
for (let still = 0; seconds < 60 && still < 20; seconds += 0.1) {
  const before = w.at();
  // Whoever has left the edge can't walk any more, and only looks around.
  w.go(0.1, seconds < 5 ? 1 : 0, 0, seconds > 10 && seconds < 11 ? 0.5 : 0, false);
  const far = Math.hypot(w.at()[0] - before[0], w.at()[1] - before[1]);
  if (far < 100) fastest = Math.max(fastest, far / 0.1);
  still = far < 0.001 ? still + 1 : 0;
  if (Math.round(seconds * 10) === 150) w.paint();
}
assert.ok(fastest > 30 && seconds > 20, `the ride is fast, and it is one: ${fastest} m/s, ${seconds} s`);
assert.match(w.debug(), /\tposition\t(?!.* up\n)/, 'it ends on the ground');
const landed = w.at();
w.steady(true);
toTheLine();
for (let n = 0; n < 60; n++) w.go(0.1, Math.hypot(w.at()[0] - landed[0], w.at()[1] - landed[1]) < 9 ? 0 : 1, 0, 0, false);
assert.ok(Math.hypot(w.at()[0] - landed[0], w.at()[1] - landed[1]) < 9, 'less motion: one is down there at once');
w.steady(false);
console.log(`flatland: rode the zip line at ${Math.round(fastest * 3.6)} km/h`);
w.open(world('drafts/layouts/cocona-island.json'), world('views/cocona-island.json'), boat, () => 0);
// Up the lighthouse: in at its door, and out on the gallery.
assert.ok(w.visit('lighthouse-1'));
const upstairs = () => w.near().split('\t')[2] === 'lookout-down';
assert.ok(!upstairs());
for (let n = 0; n < 400 && !upstairs(); n++) w.go(0.1, 1, 0, 0, false);
assert.ok(upstairs(), 'one can walk up the lighthouse');
assert.match(w.debug(), /\tposition\t.* east, .* south, 22 up\n/);
w.paint();
assert.ok(colours() > 40, `one sees the town from up there: ${colours()} colours`);
for (let n = 0; n < 200; n++) w.go(0.1, 1, 0.3, 0.7, true);
assert.ok(upstairs(), 'and nobody falls off');
console.log('cocona-island: climbed the lighthouse');
const spots = w.spots().trimEnd().split('\n').map((l) => l.split('\t'));
assert.ok(spots.length > 3 && spots.every((s) => s.length === 7 && s.slice(3).every((n) => Number.isFinite(Number(n)))), 'every spot has its two places on the maps');
for (const [id, name] of spots) {
  assert.ok(w.visit(id), `one can go to ${name}`);
  w.paint();
}
assert.equal(w.visit('nowhere'), false);
// Straight ahead from where one looks at the inn is its door, and behind it the room.
const inn = spots.find((s) => s[2] === 'inn')!;
assert.ok(w.visit(inn[0]));
const indoors = () => w.near().split('\t')[2] === 'outdoors';
for (let n = 0; n < 200; n++) w.go(0.1, 1, 0, 0, false);
assert.ok(!indoors(), 'a shut door is in the way');
assert.equal(w.door(), 'open');
const goesIn = (): string[] => w.doorways().split('\n').filter((l) => l.endsWith('\t1'));
assert.equal(goesIn().length, 1, `its icon says that one can go in: ${w.doorways()}`);
w.paint();
const shutDoor = colours();
assert.ok(w.use_door(0.5, 0.5), 'one opens the door that one looks at');
assert.equal(w.door(), 'shut');
assert.equal(goesIn().length, 0, 'and an open one needs none');
for (let n = 0; n < 10; n++) w.go(0.1, 0, 0, 0, false);
w.paint();
assert.ok(colours() > shutDoor, 'one sees the room from the street');
for (let n = 0; n < 400 && !indoors(); n++) w.go(0.1, 1, 0, 0, false);
assert.ok(indoors(), `one can walk into ${inn[1]}`);
w.paint();
for (let n = 0; n < 40; n++) w.go(0.1, 1, 0, 0, false);
assert.equal(w.door(), '', 'far from the door there is none in reach');
assert.equal(w.winga(), 'no sky', 'nor in a house');
assert.match(w.debug(), /a (room|counter|table|stool|shelf|hearth|person)|the ground/);
w.go(0.1, 0, 0, Math.PI, false);
console.log(`cocona-island: walked into ${inn[1]}`);
// A home has no name, and nothing behind its door before somebody opens it. One finds one by going along a street of Sanbi.
w.open(world('drafts/layouts/sanbi.json'), world('views/sanbi.json'), undefined, () => 0);
const named = w.spots().trimEnd().split('\n').map((l) => l.split('\t'));
const isHome = (): boolean => w.door() === 'open' && w.use_door() && w.debug().includes('a home, furnished');
let home = false;
search: for (const [id] of named) {
  if (!w.visit(id)) continue;
  const [x, z] = w.at();
  for (let dx = -40; dx <= 40; dx += 2) {
    for (let k = 0; k < 4; k++) {
      w.stand(x + dx, z, (k * Math.PI) / 2);
      if ((home = isHome())) break search;
    }
  }
}
assert.ok(home, 'a home opens');
assert.equal(w.door(), 'shut');
for (let n = 0; n < 10; n++) w.go(0.1, 0, 0, 0, false);
w.paint();
for (let n = 0; n < 100 && !indoors(); n++) w.go(0.05, 1, 0, 0, false);
assert.ok(indoors(), `one can walk into a home, at ${w.at().join(' ')}`);
w.paint();
assert.equal(w.winga(), 'no sky', 'no Big Winga in a home');
console.log(`sanbi: walked into a home at ${w.at().slice(0, 2).map(Math.round).join(', ')}`);
w.open(world('drafts/layouts/cocona-island.json'), world('views/cocona-island.json'), undefined, () => 0);
const hour = Number(w.time().slice(0, 2));
w.pass(3);
assert.equal(Number(w.time().slice(0, 2)), (hour + 3) % 24);
const country = w.country_map(4);
assert.equal(new DataView(country.buffer, country.byteOffset).getUint32(0, true), 500, 'the world map is 2000 cells wide');
const { places, days } = JSON.parse(world('days.json')) as Days;
const far = (a: string, b: string): number => days[places.indexOf(a)][places.indexOf(b)];
assert.equal(places.length, index.places.filter((p) => p.ready).length);
assert.ok(days.every((row, i) => row.every((n, j) => (i === j ? n === 0 : n > 0))), 'one can get from every place to every other');
assert.equal(far('forway', 'sanbi'), far('sanbi', 'forway'));
console.log(`Forway to Sanbi: ${far('forway', 'sanbi')} days. The engine works.`);
