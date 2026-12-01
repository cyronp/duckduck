<script lang="ts">
  let { onAdd }: { onAdd: (title: string, dueAt: string | null) => Promise<void> } = $props();

  let title = $state('');
  /** `datetime-local` value: local time without an offset, e.g. "2026-12-01T14:30". */
  let due = $state('');
  let busy = $state(false);

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!title.trim() || busy) return;
    busy = true;
    // A date-time string without an offset parses as local time.
    const dueAt = due ? new Date(due).toISOString() : null;
    await onAdd(title.trim(), dueAt);
    title = '';
    due = '';
    busy = false;
  }
</script>

<form class="pixel-box pop" onsubmit={submit}>
  <input class="title" placeholder="New task…" bind:value={title} maxlength="200" aria-label="Task title" />
  <div class="row">
    <input type="datetime-local" bind:value={due} aria-label="Due date (optional)" />
    <button type="submit" disabled={!title.trim() || busy}>Add</button>
  </div>
</form>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0 3px;
    padding: 9px;
  }
  .row {
    display: flex;
    gap: 8px;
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
  input[type='datetime-local'] {
    flex: 1;
    color: var(--muted);
  }
  button {
    font: inherit;
    font-weight: 600;
    padding: 0 14px;
    border: 0;
    border-radius: 0;
    background: var(--accent);
    color: var(--ink);
    cursor: pointer;
    box-shadow:
      inset -3px -3px 0 0 #e0a800,
      0 0 0 2px var(--ink);
  }
  button:active:not(:disabled) {
    box-shadow:
      inset 3px 3px 0 0 #e0a800,
      0 0 0 2px var(--ink);
  }
  button:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
