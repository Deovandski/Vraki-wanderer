// The map in the corner, and the same map whole in the dialog. It is the Atlas's own picture of the town, or the engine's
// ground from above for a village that has none, and for comparing the two.
import type { Wanderer } from './engine';

/** How many units of the picture the corner shows from side to side (the whole picture is 640 wide). */
const ACROSS = 170;

/** How close to a dot counts as on it, in pixels of the screen. */
const NEAR = 20;

/** One of the town's own places: its spot on the Atlas's picture, and on the engine's own map. */
export interface Spot { id: string; name: string; kind: string; picture: [number, number]; ground: [number, number] }

export class Minimap {
  private wanderer: Wanderer;
  private picture?: ImageBitmap;
  private ground?: { image: HTMLCanvasElement; wide: number; high: number };
  /** Show the engine's ground even when the Atlas has a picture. */
  raised = false;
  /** The town's places, which the whole map has a dot for. */
  spots: Spot[] = [];
  private whole?: { left: number; top: number; scale: number; own: boolean };

  constructor(wanderer: Wanderer) {
    this.wanderer = wanderer;
  }

  open(picture: ImageBitmap | undefined): void {
    this.picture = picture;
    this.ground = undefined;
    this.spots = this.wanderer.spots().trimEnd().split('\n').filter(Boolean).map((line) => {
      const [id, name, kind, ...at] = line.split('\t');
      const [u, v, x, y] = at.map(Number);
      return { id, name, kind, picture: [u, v], ground: [x, y] };
    });
  }

  /** The place whose dot somebody points at on the whole map. */
  under(canvas: HTMLCanvasElement, e: MouseEvent): Spot | undefined {
    if (!this.whole) return undefined;
    const { left, top, scale, own } = this.whole;
    const box = canvas.getBoundingClientRect();
    const shown = box.width / canvas.width;
    const far = (s: Spot): number => {
      const [x, y] = own ? s.ground : s.picture;
      return Math.hypot((x - left) * scale * shown - (e.clientX - box.left), (y - top) * scale * shown - (e.clientY - box.top));
    };
    const [best] = [...this.spots].sort((a, b) => far(a) - far(b));
    return best && far(best) < NEAR ? best : undefined;
  }

  /** The land around somebody between two towns, who is always in its middle. */
  private land(): { image: HTMLCanvasElement; wide: number; high: number } {
    return this.image(this.wanderer.land_map());
  }

  /** What the engine tells of a map: its size, and then its colours. */
  private image(bytes: Uint8Array): { image: HTMLCanvasElement; wide: number; high: number } {
    const head = new DataView(bytes.buffer, bytes.byteOffset, 8);
    const [wide, high] = [head.getUint32(0, true), head.getUint32(4, true)];
    const image = document.createElement('canvas');
    [image.width, image.height] = [wide, high];
    image.getContext('2d')!.putImageData(new ImageData(new Uint8ClampedArray(bytes.slice(8)), wide, high), 0, 0);
    return { image, wide, high };
  }

  /** The engine's own map, painted once for each town, when it is first asked for. */
  private fromAbove(): { image: HTMLCanvasElement; wide: number; high: number } {
    return (this.ground ??= this.image(this.wanderer.ground_map()));
  }

  /** Paints the map around the walker, or all of it, with an arrow for the walker. */
  paint(canvas: HTMLCanvasElement, whole = false): void {
    const ctx = canvas.getContext('2d')!;
    // Before the mountain that a town lies in, the Atlas's picture of the town has nothing to show.
    const there = this.picture && !this.raised ? this.wanderer.on_picture() : [];
    const own = there.length < 3;
    const spot = own ? this.wanderer.on_ground_map() : there;
    if (spot.length < 3) return;
    const out = !whole && this.wanderer.outside();
    const map = out ? this.land() : own ? this.fromAbove() : { image: this.picture!, wide: 640, high: 400 };
    const { image, wide, high } = map;
    const [x, y] = out ? [wide / 2, high / 2] : spot;
    const yaw = spot[2];
    // The engine's map has cells of its own size, so its corner shows a share of it instead.
    const across = whole ? Math.max(wide, (high * canvas.width) / canvas.height) : out ? wide : own ? Math.min(wide, Math.max(120, wide / 3)) : ACROSS;
    const scale = canvas.width / across;
    const [left, top] = whole
      ? [(wide - across) / 2, (high - canvas.height / scale) / 2]
      : [x - across / 2, y - canvas.height / scale / 2];
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.fillStyle = '#07090a';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(image, -left * scale, -top * scale, wide * scale, high * scale);
    if (whole) {
      this.whole = { left, top, scale, own };
      for (const s of this.spots) {
        const [u, v] = own ? s.ground : s.picture;
        const [a, b] = [(u - left) * scale, (v - top) * scale];
        ctx.fillStyle = '#07090a';
        ctx.fillRect(a - 7, b - 7, 14, 14);
        ctx.fillStyle = '#ffffff';
        ctx.fillRect(a - 5, b - 5, 10, 10);
      }
    }
    const size = canvas.width / (whole ? 60 : 22);
    ctx.translate((x - left) * scale, (y - top) * scale);
    ctx.rotate(yaw);
    ctx.beginPath();
    ctx.moveTo(0, -size * 1.3);
    ctx.lineTo(size, size);
    ctx.lineTo(0, size * 0.45);
    ctx.lineTo(-size, size);
    ctx.closePath();
    ctx.lineWidth = Math.max(2, size / 3);
    ctx.strokeStyle = '#07090a';
    ctx.fillStyle = '#ffd23f';
    ctx.stroke();
    ctx.fill();
  }
}
