// The performance counter of the debug screen: the last 60 frames, one bar each. Deovandski, 2026-12-31: "can you also
// add a performance counter (steal the one from sinoi) that shows fps over time?" It is the counter of
// Sinoi-the-fisherman (game/scripts/autoload/fps_graph.gd, #550 and #585), written anew: the same bars, colours, limits
// and numbers.
//
// A bar is as high as its frame took: green up to 17 ms, yellow up to 33 ms, and red past that, which is a hitch. Its
// lowest part is the engine's own steps (blue), then its painting (purple). The rest is outside the engine: waiting for
// the screen, the graphics card, the browser. Over the bars stand the frame rate, the longest frame and how many hitches
// there were since one came to this place.
//
// Each frame writes one bar into a picture of 60 x 16 dots and nothing else. The numbers change four times a second.

/** How many frames it shows: a second at 60 frames a second. */
export const FRAMES = 60;
/** How high the bars can get, in dots, and the milliseconds that fill them. */
export const HIGH = 16;
const FULL = 50;
/** Up to here a frame is in time for 60 a second, or for 30. */
const GOOD = 1000 / 60 + 0.5;
const FAIR = 1000 / 30 + 0.5;
/** Frames that don't count after one comes to a place: they are the loading. */
const SETTLE = 2;

/** 0xAABBGGRR, as a picture has its dots. */
export const GREEN = 0xff4dc763;
export const YELLOW = 0xff34aefe;
export const RED = 0xff443be4;
export const STEPS = 0xfff5e82c;
export const PAINT = 0xff8850b5;
const LINE = 0x2effffff;

export interface Frame { ms: number; steps: number; paint: number }

/** The last frames, and what there is to say about them. It knows nothing of a page, so the tests can call it. */
export class Frames {
  readonly dots = new Uint32Array(FRAMES * HIGH);
  worst = 0;
  hitches = 0;
  private last: number[] = [];
  private settle = SETTLE;

  /** Begins anew: at a new place, or after the page was out of sight. */
  reset(): void {
    this.last = [];
    [this.worst, this.hitches, this.settle] = [0, 0, SETTLE];
    this.dots.fill(0);
    for (let x = 0; x < FRAMES; x++) this.draw(x);
  }

  /** One more frame. Says whether it counts. */
  add(frame: Frame): boolean {
    if (this.settle > 0) { this.settle--; return false; }
    this.last.push(frame.ms);
    if (this.last.length > FRAMES) this.last.shift();
    this.worst = Math.max(this.worst, frame.ms);
    if (frame.ms > FAIR) this.hitches++;
    this.dots.copyWithin(0, 1); // every row one dot to the left; the last column is drawn below
    this.draw(FRAMES - 1, frame);
    return true;
  }

  /** Frames a second, over the ones it shows. */
  get rate(): number {
    const all = this.last.reduce((sum, ms) => sum + ms, 0);
    return all ? (1000 * this.last.length) / all : 0;
  }

  private draw(x: number, frame?: Frame): void {
    const of = (ms: number): number => Math.min(ms / FULL, 1) * HIGH;
    const high = frame ? Math.max(1, Math.round(of(frame.ms))) : 0;
    const part = (ms: number): number => (frame ? Math.round(high * Math.min(ms / frame.ms, 1)) : 0);
    const steps = frame ? part(frame.steps) : 0;
    const paint = frame ? Math.min(high, steps + part(frame.paint)) : 0;
    const lines = [Math.floor(of(GOOD)), Math.floor(of(FAIR))];
    for (let up = 0; up < HIGH; up++) {
      let dot = lines.includes(up) ? LINE : 0;
      if (frame && up < high) dot = up < steps ? STEPS : up < paint ? PAINT : colour(frame.ms);
      this.dots[(HIGH - 1 - up) * FRAMES + x] = dot;
    }
  }
}

export const colour = (ms: number): number => (ms <= GOOD ? GREEN : ms <= FAIR ? YELLOW : RED);

/** The counter on the page: a canvas for the bars, and two places for the numbers. */
export class FrameGraph {
  readonly frames = new Frames();
  private ctx: CanvasRenderingContext2D;
  private image: ImageData;
  private words: HTMLElement;
  private hitches: HTMLElement;

  constructor(el: HTMLElement) {
    const canvas = el.querySelector('canvas')!;
    [canvas.width, canvas.height] = [FRAMES, HIGH];
    this.ctx = canvas.getContext('2d')!;
    this.image = new ImageData(new Uint8ClampedArray(this.frames.dots.buffer), FRAMES, HIGH);
    [this.words, this.hitches] = [el.querySelector('span')!, el.querySelector('b')!];
    this.reset();
    // Nothing is painted while the page is out of sight, and that isn't a slow frame.
    document.addEventListener('visibilitychange', () => this.reset());
  }

  reset(): void {
    this.frames.reset();
    this.ctx.putImageData(this.image, 0, 0);
    this.say();
  }

  add(frame: Frame): void {
    if (this.frames.add(frame)) this.ctx.putImageData(this.image, 0, 0);
  }

  /** The numbers. They need no words, so there is nothing to translate. */
  say(): void {
    const { rate, worst, hitches } = this.frames;
    this.words.textContent = `${Math.round(rate)} fps  ${Math.round(worst)} ms`;
    this.hitches.textContent = String(hitches);
    this.hitches.toggleAttribute('data-some', hitches > 0);
  }
}
