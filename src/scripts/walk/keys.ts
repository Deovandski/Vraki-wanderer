// Every key of the walk, once. The controls and the buttons go by this list, and src/pages/walk.astro writes it on the
// screen, so a key that is shown always works and one that works is always shown. `says` ends up in the page's HTML, where
// it is translated with everything else.

export type Held = 'ahead' | 'back' | 'left' | 'right' | 'turnLeft' | 'turnRight' | 'run' | 'up' | 'down';
export type Pressed = 'door' | 'winga' | 'closer' | 'farther' | 'menu' | 'map' | 'travel' | 'later' | 'season' | 'who' | 'report' | 'pictures' | 'keep' | 'over' | 'sound' | 'full' | 'debug' | 'keys' | 'ground' | 'painter' | 'compare';

export interface Line {
  /** The keys, as they are written on a keyboard, by the code a browser has for them. */
  keys: [cap: string, code: string, does: Held | Pressed][];
  says: string;
  /** Works, and shows, only while the debug screen is on. */
  debug?: boolean;
  /** Works, and is written, on the bar for a picture of the novels. */
  bar?: boolean;
}

export const LINES: Line[] = [
  { keys: [['W', 'KeyW', 'ahead'], ['A', 'KeyA', 'left'], ['S', 'KeyS', 'back'], ['D', 'KeyD', 'right']], says: 'Walk' },
  { keys: [['↑', 'ArrowUp', 'ahead'], ['↓', 'ArrowDown', 'back']], says: 'Walk' },
  { keys: [['←', 'ArrowLeft', 'turnLeft'], ['→', 'ArrowRight', 'turnRight']], says: 'Turn' },
  { keys: [['Q', 'KeyQ', 'turnLeft'], ['E', 'KeyE', 'turnRight']], says: 'Turn' },
  { keys: [['Shift', 'ShiftLeft', 'run']], says: 'Hold to run' },
  { keys: [['U', 'KeyU', 'door']], says: 'Open or shut a door, get on or off a wagon' },
  { keys: [['B', 'KeyB', 'winga']], says: 'Get on a Big Winga, or off it' },
  { keys: [['Space', 'Space', 'up']], says: 'Up, on the Big Winga' },
  { keys: [['X', 'KeyX', 'down']], says: 'Down, on the Big Winga' },
  { keys: [['M', 'KeyM', 'map']], says: 'Map' },
  { keys: [['F', 'KeyF', 'travel']], says: 'Travel' },
  { keys: [['+', 'Equal', 'closer'], ['−', 'Minus', 'farther']], says: 'Zoom the map of a trip' },
  { keys: [['T', 'KeyT', 'later']], says: 'An hour later' },
  { keys: [['N', 'KeyN', 'season']], says: 'The next season' },
  { keys: [['I', 'KeyI', 'who']], says: 'Who is that?' },
  { keys: [['R', 'KeyR', 'report']], says: 'Report what you see' },
  { keys: [['V', 'KeyV', 'pictures']], says: 'The novels’ pictures' },
  { keys: [['L', 'KeyL', 'sound']], says: 'Sound on or off' },
  { keys: [['Enter', 'Enter', 'full']], says: 'Full screen' },
  { keys: [['F3', 'F3', 'debug']], says: 'Debug screen' },
  { keys: [['H', 'KeyH', 'keys']], says: 'Hide these keys' },
  { keys: [['Esc', 'Escape', 'menu']], says: 'Menu, and free the mouse' },
  { keys: [['G', 'KeyG', 'ground']], says: 'Map of the engine’s ground', debug: true },
  { keys: [['P', 'KeyP', 'painter']], says: 'Swap the painter', debug: true },
  { keys: [['C', 'KeyC', 'compare']], says: 'Compare the painters', debug: true },
  { keys: [['K', 'KeyK', 'keep']], says: 'Keep this spot', bar: true },
  { keys: [['O', 'KeyO', 'over']], says: 'Show the picture', bar: true },
];

/** Second keys for the same thing, for hands that look for them there. */
const ALSO: [code: string, does: Held | Pressed][] = [['ShiftRight', 'run'], ['Backquote', 'debug'], ['NumpadEnter', 'full'], ['NumpadAdd', 'closer'], ['NumpadSubtract', 'farther']];

/** What a key does, by its code. */
export const KEYS = new Map<string, { does: Held | Pressed; debug: boolean }>([
  ...LINES.flatMap((l) => l.keys.map(([, code, does]) => [code, { does, debug: !!l.debug }] as const)),
  ...ALSO.map(([code, does]) => [code, { does, debug: false }] as const),
]);
