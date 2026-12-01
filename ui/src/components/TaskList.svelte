<script lang="ts">
  import type { Task } from '../lib/api';
  import { relativeDue } from '../lib/time';

  let {
    tasks,
    now,
    onToggle,
    onDelete,
  }: {
    tasks: Task[];
    now: number;
    onToggle: (id: string) => void;
    onDelete: (id: string) => void;
  } = $props();

  // An 8x8 pixel check mark for the custom checkbox.
  const check =
    "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8' shape-rendering='crispEdges'%3E%3Cpath d='M1 4h1v1h1v1h1V5h1V4h1V3h1V2h1v1H7v1H6v1H5v1H4v1H3V6H2V5H1z' fill='%233a2a22'/%3E%3C/svg%3E\")";
</script>

{#if tasks.length === 0}
  <p class="empty pixel-box pop">No tasks yet. Quack!</p>
{:else}
  <ul style="--check: {check}">
    {#each tasks as task, i (task.id)}
      {@const done = task.completed_at !== null}
      {@const due = !done && task.due_at ? relativeDue(task.due_at, now) : null}
      <li class="pixel-box pop" class:done style="animation-delay: {Math.min(i, 8) * 40}ms">
        <input
          type="checkbox"
          checked={done}
          onchange={() => onToggle(task.id)}
          aria-label="Mark “{task.title}” as {done ? 'not done' : 'done'}"
        />
        <span class="title" title={task.title}>{task.title}</span>
        {#if due}
          <span class="due {due.tone}">{due.text}</span>
        {/if}
        <button class="delete" onclick={() => onDelete(task.id)} aria-label="Delete “{task.title}”">x</button>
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
    /* Room for the cards' outlines and drop shadows inside the scroll area. */
    padding: 3px 6px 16px 3px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 13px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 6px 6px 8px;
    flex-shrink: 0;
  }
  li:hover {
    --paper: #fff3d6;
  }
  li.done {
    --paper: #efe6d6;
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
    opacity: 0.5;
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
    margin: 0 3px;
    padding: 10px;
    text-align: center;
    color: var(--muted);
  }
</style>
