// Finds the level a device can do, while somebody walks: it times the real pictures, and goes a level down when they come
// too late or a level up when there is time to spare. It knows nothing of a page, so tools/graphics-test.ts can call it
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
// - A level that was too slow isn't tried again during the visit. So it can't go up and down for ever.
// - When a lower level is no faster, something else holds the pictures back, like a phone that saves its battery. Then the
//   better level comes back and stays.
import { ORDER, type Level } from './levels.ts'; // with its ending, for tools/graphics-test.ts

const WINDOW = 60;
/** How long it doesn't look, in milliseconds. */
export const SETTLE = 4000;
const IN_TIME = 1000 / 60;
const LATE = IN_TIME * 1.25;
const ON_TIME = IN_TIME * 1.1;
const TO_SPARE = IN_TIME * 0.4;
/** A lower level has to be this much faster to be worth it. */
const WORTH = 0.9;

export class Watch {
  /** What it did last, for the debug screen. */
  says = '';
  private at: number;
  private from = ORDER[0];
  /** The lowest and the highest level it still goes to. */
  private low = 0;
  private high = ORDER.length - 1;
  private ms: number[] = [];
  private work: number[] = [];
  /** How long a picture took in the last windows, and the time to spare in them. */
  private windows: { ms: number; work: number }[] = [];
  private wait = SETTLE;
  /** After a step down: how long a picture took before it. */
  private before?: number;
  /** The most pictures a second that somebody allows, or 0. */
  limit = 0;

  constructor(level: Level) {
    this.at = ORDER.indexOf(level);
  }

  get level(): Level { return ORDER[this.at]; }

  /** Something else than walking takes time now: loading, or a menu. It looks again after a while. */
  rest(): void {
    [this.ms, this.work, this.windows, this.wait] = [[], [], [], SETTLE];
  }

  /** One more picture: how long it was since the last one, and what the engine took of that. Says the level to go to. */
  frame(ms: number, work: number): Level | undefined {
    if (this.wait > 0) { this.wait -= ms; return undefined; }
    this.ms.push(ms);
    this.work.push(work);
    if (this.ms.length < WINDOW) return undefined;
    this.windows.push({ ms: part(this.ms, 0.75), work: part(this.work, 0.9) });
    [this.ms, this.work] = [[], []];
    if (this.windows.length > 5) this.windows.shift();
    return this.decide();
  }

  private decide(): Level | undefined {
    // Somebody who allows only 30 a second has longer for each.
    const longer = this.limit ? Math.max(1, 1000 / this.limit / IN_TIME) : 1;
    const last = this.windows.slice(-4);
    const ms = part(last.map((w) => w.ms), 0.5);
    const late = last.filter((w) => w.ms > LATE * longer).length >= 3;
    if (this.before !== undefined && last.length >= 3) {
      const was = this.before;
      this.before = undefined;
      if (late && ms > was * WORTH) {
        this.low = this.at + 1;
        return this.go(this.at + 1, `no faster on ${this.level} (${ms.toFixed(0)} ms a picture, ${was.toFixed(0)} before), so something else holds it back`);
      }
    }
    if (late) {
      if (this.at <= this.low) return undefined;
      this.high = this.at - 1;
      this.before = ms;
      return this.go(this.at - 1, `${ms.toFixed(0)} ms a picture on ${this.level} was too slow`);
    }
    const early = this.windows.length === 5 && this.windows.every((w) => w.ms <= ON_TIME * longer && w.work <= TO_SPARE);
    if (!early || this.at >= this.high) return undefined;
    return this.go(this.at + 1, `${part(this.windows.map((w) => w.work), 0.5).toFixed(1)} ms of work a picture on ${this.level} left time to spare`);
  }

  private go(to: number, why: string): Level {
    [this.from, this.at] = [this.level, to];
    this.says = `${this.from} to ${this.level}: ${why}`;
    this.rest();
    return this.level;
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
