// The map in the corner, and the same map whole in the dialog. It is the Atlas's own picture of the town, or the engine's
// ground from above for a village that has none, and for comparing the two.
import type { Wanderer } from './engine';

/** How many units of the picture the corner shows from side to side (the whole picture is 640 wide). */
const ACROSS = 170;

export class Minimap {
  private wanderer: Wanderer;
  private picture?: ImageBitmap;
  private ground?: { image: HTMLCanvasElement; wide: number; high: number };
  /** Show the engine's ground even when the Atlas has a picture. */
  raised = false;

  constructor(wanderer: Wanderer) {
    this.wanderer = wanderer;
  }

  open(picture: ImageBitmap | undefined): void {
    this.picture?.close();
    this.picture = picture;
    this.ground = undefined;
  }

  /** The engine's own map, painted once for each town, when it is first asked for. */
  private fromAbove(): { image: HTMLCanvasElement; wide: number; high: number } {
    if (this.ground) return this.ground;
    const bytes = this.wanderer.ground_map();
    const head = new DataView(bytes.buffer, bytes.byteOffset, 8);
    const [wide, high] = [head.getUint32(0, true), head.getUint32(4, true)];
    const image = document.createElement('canvas');
    [image.width, image.height] = [wide, high];
    image.getContext('2d')!.putImageData(new ImageData(new Uint8ClampedArray(bytes.slice(8)), wide, high), 0, 0);
    return (this.ground = { image, wide, high });
  }

  /** Paints the map around the walker, or all of it, with an arrow for the walker. */
  paint(canvas: HTMLCanvasElement, whole = false): void {
    const ctx = canvas.getContext('2d')!;
    const own = !this.picture || this.raised;
    const spot = own ? this.wanderer.on_ground_map() : this.wanderer.on_picture();
    if (spot.length < 3) return;
    const [x, y, yaw] = spot;
    const { image, wide, high } = own ? this.fromAbove() : { image: this.picture!, wide: 640, high: 400 };
    // The engine's map has cells of its own size, so its corner shows a share of it instead.
    const across = whole ? Math.max(wide, (high * canvas.width) / canvas.height) : own ? Math.min(wide, Math.max(120, wide / 3)) : ACROSS;
    const scale = canvas.width / across;
    const [left, top] = whole
      ? [(wide - across) / 2, (high - canvas.height / scale) / 2]
      : [x - across / 2, y - canvas.height / scale / 2];
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.fillStyle = '#07090a';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(image, -left * scale, -top * scale, wide * scale, high * scale);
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
