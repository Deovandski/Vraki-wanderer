// "The novels' pictures": the list of them, the bar for the one that somebody looks for, and the picture itself over the
// walk, half seen through, to find the spot by.
import { t } from '../i18n';
import { load, save } from '../saved';
import type { Wanderer, World } from './engine';
import { lines, pictureOf, toAtlasList, words, type Shot, type Spots, type Waypoint } from './waypoints';

interface Parts {
  dialog: HTMLDialogElement; list: HTMLElement; copy: HTMLButtonElement; send: HTMLAnchorElement; told: HTMLElement; count: HTMLElement;
  bar: HTMLElement; what: HTMLElement; over: HTMLImageElement; show: HTMLButtonElement; much: HTMLInputElement;
}
interface Hooks {
  /** Goes to a place, and to a spot in it. */
  go: (place: string, spot?: [number, number, number]) => Promise<void>;
  here: () => string | undefined;
  /** Says something for a moment. */
  tell: (what: string) => void;
}

export class Pictures {
  private el: Parts;
  private wanderer: Wanderer;
  private atlas: World['atlas'];
  private hooks: Hooks;
  private fetch: () => Promise<Waypoint[]>;
  private all?: Waypoint[];
  private spots: Spots = load().spots ?? {};
  private chosen?: Waypoint;

  constructor(el: Parts, wanderer: Wanderer, atlas: World['atlas'], fetch: () => Promise<Waypoint[]>, hooks: Hooks) {
    [this.el, this.wanderer, this.atlas, this.fetch, this.hooks] = [el, wanderer, atlas, fetch, hooks];
    el.copy.addEventListener('click', () => void this.copy());
    el.much.addEventListener('input', () => this.fade());
    el.over.addEventListener('error', () => { if (el.over.getAttribute('src')) { this.hide(); hooks.tell('not-fetched'); } });
  }

  async open(): Promise<void> {
    try {
      this.all ??= await this.fetch();
    } catch (why) {
      console.error(why);
      return this.hooks.tell('not-fetched');
    }
    this.el.told.textContent = '';
    this.draw();
    this.el.dialog.showModal();
  }

  private draw(): void {
    const parts: HTMLElement[] = [];
    let volume = 0;
    let list!: HTMLUListElement;
    for (const w of this.all!) {
      if (w.volume !== volume) {
        const title = document.createElement('h3');
        title.textContent = t('volume').replace('%', String(volume = w.volume));
        list = document.createElement('ul');
        list.className = 'walk-places';
        parts.push(title, list);
      }
      const [li, button, name, state] = [document.createElement('li'), document.createElement('button'), document.createElement('b'), document.createElement('span')];
      button.type = 'button';
      button.setAttribute('aria-pressed', String(w.id === this.chosen?.id));
      // The Atlas's words are English in every language of the page.
      [name.lang, name.dir, name.translate, name.textContent] = ['en', 'ltr', false, words(w)];
      state.textContent = t(this.spots[w.id] ? 'spot-kept' : w.at ? 'spot-atlas' : 'spot-none');
      button.append(name, state);
      button.addEventListener('click', () => { this.el.dialog.close(); this.choose(w).catch((why: unknown) => { console.error(why); this.hooks.tell('not-fetched'); }); });
      li.append(button);
      list.append(li);
    }
    this.el.list.replaceChildren(...parts);
    this.sum();
  }

  private sum(): void {
    const kept = Object.keys(this.spots).length;
    this.el.count.textContent = t('spots-kept').replace('%', String(kept));
    this.el.copy.disabled = !kept;
    this.el.send.toggleAttribute('hidden', !kept);
    this.el.send.href = toAtlasList(this.all!, this.spots, this.atlas);
  }

  /** Goes to where the picture was taken, or near it, and keeps its bar on the screen. */
  private async choose(w: Waypoint): Promise<void> {
    this.chosen = w;
    this.hide();
    this.el.what.textContent = words(w);
    this.el.bar.hidden = false;
    const [kept, me] = [this.spots[w.id], this.wanderer];
    if (kept) {
      await this.hooks.go(kept.place, kept.stand);
      me.tilt(kept.pitch);
      return;
    }
    if (!w.place) return this.hooks.tell('spot-nowhere');
    if (this.hooks.here() !== w.place) await this.hooks.go(w.place);
    if (w.at && w.view && me.stand_at(w.view, w.room ?? '', ...w.at, w.bearing ?? 0, w.pitch ?? 0)) return;
    if (!(w.view && me.enter_view(w.view, w.room ?? '')) && w.near) me.visit(w.near);
  }

  /** Keeps where one stands and looks now as the spot of the chosen picture. */
  keep(): void {
    if (!this.chosen) return;
    const shot = JSON.parse(this.wanderer.shot() || '{"why":"no-plan"}') as Shot & { why?: string };
    if (shot.why) return this.hooks.tell(`spot-${shot.why}`);
    const [x, z, yaw] = this.wanderer.at();
    this.spots[this.chosen.id] = { ...shot, stand: [Math.round(x * 100) / 100, Math.round(z * 100) / 100, Math.round((yaw * 1800) / Math.PI) / 10] };
    save({ spots: this.spots });
    this.hooks.tell('spot-is-kept');
  }

  /** Takes the bar and the picture away. The kept spots stay. */
  done(): void {
    this.hide();
    this.chosen = undefined;
    this.el.bar.hidden = true;
  }

  forget(): void {
    if (!this.chosen || !this.spots[this.chosen.id]) return;
    delete this.spots[this.chosen.id];
    save({ spots: this.spots });
    this.hooks.tell('spot-forgotten');
  }

  /** The picture over the walk, or not. It is fetched when somebody asks for it: one is a few megabytes. */
  over(): void {
    if (!this.chosen) return;
    if (!this.el.over.hidden) return this.hide();
    this.el.over.src = pictureOf(this.chosen);
    this.el.over.hidden = false;
    this.el.much.hidden = false;
    this.el.show.setAttribute('aria-pressed', 'true');
    this.fade();
  }

  private hide(): void {
    this.el.over.hidden = this.el.much.hidden = true;
    this.el.over.removeAttribute('src');
    this.el.show.setAttribute('aria-pressed', 'false');
  }

  private fade(): void {
    this.el.over.style.opacity = String(Number(this.el.much.value) / 100);
  }

  private async copy(): Promise<void> {
    try {
      await navigator.clipboard.writeText(lines(this.all!, this.spots));
      this.el.told.textContent = t('spots-copied');
    } catch {
      const a = document.createElement('a');
      a.href = URL.createObjectURL(new Blob([lines(this.all!, this.spots)], { type: 'application/json' }));
      a.download = 'waypoints.json';
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 60_000);
      this.el.told.textContent = t('spots-saved');
    }
  }
}
