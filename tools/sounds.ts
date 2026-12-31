// Makes the sounds of the walk in code and cuts the recordings: `npm run sounds`. It writes sounds/made/ and puts how long
// each is into sounds/sounds.json, which says what every sound is, who made it and where it is heard. It needs ffmpeg, and
// only whoever changes a sound runs it: what it writes is in git. The same input gives the same sounds.
//
// `npm run sounds -- <folder>` also cuts the recordings, from the folder with their originals (`from` in sounds.json has
// their names). Without it those stay as they are.
//
// Every number in here is this repository's own. What a winga says is the novel's: "Quil! Quil! Quil! Quil!" (Vol 1).
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const FOLDER = path.join(ROOT, 'sounds');
const RATE = 32000;
const TAU = 2 * Math.PI;
/** Silence before and after every take of a sound, because a browser may cut an mp3 a few hundredths of a second off. */
const GAP = 0.08;
type Wave = Float64Array;

/** Chance that comes out the same every time, by a name, as in the engine (engine/town/src/dice.rs). */
class Dice {
  private s: number;
  constructor(name: string) { this.s = [...name].reduce((h, c) => Math.imul(h ^ c.charCodeAt(0), 0x01000193), 0x811c9dc5) >>> 0; }
  roll(): number {
    this.s = (this.s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(this.s ^ (this.s >>> 15), 1 | this.s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  }
  between(a: number, b: number): number { return a + (b - a) * this.roll(); }
}

const wave = (seconds: number): Wave => new Float64Array(Math.round(seconds * RATE));
const fill = (seconds: number, f: (t: number, i: number) => number): Wave => wave(seconds).map((_, i) => f(i / RATE, i));
const noise = (seconds: number, d: Dice): Wave => fill(seconds, () => d.roll() * 2 - 1);
/** Up in `a` seconds, and then down to a third in every `d` seconds. */
const strike = (t: number, a: number, d: number): number => (t < 0 ? 0 : t < a ? t / a : Math.exp(-(t - a) / d));
/** A hill from 0 to 1 and back over the whole of a sound. */
const hill = (x: number): number => (x <= 0 || x >= 1 ? 0 : Math.sin(Math.PI * x));
/** Between the values of a list, which are spread evenly over 0 to 1. */
const along = (list: number[], x: number): number => {
  const at = Math.max(0, Math.min(0.99999, x)) * (list.length - 1), i = Math.floor(at), f = at - i;
  return list[i] + (list[i + 1] - list[i]) * (f * f * (3 - 2 * f));
};

/** Lets through what is around a frequency, which may move: a two-pole filter. `q` is how narrow. */
function band(x: Wave, hz: number | ((t: number) => number), q: number): Wave {
  let [low, mid] = [0, 0];
  return x.map((v, i) => {
    const f = typeof hz === 'number' ? hz : hz(i / RATE);
    const g = Math.tan((Math.PI * Math.min(f, RATE * 0.45)) / RATE), k = 1 / q;
    const a = 1 / (1 + g * (g + k)), h = v - low;
    const m = a * mid + g * a * h, l = low + g * m;
    [low, mid] = [2 * l - low, 2 * m - mid];
    return m * k;
  });
}
/** Lets through what is lower than a frequency. */
function under(x: Wave, hz: number): Wave {
  const a = Math.exp((-TAU * hz) / RATE);
  let [one, two] = [0, 0];
  return x.map((v) => { one = one * a + v * (1 - a); two = two * a + one * (1 - a); return two; });
}
/** Lets through what is higher. */
const over = (x: Wave, hz: number): Wave => { const low = under(x, hz); return x.map((v, i) => v - low[i]); };
const times = (x: Wave, f: number | ((t: number) => number)): Wave => x.map((v, i) => v * (typeof f === 'number' ? f : f(i / RATE)));
function mix(...all: Wave[]): Wave {
  const out = new Float64Array(Math.max(...all.map((x) => x.length)));
  for (const x of all) x.forEach((v, i) => { out[i] += v; });
  return out;
}
/** Adds a sound to another one at a moment. In a loop it goes on at the beginning. */
function put(to: Wave, x: Wave, at: number, much = 1, round = false): void {
  const from = Math.round(at * RATE);
  for (let i = 0; i < x.length; i++) {
    if (from + i < to.length) to[from + i] += x[i] * much;
    else if (round) to[(from + i) % to.length] += x[i] * much;
  }
}
/** A tone that dies away, as something hard gives when it is hit. */
const ring = (seconds: number, hz: number, d: number, phase = 0): Wave => fill(seconds, (t) => Math.sin(TAU * hz * t + phase) * strike(t, 0.0008, d));
/** Makes something that goes on into something that goes round: its end goes over into its beginning. */
function loop(x: Wave, seconds: number): Wave {
  const n = Math.round(seconds * RATE), rest = x.length - n;
  return x.slice(0, n).map((v, i) => (i < rest ? v * Math.sqrt(i / rest) + x[n + i] * Math.sqrt(1 - i / rest) : v));
}
/** The loudest moment at `to`. */
const loud = (x: Wave, to = 0.7): Wave => { const top = x.reduce((m, v) => Math.max(m, Math.abs(v)), 1e-9); return times(x, to / top); };
/** As loud on the whole as `to`, with its peaks bent down. */
function even(x: Wave, to = 0.09): Wave {
  const mean = Math.sqrt(x.reduce((s, v) => s + v * v, 0) / x.length);
  return x.map((v) => Math.tanh((v * to) / mean / 0.8) * 0.8);
}

// ---- steps and hooves: a hit, what it hits, and what is loose there

/** Many small hard bits that are trodden on: `rate` of them a second. */
function grit(seconds: number, d: Dice, rate: number, hz: [number, number], shape: (x: number) => number): Wave {
  const out = wave(seconds);
  for (let n = 0; n < rate * seconds; n++) {
    const t = d.roll() * seconds, f = d.between(...hz);
    const bit = band(times(noise(0.012, d), (s) => strike(s, 0.0004, 0.0022)), f, 2.2);
    put(out, bit, t, shape(t / seconds) * d.between(0.25, 1));
  }
  return out;
}
/** The heel comes down, and then the ball of the foot. */
const both = (d: Dice, foot: (much: number, seed: Dice) => Wave): Wave => {
  const out = wave(0.34);
  put(out, foot(1, d), 0);
  put(out, foot(d.between(0.4, 0.6), d), d.between(0.075, 0.1));
  return out;
};
const thud = (d: Dice, hz: number, fades: number): Wave => fill(0.2, (t) => Math.sin(TAU * hz * (t + 0.004 * Math.exp(-t / 0.012))) * strike(t, 0.002, fades) * d.between(0.98, 1));
const STEPS: Record<string, (d: Dice) => Wave> = {
  stone: (d) => both(d, (m, r) => mix(times(band(times(noise(0.05, r), (t) => strike(t, 0.0006, 0.006)), r.between(1900, 2600), 1.2), 2.4 * m), times(thud(r, r.between(150, 180), 0.018), 0.32 * m), times(over(times(noise(0.09, r), (t) => strike(t, 0.004, 0.02)), 2500), 0.07 * m))),
  earth: (d) => both(d, (m, r) => mix(times(thud(r, r.between(85, 105), 0.03), 0.4 * m), times(under(times(noise(0.12, r), (t) => strike(t, 0.004, 0.028)), 1100), 2.4 * m), times(grit(0.12, r, 130, [900, 2600], (x) => 1 - x), 0.5 * m))),
  grass: (d) => both(d, (m, r) => mix(times(thud(r, 85, 0.028), 0.16 * m), times(band(times(noise(0.2, r), (t) => strike(t, 0.025, 0.045)), r.between(2600, 3600), 0.8), 0.8 * m), times(grit(0.17, r, 220, [2500, 6500], hill), 0.5 * m))),
  sand: (d) => both(d, (m, r) => mix(times(thud(r, 80, 0.03), 0.14 * m), times(band(times(noise(0.22, r), (t) => strike(t, 0.03, 0.05)), r.between(1100, 1600), 0.7), 1.1 * m), times(grit(0.2, r, 420, [1500, 5000], hill), 0.3 * m))),
  snow: (d) => mix(times(grit(0.3, d, 700, [900, 3200], (x) => hill(x ** 0.7)), 0.7), times(band(times(noise(0.3, d), (t) => hill(t / 0.3) * (0.4 + 0.6 * Math.abs(Math.sin(TAU * 34 * t + 5 * t * t)))), 1500, 1), 0.7), times(thud(d, 90, 0.04), 0.12)),
  wood: (d) => both(d, (m, r) => { const f = r.between(0.92, 1.1); return mix(times(ring(0.2, 118 * f, 0.045), 0.8 * m), times(ring(0.2, 212 * f, 0.03), 0.55 * m), times(ring(0.15, 385 * f, 0.016), 0.35 * m), times(band(times(noise(0.03, r), (t) => strike(t, 0.0006, 0.005)), 1500, 1), 1.1 * m)); }),
};
const HOOVES: Record<string, (d: Dice) => Wave> = {
  // A hoof is a hollow cup: it gives two tones, and no iron rings.
  stone: (d) => { const f = d.between(0.88, 1.14); return mix(times(ring(0.16, 610 * f, 0.014), 0.8), times(ring(0.16, 1190 * f, 0.011, 1), 0.65), times(ring(0.1, 2150 * f, 0.005), 0.35), times(thud(d, 125, 0.02), 0.5), times(band(times(noise(0.04, d), (t) => strike(t, 0.0004, 0.004)), 2600, 0.9), 1.1)); },
  earth: (d) => mix(times(thud(d, d.between(75, 95), 0.045), 0.5), times(under(times(noise(0.15, d), (t) => strike(t, 0.003, 0.03)), 1000), 2.8), times(ring(0.12, d.between(230, 290), 0.02), 0.6), times(grit(0.14, d, 160, [800, 2400], (x) => 1 - x), 0.4)),
};

// ---- birds

/** A bird that whistles: hardly more than one tone, with a little of its double and its triple. */
function whistle(long: number, pitch: number[], strength: number[], d: Dice, harsh = 0.12): Wave {
  let phase = 0;
  const f = d.between(0.97, 1.04);
  return fill(long, (t) => {
    const x = t / long;
    phase += (along(pitch, x) * f) / RATE;
    const p = TAU * phase;
    return (Math.sin(p) + harsh * Math.sin(2 * p) + harsh * 0.6 * Math.sin(3 * p)) * along(strength, x);
  });
}
const after = (...parts: [Wave, number][]): Wave => {
  const out = new Float64Array(Math.round(Math.max(...parts.map(([x, at]) => at + x.length / RATE)) * RATE) + 1);
  for (const [x, at] of parts) put(out, x, at);
  return out;
};
/** A tyrant flycatcher's note. Its double is louder than the tone itself, which is what makes it sound like that bird. */
function note(long: number, pitch: number[], strength: number[], d: Dice, harsh: number): Wave {
  let [phase, shake] = [0, 0];
  // Its voice breaks up into noise around that double, the more the harsher it is.
  const hiss = band(noise(long, d), (t) => 2 * along(pitch, t / long), 1.6);
  return fill(long, (t, i) => {
    const x = t / long;
    shake = shake * 0.97 + (d.roll() - 0.5) * 0.03;
    phase += (along(pitch, x) * (1 + harsh * shake * 0.8)) / RATE;
    const p = TAU * phase, rasp = 1 - harsh * (0.5 + 0.5 * Math.sin(TAU * 165 * t));
    const tones = 0.2 * Math.sin(p) + Math.sin(2 * p) + 0.22 * Math.sin(3 * p) + 0.12 * Math.sin(4 * p) + 0.04 * Math.sin(5 * p);
    return (tones * rasp + harsh * 3 * hiss[i]) * along(strength, x);
  });
}
/** What houses and trees give back of a sound, dying away within a quarter of a second. */
function outdoors(x: Wave, d: Dice, much: number): Wave {
  const out = new Float64Array(x.length + Math.round(0.3 * RATE));
  put(out, x, 0);
  const back = under(x, 5000);
  for (let n = 0; n < 90; n++) { const at = 0.008 + 0.28 * d.roll() ** 1.5; put(out, back, at, (d.roll() * 2 - 1) * much * Math.exp(-at / 0.09)); }
  return out;
}
// None is higher than it has to be: the first ones were too much for Deovandski (2026-12-31).
const BIRDS: Record<string, (d: Dice) => Wave> = {
  // Bem, te, vi: the great kiskadee says its name. Its pitch and its rhythm were measured in recordings of several birds:
  // a harsh first note, a short one that falls, and a long one that rises and falls and is the loudest.
  'bem-te-vi': (d) => {
    const f = d.between(0.95, 1.05), of = (...hz: number[]): number[] => hz.map((v) => v * f);
    const call = after(
      [times(note(d.between(0.12, 0.15), of(1880, 2160, 2200, 2050), [0, 1, 0.85, 0.6, 0], d, 0.45), 0.72), 0],
      [times(note(0.12, of(1830, 1700, 1380, 1200), [0, 1, 0.75, 0.4, 0], d, 0.2), 0.7), d.between(0.19, 0.21)],
      [note(d.between(0.3, 0.35), of(1480, 1900, 2030, 2000, 1800, 1560), [0, 0.7, 1, 0.95, 0.6, 0.3, 0], d, 0.1), d.between(0.4, 0.44)],
    );
    return outdoors(call, d, 0.14);
  },
  // A thrush in a tree: a few round tones, each time others.
  song: (d) => { const parts: [Wave, number][] = []; let at = 0; for (let n = 0; n < 4 + Math.floor(d.roll() * 3); n++) { const long = d.between(0.13, 0.28), f = d.between(1700, 2900); parts.push([whistle(long, [f, f * d.between(0.86, 1.2), f * d.between(0.8, 1.15)], [0, 1, 0.8, 0], d, 0.06), at]); at += long + d.between(0.03, 0.11); } return after(...parts); },
  chirp: (d) => { const f = d.between(2500, 3400), n = 2 + Math.floor(d.roll() * 4), step = d.between(0.075, 0.12); return after(...Array.from({ length: n }, (_, i): [Wave, number] => [whistle(0.055, [f * 1.18, f, f * 0.84], [0, 1, 0], d, 0.05), i * step])); },
};
/** Wings push air: `hz` is how deep, by how large they are. */
const flap = (long: number, hz: number) => (d: Dice): Wave => mix(
  band(times(noise(long, d), (t) => hill((t / long) ** 0.6) ** 1.5), (t) => hz * (1.7 - 0.9 * (t / long)), 0.9),
  times(over(times(noise(long, d), (t) => hill(t / long) ** 3 * (0.5 + 0.5 * Math.sin(TAU * 41 * t))), 1800), 0.12),
);

// ---- wood and iron that rubs and falls shut

/** Something that sticks and slips: a row of knocks, slower and faster, in a hollow body. */
function creak(long: number, rate: number[], body: number[], d: Dice): Wave {
  const out = wave(long + 0.12);
  for (let t = 0.005; t < long; ) {
    const x = t / long;
    put(out, times(noise(0.0025, d), 1), t, along([0.15, 1, 0.7, 0.9, 0.1], x) * d.between(0.5, 1));
    t += d.between(0.86, 1.14) / along(rate, x);
  }
  return mix(...body.map((f, i) => times(band(out, (t) => f * (1 + 0.07 * Math.sin((t / long) * 3)), 9), 1 / (1 + i * 0.4))));
}
const latch = (d: Dice): Wave => mix(times(ring(0.25, 92, 0.05), 1), times(ring(0.2, 171, 0.035), 0.8), times(ring(0.12, 1450, 0.006), 0.35), times(under(times(noise(0.15, d), (t) => strike(t, 0.002, 0.025)), 1400), 1.6));

// ---- what goes on and on

const slow = (seconds: number, d: Dice, times_: number[]): ((t: number) => number) => {
  const waves = times_.map((n) => [n, d.roll() * TAU] as const); // whole waves, so that the end meets the beginning
  return (t) => waves.reduce((s, [n, p]) => s + Math.sin((TAU * n * t) / seconds + p), 0) / waves.length;
};
const LOOPS: Record<string, [seconds: number, make: (s: number, d: Dice) => Wave]> = {
  wind: [9, (s, d) => { const w = slow(s, d, [1, 2, 5]), n = loop(noise(s + 1, d), s); return mix(times(band(n, (t) => 330 + 150 * w(t), 1.1), (t) => 0.7 + 0.4 * w(t)), times(band(n, (t) => 820 + 260 * w(t), 5), (t) => 0.16 * Math.max(0, w(t)))); }],
  falls: [7, (s, d) => { const w = slow(s, d, [2, 3, 7]); return mix(times(loop(under(noise(s + 1, d), 420), s), (t) => 3 + 0.5 * w(t)), times(loop(band(noise(s + 1, d), 1500, 0.35), s), (t) => 0.8 + 0.12 * w(t))); }],
  crickets: [8, (s, d) => { const out = wave(s); for (let one = 0; one < 5; one++) { const f = d.between(3900, 4900), every = s / Math.round(s / d.between(0.45, 0.8)), much = d.between(0.25, 1); for (let at = d.roll() * every; at < s; at += every) { for (let k = 0; k < 3; k++) put(out, fill(0.02, (t) => Math.sin(TAU * f * t) * hill(t / 0.02)), at + k * 0.034 + d.roll() * 0.004, much, true); } } return out; }],
  wagon: [6, (s, d) => { const out = times(loop(under(noise(s + 1, d), 260), s), 1.7); for (let n = 0; n < s * 15; n++) { const f = d.between(0.8, 1.3); put(out, mix(times(ring(0.12, 105 * f, 0.03), 0.6), times(ring(0.09, 290 * f, 0.016), 0.7), times(ring(0.05, 760 * f, 0.008), 0.5)), d.roll() * s, d.between(0.1, 0.8) ** 1.5, true); } return out; }],
  stings: [5, (s, d) => { const out = wave(s); for (let one = 0; one < 4; one++) { const f = Math.round(d.between(150, 215) * s) / s, w = slow(s, d, [3, 7, 11]), much = d.between(0.4, 1); put(out, fill(s, (t) => { const p = TAU * f * t + 2.2 * w(t); return ((Math.sin(p) + 0.6 * Math.sin(2 * p) + 0.4 * Math.sin(3 * p) + 0.25 * Math.sin(5 * p)) * (0.75 + 0.25 * w(t)) * much) / 4; }), 0); } return out; }],
};
const thunder = (d: Dice): Wave => {
  const long = d.between(3.4, 4.4), out = wave(long);
  const rolls = Array.from({ length: 7 }, () => [d.roll() ** 1.6 * long * 0.6, d.between(0.35, 1)] as const);
  const deep = under(noise(long, d), 150), mid = band(noise(long, d), 420, 0.5);
  const much = (t: number): number => rolls.reduce((sum, [at, a]) => sum + a * strike(t - at, 0.05, 0.45), 0) * (1 - t / long);
  return mix(out, times(deep, (t) => 9 * much(t)), times(mid, (t) => 2.2 * much(t) * Math.exp(-t / 1.6)));
};

/** Every sound that is made here with several takes: how many, and how one is made. */
const TAKES: Record<string, [many: number, make: (d: Dice) => Wave]> = {
  ...Object.fromEntries(Object.entries(STEPS).map(([k, f]) => [`step-${k}`, [5, f] as [number, (d: Dice) => Wave]])),
  ...Object.fromEntries(Object.entries(HOOVES).map(([k, f]) => [`hoof-${k}`, [6, f] as [number, (d: Dice) => Wave]])),
  'bem-te-vi': [4, BIRDS['bem-te-vi']], 'bird-song': [5, BIRDS.song], 'bird-chirp': [5, BIRDS.chirp],
  'winga-flap': [3, flap(0.17, 520)], 'big-winga-flap': [3, flap(0.42, 210)],
  'wagon-creak': [4, (d) => creak(d.between(0.35, 0.7), [38, 75, 120, 60], [430, 890, 1500], d)],
  'door-open': [2, (d) => creak(0.75, [30, 70, 95, 160, 110], [620, 1180, 2100], d)],
  'door-shut': [2, (d) => { const c = creak(0.28, [90, 60], [620, 1180, 2100], d); const out = wave(0.62); put(out, loud(c, 0.3), 0); put(out, loud(latch(d), 0.7), 0.3); return out; }],
  // Iron on an anvil rings in tones that don't belong together. Wood only knocks.
  'hammer-iron': [4, (d) => { const f = d.between(0.97, 1.03); return mix(...[[1180, 0.16, 0.7], [1730, 0.1, 0.5], [2890, 0.12, 0.6], [4420, 0.06, 0.35]].map(([hz, fades, much]) => times(ring(0.6, hz * f, fades), much)), times(band(times(noise(0.03, d), (t) => strike(t, 0.0003, 0.003)), 3000, 0.8), 1.5)); }],
  'hammer-wood': [4, (d) => { const f = d.between(0.94, 1.07); return mix(times(ring(0.25, 265 * f, 0.03), 0.8), times(ring(0.2, 540 * f, 0.02), 0.6), times(ring(0.1, 1150 * f, 0.008), 0.4), times(band(times(noise(0.03, d), (t) => strike(t, 0.0004, 0.003)), 1900, 1), 1.2)); }],
  thunder: [3, thunder],
};

// ---- writing them down

interface Sound { id: string; file: string; loop?: [number, number]; takes?: [number, number][]; from?: string[]; says?: string }
const round = (v: number): number => Math.round(v * 1000) / 1000;

function write(file: string, x: Wave, kbps: number): void {
  const bytes = Buffer.alloc(x.length * 2);
  x.forEach((v, i) => bytes.writeInt16LE(Math.round(Math.max(-1, Math.min(1, v)) * 32767), i * 2));
  const raw = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'sound-')), 'x.raw');
  fs.writeFileSync(raw, bytes);
  const done = spawnSync('ffmpeg', ['-v', 'error', '-y', '-f', 's16le', '-ar', String(RATE), '-ac', '1', '-i', raw, '-map_metadata', '-1', '-fflags', '+bitexact', '-flags:a', '+bitexact', '-c:a', 'libmp3lame', '-b:a', `${kbps}k`, path.join(FOLDER, file)], { stdio: 'inherit' });
  if (done.error || done.status) throw new Error(`ffmpeg could not write ${file}. Install it from https://ffmpeg.org.`);
  fs.rmSync(path.dirname(raw), { recursive: true });
}
/** Several takes in one file, one after the other, and where each is. */
function takes(all: Wave[]): { x: Wave; at: [number, number][] } {
  const at: [number, number][] = [];
  const parts: [Wave, number][] = [];
  let t = GAP;
  for (const x of all) { at.push([round(t), round(x.length / RATE)]); parts.push([x, t]); t += x.length / RATE + GAP; }
  return { x: mix(after(...parts), wave(t)), at };
}
/** A loop with a piece of its end before it and a piece of its beginning after it. */
function rounds(x: Wave): { x: Wave; at: [number, number] } {
  const n = Math.round(GAP * RATE);
  return { x: Float64Array.from([...x.slice(-n), ...x, ...x.slice(0, n)]), at: [GAP, round(x.length / RATE)] };
}
/** A recording as numbers. */
function recording(file: string): Wave {
  const done = spawnSync('ffmpeg', ['-v', 'error', '-i', file, '-ar', String(RATE), '-ac', '1', '-f', 's16le', '-'], { maxBuffer: 1 << 28 });
  if (done.status) throw new Error(`ffmpeg could not read ${file}: ${done.stderr}`);
  return Float64Array.from({ length: done.stdout.length / 2 }, (_, i) => done.stdout.readInt16LE(i * 2) / 32768);
}
/** A recording that comes and goes, as loud all the way through, without its quiet ends. */
function steady(x: Wave): Wave {
  const n = Math.round(0.5 * RATE), edge = Math.round(0.8 * RATE);
  let sum = 0;
  const power = x.map((v, i) => { sum += v * v - (i >= n ? x[i - n] ** 2 : 0); return sum / Math.min(i + 1, n); });
  return x.map((v, i) => v / Math.sqrt(power[Math.min(x.length - 1, i + n / 2)] + 1e-7)).slice(edge, -edge);
}
/** The same a little faster and higher, as less water sounds. */
const faster = (x: Wave, by: number): Wave => new Float64Array(Math.floor((x.length - 1) / by)).map((_, i) => { const at = i * by, k = Math.floor(at); return x[k] + (x[k + 1] - x[k]) * (at - k); });
/** Water is never made here: drops made of tones sounded alien to Deovandski (2026-12-31). All of it is recorded. */
/** Only what lies between two frequencies, cut off sharply. */
function only(x: Wave, low: number, high: number): Wave {
  const N = 400;
  const wall = (hz: number, k: number): number => (k === 0 ? (2 * hz) / RATE : Math.sin((TAU * hz * k) / RATE) / (Math.PI * k));
  const taps = Array.from({ length: 2 * N + 1 }, (_, i) => (wall(high, i - N) - wall(low, i - N)) * (0.5 + 0.5 * Math.cos((Math.PI * (i - N)) / N)));
  return x.map((_, i) => taps.reduce((sum, much, k) => sum + much * (x[i + k - N] ?? 0), 0));
}
/** A piece of a recording that comes and goes softly. */
const piece = (x: Wave, from: number, to: number, comes = 0.02, goes = 0.08): Wave =>
  times(x.slice(Math.round(from * RATE), Math.round(to * RATE)), (t) => Math.min(1, t / comes, Math.max(0, to - from - t) / goes));
/** How loud a sound is around each moment, against its loudest one. */
function strength(x: Wave): Wave {
  const mean = under(x.map(Math.abs), 12), top = mean.reduce((m, v) => Math.max(m, v), 1e-9);
  // It lags behind by what the filter takes, so it looks that much ahead.
  return mean.map((_, i) => mean[Math.min(mean.length - 1, i + Math.round(0.02 * RATE))] / top);
}
/** From where it begins to where it has died away. */
function tight(x: Wave): Wave {
  const much = strength(x);
  let [from, to] = [0, x.length];
  while (much[from] < 0.12) from++;
  while (much[to - 1] < 0.06) to--;
  return x.slice(from, to);
}
const CUTS: Record<string, (all: Wave[]) => Wave | Wave[]> = {
  // Short cries of macaws. A Winga is larger, so they are a little slower and deeper, and its mouth makes "Quil!" of them:
  // a click, then from u to i, and it closes on the l.
  'winga-quil': (all) => all.map((x, n) => {
    const cry = tight(only(faster(x, 0.9), 300, 5200)), long = cry.length / RATE;
    const mouth = (hz: number[], q: number): Wave => band(cry, (t) => along(hz, t / long), q);
    const said = mix(times(loud(cry, 1), 0.45), times(loud(mouth([520, 700, 520, 420], 3), 1), 0.4), times(loud(mouth([900, 1900, 2300, 1300], 4), 1), 0.7));
    put(said, band(times(noise(0.02, new Dice(`quil/${n}`)), (t) => strike(t, 0.0005, 0.003)), 1700, 1), 0, 0.5);
    return piece(said, 0, long, 0.002, 0.07);
  }),
  // The long hoarse one. It is loud all the way through, so its peaks stay lower than those of the others.
  'winga-squawk': (all) => all.map((x) => { const cry = only(faster(x, 0.92), 350, 4600); return piece(cry, 0.17, cry.length / RATE, 0.04, 0.22); }),
  river: (all) => joined(all.map(steady)),
  // The jets of a fountain are many small streams: three times the same one, each from somewhere else on.
  fountain: (all) => {
    const one = over(joined(all.map((x) => faster(steady(x), 1.3))), 350), n = one.length;
    return one.map((v, i) => v + 0.8 * one[(i + Math.round(n * 0.31)) % n] + 0.7 * one[(i + Math.round(n * 0.67)) % n]);
  },
  // A foot goes in: a piece of a splash that begins at once and dies away.
  'step-water': ([a, b]) => ([[a, 0.42], [b, 0.36], [a, 0.92], [b, 0.98], [a, 1.56]] as const).map(([x, from]) =>
    times(x.slice(Math.round(from * RATE), Math.round((from + 0.46) * RATE)), (t) => strike(t, 0.018, 0.12) * Math.min(1, (0.46 - t) / 0.05))),
};
/** Recordings one after the other, each going over into the next, and the last into the first. */
function joined(all: Wave[]): Wave {
  const OVER = 0.9, n = Math.round(OVER * RATE);
  const line = all.map((x) => even(over(x, 60))).reduce((a, b) => {
    const out = new Float64Array(a.length + b.length - n);
    a.forEach((v, i) => { const left = a.length - i; out[i] += v * (left < n ? Math.sqrt(left / n) : 1); });
    b.forEach((v, i) => { out[a.length - n + i] += v * (i < n ? Math.sqrt(i / n) : 1); });
    return out;
  });
  return loop(line, line.length / RATE - OVER);
}

const list = path.join(FOLDER, 'sounds.json');
let text = fs.readFileSync(list, 'utf8');
const { sounds } = JSON.parse(text) as { sounds: Sound[] };
const originals = process.argv[2];
for (const s of sounds) {
  const tell = (key: 'loop' | 'takes', at: unknown): void => {
    const line = new RegExp(`("id": "${s.id}",[^]*?"${key}": )\\[[^\\n]*\\](,?\\n)`);
    if (!line.test(text)) throw new Error(`${s.id} has no line "${key}" in sounds.json`);
    text = text.replace(line, (_, a: string, z: string) => `${a}${JSON.stringify(at).replaceAll(',', ', ')}${z}`);
  };
  if (s.from) {
    if (!originals) continue;
    const cut = (CUTS[s.id] ?? joined)(s.from.map((f) => recording(path.join(originals, f))));
    const key = Array.isArray(cut) ? 'takes' : 'loop';
    const { x, at } = Array.isArray(cut) ? takes(cut.map((one) => loud(one, s.id === 'winga-squawk' ? 0.42 : 0.7))) : rounds(even(cut));
    write(s.file, x, s.id === 'river' || s.id === 'fountain' ? 40 : 48);
    tell(key, at);
  } else if (LOOPS[s.id]) {
    const [seconds, make] = LOOPS[s.id];
    const { x, at } = rounds(even(make(seconds, new Dice(s.id))));
    write(s.file, x, s.id === 'wagon' || s.id === 'wind' ? 32 : 40);
    tell('loop', at);
  } else if (TAKES[s.id]) {
    const [many, make] = TAKES[s.id];
    const { x, at } = takes(Array.from({ length: many }, (_, n) => loud(times(make(new Dice(`${s.id}/${n}`)), 1))));
    write(s.file, x, 48);
    tell('takes', at);
  } else throw new Error(`nobody makes ${s.id}`);
}
for (const id of [...Object.keys(LOOPS), ...Object.keys(TAKES)]) if (!sounds.some((s) => s.id === id)) throw new Error(`${id} isn't in sounds.json`);
fs.writeFileSync(list, text);
const kb = fs.readdirSync(path.join(FOLDER, 'made')).reduce((n, f) => n + fs.statSync(path.join(FOLDER, 'made', f)).size, 0) / 1000;
console.log(`${sounds.length} sounds, ${kb.toFixed(0)} KB`);
