// An icon before every door that is near: the same one either way, with an X over it where one can't go in. The engine
// says which doors are in sight (`doorways`). The two pictures are src/assets/door-open.png and door-shut.png.

/** So many at once don't hide the street. */
const MOST = 4;
/** An icon is there from fourteen metres on, as the engine has it, and all of it from ten. */
const [FAR, CLEAR] = [14, 10];
/** Whoever is this near could open it, in metres, or is about to. */
const NEAR = 4;

export class Doorways {
  private icons: HTMLElement[] = [];
  private layer: HTMLElement;

  constructor(layer: HTMLElement) {
    this.layer = layer;
  }

  /** Puts the icons where the engine says that the doors are: once a picture. */
  show(doorways: string): void {
    const seen = doorways ? doorways.split('\n').slice(0, MOST) : [];
    while (this.icons.length > seen.length) this.icons.pop()!.remove();
    seen.forEach((line, n) => {
      const [x, y, far, goes] = line.split('\t').map(Number);
      const icon = this.icons[n] ?? this.icon();
      icon.style.left = `${(x * 100).toFixed(2)}%`;
      icon.style.top = `${(y * 100).toFixed(2)}%`;
      icon.style.opacity = Math.max(0, Math.min(1, (FAR - far) / (FAR - CLEAR))).toFixed(2);
      icon.toggleAttribute('data-goes', goes === 1);
      icon.toggleAttribute('data-near', far < NEAR);
    });
  }

  private icon(): HTMLElement {
    const icon = document.createElement('i');
    this.icons.push(icon);
    this.layer.append(icon);
    return icon;
  }
}
