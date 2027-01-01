// The engine and the Atlas's files, fetched when somebody asks to walk. What the engine can do is in
// engine/web/src/lib.rs; this file only says the same in TypeScript.

import { known } from '../i18n';
import { made, read, type English, type Profile, type Resident, type Told } from './profiles';
import type { SoundList } from './sound';
import type { Waypoint } from './waypoints';

export interface Wanderer {
  bring(listed: string, model: Uint8Array, light: Uint8Array | undefined): void;
  meet(id: string, light: Uint8Array): void;
  know(roster: string): void;
  open(layout: string, view: string | undefined, door: string | undefined, now: () => number): void;
  /** Takes the land between the towns. Without it a town ends at its edge. */
  spread(outline: string, heights: string): void;
  /** The id of the town one is at, or that is the nearest. It changes on the way from one to the next. */
  place(): string;
  /** The town one comes near, whose files `prepare` needs. Nothing most of the time. */
  wants(): string;
  prepare(layout: string, view: string | undefined, now: () => number): void;
  /** The town inside a mountain whose foot one stands at. */
  enters(): string;
  /** Is one out on the land, beyond the ground of the town? */
  outside(): boolean;
  /** The trip one is on: the ids of the two towns, how far along one is and how long it is, in metres, by tabs. */
  trip(): string;
  /** Its way from above: metres east and south, spot after spot. */
  trip_line(): Float64Array;
  /** Where one is on the land, in those metres, and which way one goes. */
  on_land(): Float64Array;
  /** Every town, a line each: id and those metres, by tabs. */
  towns(): string;
  /** The land around a spot: so many cells of so many metres each. */
  land_map(x: number, z: number, cell: number, wide: number, high: number): Uint8Array;
  repaint(canvas: HTMLCanvasElement, webgl: boolean): void;
  /** How many lines the picture has, how far one sees and sees people in metres, how much farther than usual things keep
   *  their full shape, and how many spots a dot takes the mean of. `resize` comes after it. */
  graphics(lines: number, sight: number, people: number, detail: number, taps: number): void;
  /** What makes the picture finer, one bit each (`bits` in levels.ts). A painter that can't throws, and goes on as before. */
  extras(bits: number): void;
  resize(width: number): void;
  look(clockwise: number, up: number): void;
  go(seconds: number, ahead: number, aside: number, turn: number, run: boolean, climb?: number): void;
  winga(): string;
  /** What the door before the walker would do: `open` or `shut`, or nothing when none is in reach. */
  door(): string;
  /** Where one can ride to from here, the nearest first, a line each: the place's id, days, and pearls for a seat, by tabs. */
  rides(): string;
  /** Pays, and gets on to one of those places. */
  board(to: string): boolean;
  /** How many pearls one has. Nothing for a purse that never gets empty. */
  purse(): number | undefined;
  /** Where the ride goes: a place's id, or nothing on one's own feet. */
  rides_to(): string;
  /** Uses the door at a spot of the picture (0 to 1 from the left and from the top), or the one before the walker. */
  use_door(x?: number, y?: number): boolean;
  knows_winga(): boolean;
  flies(): boolean;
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
  /** Those in sight whom one can know by name, a line each: id, name, x, top, feet (0 to 1) and metres, by tabs. */
  known(): string;
  /** The doors that are near, the nearest first, a line each: x, y (0 to 1), metres, and 1 where one can go in, by tabs. */
  doorways(): string;
  spots(): string;
  visit(id: string): boolean;
  time(): string;
  day(): number;
  country_map(step: number): Uint8Array;
  pass(hours: number): void;
  at(): Float64Array;
  stand(x: number, z: number, yaw: number): void;
  /** Before somebody with a name, by their id on the Atlas. False when they aren't in town. */
  stand_before(who: string): boolean;
  shot(): string;
  stand_at(view: string, room: string, x: number, y: number, bearing: number, up: number): boolean;
  enter_view(view: string, room: string): boolean;
  tilt(up: number): void;
  /** Takes what there is to hear, `sounds/sounds.json`. */
  hears(sounds: string): void;
  /** What one hears now, a line each: src/scripts/walk/sound.ts reads them. */
  heard(): string;
}
interface Module {
  default(options: { module_or_path: string }): Promise<unknown>;
  Wanderer: new (canvas: HTMLCanvasElement, webgl: boolean, scenery: string, looks: string, country: string, year: number, of: number) => Wanderer;
}

/** A place of the Atlas: public/world/places.json, written by engine/inspect/src/pack.rs. */
export interface Place {
  id: string; ready: boolean; name?: string | null; kind?: string; at?: [number, number];
  picture?: boolean; models?: Model[]; folk?: Model[]; /** Has it a file of its people? */ people?: boolean; leads?: string[]; why?: string;
}
/** One of the Atlas's 3D models, as models/made/index.json has it. The engine reads the rest of it. */
export interface Model { id: string; file: string; light?: { file: string } }
export interface World {
  atlas: { repo: string; commit: string; date: string };
  map: { size: [number, number] };
  places: Place[];
  /** What one rides through the air: a Big Winga and its seat. */
  ride: Model[];
}

/** How many days it is from each ready place to each: public/world/days.json. */
export interface Days { places: string[]; days: number[][] }

/** A model and its files, for `Wanderer.bring`. */
export type Shape = [listed: string, model: Uint8Array, light: Uint8Array | undefined];

/** What a town is raised from, and its picture for the map. */
export interface TownFiles { layout: string; view?: string; picture?: ImageBitmap; models: Shape[]; people: string }

/** Whom one can know by name in a town: public/world/people/towns/. The engine reads the rest of it. */
interface Roster { year: number; places: { people: Resident[] }[] }
const NOBODY = '{"format": 1, "year": 0}';

export class Library {
  private base: string;
  private version: string;
  /** The models that the engine was given. */
  private has = new Set<string>();
  /** The people of the town one is at, and those of every town that was fetched. */
  private people = NOBODY;
  private peoples = new Map<string, string>();
  /** What was fetched of the profiles, by language. */
  private told = new Map<string, Promise<unknown>>();

  /** `base` is the site's folder, `version` the Atlas's commit: a new copy gets new addresses, so no old file is mixed in. */
  constructor(base: string, version: string) {
    [this.base, this.version] = [base, version];
  }

  private async get(file: string): Promise<Response> {
    const answer = await fetch(`${this.base}/world/${file}?v=${this.version}`);
    if (!answer.ok) throw new Error(`${file}: ${answer.status}`);
    return answer;
  }
  /** A file that tools/engine.ts packed, because GitHub Pages packs only the kinds it knows, and a model isn't one. */
  private async bytes(file: string): Promise<Uint8Array> {
    const packed = (await this.get(`${file}.gz`)).body!.pipeThrough(new DecompressionStream('gzip'));
    return new Uint8Array(await new Response(packed).arrayBuffer());
  }
  private text = async (file: string): Promise<string> => (await this.get(file)).text();

  world = async (): Promise<World> => (await this.get('places.json')).json() as Promise<World>;

  /** What there is to hear: for the page, and as it is for the engine. */
  sounds = async (): Promise<[SoundList, string]> => { const all = await this.text('sounds/sounds.json'); return [JSON.parse(all) as SoundList, all]; };
  /** The file of a sound. */
  sound = async (file: string): Promise<ArrayBuffer> => (await this.get(`sounds/${file}`)).arrayBuffer();

  /** Where the novels' pictures were taken, as the Atlas has them. */
  waypoints = async (): Promise<Waypoint[]> => ((await (await this.get('world/waypoints.json')).json()) as { waypoints: Waypoint[] }).waypoints;

  /** What the Atlas knows about somebody, in the page's language where it has that, or else in English. */
  profile = async (id: string): Promise<Profile> => {
    const { year, places } = JSON.parse(this.people) as Roster;
    const resident = places?.flatMap((p) => p.people).find((p) => `${p.region}-${p.who}` === id);
    if (resident) return made(resident, year, known);
    const mine = document.documentElement.lang || 'en';
    const [english, told] = await Promise.all([
      this.profiles('en') as Promise<English>,
      // A language that the Atlas doesn't have is no reason to show nothing.
      mine === 'en' ? undefined : (this.profiles(mine) as Promise<Told>).catch(() => undefined),
    ]);
    const profile = read(id, english, told);
    if (!profile) throw new Error(`${id}: no profile`);
    return profile;
  };

  private profiles(lang: string): Promise<unknown> {
    const asked = this.told.get(lang) ?? this.get(`people/profiles/${lang}.json`).then((r) => r.json());
    this.told.set(lang, asked);
    asked.catch(() => this.told.delete(lang));
    return asked;
  }

  days = async (): Promise<Days> => (await this.get('days.json')).json() as Promise<Days>;

  /** The engine, on this canvas. Without WebGL 2 the processor paints, and `why` says what was wrong. */
  async engine(name: string, canvas: (webgl: boolean) => HTMLCanvasElement, webgl: boolean): Promise<{ wanderer: Wanderer; why?: unknown }> {
    const at = `${this.base}/engine/${name}`;
    const [module, scenery, looks, country, land, heights] = await Promise.all([
      (import(/* @vite-ignore */ `${at}.js`) as Promise<Module>).then(async (m) => { await m.default({ module_or_path: `${at}_bg.wasm` }); return m; }),
      this.text('drafts/scenery.json'), this.text('drafts/pixel.json'), this.text('country.json'), this.text('land.json'), this.text('heights.json'),
    ]);
    // The Vraki day beside today, by UTC, as the Atlas's own map counts it. The engine takes it to the year of the walk.
    const now = new Date(), year = now.getUTCFullYear();
    const of = Math.floor((now.getTime() - Date.UTC(year, 0, 1)) / 86_400_000);
    const make = (gl: boolean): Wanderer => {
      const wanderer = new module.Wanderer(canvas(gl), gl, scenery, looks, country, year, of);
      wanderer.spread(land, heights);
      return wanderer;
    };
    if (webgl) {
      try {
        return { wanderer: make(true) };
      } catch (why) {
        return { wanderer: make(false), why };
      }
    }
    return { wanderer: make(false) };
  }

  /** The models of a place that weren't fetched before. */
  private async models(place: Place): Promise<Shape[]> {
    const shapes = await Promise.all((place.models ?? []).filter((m) => !this.has.has(m.id)).map(async (m): Promise<Shape> => [
      JSON.stringify(m), ...await Promise.all([this.bytes(`models/made/${m.file}`), m.light ? this.bytes(`models/made/${m.light.file}`) : undefined]),
    ]));
    place.models?.forEach((m) => this.has.add(m.id));
    return shapes;
  }

  /** What one rides, by its light models alone: its rider never sees all of it at once. */
  ride = async (world: World): Promise<Shape[]> => Promise.all(world.ride.map(async (m): Promise<Shape> => [
    JSON.stringify(m), await this.bytes(`models/made/${(m.light ?? m).file}`), undefined,
  ]));

  /** The people of a place that weren't fetched before, by their light models: nobody waits for them. */
  folk = async (place: Place): Promise<[id: string, light: Uint8Array][]> => {
    const missing = (place.folk ?? []).filter((m) => !this.has.has(m.id));
    const bodies = await Promise.all(missing.map(async (m): Promise<[string, Uint8Array]> => [m.id, await this.bytes(`models/made/${(m.light ?? m).file}`)]));
    missing.forEach((m) => this.has.add(m.id));
    return bodies;
  };

  async town(place: Place): Promise<TownFiles> {
    const [layout, view, picture, models, people] = await Promise.all([
      this.text(`drafts/layouts/${place.id}.json`),
      place.picture ? this.text(`views/${place.id}.json`) : undefined,
      place.picture ? this.get(`views/pixel/${place.id}.png`).then((r) => r.blob()).then(createImageBitmap) : undefined,
      this.models(place),
      place.people ? this.text(`people/towns/${place.id}.json`) : NOBODY,
    ]);
    this.peoples.set(place.id, people);
    return { layout, view, picture, models, people };
  }

  /** One is at this town now, which was fetched before. */
  at(place: Place): void {
    this.people = this.peoples.get(place.id) ?? NOBODY;
  }
}
