<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Mood } from '../lib/api';

  let {
    text,
    mood,
    tailOffset = 0,
    onClose,
    children,
  }: {
    text: string;
    mood: Mood;
    /** Horizontal offset of the tail from the bubble's centre, in px (points at the duck's head). */
    tailOffset?: number;
    onClose: () => void;
    children?: Snippet;
  } = $props();

  const labels: Record<Mood, string> = {
    happy: 'chill',
    proud: 'proud',
    alert: 'heads up',
    worried: 'worried',
    desperate: 'panic!',
    sleeping: 'zzz',
  };
</script>

<div class="bubble pixel-box" aria-live="polite">
  <button class="close" onclick={onClose} aria-label="Close the duck (it stays in the tray)" title="Close">x</button>
  {#key text}
    <p class="pop">{text}</p>
  {/key}
  <footer>
    <span class="tag {mood}">{labels[mood]}</span>
    {@render children?.()}
  </footer>
  <!-- Pixel tail pointing down at the duck's head. -->
  <svg
    class="tail"
    style="left: calc(50% + {tailOffset}px)"
    viewBox="0 0 6 3"
    shape-rendering="crispEdges"
    aria-hidden="true"
  >
    <path d="M0 0H6V1H5V2H4V3H2V2H1V1H0Z" fill="var(--ink)" />
    <path d="M1 0H5V1H4V2H2V1H1Z" fill="var(--paper)" />
  </svg>
</div>

<style>
  .bubble {
    position: relative;
    margin: 0 3px 14px;
    padding: 7px 10px 8px;
  }
  .tail {
    position: absolute;
    /* Top row sits over the bubble's 3px bottom border so the two merge. */
    bottom: -9px;
    width: 18px;
    height: 9px;
    transform: translateX(-50%);
    transition: left 0.15s steps(2);
  }
  .close {
    position: absolute;
    top: 2px;
    right: 2px;
    width: 18px;
    height: 18px;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    font-weight: 600;
    font-size: 13px;
    line-height: 1;
    color: var(--muted);
    cursor: pointer;
  }
  .close:hover {
    background: var(--ink);
    color: var(--paper);
  }
  p {
    margin: 0 14px 7px 0;
    font-size: 13.5px;
    line-height: 1.3;
    user-select: text;
    display: -webkit-box;
    -webkit-line-clamp: 4;
    line-clamp: 4;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    font-size: 12px;
  }
  .tag {
    padding: 1px 6px;
    text-transform: uppercase;
    font-weight: 600;
    letter-spacing: 0.5px;
    background: #ffd23f;
  }
  .tag.proud { background: #7fdc85; }
  .tag.alert { background: #ffa62b; }
  .tag.worried { background: #ff9a8a; }
  .tag.desperate { background: #ff4f5e; color: #fff; }
  .tag.sleeping { background: #aeb3ff; }
</style>
