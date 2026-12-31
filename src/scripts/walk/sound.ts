// Plays what one hears. The engine says what that is (engine/web/src/heard.rs), a few times a second: which sound, how loud,
// from which side and when. This only fetches the files, once each and not before somebody hears them, and mixes them.
// A browser lets a page make no sound until somebody presses something, so it is made in the press on "Walk".

/** sounds/sounds.json, as far as the page needs it. */
export interface SoundList { sounds: { id: string; file: string; loop?: [from: number, seconds: number]; takes?: [from: number, seconds: number][] }[] }

/** A line of `Wanderer.heard`. */
export type Heard =
  | { on: string; sound: string; gain: number; side: number; under: number }
  | { on?: undefined; sound: string; take: number; after: number; rate: number; gain: number; side: number; under: number };

export function read(line: string): Heard | undefined {
  const [kind, ...f] = line.split('\t');
  const n = (from: number): number[] => f.slice(from).map(Number);
  if (kind === 'on') { const [gain, side, under] = n(2); return { on: f[0], sound: f[1], gain, side, under }; }
  if (kind === 'once') { const [take, after, rate, gain, side, under] = n(1); return { sound: f[0], take, after, rate, gain, side, under }; }
  return undefined;
}

/** How often it asks the engine, in milliseconds. The engine tells what sounds within the next 160. */
const EVERY = 70;
/** How long something that goes on takes to become louder or quieter, in seconds. */
const EASE = 0.12;
/** So many short sounds at once are enough: one more is left out. */
const MOST = 32;
/** What is lost only over this many hertz needs no filter. */
const CLEAR = 13_000;
/** The engine's numbers leave room for all of it at once. With the volume at its highest it is this much louder. */
const POWER = 3;

interface Voice { source: AudioBufferSourceNode; gain: GainNode; side: StereoPannerNode; filter: BiquadFilterNode }

export class Sound {
  private context: AudioContext;
  private master: GainNode;
  private fetch: (file: string) => Promise<ArrayBuffer>;
  private list = new Map<string, SoundList['sounds'][number]>();
  private buffers = new Map<string, AudioBuffer | undefined>();
  private voices = new Map<string, Voice>();
  private short = 0;
  private asked = 0;
  private loud = POWER;
  private isOn = true;
  /** What went wrong, for the debug screen. */
  wrong = '';

  /** To be made while somebody presses something. */
  constructor(fetch: (file: string) => Promise<ArrayBuffer>) {
    this.fetch = fetch;
    this.context = new AudioContext({ latencyHint: 'interactive' });
    this.master = this.context.createGain();
    // Rain, thunder and a wagon together stay under what a speaker can do.
    const press = this.context.createDynamicsCompressor();
    press.threshold.value = -14;
    press.ratio.value = 6;
    this.master.connect(press).connect(this.context.destination);
    // Nobody hears a page that they don't see. And a browser that didn't let it begin lets it after the next press.
    document.addEventListener('visibilitychange', () => this.wake());
    for (const press of ['pointerup', 'keydown']) addEventListener(press, () => this.wake(), { passive: true });
    this.wake();
  }

  know(list: SoundList): void { for (const s of list.sounds) this.list.set(s.id, s); }

  get on(): boolean { return this.isOn; }
  set on(on: boolean) { this.isOn = on; this.wake(); }

  /** From 0 to 100. Half way sounds half as loud, which takes a good deal less than half the power. */
  set volume(volume: number) {
    this.loud = POWER * (Math.max(0, Math.min(100, volume)) / 100) ** 2;
    this.master.gain.setTargetAtTime(this.loud, this.context.currentTime, 0.03);
  }

  private wake(): void {
    const should = this.isOn && !document.hidden;
    if (should && this.context.state !== 'running') void this.context.resume().catch(() => {});
    if (!should && this.context.state === 'running') void this.context.suspend().catch(() => {});
  }

  /** Once a frame. `heard` asks the engine, and is asked only when it is time. */
  frame(now: number, heard: () => string): void {
    if (!this.isOn || !this.loud || this.context.state !== 'running' || !this.list.size || now - this.asked < EVERY) return;
    this.asked = now;
    this.play(heard());
  }

  /** The names of what goes on now. */
  get now(): string { return [...this.voices.keys()].join(', '); }

  play(lines: string): void {
    const left = new Set(this.voices.keys());
    for (const line of lines.split('\n')) {
      const h = read(line);
      if (!h) continue;
      const buffer = this.buffer(h.sound);
      if (h.on === undefined) { if (buffer) this.once(h, buffer); continue; }
      left.delete(h.on);
      const voice = this.voices.get(h.on) ?? (buffer && this.begin(h.on, h.sound, buffer));
      if (!voice) continue;
      const t = this.context.currentTime;
      voice.gain.gain.setTargetAtTime(h.gain, t, EASE);
      voice.side.pan.setTargetAtTime(h.side, t, EASE);
      voice.filter.frequency.setTargetAtTime(h.under, t, EASE);
    }
    for (const name of left) {
      const voice = this.voices.get(name)!;
      this.voices.delete(name);
      voice.gain.gain.setTargetAtTime(0, this.context.currentTime, EASE);
      voice.source.stop(this.context.currentTime + EASE * 6);
    }
  }

  /** A sound's file, once it was fetched. What isn't there yet is left out: a step that comes late is worse than none. */
  private buffer(id: string): AudioBuffer | undefined {
    const listed = this.list.get(id);
    if (listed && !this.buffers.has(id)) {
      this.buffers.set(id, undefined);
      this.fetch(listed.file).then((bytes) => this.context.decodeAudioData(bytes)).then((b) => { this.buffers.set(id, b); })
        .catch((why: unknown) => { this.wrong = `${id}: ${String(why)}`; }); // and nobody asks for it again
    }
    return this.buffers.get(id);
  }

  private chain(source: AudioBufferSourceNode, under: number, side: number, always: boolean): Omit<Voice, 'source'> {
    const [gain, pan, filter] = [this.context.createGain(), this.context.createStereoPanner(), this.context.createBiquadFilter()];
    filter.frequency.value = under;
    pan.pan.value = side;
    (always || under < CLEAR ? source.connect(filter) : source).connect(gain).connect(pan).connect(this.master);
    return { gain, side: pan, filter };
  }

  private begin(name: string, id: string, buffer: AudioBuffer): Voice {
    const source = this.context.createBufferSource();
    source.buffer = buffer;
    source.loop = true;
    const [from, seconds] = this.list.get(id)!.loop ?? [0, buffer.duration];
    [source.loopStart, source.loopEnd] = [from, Math.min(from + seconds, buffer.duration)];
    const voice = { source, ...this.chain(source, CLEAR, 0, true) };
    voice.gain.gain.value = 0;
    // Two wagons beside each other shouldn't rattle as one.
    source.start(0, from + (name.length * 0.37 + this.voices.size * 0.61) % seconds);
    this.voices.set(name, voice);
    return voice;
  }

  private once(h: Extract<Heard, { take: number }>, buffer: AudioBuffer): void {
    const take = this.list.get(h.sound)?.takes?.[h.take];
    if (!take || this.short >= MOST) return;
    const source = this.context.createBufferSource();
    source.buffer = buffer;
    source.playbackRate.value = h.rate;
    this.chain(source, h.under, h.side, false).gain.gain.value = h.gain;
    this.short++;
    source.onended = () => { this.short--; source.disconnect(); };
    // A little more than the take, because a browser may have cut the beginning of the file off, or put some there.
    source.start(this.context.currentTime + h.after, Math.max(0, take[0] - 0.01), take[1] + 0.06);
  }
}
