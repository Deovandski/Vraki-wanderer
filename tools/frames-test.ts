// The performance counter of the debug screen (src/scripts/walk/frames.ts), without a browser. Part of `npm run engine:test`.
// The cases are those of Sinoi-the-fisherman's game/tests/test_fps_graph.gd, which it comes from.
import assert from 'node:assert/strict';
import { FRAMES, Frames, GREEN, HIGH, PAINT, RED, STEPS, YELLOW, colour } from '../src/scripts/walk/frames.ts';

const frame = (ms: number, steps = 0, paint = 0) => ({ ms, steps, paint });
const inTime = frame(1000 / 60);
/** The dots of the bar that is so many frames old, from the bottom up. */
const bar = (f: Frames, old = 0): number[] => Array.from({ length: HIGH }, (_, up) => f.dots[(HIGH - 1 - up) * FRAMES + FRAMES - 1 - old]);
const high = (f: Frames, old = 0): number => bar(f, old).filter((c) => [GREEN, YELLOW, RED, STEPS, PAINT].includes(c)).length;

const f = new Frames();
f.reset();
assert.equal(f.rate, 0);
assert.ok(!f.add(frame(900)) && !f.add(frame(900)), 'the first two frames at a place are its loading');
assert.equal(f.hitches, 0);

for (let i = 0; i < 57; i++) f.add(inTime);
assert.equal(Math.round(f.rate), 60);
for (const ms of [40, 25, 70]) f.add(frame(ms));
assert.equal(f.hitches, 2, 'two frames past 33 ms are hitches');
assert.equal(f.worst, 70);
assert.ok(f.rate > 45 && f.rate < 60, `the rate drops with them: ${f.rate}`);
assert.deepEqual([16, 25, 40].map(colour), [GREEN, YELLOW, RED]);
assert.deepEqual([high(f), high(f, 1), high(f, 2), high(f, 3)], [16, 8, 13, 5], 'a bar is as high as its frame took, and moves to the left');
assert.equal(bar(f)[0], RED);
assert.equal(bar(f, 1)[0], YELLOW);

for (let i = 0; i < 100; i++) f.add(inTime);
assert.equal(Math.round(f.rate), 60, 'only the last frames are in the rate');
assert.equal(f.hitches, 2, 'and the hitches since one came here stay');

f.add(frame(50, 12.5, 25));
assert.deepEqual([STEPS, PAINT, RED].map((c) => bar(f).filter((d) => d === c).length), [4, 8, 4], 'a bar shows what the engine took of it');
f.add(frame(10, 30, 30));
assert.equal(high(f), 3, 'the parts are never more than the frame');

f.reset();
assert.deepEqual([f.hitches, f.worst, f.rate], [0, 0, 0], 'another place begins anew');

// What it costs: next to nothing beside the 16 ms of a frame.
const started = performance.now();
for (let i = 0; i < 100_000; i++) f.add(inTime);
const each = (performance.now() - started) / 100_000;
assert.ok(each < 0.05, `${each} ms for a frame`);
console.log(`The performance counter works, and takes ${(each * 1000).toFixed(1)} millionths of a second for a frame.`);
