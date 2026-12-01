// Pixel-art duck sprites. Each layer is a grid of palette keys, merged into
// horizontal runs so the SVG stays small. Only Mascot.svelte uses this.
import type { Mood } from './api';

export const W = 22;
export const H = 23;

export const PALETTE: Record<string, string> = {
  o: '#3a2a22', // outline
  y: '#ffd23f', // body
  l: '#fff3a3', // highlight
  s: '#f0a93b', // shade / wing
  b: '#ff8a1f', // beak / feet
  d: '#c8590a', // beak shade
  e: '#2b1d16', // eyes, brows
  w: '#ffffff',
  p: '#ff8fa3', // blush
  t: '#6cc5ff', // tears / sweat
  m: '#7a2e2e', // open mouth
  k: '#fff7c2', // sparkle
  z: '#b9bdff', // sleep z's: mid-tone, readable on light and dark desktops
};

export interface Run {
  x: number;
  y: number;
  w: number;
  fill: string;
}

type Grid = (string | null)[][];

const blank = (): Grid => Array.from({ length: H }, () => Array<string | null>(W).fill(null));

/** Paints `rows` at (x, y); `.` leaves the pixel untouched. */
function stamp(g: Grid, x: number, y: number, rows: string[]): Grid {
  rows.forEach((row, dy) =>
    [...row].forEach((ch, dx) => {
      if (ch !== '.' && g[y + dy] && x + dx < W) g[y + dy][x + dx] = ch;
    }),
  );
  return g;
}

/** Stamps `rows` on the left and its mirror image on the right half. */
function pair(g: Grid, x: number, y: number, rows: string[]): Grid {
  stamp(g, x, y, rows);
  const width = Math.max(...rows.map((r) => r.length));
  return stamp(g, W - x - width, y, rows.map((r) => [...r.padEnd(width, '.')].reverse().join('')));
}

function runs(g: Grid): Run[] {
  const out: Run[] = [];
  g.forEach((row, y) => {
    let x = 0;
    while (x < W) {
      const key = row[x];
      if (!key) {
        x++;
        continue;
      }
      let w = 1;
      while (x + w < W && row[x + w] === key) w++;
      out.push({ x, y, w, fill: PALETTE[key] });
      x += w;
    }
  });
  return out;
}

/** Round body with outline, shading, wings, a tuft and feet. */
function body(): Grid {
  const g = blank();
  const cx = 11, cy = 11.6, rx = 9.6, ry = 8.9;
  const d = (x: number, y: number) => ((x + 0.5 - cx) / rx) ** 2 + ((y + 0.5 - cy) / ry) ** 2;
  const inside = (x: number, y: number) => x >= 0 && y >= 0 && x < W && y < H && d(x, y) <= 1;

  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      if (inside(x, y)) {
        const dist = d(x, y);
        const lower = y + 0.5 > cy + 2;
        g[y][x] = dist > 0.68 && lower ? 's' : 'y';
        if (dist > 0.45 && dist < 0.8 && x + 0.5 < cx - 3 && y + 0.5 < cy - 3) g[y][x] = 'l';
      } else if (inside(x - 1, y) || inside(x + 1, y) || inside(x, y - 1) || inside(x, y + 1)) {
        g[y][x] = 'o';
      }
    }
  }
  stamp(g, 9, 0, ['..oo', '.oyo', 'oyo.']); // tuft
  pair(g, 2, 13, ['.s', 's.', 's.']); // wings
  pair(g, 6, 20, ['obbbo', 'ooooo']); // feet
  return g;
}

const eyes = {
  dot: ['ew', 'ee', 'ee'],
  closedHappy: ['.e.', 'e.e'],
  wide: ['.o.', 'owo', 'oeo', '.o.'],
  shut: ['eee'],
};

function face(mood: Mood): Grid {
  const g = blank();
  switch (mood) {
    case 'happy':
      pair(g, 6, 9, eyes.dot);
      pair(g, 3, 12, ['pp']);
      break;
    case 'proud':
      pair(g, 5, 9, eyes.closedHappy);
      pair(g, 3, 12, ['pp']);
      stamp(g, 18, 1, ['.k.', 'kwk', '.k.']);
      break;
    case 'alert':
      pair(g, 5, 8, eyes.wide);
      stamp(g, 19, 3, ['.t', 'tt', 'tt']);
      break;
    case 'worried':
      pair(g, 5, 6, ['..e', 'ee.']);
      pair(g, 6, 9, eyes.dot);
      stamp(g, 19, 4, ['.t', 'tt', 'tt']);
      break;
    case 'desperate':
      pair(g, 4, 6, ['...e', 'eee.']);
      pair(g, 5, 8, eyes.wide);
      pair(g, 6, 12, ['t', 't', '.', 't']);
      break;
    case 'sleeping':
      pair(g, 5, 10, eyes.shut);
      break;
  }
  return g;
}

const beak = {
  closed: ['obbbbo', 'oddddo', '.oooo.'],
  open: ['obbbbo', 'ommmmo', 'obbbbo', '.oooo.'],
};

const z = ['zzzz', '..z.', '.z..', 'zzzz'];

export const sprite = {
  body: runs(body()),
  face: Object.fromEntries(
    (['happy', 'proud', 'alert', 'worried', 'desperate', 'sleeping'] as Mood[]).map((m) => [m, runs(face(m))]),
  ) as Record<Mood, Run[]>,
  beakClosed: runs(stamp(blank(), 8, 12, beak.closed)),
  beakOpen: runs(stamp(blank(), 8, 12, beak.open)),
  z: runs(stamp(blank(), 0, 0, z)),
};

/** Moods whose resting beak is open. */
export const openBeak: Mood[] = ['proud', 'desperate'];
