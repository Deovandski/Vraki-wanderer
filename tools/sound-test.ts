// Plays what the engine could say through a browser's sound that only takes notes: `npm run engine:test` runs it too.
import assert from 'node:assert/strict';
import { Sound, read, type SoundList } from '../src/scripts/walk/sound.ts';

const started: { from: number; at: number; loop: boolean; node: Source }[] = [];
class Param { value = 0; to: number[] = []; setTargetAtTime(v: number): void { this.to.push(v); this.value = v; } }
class Node_ { to?: Node_; connect(n: Node_): Node_ { this.to = n; return n; } disconnect(): void { this.to = undefined; } }
class Gain extends Node_ { gain = new Param(); }
class Pan extends Node_ { pan = new Param(); }
class Filter extends Node_ { frequency = new Param(); }
class Press extends Node_ { threshold = new Param(); ratio = new Param(); }
class Source extends Node_ {
  loop = false; loopStart = 0; loopEnd = 0; playbackRate = new Param(); buffer?: unknown; stops?: number; onended?: () => void;
  start(at: number, from: number): void { started.push({ at, from, loop: this.loop, node: this }); }
  stop(at: number): void { this.stops = at; }
}
const made: Context[] = [];
class Context {
  state = 'suspended'; currentTime = 5; destination = new Node_();
  constructor() { made.push(this); }
  createGain = (): Gain => new Gain(); createStereoPanner = (): Pan => new Pan(); createBiquadFilter = (): Filter => new Filter();
  createDynamicsCompressor = (): Press => new Press(); createBufferSource = (): Source => new Source();
  decodeAudioData = async (bytes: ArrayBuffer): Promise<unknown> => { if (!bytes.byteLength) throw new Error('empty'); return { duration: 9 }; };
  async resume(): Promise<void> { this.state = 'running'; }
  async suspend(): Promise<void> { this.state = 'suspended'; }
}
const listens = new Map<string, () => void>();
const page = { hidden: false, addEventListener: (what: string, does: () => void): void => void listens.set(what, does) };
Object.assign(globalThis, { AudioContext: Context, document: page, addEventListener: page.addEventListener });

const list: SoundList = { sounds: [{ id: 'step', file: 'step.mp3', takes: [[0.08, 0.3], [0.5, 0.3]] }, { id: 'sea', file: 'sea.mp3', loop: [0.08, 8] }, { id: 'broken', file: 'broken.mp3', takes: [[0, 1]] }] };
const asked: string[] = [];
const sound = new Sound(async (file) => { asked.push(file); return new ArrayBuffer(file.startsWith('broken') ? 0 : 8); });
const settle = (): Promise<void> => new Promise((done) => setTimeout(done));
await settle();
sound.know(list);
const step = (take: number): string => `once\tstep\t${take}\t0.050\t1.020\t0.3000\t-0.20\t15000`;
const sea = (gain: number): string => `on\tsea-0\tsea\t${gain}\t0.50\t9000`;

assert.equal(read('nonsense\t1'), undefined);
assert.deepEqual(read(sea(0.2)), { on: 'sea-0', sound: 'sea', gain: 0.2, side: 0.5, under: 9000 });

// Nothing is fetched before it is heard, and every file only once.
assert.deepEqual(asked, []);
sound.play([step(0), sea(0.2)].join('\n'));
sound.play([step(0), sea(0.2)].join('\n'));
assert.deepEqual(asked, ['step.mp3', 'sea.mp3']);
assert.equal(started.length, 0, 'what is not there yet is not played late');
await settle();
sound.play([step(1), sea(0.2)].join('\n'));
assert.equal(started.length, 2);
const [one, waves] = [started.find((s) => !s.loop)!, started.find((s) => s.loop)!];
assert.ok(Math.abs(one.at - 5.05) < 1e-9 && Math.abs(one.from - 0.49) < 1e-9, 'the second take, in its time');
assert.deepEqual([waves.node.loopStart, waves.node.loopEnd], [0.08, 8.08]);
assert.ok(waves.from >= 0.08 && waves.from < 8.08);

// What goes on is one player that gets louder and quieter, until nobody hears it any more.
sound.play(sea(0.4));
assert.equal(started.length, 2);
assert.equal(sound.now, 'sea-0');
sound.play('');
assert.equal(sound.now, '');
assert.ok(waves.node.stops! > 5);

// A broken file is said once, and the rest goes on.
sound.play('once\tbroken\t0\t0\t1\t0.3\t0\t15000');
await settle();
assert.match(sound.wrong, /^broken: /);
sound.play('once\tbroken\t0\t0\t1\t0.3\t0\t15000');
assert.equal(asked.filter((f) => f === 'broken.mp3').length, 1);

// No more than enough at once.
const before = started.length;
for (let n = 0; n < 99; n++) sound.play(step(0));
assert.ok(started.length - before < 40, `${started.length - before} steps at once`);
started.forEach((s) => s.node.onended?.());

// The engine is asked now and then, and not at all while nobody listens.
let times = 0;
const ask = (): string => { times++; return ''; };
for (let now = 1000; now < 2000; now += 1000 / 60) sound.frame(now, ask);
assert.ok(times >= 9 && times <= 16, `asked ${times} times in a second`);
sound.on = false;
await settle();
assert.equal(made[0].state, 'suspended');
times = 0;
sound.frame(9000, ask);
sound.on = true;
await settle();
sound.volume = 0;
sound.frame(9100, ask);
assert.equal(times, 0);
sound.volume = 70;
page.hidden = true;
listens.get('visibilitychange')!();
await settle();
assert.equal(made[0].state, 'suspended', 'a page that nobody sees is silent');
page.hidden = false;
listens.get('visibilitychange')!();
await settle();
assert.equal(made[0].state, 'running');
assert.equal(made.length, 1);
console.log('The sound works.');
