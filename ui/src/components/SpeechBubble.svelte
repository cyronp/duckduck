<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Mood } from '../lib/api';

  let {
    text,
    mood,
    onClose,
    children,
  }: { text: string; mood: Mood; onClose: () => void; children?: Snippet } = $props();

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
  <!-- Pixel tail pointing at the duck. -->
  <svg class="tail" viewBox="0 0 5 5" shape-rendering="crispEdges" aria-hidden="true">
    <path d="M5 0H4V1H3V2H2V3H1V4H0V5H5Z" fill="var(--ink)" />
    <path d="M5 1H4V2H3V3H2V4H5Z" fill="var(--paper)" />
  </svg>
  <button class="close" onclick={onClose} aria-label="Close the duck (it stays in the tray)" title="Close">x</button>
  {#key text}
    <p class="pop">{text}</p>
  {/key}
  <footer>
    <span class="tag {mood}">{labels[mood]}</span>
    {@render children?.()}
  </footer>
</div>

<style>
  .bubble {
    position: relative;
    flex: 1;
    min-width: 0;
    margin: 0 3px 34px 6px;
    padding: 8px 10px 8px;
  }
  .tail {
    position: absolute;
    left: -15px;
    bottom: 6px;
    width: 15px;
    height: 15px;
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
    margin: 0 14px 8px 0;
    font-size: 14px;
    line-height: 1.3;
    user-select: text;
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
