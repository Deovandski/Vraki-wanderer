// The walk's graphics (src/scripts/walk/levels.ts and watch.ts), with pretended devices: npm run engine:test runs it.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { bits, EXTRAS, extrasOf, guess, LADDER, LEVELS, LIGHT, ORDER, STEPS, valid, type Level, type Step } from '../src/scripts/walk/levels.ts';
import { Pace, Watch } from '../src/scripts/walk/watch.ts';

// The first guess. The names are as browsers write them.
const cards: [card: string | undefined, level: Level, memory?: number, cores?: number][] = [
  [undefined, 'low'],
  ['ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)', 'low', 8, 8],
  ['ANGLE (Microsoft, Microsoft Basic Render Driver (0x0000008C) Direct3D11 vs_5_0 ps_5_0, D3D11)', 'low', 8, 8],
  ['Mali-G52', 'low', 4, 8],
  ['Mali-G57 MC2', 'low', 8, 8],
  ['Adreno (TM) 619', 'low', 8, 8],
  ['PowerVR Rogue GE8320', 'low', 4, 8],
  ['ANGLE (Intel, Intel(R) HD Graphics 4000 (0x00000166) Direct3D11 vs_5_0 ps_5_0, D3D11)', 'low', 8, 4],
  ['Adreno (TM) 740', 'low', 2, 8],
  ['Adreno (TM) 650', 'medium', 8, 8],
  ['Adreno (TM) 710', 'medium', 8, 8],
  ['Mali-G68 MC4', 'medium', 4, 8],
  ['Mali-G610', 'medium', 8, 8],
  ['Apple GPU', 'medium', undefined, 6],
  ['ANGLE (Intel, Intel(R) UHD Graphics 620 (0x00005917) Direct3D11 vs_5_0 ps_5_0, D3D11)', 'medium', 8, 8],
  ['ANGLE (Intel, Intel(R) HD Graphics 620 (0x00005916) Direct3D11 vs_5_0 ps_5_0, D3D11)', 'medium', 8, 4],
  ['ANGLE (Intel, Mesa Intel(R) Iris(R) Xe Graphics (TGL GT2), OpenGL 4.6)', 'medium', 8, 8],
  ['a card nobody has heard of', 'medium'],
  ['ANGLE (Qualcomm, Adreno (TM) 740, OpenGL ES 3.2)', 'high', 8, 8],
  ['Adreno (TM) 830', 'high', 8, 8],
  ['Adreno (TM) 740', 'medium', 4, 8],
  ['Mali-G715-Immortalis MC11', 'high', 8, 9],
  ['Mali-G710', 'high', 8, 8],
  ['ANGLE (Samsung Xclipse 940) on Vulkan 1.3.231', 'high', 8, 10],
  ['ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)', 'high', 8, 8],
  ['ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 (0x00002504) Direct3D11 vs_5_0 ps_5_0, D3D11)', 'high', 32, 12],
  ['GeForce GTX 1060, or similar', 'high', undefined, 12],
  ['ANGLE (AMD, AMD Radeon RX 6600 (0x000073FF) Direct3D11 vs_5_0 ps_5_0, D3D11)', 'high', 16, 12],
];
for (const [card, level, memory, cores] of cards) assert.equal(guess({ card, memory, cores }).level, level, `${card}, ${memory} GB, ${cores} cores`);
assert.equal(guess({ card: cards[18][0] }).why, 'Adreno (TM) 740', 'and it says which card that is');

// What a browser kept may be anything.
assert.deepEqual(valid(undefined), valid({ level: 'huge', lines: 7, limit: '30', found: 3, own: { sight: 1 } }));
assert.equal(valid({ level: 'own' }).level, undefined, 'a choice of one\'s own without one is none');
assert.deepEqual(valid({ level: 'own', own: LEVELS.high }).own, LEVELS.high);
for (const l of ORDER) assert.deepEqual(valid({ level: 'own', own: LEVELS[l] }).own, LEVELS[l], `the lists have every number of ${l}`);

/** Somebody walks for so many seconds on a device that takes so long for a picture of each level. Says where it ends, and every step. */
function walk<S extends Step = Level>(from: S, takes: (step: S, seconds: number) => { ms: number; work: number }, seconds = 120, limit = 0, ladder: readonly Step[] = ORDER): { ends: Step; steps: Step[] } {
  const watch = new Watch(from, ladder);
  watch.limit = limit;
  const steps: Step[] = [];
  for (let t = 0, n = 0; t < seconds * 1000; n++) {
    const { ms, work } = takes(watch.step as S, t / 1000);
    // A little uneven, as on every screen, and a hitch now and then.
    const real = n % 97 === 0 ? ms + 90 : ms + (n % 3 - 1) * 0.4;
    t += real;
    const to = watch.frame(real, work);
    if (to) steps.push(to);
  }
  return { ends: watch.step, steps };
}
/** A screen of 60 a second shows a picture at the next of its ticks. */
const tick = (ms: number): number => Math.ceil(ms / (1000 / 60) - 0.01) * (1000 / 60);
const device = (low: number, medium: number, high: number, share = 0.3) => (level: Level) => {
  const all = { low, medium, high }[level];
  return { ms: tick(all), work: all * share };
};

assert.deepEqual(walk('medium', device(5, 8, 12)), { ends: 'high', steps: ['high'] }, 'a fast one goes up');
assert.deepEqual(walk('medium', device(9, 14, 22, 0.35)), { ends: 'medium', steps: ['high', 'medium'] }, 'up, too slow, and back for good');
assert.deepEqual(walk('medium', device(12, 21, 40, 0.5)), { ends: 'low', steps: ['low'] }, 'a slow one goes down and stays');
assert.deepEqual(walk('high', device(14, 30, 60, 0.5)), { ends: 'low', steps: ['medium', 'low'] }, 'one level after the other');
assert.deepEqual(walk('medium', device(9, 14, 22, 0.8)), { ends: 'medium', steps: [] }, 'in time, with nothing to spare');
assert.deepEqual(walk('medium', () => ({ ms: 1000 / 30, work: 4 })), { ends: 'medium', steps: ['low', 'medium'] }, 'a phone that saves its battery shows 30 a second on every level');
assert.deepEqual(walk('medium', () => ({ ms: 1000 / 30, work: 4 }), 120, 30).steps[0], 'high', 'who allows only 30 has them in time');
assert.deepEqual(walk('medium', () => ({ ms: 1000 / 120, work: 9 })), { ends: 'medium', steps: [] }, 'a screen of 120 a second changes nothing about what is late');
// Arriving is slow everywhere, and isn't looked at.
assert.deepEqual(walk('medium', (_, s) => ({ ms: s < 3 ? 60 : 1000 / 60, work: 8 }), 30), { ends: 'medium', steps: [] });
{
  const watch = new Watch('high');
  for (let n = 0; n < 4000; n++) { if (n % 200 === 0) watch.rest(); assert.equal(watch.frame(18, 5), undefined, 'whoever opens the map again and again is left alone'); }
}

// So many pictures a second and no more, on any screen.
for (const [screen, limit, real] of [[60, 30, 30], [60, 60, 60], [144, 60, 60], [120, 30, 30], [90, 60, 60], [60, 0, 60], [50, 60, 50]]) {
  const pace = new Pace();
  pace.limit = limit;
  let shown = 0;
  for (let n = 0; n < screen * 20; n++) shown += Number(pace.ready(1e5 + (n * 1000) / screen));
  assert.ok(Math.abs(shown / 20 - real) < 1, `${shown / 20} a second, on a screen of ${screen} with a limit of ${limit}`);
}
// The extras: one bit each, in the order that the engine has.
{
  const rust = readFileSync('engine/look/src/extras.rs', 'utf8');
  const engine = [...rust.matchAll(/^ +(\w+): on\((\d+)\),$/gm)];
  assert.deepEqual(engine.map((m) => m[1]), [...EXTRAS], 'the page and the engine name the same extras');
  assert.deepEqual(engine.map((m) => 1 << Number(m[2])), EXTRAS.map((e) => bits([e])));
  assert.equal(bits([]), 0);
  assert.equal(bits(['glow', 'shadows']), 17);
  assert.equal(valid({}).extras, undefined, 'the walk decides until somebody does');
  // Everybody has all five, but for the slow ones.
  assert.deepEqual(extrasOf('medium'), EXTRAS);
  assert.deepEqual(extrasOf('high'), EXTRAS);
  assert.deepEqual(extrasOf('own'), EXTRAS);
  assert.deepEqual(extrasOf('low'), LIGHT);
  const on = { lowest: 8, low: 9, middle: 15, medium: 22, high: 40 };
  const phone = (much: number) => (step: Step) => ({ ms: tick(on[step] * much), work: 7 });
  const all = (from: Step, much: number) => walk<Step>(from, phone(much), 200, 0, LADDER);
  assert.deepEqual(all('medium', 0.7), { ends: 'medium', steps: [] }, 'one that can keeps all of them');
  assert.deepEqual(all('medium', 1), { ends: 'middle', steps: ['middle'] }, 'shadows and lamps go first, and one sees as far as before');
  assert.deepEqual(all('medium', 1.5), { ends: 'low', steps: ['middle', 'lowest', 'low'] }, 'then the distance: a screen shows no difference on the way, so it climbs from below');
  assert.deepEqual(all('high', 2), { ends: 'lowest', steps: ['medium', 'middle', 'low', 'lowest'] }, 'the slowest has the walk without any');
  assert.deepEqual(walk<Step>('medium', () => ({ ms: 1000 / 30, work: 4 }), 200, 0, LADDER), { ends: 'medium', steps: ['middle', 'lowest', 'medium'] }, 'a phone that saves its battery keeps its extras');
  assert.equal(new Watch('middle', ORDER).step, 'medium', 'who picked their extras only changes levels');
  assert.equal(new Watch('lowest', ORDER).step, 'low');
  for (const s of LADDER) assert.equal(valid({ found: s }).found, s);
  assert.ok(ORDER.every((l) => STEPS[l].level === l), 'what was found before there were extras still holds');
  assert.deepEqual(valid({ extras: ['glow', 'nonsense', 'shadows', 'glow'] }).extras, ['shadows', 'glow']);
  assert.equal(valid({ extras: 'glow' }).extras, undefined);
}
console.log(`The graphics: ${cards.length} cards are known, and the watch finds the level of every pretended device.`);
