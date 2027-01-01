// The walk: src/pages/walk.astro. Nothing is fetched until somebody presses Walk, but for the list of places.
import { t } from '../i18n';
import { load, save } from '../saved';
import { Controls } from './controls';
import { DebugScreen } from './debug';
import { KEYS, type Pressed } from './keys';
import { arrange, BELOW, padSize } from './layout';
import { Graphics } from './graphics';
import { LINES } from './levels';
import { Library, type Place, type Wanderer, type World } from './engine';
import { Minimap } from './minimap';
import { Doorways } from './doorways';
import { Names } from './names';
import { Pictures } from './pictures';
import { Report } from './report';
import { Sound } from './sound';
import { TimeKeeper } from './time-keeper';
import { Travel } from './travel';
import { Trip } from './trip';

const $ = <T extends HTMLElement = HTMLElement>(what: string): T => document.querySelector<T>(`[data-walk="${what}"]`)!;
const stage = $('stage');
const view = $('view');
const library = new Library(document.documentElement.dataset.base ?? '', stage.dataset.atlas ?? '');
/** Where a walk begins when the address names no place: Sanbi, with its fountain in front and the castle behind that
 *  (Deovandski, 2026-12-27). The engine knows the spot, so an address that says only #sanbi begins there too. */
const FIRST = 'sanbi';
/** The hour at which every walk begins (engine/walk/src/clock.rs). */
const BEGINS = 10;
/** A phone or a tablet that is held upright has room for touch pads. `?pads` shows them on every screen, to look at them. */
const UPRIGHT = matchMedia('(pointer: coarse) and (orientation: portrait)');
const PADS = new URLSearchParams(location.search).has('pads');
/** How loud the walk is until somebody says otherwise, of 100. */
const LOUD = 70;

const world = library.world();
world.catch(() => tell('failed'));

/** `#sanbi` or `#sanbi@12.5,-40,90`: a place, and where one stands in it: metres east and south, and degrees.
 *  `#sanbi@neferteri-sanbi-royal` is before somebody with a name, by their id on the Atlas. */
interface Address { id: string; spot?: [number, number, number] | string }
function address(hash = location.hash): Address {
  const [id, at] = decodeURIComponent(hash.slice(1)).split('@');
  const spot = at?.split(',').map(Number);
  const place = /^[a-z0-9-]+$/.test(id) ? id : FIRST;
  if (at && /^[a-z][a-z0-9-]+$/.test(at)) return { id: place, spot: at };
  return { id: place, spot: spot?.length === 3 && spot.every(Number.isFinite) ? (spot as [number, number, number]) : undefined };
}

const nameOf = (p: Place): string => p.name || t('unnamed');
/** A spot without a name of its own is called what it is. The engine writes kinds with spaces. */
/** What a spot is called. A way through is called after where it leads: its words have a % for that. */
const nameOfSpot = (name: string, kind: string): string => {
  const words = t(`kind-${kind}`).replace(/^kind-/, '');
  if (words.includes('%')) return words.replace('%', name);
  return name && name !== kind && name !== kind.replaceAll('-', ' ') ? name : words;
};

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
  private trip!: Trip;
  private debug!: DebugScreen;
  private travel!: Travel;
  private report!: Report;
  private pictures!: Pictures;
  private names!: Names;
  private graphics?: Graphics;
  private doorways = new Doorways($('doorways'));
  private keeper?: TimeKeeper;
  private sound?: Sound;
  private controls: Controls;
  private place?: Place;
  private saddling?: Promise<void>;
  private last = 0;
  private slow = 0;
  private walking = false;
  /** Where the road one stands at leads, when one can walk there. */
  private wayOut?: string;
  /** The town that is being fetched while one is still on the way to it, and the pictures of those that were. */
  private coming?: string;
  private seen = new Map<string, ImageBitmap | undefined>();
  /** Something to say for a moment, where the name of a place stands. */
  private notice = { words: '', until: 0 };
  /** The place that one rides to. */
  private ridesTo = '';

  constructor(world: World, sound?: Sound) {
    this.world = world;
    this.sound = sound;
    this.controls = new Controls({
      stage, stick: $('stick'), pads: { walk: $('pad-walk'), look: $('pad-look') },
      look: (x, y) => this.wanderer?.look(x, y),
      press: (at) => this.names.hit(at) || this.knock(at),
      on: () => this.walking && !document.querySelector('dialog[open]'),
    });
  }

  async start(): Promise<void> {
    const made = await library.engine(stage.dataset.engine!, () => this.fresh(), true);
    [this.wanderer, this.webgl] = [made.wanderer, made.why === undefined];
    // `?weather=storm#sanbi` shows one weather all the time, to look at it.
    const asked = new URLSearchParams(location.search);
    this.wanderer.show_weather(asked.get('weather') ?? '');
    // `?season=fall` does the same with a season.
    this.wanderer.show_season(asked.get('season') ?? '');
    // `?hour=22` begins at that hour, and time goes on from there.
    const hour = Number(asked.get('hour') ?? NaN);
    if (hour >= 0 && hour < 24) this.wanderer.pass((hour - BEGINS + 24) % 24);
    this.map = new Minimap(this.wanderer);
    this.trip = new Trip(this.wanderer, {
      canvas: $<HTMLCanvasElement>('minimap'), bar: $('trip'), from: $('trip-from'), to: $('trip-to'),
      closer: $<HTMLButtonElement>('closer'), farther: $<HTMLButtonElement>('farther'),
    }, (id) => { const place = this.world.places.find((p) => p.id === id); return place ? nameOf(place) : id; });
    this.pocket();
    this.debug = new DebugScreen({ whole: $('debug'), left: $('debug-left'), right: $('debug-right'), graph: $('frames') }, this.world.atlas, this.wanderer);
    if (made.why !== undefined) this.debug.notes.set('no WebGL 2', String(made.why));
    this.travel = new Travel({
      world: this.world, days: library.days, wanderer: this.wanderer, nameOf,
      parts: {
        dialog: $<HTMLDialogElement>('travel'), map: $<HTMLCanvasElement>('world-map'), list: $('places'), find: $<HTMLInputElement>('find'),
        chosen: $('chosen'), go: $<HTMLButtonElement>('go'),
      },
      travel: (to, days, from) => {
        stage.dataset.state = 'loading';
        $('first').textContent = nameOf(to);
        tell('loading');
        this.go(to.id, from).then(() => this.wanderer.pass(days * 24)).catch(failed);
      },
    });
    this.graphics = new Graphics($<HTMLDialogElement>('graphics'), this.wanderer, this.canvas, () => this.fit());
    this.report = new Report({
      dialog: $<HTMLDialogElement>('report'), picture: $<HTMLCanvasElement>('report-picture'), what: $('report-what'), told: $('report-told'),
      copy: $<HTMLButtonElement>('report-copy'), atlas: $<HTMLAnchorElement>('report-atlas'), walk: $<HTMLAnchorElement>('report-walk'),
    }, this.world.atlas, stage.dataset.repo!);
    this.pictures = new Pictures({
      dialog: $<HTMLDialogElement>('pictures'), list: $('pictures-list'), copy: $<HTMLButtonElement>('pictures-copy'), send: $<HTMLAnchorElement>('pictures-send'),
      told: $('pictures-told'), count: $('pictures-count'), bar: $('bar'), what: $('bar-what'), over: $<HTMLImageElement>('over'),
      show: $<HTMLButtonElement>('bar-over'), much: $<HTMLInputElement>('bar-much'),
    }, this.wanderer, this.world.atlas, library.waypoints, {
      go: (place, spot) => this.go(place, undefined, spot),
      here: () => this.place?.id,
      tell: (what) => this.say(t(what)),
    });
    this.names = new Names({ tags: $('names'), view, dialog: $<HTMLDialogElement>('profile'), title: $('profile-title'), about: $('profile-about') }, {
      fetch: library.profile,
      before: () => { this.controls.letGo(); if (document.pointerLockElement) document.exitPointerLock(); },
    });
    const calm = matchMedia('(prefers-reduced-motion: reduce)');
    this.wanderer.steady(calm.matches);
    calm.addEventListener('change', () => this.wanderer.steady(calm.matches));
    new ResizeObserver(() => this.fit()).observe(stage);
    this.buttons();
    this.keeper = new TimeKeeper($('time-keeper'), $('time'), document.documentElement.dataset.base ?? '');
    const saved = load();
    this.showDebug(saved.debug ?? true);
    this.showKeys(saved.keys ?? true);
    this.setSound(saved.sound ?? true, saved.volume ?? LOUD);
    // Nobody waits for the sounds, and without them the walk is as it was.
    library.sounds().then(([list, all]) => { this.wanderer.hears(all); this.sound?.know(list); })
      .catch((why: unknown) => { this.debug.notes.set('no sound', String(why)); });
  }

  /** Turns the sound on or off, and says how loud it is. */
  private setSound(on: boolean, volume = Number($<HTMLInputElement>('volume').value)): void {
    $('menu-sound').setAttribute('aria-pressed', String(on));
    $<HTMLInputElement>('volume').value = String(volume);
    if (!this.sound) return;
    this.sound.on = on;
    this.sound.volume = volume;
  }

  private showDebug(on: boolean): void {
    this.debug.on = on;
    this.fit();
    for (const b of ['debug-button', 'menu-debug']) $(b).setAttribute('aria-pressed', String(on));
    for (const line of stage.querySelectorAll<HTMLElement>('[data-debug-key]')) line.hidden = !on;
  }

  private showKeys(on: boolean): void {
    $('keys').hidden = !on;
    $('menu-keys').setAttribute('aria-pressed', String(on));
  }

  /** Goes to a place: from another one, or to a spot in it. */
  async go(id: string, from?: string, spot?: Address['spot']): Promise<void> {
    const place = this.world.places.find((p) => p.id === id);
    if (!place?.ready) throw new Error(place ? `${id}: ${place.why}` : id);
    this.walking = false;
    this.controls.letGo();
    const files = await library.town(place);
    for (const shape of files.models) this.wanderer.bring(...shape);
    this.wanderer.know(files.people);
    this.wanderer.open(files.layout, files.view, from, () => performance.now());
    if (typeof spot === 'string') this.wanderer.stand_before(spot);
    else if (spot) this.wanderer.stand(spot[0], spot[1], (spot[2] * Math.PI) / 180);
    this.seen.set(place.id, files.picture);
    this.arrive(place);
    stage.dataset.state = 'walking';
    this.walking = true;
    this.last = 0;
    this.debug.arrived();
    this.graphics?.arrived();
    this.fit();
    stage.focus({ preventScroll: true });
    requestAnimationFrame((now) => this.frame(now));
    void this.saddle();
  }

  /** One is at a town now: its name, its map and its people. */
  private arrive(place: Place): void {
    this.place = place;
    library.at(place);
    this.map.open(this.seen.get(place.id));
    $('name').textContent = nameOf(place);
    $('map-title').textContent = nameOf(place);
    void this.meet(place);
  }

  /** On the way from one town to the next: fetches the next one before one is there, and notices when one is. */
  private onTheWay(): void {
    const here = this.wanderer.place();
    const place = here !== this.place?.id && this.world.places.find((p) => p.id === here);
    if (place) this.arrive(place);
    const mountain = this.wanderer.enters();
    // Nobody walks over the edge of a town inside a mountain: its gate is the way in.
    if (mountain && this.walking) return void this.go(mountain, this.place?.id).catch(failed);
    const next = this.wanderer.wants();
    if (!next || this.coming) return;
    const to = this.world.places.find((p) => p.id === next);
    if (!to?.ready) return;
    this.coming = next;
    library.town(to).then((files) => {
      // Somebody who travelled in the meantime is somewhere else.
      if (this.wanderer.wants() !== next) return;
      for (const shape of files.models) this.wanderer.bring(...shape);
      this.wanderer.know(files.people);
      this.wanderer.prepare(files.layout, files.view, () => performance.now());
      this.seen.set(next, files.picture);
    }).catch((why: unknown) => { this.debug.notes.set('no next town', String(why)); })
      .finally(() => { this.coming = undefined; });
  }

  /** A canvas can only ever have one kind of painter, so another painter gets another canvas. */
  private fresh(): HTMLCanvasElement {
    const canvas = document.createElement('canvas');
    [canvas.width, canvas.height] = this.size();
    canvas.setAttribute('role', 'img');
    canvas.setAttribute('aria-label', t('picture'));
    // A phone that needs its graphics card for something else takes it away. The processor goes on.
    canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); if (this.canvas === canvas) this.swap(false); });
    view.replaceChildren(canvas);
    return (this.canvas = canvas);
  }

  /** How many dots the picture has. How wide it is for its height, and where it stands on the screen: layout.ts. */
  private size(): [wide: number, high: number] {
    const { width, height } = stage.getBoundingClientRect();
    const upright = PADS || UPRIGHT.matches;
    const { above, high, shape, strip } = arrange(width, height, upright, !!this.debug?.on);
    stage.toggleAttribute('data-upright', upright);
    stage.toggleAttribute('data-strip', strip);
    for (const [name, size] of [['--above', above], ['--high', high], ['--below', BELOW], ['--pad', padSize(width)]] as const) stage.style.setProperty(name, `${size}px`);
    // More lines than the screen has there would cost for nothing.
    const lines = Math.min(this.graphics?.lines ?? LINES, Math.max(LINES, Math.round(high * devicePixelRatio)));
    return [Math.round(lines * shape), lines];
  }

  private fit(): void {
    const [width, lines] = this.size();
    if (!this.canvas || (width === this.canvas.width && lines === this.canvas.height)) return;
    [this.canvas.width, this.canvas.height] = [width, lines];
    this.graphics?.tell(lines);
    this.wanderer.resize(width);
    this.wanderer.paint();
  }

  private swap(webgl: boolean): void {
    try {
      this.wanderer.repaint(this.fresh(), webgl);
      this.webgl = webgl;
    } catch (why) {
      this.debug.notes.set('no WebGL 2', String(why));
      this.wanderer.repaint(this.fresh(), false);
      this.webgl = false;
    }
  }

  /** Paints the same picture with both painters and counts the pixels that aren't the same. They should be few. */
  private compare(): void {
    const paint = (): Uint8ClampedArray => {
      const copy = document.createElement('canvas');
      [copy.width, copy.height] = [this.canvas.width, this.canvas.height];
      this.wanderer.paint();
      const ctx = copy.getContext('2d')!;
      ctx.drawImage(this.canvas, 0, 0);
      return ctx.getImageData(0, 0, copy.width, copy.height).data;
    };
    const was = this.webgl;
    const one = paint();
    this.swap(!was);
    if (this.webgl === was) return;
    const other = paint();
    this.swap(was);
    let differ = 0;
    for (let i = 0; i < one.length; i += 4) {
      if ([0, 1, 2].some((c) => Math.abs(one[i + c] - other[i + c]) > 24)) differ++;
    }
    this.debug.notes.set('the painters differ', `in ${((differ * 400) / one.length).toFixed(1)} of 100 pixels`);
  }

  private frame(now: number): void {
    if (!this.walking) return;
    if (this.graphics && !this.graphics.pace.ready(now)) return void requestAnimationFrame((n) => this.frame(n));
    const seconds = this.last ? (now - this.last) / 1000 : 0;
    this.last = now;
    const i = this.controls.intent;
    const started = performance.now();
    // The world stands still behind the menu and the maps.
    if (!document.querySelector('dialog[open]')) {
      if (i.nod) this.wanderer.look(0, i.nod * seconds);
      this.wanderer.go(seconds, i.ahead, i.aside, i.turn, i.run, i.climb);
    }
    const stepped = performance.now();
    this.wanderer.paint();
    const painted = performance.now();
    this.names.show(this.wanderer.known());
    this.doorways.show(this.wanderer.doorways());
    this.sound?.frame(now, () => this.wanderer.heard());
    this.debug.frame(now, { ms: seconds * 1000, steps: stepped - started, paint: painted - stepped });
    if (seconds) this.graphics?.frame(seconds * 1000, painted - started);
    if (now - this.slow > 120) {
      this.slow = now;
      if (this.graphics) this.debug.notes.set('graphics', this.graphics.says);
      const away = this.trip.paint(now);
      if (!away) this.map.paint($<HTMLCanvasElement>('minimap'));
      if (stage.hasAttribute('data-trip') !== away) stage.toggleAttribute('data-trip', away);
      this.signs();
      this.onTheWay();
      if (this.sound) this.debug.notes.set('one hears', this.sound.wrong || (this.sound.on ? this.sound.now : 'nothing: the sound is off'));
    }
    requestAnimationFrame((n) => this.frame(n));
  }

  /** The Time Keeper, and what one stands at. */
  private signs(): void {
    this.keeper?.show(this.wanderer.time(), t('day').replace('%', String(this.wanderer.day())));
    const [, name, kind, leads] = this.wanderer.near().split('\t');
    let words = '';
    if (kind) words = nameOfSpot(name, kind);
    const ends = (leads ?? '').split(' ').map((id) => this.world.places.find((p) => p.id === id)).filter((p) => p !== undefined);
    if (ends.length) words = `${words} → ${ends.map(nameOf).join(', ')}`;
    this.wayOut = ends.find((p) => p.ready)?.id;
    if ($('leave').hidden === !!this.wayOut) $('leave').hidden = !this.wayOut;
    if (performance.now() < this.notice.until) words = this.notice.words;
    if ($('near').textContent !== words) $('near').textContent = words;
    this.showWinga(this.wanderer.flies());
    this.showDoor();
    // What is written on a sign is in the Vraki script. Here it is in the page's language.
    const word = (key: string): string => t(key).replace(/^(kind|sign)-(.*)/, (_, _of, id: string) => id.replaceAll('-', ' '));
    // A signpost has a line for each of its boards: where that road leads, and how many days it is. None: it is right there.
    const board = (line: string): string => {
      const [id, days] = line.split('\t');
      const place = this.world.places.find((p) => p.id === id);
      const name = place ? nameOf(place) : word(`sign-${id.replace(/-\d+$/, '')}`);
      if (days === '0') return name;
      return `${name}: ${days === '1' ? t('one-day') : t('days').replace('%', days)}`;
    };
    const key = this.wanderer.sign();
    const says = key && (key.includes('\t') ? key.split('\n').map(board).join(' · ') : word(key));
    if ($('says').textContent !== says) $('says').textContent = says;
    const spot = this.spot();
    // Browsers allow only so many changes of the address, so it follows once one stands still.
    if (location.hash !== spot && !Object.values(this.controls.intent).some(Boolean)) history.replaceState(null, '', spot);
  }

  /** The Up and Down buttons are there only for somebody in the air. */
  private showWinga(on: boolean): void {
    if (stage.dataset.flies === String(on)) return;
    stage.dataset.flies = String(on);
    for (const b of ['winga', 'menu-winga']) $(b).setAttribute('aria-pressed', String(on));
    for (const b of ['up', 'down']) $(b).hidden = !on;
    if (!on) this.controls.climbing = 0;
  }

  /** Fetches what the people of a town look like. They come after it: until then all look alike. */
  private async meet(place: Place): Promise<void> {
    try {
      for (const [id, light] of await library.folk(place)) this.wanderer.meet(id, light);
    } catch (why) {
      this.debug.notes.set('people missing', String(why));
    }
  }

  /** Fetches the Big Winga, once. It comes after the first town, so nobody waits for it. Without it one stays on the ground. */
  private saddle(): Promise<void> {
    if (this.wanderer.knows_winga()) return Promise.resolve();
    return (this.saddling ??= library.ride(this.world)
      .then((shapes) => shapes.forEach((shape) => this.wanderer.bring(...shape)))
      .catch((why: unknown) => { this.debug.notes.set('no Big Winga', String(why)); })
      .finally(() => { this.saddling = undefined; }));
  }

  /** Uses the door at a spot of the page, or the one in the middle while the mouse is held. Says whether there is one. */
  private knock(at?: [x: number, y: number]): boolean {
    if (!at) return this.wanderer.use_door(0.5, 0.5);
    const box = view.getBoundingClientRect();
    return this.wanderer.use_door((at[0] - box.left) / box.width, (at[1] - box.top) / box.height);
  }

  /** The button for the door one stands at. */
  private showDoor(): void {
    const does = this.wanderer.door();
    const to = this.wanderer.rides_to();
    // The ride ended by itself, in its town.
    if (this.ridesTo && !to && this.place?.id === this.ridesTo) this.say(t('ride-there'));
    this.ridesTo = to;
    const b = $('door');
    if ((b.dataset.does ?? '') === does) return;
    b.dataset.does = does;
    b.hidden = !does;
    if (does) $('door-says').textContent = t(`door-${does}`);
  }

  /** On the back of a Big Winga, or off it again. */
  private async winga(): Promise<void> {
    await this.saddle();
    const says = this.wanderer.winga();
    this.showWinga(this.wanderer.flies());
    if (says === 'rides') return;
    this.say(t(says === 'lands' ? 'winga-lands' : 'winga-no-sky'));
  }

  /** What is in the purse. */
  private pocket(): void {
    $('purse').textContent = String(this.wanderer.purse() ?? '∞');
  }

  /** Says something for a moment. */
  private say(words: string): void {
    this.notice = { words, until: performance.now() + 3500 };
    this.signs();
  }

  /** Where one stands, as the page's address has it. */
  private spot(): string {
    const [x, z, yaw] = this.wanderer.at();
    return `#${this.place!.id}@${x.toFixed(1)},${z.toFixed(1)},${Math.round((yaw * 180) / Math.PI)}`;
  }

  private buttons(): void {
    const press = (what: string, does: () => void): void => $(what).addEventListener('click', () => { does(); stage.focus({ preventScroll: true }); });
    const dialog = $<HTMLDialogElement>('map');
    const map = (): void => {
      this.controls.letGo();
      if (document.pointerLockElement) document.exitPointerLock();
      if (!dialog.open) dialog.showModal();
      this.map.paint(whole, true);
      $('spots').replaceChildren(...this.map.spots.map((s) => {
        const [li, button, name] = [document.createElement('li'), document.createElement('button'), document.createElement('b')];
        button.type = 'button';
        name.textContent = nameOfSpot(s.name, s.kind);
        button.append(name);
        button.addEventListener('click', () => visit(s.id));
        li.append(button);
        return li;
      }));
    };
    const whole = $<HTMLCanvasElement>('whole-map');
    const visit = (id: string): void => {
      this.wanderer.visit(id);
      dialog.close();
    };
    whole.addEventListener('pointermove', (e) => {
      const spot = this.map.under(whole, e);
      whole.style.cursor = spot ? 'pointer' : '';
      whole.title = spot ? nameOfSpot(spot.name, spot.kind) : '';
    });
    whole.addEventListener('click', (e) => { const spot = this.map.under(whole, e); if (spot) visit(spot.id); });
    const travel = (): void => {
      this.controls.letGo();
      if (document.pointerLockElement) document.exitPointerLock();
      this.travel.open(this.place!.id, this.wayOut).catch(failed);
    };
    const debug = (): void => {
      this.showDebug(!this.debug.on);
      save({ debug: this.debug.on });
    };
    // Esc is the menu. A browser that holds the mouse keeps that key for itself and only lets the mouse go, so the menu
    // opens then too, unless something else here let it go.
    const menu = $<HTMLDialogElement>('menu');
    const pause = (): void => {
      if (!this.walking || document.querySelector('dialog[open]')) return;
      this.controls.letGo();
      if (document.pointerLockElement) document.exitPointerLock();
      menu.showModal();
    };
    document.addEventListener('pointerlockchange', () => { if (!document.pointerLockElement && document.hasFocus()) pause(); });
    $('esc').addEventListener('click', pause);
    const from = (what: string, does: () => void): void => $(what).addEventListener('click', () => { menu.close(); does(); });
    from('menu-map', map);
    from('menu-travel', travel);
    const report = (): void => {
      this.controls.letGo();
      if (document.pointerLockElement) document.exitPointerLock();
      this.wanderer.paint();
      // What was asked for in the address is a part of what one sees.
      const was = new URLSearchParams(location.search);
      const asked = new URLSearchParams(['weather', 'season'].flatMap((k) => (was.get(k) ? [[k, was.get(k)!]] : [])));
      const page = `${document.documentElement.dataset.base ?? ''}/walk/${asked.size ? `?${asked}` : ''}`;
      this.report.open(this.canvas, this.wanderer.debug(), new URL(page + this.spot(), location.href).href);
    };
    const season = (): void => {
      this.wanderer.show_season('');
      this.wanderer.next_season();
    };
    const pictures = (): void => {
      this.controls.letGo();
      if (document.pointerLockElement) document.exitPointerLock();
      void this.pictures.open();
    };
    from('menu-pictures', pictures);
    press('bar-keep', () => this.pictures.keep());
    press('bar-over', () => this.pictures.over());
    press('bar-forget', () => this.pictures.forget());
    press('bar-done', () => this.pictures.done());
    $('bar-much').addEventListener('change', () => stage.focus({ preventScroll: true }));
    from('menu-winga', () => this.winga());
    from('menu-season', season);
    from('menu-report', report);
    from('menu-graphics', () => { this.controls.letGo(); this.graphics?.open(); });
    from('menu-full', () => full());
    $('menu-debug').addEventListener('click', debug);
    $('menu-keys').addEventListener('click', () => list());
    const quiet = (): void => {
      const on = !(this.sound?.on ?? false);
      this.setSound(on);
      save({ sound: on });
    };
    $('menu-sound').addEventListener('click', quiet);
    const volume = $<HTMLInputElement>('volume');
    // Whoever makes it louder wants to hear it.
    volume.addEventListener('input', () => this.setSound(true));
    volume.addEventListener('change', () => save({ sound: true, volume: Number(volume.value) }));
    const compare = (): void => { this.map.raised = !this.map.raised; if (dialog.open) this.map.paint($<HTMLCanvasElement>('whole-map'), true); };
    $('minimap-button').addEventListener('click', map);
    $('travel-button').addEventListener('click', travel);
    $('leave').addEventListener('click', travel);
    $('to-travel').addEventListener('click', () => { dialog.close(); travel(); });
    press('debug-button', debug);
    press('run', () => { this.controls.running = !this.controls.running; $('run').setAttribute('aria-pressed', String(this.controls.running)); });
    // Where a wagon or a boat goes from here. Whoever picks a place is on the way there.
    const rides = $<HTMLDialogElement>('rides');
    const board = (): void => {
      this.controls.letGo();
      if (document.pointerLockElement) document.exitPointerLock();
      $('rides-list').replaceChildren(...this.wanderer.rides().split('\n').filter(Boolean).map((line) => {
        const [id, days, pearls] = line.split('\t');
        const [li, button, name, far] = [document.createElement('li'), document.createElement('button'), document.createElement('b'), document.createElement('span')];
        const place = this.world.places.find((p) => p.id === id);
        button.type = 'button';
        name.textContent = place ? nameOf(place) : id;
        const inDays = days === '1' ? t('one-day') : t('days').replace('%', days);
        far.textContent = [...(days === '0' ? [] : [inDays]), ...(pearls === '0' ? [] : [t('pearls').replace('%', pearls)])].join(' · ');
        button.append(name, far);
        button.addEventListener('click', () => {
          rides.close();
          const paid = pearls === '0' ? [] : [t('paid').replace('%', pearls)];
          if (this.wanderer.board(id)) this.say([t('ride-to').replace('%', name.textContent!), ...paid].join(' · '));
          this.pocket();
          this.showDoor();
        });
        li.append(button);
        return li;
      }));
      rides.showModal();
    };
    const door = (): void => {
      if (this.wanderer.door() === 'board') return board();
      this.wanderer.use_door();
      this.showDoor();
    };
    press('door', door);
    press('winga', () => this.winga());
    press('closer', () => this.trip.zoom(true));
    press('farther', () => this.trip.zoom(false));
    $('corner').addEventListener('wheel', (e) => {
      if (!stage.hasAttribute('data-trip')) return;
      e.preventDefault();
      this.trip.zoom(e.deltaY < 0);
    }, { passive: false });
    // They work as long as a finger, the mouse or a key holds them.
    for (const [what, way] of [['up', 1], ['down', -1]] as const) {
      const hold = (on: boolean): void => { this.controls.climbing = on ? way : 0; };
      const b = $(what);
      b.addEventListener('pointerdown', (e) => { hold(true); b.setPointerCapture(e.pointerId); e.preventDefault(); });
      for (const end of ['pointerup', 'pointercancel', 'lostpointercapture', 'blur']) b.addEventListener(end, () => hold(false));
      b.addEventListener('keydown', (e) => { if (e.code === 'Space' || e.code === 'Enter') { hold(true); e.preventDefault(); } });
      b.addEventListener('keyup', () => hold(false));
      b.addEventListener('contextmenu', (e) => e.preventDefault());
    }
    press('later', () => this.wanderer.pass(1));
    $('compare').addEventListener('click', compare);
    const full = (): void => void (document.fullscreenElement ? document.exitFullscreen() : stage.requestFullscreen?.());
    $('full').addEventListener('click', full);
    $('full').hidden = $('menu-full').hidden = !stage.requestFullscreen;
    const list = (): void => { this.showKeys(!!$('keys').hidden); save({ keys: !$('keys').hidden }); };
    const does: Record<Pressed, () => void> = {
      closer: () => this.trip.zoom(true), farther: () => this.trip.zoom(false),
      door, winga: () => this.winga(), menu: pause, map, travel, report, debug, full, keys: list, later: () => this.wanderer.pass(1), season,
      sound: () => { quiet(); this.say(t(this.sound?.on ? 'sound-on' : 'sound-off')); },
      who: () => { if (!this.names.ask()) this.say(t('nobody')); }, pictures, keep: () => this.pictures.keep(), over: () => this.pictures.over(),
      ground: compare, painter: () => this.swap(!this.webgl), compare: () => this.compare(),
    };
    addEventListener('keydown', (e) => {
      if (!this.walking || e.repeat || e.ctrlKey || e.altKey || e.metaKey) return;
      const key = KEYS.get(e.code);
      if (!key || !(key.does in does) || (key.debug && !this.debug.on)) return;
      if (key.does === 'map' && dialog.open) return dialog.close();
      if (document.querySelector('dialog[open]')) return;
      // Enter presses the button one is on, and Esc closes the Time Keeper's own panel.
      const on = document.activeElement;
      if (key.does === 'full' && on !== stage && on !== document.body) return;
      if (key.does === 'menu' && document.querySelector('.time-keeper__panel:not([hidden])')) return;
      e.preventDefault();
      does[key.does as Pressed]();
    });
    // The address asked for is the event's own: by now the walk may have written the spot where one stands over it.
    addEventListener('hashchange', (e) => { const a = address(new URL(e.newURL).hash); if (a.id !== this.place?.id || a.spot) void this.go(a.id, undefined, a.spot).catch(failed); });
    for (const d of [dialog, menu, $<HTMLDialogElement>('travel'), $<HTMLDialogElement>('report'), $<HTMLDialogElement>('pictures'), $<HTMLDialogElement>('profile'), $<HTMLDialogElement>('graphics')]) d.addEventListener('close', () => stage.focus({ preventScroll: true }));
  }
}

function failed(why: unknown): void {
  console.error(why);
  stage.dataset.state = 'failed';
  tell('failed');
  $<HTMLButtonElement>('start').disabled = false;
}

/** An update of the website takes the old engine away, and a page that was open before it would ask for that one for ever.
 *  So a walk that can't begin looks whether there is a newer page, and opens that. */
async function renew(): Promise<void> {
  const page = await fetch(location.pathname, { cache: 'no-store' });
  if (page.ok && !(await page.text()).includes(stage.dataset.engine!)) location.reload();
}

/** A browser without Web Audio walks in silence. */
function speaker(): Sound | undefined {
  try { return new Sound(library.sound); } catch { return undefined; }
}
let sound: Sound | undefined;

const button = $<HTMLButtonElement>('start');
button.addEventListener('click', async () => {
  button.disabled = true;
  stage.dataset.state = 'loading';
  tell('loading');
  // Before anything is waited for: later the browser wouldn't take it for a part of the press.
  sound ??= speaker();
  try {
    const walk = new Walk(await world, sound);
    await walk.start();
    const { id, spot } = address();
    await walk.go(id, undefined, spot);
  } catch (why) {
    failed(why);
    // Without a connection there is nothing newer to open.
    renew().catch(() => {});
  }
});
void world.then(({ places }) => {
  const place = places.find((p) => p.id === address().id) ?? places.find((p) => p.id === FIRST);
  if (place) $('first').textContent = nameOf(place);
});
