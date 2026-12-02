<script lang="ts">
  // The search & filters view: tabs with counts (Open, Late, Today, Notion,
  // Done) and two lines per task, the second with when it's due and its
  // Notion status. The search box sits in the panel's header; while it holds
  // text, every task that matches shows, whatever the tab.
  import { isSynced, type Task } from '../lib/api';
  import { chipStyle } from '../lib/fields';
  import { t, type Key } from '../lib/i18n.svelte';
  import { formatDate, relativeDue } from '../lib/time';
  import { bucketOf, byDue, matches, sourceStatus } from '../lib/views';
  import DueChip from './DueChip.svelte';
  import RowButtons from './RowButtons.svelte';
  import TaskCheck from './TaskCheck.svelte';

  let {
    tasks,
    now,
    query,
    onToggle,
    onOpen,
    onDetail,
  }: {
    tasks: Task[];
    now: number;
    /** What's typed in the search box. */
    query: string;
    /** Resolves false if the task couldn't be changed. */
    onToggle: (id: string) => Promise<boolean>;
    /** Opens a synced task where it came from. */
    onOpen: (id: string) => void;
    /** Shows the task's full view. */
    onDetail: (id: string) => void;
  } = $props();

  type Filter = 'open' | 'late' | 'today' | 'notion' | 'done';

  const FILTERS: { filter: Filter; label: Key; test: (task: Task, now: number) => boolean }[] = [
    { filter: 'open', label: 'filter.open', test: (task) => !task.completed_at },
    { filter: 'late', label: 'filter.late', test: (task, now) => bucketOf(task, now) === 'overdue' },
    {
      filter: 'today',
      label: 'filter.today',
      test: (task, now) => ['overdue', 'today'].includes(bucketOf(task, now)),
    },
    { filter: 'notion', label: 'filter.notion', test: (task) => !task.completed_at && isSynced(task) },
    { filter: 'done', label: 'filter.done', test: (task) => task.completed_at !== null },
  ];

  let picked = $state<Filter>('open');

  const sorted = $derived([...tasks].sort(byDue));
  // The Notion tab only shows once there are synced tasks.
  const tabs = $derived(
    FILTERS.filter((f) => f.filter !== 'notion' || tasks.some(isSynced)).map((f) => ({
      ...f,
      count: sorted.filter((task) => f.test(task, now)).length,
    })),
  );
  const active = $derived(tabs.find((tab) => tab.filter === picked) ?? tabs[0]);
  const searching = $derived(query.trim() !== '');
  const shown = $derived(
    searching
      ? sorted.filter((task) => matches(task, query))
      : sorted.filter((task) => active.test(task, now)),
  );
</script>

<nav class:searching aria-label={t('filter.label')}>
  {#each tabs as tab (tab.filter)}
    <button
      class="tab {tab.filter}"
      class:on={tab === active}
      aria-pressed={tab === active}
      onclick={() => (picked = tab.filter)}
    >
      {t(tab.label)} <b>{tab.count}</b>
    </button>
  {/each}
</nav>

{#if tasks.length === 0}
  <p class="empty">{t('list.empty')}</p>
{:else if shown.length === 0}
  <p class="empty">{t('list.noMatch')}</p>
{:else}
  <ul>
    {#each shown as task (task.id)}
      {@const done = task.completed_at !== null}
      {@const due = !done && task.due_at ? relativeDue(task.due_at, now) : null}
      {@const status = sourceStatus(task)}
      <li class:done>
        <div class="line">
          <TaskCheck {task} {onToggle} />
          <span class="title" title={task.title}>{task.title}</span>
          <RowButtons {task} {onOpen} {onDetail} />
        </div>
        <div class="meta">
          {#if due && task.due_at}
            <DueChip text={due.text} tone={due.tone} />
            <span class="when">{formatDate(task.due_at)}</span>
          {:else if task.completed_at}
            <span class="when">{t('list.doneAt', { when: formatDate(task.completed_at) })}</span>
          {:else}
            <span class="when">{t('list.noDate')}</span>
          {/if}
          {#if status}
            <span class="chip status" style={chipStyle(status.color)}>{status.name}</span>
          {/if}
        </div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  nav {
    flex-shrink: 0;
    display: flex;
    gap: 2px;
    padding: 6px 8px;
    overflow-x: auto;
    border-bottom: 2px solid var(--paper-2);
  }
  nav::-webkit-scrollbar {
    height: 0;
  }
  .tab {
    flex: 1 0 auto;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    padding: 3px 6px;
    border: 0;
    background: none;
    font: inherit;
    font-size: 12px;
    color: var(--muted);
    white-space: nowrap;
    cursor: pointer;
  }
  .tab b {
    font-weight: 600;
    color: var(--ink);
  }
  .tab.late b {
    color: #8f1d14;
  }
  .tab:hover {
    background: var(--paper-2);
  }
  .tab.on {
    background: var(--accent);
    color: var(--ink);
    box-shadow: inset 0 0 0 2px var(--ink);
  }
  .tab.on b {
    color: var(--ink);
  }
  /* A search looks through every task, so no tab is in charge. */
  .searching .tab.on {
    background: none;
    box-shadow: inset 0 0 0 2px var(--paper-2);
  }
  ul {
    list-style: none;
    flex: 0 1 auto;
    min-height: 0;
    margin: 0;
    padding: 0;
    overflow-y: auto;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 6px 8px 6px 10px;
  }
  li + li {
    border-top: 2px dashed var(--paper-2);
  }
  li:hover {
    background: #fff3d6;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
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
  .meta {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    padding-left: 24px;
    font-size: 12px;
    color: var(--muted);
  }
  .when {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .status {
    margin-left: auto;
  }
  .empty {
    margin: 0;
    padding: 16px 10px;
    text-align: center;
    color: var(--muted);
  }
</style>
