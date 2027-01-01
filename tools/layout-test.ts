// How the picture shares the screen (src/scripts/walk/layout.ts): npm run engine:test runs it.
import assert from 'node:assert/strict';
import { arrange, ASIDE, BELOW, BETWEEN, LINES_ABOVE, padSize } from '../src/scripts/walk/layout.ts';

for (const [width, height] of [[360, 520], [360, 640], [390, 734], [412, 915], [430, 932], [768, 914], [820, 1180]]) {
  for (const debug of [false, true]) {
    const { above, high, shape, strip } = arrange(width, height, true, debug);
    const of = `${width} by ${height}, debug ${debug}`;
    assert.ok(Math.abs(above + high + BELOW - height) < 0.01, `the picture ends where the buttons begin: ${of}`);
    assert.ok(Math.abs(high * shape - width) < 0.01 || high === height - BELOW, `it is as wide as the screen: ${of}`);
    assert.ok(!strip || (debug && above >= LINES_ABOVE - 0.01), `the lines have their room: ${of}`);
    assert.ok(debug || above < 1 || shape === 0.5, `without them nothing is left over: ${of}`);
  }
}
// The Time Keeper and the purse have their room between the pads, on the narrowest phone too.
for (let width = 292; width <= 820; width++) {
  const pad = padSize(width);
  assert.ok(width - 2 * (pad + ASIDE) >= BETWEEN - 0.01, `nothing is covered at ${width}: ${pad}`);
  assert.ok(pad >= 80 && pad <= 134 && pad + 12 <= BELOW - 60, `${pad}`);
}
assert.ok(arrange(390, 734, true, true).strip);
assert.ok(!arrange(360, 520, true, true).strip, 'on a short screen the lines stay on the picture');
// A wide screen is as it was.
assert.deepEqual(arrange(1600, 900, false, true), { above: 0, high: 900, shape: 1600 / 900, strip: false });
console.log('The picture ends where the touch pads begin.');
