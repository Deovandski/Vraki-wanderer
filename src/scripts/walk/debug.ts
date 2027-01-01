// The debug screen, in the manner of Minecraft's F3. The engine writes the lines (engine/web/src/debug.rs), and this puts
// them on the screen, with the frame rate and a link to the very line of the Atlas's file that made what one looks at.
import type { Wanderer, World } from './engine';
import { FrameGraph, type Frame } from './frames';

interface Parts { left: HTMLElement; right: HTMLElement; whole: HTMLElement; graph: HTMLElement }

export class DebugScreen {
  /** More lines, for what the page itself knows. */
  readonly notes = new Map<string, string>();
  /** The last second of frames, as bars. */
  private graph: FrameGraph;
  private el: Parts;
  private atlas: World['atlas'];
  private wanderer: Wanderer;
  private frames = 0;
  private slowest = 0;
  private since = performance.now();
  private told = '';

  constructor(el: Parts, atlas: World['atlas'], wanderer: Wanderer) {
    [this.el, this.atlas, this.wanderer] = [el, atlas, wanderer];
    this.graph = new FrameGraph(el.graph);
  }

  get on(): boolean { return !this.el.whole.hidden; }
  set on(on: boolean) {
    this.el.whole.hidden = !on;
    this.told = '';
    this.since = 0; // now
    this.graph.reset();
  }

  /** One is at another place: its frames are counted from the start. */
  arrived(): void { this.graph.reset(); }

  /** Once a frame: how long it was since the last one, and what the engine took of that, in milliseconds. */
  frame(now: number, frame: Frame): void {
    this.frames++;
    this.slowest = Math.max(this.slowest, frame.steps + frame.paint);
    if (!this.on) return;
    if (frame.ms > 0) this.graph.add(frame);
    if (now - this.since < 250) return;
    this.graph.say();
    const rate = this.since ? `${Math.round((this.frames * 1000) / (now - this.since))} a second, ${this.slowest.toFixed(1)} ms of work at most` : '…';
    [this.frames, this.slowest, this.since] = [0, 0, now];
    const note = ([name, words]: [string, string]): string => `left\t${name}\t${words}\n`;
    // What the picture costs is beside how fast it is.
    const graphics = [...this.notes].filter(([name]) => name === 'graphics').map(note).join('');
    const notes = [...this.notes].filter(([name]) => name !== 'graphics').map(note).join('');
    const words = `left\tframes\t${rate}\n${graphics}${this.wanderer.debug()}left\t\t\nleft\tAtlas\t${this.atlas.commit.slice(0, 7)} of ${this.atlas.date}\n${notes}`;
    if (words === this.told) return;
    this.told = words;
    const sides = { left: [] as Node[], right: [] as Node[] };
    for (const line of words.split('\n')) {
      const [side, name, text] = line.split('\t');
      if (side === 'left' || side === 'right') sides[side].push(this.line(name, text));
    }
    this.el.left.replaceChildren(...sides.left);
    // A link that is replaced while it is pressed or has the focus is a link nobody can open.
    if (!this.el.right.matches(':hover, :focus-within')) this.el.right.replaceChildren(...sides.right);
  }

  private line(name: string, text: string): HTMLElement {
    const p = document.createElement('p');
    p.dataset.line = name;
    if (!name) return p;
    const span = document.createElement('span');
    const key = document.createElement('b');
    key.textContent = name;
    span.append(key, ' ');
    if (name === 'file') {
      const a = document.createElement('a');
      a.href = `${this.atlas.repo}/blob/${this.atlas.commit}/${text}`;
      a.target = '_blank';
      a.rel = 'noopener';
      a.textContent = text;
      span.append(a);
    } else span.append(text);
    p.append(span);
    return p;
  }
}
