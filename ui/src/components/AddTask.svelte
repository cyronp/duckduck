<script lang="ts">
  import { onMount } from 'svelte';

  let {
    onAdd,
    onCancel,
  }: {
    /** Resolves true once the task is saved; the form stays open on failure. */
    onAdd: (title: string, dueAt: string | null) => Promise<boolean>;
    onCancel: () => void;
  } = $props();

  let title = $state('');
  /** `datetime-local` value: local time without an offset, e.g. "2026-12-01T14:30". */
  let due = $state('');
  let busy = $state(false);
  let titleInput: HTMLInputElement;

  onMount(() => titleInput.focus());

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!title.trim() || busy) return;
    busy = true;
    // A date-time string without an offset parses as local time.
    const dueAt = due ? new Date(due).toISOString() : null;
    if (!(await onAdd(title.trim(), dueAt))) busy = false;
  }
</script>

<header>
  <h2>New task</h2>
</header>

<form onsubmit={submit}>
  <label>
    What needs doing?
    <input bind:this={titleInput} bind:value={title} maxlength="200" placeholder="Feed the duck…" />
  </label>
  <label>
    <span>Due <span class="hint">(optional)</span></span>
    <input type="datetime-local" bind:value={due} />
  </label>
  <div class="actions">
    <button type="button" class="btn quiet" onclick={onCancel}>Cancel</button>
    <button type="submit" class="btn" disabled={!title.trim() || busy}>Add task</button>
  </div>
</form>

<style>
  header {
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
  input {
    min-width: 0;
    font: inherit;
    font-size: 14px;
    padding: 5px 8px;
    border: 0;
    border-radius: 0;
    background: #fff;
    color: inherit;
    outline: none;
    box-shadow: inset 0 0 0 2px var(--paper-2);
  }
  input:focus {
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  input::placeholder {
    color: var(--muted);
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    padding: 2px 2px 4px;
  }
</style>
