<script lang="ts">
  // The duck drawn large and standing still, for the onboarding: it paddles
  // its feet and bobs, or hops and flaps when it's celebrating. Its shadow
  // stays on the ground.
  import { onMount } from 'svelte';
  import { duck, H, W } from '../lib/duck';
  import Sprite from './Sprite.svelte';

  let {
    scale = 6,
    celebrating = false,
    label,
  }: {
    /** Screen px per sprite pixel. */
    scale?: number;
    /** Hops, flaps its wings and looks proud. */
    celebrating?: boolean;
    label: string;
  } = $props();

  let frame = $state(0);
  const up = $derived(frame % 2 === 1);

  onMount(() => {
    const timer = setInterval(() => frame++, celebrating ? 400 : 600);
    return () => clearInterval(timer);
  });
</script>

<div class="wrap" style:--px="{scale}px">
  <div class="duck" style:width="{W * scale}px" style:height="{H * scale}px" class:up role="img" aria-label={label}>
    <Sprite sheet={duck} frame={!celebrating && up ? 'legs-1' : 'legs-0'} {scale} />
    <Sprite sheet={duck} frame={celebrating && up ? 'body-wingless' : 'body'} {scale} />
    {#if celebrating && up}
      <Sprite sheet={duck} frame="wing-up" {scale} />
    {/if}
    <Sprite sheet={duck} frame={celebrating ? 'face-proud' : 'face-happy'} {scale} />
  </div>
  <div class="shadow" style:width="{16 * scale}px"></div>
</div>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .duck {
    position: relative;
  }
  /* Every other beat it bobs up one sprite pixel. */
  .duck.up {
    transform: translateY(calc(-1 * var(--px)));
  }
  .shadow {
    height: var(--px);
    margin-top: 2px;
    background: rgba(58, 42, 34, 0.16);
  }
</style>
