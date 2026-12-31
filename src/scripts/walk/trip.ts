// The small map for somebody on the way from one town to the next: larger, with the whole trip on it, a chevron where one
// is, and a bar under it. "The user can zoom in/out too" (Deovandski, 2026-12-31).
import type { Wanderer } from './engine';

interface Parts { canvas: HTMLCanvasElement; bar: HTMLElement; from: HTMLElement; to: HTMLElement; closer: HTMLButtonElement; farther: HTMLButtonElement }
type Spot = [x: number, y: number];
/** The land from above: what is in its middle, how many metres a dot is, and when it was painted. */
interface Picture { image: HTMLCanvasElement; at: Spot; cell: number; painted: number }

/** The size of the map, in dots. */
const SIZE = [250, 170] as const;
/** How many dots stay free around the trip when all of it shows. */
const MARGIN = 18;
/** How many metres a dot is at the closest, and without a trip at first. */
const CLOSEST = 3.5;
const NO_TRIP = 14;
/** A picture of the land is painted again after so many milliseconds, or when one has gone so many dots. */
const FRESH = 3000;
const GONE = 2;

export class Trip {
  private wanderer: Wanderer;
  private parts: Parts;
  private nameOf: (id: string) => string;
  /** The towns, in metres of the land. */
  private towns?: [id: string, at: Spot][];
  /** Which trip the line is of, and the line. */
  private key = '';
  private line: Spot[] = [];
  /** 0 shows all of the trip, and each step twice as close. */
  private step = 0;
  private closest = 0;
  private land?: Picture;

  constructor(wanderer: Wanderer, parts: Parts, nameOf: (id: string) => string) {
    [this.wanderer, this.parts, this.nameOf] = [wanderer, parts, nameOf];
  }

  /** One step closer, or farther away. */
  zoom(closer: boolean): void {
    this.step = Math.max(0, Math.min(this.closest, this.step + (closer ? 1 : -1)));
  }

  /** Paints the trip. False for somebody in a town, who gets the map of that. */
  paint(now = performance.now()): boolean {
    const w = this.wanderer;
    const trip = w.trip();
    if (!trip && !w.outside()) return false;
    const [x, y, yaw] = w.on_land();
    if (yaw === undefined) return false;
    const [from, to, ...metres] = trip.split('\t');
    const [far, long] = metres.map(Number);
    const key = `${from} ${to} ${long}`;
    if (key !== this.key) {
      const other = !this.key.startsWith(`${from} ${to} `);
      this.key = key;
      const flat = trip ? w.trip_line() : new Float64Array();
      this.line = Array.from({ length: flat.length / 2 }, (_, n) => [flat[2 * n], flat[2 * n + 1]]);
      // By another road between the same two towns it stays as close as it was.
      if (other) this.step = 0;
      if (trip) [this.parts.from.textContent, this.parts.to.textContent] = [this.nameOf(from), this.nameOf(to)];
    }
    this.parts.bar.hidden = !trip;
    if (trip) this.parts.bar.style.setProperty('--done', String(Math.min(1, far / Math.max(1, long))));
    this.draw([x, y], yaw, trip ? far / Math.max(1, long) : 0, from, to, now);
    this.parts.closer.disabled = this.step >= this.closest;
    this.parts.farther.disabled = this.step <= 0;
    return true;
  }

  /** How many metres a dot is, and what is in the middle: as much of the trip as fits, and always the walker. */
  private frame(here: Spot): { cell: number; at: Spot } {
    const all = this.line.length ? this.line : [here];
    const ends = [0, 1].map((i) => [Math.min(...all.map((p) => p[i])), Math.max(...all.map((p) => p[i]))]);
    const whole = this.line.length ? Math.max(CLOSEST, ...ends.map(([a, b], i) => (b - a) / (SIZE[i] - 2 * MARGIN))) : NO_TRIP;
    this.closest = Math.ceil(Math.log2(whole / CLOSEST));
    this.step = Math.min(this.step, this.closest);
    const cell = Math.max(CLOSEST, whole / 2 ** this.step);
    const at = ends.map(([a, b], i) => {
      const half = (SIZE[i] * cell) / 2;
      const room = half - MARGIN * cell;
      const middle = b - a <= 2 * room ? (a + b) / 2 : Math.max(a + room, Math.min(b - room, here[i]));
      return Math.max(here[i] - room, Math.min(here[i] + room, middle));
    }) as Spot;
    return { cell, at };
  }

  private picture(at: Spot, cell: number, now: number): Picture {
    const has = this.land;
    const gone = has ? Math.max(Math.abs(at[0] - has.at[0]), Math.abs(at[1] - has.at[1])) / cell : Infinity;
    if (has && has.cell === cell && gone < GONE && now - has.painted < FRESH) return has;
    const bytes = this.wanderer.land_map(at[0], at[1], cell, ...SIZE);
    const image = has?.image ?? document.createElement('canvas');
    [image.width, image.height] = SIZE;
    image.getContext('2d')!.putImageData(new ImageData(new Uint8ClampedArray(bytes.slice(8)), ...SIZE), 0, 0);
    return (this.land = { image, at, cell, painted: now });
  }

  private draw(here: Spot, yaw: number, done: number, from: string, to: string, now: number): void {
    const { canvas } = this.parts;
    if (canvas.width !== SIZE[0]) [canvas.width, canvas.height] = SIZE;
    const ctx = canvas.getContext('2d')!;
    const { cell, at } = this.frame(here);
    const picture = this.picture(at, cell, now);
    const dot = (p: Spot): Spot => [(p[0] - at[0]) / cell + SIZE[0] / 2, (p[1] - at[1]) / cell + SIZE[1] / 2];
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.setLineDash([]);
    ctx.fillStyle = '#07090a';
    ctx.fillRect(0, 0, ...SIZE);
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(picture.image, ...([0, 1].map((i) => Math.round((picture.at[i] - at[i]) / cell)) as Spot));

    const line = this.line.map(dot);
    const [gone, left] = parted(line, done);
    ctx.lineJoin = ctx.lineCap = 'round';
    stroke(ctx, line, '#07090a', 6);
    ctx.setLineDash([1, 5]);
    stroke(ctx, left, '#ffffff', 3);
    ctx.setLineDash([]);
    stroke(ctx, gone, '#ffd23f', 3);

    this.towns ??= this.wanderer.towns().split('\n').map((l) => { const [id, ...p] = l.split('\t'); return [id, p.map(Number) as Spot]; });
    const square = ([a, b]: Spot, r: number, colour: string): void => {
      ctx.fillStyle = '#07090a';
      ctx.fillRect(a - r - 1.5, b - r - 1.5, 2 * r + 3, 2 * r + 3);
      ctx.fillStyle = colour;
      ctx.fillRect(a - r, b - r, 2 * r, 2 * r);
    };
    for (const [id, p] of this.towns) if (id !== from && id !== to) square(dot(p), id.startsWith('unnamed-') ? 1 : 2, '#f6e6c4');
    if (line.length) { square(line[0], 4, '#ffffff'); square(line[line.length - 1], 4, '#ff4f7b'); }

    ctx.translate(...dot(here));
    ctx.rotate(yaw);
    const chevron: Spot[] = [[-7, 4.5], [0, -5], [7, 4.5]];
    ctx.lineJoin = 'miter';
    ctx.lineCap = 'butt';
    stroke(ctx, [[-8.6, 6.7], [0, -5], [8.6, 6.7]], '#07090a', 8.5);
    stroke(ctx, chevron, '#ffd23f', 4.5);
    ctx.setTransform(1, 0, 0, 1, 0, 0);
  }
}

function stroke(ctx: CanvasRenderingContext2D, line: Spot[], colour: string, wide: number): void {
  if (line.length < 2) return;
  ctx.beginPath();
  line.forEach(([x, y], n) => (n ? ctx.lineTo(x, y) : ctx.moveTo(x, y)));
  ctx.lineWidth = wide;
  ctx.strokeStyle = colour;
  ctx.stroke();
}

/** What of a line lies before such a part of it, from 0 to 1, and what comes after that. */
export function parted(line: Spot[], part: number): [before: Spot[], after: Spot[]] {
  const long = (n: number): number => Math.hypot(line[n][0] - line[n - 1][0], line[n][1] - line[n - 1][1]);
  let left = line.reduce((sum, _, n) => sum + (n ? long(n) : 0), 0) * part;
  for (let n = 1; n < line.length; n++) {
    const piece = long(n);
    if (piece >= left) {
      const t = piece ? left / piece : 0;
      const [a, b] = [line[n - 1], line[n]];
      const at: Spot = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
      return [[...line.slice(0, n), at], [at, ...line.slice(n)]];
    }
    left -= piece;
  }
  return [line, []];
}
