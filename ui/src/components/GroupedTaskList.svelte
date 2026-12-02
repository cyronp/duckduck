<script lang="ts">
  // The grouped view: tight rows under headers you can fold (Overdue, Today,
  // Next 7 days, Later, No date, Done), each header sticking while its group
  // scrolls by. Done starts folded.
  import type { Task } from '../lib/api';
  import { t, type Key } from '../lib/i18n.svelte';
  import { relativeDue } from '../lib/time';
  import { groupTasks, shortDue, type Bucket } from '../lib/views';
  import DueChip from './DueChip.svelte';
  import RowButtons from './RowButtons.svelte';
  import TaskCheck from './TaskCheck.svelte';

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

  const LABELS: Record<Bucket, Key> = {
    overdue: 'group.overdue',
    today: 'group.today',
    week: 'group.week',
    later: 'group.later',
    none: 'group.none',
    done: 'group.done',
  };

  let folded = $state(new Set<Bucket>(['done']));
  const groups = $derived(groupTasks(tasks, now));

  function fold(bucket: Bucket) {
    const next = new Set(folded);
    if (!next.delete(bucket)) next.add(bucket);
    folded = next;
  }
</script>

{#if tasks.length === 0}
  <p class="empty">{t('list.empty')}</p>
{:else}
  <div class="groups">
    {#each groups as group (group.bucket)}
      {@const open = !folded.has(group.bucket)}
      <section>
        <h3>
          <button class="group {group.bucket}" aria-expanded={open} onclick={() => fold(group.bucket)}>
            <svg class="caret" class:folded={!open} width="10" height="10" viewBox="0 0 5 5" shape-rendering="crispEdges" aria-hidden="true">
              <path d="M0 1h5v1H0zM1 2h3v1H1zM2 3h1v1H2z" fill="currentColor" />
            </svg>
            <span class="label">{t(LABELS[group.bucket])}</span>
            <span class="count">{group.tasks.length}</span>
          </button>
        </h3>
        {#if open}
          <ul>
            {#each group.tasks as task (task.id)}
              {@const done = task.completed_at !== null}
              <li class:done>
                <TaskCheck {task} {onToggle} />
                <span class="title" title={task.title}>{task.title}</span>
                {#if !done && task.due_at}
                  <DueChip text={shortDue(task.due_at, now)} tone={relativeDue(task.due_at, now).tone} />
                {/if}
                <RowButtons {task} {onOpen} {onDetail} />
              </li>
            {/each}
          </ul>
        {/if}
      </section>
    {/each}
  </div>
{/if}

<style>
  .groups {
    /* Natural height, shrinking (and scrolling) only when the list is long. */
    flex: 0 1 auto;
    min-height: 0;
    overflow-y: auto;
  }
  h3 {
    position: sticky;
    top: 0;
    z-index: 1;
    margin: 0;
  }
  .group {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px;
    border: 0;
    background: var(--paper-2);
    font: inherit;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--ink);
    text-align: left;
    cursor: pointer;
  }
  .group:hover {
    background: #efe0c4;
  }
  .group.overdue .label {
    color: #8f1d14;
  }
  .group.today .label {
    color: #8a4b00;
  }
  .caret.folded {
    transform: rotate(-90deg);
  }
  .count {
    margin-left: auto;
    font-weight: 400;
    color: var(--muted);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 28px;
    padding: 0 8px 0 10px;
    font-size: 14px;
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
  .empty {
    margin: 0;
    padding: 16px 10px;
    text-align: center;
    color: var(--muted);
  }
</style>
