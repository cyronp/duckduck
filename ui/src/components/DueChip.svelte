<script lang="ts">
  // When a task is due, on a chip colored by how soon: red overdue, orange soon.
  import type { Tone } from '../lib/time';

  let { text, tone }: { text: string; tone: Tone } = $props();
</script>

<span class="chip due {tone}">{text}</span>

<style>
  .due {
    background: var(--paper-2);
    color: var(--muted);
  }
  .due.soon {
    background: #ffd9a1;
    color: #8a4b00;
  }
  .due.overdue {
    background: #ffb3aa;
    color: #8f1d14;
  }
</style>
