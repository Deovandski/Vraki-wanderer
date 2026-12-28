// Draws the site's icon: a house of Vraki at the end of a road, under its green moon. `npm run icon` writes public/icon.svg
// and the PNGs in public/icons/ from the 16 x 16 squares below, so they always show the same.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import sharp from 'sharp';

const PUBLIC = path.join(path.dirname(path.dirname(fileURLToPath(import.meta.url))), 'public');
const SIZE = 16;
const PICTURE = [
  '................',
  '............mm..',
  '.......rr..mm...',
  '......rrRR.mm...',
  '.....rrrRRR.mm..',
  '....rrrrRRRR....',
  '...rrrrrRRRRR...',
  '..rrrrrrRRRRRR..',
  '..rttttttttttR..',
  '....twwwwwwt....',
  '....twyddywt....',
  '....twyddywt....',
  'GGggtwwddwwtgGGG',
  'ggggggGppGgggggg',
  'gggggGppppGggggg',
  'ggggGppppppGgggg',
];
const COLOURS: Record<string, string> = {
  '.': '#0b1a1c', // the night
  m: '#9be36b', // the moon
  r: '#e4483f', R: '#b0303a', // the roof
  t: '#5a2d27', // timber
  w: '#ead4aa', // plaster
  y: '#ffd24a', // a window with a light behind it
  d: '#7a3b2e', // the door
  p: '#d9b27c', // the road
  g: '#2f7a4a', G: '#245f3d', // grass
};
const colour = (x: number, y: number): string => COLOURS[PICTURE[y]![x]!]!;

/** One rectangle for each run of the same colour, on whole numbers, so that nothing shows between them. */
function squares(): string {
  const out: string[] = [];
  for (let y = 0; y < SIZE; y++) {
    for (let x = 0, from = 0; x < SIZE; x++) {
      if (x + 1 < SIZE && colour(x + 1, y) === colour(from, y)) continue;
      out.push(`<path fill="${colour(from, y)}" d="M${from} ${y}h${x + 1 - from}v1h-${x + 1 - from}z"/>`);
      from = x + 1;
    }
  }
  return out.join('');
}

const svg = (body: string): string =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${SIZE} ${SIZE}" shape-rendering="crispEdges">${body}</svg>\n`;
fs.writeFileSync(path.join(PUBLIC, 'icon.svg'), svg(squares()));

const raw = Buffer.from(PICTURE.flatMap((_, y) => [...Array(SIZE).keys()].flatMap((x) => {
  const n = parseInt(colour(x, y).slice(1), 16);
  return [n >> 16, (n >> 8) & 255, n & 255];
})));
/** Whole steps only, so that every square stays square. The sky and the grass go on around the picture. */
async function png(name: string, size: number, step: number): Promise<void> {
  const [before, after] = [Math.floor((size - SIZE * step) / 2), Math.ceil((size - SIZE * step) / 2)];
  const large = await sharp(raw, { raw: { width: SIZE, height: SIZE, channels: 3 } })
    .resize(SIZE * step, SIZE * step, { kernel: 'nearest' }).png().toBuffer();
  await sharp(large).extend({ top: before, left: before, bottom: after, right: after, extendWith: 'copy' })
    .png({ palette: true, compressionLevel: 9 }).toFile(path.join(PUBLIC, 'icons', name));
}
await png('icon-192.png', 192, 12);
await png('icon-512.png', 512, 32);
// An Android launcher cuts this one to a circle or another shape: what counts is within 80% of it.
await png('icon-maskable-512.png', 512, 25);
await png('apple-touch-icon.png', 180, 10);
console.log('The icon, as an SVG and 4 PNGs.');
