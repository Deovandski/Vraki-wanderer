// The words of an issue about what one looks at, and the address of the form on GitHub that they are filled into. Pure words:
// tools/engine-test.ts runs this without a page. They are English whatever the page's language, like the issues they go to.
import type { World } from './engine';

/** What the engine says about the middle of the picture: the lines of its debug screen, by name. */
export type Seen = Map<string, string>;

export function seen(debug: string): Seen {
  return new Map(debug.split('\n').map((l) => l.split('\t')).filter((l) => l[1]).map(([, name, words]) => [name, words]));
}

/** The line of the Atlas's file, as it was when this walk was built. */
const file = (s: Seen, atlas: World['atlas']): string => `${atlas.repo}/blob/${atlas.commit}/${s.get('file') ?? ''}`;
export const thing = (s: Seen): string => s.get('which is') || s.get('looking at') || 'the sky';
const lines = (...l: (string | false | undefined)[]): string => l.filter(Boolean).join('\n');

function facts(s: Seen, atlas: World['atlas'], here: string): string {
  return lines(
    `- **Looking at:** ${thing(s)}${s.get('looking at') ? `, ${s.get('looking at')}` : ''}`,
    s.has('item') && `- **Item:** \`${s.get('item')}\``,
    s.has('file') && `- **Where it comes from:** ${file(s, atlas)}`,
    s.has('made here') && `- **A rule of the walk, not of the Atlas:** ${s.get('made here')}`,
    `- **Stand there:** ${here}`,
  );
}

/** The Atlas's form, .github/ISSUE_TEMPLATE/change-request.yml: its fields are filled in by their ids. */
export function toAtlas(s: Seen, atlas: World['atlas'], here: string): string {
  const [x, y] = (s.get('on the map') ?? '').split(', ').map((n) => Number(n).toFixed(1));
  return `${atlas.repo}/issues/new?${new URLSearchParams({
    template: 'change-request.yml',
    title: `${(s.get('place') ?? '').replace(/ \([^()]*\)$/, '')}: `,
    where: `${s.get('place')}, x ${x}, y ${y}`,
    issue: `\n\nSeen in Vraki Wanderer:\n${facts(s, atlas, here)}`,
  })}`;
}

/** What says where one stood and what it was like, in the order of the report. */
const TOLD = ['position', 'floor', 'on the plan', 'facing', 'pace', 'ground', 'clock', 'weather', 'painter', 'picture'];
/** Already in the report under another name, or so long that the address would get longer than GitHub takes. */
const LEFT_OUT = ['place', 'looking at', 'which is', 'item', 'file', 'made here', 'the Atlas says'];

/** The rest of the debug screen, folded away. */
function rest(s: Seen): string {
  const others = [...s].filter(([k]) => !TOLD.includes(k) && !LEFT_OUT.includes(k)).map(([k, words]) => `${k}: ${words}`);
  return `\n<details><summary>The rest of the debug screen</summary>\n\n\`\`\`text\n${others.join('\n')}\n\`\`\`\n</details>`;
}

export function toWalk(s: Seen, atlas: World['atlas'], here: string, repo: string): string {
  return `${repo}/issues/new?${new URLSearchParams({
    title: `${(s.get('place') ?? '').replace(/ \([^()]*\)$/, '')}: `,
    body: lines(
      '### What is wrong\n\n\n### Picture\n\n\n### What the walk knew',
      facts(s, atlas, here),
      ...TOLD.filter((k) => s.has(k)).map((k) => `- **${k[0].toUpperCase()}${k.slice(1)}:** ${s.get(k)}`),
      `- **Atlas:** ${atlas.commit.slice(0, 7)} of ${atlas.date}`,
      rest(s),
    ),
  })}`;
}
