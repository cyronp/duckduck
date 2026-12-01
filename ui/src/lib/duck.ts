// Pixel-art duck sprites, side view, facing left (the page mirrors them to face
// right). Each layer is a grid of palette keys merged into horizontal runs.
// Only Mascot.svelte uses this.
import type { Mood } from './api';

export const W = 24;
export const H = 21;

export const PALETTE: Record<string, string> = {
  o: '#3a2a22', // outline
  y: '#ffd23f', // body
  l: '#fff3a3', // highlight
  s: '#f0a93b', // wing
  S: '#c97f16', // wing edge
  b: '#ff8a1f', // beak
  B: '#c8590a', // lower beak
  f: '#ff7a1a', // legs and feet
  e: '#2b1d16', // eye, brows
  w: '#ffffff',
  p: '#ff8fa3', // blush
  t: '#6cc5ff', // tears, sweat
  m: '#7a2e2e', // open mouth
  k: '#fff7c2', // sparkle
  z: '#b9bdff', // sleep z's: mid-tone, readable on light and dark desktops
};

// Body, head and beak. Rows 18-20 (legs) are separate layers.
const BODY = [
  '........oooooo..........',
  '.......oyyyyyyo.........',
  '......oyllyyyyyo........',
  '......oylyyyyyyo........',
  '......oyyewyyyyo........',
  '..oooooyyeeyyyyo........',
  '.obbbbbbyyyyyyyo........',
  '.oBBBBBoyyyyyyyo.....oo.',
  '..oooooyyyyyyyyo...oyyo.',
  '......oyyyyyyyyooooyyyo.',
  '.....oyyyyyyyyyyyyyyyyo.',
  '....oyyyyyyySSSSSSSSyyo.',
  '....oylyyyySssssssssSyo.',
  '....oyyyyyySssssssssSyo.',
  '....oyyyyyySsssssssSyyo.',
  '.....oyyyyyySSSSSSssso..',
  '......ossssssssssssso...',
  '.......ooooooooooooo....',
];

const LEGS_A = [
  '..........f...f.........',
  '........fff.fff.........',
  '........ooo.ooo.........',
];
const LEGS_B = [
  '.........f.....f........',
  '.......fff...fff........',
  '.......ooo...ooo........',
];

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

const layer = (x: number, y: number, rows: string[]) => runs(stamp(blank(), x, y, rows));

/** The body with the folded wing painted over in body colour (for flapping). */
const wingless = BODY.map((row, y) => (y >= 11 && y <= 15 ? row.replace(/[sS]/g, 'y') : row));

// Covers the eye area with plain head colour before a different eye is drawn.
const CLEAR_EYE = ['yyy', 'yyy', 'yyy'];

const faces: Record<Mood, [number, number, string[]][]> = {
  happy: [[11, 6, ['pp']]],
  proud: [
    [8, 3, CLEAR_EYE],
    [8, 4, ['.e.', 'e.e']],
    [11, 6, ['pp']],
    [18, 0, ['.k.', 'kwk', '.k.']],
  ],
  alert: [
    [8, 3, CLEAR_EYE],
    [9, 3, ['ww', 'we', 'ee']],
    [17, 0, ['.t', 'tt', 'tt']],
  ],
  worried: [
    [8, 2, ['ee.', '..e']],
    [17, 1, ['.t', 'tt', 'tt']],
  ],
  desperate: [
    [8, 3, CLEAR_EYE],
    [8, 1, ['ee.', '..e']],
    [9, 3, ['ww', 'we', 'ee']],
    [10, 6, ['t', 't']],
  ],
  sleeping: [
    [8, 3, CLEAR_EYE],
    [8, 5, ['eee']],
  ],
};

export const sprite = {
  body: runs(stamp(blank(), 0, 0, BODY)),
  bodyWingless: runs(stamp(blank(), 0, 0, wingless)),
  legs: [runs(stamp(blank(), 0, 18, LEGS_A)), runs(stamp(blank(), 0, 18, LEGS_B))],
  face: Object.fromEntries(
    Object.entries(faces).map(([mood, stamps]) => {
      const g = blank();
      for (const [x, y, rows] of stamps) stamp(g, x, y, rows);
      return [mood, runs(g)];
    }),
  ) as Record<Mood, Run[]>,
  /** Closed eye, used when the duck plops down or dozes off. */
  eyeShut: runs(stamp(stamp(blank(), 8, 3, CLEAR_EYE), 8, 5, ['eee'])),
  beakOpen: layer(1, 7, ['ommmmmo', 'oBBBBB', '.ooooo']),
  /** Wing raised above the back, for the flap animation. */
  wingUp: layer(15, 3, ['...oo.', '..osso', '.ossso', 'osssso', 'oSssSo', 'oSSSSo']),
  z: layer(0, 0, ['zzzz', '..z.', '.z..', 'zzzz']),
};
