// The duck's little brain: picks random actions (walk, sit, plop down, quack,
// flap, look around...) weighted by its mood, and walks the widget along the
// taskbar. Picked up, it panics; let go, it flutters back down to the
// taskbar. Pure timing and state; rendering lives in Mascot.svelte.
import type { Mood, Placed } from './api';

export type Action = 'idle' | 'walk' | 'sit' | 'flop' | 'hop' | 'flap' | 'sleep' | 'scared' | 'fall';
export type Facing = 'left' | 'right';

export interface Pose {
  action: Action;
  facing: Facing;
  /** Animation frame counter (leg swap while walking, wing beats while flapping). */
  frame: number;
}

export interface WandererOptions {
  /** Moves the widget to `x` and resolves with the x actually applied (clamped). */
  move: (x: number) => Promise<number>;
  /** Moves the widget to `x`, `lift` px above the taskbar; resolves with where it ended up. */
  place: (x: number, lift: number) => Promise<Placed>;
  onPose: (pose: Pose) => void;
  mood: () => Mood;
  /** Walkable range for the widget's left edge, in logical px. */
  range: { min: number; max: number };
  x: number;
}

/** One sprite pixel at the 3x display scale: the duck moves in whole pixels. */
const STEP = 3;
/** Falling back to the taskbar: it speeds up to a slow flutter, in px/s and px/s². */
const FALL_SPEED = 220;
const FALL_ACCEL = 360;

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

type Choice = Exclude<Action, 'sleep'> | 'look';
const WEIGHTS: Record<Exclude<Mood, 'sleeping'>, Partial<Record<Choice, number>>> = {
  happy: { walk: 4, idle: 3, look: 2, sit: 2, flop: 1, hop: 1, flap: 1 },
  proud: { walk: 3, flap: 3, hop: 2, idle: 2, look: 1, sit: 1 },
  alert: { walk: 5, look: 2, idle: 2, hop: 1, flap: 1 },
  worried: { walk: 5, look: 3, idle: 2, sit: 1 },
  desperate: { walk: 6, hop: 2, flap: 2, look: 1 },
};

const rand = (min: number, max: number) => min + Math.random() * (max - min);

function pick(mood: Exclude<Mood, 'sleeping'>): Choice {
  const entries = Object.entries(WEIGHTS[mood]) as [Choice, number][];
  let roll = Math.random() * entries.reduce((sum, [, w]) => sum + w, 0);
  for (const [choice, weight] of entries) {
    roll -= weight;
    if (roll < 0) return choice;
  }
  return 'idle';
}

export function createWanderer(o: WandererOptions) {
  let x = o.x;
  let range = o.range;
  let pose: Pose = { action: 'idle', facing: 'left', frame: 0 };
  let running = false;
  let paused = false;
  let poked = false;
  /** Picked up by the pointer. */
  let held = false;
  /** Let go in the air: how high it is, until it has fallen back down. */
  let falling: number | null = null;

  const set = (p: Partial<Pose>) => {
    pose = { ...pose, ...p };
    o.onPose(pose);
  };

  /** Waits `ms`; returns false early if the duck is paused, poked, picked up or stopped. */
  async function nap(ms: number): Promise<boolean> {
    const end = Date.now() + ms;
    while (Date.now() < end) {
      if (!running || paused || poked || held || falling !== null) return false;
      await new Promise((r) => setTimeout(r, Math.min(100, end - Date.now())));
    }
    return true;
  }

  async function walk(fast: boolean) {
    const span = range.max - range.min;
    if (span < STEP * 8) return;
    let target = x;
    while (Math.abs(target - x) < Math.min(60, span / 2)) target = rand(range.min, range.max);
    const dir = target < x ? -1 : 1;
    set({ action: 'walk', facing: dir < 0 ? 'left' : 'right' });
    while (Math.abs(target - x) >= STEP) {
      if (!(await nap(fast ? 50 : 100))) break;
      const before = x;
      x = await o.move(x + dir * STEP);
      set({ frame: pose.frame + 1 });
      // Rust clamped the step to the screen edge: nowhere further to go.
      if (x === before) break;
    }
  }

  /**
   * Flutters down from `lift` px to the taskbar, speeding up to a gentle
   * glide, then lands with a plop. Stops if it's picked up again.
   */
  async function fall(lift: number) {
    let speed = 0;
    let last = performance.now();
    let flapped = last;
    set({ action: 'fall', frame: 0 });
    while (lift > 0) {
      await sleep(16);
      if (!running || held) return;
      const t = performance.now();
      const dt = Math.min(0.05, (t - last) / 1000);
      last = t;
      speed = Math.min(FALL_SPEED, speed + FALL_ACCEL * dt);
      lift = Math.max(0, lift - speed * dt);
      // Whole sprite pixels, like the walk; the last step lands on 0.
      const placed = await o.place(x, Math.round(lift / STEP) * STEP);
      x = placed.x;
      if (t - flapped > 130) {
        flapped = t;
        set({ frame: pose.frame + 1 });
      }
    }
    // Lands, and catches its breath.
    set({ action: 'flop' });
    await sleep(900);
  }

  async function perform(choice: Choice) {
    switch (choice) {
      case 'walk':
        return walk(o.mood() === 'desperate');
      case 'look':
        set({ action: 'idle', facing: pose.facing === 'left' ? 'right' : 'left' });
        return nap(rand(1000, 2500));
      case 'sit':
        set({ action: 'sit' });
        return nap(rand(3000, 8000));
      case 'flop':
        set({ action: 'flop' });
        return nap(rand(2500, 6000));
      case 'hop':
        // A plain wait: the quack also plays while paused (a click on a hovered duck).
        set({ action: 'hop' });
        return new Promise((r) => setTimeout(r, 700));
      case 'flap':
        for (let i = 0; i < 8; i++) {
          set({ action: 'flap', frame: pose.frame + 1 });
          if (!(await nap(140))) return;
        }
        return;
      case 'idle':
        set({ action: 'idle' });
        return nap(rand(1500, 4000));
    }
  }

  async function loop() {
    while (running) {
      const mood = o.mood();
      if (held) {
        // Dangling from the pointer: legs kicking, wings flapping.
        set({ action: 'scared', frame: pose.frame + 1 });
        await sleep(90);
      } else if (falling !== null) {
        const from = falling;
        falling = null;
        await fall(from);
      } else if (poked) {
        poked = false;
        await perform('hop');
      } else if (paused) {
        // Pointed at (or busy with the task panel): sit down and listen.
        set({ action: mood === 'sleeping' ? 'sleep' : 'sit' });
        await new Promise((r) => setTimeout(r, 150));
      } else if (mood === 'sleeping') {
        set({ action: 'sleep' });
        await nap(4000);
      } else {
        await perform(pick(mood));
      }
    }
  }

  return {
    start() {
      if (running) return;
      running = true;
      loop();
    },
    stop() {
      running = false;
    },
    /** Sits the duck down (while hovered or while the task panel is open). */
    setPaused(value: boolean) {
      paused = value;
    },
    /** A click on the duck: it quacks and hops. */
    poke() {
      poked = true;
    },
    setRange(value: { min: number; max: number }) {
      range = value;
    },
    /** Picked up: it stops what it's doing and panics until it's dropped. */
    grab() {
      held = true;
      falling = null;
    },
    /** Let go at `at`: it falls back to the taskbar from there, and walks on from its new spot. */
    drop(at: Placed) {
      held = false;
      x = at.x;
      falling = at.lift > 0 ? at.lift : null;
    },
  };
}

export type Wanderer = ReturnType<typeof createWanderer>;
