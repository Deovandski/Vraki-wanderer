// "Report what you see": an issue about the thing in the middle of the picture, with everything that one would otherwise
// have to look up and type. What the map says goes to Vraki Atlas, on its own "Change request" form. How it is drawn goes
// to this repository. The page posts nothing itself: it opens GitHub's form with the words filled in.
import { t } from '../i18n';
import type { World } from './engine';
import { seen, thing, toAtlas, toWalk } from './issue';

interface Parts { dialog: HTMLDialogElement; picture: HTMLCanvasElement; what: HTMLElement; told: HTMLElement; copy: HTMLButtonElement; atlas: HTMLAnchorElement; walk: HTMLAnchorElement }
/** About how high the picture is in the issue: the engine's own is smaller. */
const HIGH = 600;

export class Report {
  private el: Parts;
  private atlas: World['atlas'];
  private repo: string;
  private name = '';

  constructor(el: Parts, atlas: World['atlas'], repo: string) {
    [this.el, this.atlas, this.repo] = [el, atlas, repo];
    el.copy.addEventListener('click', () => void this.copy());
  }

  /** `view` has just been painted, so its pixels are still there. */
  open(view: HTMLCanvasElement, debug: string, here: string): void {
    const s = seen(debug);
    const { picture, what, told, atlas, walk, dialog } = this.el;
    const times = Math.max(1, Math.round(HIGH / view.height));
    [picture.width, picture.height] = [view.width * times, view.height * times];
    const ctx = picture.getContext('2d')!;
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(view, 0, 0, picture.width, picture.height);
    // The mark in the middle says which thing it is about.
    const [x, y] = [Math.round(picture.width / 2), Math.round(picture.height / 2)];
    for (const [colour, wide] of [['#07090a', 6], ['#ffd23f', 2]] as const) {
      ctx.strokeStyle = colour;
      ctx.lineWidth = wide;
      ctx.strokeRect(x - 14, y - 14, 28, 28);
    }
    what.textContent = [thing(s), s.get('file')].filter(Boolean).join(' · ');
    told.textContent = '';
    atlas.href = toAtlas(s, this.atlas, here);
    walk.href = toWalk(s, this.atlas, here, this.repo);
    this.name = `${(s.get('item') ?? s.get('place') ?? 'vraki').replace(/[^\w-]+/g, '-')}.png`;
    dialog.showModal();
  }

  /** To the clipboard, to be pasted into the issue. A browser that doesn't let a page do that gets a file. */
  private async copy(): Promise<void> {
    const png = new Promise<Blob>((yes, no) => this.el.picture.toBlob((b) => (b ? yes(b) : no(new Error('no picture'))), 'image/png'));
    try {
      await navigator.clipboard.write([new ClipboardItem({ 'image/png': png })]);
      this.el.told.textContent = t('copied');
    } catch {
      const a = document.createElement('a');
      a.href = URL.createObjectURL(await png);
      a.download = this.name;
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 60_000);
      this.el.told.textContent = t('saved');
    }
  }
}
