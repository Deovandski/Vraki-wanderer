// The Graphics window of the walk's menu (src/components/WalkGraphics.astro): what somebody chose, what the walk found by
// itself, and the engine told of both.
import { load, save } from '../saved';
import type { Wanderer } from './engine';
import { bits, CHOICES, EXTRAS, extrasOf, guess, ladder, LEVELS, LINES, ORDER, STEPS, valid } from './levels';
import type { Choice, Device, Extra, Level, Reach, Step } from './levels';
import { Pace, Watch } from './watch';

const REACH = ['sight', 'people', 'detail', 'smooth'] as const;

/** What the card of a canvas calls itself. Nothing for a canvas that the processor paints. */
export function cardOf(canvas: HTMLCanvasElement): string | undefined {
  const gl = canvas.getContext('webgl2');
  if (!gl) return undefined;
  const plain = String(gl.getParameter(gl.RENDERER));
  // Firefox tells it right away, the others only so.
  if (!/^webkit|^mozilla/i.test(plain)) return plain;
  const told = gl.getExtension('WEBGL_debug_renderer_info');
  return told ? String(gl.getParameter(told.UNMASKED_RENDERER_WEBGL)) : plain;
}

export class Graphics {
  readonly pace = new Pace();
  private el: HTMLDialogElement;
  private wanderer: Wanderer;
  /** The picture has other lines now. */
  private resize: () => void;
  private choice: Choice;
  private first: { level: Level; why: string; strong: boolean };
  private watch: Watch;
  private painted = LINES;
  /** Can the painter do the extras? Only a graphics card can, and not every one. */
  private able: boolean;
  private unable = '';

  constructor(el: HTMLDialogElement, wanderer: Wanderer, canvas: HTMLCanvasElement, resize: () => void) {
    [this.el, this.wanderer, this.resize] = [el, wanderer, resize];
    this.choice = valid(load().graphics);
    const about = navigator as Navigator & { deviceMemory?: number };
    const device: Device = { card: cardOf(canvas), memory: about.deviceMemory, cores: about.hardwareConcurrency };
    this.first = guess(device);
    this.able = device.card !== undefined;
    this.watch = this.watches(this.begins());
    for (const list of el.querySelectorAll('select')) list.addEventListener('change', () => this.chosen(list.name, list.value));
    for (const box of this.boxes) box.addEventListener('change', () => this.ticked());
    document.addEventListener('visibilitychange', () => this.watch.rest());
    this.changed();
  }

  /** How many lines high somebody wants the picture. */
  get lines(): number { return this.choice.lines ?? LINES; }

  private watches(from: Step): Watch { return new Watch(from, ladder(this.first.strong, this.choice.extras !== undefined)); }
  private begins(): Step {
    // The processor of a phone that lost its card can't do what the card could.
    return this.first.why === 'no graphics card' ? 'low' : (this.choice.found ?? this.first.level);
  }
  private get boxes(): HTMLInputElement[] { return [...this.el.querySelectorAll<HTMLInputElement>('input[name="extras"]')]; }
  private get extras(): readonly Extra[] {
    const { level, extras } = this.choice;
    if (!this.able) return [];
    return extras ?? (level ? extrasOf(level) : STEPS[this.watch.step].extras);
  }
  private get auto(): boolean { return this.choice.level === undefined; }
  private get reach(): Reach {
    const { level, own } = this.choice;
    return level === 'own' ? own! : LEVELS[level ?? STEPS[this.watch.step].level];
  }

  open(): void {
    this.show();
    this.el.showModal();
  }

  /** One is somewhere else. */
  arrived(): void { this.watch.rest(); }

  /** Once a picture. While something is open over the walk, the world stands still and there is nothing to measure. */
  frame(ms: number, work: number): void {
    if (!this.auto) return;
    if (document.querySelector('dialog[open]')) return this.watch.rest();
    const step = this.watch.frame(ms, work);
    if (!step) return;
    this.keep({ found: step });
    this.changed();
  }

  /** For the debug screen. */
  get says(): string {
    const { sight, people, detail, smooth } = this.reach;
    const extras = this.extras.length ? `, with ${this.extras.join(', ')}` : this.unable && `, no extras: ${this.unable}`;
    const what = `${sight} m, people ${people} m, detail ${detail}, smoothing ${smooth}${extras}`;
    if (!this.auto) return `${this.choice.level === 'own' ? 'own choice' : `${this.choice.level}, chosen`} (${what})`;
    const why = this.watch.says || (this.choice.found ? 'found on an earlier visit' : `first guess: ${this.first.why}`);
    return `${STEPS[this.watch.step].level}, by itself; ${why} (${what})`;
  }

  private chosen(name: string, value: string): void {
    if (name === 'level') {
      if (value === 'auto') {
        // Whoever asks for it again wants it looked at anew.
        this.keep({ level: undefined, found: undefined, extras: undefined });
        this.watch = this.watches(this.first.level);
      } else if (value === 'own') this.keep({ level: 'own', own: { ...this.reach } });
      else this.keep({ level: ORDER.find((l) => l === value) });
    } else if (name === 'lines' || name === 'limit') this.keep({ [name]: Number(value) });
    else this.keep({ level: 'own', own: { ...this.reach, [name]: Number(value) } });
    this.changed();
    this.show();
  }

  private ticked(): void {
    const on = this.boxes.filter((b) => b.checked).map((b) => b.value);
    this.keep({ extras: EXTRAS.filter((e) => on.includes(e)) });
    this.watch = this.watches(this.watch.step);
    this.changed();
    this.show();
  }

  private keep(some: Partial<Choice>): void {
    this.choice = valid({ ...this.choice, ...some });
    save({ graphics: this.choice });
  }

  /** Something was chosen or found. */
  private changed(): void {
    this.pace.limit = this.watch.limit = this.choice.limit ?? 0;
    this.watch.rest();
    this.tell(this.painted);
    try {
      this.wanderer.extras(bits(this.extras));
    } catch (e) {
      // The picture stays as it was. The debug screen says why.
      console.warn('No graphics extras:', e);
      [this.able, this.unable] = [false, String(e)];
    }
    this.resize();
  }

  /** Tells the engine, and how many lines the picture has now: the page knows how many of them the screen can show. */
  tell(lines: number): void {
    this.painted = lines;
    const { sight, people, detail, smooth } = this.reach;
    this.wanderer.graphics(lines, sight, people, detail, smooth);
  }

  /** Puts the lists where they belong. */
  private show(): void {
    const list = (name: string): HTMLSelectElement => this.el.querySelector(`select[name="${name}"]`)!;
    list('level').value = this.choice.level ?? 'auto';
    for (const k of REACH) list(k).value = String(this.reach[k]);
    list('lines').value = String(this.lines);
    list('limit').value = String(this.choice.limit ?? CHOICES.limit[0]);
    for (const box of this.boxes) [box.checked, box.disabled] = [this.extras.some((e) => e === box.value), !this.able];
    this.el.querySelector<HTMLElement>('[data-walk="graphics-unable"]')!.hidden = this.able;
    this.el.querySelector('[data-walk="graphics-says"]')!.textContent = this.says;
    for (const now of this.el.querySelectorAll<HTMLElement>('[data-found]')) now.hidden = !this.auto || now.dataset.found !== STEPS[this.watch.step].level;
  }
}
