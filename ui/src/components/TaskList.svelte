<script lang="ts">
  import { isSynced, type Task } from '../lib/api';
  import NotionIcon from './NotionIcon.svelte';
  import { relativeDue } from '../lib/time';

  let {
    tasks,
    now,
    onToggle,
    onDelete,
    onOpen,
  }: {
    tasks: Task[];
    now: number;
    onToggle: (id: string) => void;
    onDelete: (id: string) => void;
    /** Opens a synced task where it came from. */
    onOpen: (id: string) => void;
  } = $props();

  // An 8x8 pixel check mark for the custom checkbox.
  const check =
    "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8' shape-rendering='crispEdges'%3E%3Cpath d='M1 4h1v1h1v1h1V5h1V4h1V3h1V2h1v1H7v1H6v1H5v1H4v1H3V6H2V5H1z' fill='%233a2a22'/%3E%3C/svg%3E\")";
</script>

{#if tasks.length === 0}
  <p class="empty">No tasks yet. Quack!</p>
{:else}
  <ul style="--check: {check}">
    {#each tasks as task (task.id)}
      {@const done = task.completed_at !== null}
      {@const due = !done && task.due_at ? relativeDue(task.due_at, now) : null}
      {@const synced = isSynced(task)}
      <li class:done>
        {#if synced}
          <!-- Synced tasks are read-only: they're checked off in Notion. -->
          <input
            type="checkbox"
            checked={done}
            disabled
            title="Check this off in Notion"
            aria-label="“{task.title}” is {done ? 'done' : 'not done'} in Notion"
          />
        {:else}
          <input
            type="checkbox"
            checked={done}
            onchange={() => onToggle(task.id)}
            aria-label="Mark “{task.title}” as {done ? 'not done' : 'done'}"
          />
        {/if}
        <span class="title" title={task.title}>{task.title}</span>
        {#if task.source === 'notion'}
          <button
            class="source"
            onclick={() => onOpen(task.id)}
            title="Open in Notion"
            aria-label="Open “{task.title}” in Notion"
          >
            <NotionIcon />
          </button>
        {/if}
        {#if due}
          <span class="due {due.tone}">{due.text}</span>
        {/if}
        {#if synced}
          <span class="delete-spacer"></span>
        {:else}
          <button class="delete" onclick={() => onDelete(task.id)} aria-label="Delete “{task.title}”">x</button>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    list-style: none;
    /* Natural height, shrinking (and scrolling) only when the list is long. */
    flex: 0 1 auto;
    min-height: 0;
    margin: 0;
    padding: 0;
    overflow-y: auto;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px 6px 10px;
  }
  li + li {
    border-top: 2px dashed var(--paper-2);
  }
  li:hover {
    background: #fff3d6;
  }
  .title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .done .title {
    color: var(--muted);
    text-decoration: line-through;
  }

  /* Pixel checkbox with a drawn check mark. */
  input[type='checkbox'] {
    appearance: none;
    flex-shrink: 0;
    width: 16px;
    height: 16px;
    margin: 0;
    background: #fff;
    box-shadow: inset 0 0 0 2px var(--ink);
    cursor: pointer;
  }
  input[type='checkbox']:checked {
    background: #7fdc85 var(--check) center / 12px no-repeat;
  }
  input[type='checkbox']:disabled {
    cursor: default;
    box-shadow: inset 0 0 0 2px var(--muted);
  }

  .due {
    flex-shrink: 0;
    font-size: 12px;
    padding: 1px 5px;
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
  /* The Notion icon, as a button that opens the task's page. */
  .source {
    flex-shrink: 0;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .source:hover,
  .source:focus-visible {
    outline: 2px solid var(--ink);
    outline-offset: -1px;
  }
  /* Keeps due badges aligned on rows without a delete button. */
  .delete-spacer {
    flex-shrink: 0;
    width: 20px;
  }
  .delete {
    flex-shrink: 0;
    width: 20px;
    height: 20px;
    padding: 0;
    border: 0;
    background: none;
    font: inherit;
    font-weight: 600;
    color: var(--muted);
    cursor: pointer;
    opacity: 0;
  }
  li:hover .delete,
  .delete:focus-visible {
    opacity: 1;
  }
  .delete:hover {
    background: var(--ink);
    color: var(--paper);
  }
  .empty {
    margin: 0;
    padding: 16px 10px;
    text-align: center;
    color: var(--muted);
  }
</style>
