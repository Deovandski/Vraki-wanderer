// The Time Keeper at the bottom left: HusbandOutWorld's own watch (tools/time-keeper.ts), which shows the walk's time
// instead of the reader's. It is fetched when the walk begins. Without it the time in numbers is still there.

interface Watch {
  load(el: HTMLElement, url: string): Promise<unknown>;
  /** Minutes after midnight. */
  follow(minutes: number): void;
}
declare global {
  interface Window { TimeKeeper?: Watch }
}

export class TimeKeeper {
  private told = '';
  private words: HTMLElement;
  private name = '';

  constructor(box: HTMLElement, words: HTMLElement, base: string) {
    this.words = words;
    if (box.dataset.here === undefined) return;
    box.addEventListener('time-keeper:change', (e) => { this.name = (e as CustomEvent<{ name: string }>).detail.name; this.told = ''; });
    this.fetch(box, `${base}/time-keeper/time-keeper`).catch((why: unknown) => console.warn(why));
  }

  private async fetch(box: HTMLElement, from: string): Promise<void> {
    const styles = document.createElement('link');
    [styles.rel, styles.href] = ['stylesheet', `${from}.css`];
    const script = document.createElement('script');
    script.src = `${from}.js`;
    await new Promise((done, fail) => { [script.onload, script.onerror] = [done, fail]; document.head.append(styles, script); });
    await window.TimeKeeper!.load(box, `${from}.html`);
  }

  /** `time` is the walk's, as `14:05`. */
  show(time: string, day: string): void {
    const [hours, minutes] = time.split(':').map(Number);
    window.TimeKeeper?.follow(hours * 60 + minutes); // tells the name first, when it changes
    const words = [this.name, time, day].filter(Boolean).join(' · ');
    if (words === this.told) return;
    this.told = words;
    this.words.textContent = words;
  }
}
