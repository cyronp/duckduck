<!--
  The mascot: a pixel-art duck. All of its art lives here and in lib/duck.ts so
  a Rive animation can replace it later behind the same interface: `mood` and
  `speaking`.
-->
<script lang="ts">
  import type { Mood } from '../lib/api';
  import { H, W, openBeak, sprite } from '../lib/duck';

  let { mood, speaking = false }: { mood: Mood; speaking?: boolean } = $props();

  const restingOpen = $derived(openBeak.includes(mood));
</script>

<svg
  class="duck {mood}"
  viewBox="-2 -4 {W + 4} {H + 5}"
  shape-rendering="crispEdges"
  role="img"
  aria-label="Duck looking {mood}"
>
  <rect class="shadow" x="5" y={H - 0.5} width="12" height="1" />

  <g class="bob">
    {#each sprite.body as r}<rect x={r.x} y={r.y} width={r.w} height="1" fill={r.fill} />{/each}
    {#each sprite.face[mood] as r}<rect x={r.x} y={r.y} width={r.w} height="1" fill={r.fill} />{/each}

    <g class="beak-closed" class:hidden={restingOpen && !speaking} class:flap-a={speaking}>
      {#each sprite.beakClosed as r}<rect x={r.x} y={r.y} width={r.w} height="1" fill={r.fill} />{/each}
    </g>
    <g class="beak-open" class:hidden={!restingOpen && !speaking} class:flap-b={speaking}>
      {#each sprite.beakOpen as r}<rect x={r.x} y={r.y} width={r.w} height="1" fill={r.fill} />{/each}
    </g>
  </g>

  {#if mood === 'sleeping'}
    {#each [0, 1] as i}
      <g transform="translate({17 + i * 3} {-2 - i * 3})">
        <g class="z" style="--i: {i}">
          {#each sprite.z as r}<rect x={r.x} y={r.y} width={r.w} height="1" fill={r.fill} />{/each}
        </g>
      </g>
    {/each}
  {/if}
</svg>

<style>
  .duck {
    width: 156px;
    height: auto;
    flex-shrink: 0;
    overflow: visible;
    image-rendering: pixelated;
  }
  .shadow {
    fill: rgba(30, 20, 15, 0.25);
  }
  .hidden {
    display: none;
  }

  /* Pixel-style motion: whole-pixel jumps via steps(). In SVG, px = one sprite pixel. */
  .bob {
    animation: bob 1.2s steps(1) infinite;
  }
  .alert .bob {
    animation: hop 0.6s steps(1) infinite;
  }
  .worried .bob {
    animation: bob 0.8s steps(1) infinite;
  }
  .desperate .bob {
    animation: shake 0.3s steps(1) infinite;
  }
  .sleeping .bob {
    animation: bob 2.4s steps(1) infinite;
  }

  /* Talking: alternate the closed and open beak. */
  .flap-a {
    animation: flap 0.24s steps(1) infinite;
  }
  .flap-b {
    animation: flap 0.24s steps(1) infinite reverse;
  }

  .z {
    animation: float 2.4s steps(4) infinite;
    animation-delay: calc(var(--i) * 1.2s);
    opacity: 0;
  }

  @keyframes bob {
    0% { transform: translateY(0); }
    50% { transform: translateY(1px); }
  }
  @keyframes hop {
    0% { transform: translateY(0); }
    50% { transform: translateY(-2px); }
  }
  @keyframes shake {
    0% { transform: translateX(-1px); }
    50% { transform: translateX(1px); }
  }
  @keyframes flap {
    0% { opacity: 1; }
    50% { opacity: 0; }
  }
  @keyframes float {
    0% { opacity: 0; transform: translateY(2px); }
    25% { opacity: 1; }
    100% { opacity: 0; transform: translateY(-3px); }
  }

  @media (prefers-reduced-motion: reduce) {
    .bob, .z, .flap-a, .flap-b {
      animation: none;
    }
    .flap-b {
      display: none;
    }
  }
</style>
