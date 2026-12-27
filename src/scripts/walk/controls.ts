// Keys, mouse and thumbs, turned into what the walker wants. Nothing here knows about the engine.

/** What the walker should do now: ahead and aside from -1 to 1, turning in radians a second. */
export interface Intent { ahead: number; aside: number; turn: number; run: boolean }

interface Options {
  /** What a finger or the mouse is dragged over. */
  stage: HTMLElement;
  /** The ring that shows under the left thumb, with a knob in it. */
  stick: HTMLElement;
  /** Told how far to turn the head: radians clockwise, and half pictures up. */
  look: (clockwise: number, up: number) => void;
  /** Whether the walk is on. Keys do nothing while it isn't. */
  on: () => boolean;
}

const TURN = 1.9;            // radians a second, with the arrow keys
const MOUSE = 0.0026;        // radians for a pixel of the mouse
const THUMB = 0.0075;        // and of a thumb
const REACH = 52;            // how far the left thumb goes, in pixels

const KEYS: Record<string, string> = {
  KeyW: 'ahead', ArrowUp: 'ahead', KeyS: 'back', ArrowDown: 'back', KeyA: 'left', KeyD: 'right',
  ArrowLeft: 'turnLeft', KeyQ: 'turnLeft', ArrowRight: 'turnRight', KeyE: 'turnRight', ShiftLeft: 'run', ShiftRight: 'run',
};

export class Controls {
  private o: Options;
  private held = new Set<string>();
  private thumb = { id: -1, x: 0, y: 0, ahead: 0, aside: 0 };
  private drag = { id: -1, x: 0, y: 0 };
  /** The Run button, for thumbs. */
  running = false;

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
    const on = (k: string): number => (this.held.has(k) ? 1 : 0);
    return {
      ahead: on('ahead') - on('back') + this.thumb.ahead,
      aside: on('right') - on('left') + this.thumb.aside,
      turn: (on('turnRight') - on('turnLeft')) * TURN,
      run: this.held.has('run') || this.running,
    };
  }

  /** Everything stops, as when a dialog opens. */
  letGo(): void {
    this.held.clear();
    this.drag.id = -1;
    this.lift();
  }

  private key(e: KeyboardEvent, down: boolean): void {
    const what = KEYS[e.code];
    // A key goes to the walk only when no field, button or menu has it, and never with Ctrl, Alt or the Windows key.
    const target = e.target instanceof Element ? e.target : null;
    if (!what || (down && (!this.o.on() || e.ctrlKey || e.altKey || e.metaKey || target?.closest('input, select, textarea, dialog')))) return;
    if (down) this.held.add(what); else this.held.delete(what);
    if (down && e.code.startsWith('Arrow')) e.preventDefault(); // the page would scroll
  }

  private down(e: PointerEvent): void {
    if (!this.o.on() || (e.target as Element).closest('button, a, dialog')) return;
    const box = this.o.stage.getBoundingClientRect();
    if (e.pointerType === 'mouse') {
      if (e.button !== 0) return;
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
    this.o.stage.setPointerCapture(e.pointerId);
    e.preventDefault();
  }

  private move(e: PointerEvent): void {
    if (e.pointerId === this.thumb.id) {
      let [x, y] = [(e.clientX - this.thumb.x) / REACH, (e.clientY - this.thumb.y) / REACH];
      const far = Math.hypot(x, y);
      if (far > 1) [x, y] = [x / far, y / far];
      [this.thumb.ahead, this.thumb.aside] = [-y, x];
      this.o.stick.style.setProperty('--x', `${x * REACH}px`);
      this.o.stick.style.setProperty('--y', `${y * REACH}px`);
    } else if (e.pointerId === this.drag.id && document.pointerLockElement !== this.o.stage) {
      const by = e.pointerType === 'mouse' ? MOUSE * 1.6 : THUMB;
      this.o.look((e.clientX - this.drag.x) * by, (this.drag.y - e.clientY) * by);
      [this.drag.x, this.drag.y] = [e.clientX, e.clientY];
    }
  }

  private up(e: PointerEvent): void {
    if (e.pointerId === this.thumb.id) this.lift();
    if (e.pointerId === this.drag.id) this.drag.id = -1;
  }

  private lift(): void {
    this.thumb = { id: -1, x: 0, y: 0, ahead: 0, aside: 0 };
    delete this.o.stick.dataset.held;
    this.o.stick.style.setProperty('--x', '0px');
    this.o.stick.style.setProperty('--y', '0px');
  }
}
