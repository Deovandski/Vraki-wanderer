// How much work the walk's picture is: what somebody can choose, the three levels, and the first guess of which one a
// device can do. It knows nothing of a page, so tools/graphics-test.ts can call it. What every choice costs, and where the
// limits come from: docs/decisions/27-three-levels-and-a-watch.md.

export type Level = 'low' | 'medium' | 'high';
export const ORDER: Level[] = ['low', 'medium', 'high'];

/** What a level sets. */
export interface Reach {
  /** How far one sees on a clear day, in metres. The weather takes its part of it. */
  sight: number;
  /** How far away one sees people and animals, in metres. */
  people: number;
  /** How much farther than usual things keep their full shape. */
  detail: number;
  /** How many spots a dot of the picture takes the mean of, at most. */
  smooth: number;
}

/** Medium is how the walk was before there were levels. */
export const LEVELS: Record<Level, Reach> = {
  low: { sight: 630, people: 80, detail: 0.5, smooth: 2 },
  medium: { sight: 1260, people: 160, detail: 1, smooth: 8 },
  high: { sight: 1890, people: 240, detail: 2, smooth: 8 },
};

/** What the lists offer. */
export const CHOICES = {
  sight: [420, 630, 840, 1260, 1890, 2520],
  people: [80, 160, 240, 320],
  detail: [0.5, 1, 2],
  smooth: [2, 8],
  lines: [150, 200, 300, 400, 600, 800],
  limit: [0, 30, 60],
} as const;

/** What makes the picture finer, in the order of `Extras` in the engine's look crate. Everybody has all of them, unless their
 * device is too slow or they turn some off. */
export const EXTRAS = ['shadows', 'corners', 'water', 'lamps', 'glow'] as const;
export type Extra = (typeof EXTRAS)[number];

/** The same as the engine takes it: one bit for each. */
export const bits = (extras: readonly Extra[]): number => extras.reduce((all, e) => all | (1 << EXTRAS.indexOf(e)), 0);

/** The ones that take little time. */
export const LIGHT: readonly Extra[] = ['corners', 'water', 'glow'];

/** What the walk tries by itself, from the least work to the most: the level, and the extras. Shadows and the light of lamps
 * go before the drawing distance does, because they take the most time of the extras. */
export const STEPS = {
  lowest: { level: 'low', extras: [], says: 'low without extras' },
  low: { level: 'low', extras: LIGHT, says: 'low with the light extras' },
  middle: { level: 'medium', extras: LIGHT, says: 'medium with the light extras' },
  medium: { level: 'medium', extras: EXTRAS, says: 'medium' },
  high: { level: 'high', extras: EXTRAS, says: 'high' },
} as const satisfies Record<string, { level: Level; extras: readonly Extra[]; says: string }>;
export type Step = keyof typeof STEPS;
export const LADDER = Object.keys(STEPS) as Step[];

/** The extras of somebody who chose a level and no extras. */
export const extrasOf = (level: Level | 'own'): readonly Extra[] => STEPS[level === 'own' ? 'medium' : level].extras;

/** How many lines high the picture is until somebody chooses: the Atlas's pixel art, on every level. */
export const LINES = 200;

/** What a browser remembers of this. Nothing in it means: the walk decides by itself. */
export interface Choice {
  /** One of the levels for good, or `own` for what `own` says. */
  level?: Level | 'own';
  own?: Reach;
  lines?: number;
  /** The most pictures a second, or 0. */
  limit?: number;
  /** The extras that somebody picked. */
  extras?: Extra[];
  /** The step that the walk found for this device. */
  found?: Step;
}

/** A choice as it may be: whatever a browser kept from an older version, or somebody wrote there, is left out. */
export function valid(c: unknown): Choice {
  const from = (c && typeof c === 'object' ? c : {}) as Choice;
  const of = <T>(list: readonly T[], v: unknown): T | undefined => (list.includes(v as T) ? (v as T) : undefined);
  const own = from.own && typeof from.own === 'object' ? from.own : undefined;
  const reach = own && (['sight', 'people', 'detail', 'smooth'] as const).every((k) => of<number>(CHOICES[k], own[k]) !== undefined)
    ? { sight: own.sight, people: own.people, detail: own.detail, smooth: own.smooth } : undefined;
  const level = of<Level | 'own'>([...ORDER, 'own'], from.level);
  return {
    level: level === 'own' && !reach ? undefined : level,
    own: reach,
    lines: of<number>(CHOICES.lines, from.lines),
    limit: of<number>(CHOICES.limit, from.limit),
    extras: Array.isArray(from.extras) ? EXTRAS.filter((e) => from.extras!.includes(e)) : undefined,
    found: of<Step>(LADDER, from.found),
  };
}

/** What a browser tells about its device. Most tell only some of it. */
export interface Device {
  /** What the graphics card calls itself. Nothing when the processor paints. */
  card?: string;
  /** In GB, rounded, and only from Chrome and its relatives. */
  memory?: number;
  cores?: number;
}

/** Cards that don't exist: the processor does their work. */
const PRETENDED = /swiftshader|llvmpipe|softpipe|software|basic render/i;
/** Old ones, and those of the cheapest phones and of laptops before about 2015. */
const SLOW = /mali-(4\d\d|t\d+|g31|g51|g52|g57)\b|adreno(?: \(tm\))? ([1-5]\d\d|6[01]\d)\b|powervr|vivante|videocore|intel(?:\(r\))? hd graphics(?! [56]\d\d)|gma|geforce (?:gt |[2-7]\d\dm?\b)/i;
/** Cards for games, and those of the best phones since about 2022. */
const FAST = /apple m\d|immortalis|mali-g(7[1-9]\d|9\d\d)|adreno(?: \(tm\))? (7[3-9]\d|8\d\d)\b|xclipse 9\d\d|rtx|gtx 1[06]\d0|radeon(?:\(tm\))? (?:rx|pro)|\barc\b/i;

/** Which level to begin with, and why. What the walk then measures counts for more. */
export function guess({ card, memory, cores }: Device): { level: Level; why: string } {
  if (card === undefined) return { level: 'low', why: 'no graphics card' };
  // `ANGLE (Qualcomm, Adreno (TM) 740, OpenGL ES 3.2)` and `Adreno (TM) 740, or similar` are about the same card.
  const name = /^ANGLE \((?:[^,]*, )?(.*?)(?: Direct3D.*| \(0x.*|, .*)?\)$/.exec(card)?.[1] ?? card;
  if (PRETENDED.test(card)) return { level: 'low', why: 'the processor stands in for a card' };
  if (memory !== undefined && memory <= 2) return { level: 'low', why: `${memory} GB of memory` };
  if (cores !== undefined && cores <= 2) return { level: 'low', why: `${cores} processor cores` };
  if (SLOW.test(card)) return { level: 'low', why: name };
  const room = (memory ?? 8) >= 8 && (cores ?? 8) >= 6;
  // Safari calls every one of Apple's the same, from an old iPhone's to the newest Mac's.
  if (FAST.test(card) && room) return { level: 'high', why: name };
  return { level: 'medium', why: name };
}
