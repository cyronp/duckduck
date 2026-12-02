<!--
  The mascot: a side-view pixel duck, drawn from the sprite sheet in
  assets/sprites (see lib/duck.ts) as stacked layers. A Rive animation can
  replace it later behind the same interface: `mood` and `speaking`, plus
  `action`/`facing`/`frame` from lib/wander.ts. The panic poses (picked up,
  falling) are made from the same layers: no extra art.
-->
<script lang="ts">
  import type { Mood } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import type { Action, Facing } from '../lib/wander';
  import { H, W, duck } from '../lib/duck';
  import Sprite from './Sprite.svelte';

  /** Screen px per sprite pixel. lib/wander.ts steps the duck by the same amount. */
  const SCALE = 3;

  let {
    mood,
    speaking = false,
    action = 'idle',
    facing = 'left',
    frame = 0,
    onPoke,
  }: {
    mood: Mood;
    speaking?: boolean;
    action?: Action;
    facing?: Facing;
    frame?: number;
    onPoke?: () => void;
  } = $props();

  const grounded = $derived(action === 'sit' || action === 'flop' || action === 'sleep');
  const eyesShut = $derived(action === 'flop' || action === 'sleep');
  // Picked up ('scared') or fluttering back down ('fall'): panic face, wings
  // beating, legs pedalling in the air.
  const panicking = $derived(action === 'scared' || action === 'fall');
  const flapping = $derived(action === 'flap' || panicking);
  const wingUp = $derived(flapping && frame % 2 === 0);
  // Sitting lowers the body onto the ground; walking bobs it every other step.
  const bodyOffset = $derived(grounded ? 3 : action === 'walk' ? frame % 2 : 0);
  const legs = $derived((action === 'walk' || panicking) && frame % 2 === 1 ? 'legs-1' : 'legs-0');
  // Held up, it kicks: the legs jerk a pixel back and forth with each swap.
  const kick = $derived(action === 'scared' ? (frame % 2 === 1 ? 1 : -1) : 0);
  const face = $derived(panicking ? 'desperate' : mood);
</script>

<button class="poke" onclick={onPoke} aria-label={t('duck.poke')}>
  <!-- A (W+2) x (H+4) box: room for the z's above the head and the shake. -->
  <div
    class="duck {action} {mood}"
    style:--px="{SCALE}px"
    style:--w={W}
    style:--h={H}
    role="img"
    aria-label={panicking ? t('duck.panicking') : t('duck.looking', { mood: t(`mood.${mood}`) })}
  >
    <div class="stage" class:flip={facing === 'right'}>
      <div class="layer hopper">
        {#if !grounded}
          <div class="layer" style:--dx={kick}>
            <Sprite sheet={duck} frame={legs} scale={SCALE} />
          </div>
        {/if}
        <div class="layer" class:plop={action === 'flop'} style:--dy={bodyOffset}>
          <Sprite sheet={duck} frame={flapping ? 'body-wingless' : 'body'} scale={SCALE} />
          <Sprite sheet={duck} frame="face-{face}" scale={SCALE} />
          {#if eyesShut}
            <Sprite sheet={duck} frame="eye-shut" scale={SCALE} />
          {:else if face !== 'proud' && !panicking}
            <div class="layer blink"><Sprite sheet={duck} frame="eye-shut" scale={SCALE} /></div>
          {/if}
          {#if flapping}
            <div class="layer" style:--dy={wingUp ? 0 : 5}>
              <Sprite sheet={duck} frame="wing-up" scale={SCALE} />
            </div>
          {/if}
          {#if action === 'hop' || action === 'scared'}
            <Sprite sheet={duck} frame="beak-open" scale={SCALE} />
          {:else if speaking}
            <div class="layer talk"><Sprite sheet={duck} frame="beak-open" scale={SCALE} /></div>
          {/if}
        </div>
      </div>
      {#if action === 'sleep'}
        {#each [0, 1] as i}
          <div class="layer z" style:--i={i}>
            <Sprite sheet={duck} frame="z" scale={SCALE} x={16 + i * 3} y={-1 - i * 4} />
          </div>
        {/each}
      {/if}
    </div>
  </div>
</button>

<style>
  .poke {
    display: block;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .duck {
    position: relative;
    width: calc((var(--w) + 2) * var(--px));
    height: calc((var(--h) + 4) * var(--px));
    animation: drop-in 0.5s steps(5) both;
  }
  .stage {
    position: absolute;
    left: var(--px);
    top: calc(4 * var(--px));
    width: calc(var(--w) * var(--px));
    height: calc(var(--h) * var(--px));
  }
  .flip {
    transform: scaleX(-1);
  }
  /* Groups of sprites that move together; each covers the whole canvas.
     --dx/--dy (sprite px, set inline) are reset here so nested layers don't inherit them. */
  .layer {
    --dx: 0;
    --dy: 0;
    position: absolute;
    inset: 0;
    transform: translate(calc(var(--dx) * var(--px)), calc(var(--dy) * var(--px)));
  }

  /* Pixel-style motion: whole-pixel jumps via steps(). var(--px) is one sprite pixel. */
  .hop .hopper {
    animation: hop 0.35s steps(2) 2;
  }
  .plop {
    animation: plop 0.3s steps(3);
  }
  .blink {
    opacity: 0;
    animation: blink 4.2s steps(1) infinite;
  }
  .desperate.idle .hopper {
    animation: shake 0.3s steps(1) infinite;
  }
  /* Picked up: it trembles all over. */
  .scared .hopper {
    animation: shake 0.16s steps(1) infinite;
  }
  .talk {
    animation: talk 0.24s steps(1) infinite;
  }
  .z {
    opacity: 0;
    animation: float 2.4s steps(4) infinite;
    animation-delay: calc(var(--i) * 1.2s);
  }

  @keyframes drop-in {
    0% { transform: translateY(-90px); }
    80% { transform: translateY(0); }
    90% { transform: translateY(4px); }
    100% { transform: translateY(0); }
  }
  @keyframes hop {
    0%, 100% { transform: translateY(0); }
    50% { transform: translateY(calc(-3 * var(--px))); }
  }
  @keyframes plop {
    0% { transform: translateY(calc(-3 * var(--px))); }
    100% { transform: translateY(calc(3 * var(--px))); }
  }
  @keyframes blink {
    0% { opacity: 0; }
    95% { opacity: 1; }
  }
  @keyframes shake {
    0% { transform: translateX(calc(-1 * var(--px))); }
    50% { transform: translateX(var(--px)); }
  }
  @keyframes talk {
    0% { opacity: 1; }
    50% { opacity: 0; }
  }
  @keyframes float {
    0% { opacity: 0; transform: translateY(calc(2 * var(--px))); }
    25% { opacity: 1; }
    100% { opacity: 0; transform: translateY(calc(-3 * var(--px))); }
  }

  @media (prefers-reduced-motion: reduce) {
    .duck, .hopper, .plop, .talk, .z, .blink {
      animation: none !important;
    }
  }
</style>
