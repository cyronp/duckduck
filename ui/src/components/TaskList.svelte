<script lang="ts">
  import { isSynced, type Task } from '../lib/api';
  import NotionIcon from './NotionIcon.svelte';
  import { t } from '../lib/i18n.svelte';
  import { relativeDue } from '../lib/time';

  let {
    tasks,
    now,
    onToggle,
    onOpen,
    onDetail,
  }: {
    tasks: Task[];
    now: number;
    /** Resolves false if the task couldn't be changed. */
    onToggle: (id: string) => Promise<boolean>;
    /** Opens a synced task where it came from. */
    onOpen: (id: string) => void;
    /** Shows the task's full view. */
    onDetail: (id: string) => void;
  } = $props();

  /** Tasks being checked off; Notion ones take a moment. */
  let busy = $state(new Set<string>());

  async function toggle(event: Event, task: Task) {
    const input = event.currentTarget as HTMLInputElement;
    busy = new Set(busy).add(task.id);
    const ok = await onToggle(task.id);
    const rest = new Set(busy);
    rest.delete(task.id);
    busy = rest;
    // `checked` only follows the task when it changes, so put a failed click back.
    if (!ok) input.checked = task.completed_at !== null;
  }
</script>

{#if tasks.length === 0}
  <p class="empty">{t('list.empty')}</p>
{:else}
  <ul>
    {#each tasks as task (task.id)}
      {@const done = task.completed_at !== null}
      {@const due = !done && task.due_at ? relativeDue(task.due_at, now) : null}
      {@const synced = isSynced(task)}
      <li class:done>
        <!-- Checking off a synced task also checks it off in Notion. -->
        <input
          type="checkbox"
          checked={done}
          disabled={busy.has(task.id)}
          onchange={(event) => toggle(event, task)}
          title={synced ? t(done ? 'list.notDoneNotionToo' : 'list.doneNotionToo') : undefined}
          aria-label={t(
            synced
              ? done ? 'list.markNotDoneNotion' : 'list.markDoneNotion'
              : done ? 'list.markNotDone' : 'list.markDone',
            { title: task.title },
          )}
        />
        <span class="title" title={task.title}>{task.title}</span>
        {#if due}
          <span class="chip due {due.tone}">{due.text}</span>
        {/if}
        {#if task.source === 'notion'}
          <button
            class="icon source"
            onclick={() => onOpen(task.id)}
            title={t('detail.openNotion')}
            aria-label={t('list.openNotion', { title: task.title })}
          >
            <NotionIcon />
          </button>
        {/if}
        <button
          class="icon detail"
          onclick={() => onDetail(task.id)}
          title={t('list.details')}
          aria-label={t('list.detailsOf', { title: task.title })}
        >
          <!-- A pixel chevron. -->
          <svg width="8" height="14" viewBox="0 0 4 7" shape-rendering="crispEdges" aria-hidden="true">
            <path d="M0 0h1v1H0zM1 1h1v1H1zM2 2h1v1H2zM3 3h1v1H3zM2 4h1v1H2zM1 5h1v1H1zM0 6h1v1H0z" fill="currentColor" />
          </svg>
        </button>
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
  /* The Notion icon (opens the page) and the detail chevron. */
  .icon {
    flex-shrink: 0;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--muted);
    cursor: pointer;
  }
  .source:hover,
  .source:focus-visible {
    outline: 2px solid var(--ink);
    outline-offset: -1px;
  }
  .detail:hover,
  .detail:focus-visible {
    background: var(--ink);
    color: var(--paper);
    outline: none;
  }
  .empty {
    margin: 0;
    padding: 16px 10px;
    text-align: center;
    color: var(--muted);
  }
</style>
