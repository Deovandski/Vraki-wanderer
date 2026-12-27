// The walk: src/pages/walk.astro. Nothing is fetched until somebody presses Walk, but for the list of places.
import { t } from '../i18n';
import { Controls } from './controls';
import { DebugScreen } from './debug';
import { Library, type Place, type Wanderer, type World } from './engine';
import { Minimap } from './minimap';

const $ = <T extends HTMLElement = HTMLElement>(what: string): T => document.querySelector<T>(`[data-walk="${what}"]`)!;
const stage = $('stage');
const view = $('view');
const library = new Library(document.documentElement.dataset.base ?? '', stage.dataset.atlas ?? '');
const FIRST = 'cocona-island';
/** The picture is always this high, and at least this wide for its height, so that a phone held upright sees enough. */
const LINES = 200;
const NARROWEST = 0.8;

const world = library.world();
world.catch(() => tell('failed'));

/** `#sanbi` or `#sanbi@12.5,-40,90`: a place, and where one stands in it: metres east and south, and degrees. */
interface Address { id: string; spot?: [number, number, number] }
function address(): Address {
  const [id, at] = decodeURIComponent(location.hash.slice(1)).split('@');
  const spot = at?.split(',').map(Number);
  return { id: /^[a-z0-9-]+$/.test(id) ? id : FIRST, spot: spot?.length === 3 && spot.every(Number.isFinite) ? (spot as [number, number, number]) : undefined };
}

const nameOf = (p: Place): string => p.name || t('unnamed');

/** What the panel over the picture says: a key of the page's own words. */
function tell(what: string, more = ''): void {
  $('words').textContent = [t(what), more].filter(Boolean).join(' ');
}

class Walk {
  private world: World;
  private canvas!: HTMLCanvasElement;
  private wanderer!: Wanderer;
  private webgl = true;
  private map!: Minimap;
  private debug!: DebugScreen;
  private controls: Controls;
  private place?: Place;
  private last = 0;
  private slow = 0;
  private walking = false;

  constructor(world: World) {
    this.world = world;
    this.controls = new Controls({
      stage, stick: $('stick'),
      look: (x, y) => this.wanderer?.look(x, y),
      on: () => this.walking && !document.querySelector('dialog[open]'),
    });
  }

  async start(): Promise<void> {
    const made = await library.engine(stage.dataset.engine!, () => this.fresh(), true, world);
    [this.wanderer, this.webgl] = [made.wanderer, made.webgl];
    this.map = new Minimap(this.wanderer);
    this.debug = new DebugScreen({ whole: $('debug'), left: $('debug-left'), right: $('debug-right') }, this.world.atlas, this.wanderer);
    const calm = matchMedia('(prefers-reduced-motion: reduce)');
    this.wanderer.steady(calm.matches);
    calm.addEventListener('change', () => this.wanderer.steady(calm.matches));
    new ResizeObserver(() => this.fit()).observe(stage);
    this.buttons();
  }

  /** Goes to a place: from another one, or to a spot in it. */
  async go(id: string, from?: string, spot?: Address['spot']): Promise<void> {
    const place = this.world.places.find((p) => p.id === id);
    if (!place?.ready) throw new Error(place ? `${id}: ${place.why}` : id);
    this.walking = false;
    this.controls.letGo();
    const files = await library.town(place);
    this.wanderer.open(files.layout, files.view, from, () => performance.now());
    if (spot) this.wanderer.stand(spot[0], spot[1], (spot[2] * Math.PI) / 180);
    this.map.open(files.picture);
    this.place = place;
    $('name').textContent = nameOf(place);
    $('map-title').textContent = nameOf(place);
    stage.dataset.state = 'walking';
    this.walking = true;
    this.last = 0;
    this.fit();
    stage.focus({ preventScroll: true });
    requestAnimationFrame((now) => this.frame(now));
  }

  /** A canvas can only ever have one kind of painter, so another painter gets another canvas. */
  private fresh(): HTMLCanvasElement {
    const canvas = document.createElement('canvas');
    canvas.width = this.wide();
    canvas.height = LINES;
    canvas.setAttribute('role', 'img');
    canvas.setAttribute('aria-label', t('picture'));
    // A phone that needs its graphics card for something else takes it away. The processor goes on.
    canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); if (this.canvas === canvas) this.swap(false); });
    view.replaceChildren(canvas);
    return (this.canvas = canvas);
  }

  private wide(): number {
    const { width, height } = stage.getBoundingClientRect();
    const shape = Math.max(NARROWEST, Math.min(2.6, width / Math.max(1, height)));
    view.style.height = `${Math.min(height, width / shape)}px`;
    return Math.round(LINES * shape);
  }

  private fit(): void {
    const width = this.wide();
    if (width === this.canvas.width) return;
    this.canvas.width = width;
    this.wanderer.resize(width);
    this.wanderer.paint();
  }

  private swap(webgl: boolean): void {
    try {
      this.wanderer.repaint(this.fresh(), webgl);
      this.webgl = webgl;
    } catch (why) {
      console.warn(why);
      this.wanderer.repaint(this.fresh(), false);
      this.webgl = false;
    }
  }

  private frame(now: number): void {
    if (!this.walking) return;
    const seconds = this.last ? (now - this.last) / 1000 : 0;
    this.last = now;
    const i = this.controls.intent;
    const started = performance.now();
    this.wanderer.go(seconds, i.ahead, i.aside, i.turn, i.run);
    this.wanderer.paint();
    this.debug.frame(now, performance.now() - started);
    if (now - this.slow > 120) {
      this.slow = now;
      this.map.paint($<HTMLCanvasElement>('minimap'));
      this.signs();
    }
    requestAnimationFrame((n) => this.frame(n));
  }

  /** The clock, and what one stands at. */
  private signs(): void {
    const time = this.wanderer.time();
    if ($('time').textContent !== time) $('time').textContent = time;
    const [, name, kind, leads] = this.wanderer.near().split('\t');
    let words = '';
    if (kind) words = name && name !== kind ? name : t(`kind-${kind}`).replace(/^kind-/, '');
    const to = leads?.split(' ').map((id) => this.world.places.find((p) => p.id === id)?.name).filter(Boolean).join(', ');
    if (to) words = `${words} → ${to}`;
    if ($('near').textContent !== words) $('near').textContent = words;
    const [x, z, yaw] = this.wanderer.at();
    const spot = `#${this.place!.id}@${x.toFixed(1)},${z.toFixed(1)},${Math.round((yaw * 180) / Math.PI)}`;
    // Browsers allow only so many changes of the address, so it follows once one stands still.
    if (location.hash !== spot && !Object.values(this.controls.intent).some(Boolean)) history.replaceState(null, '', spot);
  }

  private buttons(): void {
    const press = (what: string, does: () => void): void => $(what).addEventListener('click', () => { does(); stage.focus({ preventScroll: true }); });
    const dialog = $<HTMLDialogElement>('map');
    const map = (): void => {
      this.controls.letGo();
      if (document.pointerLockElement) document.exitPointerLock();
      dialog.showModal();
      this.map.paint($<HTMLCanvasElement>('whole-map'), true);
    };
    const debug = (): void => {
      this.debug.on = !this.debug.on;
      $('debug-button').setAttribute('aria-pressed', String(this.debug.on));
    };
    const compare = (): void => { this.map.raised = !this.map.raised; if (dialog.open) this.map.paint($<HTMLCanvasElement>('whole-map'), true); };
    $('minimap-button').addEventListener('click', map);
    press('debug-button', debug);
    press('run', () => { this.controls.running = !this.controls.running; $('run').setAttribute('aria-pressed', String(this.controls.running)); });
    press('later', () => this.wanderer.pass(1));
    $('compare').addEventListener('click', compare);
    $('full').addEventListener('click', () => void (document.fullscreenElement ? document.exitFullscreen() : stage.requestFullscreen?.()));
    $('full').hidden = !stage.requestFullscreen;
    const keys: Record<string, () => void> = {
      F3: debug, Backquote: debug, KeyM: map, KeyT: () => this.wanderer.pass(1),
      KeyG: () => { if (this.debug.on) compare(); },
      KeyP: () => { if (this.debug.on) this.swap(!this.webgl); },
    };
    addEventListener('keydown', (e) => {
      if (!this.walking || e.repeat || e.ctrlKey || e.altKey || e.metaKey) return;
      if (e.code === 'KeyM' && dialog.open) return dialog.close();
      if (dialog.open || document.querySelector('dialog[open]') || !keys[e.code]) return;
      e.preventDefault();
      keys[e.code]();
    });
    addEventListener('hashchange', () => { const a = address(); if (a.id !== this.place?.id || a.spot) void this.go(a.id, undefined, a.spot).catch(failed); });
    dialog.addEventListener('close', () => stage.focus({ preventScroll: true }));
  }
}

function failed(why: unknown): void {
  console.error(why);
  stage.dataset.state = 'failed';
  tell('failed');
  $<HTMLButtonElement>('start').disabled = false;
}

const button = $<HTMLButtonElement>('start');
button.addEventListener('click', async () => {
  button.disabled = true;
  stage.dataset.state = 'loading';
  tell('loading');
  try {
    const walk = new Walk(await world);
    await walk.start();
    const { id, spot } = address();
    await walk.go(id, undefined, spot);
  } catch (why) {
    failed(why);
  }
});
void world.then(({ places }) => {
  const place = places.find((p) => p.id === address().id) ?? places.find((p) => p.id === FIRST);
  if (place) $('first').textContent = nameOf(place);
});
