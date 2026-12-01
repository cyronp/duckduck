<!--
  The mascot. All of its art lives in this file so a Rive animation can replace
  it later behind the same interface: `mood` and `speaking`.
-->
<script lang="ts">
  import type { Mood } from '../lib/api';

  let { mood, speaking = false }: { mood: Mood; speaking?: boolean } = $props();

  const colors: Record<Mood, string> = {
    happy: '#ffc94d',
    proud: '#6fd08c',
    alert: '#ffb347',
    worried: '#f4978e',
    desperate: '#e5484d',
    sleeping: '#a9acec',
  };
</script>

<svg class="mascot {mood}" viewBox="0 0 120 120" role="img" aria-label="Mascot looking {mood}">
  <ellipse class="shadow" cx="60" cy="112" rx="34" ry="5" />

  <g class="body">
    <path
      class="blob"
      fill={colors[mood]}
      d="M60 10C92 10 112 32 112 62C112 90 90 106 60 106C30 106 8 90 8 62C8 32 28 10 60 10Z"
    />

    <!-- Eyes and brows -->
    {#if mood === 'happy'}
      <ellipse class="ink" cx="43" cy="54" rx="4.5" ry="6.5" />
      <ellipse class="ink" cx="77" cy="54" rx="4.5" ry="6.5" />
      <circle class="shine" cx="44.5" cy="51.5" r="1.6" />
      <circle class="shine" cx="78.5" cy="51.5" r="1.6" />
    {:else if mood === 'proud'}
      <path class="line" d="M35 56Q43 45 51 56" />
      <path class="line" d="M69 56Q77 45 85 56" />
      <path class="sparkle" d="M97 22l2.5 6 6 2.5-6 2.5-2.5 6-2.5-6-6-2.5 6-2.5z" />
    {:else if mood === 'alert'}
      <circle class="white" cx="43" cy="53" r="9" />
      <circle class="white" cx="77" cy="53" r="9" />
      <circle class="ink" cx="43" cy="53" r="4.5" />
      <circle class="ink" cx="77" cy="53" r="4.5" />
    {:else if mood === 'worried'}
      <path class="line thin" d="M33 42L49 37" />
      <path class="line thin" d="M71 37L87 42" />
      <ellipse class="ink" cx="43" cy="55" rx="4" ry="5.5" />
      <ellipse class="ink" cx="77" cy="55" rx="4" ry="5.5" />
    {:else if mood === 'desperate'}
      <path class="line thin" d="M32 38L50 34" />
      <path class="line thin" d="M70 34L88 38" />
      <circle class="white" cx="43" cy="53" r="10" />
      <circle class="white" cx="77" cy="53" r="10" />
      <circle class="ink" cx="43" cy="54" r="3" />
      <circle class="ink" cx="77" cy="54" r="3" />
      <path class="tear" d="M30 64q-4 7 0 10q4-3 0-10z" />
      <path class="tear late" d="M90 64q-4 7 0 10q4-3 0-10z" />
    {:else}
      <path class="line" d="M35 54Q43 61 51 54" />
      <path class="line" d="M69 54Q77 61 85 54" />
      <text class="zzz" x="92" y="30">z</text>
      <text class="zzz late" x="100" y="20">z</text>
    {/if}

    {#if mood === 'happy' || mood === 'proud'}
      <circle class="blush" cx="31" cy="68" r="6" />
      <circle class="blush" cx="89" cy="68" r="6" />
    {/if}

    <!-- Mouth -->
    <g class="mouth" class:talking={speaking}>
      {#if mood === 'happy'}
        <path class="line" d="M48 73Q60 85 72 73" />
      {:else if mood === 'proud'}
        <path class="open" d="M45 71Q60 94 75 71Z" />
      {:else if mood === 'alert'}
        <rect class="white outline" x="46" y="71" width="28" height="12" rx="4" />
        <path class="line thinner" d="M53 71v12M60 71v12M67 71v12M46 77h28" />
      {:else if mood === 'worried'}
        <path class="line" d="M47 80Q53 73 60 79Q67 85 73 78" />
      {:else if mood === 'desperate'}
        <path class="open" d="M45 86Q60 64 75 86Z" />
      {:else}
        <path class="line" d="M55 77Q60 80 65 77" />
      {/if}
    </g>
  </g>
</svg>

<style>
  .mascot {
    width: 128px;
    height: 128px;
    flex-shrink: 0;
    overflow: visible;
  }
  .shadow {
    fill: rgba(58, 47, 42, 0.12);
  }
  .blob {
    stroke: #3a2f2a;
    stroke-width: 3;
    transition: fill 0.5s;
  }
  .ink {
    fill: #3a2f2a;
  }
  .white {
    fill: #fff;
  }
  .outline {
    stroke: #3a2f2a;
    stroke-width: 2.5;
  }
  .shine {
    fill: #fff;
  }
  .line {
    fill: none;
    stroke: #3a2f2a;
    stroke-width: 4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .line.thin {
    stroke-width: 3;
  }
  .line.thinner {
    stroke-width: 1.5;
  }
  .open {
    fill: #7a2e2e;
    stroke: #3a2f2a;
    stroke-width: 3;
    stroke-linejoin: round;
  }
  .blush {
    fill: #ff7b8a;
    opacity: 0.35;
  }
  .sparkle {
    fill: #fff3a6;
    stroke: #3a2f2a;
    stroke-width: 1.5;
    animation: twinkle 1.6s ease-in-out infinite;
    transform-box: fill-box;
    transform-origin: center;
  }
  .tear {
    fill: #7cc7ff;
    animation: drip 1.4s ease-in infinite;
  }
  .zzz {
    font: 700 13px 'Segoe UI', sans-serif;
    fill: #3a2f2a;
    animation: float 2.8s ease-in-out infinite;
  }
  .late {
    animation-delay: 0.7s;
  }

  /* Idle motion: a slow "breath" that squashes from the bottom. */
  .body {
    transform-box: fill-box;
    transform-origin: 50% 100%;
    animation: breathe 3s ease-in-out infinite;
  }
  .alert .body {
    animation: bounce 1s ease-in-out infinite;
  }
  .worried .body {
    animation: breathe 1.8s ease-in-out infinite;
  }
  .desperate .body {
    animation: shake 0.45s ease-in-out infinite;
  }
  .sleeping .body {
    animation: breathe 5s ease-in-out infinite;
  }

  .mouth {
    transform-box: fill-box;
    transform-origin: center;
  }
  .mouth.talking {
    animation: talk 0.22s ease-in-out infinite alternate;
  }

  @keyframes breathe {
    0%, 100% { transform: scale(1, 1); }
    50% { transform: scale(1.03, 0.96); }
  }
  @keyframes bounce {
    0%, 100% { transform: translateY(0) scale(1, 1); }
    40% { transform: translateY(-6px) scale(0.98, 1.03); }
    70% { transform: translateY(0) scale(1.04, 0.95); }
  }
  @keyframes shake {
    0%, 100% { transform: translateX(0) rotate(0); }
    25% { transform: translateX(-3px) rotate(-2deg); }
    75% { transform: translateX(3px) rotate(2deg); }
  }
  @keyframes talk {
    from { transform: scaleY(1); }
    to { transform: scaleY(0.45); }
  }
  @keyframes float {
    0% { opacity: 0; transform: translateY(4px); }
    40% { opacity: 1; }
    100% { opacity: 0; transform: translateY(-8px); }
  }
  @keyframes drip {
    0% { opacity: 0; transform: translateY(-2px); }
    30% { opacity: 1; }
    100% { opacity: 0; transform: translateY(8px); }
  }
  @keyframes twinkle {
    0%, 100% { transform: scale(0.8); opacity: 0.6; }
    50% { transform: scale(1.15); opacity: 1; }
  }

  @media (prefers-reduced-motion: reduce) {
    .body, .mouth.talking, .zzz, .tear, .sparkle {
      animation: none;
    }
  }
</style>
