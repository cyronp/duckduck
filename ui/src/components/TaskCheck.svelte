<script lang="ts">
  // A task's checkbox. Checking off a synced task also checks it off at its
  // source, which takes a moment: the box is disabled until that's done.
  import { isSynced, type Task } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import type { Tone } from '../lib/time';

  let {
    task,
    onToggle,
    tone = null,
  }: {
    task: Task;
    /** Resolves false if the task couldn't be changed. */
    onToggle: (id: string) => Promise<boolean>;
    /** Colors an open task's box by how soon it's due (the agenda's dots). */
    tone?: Tone | null;
  } = $props();

  let busy = $state(false);
  const done = $derived(task.completed_at !== null);
  const synced = $derived(isSynced(task));

  async function toggle(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    busy = true;
    const ok = await onToggle(task.id);
    busy = false;
    // `checked` only follows the task when it changes, so put a failed click back.
    if (!ok) input.checked = task.completed_at !== null;
  }
</script>

<input
  type="checkbox"
  class={tone ? `tone-${tone}` : undefined}
  checked={done}
  disabled={busy}
  onchange={toggle}
  title={synced ? t(done ? 'list.notDoneNotionToo' : 'list.doneNotionToo') : undefined}
  aria-label={t(
    synced
      ? done ? 'list.markNotDoneNotion' : 'list.markDoneNotion'
      : done ? 'list.markNotDone' : 'list.markDone',
    { title: task.title },
  )}
/>

<style>
  .tone-overdue:not(:checked) {
    background: #ffb3aa;
    box-shadow: inset 0 0 0 2px #8f1d14;
  }
  .tone-soon:not(:checked) {
    background: #ffd9a1;
    box-shadow: inset 0 0 0 2px #8a4b00;
  }
</style>
