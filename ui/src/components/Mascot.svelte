<!--
  The mascot: a side-view pixel duck. All of its art lives here and in
  lib/duck.ts. A Rive animation can replace it later behind the same interface:
  `mood` and `speaking`, plus `action`/`facing`/`frame` from lib/wander.ts.
-->
<script lang="ts">
  import type { Mood } from '../lib/api';
  import type { Action, Facing } from '../lib/wander';
  import { H, W, sprite, type Run } from '../lib/duck';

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
  const wingUp = $derived(action === 'flap' && frame % 2 === 0);
  // Sitting lowers the body onto the ground; walking bobs it every other step.
  const bodyOffset = $derived(grounded ? 3 : action === 'walk' ? frame % 2 : 0);
  const legs = $derived(action === 'walk' ? sprite.legs[frame % 2] : sprite.legs[0]);
</script>

{#snippet pixels(runs: Run[])}
  {#each runs as r}<rect x={r.x} y={r.y} width={r.w} height="1" fill={r.fill} />{/each}
{/snippet}

<button class="poke" onclick={onPoke} aria-label="Poke the duck">
  <svg
    class="duck {action} {mood}"
    viewBox="-1 -4 {W + 2} {H + 6}"
    shape-rendering="crispEdges"
    role="img"
    aria-label="Duck looking {mood}"
  >
    <!-- Dashed ground shadow. -->
    <g class="shadow">
      <rect x="3" y={H} width="2" height="1" />
      <rect x="6" y={H} width="12" height="1" />
      <rect x="19" y={H} width="2" height="1" />
    </g>

    <g transform={facing === 'right' ? `translate(${W} 0) scale(-1 1)` : undefined}>
      <g class="hopper">
        {#if !grounded}
          {@render pixels(legs)}
        {/if}
        <g class:plop={action === 'flop'} style="transform: translateY({bodyOffset}px)">
          {@render pixels(action === 'flap' ? sprite.bodyWingless : sprite.body)}
          {@render pixels(sprite.face[mood])}
          {#if eyesShut}
            {@render pixels(sprite.eyeShut)}
          {:else if mood !== 'proud'}
            <g class="blink">{@render pixels(sprite.eyeShut)}</g>
          {/if}
          {#if action === 'flap'}
            <g style="transform: translateY({wingUp ? 0 : 5}px)">{@render pixels(sprite.wingUp)}</g>
          {/if}
          {#if action === 'hop'}
            {@render pixels(sprite.beakOpen)}
          {:else if speaking}
            <g class="talk">{@render pixels(sprite.beakOpen)}</g>
          {/if}
        </g>
      </g>
      {#if action === 'sleep'}
        {#each [0, 1] as i}
          <g transform="translate({16 + i * 3} {-1 - i * 4})">
            <g class="z" style="--i: {i}">{@render pixels(sprite.z)}</g>
          </g>
        {/each}
      {/if}
    </g>
  </svg>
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
    display: block;
    width: 130px;
    height: auto;
    overflow: visible;
    animation: drop-in 0.5s steps(5) both;
  }
  .shadow {
    fill: rgba(30, 20, 15, 0.3);
  }

  /* Pixel-style motion: whole-pixel jumps via steps(). In SVG, px = one sprite pixel. */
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
  .talk {
    animation: talk 0.24s steps(1) infinite;
  }
  .z {
    opacity: 0;
    animation: float 2.4s steps(4) infinite;
    animation-delay: calc(var(--i) * 1.2s);
  }

  @keyframes drop-in {
    0% { transform: translateY(-120px); }
    80% { transform: translateY(0); }
    90% { transform: translateY(4px); }
    100% { transform: translateY(0); }
  }
  @keyframes hop {
    0%, 100% { transform: translateY(0); }
    50% { transform: translateY(-3px); }
  }
  @keyframes plop {
    0% { transform: translateY(-3px); }
    100% { transform: translateY(3px); }
  }
  @keyframes blink {
    0% { opacity: 0; }
    95% { opacity: 1; }
  }
  @keyframes shake {
    0% { transform: translateX(-1px); }
    50% { transform: translateX(1px); }
  }
  @keyframes talk {
    0% { opacity: 1; }
    50% { opacity: 0; }
  }
  @keyframes float {
    0% { opacity: 0; transform: translateY(2px); }
    25% { opacity: 1; }
    100% { opacity: 0; transform: translateY(-3px); }
  }

  @media (prefers-reduced-motion: reduce) {
    .duck, .hopper, .plop, .talk, .z, .blink {
      animation: none !important;
    }
  }
</style>
