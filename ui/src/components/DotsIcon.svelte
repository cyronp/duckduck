<script lang="ts">
  // Three pixel dots ("•••"), for the settings button: an 8x8 grid, drawn at
  // 2 screen px per pixel by default so every pixel lands on whole screen pixels.
  let { size = 16 }: { size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 8 8" shape-rendering="crispEdges" aria-hidden="true">
  <path d="M0 3h2v2h-2zM3 3h2v2h-2zM6 3h2v2h-2z" fill="currentColor" />
</svg>

<style>
  svg {
    flex-shrink: 0;
    display: block;
  }
</style>
