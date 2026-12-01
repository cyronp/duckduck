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

<form onsubmit={submit}>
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
    gap: 6px;
  }
  .row {
    display: flex;
    gap: 6px;
  }
  input {
    min-width: 0;
    font: inherit;
    padding: 7px 10px;
    border: 1px solid #e4ddd2;
    border-radius: 9px;
    background: #fff;
    color: inherit;
    outline: none;
  }
  input:focus {
    border-color: #f0b429;
    box-shadow: 0 0 0 3px rgba(240, 180, 41, 0.2);
  }
  input[type='datetime-local'] {
    flex: 1;
    color: #6b6259;
  }
  button {
    font: inherit;
    font-weight: 600;
    padding: 0 16px;
    border: 0;
    border-radius: 9px;
    background: #3a2f2a;
    color: #fff;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.35;
    cursor: default;
  }
</style>
