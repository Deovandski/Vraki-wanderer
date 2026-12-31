// How the picture shares the screen with what stands around it. On a phone that is held upright the buttons and two touch
// pads get a strip of their own under the picture, and the picture grows until they begin (Deovandski's answer to
// https://github.com/Deovandski/Vraki-wanderer/issues/115, 2026-12-31). Everywhere else they stand on the picture.

/** What the row of buttons and the pads take, in CSS pixels. The styles go by it too, as --below. */
export const BELOW = 210;
/** What the lines of the debug screen take over the picture. */
export const LINES_ABOVE = 92;
/** How wide the picture is for its height, at least and at most. Upright it may be narrower, to grow as tall as it can. */
const NARROWEST = 0.8;
const NARROWEST_UPRIGHT = 0.5;
const WIDEST = 2.6;

export interface Arranged {
  /** From the top of the stage to the picture. */
  above: number;
  /** How high the picture is. */
  high: number;
  /** Its width for its height. */
  shape: number;
  /** Whether the debug screen has a strip of its own over the picture. */
  strip: boolean;
}

export function arrange(width: number, height: number, upright: boolean, debug: boolean): Arranged {
  const room = Math.max(1, upright ? height - BELOW : height);
  // On a short screen the picture would get too low for its width: there the lines stay on it.
  const strip = upright && debug && room - LINES_ABOVE >= width;
  const most = strip ? room - LINES_ABOVE : room;
  const shape = Math.max(upright ? NARROWEST_UPRIGHT : NARROWEST, Math.min(WIDEST, width / most));
  const high = Math.min(most, width / shape);
  return { above: upright ? room - high : 0, high, shape, strip };
}
