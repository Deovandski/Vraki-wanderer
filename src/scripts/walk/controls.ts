// Keys, mouse and thumbs, turned into what the walker wants. Nothing here knows about the engine. Which key does what is in
// keys.ts.
import { KEYS, type Held } from './keys';

/** What the walker should do now: ahead and aside from -1 to 1, turning in radians a second, and up from -1 to 1 for
 *  whoever flies. `nod` turns the head up, in half pictures a second. */
export interface Intent { ahead: number; aside: number; turn: number; nod: number; run: boolean; climb: number }

type Pad = 'walk' | 'look';

interface Options {
  /** What a finger or the mouse is dragged over. */
  stage: HTMLElement;
  /** The ring that shows under the left thumb, with a knob in it. */
  stick: HTMLElement;
  /** The two rings under the picture of an upright phone: the one walks, and the other looks around. */
  pads: Record<Pad, HTMLElement>;
  /** Told how far to turn the head: radians clockwise, and half pictures up. */
  look: (clockwise: number, up: number) => void;
  /** Told of a click or a tap: where on the page, or nothing while the mouse is held. Says whether something was there. */
  press: (at?: [x: number, y: number]) => boolean;
  /** Whether the walk is on. Keys do nothing while it isn't. */
  on: () => boolean;
}

const TURN = 1.9;            // radians a second, with the arrow keys
const MOUSE = 0.0026;        // radians for a pixel of the mouse
const THUMB = 0.0075;        // and of a thumb
const REACH = 52;            // how far the thumb on the picture goes, in pixels
const PAD_TURN = 2.4;        // radians a second, with a thumb at the edge of the pad
const PAD_NOD = 1.6;         // and half pictures a second
const TAP = 350;             // a finger that is up again after so many milliseconds
const STILL = 10;            // and went no farther than so many pixels only tapped

export class Controls {
  private o: Options;
  private held = new Set<string>(); // the keys' codes, so that letting go of one of two that do the same stops nothing
  private thumb = { id: -1, x: 0, y: 0, ahead: 0, aside: 0 };
  private drag = { id: -1, x: 0, y: 0 };
  /** The thumb on the pad that looks around: how far it is from the middle, from -1 to 1. */
  private gaze = { id: -1, right: 0, up: 0 };
  /** Where a finger came down, and when, to tell a tap from a drag. */
  private touch = { id: -1, x: 0, y: 0, at: 0 };
  /** The Run button, for thumbs. */
  running = false;
  /** Up and down, by the buttons that a finger holds: 1, -1 or 0. */
  climbing = 0;

  constructor(o: Options) {
    this.o = o;
    addEventListener('keydown', (e) => this.key(e, true));
    addEventListener('keyup', (e) => this.key(e, false));
    addEventListener('blur', () => this.letGo());
    o.stage.addEventListener('pointerdown', (e) => this.down(e));
    o.stage.addEventListener('pointermove', (e) => this.move(e));
    for (const end of ['pointerup', 'pointercancel', 'lostpointercapture'] as const) o.stage.addEventListener(end, (e) => this.up(e));
    document.addEventListener('mousemove', (e) => {
      if (document.pointerLockElement === o.stage) o.look(e.movementX * MOUSE, -e.movementY * MOUSE * 1.4);
    });
  }

  get intent(): Intent {
    const down = new Set([...this.held].map((code) => KEYS.get(code)!.does));
    const on = (k: Held): number => (down.has(k) ? 1 : 0);
    return {
      ahead: on('ahead') - on('back') + this.thumb.ahead,
      aside: on('right') - on('left') + this.thumb.aside,
      turn: (on('turnRight') - on('turnLeft')) * TURN + fine(this.gaze.right) * PAD_TURN,
      nod: fine(this.gaze.up) * PAD_NOD,
      run: down.has('run') || this.running,
      climb: Math.max(-1, Math.min(1, on('up') - on('down') + this.climbing)),
    };
  }

  /** Everything stops, as when a dialog opens. */
  letGo(): void {
    this.held.clear();
    this.climbing = 0;
    this.drag.id = -1;
    this.lift();
    this.rest();
  }

  private key(e: KeyboardEvent, down: boolean): void {
    const what = KEYS.get(e.code);
    // A key goes to the walk only when no field, button or menu has it, and never with Ctrl, Alt or the Windows key.
    const target = e.target instanceof Element ? e.target : null;
    if (!what || (down && (!this.o.on() || e.ctrlKey || e.altKey || e.metaKey || target?.closest('input, select, textarea, dialog')))) return;
    // Space presses the button that has the focus, as everywhere.
    if (down && e.code === 'Space' && target?.closest('button, a')) return;
    if (down) this.held.add(e.code); else this.held.delete(e.code);
    if (down && (e.code.startsWith('Arrow') || e.code === 'Space')) e.preventDefault(); // the page would scroll
  }

  private down(e: PointerEvent): void {
    if (!this.o.on() || (e.target as Element).closest('button, a, input, dialog, .walk-buttons')) return;
    const box = this.o.stage.getBoundingClientRect();
    const pad = (['walk', 'look'] as const).find((p) => this.o.pads[p].contains(e.target as Element));
    if (pad) {
      if (!this.onPad(pad, e)) return;
    } else if (e.pointerType === 'mouse') {
      if (e.button !== 0 || this.o.press(document.pointerLockElement === this.o.stage ? undefined : [e.clientX, e.clientY])) return;
      // The mouse is held until Esc. A browser that won't hold it lets one drag instead.
      try { void Promise.resolve(this.o.stage.requestPointerLock()).catch(() => {}); } catch { /* drag */ }
      this.drag = { id: e.pointerId, x: e.clientX, y: e.clientY };
    } else if (this.thumb.id < 0 && e.clientX - box.left < box.width / 2) {
      this.thumb = { id: e.pointerId, x: e.clientX, y: e.clientY, ahead: 0, aside: 0 };
      this.o.stick.style.translate = `${e.clientX - box.left}px ${e.clientY - box.top}px`;
      this.o.stick.dataset.held = '';
    } else if (this.drag.id < 0) {
      this.drag = { id: e.pointerId, x: e.clientX, y: e.clientY };
    }
    if (!pad && e.pointerType !== 'mouse') this.touch = { id: e.pointerId, x: e.clientX, y: e.clientY, at: e.timeStamp };
    this.o.stage.setPointerCapture(e.pointerId);
    e.preventDefault();
  }

  /** A thumb comes down on a pad. It counts from the middle of the pad, so it walks or looks at once. */
  private onPad(pad: Pad, e: PointerEvent): boolean {
    if ((pad === 'walk' ? this.thumb : this.gaze).id >= 0) return false;
    const [x, y] = middle(this.o.pads[pad]);
    if (pad === 'walk') this.thumb = { id: e.pointerId, x, y, ahead: 0, aside: 0 };
    else this.gaze = { id: e.pointerId, right: 0, up: 0 };
    this.o.pads[pad].dataset.held = '';
    this.move(e);
    return true;
  }

  private move(e: PointerEvent): void {
    if (e.pointerId === this.thumb.id) {
      const [x, y] = within(e, [this.thumb.x, this.thumb.y], this.o.pads.walk.dataset.held === undefined ? REACH : reach(this.o.pads.walk));
      [this.thumb.ahead, this.thumb.aside] = [-y, x];
      knob(this.o.stick, x, y, REACH);
      knob(this.o.pads.walk, x, y, reach(this.o.pads.walk));
    } else if (e.pointerId === this.gaze.id) {
      const [x, y] = within(e, middle(this.o.pads.look), reach(this.o.pads.look));
      [this.gaze.right, this.gaze.up] = [x, -y];
      knob(this.o.pads.look, x, y, reach(this.o.pads.look));
    } else if (e.pointerId === this.drag.id && document.pointerLockElement !== this.o.stage) {
      const by = e.pointerType === 'mouse' ? MOUSE * 1.6 : THUMB;
      this.o.look((e.clientX - this.drag.x) * by, (this.drag.y - e.clientY) * by);
      [this.drag.x, this.drag.y] = [e.clientX, e.clientY];
    }
  }

  private up(e: PointerEvent): void {
    if (e.pointerId === this.thumb.id) this.lift();
    if (e.pointerId === this.gaze.id) this.rest();
    if (e.pointerId === this.drag.id) this.drag.id = -1;
    if (e.pointerId !== this.touch.id) return;
    const { x, y, at } = this.touch;
    this.touch.id = -1;
    if (e.type === 'pointerup' && e.timeStamp - at < TAP && Math.hypot(e.clientX - x, e.clientY - y) < STILL) this.o.press([x, y]);
  }

  private lift(): void {
    this.thumb = { id: -1, x: 0, y: 0, ahead: 0, aside: 0 };
    for (const ring of [this.o.stick, this.o.pads.walk]) free(ring);
  }

  private rest(): void {
    this.gaze = { id: -1, right: 0, up: 0 };
    free(this.o.pads.look);
  }
}

/** Near the middle a thumb turns the head slowly, to aim, and at the edge fast. */
const fine = (v: number): number => v * Math.abs(v);

function middle(el: HTMLElement): [number, number] {
  const box = el.getBoundingClientRect();
  return [box.left + box.width / 2, box.top + box.height / 2];
}

/** How far a thumb goes on a pad, which is smaller on a narrow phone. */
const reach = (pad: HTMLElement): number => pad.getBoundingClientRect().width * 0.38;

/** How far a thumb is from there, as a share of how far it goes: at most 1, on every side. */
function within(e: PointerEvent, [left, top]: [number, number], most: number): [number, number] {
  const [x, y] = [(e.clientX - left) / most, (e.clientY - top) / most];
  const far = Math.max(1, Math.hypot(x, y));
  return [x / far, y / far];
}

/** Where the knob of a ring is. */
function knob(ring: HTMLElement, x: number, y: number, most: number): void {
  ring.style.setProperty('--x', `${x * most}px`);
  ring.style.setProperty('--y', `${y * most}px`);
}

function free(ring: HTMLElement): void {
  delete ring.dataset.held;
  knob(ring, 0, 0, 0);
}
