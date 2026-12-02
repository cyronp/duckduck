// Picking the duck up: pointer events on the duck move its whole window.
// Positions are in logical px, like the window's: `screenX`/`screenY` are CSS
// px of the screen, which is the same unit at the page's 100% zoom.
import type { Placed } from './api';

export interface DragOptions {
  /** Where the widget is now. */
  position: () => Placed;
  /** Moves the widget; resolves with where it ended up. */
  place: (x: number, lift: number) => Promise<Placed>;
  /** The pointer moved far enough: it's a drag, not a click. */
  onGrab: () => void;
  /** Let go; `at` is where the widget is. */
  onDrop: (at: Placed) => void;
}

/** How far (px) the pointer moves before a press becomes a drag. */
const THRESHOLD = 4;

export function createDrag(o: DragOptions) {
  let start: { screenX: number; screenY: number; at: Placed } | null = null;
  let dragging = false;
  /** A drag just ended: the click that follows the pointerup isn't a poke. */
  let swallowClick = false;
  let placed: Placed = o.position();

  // Sends only the latest position, one call at a time, so moves never queue up.
  let wanted: Placed | null = null;
  let sending: Promise<void> | null = null;
  function send() {
    if (sending || !wanted) return;
    const next = wanted;
    wanted = null;
    sending = o
      .place(next.x, next.lift)
      .then((p) => void (placed = p))
      .catch(console.error)
      .finally(() => {
        sending = null;
        send();
      });
  }
  async function settled(): Promise<Placed> {
    while (sending) await sending;
    return placed;
  }

  return {
    pointerdown(event: PointerEvent) {
      if (event.button !== 0) return;
      start = { screenX: event.screenX, screenY: event.screenY, at: o.position() };
      placed = start.at;
    },
    pointermove(event: PointerEvent) {
      if (!start) return;
      const dx = event.screenX - start.screenX;
      const dy = event.screenY - start.screenY;
      if (!dragging) {
        if (Math.hypot(dx, dy) < THRESHOLD) return;
        dragging = true;
        // Captured only now: capturing on press would send a plain click to
        // the wrapper instead of the duck's button, and it wouldn't quack.
        (event.currentTarget as Element).setPointerCapture(event.pointerId);
        o.onGrab();
      }
      // Up on the screen is more lift.
      wanted = { x: start.at.x + dx, lift: start.at.lift - dy };
      send();
    },
    async pointerup() {
      start = null;
      if (!dragging) return;
      dragging = false;
      swallowClick = true;
      setTimeout(() => (swallowClick = false));
      o.onDrop(await settled());
    },
    /** Whether the click being handled ended a drag (so it isn't a poke). */
    wasDrag: () => swallowClick,
  };
}

export type Drag = ReturnType<typeof createDrag>;
