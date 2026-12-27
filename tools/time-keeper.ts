// The Time Keeper of HusbandOutWorld, for the walk: its own script and styles, unchanged, from its public repository, and
// the finished watch with its picture from its website, the way Vraki Atlas takes them. `npm run build` runs this, so a
// change there shows here after the next build. They go to public/time-keeper/, which isn't in git.
// Without them the build goes on, and the walk shows only the time.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const OUT = path.join(ROOT, 'public/time-keeper');
const SITE = 'https://www.husbandoutworld.com';
const SOURCE = 'https://raw.githubusercontent.com/Deovandski/HusbandOutWorld/HEAD/site';
const { base } = JSON.parse(fs.readFileSync(path.join(ROOT, 'site.config.json'), 'utf8')) as { base: string };

async function get(url: string): Promise<Buffer> {
  const answer = await fetch(url, { signal: AbortSignal.timeout(20_000) });
  if (!answer.ok) throw new Error(`${url}: ${answer.status}`);
  return Buffer.from(await answer.arrayBuffer());
}

fs.rmSync(OUT, { recursive: true, force: true });
try {
  const [script, styles, page] = await Promise.all([get(`${SOURCE}/js/time-keeper.js`), get(`${SOURCE}/css/time-keeper.css`), get(`${SITE}/data/time-keeper.html`)]);
  const files = new Map([['time-keeper.js', script], ['time-keeper.css', styles]]);
  // The picture comes along too, so the walk asks no other site for anything.
  let html = page.toString('utf8');
  for (const url of new Set(html.match(/https:\/\/www\.husbandoutworld\.com\/media\/[\w.-]+/g))) {
    files.set(path.basename(url), await get(url));
    html = html.replaceAll(url, `${base}/time-keeper/${path.basename(url)}`);
  }
  if (!html.includes('data-time-keeper-root')) throw new Error('the page has no Time Keeper in it');
  files.set('time-keeper.html', Buffer.from(html));
  fs.mkdirSync(OUT, { recursive: true });
  for (const [name, bytes] of files) fs.writeFileSync(path.join(OUT, name), bytes);
  console.log(`The Time Keeper, ${files.size} files.`);
} catch (error) {
  console.warn(`::warning::The Time Keeper could not be copied (${error instanceof Error ? error.message : String(error)}). The walk shows only the time.`);
}
