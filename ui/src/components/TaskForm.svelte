<script lang="ts">
  // Adds a local task, or edits one: title, description, start and due date.
  import { onMount, untrack } from 'svelte';
  import type { Task, TaskInput } from '../lib/api';
  import { fromLocalInput, toLocalInput } from '../lib/time';

  let {
    task = null,
    onSubmit,
    onCancel,
  }: {
    /** The task to edit; a new one when null. */
    task?: Task | null;
    /** Resolves true once saved; the form stays open on failure. */
    onSubmit: (input: TaskInput) => Promise<boolean>;
    onCancel: () => void;
  } = $props();

  // The form starts from the task as it was when opened; a sync meanwhile
  // doesn't overwrite what's being typed.
  const initial = untrack(() => task);
  let title = $state(initial?.title ?? '');
  let notes = $state(initial?.notes ?? '');
  /** `datetime-local` values: local time without an offset, e.g. "2026-12-01T14:30". */
  let start = $state(toLocalInput(initial?.start_at ?? null));
  let due = $state(toLocalInput(initial?.due_at ?? null));
  let busy = $state(false);
  let titleInput: HTMLInputElement;

  onMount(() => titleInput.focus());

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!title.trim() || busy) return;
    busy = true;
    const ok = await onSubmit({
      title: title.trim(),
      notes: notes.trim() ? notes : null,
      start_at: fromLocalInput(start),
      due_at: fromLocalInput(due),
    });
    if (!ok) busy = false;
  }
</script>

<header>
  <h2>{initial ? 'Edit task' : 'New task'}</h2>
</header>

<form class="form" onsubmit={submit}>
  <div class="fields">
    <label>
      What needs doing?
      <input bind:this={titleInput} bind:value={title} maxlength="200" placeholder="Feed the duck…" />
    </label>
    <label>
      <span>Description <span class="hint">(optional)</span></span>
      <textarea bind:value={notes} rows="3" placeholder="Details, links, steps…"></textarea>
    </label>
    <label>
      <span>Start <span class="hint">(optional)</span></span>
      <input type="datetime-local" bind:value={start} />
    </label>
    <label>
      <span>Due <span class="hint">(optional)</span></span>
      <input type="datetime-local" bind:value={due} />
    </label>
  </div>
  <div class="actions">
    <button type="button" class="btn quiet" onclick={onCancel}>Cancel</button>
    <button type="submit" class="btn" disabled={!title.trim() || busy}>
      {initial ? (busy ? 'Saving…' : 'Save') : 'Add task'}
    </button>
  </div>
</form>

<style>
  header {
    flex-shrink: 0;
    padding: 8px 10px;
    border-bottom: 2px solid var(--paper-2);
  }
  h2 {
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
  }
  form {
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .fields {
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 13px;
  }
  .hint {
    color: var(--muted);
  }
  .actions {
    flex-shrink: 0;
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    padding: 4px 12px 12px;
  }
</style>
