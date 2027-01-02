// Finds what a device can do, while somebody walks: it times the real pictures, and goes a step down when they come too late
// or a step up when there is time to spare. A step is a level with its extras (`STEPS` in levels.ts). It knows nothing of a page, so tools/graphics-test.ts can call it
// with pretended devices.
//
// How it decides, after the performance monitors of drei and of the three.js forum (the links are in
// docs/decisions/27-three-levels-and-a-watch.md):
// - It looks at windows of 60 pictures, and at the one of each that three of four are faster than. So a single hitch
//   changes nothing.
// - For a few seconds after one arrives somewhere, or after a change, it doesn't look: the town and the land come onto the
//   graphics card then.
// - Down: three of the last four windows are slower than 48 pictures a second.
// - Up: five windows in a row are in time for 60 a second, and the engine needs less than 40% of that time itself.
// - Ultra is only for devices with a lot to spare. They get there when the engine needs less than 4 ms of a picture, and go
//   back when the pictures come clearly slower than the best ones did, even if they are still in time for 60 a second.
// - A step that was too slow isn't tried again during the visit. So it can't go up and down for ever.
// - A screen shows a picture at its next tick, so a lower step can be no faster for the eye although it is less work. Then
//   it looks at the lowest step right away. When that one is in time, it climbs from there as far as it can. When even that
//   is no faster, something else holds the pictures back, like a phone that saves its battery: the first step comes back
//   and stays.
import { LADDER, STEPS, type Step } from './levels.ts'; // with its ending, for tools/graphics-test.ts

const WINDOW = 60;
/** How long it doesn't look, in milliseconds. */
export const SETTLE = 4000;
const IN_TIME = 1000 / 60;
const LATE = IN_TIME * 1.25;
const ON_TIME = IN_TIME * 1.1;
const TO_SPARE = IN_TIME * 0.4;
/** What the engine may need at most before it tries ultra, in milliseconds. */
const ULTRA_TO_SPARE = 4;
/** So much slower than the best pictures is too slow for ultra. Nobody misses anything at 110 a second. */
const [SLOWER, FINE] = [1.35, 1000 / 110];
/** A lower step has to be this much faster to be worth it. */
const WORTH = 0.9;

export class Watch {
  /** What it did last, for the debug screen. */
  says = '';
  private at: number;
  private ladder: readonly Step[];
  /** The lowest and the highest step it still goes to. */
  private low = 0;
  private high: number;
  private ms: number[] = [];
  private work: number[] = [];
  /** How long a picture took in the last windows, and the time to spare in them. */
  private windows: { ms: number; work: number }[] = [];
  private wait = SETTLE;
  /** After a step down: how long a picture took before it, and on which step. */
  private before?: { ms: number; at: number };
  /** The fastest window so far, and the limit at that time. */
  private best = { ms: Infinity, limit: 0 };
  /** It climbs from the lowest step: then being in time is enough to try the next one. */
  private climbs = false;
  /** The most pictures a second that somebody allows, or 0. */
  limit = 0;

  /** Somebody who picked their extras only needs the steps that change the level. */
  constructor(step: Step, ladder: readonly Step[] = LADDER) {
    this.ladder = ladder;
    const same = ladder.findIndex((s) => STEPS[s].level === STEPS[step].level);
    this.high = ladder.length - 1;
    this.at = ladder.includes(step) ? ladder.indexOf(step) : same < 0 ? this.high : same;
  }

  get step(): Step { return this.ladder[this.at]; }

  /** Something else than walking takes time now: loading, or a menu. It looks again after a while. */
  rest(): void {
    [this.ms, this.work, this.windows, this.wait] = [[], [], [], SETTLE];
  }

  /** One more picture: how long it was since the last one, and what the engine took of that. Says the step to go to. */
  frame(ms: number, work: number): Step | undefined {
    if (this.wait > 0) { this.wait -= ms; return undefined; }
    this.ms.push(ms);
    this.work.push(work);
    if (this.ms.length < WINDOW) return undefined;
    this.windows.push({ ms: part(this.ms, 0.75), work: part(this.work, 0.9) });
    [this.ms, this.work] = [[], []];
    if (this.windows.length > 5) this.windows.shift();
    return this.decide();
  }

  private decide(): Step | undefined {
    // Somebody who allows only 30 a second has longer for each.
    const longer = this.limit ? Math.max(1, 1000 / this.limit / IN_TIME) : 1;
    const last = this.windows.slice(-4);
    const ms = part(last.map((w) => w.ms), 0.5);
    if (this.best.limit !== this.limit) this.best = { ms: Infinity, limit: this.limit };
    this.best.ms = Math.min(this.best.ms, last[last.length - 1].ms);
    const most = this.step === 'ultra' ? Math.min(LATE * longer, Math.max(FINE, this.best.ms * SLOWER)) : LATE * longer;
    const late = last.filter((w) => w.ms > most).length >= 3;
    if (this.before && last.length >= 3) {
      const was = this.before;
      if (late && ms > was.ms * WORTH) {
        const why = `no faster on ${this.name} (${ms.toFixed(0)} ms a picture, ${was.ms.toFixed(0)} before)`;
        if (this.at > this.low) {
          [this.high, this.climbs] = [this.at - 1, true];
          return this.go(this.low, why);
        }
        this.before = undefined;
        [this.low, this.high, this.climbs] = [was.at, was.at, false];
        return this.go(was.at, `${why}, so something else holds it back`);
      }
      this.before = undefined;
    }
    if (late) {
      if (this.at <= this.low) return undefined;
      [this.high, this.before, this.climbs] = [this.at - 1, { ms, at: this.at }, false];
      return this.go(this.at - 1, `${ms.toFixed(0)} ms a picture on ${this.name} was too slow${ms <= LATE * longer ? ` (${this.best.ms.toFixed(0)} at best)` : ''}`);
    }
    const spare = this.ladder[this.at + 1] === 'ultra' ? ULTRA_TO_SPARE : this.climbs ? Infinity : TO_SPARE;
    const early = this.windows.length === 5 && this.windows.every((w) => w.ms <= ON_TIME * longer && w.work <= spare);
    if (!early || this.at >= this.high) return undefined;
    return this.go(this.at + 1, `${part(this.windows.map((w) => w.work), 0.5).toFixed(1)} ms of work a picture on ${this.name} left time to spare`);
  }

  private get name(): string { return STEPS[this.step].says; }

  private go(to: number, why: string): Step {
    const from = this.name;
    this.at = to;
    this.says = `${from} to ${this.name}: ${why}`;
    this.rest();
    return this.step;
  }
}

/** The one that so much of a list is smaller than. */
function part(list: number[], much: number): number {
  const sorted = [...list].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * much))];
}

/** Lets only so many pictures through a second. On the average it is that many, whatever the screen does. */
export class Pace {
  limit = 0;
  private due = 0;

  ready(now: number): boolean {
    if (!this.limit) return true;
    // A screen's own clock is never quite even.
    if (now < this.due - 1) return false;
    const each = 1000 / this.limit;
    this.due = now - this.due > each ? now + each : this.due + each;
    return true;
  }
}
