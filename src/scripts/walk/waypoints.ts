// Where the pictures of the novels were "taken". The Atlas has the list (world/waypoints.json) and decides; this page
// lets somebody stand there, and hands over spots in the Atlas's own numbers. Pure words and numbers: tools/engine-test.ts
// runs this without a page.
import type { World } from './engine';

/** One line of the Atlas's list. Its fields are explained in world/README.md there. */
export interface Waypoint {
  id: string; picture: string; volume: number; place: string | null; view: string | null; room: string | null; near: string | null;
  at: [number, number] | null; eye: number; bearing: number | null; pitch: number | null; fov: number | null; source: string;
}
/** What the engine says about the picture as it is now: `Wanderer.shot`. */
export interface Shot {
  place: string; view: string; room: string | null; at: [number, number]; eye: number; bearing: number; pitch: number; fov: number;
}
/** A spot that this browser keeps, and where that is in the walk: metres east and south, and degrees. */
export interface Kept extends Shot { stand: [number, number, number] }
export type Spots = Record<string, Kept>;

/** The author's own files, beside the novels. */
const PICTURES = 'https://raw.githubusercontent.com/Deovandski/HusbandOutWorld/HEAD/Legacy/Behind The Scenes/Light Novel/Arc #1 - Dubious Contract/';
export const pictureOf = (w: Waypoint): string => encodeURI(PICTURES + w.picture).replaceAll('#', '%23');

/** What the Atlas says a picture shows, without the volume, which stands over the list. */
export const words = (w: Waypoint): string => w.source.replace(/^Vol \d+, /, '').replace(/^./, (c) => c.toUpperCase());

/** The kept spots as lines for the Atlas's list, in its order. The Atlas fills them in by their id. */
export function lines(all: Waypoint[], spots: Spots): string {
  const kept = all.filter((w) => spots[w.id]).map((w) => {
    const { place, view, room, at, eye, bearing, pitch, fov } = spots[w.id];
    return `  ${JSON.stringify({ id: w.id, place, view, room, at, eye, bearing, pitch, fov })}`;
  });
  return `[\n${kept.join(',\n')}\n]`;
}

/** The Atlas's form with the spots in it. GitHub takes no address that is much longer, so many spots have to be pasted. */
export function toAtlasList(all: Waypoint[], spots: Spots, atlas: World['atlas']): string {
  const form = (list: string): string => `${atlas.repo}/issues/new?${new URLSearchParams({
    template: 'change-request.yml',
    title: `Where the pictures of the novels were taken: ${all.filter((w) => spots[w.id]).length} spots`,
    where: 'world/waypoints.json',
    issue: `Spots from Vraki Wanderer, by the Atlas of ${atlas.date} (${atlas.commit.slice(0, 7)}). Each line fills in the waypoint with its id.\n\n\`\`\`json\n${list}\n\`\`\``,
  })}`;
  const whole = form(lines(all, spots));
  return whole.length < 7000 ? whole : form('paste the copied spots here');
}
