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
</script>

{#if tasks.length === 0}
  <p class="empty">No tasks yet.</p>
{:else}
  <ul>
    {#each tasks as task (task.id)}
      {@const done = task.completed_at !== null}
      {@const due = !done && task.due_at ? relativeDue(task.due_at, now) : null}
      <li class:done>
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
        <button class="delete" onclick={() => onDelete(task.id)} aria-label="Delete “{task.title}”">×</button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  ul {
    list-style: none;
    margin: 10px 0 0;
    padding: 0 0 12px;
    overflow-y: auto;
    flex: 1;
    min-height: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 4px 7px 6px;
    border-radius: 8px;
  }
  li:hover {
    background: #f3eee6;
  }
  input[type='checkbox'] {
    width: 17px;
    height: 17px;
    margin: 0;
    flex-shrink: 0;
    accent-color: #3a9a5b;
    cursor: pointer;
  }
  .title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .done .title {
    color: #a39a90;
    text-decoration: line-through;
  }
  .due {
    flex-shrink: 0;
    font-size: 11.5px;
    padding: 2px 7px;
    border-radius: 999px;
    background: #efe9df;
    color: #6b6259;
  }
  .due.soon {
    background: #ffe8c7;
    color: #9a5b00;
  }
  .due.overdue {
    background: #fdd8d6;
    color: #b42318;
  }
  .delete {
    flex-shrink: 0;
    width: 22px;
    height: 22px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: #a39a90;
    font-size: 17px;
    line-height: 1;
    cursor: pointer;
    opacity: 0.4;
  }
  li:hover .delete,
  .delete:focus-visible {
    opacity: 1;
  }
  .delete:hover {
    background: #e9e2d7;
    color: #3a2f2a;
  }
  .empty {
    margin: 18px 0;
    text-align: center;
    color: #a39a90;
  }
</style>
