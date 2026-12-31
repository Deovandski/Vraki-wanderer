// Paints the pictures of the walk for the front page and the README (src/assets/walk/), and the one that a shared link
// shows (public/link-preview.jpg), with the engine itself: `npm run pictures`. No browser is needed. Which ones they are
// is in src/data/pictures.json. Run it after a change that one can see in them, and look at them before committing.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import sharp from 'sharp';

interface Picture { id: string; town: string; hour?: number; season?: string; seconds?: number; eye?: number; winga?: number; beat?: number; heading?: number; pitch?: number; near?: number; month?: number; spot?: (number | string)[] }

const ROOT = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const OUT = path.join(ROOT, 'src/assets/walk');
const { pictures } = JSON.parse(fs.readFileSync(path.join(ROOT, 'src/data/pictures.json'), 'utf8')) as { pictures: Picture[] };

const build = spawnSync('cargo', ['build', '--locked', '--release', '-q', '-p', 'inspect'], { cwd: path.join(ROOT, 'engine'), stdio: 'inherit' });
if (build.status !== 0) process.exit(build.status ?? 1);

/** What a picture says about itself, for `inspect picture`. */
const env = (all: Record<string, number | undefined>): Record<string, string> =>
  Object.fromEntries(Object.entries(all).filter(([, v]) => v !== undefined).map(([k, v]) => [k, String(v)]));

const work = fs.mkdtempSync(path.join(os.tmpdir(), 'pictures-'));
fs.mkdirSync(OUT, { recursive: true });
for (const [n, p] of pictures.entries()) {
  const file = path.join(work, `${p.id}.png`);
  const paint = spawnSync(path.join(ROOT, 'engine/target/release/inspect'), ['picture', path.join(ROOT, 'atlas'), p.town, file, ...(p.spot ?? []).map(String)], {
    stdio: ['ignore', 'ignore', 'inherit'],
    env: { ...process.env, HOUR: String(p.hour ?? 12), SEASON: p.season ?? 'summer', SECONDS: String(p.seconds ?? 0), ...env({ EYE: p.eye, WINGA: p.winga, BEAT: p.beat, HEADING: p.heading, PITCH: p.pitch, NEAR: p.near, MONTH: p.month }) },
  });
  if (paint.status !== 0) process.exit(paint.status ?? 1);
  await sharp(file).webp({ lossless: true, effort: 6 }).toFile(path.join(OUT, `${p.id}.webp`));
  if (n === 0) await preview(file);
}
console.log(`${pictures.length} pictures of the walk, and the link preview.`);

/** The first picture with the site's name over it: 1200 x 630, under 300 KB (WhatsApp skips bigger ones). */
async function preview(file: string): Promise<void> {
  const [width, height] = [1200, 630];
  const words = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">
    <rect y="470" width="${width}" height="160" fill="#07090a" fill-opacity=".86"/>
    <rect y="470" width="${width}" height="6" fill="#3fd0d8"/>
    <g font-family="Inter, 'Segoe UI', 'DejaVu Sans', sans-serif" fill="#f2fbfb">
      <text x="56" y="548" font-size="60" font-weight="800">Vraki Wanderer</text>
      <text x="58" y="596" font-size="29" fill="#b9c8c9">Walk through the towns of Vraki, in a 3D engine written in Rust</text>
    </g></svg>`;
  // Whole steps only, so that the picture's own pixels stay square.
  const large = await sharp(file).resize(1280, 800, { kernel: 'nearest' }).toBuffer();
  await sharp(large).extract({ left: 40, top: 60, width, height })
    .composite([{ input: Buffer.from(words) }])
    .jpeg({ quality: 84, mozjpeg: true })
    .toFile(path.join(ROOT, 'public/link-preview.jpg'));
}
