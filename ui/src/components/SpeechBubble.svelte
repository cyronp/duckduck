<script lang="ts">
  import { scale } from 'svelte/transition';

  let { text }: { text: string } = $props();
</script>

<div class="bubble" aria-live="polite">
  {#key text}
    <p in:scale={{ start: 0.9, duration: 220 }}>{text}</p>
  {/key}
</div>

<style>
  .bubble {
    position: relative;
    max-width: 100%;
    padding: 8px 14px;
    background: #fff;
    border-radius: 14px;
    box-shadow: 0 2px 8px rgba(58, 47, 42, 0.12);
  }
  /* Tail pointing up at the mascot. */
  .bubble::before {
    content: '';
    position: absolute;
    top: -7px;
    left: 50%;
    width: 14px;
    height: 14px;
    background: #fff;
    transform: translateX(-50%) rotate(45deg);
    border-radius: 3px;
  }
  p {
    position: relative;
    margin: 0;
    font-size: 13.5px;
    line-height: 1.35;
    text-align: center;
  }
</style>
