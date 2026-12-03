// The duck's sprite sheet. The art is assets/sprites/duck.png; duck.json names
// each frame (Aseprite "Hash" JSON). Every frame is a full-size layer of the
// same 24x21 canvas, side view, facing left (Mascot.svelte mirrors it to face
// right), so layers stack by drawing them at the same spot. Mascot.svelte and BigDuck.svelte use this.
import image from '../assets/sprites/duck.png';
import data from '../assets/sprites/duck.json';
import { spriteSheet } from './sprite';

export const duck = spriteSheet(image, data);
export type DuckFrame = keyof typeof data.frames;

/** The duck's canvas, in sprite pixels. */
export const W = data.frames.body.sourceSize.w;
export const H = data.frames.body.sourceSize.h;
