<!--
  Draws one frame of a sprite sheet, scaled up with hard pixel edges. It is
  absolutely positioned at (x, y), in sprite pixels, inside its nearest
  positioned parent, so frames drawn at the same spot stack like layers.
-->
<script lang="ts" generics="Name extends string">
  import type { SpriteSheet } from '../lib/sprite';

  let {
    sheet,
    frame,
    scale = 1,
    x = 0,
    y = 0,
  }: {
    sheet: SpriteSheet<Name>;
    frame: Name;
    /** Screen px per sprite pixel. Keep it a whole number so pixels stay square. */
    scale?: number;
    x?: number;
    y?: number;
  } = $props();

  const f = $derived(sheet.frames[frame]);
  const px = (n: number) => `${n * scale}px`;
</script>

<div
  class="frame"
  style:left={px(x)}
  style:top={px(y)}
  style:width={px(f.sourceSize.w)}
  style:height={px(f.sourceSize.h)}
>
  <div
    class="pixels"
    style:left={px(f.spriteSourceSize.x)}
    style:top={px(f.spriteSourceSize.y)}
    style:width={px(f.frame.w)}
    style:height={px(f.frame.h)}
    style:background-image="url({sheet.image})"
    style:background-size="{px(sheet.size.w)} {px(sheet.size.h)}"
    style:background-position="{px(-f.frame.x)} {px(-f.frame.y)}"
  ></div>
</div>

<style>
  .frame,
  .pixels {
    position: absolute;
    pointer-events: none;
  }
  .pixels {
    background-repeat: no-repeat;
    image-rendering: pixelated;
  }
</style>
