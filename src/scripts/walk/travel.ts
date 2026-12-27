// Fast travel: the world from above, every place one can walk in, and how many days it is to each. The days come from
// the Atlas's roads (engine/roads), and the ground from its scenery, painted by the engine.
import { t } from '../i18n';
import type { Days, Place, Wanderer, World } from './engine';

interface Parts {
  dialog: HTMLDialogElement; map: HTMLCanvasElement; list: HTMLElement; find: HTMLInputElement;
  chosen: HTMLElement; go: HTMLButtonElement;
}
interface Options {
  world: World; days: () => Promise<Days>; wanderer: Wanderer; parts: Parts;
  nameOf: (p: Place) => string;
  /** Goes there: `from` is the place whose road one arrives on. */
  travel: (to: Place, days: number, from: string) => void;
}

/** The map is this many pixels wide: one for every two cells of the Atlas's scenery. */
const STEP = 2;
/** How close to a dot counts as on it, in pixels of the screen. */
const NEAR = 22;

export class Travel {
  private o: Options;
  private days?: Days;
  private ground?: ImageData;
  private here = '';
  private chosen?: Place;

  constructor(o: Options) {
    this.o = o;
    const { dialog, map, find, go } = o.parts;
    find.addEventListener('input', () => this.fill());
    map.addEventListener('pointermove', (e) => { map.style.cursor = this.under(e) ? 'pointer' : ''; });
    map.addEventListener('click', (e) => { const p = this.under(e); if (p) this.choose(p); });
    go.addEventListener('click', () => {
      if (!this.chosen) return;
      dialog.close();
      o.travel(this.chosen, this.far(this.chosen.id), this.arrival(this.chosen));
    });
  }

  /** Opens it for somebody who stands `here`, with a place chosen already when they stand at the road to it. */
  async open(here: string, to?: string): Promise<void> {
    this.here = here;
    this.chosen = undefined;
    this.o.parts.find.value = '';
    this.o.parts.dialog.showModal();
    this.days ??= await this.o.days();
    this.fill();
    const place = this.o.world.places.find((p) => p.id === to && p.ready);
    this.choose(place);
  }

  private between(a: string, b: string): number {
    const { places, days } = this.days!;
    return days[places.indexOf(a)]?.[places.indexOf(b)] ?? 0;
  }
  private far = (id: string): number => this.between(this.here, id);

  /** Which of the roads into a town one comes in on: the one whose other end is the least way round. */
  private arrival(to: Place): string {
    const known = (to.leads ?? []).filter((l) => l === this.here || this.days!.places.includes(l));
    const round = (l: string): number => this.between(this.here, l) + this.between(l, to.id);
    return known.sort((a, b) => round(a) - round(b))[0] ?? '';
  }

  private words(p: Place): string {
    const n = this.far(p.id);
    return n === 0 ? t('here') : t(n === 1 ? 'one-day' : 'days').replace('%', String(n));
  }

  /** The list: the nearest first, and villages without a name after all the others. */
  private fill(): void {
    const { list, find } = this.o.parts;
    const plain = (s: string): string => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
    const wanted = plain(find.value.trim());
    const places = this.o.world.places
      .filter((p) => p.ready && p.id !== this.here && plain(`${this.o.nameOf(p)} ${p.id}`).includes(wanted))
      .sort((a, b) => Number(!a.name) - Number(!b.name) || this.far(a.id) - this.far(b.id));
    list.replaceChildren(...places.map((p) => {
      const li = document.createElement('li');
      const button = document.createElement('button');
      button.type = 'button';
      button.dataset.place = p.id;
      const name = document.createElement('b');
      name.textContent = this.o.nameOf(p);
      name.translate = !p.name;
      const more = document.createElement('span');
      more.textContent = p.name ? this.words(p) : `${p.id.replace('unnamed-', '#')} · ${this.words(p)}`;
      button.append(name, more);
      button.addEventListener('click', () => this.choose(p));
      li.append(button);
      return li;
    }));
    this.mark();
  }

  private choose(p?: Place): void {
    this.chosen = p && p.id !== this.here ? p : undefined;
    const { chosen, go } = this.o.parts;
    chosen.textContent = this.chosen ? `${this.o.nameOf(this.chosen)}, ${this.words(this.chosen)}` : t('choose');
    go.disabled = !this.chosen;
    this.mark();
    this.paint();
  }

  private mark(): void {
    for (const b of this.o.parts.list.querySelectorAll<HTMLButtonElement>('button')) b.setAttribute('aria-pressed', String(b.dataset.place === this.chosen?.id));
  }

  private under(e: MouseEvent): Place | undefined {
    const box = this.o.parts.map.getBoundingClientRect();
    const scale = box.width / this.o.world.map.size[0];
    const far = (p: Place): number => Math.hypot(e.clientX - box.left - p.at![0] * scale, e.clientY - box.top - p.at![1] * scale) * (p.name ? 1 : 1.6);
    const [best] = this.o.world.places.filter((p) => p.ready && p.at).sort((a, b) => far(a) - far(b));
    return best && far(best) < NEAR ? best : undefined;
  }

  private paint(): void {
    const { map } = this.o.parts;
    const ctx = map.getContext('2d')!;
    if (!this.ground) {
      const bytes = this.o.wanderer.country_map(STEP);
      const head = new DataView(bytes.buffer, bytes.byteOffset, 8);
      [map.width, map.height] = [head.getUint32(0, true), head.getUint32(4, true)];
      this.ground = new ImageData(new Uint8ClampedArray(bytes.slice(8)), map.width, map.height);
    }
    ctx.putImageData(this.ground, 0, 0);
    const scale = map.width / this.o.world.map.size[0];
    const dot = (p: Place, r: number, colour: string): void => {
      ctx.fillStyle = '#07090a';
      ctx.fillRect(p.at![0] * scale - r - 1, p.at![1] * scale - r - 1, 2 * r + 2, 2 * r + 2);
      ctx.fillStyle = colour;
      ctx.fillRect(p.at![0] * scale - r, p.at![1] * scale - r, 2 * r, 2 * r);
    };
    const places = this.o.world.places.filter((p) => p.at);
    for (const p of places) if (!p.name) dot(p, 1.5, p.ready ? '#f6e6c4' : '#8b9bb4');
    for (const p of places) if (p.name) dot(p, p.kind === 'city' ? 4 : 3, p.ready ? '#ffffff' : '#8b9bb4');
    const here = places.find((p) => p.id === this.here);
    if (here) dot(here, 5, '#ffd23f');
    if (this.chosen?.at) {
      dot(this.chosen, 5, '#ff4f7b');
      if (here) {
        ctx.strokeStyle = '#ff4f7b';
        ctx.lineWidth = 2;
        ctx.setLineDash([6, 5]);
        ctx.beginPath();
        ctx.moveTo(here.at![0] * scale, here.at![1] * scale);
        ctx.lineTo(this.chosen.at[0] * scale, this.chosen.at[1] * scale);
        ctx.stroke();
        ctx.setLineDash([]);
      }
    }
  }
}
