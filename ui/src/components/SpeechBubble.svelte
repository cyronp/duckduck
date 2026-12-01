<script lang="ts">
  import type { Mood, Stats } from '../lib/api';

  let { text, mood, stats }: { text: string; mood: Mood; stats?: Stats } = $props();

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
  {#key text}
    <p class="pop">{text}</p>
  {/key}
  <footer>
    <span class="tag {mood}">{labels[mood]}</span>
    {#if stats}
      <span class="counts">{stats.overdue} late · {stats.pending} to do</span>
    {/if}
  </footer>
</div>

<style>
  .bubble {
    position: relative;
    flex: 1;
    min-width: 0;
    margin: 0 3px 34px 6px;
    padding: 8px 10px 7px;
  }
  .tail {
    position: absolute;
    left: -15px;
    bottom: 6px;
    width: 15px;
    height: 15px;
  }
  p {
    margin: 0 0 7px;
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
  .counts {
    color: var(--muted);
  }
</style>
