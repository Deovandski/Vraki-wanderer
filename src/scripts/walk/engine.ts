// The engine and the Atlas's files, fetched when somebody asks to walk. What the engine can do is in
// engine/web/src/lib.rs; this file only says the same in TypeScript.

export interface Wanderer {
  open(layout: string, view: string | undefined, door: string | undefined, now: () => number): void;
  repaint(canvas: HTMLCanvasElement, webgl: boolean): void;
  resize(width: number): void;
  look(clockwise: number, up: number): void;
  go(seconds: number, ahead: number, aside: number, turn: number, run: boolean): void;
  steady(steady: boolean): void;
  paint(): void;
  show_weather(name: string): boolean;
  show_season(name: string): boolean;
  next_season(): void;
  debug(): string;
  on_picture(): Float64Array;
  on_ground_map(): Float64Array;
  ground_map(): Uint8Array;
  near(): string;
  sign(): string;
  spots(): string;
  visit(id: string): boolean;
  time(): string;
  day(): number;
  country_map(step: number): Uint8Array;
  pass(hours: number): void;
  at(): Float64Array;
  stand(x: number, z: number, yaw: number): void;
}
interface Module {
  default(options: { module_or_path: string }): Promise<unknown>;
  Wanderer: new (canvas: HTMLCanvasElement, webgl: boolean, scenery: string, looks: string, country: string, year: number, of: number) => Wanderer;
}

/** A place of the Atlas: public/world/places.json, written by engine/inspect/src/pack.rs. */
export interface Place {
  id: string; ready: boolean; name?: string | null; kind?: string; at?: [number, number];
  picture?: boolean; leads?: string[]; why?: string;
}
export interface World {
  atlas: { repo: string; commit: string; date: string };
  map: { size: [number, number] };
  places: Place[];
}

/** How many days it is from each ready place to each: public/world/days.json. */
export interface Days { places: string[]; days: number[][] }

/** What a town is raised from, and its picture for the map. */
export interface TownFiles { layout: string; view?: string; picture?: ImageBitmap }

export class Library {
  private base: string;
  private version: string;

  /** `base` is the site's folder, `version` the Atlas's commit: a new copy gets new addresses, so no old file is mixed in. */
  constructor(base: string, version: string) {
    [this.base, this.version] = [base, version];
  }

  private async get(file: string): Promise<Response> {
    const answer = await fetch(`${this.base}/world/${file}?v=${this.version}`);
    if (!answer.ok) throw new Error(`${file}: ${answer.status}`);
    return answer;
  }
  private text = async (file: string): Promise<string> => (await this.get(file)).text();

  world = async (): Promise<World> => (await this.get('places.json')).json() as Promise<World>;

  days = async (): Promise<Days> => (await this.get('days.json')).json() as Promise<Days>;

  /** The engine, on this canvas. Without WebGL 2 the processor paints, and `why` says what was wrong. */
  async engine(name: string, canvas: (webgl: boolean) => HTMLCanvasElement, webgl: boolean): Promise<{ wanderer: Wanderer; why?: unknown }> {
    const at = `${this.base}/engine/${name}`;
    const [module, scenery, looks, country] = await Promise.all([
      (import(/* @vite-ignore */ `${at}.js`) as Promise<Module>).then(async (m) => { await m.default({ module_or_path: `${at}_bg.wasm` }); return m; }),
      this.text('drafts/scenery.json'), this.text('drafts/pixel.json'), this.text('country.json'),
    ]);
    // The Vraki day beside today, by UTC, as the Atlas's own map counts it.
    const now = new Date(), year = now.getUTCFullYear();
    const of = Math.floor((now.getTime() - Date.UTC(year, 0, 1)) / 86_400_000);
    const make = (gl: boolean): Wanderer => new module.Wanderer(canvas(gl), gl, scenery, looks, country, year, of);
    if (webgl) {
      try {
        return { wanderer: make(true) };
      } catch (why) {
        return { wanderer: make(false), why };
      }
    }
    return { wanderer: make(false) };
  }

  async town(place: Place): Promise<TownFiles> {
    const [layout, view, picture] = await Promise.all([
      this.text(`drafts/layouts/${place.id}.json`),
      place.picture ? this.text(`views/${place.id}.json`) : undefined,
      place.picture ? this.get(`views/pixel/${place.id}.png`).then((r) => r.blob()).then(createImageBitmap) : undefined,
    ]);
    return { layout, view, picture };
  }
}
