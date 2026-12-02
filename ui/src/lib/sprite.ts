// Sprite sheets: one PNG plus a JSON file of named frames, in Aseprite's
// "Hash" JSON export format (also what TexturePacker and most packers write).
// Rendered by components/Sprite.svelte.

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** One frame as Aseprite exports it. Trimmed frames keep their place in `sourceSize`. */
export interface SpriteFrame {
  /** Where the frame's pixels are in the sheet image. */
  frame: Rect;
  /** Where those pixels go inside the untrimmed frame. */
  spriteSourceSize: Rect;
  /** Size of the untrimmed frame: the box every layer of a sprite lines up in. */
  sourceSize: { w: number; h: number };
  duration?: number;
}

export interface SpriteSheet<Name extends string = string> {
  /** URL of the sheet image (a Vite asset import). */
  image: string;
  size: { w: number; h: number };
  frames: Record<Name, SpriteFrame>;
}

/**
 * Pairs a sheet image with its JSON. Importing the JSON directly lets
 * TypeScript infer the frame names, so a typo in a frame name fails `npm run check`.
 */
export function spriteSheet<Name extends string>(
  image: string,
  data: { frames: Record<Name, SpriteFrame>; meta: { size: { w: number; h: number } } },
): SpriteSheet<Name> {
  return { image, size: data.meta.size, frames: data.frames };
}
